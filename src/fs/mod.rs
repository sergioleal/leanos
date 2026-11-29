//! Sistema de arquivos: liga o driver do cartão SD ao FAT32 e oferece uma
//! API simples (ler arquivo, listar diretório, criar arquivo novo) para o kernel
//! e as syscalls.
//!
//! Por enquanto o acesso é serializado por uma trava global e o driver faz
//! polling com as IRQs desligadas: simples, mas trava o core durante a leitura.
//! Por isso criar um arquivo grande é feito em etapas (cada uma grava até 64 KiB).
//! Melhorias futuras: DMA + interrupção, cache de blocos, apagar e sobrescrever.

pub mod fat32;
pub mod initramfs;

use crate::board;
use crate::drivers::sdhci::{SdError, Sdhci};
use crate::sync::SpinLock;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use fat32::{DirEntry, Fat32};

/// Qualquer coisa que leia e grave blocos de 512 bytes (cartão SD, ramdisk, USB...).
pub trait BlockDevice {
    fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError>;
    /// Grava `data` (múltiplo de 512 bytes) a partir do bloco `lba`.
    fn write(&self, lba: u64, data: &[u8]) -> Result<(), SdError>;
}

impl BlockDevice for Sdhci {
    fn read(&self, lba: u64, buf: &mut [u8; 512]) -> Result<(), SdError> {
        self.read_block(lba, buf)
    }
    fn write(&self, lba: u64, data: &[u8]) -> Result<(), SdError> {
        self.write_blocks(lba, data)
    }
}

static FS: SpinLock<Option<Fat32<Sdhci>>> = SpinLock::new(None);

/// Arquivo novo sendo gravado em etapas (veja `Fat32::begin_file`).
static JOB: SpinLock<Option<fat32::NewFile>> = SpinLock::new(None);

/// Etapa 1: escolhe o nome (`<prefixo>NNNNN.<ext>`) e reserva espaço para `size` bytes.
pub fn create_begin(prefix: &str, ext: &str, size: usize) -> Result<String, &'static str> {
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem cartao SD")?;
        let file = fs.begin_file(prefix, ext, size)?;
        let name = Fat32::<Sdhci>::file_name(&file);
        JOB.lock(|j| *j = Some(file));
        Ok(name)
    })
}

/// Etapa 2 (repetir): grava mais um pedaço. Retorna (bytes gravados, total).
pub fn create_step(fill: &mut dyn FnMut(usize, &mut [u8])) -> Result<(usize, usize), &'static str> {
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem cartao SD")?;
        let mut file = JOB.lock(|j| j.take()).ok_or("nenhum arquivo em criacao")?;
        let result = fs.write_chunk(&mut file, fill);
        let progress = (file.written.min(file.size), file.size);
        // Se deu erro, o arquivo em criação é descartado (nada foi ligado à FAT ainda).
        if result.is_ok() {
            JOB.lock(|j| *j = Some(file));
        }
        result.map(|_| progress)
    })
}

/// Etapa 3: liga o arquivo à FAT e ao diretório. Retorna o número do arquivo.
pub fn create_finish() -> Result<u32, &'static str> {
    FS.lock(|f| {
        let fs = f.as_mut().ok_or("sem cartao SD")?;
        let file = JOB.lock(|j| j.take()).ok_or("nenhum arquivo em criacao")?;
        fs.finish_file(&file)?;
        Ok(file.number)
    })
}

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

// ------------------------------------------------------------------ gerenciador de arquivos
//
// Operações por caminho ("/BIN/HELLO"), usadas pelo app `fc` (syscall `fs`). Só no cartão SD
// e só com nomes 8.3 (veja fat32.rs). Cada uma segura a trava do sistema de arquivos até o fim.

/// Separa "/A/B/C" em ("/A/B", "C").
fn split_path(path: &str) -> Result<(&str, &str), &'static str> {
    let p = path.trim_end_matches('/');
    let (parent, name) = p.rsplit_once('/').unwrap_or(("", p));
    if name.is_empty() { Err("caminho invalido") } else { Ok((parent, name)) }
}

fn with_fs<R>(f: impl FnOnce(&mut Fat32<Sdhci>) -> Result<R, &'static str>) -> Result<R, &'static str> {
    FS.lock(|g| f(g.as_mut().ok_or("sem cartao SD")?))
}

fn dir_cluster(fs: &mut Fat32<Sdhci>, path: &str) -> Result<u32, &'static str> {
    if path.trim_matches('/').is_empty() {
        return Ok(fs.root());
    }
    let e = fs.lookup(path)?;
    if e.is_dir { Ok(e.cluster) } else { Err("nao e um diretorio") }
}

/// Existe? `Some((tamanho, é_diretório))`.
pub fn stat(path: &str) -> Result<(u32, bool), &'static str> {
    if path.trim_matches('/').is_empty() {
        return Ok((0, true));
    }
    with_fs(|fs| fs.lookup(path).map(|e| (e.size, e.is_dir)))
}

pub fn mkdir(path: &str) -> Result<(), &'static str> {
    let (parent, name) = split_path(path)?;
    with_fs(|fs| {
        let dir = dir_cluster(fs, parent)?;
        fs.mkdir(dir, name)
    })
}

/// Apaga um arquivo ou um diretório vazio.
pub fn remove(path: &str) -> Result<(), &'static str> {
    let (parent, name) = split_path(path)?;
    with_fs(|fs| {
        let dir = dir_cluster(fs, parent)?;
        let found = fs.find_entry(dir, name)?.ok_or("arquivo nao encontrado")?;
        fs.remove(dir, &found)
    })
}

/// Move ou renomeia (no mesmo volume, sem copiar dados).
pub fn rename(src: &str, dst: &str) -> Result<(), &'static str> {
    let (sp, sn) = split_path(src)?;
    let (dp, dn) = split_path(dst)?;
    let norm = |s: &str| s.trim_matches('/').to_ascii_uppercase();
    let (s_full, d_full) = (norm(src), norm(dst));
    if s_full == d_full {
        return Err("origem e destino sao iguais");
    }
    if d_full.starts_with(&format!("{s_full}/")) {
        return Err("nao da para mover uma pasta para dentro dela mesma");
    }
    with_fs(|fs| {
        let sd = dir_cluster(fs, sp)?;
        let found = fs.find_entry(sd, sn)?.ok_or("arquivo nao encontrado")?;
        let dd = dir_cluster(fs, dp)?;
        fs.rename(sd, &found, dd, dn)
    })
}

/// Copia um arquivo (não diretório) para um nome novo.
pub fn copy_file(src: &str, dst: &str) -> Result<(), &'static str> {
    let (dp, dn) = split_path(dst)?;
    with_fs(|fs| {
        let entry = fs.lookup(src)?;
        if entry.is_dir {
            return Err("e um diretorio");
        }
        let data = fs.read_file(&entry)?;
        let dd = dir_cluster(fs, dp)?;
        fs.create_file(dd, dn, &data)
    })
}

/// (KiB livres, KiB totais) do cartão.
pub fn usage_kib() -> Result<(u64, u64), &'static str> {
    with_fs(|fs| {
        let (free, total) = fs.usage()?;
        let kib = fs.bytes_per_cluster() as u64 / 1024;
        Ok((free as u64 * kib, total as u64 * kib))
    })
}

/// Grava `data` em `path` (cria; se já existir, troca o conteúdo).
pub fn write_file(path: &str, data: &[u8]) -> Result<(), &'static str> {
    let (parent, name) = split_path(path)?;
    with_fs(|fs| {
        let dir = dir_cluster(fs, parent)?;
        if let Some(found) = fs.find_entry(dir, name)? {
            fs.remove(dir, &found)?;
        }
        fs.create_file(dir, name, data)
    })
}
