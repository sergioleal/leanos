//! Framebuffer: um bloco de memória onde cada pixel da tela HDMI é um número.
//!
//! Suporta 32 bits por pixel (8 bits por cor) e 16 bits (RGB565: 5 bits de
//! vermelho, 6 de verde, 5 de azul). Pedimos 32, mas o firmware do Pi pode
//! ignorar e entregar 16 (o padrão do config.txt é `framebuffer_depth=16`).
//! Lição aprendida no Pi 500 real: SEMPRE pergunte ao firmware o que ele
//! realmente aplicou, em vez de confiar no que você pediu.

use super::mailbox::{self, Buffer};
use core::ptr::{read_volatile, write_volatile};

pub struct Framebuffer {
    base: usize,
    pub width: u32,
    pub height: u32,
    /// Bytes por linha (pode ser maior que width * bytes_por_pixel).
    pitch: u32,
    /// Bits por pixel efetivos: 32 ou 16.
    pub depth: u32,
    /// true = ordem RGB na memória, false = BGR.
    rgb: bool,
}

const TAG_GET_PHYS_SIZE: u32 = 0x40003;
const TAG_GET_DEPTH: u32 = 0x40005;
const TAG_GET_PIXEL_ORDER: u32 = 0x40006;
const TAG_GET_PITCH: u32 = 0x40008;

impl Framebuffer {
    /// Pede ao firmware um framebuffer (`depth` = 32 ou 16 bits por pixel).
    pub fn new(width: u32, height: u32, depth: u32) -> Option<Self> {
        let mut b = Buffer([0; 36]);
        let m = &mut b.0;
        m[0] = 35 * 4; // tamanho total em bytes
        m[1] = mailbox::REQUEST;

        m[2] = 0x48003; m[3] = 8; m[4] = 0; m[5] = width; m[6] = height; // tamanho físico
        m[7] = 0x48004; m[8] = 8; m[9] = 0; m[10] = width; m[11] = height; // tamanho virtual
        m[12] = 0x48009; m[13] = 8; m[14] = 0; m[15] = 0; m[16] = 0; // offset virtual
        m[17] = 0x48005; m[18] = 4; m[19] = 0; m[20] = depth; // bits por pixel
        m[21] = 0x48006; m[22] = 4; m[23] = 0; m[24] = 1; // ordem: 1 = RGB
        m[25] = 0x40001; m[26] = 8; m[27] = 0; m[28] = 4096; m[29] = 0; // aloca -> endereço, tamanho
        m[30] = 0x40008; m[31] = 4; m[32] = 0; m[33] = 0; // pitch
        m[34] = mailbox::TAG_END;

        if !mailbox::call(&mut b, mailbox::CHANNEL_PROPERTY) {
            return None;
        }
        let addr = unsafe { read_volatile(&b.0[28]) };
        if addr == 0 {
            return None;
        }

        // Pergunta o estado REAL (o firmware pode ter ignorado nossos pedidos).
        let mut q = Buffer([0; 36]);
        let m = &mut q.0;
        m[0] = 20 * 4;
        m[1] = mailbox::REQUEST;
        m[2] = TAG_GET_PHYS_SIZE; m[3] = 8; m[4] = 0; m[5] = 0; m[6] = 0;
        m[7] = TAG_GET_DEPTH; m[8] = 4; m[9] = 0; m[10] = 0;
        m[11] = TAG_GET_PIXEL_ORDER; m[12] = 4; m[13] = 0; m[14] = 0;
        m[15] = TAG_GET_PITCH; m[16] = 4; m[17] = 0; m[18] = 0;
        m[19] = mailbox::TAG_END;
        if !mailbox::call(&mut q, mailbox::CHANNEL_PROPERTY) {
            return None;
        }
        let r = |i: usize| unsafe { read_volatile(&q.0[i]) };
        let depth = r(10);
        if depth != 32 && depth != 16 {
            return None;
        }
        Some(Self {
            // O firmware devolve um endereço de barramento; os 2 bits altos são o alias de cache.
            base: (addr & 0x3FFF_FFFF) as usize,
            width: r(5),
            height: r(6),
            pitch: r(18),
            depth,
            rgb: r(14) == 1,
        })
    }

    /// Framebuffer já existente (ex.: ramfb do QEMU, configurado por outro driver).
    #[allow(dead_code)]
    pub fn from_raw(base: usize, width: u32, height: u32, pitch: u32, depth: u32, rgb: bool) -> Self {
        Self { base, width, height, pitch, depth, rgb }
    }

    /// (endereço físico, tamanho em bytes)
    pub fn region(&self) -> (usize, usize) {
        (self.base, (self.pitch * self.height) as usize)
    }

    /// Converte (r, g, b) para o formato de pixel da tela.
    pub fn color(&self, r: u8, g: u8, b: u8) -> u32 {
        let (r, g, b) = (r as u32, g as u32, b as u32);
        if self.depth == 16 {
            // RGB565: rrrrrggg gggbbbbb
            return ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3);
        }
        if self.rgb { r | g << 8 | b << 16 } else { b | g << 8 | r << 16 }
    }

    #[inline]
    fn row(&self, y: u32) -> usize {
        self.base + (y * self.pitch) as usize
    }

    #[inline]
    fn write_px(&self, row: usize, x: u32, color: u32) {
        unsafe {
            if self.depth == 32 {
                write_volatile((row as *mut u32).add(x as usize), color);
            } else {
                write_volatile((row as *mut u16).add(x as usize), color as u16);
            }
        }
    }

    /// Lê a linha `y` como pixels BGR de 24 bits (a ordem do BMP). `out` precisa ter
    /// `width * 3` bytes. Funciona em 32 e em 16 bpp.
    pub fn read_row_bgr(&self, y: u32, out: &mut [u8]) {
        let row = self.row(y);
        for x in 0..self.width as usize {
            let (r, g, b) = unsafe {
                if self.depth == 32 {
                    let p = read_volatile((row as *const u32).add(x));
                    if self.rgb { (p as u8, (p >> 8) as u8, (p >> 16) as u8) } else { ((p >> 16) as u8, (p >> 8) as u8, p as u8) }
                } else {
                    // RGB565 -> 8 bits por canal, repetindo os bits altos nos baixos.
                    let p = read_volatile((row as *const u16).add(x)) as u32;
                    let (r5, g6, b5) = ((p >> 11) & 0x1F, (p >> 5) & 0x3F, p & 0x1F);
                    (((r5 << 3) | (r5 >> 2)) as u8, ((g6 << 2) | (g6 >> 4)) as u8, ((b5 << 3) | (b5 >> 2)) as u8)
                }
            };
            out[x * 3] = b;
            out[x * 3 + 1] = g;
            out[x * 3 + 2] = r;
        }
    }

    /// O inverso de `read_row_bgr`: desenha a linha `y` a partir de pixels BGR de 24 bits.
    pub fn write_row_bgr(&self, y: u32, src: &[u8]) {
        let row = self.row(y);
        for x in 0..self.width as usize {
            if x * 3 + 2 >= src.len() {
                break;
            }
            self.write_px(row, x as u32, self.color(src[x * 3 + 2], src[x * 3 + 1], src[x * 3]));
        }
    }

    #[inline]
    #[allow(dead_code)] // usado nas próximas fases
    pub fn put_pixel(&self, x: u32, y: u32, color: u32) {
        if x < self.width && y < self.height {
            self.write_px(self.row(y), x, color);
        }
    }

    pub fn fill_rect(&self, x: u32, y: u32, w: u32, h: u32, color: u32) {
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        for yy in y..y_end {
            let row = self.row(yy);
            for xx in x..x_end {
                self.write_px(row, xx, color);
            }
        }
    }

    /// Move a imagem (de `top` para baixo) `lines` pixels para cima e pinta
    /// o fim com `bg`. Lento (lê memória sem cache), mas simples.
    pub fn scroll_up(&self, top: u32, lines: u32, bg: u32) {
        // Copia palavras de 32 bits (2 pixels em 16 bpp, 1 pixel em 32 bpp).
        let words = (self.width * self.depth / 8).div_ceil(4) as usize;
        for y in top..self.height.saturating_sub(lines) {
            let (dst, src) = (self.row(y) as *mut u32, self.row(y + lines) as *const u32);
            for i in 0..words {
                unsafe { write_volatile(dst.add(i), read_volatile(src.add(i))) }
            }
        }
        let start = self.height.saturating_sub(lines);
        self.fill_rect(0, start, self.width, lines, bg);
    }
}
