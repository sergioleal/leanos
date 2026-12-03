//! ulib::state: estado persistente dos aplicativos.
//!
//! Cada app guarda um bloco de bytes ao sair e o recebe de volta ao abrir de novo, então
//! trocar de app pelo menu não perde nada. O kernel guarda o bloco na RAM (chave = nome do
//! programa) e o grava no cartão (/STATE/<NOME>.BIN) quando o menu reinicia ou desliga.
//!
//! Quem usa o framework (`ulib::app`) só implementa três métodos do trait `App`:
//! `state_version` (1, 2, ... — mude quando o formato mudar), `save_state` e `load_state`.
//! Um estado de outra versão, truncado ou com checksum errado é ignorado: o app começa do zero.
//!
//! ```ignore
//! fn state_version(&self) -> u32 { 1 }
//! fn save_state(&self, w: &mut StateWriter) { w.put_u32(self.cursor); w.put_str(self.path.as_str()); }
//! fn load_state(&mut self, r: &mut StateReader) { self.cursor = r.get_u32(); self.path = Text::from_str(r.get_str()); }
//! ```
//!
//! Regra do `load_state`: leia na MESMA ordem em que gravou e valide o que ler (um índice
//! pode ter de ser limitado ao tamanho de uma lista). Se faltar byte, os getters devolvem 0 e o
//! estado inteiro é descartado, mas o app já foi alterado: mantenha o app utilizável.

use crate::{sys, syscall6, ERR};

/// Tamanho máximo do estado de um app (cabeçalho incluído).
pub const MAX: usize = 4096;
const MAGIC: u32 = 0x4C45_5354; // "LEST"
const HEADER: usize = 16;

/// CRC-32 (IEEE), bit a bit: o bloco é pequeno.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// Monta o bloco de estado (só inteiros e texto, sem alocar).
pub struct StateWriter {
    buf: [u8; MAX],
    len: usize,
    overflow: bool,
}

impl StateWriter {
    fn new() -> Self {
        Self { buf: [0; MAX], len: HEADER, overflow: false }
    }
    fn put(&mut self, bytes: &[u8]) {
        if self.len + bytes.len() > MAX {
            self.overflow = true;
            return;
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }
    pub fn put_u8(&mut self, v: u8) {
        self.put(&[v]);
    }
    pub fn put_bool(&mut self, v: bool) {
        self.put(&[v as u8]);
    }
    pub fn put_u16(&mut self, v: u16) {
        self.put(&v.to_le_bytes());
    }
    pub fn put_u32(&mut self, v: u32) {
        self.put(&v.to_le_bytes());
    }
    pub fn put_u64(&mut self, v: u64) {
        self.put(&v.to_le_bytes());
    }
    pub fn put_i64(&mut self, v: i64) {
        self.put(&v.to_le_bytes());
    }
    /// Os bits exatos do número (preserva NaN e -0).
    pub fn put_f64(&mut self, v: f64) {
        self.put(&v.to_bits().to_le_bytes());
    }
    /// Bytes com o tamanho na frente (até 65535).
    pub fn put_bytes(&mut self, v: &[u8]) {
        let n = v.len().min(u16::MAX as usize);
        self.put(&(n as u16).to_le_bytes());
        self.put(&v[..n]);
    }
    pub fn put_str(&mut self, v: &str) {
        self.put_bytes(v.as_bytes());
    }
}

/// Lê o bloco de estado, na mesma ordem em que foi gravado.
pub struct StateReader<'a> {
    data: &'a [u8],
    pos: usize,
    failed: bool,
}

impl<'a> StateReader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        if self.pos + n > self.data.len() {
            self.failed = true;
            self.pos = self.data.len();
            return &[];
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        s
    }
    /// Faltou byte em algum getter (o bloco não bate com o que o app esperava)?
    pub fn failed(&self) -> bool {
        self.failed
    }
    pub fn get_u8(&mut self) -> u8 {
        self.take(1).first().copied().unwrap_or(0)
    }
    pub fn get_bool(&mut self) -> bool {
        self.get_u8() != 0
    }
    pub fn get_u16(&mut self) -> u16 {
        self.take(2).try_into().map(u16::from_le_bytes).unwrap_or(0)
    }
    pub fn get_u32(&mut self) -> u32 {
        self.take(4).try_into().map(u32::from_le_bytes).unwrap_or(0)
    }
    pub fn get_u64(&mut self) -> u64 {
        self.take(8).try_into().map(u64::from_le_bytes).unwrap_or(0)
    }
    pub fn get_i64(&mut self) -> i64 {
        self.get_u64() as i64
    }
    pub fn get_f64(&mut self) -> f64 {
        f64::from_bits(self.get_u64())
    }
    pub fn get_bytes(&mut self) -> &'a [u8] {
        let n = self.get_u16() as usize;
        self.take(n)
    }
    pub fn get_str(&mut self) -> &'a str {
        core::str::from_utf8(self.get_bytes()).unwrap_or("")
    }
}

/// Guarda o estado deste programa (substitui o anterior). Retorna false se não coube ou o
/// kernel recusou.
pub fn save(version: u32, f: impl FnOnce(&mut StateWriter)) -> bool {
    let mut w = StateWriter::new();
    f(&mut w);
    if w.overflow {
        return false;
    }
    let payload = w.len - HEADER;
    let crc = crc32(&w.buf[HEADER..w.len]);
    w.buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    w.buf[4..8].copy_from_slice(&version.to_le_bytes());
    w.buf[8..12].copy_from_slice(&(payload as u32).to_le_bytes());
    w.buf[12..16].copy_from_slice(&crc.to_le_bytes());
    syscall6(sys::STATE, 1, w.buf.as_ptr() as u64, w.len as u64, 0, 0, 0) != ERR
}

/// Recupera o estado deste programa. `f` só roda se existir um estado da mesma `version`, com
/// checksum certo. Retorna true se o estado foi carregado sem faltar byte.
pub fn load(version: u32, f: impl FnOnce(&mut StateReader)) -> bool {
    let mut buf = [0u8; MAX];
    let n = syscall6(sys::STATE, 0, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0);
    if n == ERR || (n as usize) < HEADER {
        return false;
    }
    let b = &buf[..n as usize];
    let word = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let payload = word(8) as usize;
    if word(0) != MAGIC || word(4) != version || HEADER + payload != b.len() || crc32(&b[HEADER..]) != word(12) {
        return false;
    }
    let mut r = StateReader { data: &b[HEADER..], pos: 0, failed: false };
    f(&mut r);
    !r.failed
}

/// Esquece o estado deste programa (RAM e cartão).
pub fn clear() {
    syscall6(sys::STATE, 2, 0, 0, 0, 0, 0);
}

/// Grava no cartão o estado de TODOS os apps (o menu faz isso antes de reiniciar/desligar).
/// Retorna quantos foram gravados.
pub fn persist_all() -> Option<usize> {
    let r = syscall6(sys::STATE, 3, 0, 0, 0, 0, 0);
    (r != ERR).then_some(r as usize)
}

/// Avisa o kernel qual processo está em primeiro plano (0 = nenhum): Ctrl+C / Ctrl+\\ no teclado o matam, mesmo que o
/// shell esteja bloqueado esperando por ele.
pub fn set_foreground(pid: u64) {
    syscall6(sys::STATE, 6, pid, 0, 0, 0, 0);
}
