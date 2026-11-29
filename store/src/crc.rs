//! CRC-32 (IEEE 802.3, o mesmo do zlib), com tabela calculada em tempo de compilação.

const fn tabela() -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
}
static TAB: [u32; 256] = tabela();

/// CRC incremental: `Crc32::new().update(a).update(b).finish()`.
#[derive(Clone, Copy)]
pub struct Crc32(u32);

impl Crc32 {
    pub const fn new() -> Self {
        Crc32(0xFFFF_FFFF)
    }
    pub fn update(mut self, dados: &[u8]) -> Self {
        for &b in dados {
            self.0 = TAB[((self.0 ^ b as u32) & 0xFF) as usize] ^ (self.0 >> 8);
        }
        self
    }
    pub fn finish(self) -> u32 {
        !self.0
    }
}

/// CRC-32 de um bloco só.
pub fn crc32(dados: &[u8]) -> u32 {
    Crc32::new().update(dados).finish()
}
