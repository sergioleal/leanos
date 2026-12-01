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

/// Grava `data` em `path` à prova de corte de energia (só no `/dados`): escreve `path.tmp`, confere, guarda o
/// anterior como `path.bak` e renomeia. Se a energia cair no meio, o pior caso é perder só esta gravação
/// (o anterior fica em `path` ou `path.bak`). Até 60 KiB. Outros arquivos nunca são tocados.
pub fn write_safe(path: &str, data: &[u8]) -> bool {
    syscall6(sys::FS, 12, path.as_ptr() as u64, path.len() as u64, data.as_ptr() as u64, data.len() as u64, 0) != ERR
}

/// Conserta sobras de um `write_safe` interrompido por corte de energia. Chame antes de abrir um arquivo
/// gravado com `write_safe` (ou no boot do app); é barato e não faz nada se não há sobra.
pub fn recover(path: &str) -> bool {
    fs3(13, path) != ERR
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

/// Como `stat`, mas o tamanho vale até 1 EiB (arquivos do `/dados` podem passar de 4 GiB).
pub fn stat64(path: &str) -> Option<(u64, bool)> {
    let r = fs3(11, path);
    (r != ERR).then_some((r & ((1 << 60) - 1), r & (1 << 60) != 0))
}

/// Lê até `buf.len()` bytes de `path` a partir de `offset` (leitura por faixa: não carrega o arquivo
/// inteiro, serve para amps/IRs/backing grandes em `/dados`). Devolve quantos bytes leu; `Some(0)` = fim.
pub fn read_at(path: &str, offset: u64, buf: &mut [u8]) -> Option<usize> {
    let r = syscall6(sys::FS, 10, path.as_ptr() as u64, path.len() as u64, buf.as_mut_ptr() as u64, buf.len() as u64, offset);
    (r != ERR).then_some(r as usize)
}

/// Arquivo aberto para leitura sequencial por faixas, com posição (`seek`) e tamanho.
pub struct Reader<'a> {
    path: &'a str,
    pos: u64,
    size: u64,
}

impl<'a> Reader<'a> {
    /// Abre `path` (falha se não existir ou for pasta).
    pub fn open(path: &'a str) -> Option<Self> {
        match stat64(path) {
            Some((size, false)) => Some(Reader { path, pos: 0, size }),
            _ => None,
        }
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn pos(&self) -> u64 {
        self.pos
    }
    /// Muda a posição (além do fim vale como fim).
    pub fn seek(&mut self, pos: u64) {
        self.pos = pos.min(self.size);
    }
    /// Lê o próximo pedaço; `Some(0)` no fim do arquivo, `None` em erro de leitura.
    pub fn read(&mut self, buf: &mut [u8]) -> Option<usize> {
        let n = read_at(self.path, self.pos, buf)?;
        self.pos += n as u64;
        Some(n)
    }
    /// Lê exatamente `buf.len()` bytes a partir de `offset` (sem mexer na posição); `false` se faltar arquivo.
    pub fn read_exact_at(&self, offset: u64, buf: &mut [u8]) -> bool {
        let mut feito = 0;
        while feito < buf.len() {
            match read_at(self.path, offset + feito as u64, &mut buf[feito..]) {
                Some(n) if n > 0 => feito += n,
                _ => return false,
            }
        }
        true
    }
}

/// Texto do último erro de uma operação que falhou.
pub fn error(buf: &mut [u8]) -> &str {
    let r = syscall6(sys::FS, 7, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0);
    if r == ERR { "" } else { core::str::from_utf8(&buf[..r as usize]).unwrap_or("") }
}
