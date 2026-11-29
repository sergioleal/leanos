//! Adaptador do SDHCI para o crate `leanos-store` (driver exFAT da partição de DADOS, /DADOS).
//! Acessa o cartão por LBA absoluto, sempre pela trava do barramento (`SD_BUS`), a mesma do FAT32.

use crate::drivers::sdhci::{SdError, Sdhci};
use crate::fs::{SD_BUS, SD_HANDLE};
use leanos_store::block::{BlockDev, SETOR};
use leanos_store::Error;

/// Dispositivo de blocos da store sobre o SDHCI. LBAs absolutos do cartão (o `Layout` já os traz).
/// Todo acesso passa pela trava do barramento (`SD_BUS`), a mesma do FAT32.
pub struct SdRaw {
    sd: Sdhci,
}

impl SdRaw {
    pub fn novo() -> Option<Self> {
        SD_HANDLE.lock(|h| h.clone()).map(|sd| SdRaw { sd })
    }
}

fn io(_: SdError) -> Error {
    Error::Io
}

impl BlockDev for SdRaw {
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), Error> {
        if lba >= self.sectors() {
            return Err(Error::Io);
        }
        SD_BUS.lock(|_| self.sd.read_block(lba, buf)).map_err(io)
    }
    fn read_many(&mut self, lba: u64, dest: &mut [u8]) -> Result<(), Error> {
        if lba + (dest.len() / SETOR) as u64 > self.sectors() {
            return Err(Error::Io);
        }
        // CMD18 em pedaços de até 128 setores: a trava segura as IRQs só durante cada pedaço.
        for (i, parte) in dest.chunks_mut(128 * SETOR).enumerate() {
            let l = lba + (i * 128) as u64;
            SD_BUS.lock(|_| self.sd.read_blocks(l, parte)).map_err(io)?;
        }
        Ok(())
    }
    fn write(&mut self, lba: u64, dados: &[u8]) -> Result<(), Error> {
        // Gravar em partes de 64 KiB (o driver aceita até 65535 blocos, mas a trava segura as IRQs).
        for (i, parte) in dados.chunks(128 * SETOR).enumerate() {
            let l = lba + (i * 128) as u64;
            if l + (parte.len() / SETOR) as u64 > self.sectors() {
                return Err(Error::Io);
            }
            SD_BUS.lock(|_| self.sd.write_blocks(l, parte)).map_err(io)?;
        }
        Ok(())
    }
    fn sectors(&self) -> u64 {
        self.sd.capacity_bytes / SETOR as u64
    }
    // O driver só devolve depois do cartão sair de "ocupado" (veja write_blocks): já é uma barreira.
}
