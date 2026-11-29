//! Dispositivo de blocos de 512 bytes. O LBA é `u64`: um SDXC de 2 TB tem ~4,3 bilhões de
//! setores, mais do que cabe em `u32` com folga (2 TiB = 2^32 setores).

pub const SETOR: usize = 512;

/// O kernel implementa isto em cima do SDHCI (src/fs/mod.rs tem um trait parecido).
pub trait BlockDev {
    /// Lê o setor `lba`.
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), crate::Error>;
    /// Lê `dest.len() / 512` setores seguidos (`dest.len()` múltiplo de 512). Os drivers com
    /// leitura em bloco (CMD18) sobrescrevem; o padrão lê um setor por vez.
    fn read_many(&mut self, lba: u64, dest: &mut [u8]) -> Result<(), crate::Error> {
        for (i, c) in dest.chunks_exact_mut(SETOR).enumerate() {
            let mut t = [0u8; SETOR];
            self.read(lba + i as u64, &mut t)?;
            c.copy_from_slice(&t);
        }
        Ok(())
    }
    /// Grava `dados` (múltiplo de 512 bytes) a partir de `lba`. Queda de energia no meio pode
    /// deixar só parte dos setores (ou parte de um setor) gravada: o formato tolera isso.
    fn write(&mut self, lba: u64, dados: &[u8]) -> Result<(), crate::Error>;
    /// Total de setores do dispositivo.
    fn sectors(&self) -> u64;
    /// Barreira: tudo gravado antes está estável antes do que vem depois (CMD12/cache flush).
    fn flush(&mut self) -> Result<(), crate::Error> {
        Ok(())
    }
}

/// Permite emprestar o dispositivo (`Log::open(&mut dev, ...)`) sem entregá-lo.
impl<T: BlockDev + ?Sized> BlockDev for &mut T {
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), crate::Error> {
        (**self).read(lba, buf)
    }
    fn read_many(&mut self, lba: u64, dest: &mut [u8]) -> Result<(), crate::Error> {
        (**self).read_many(lba, dest)
    }
    fn write(&mut self, lba: u64, dados: &[u8]) -> Result<(), crate::Error> {
        (**self).write(lba, dados)
    }
    fn sectors(&self) -> u64 {
        (**self).sectors()
    }
    fn flush(&mut self) -> Result<(), crate::Error> {
        (**self).flush()
    }
}
