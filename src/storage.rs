//! Armazenamento de dados do app (docs/STORE.md): região crua do cartão com o pacote somente
//! leitura e o log append-only. Esta é a PARTE 1 da integração: acha a partição MBR 0xDA, valida o
//! superbloco e carrega o pacote na RAM. A thread dona do cartão e as syscalls vêm depois.
//!
//! O pacote vai para páginas físicas (fora do heap de 32 MiB), alinhado a 4096: depois de carregado
//! é imutável e qualquer núcleo lê sem trava.

use crate::arch::timer;
use crate::drivers::sdhci::{SdError, Sdhci};
use crate::fs::{SD_BUS, SD_HANDLE};
use crate::mm::{self, frame};
use crate::sync::SpinLock;
use alloc::format;
use alloc::string::String;
use leanos_store::block::{BlockDev, SETOR};
use leanos_store::pkg::Package;
use leanos_store::region::{Layout, acha_particao};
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

fn libera(base: usize, paginas: usize) {
    for i in 0..paginas {
        frame::free(base + i * mm::PAGE_SIZE);
    }
}

struct Estado {
    layout: Layout,
    pacote: &'static [u8],
}

static ESTADO: SpinLock<Option<Estado>> = SpinLock::new(None);

/// O pacote carregado (imutável, 'static), se houver.
#[allow(dead_code)]
pub fn pacote() -> Option<Package<'static>> {
    ESTADO.lock(|e| e.as_ref().map(|e| e.pacote)).and_then(|b| Package::parse(b).ok())
}

/// Layout da região (para a thread dona abrir o log).
#[allow(dead_code)]
pub fn layout() -> Option<Layout> {
    ESTADO.lock(|e| e.as_ref().map(|e| e.layout))
}

/// Procura a partição 0xDA, valida o superbloco e carrega o pacote. Retorna uma descrição
/// (também quando não há nada: um cartão sem a partição é normal por enquanto).
pub fn init() -> String {
    let Some(mut dev) = SdRaw::novo() else { return String::from("sem cartao SD") };
    let mut mbr = [0u8; SETOR];
    if dev.read(0, &mut mbr).is_err() {
        return String::from("erro lendo o MBR");
    }
    let Some((inicio, setores)) = acha_particao(&mbr) else {
        return String::from("sem particao 0xDA (regiao crua) no cartao");
    };
    let layout = match Layout::read(&mut dev, inicio) {
        Ok(l) => l,
        Err(e) => return format!("particao 0xDA em {inicio} sem superbloco valido ({e:?}); rode o storepack/gravacao"),
    };
    let desc = format!(
        "regiao crua em {inicio} ({} MiB), log 2x{} KiB",
        setores >> 11,
        layout.log_half / 2
    );
    let total = match layout.tamanho_pacote(&mut dev) {
        Ok(t) => t as usize,
        Err(_) => return format!("{desc}; sem pacote gravado"),
    };
    let paginas = total.div_ceil(mm::PAGE_SIZE).max(1);
    let Some(base) = frame::alloc_contiguous(paginas) else {
        return format!("{desc}; pacote de {} MiB nao cabe na RAM livre", total >> 20);
    };
    // SAFETY: páginas físicas recém-alocadas, mapeadas em identidade (como o heap), de uso exclusivo.
    let buf: &'static mut [u8] = unsafe { core::slice::from_raw_parts_mut(base as *mut u8, total) };
    let t0 = timer::uptime_us();
    if let Err(e) = layout.le_pacote(&mut dev, buf) {
        libera(base, paginas);
        return format!("{desc}; erro lendo o pacote ({e:?})");
    }
    let ms = (timer::uptime_us() - t0) / 1000;
    let buf: &'static [u8] = buf;
    match Package::parse(buf) {
        Ok(p) => {
            let n = p.len();
            ESTADO.lock(|e| *e = Some(Estado { layout, pacote: buf }));
            format!("{desc}; pacote de {} KiB, {n} entradas, lido em {ms} ms", total >> 10)
        }
        Err(e) => {
            libera(base, paginas);
            format!("{desc}; pacote invalido ({e:?})")
        }
    }
}
