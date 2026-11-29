//! ulib::text: texto de tamanho fixo (os programas ainda não têm heap).

use core::fmt::{self, Write};

/// Texto de até `N` bytes, copiável e sem alocação. O que não cabe é descartado.
#[derive(Clone, Copy)]
pub struct Text<const N: usize> {
    b: [u8; N],
    n: usize,
}

impl<const N: usize> Text<N> {
    pub const fn new() -> Self {
        Self { b: [0; N], n: 0 }
    }
    /// Texto novo já com `s` (o que não couber é descartado).
    pub fn from_str(s: &str) -> Self {
        let mut t = Self::new();
        t.push_str(s);
        t
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
    pub fn push_str(&mut self, s: &str) {
        for &c in s.as_bytes() {
            if self.n < N {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
    }
    /// Apaga o último byte. Retorna `false` se já estava vazio.
    pub fn pop(&mut self) -> bool {
        if self.n > 0 {
            self.n -= 1;
            true
        } else {
            false
        }
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
    /// Tamanho em bytes.
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    /// Tamanho em caracteres.
    pub fn chars(&self) -> usize {
        self.as_str().chars().count()
    }
}

impl<const N: usize> Default for Text<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Write for Text<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push_str(s);
        Ok(())
    }
}
