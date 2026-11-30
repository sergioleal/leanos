//! ulib::fs: operações de arquivo do gerenciador (syscall `fs`; só no cartão SD, nomes 8.3).
//!
//! `read_file` e `readdir` (em `ulib`) continuam sendo a leitura; aqui ficam criar pasta, apagar,
//! mover/renomear, copiar, espaço livre, lista com tamanhos e o texto do último erro.

use crate::{sys, syscall6, ERR};

fn fs3(op: u64, a: &str) -> u64 {
    syscall6(sys::FS, op, a.as_ptr() as u64, a.len() as u64, 0, 0, 0)
}

fn fs5(op: u64, a: &str, b: &str) -> u64 {
    syscall6(sys::FS, op, a.as_ptr() as u64, a.len() as u64, b.as_ptr() as u64, b.len() as u64, 0)
}

/// Cria a pasta `path`.
pub fn mkdir(path: &str) -> bool {
    fs3(0, path) != ERR
}

/// Apaga um arquivo ou uma pasta VAZIA.
pub fn remove(path: &str) -> bool {
    fs3(1, path) != ERR
}

/// Move ou renomeia (no mesmo cartão; sem copiar os dados).
pub fn rename(src: &str, dst: &str) -> bool {
    fs5(2, src, dst) != ERR
}

/// Copia um arquivo (não uma pasta; para pastas, use `mkdir` e copie cada arquivo).
pub fn copy(src: &str, dst: &str) -> bool {
    fs5(3, src, dst) != ERR
}

/// Grava `data` em `path` (cria o arquivo ou troca o conteúdo). Até 60 KiB por chamada.
pub fn write(path: &str, data: &[u8]) -> bool {
    syscall6(sys::FS, 9, path.as_ptr() as u64, path.len() as u64, data.as_ptr() as u64, data.len() as u64, 0) != ERR
}

/// Espaço livre do cartão, em KiB.
pub fn free_kib() -> Option<u64> {
    let r = syscall6(sys::FS, 4, 0, 0, 0, 0, 0);
    (r != ERR).then_some(r)
}

/// Tamanho total do cartão, em KiB.
pub fn total_kib() -> Option<u64> {
    let r = syscall6(sys::FS, 5, 0, 0, 0, 0, 0);
    (r != ERR).then_some(r)
}

/// Lista a pasta com tamanhos: uma linha "NOME[/]\tBYTES" por entrada.
pub fn list<'a>(path: &str, buf: &'a mut [u8]) -> Option<&'a str> {
    let r = syscall6(sys::FS, 6, path.as_ptr() as u64, path.len() as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
    if r == ERR {
        return None;
    }
    core::str::from_utf8(&buf[..r as usize]).ok()
}

/// Existe? `Some((tamanho, é_pasta))`.
pub fn stat(path: &str) -> Option<(u64, bool)> {
    let r = fs3(8, path);
    (r != ERR).then_some((r & ((1 << 60) - 1), r & (1 << 60) != 0))
}

/// Texto do último erro de uma operação que falhou.
pub fn error(buf: &mut [u8]) -> &str {
    let r = syscall6(sys::FS, 7, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0);
    if r == ERR { "" } else { core::str::from_utf8(&buf[..r as usize]).unwrap_or("") }
}
