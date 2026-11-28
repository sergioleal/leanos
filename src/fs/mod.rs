//! Sistema de arquivos: liga o driver do cartão SD ao FAT32 e oferece uma
//! API simples (ler arquivo, listar diretório) para o kernel e as syscalls.
//!
//! Por enquanto o acesso é serializado por uma trava global e o driver faz
//! polling com as IRQs desligadas: simples, mas trava o core durante a leitura.
//! Melhorias futuras: DMA + interrupção, cache de blocos, escrita.

pub mod fat32;
pub mod initramfs;

use crate::board;
use crate::drivers::sdhci::{SdError, Sdhci};
use crate::sync::SpinLock;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use fat32::{DirEntry, Fat32};

/// Qualquer coisa que leia blocos de 512 bytes (cartão SD, ramdisk, USB...).
pub trait BlockDevice {
    fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError>;
}

impl BlockDevice for Sdhci {
    fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError> {
        self.read_block(lba, buf)
    }
}

static FS: SpinLock<Option<Fat32<Sdhci>>> = SpinLock::new(None);

/// Procura o cartão SD e monta a partição FAT32. Retorna uma descrição.
pub fn init() -> Result<String, String> {
    let mut errors = String::new();
    for &base in board::SDHCI_BASES {
        match Sdhci::new(base) {
            Ok(sd) => {
                let info = format!(
                    "cartao de {} MiB em {:#x} (SDHCI v{})",
                    sd.capacity_bytes >> 20,
                    base,
                    sd.version + 1
                );
                let fs = Fat32::mount(sd).map_err(|e| format!("{info}: {e}"))?;
                let desc = format!("{info}, FAT32 \"{}\"", fs.label);
                FS.lock(|f| *f = Some(fs));
                return Ok(desc);
            }
            Err(e) => errors.push_str(&format!("{base:#x}: {e:?}; ")),
        }
    }
    if errors.is_empty() {
        errors.push_str("nenhuma controladora SD nesta placa");
    }
    Err(errors)
}

pub fn is_mounted() -> bool {
    FS.lock(|f| f.is_some())
}

/// Lê um arquivo do cartão; se não existir lá, tenta os programas embutidos.
pub fn read_file(path: &str) -> Result<Vec<u8>, &'static str> {
    let from_sd = FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem sistema de arquivos")?;
        let entry = fs.lookup(path)?;
        fs.read_file(&entry)
    });
    match from_sd {
        Ok(data) => Ok(data),
        Err(e) => initramfs::lookup(path).map(|d| d.to_vec()).ok_or(e),
    }
}

pub fn list_dir(path: &str) -> Result<Vec<DirEntry>, &'static str> {
    if !is_mounted() {
        // Sem cartão: só existe / com BIN/ dentro, e os programas embutidos.
        let entry = |name: &str, is_dir: bool, size: usize| DirEntry {
            name: name.into(),
            is_dir,
            cluster: 0,
            size: size as u32,
        };
        return match path.trim_matches('/') {
            "" => Ok(alloc::vec![entry("BIN", true, 0)]),
            p if p.eq_ignore_ascii_case("BIN") => {
                Ok(initramfs::FILES.iter().map(|(n, d)| entry(n, false, d.len())).collect())
            }
            _ => Err("diretorio nao encontrado"),
        };
    }
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem sistema de arquivos")?;
        let cluster = if path.trim_matches('/').is_empty() {
            fs.root()
        } else {
            let e = fs.lookup(path)?;
            if !e.is_dir {
                return Err("nao e um diretorio");
            }
            e.cluster
        };
        fs.read_dir(cluster)
    })
}
