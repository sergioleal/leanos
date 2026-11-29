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
const TAG_SET_DISPLAY_NUM: u32 = 0x48013;
const TAG_GET_NUM_DISPLAYS: u32 = 0x40013;
const TAG_GET_DISPLAY_ID: u32 = 0x40016;
const TAG_GET_DISPLAY_SETTINGS: u32 = 0x40014;

impl Framebuffer {
    /// Pede ao firmware um framebuffer (`depth` = 32 ou 16 bits por pixel) no display padrao.
    pub fn new(width: u32, height: u32, depth: u32) -> Option<Self> {
        Self::new_on(None, width, height, depth)
    }

    /// Igual a `new`, mas para o display `display` do firmware (tag "set display num",
    /// 0x48013, indice 0..numero de displays). `None` = nao seleciona (comportamento antigo).
    pub fn new_on(display: Option<u32>, width: u32, height: u32, depth: u32) -> Option<Self> {
        let mut b = Buffer([0; 64]);
        let m = &mut b.0;
        m[1] = mailbox::REQUEST;
        let mut i = 2;
        if let Some(d) = display {
            m[i] = TAG_SET_DISPLAY_NUM; m[i + 1] = 4; m[i + 2] = 0; m[i + 3] = d;
            i += 4;
        }
        let first = i;
        m[i] = 0x48003; m[i + 1] = 8; m[i + 2] = 0; m[i + 3] = width; m[i + 4] = height; // tamanho fisico
        m[i + 5] = 0x48004; m[i + 6] = 8; m[i + 7] = 0; m[i + 8] = width; m[i + 9] = height; // tamanho virtual
        m[i + 10] = 0x48009; m[i + 11] = 8; m[i + 12] = 0; m[i + 13] = 0; m[i + 14] = 0; // offset virtual
        m[i + 15] = 0x48005; m[i + 16] = 4; m[i + 17] = 0; m[i + 18] = depth; // bits por pixel
        m[i + 19] = 0x48006; m[i + 20] = 4; m[i + 21] = 0; m[i + 22] = 1; // ordem: 1 = RGB
        m[i + 23] = 0x40001; m[i + 24] = 8; m[i + 25] = 0; m[i + 26] = 4096; m[i + 27] = 0; // aloca -> endereco, tamanho
        m[i + 28] = 0x40008; m[i + 29] = 4; m[i + 30] = 0; m[i + 31] = 0; // pitch
        m[i + 32] = mailbox::TAG_END;
        m[0] = ((i + 33) * 4) as u32;
        let alloc_word = first + 26;
        if !mailbox::call(&mut b, mailbox::CHANNEL_PROPERTY) {
            return None;
        }
        let addr = unsafe { read_volatile(&b.0[alloc_word]) };
        if addr == 0 {
            return None;
        }

        // Pergunta o estado REAL (o firmware pode ter ignorado nossos pedidos).
        let mut q = Buffer([0; 64]);
        let m = &mut q.0;
        m[1] = mailbox::REQUEST;
        let mut j = 2;
        if let Some(d) = display {
            m[j] = TAG_SET_DISPLAY_NUM; m[j + 1] = 4; m[j + 2] = 0; m[j + 3] = d;
            j += 4;
        }
        m[j] = TAG_GET_PHYS_SIZE; m[j + 1] = 8; m[j + 2] = 0;
        m[j + 5] = TAG_GET_DEPTH; m[j + 6] = 4; m[j + 7] = 0;
        m[j + 9] = TAG_GET_PIXEL_ORDER; m[j + 10] = 4; m[j + 11] = 0;
        m[j + 13] = TAG_GET_PITCH; m[j + 14] = 4; m[j + 15] = 0;
        m[j + 17] = mailbox::TAG_END;
        m[0] = ((j + 18) * 4) as u32;
        if !mailbox::call(&mut q, mailbox::CHANNEL_PROPERTY) {
            return None;
        }
        let r = |i: usize| unsafe { read_volatile(&q.0[i]) };
        let (w, h, depth, order, pitch) = (r(j + 3), r(j + 4), r(j + 7 + 1), r(j + 11 + 1), r(j + 15 + 1));
        if depth != 32 && depth != 16 {
            return None;
        }
        Some(Self {
            // O firmware devolve um endereço de barramento; os 2 bits altos são o alias de cache.
            base: (addr & 0x3FFF_FFFF) as usize,
            width: w,
            height: h,
            pitch,
            depth,
            rgb: order == 1,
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

    /// Copia pixels 0x00RRGGBB para a linha `y`, a partir da coluna `x` (o que passar da borda
    /// direita é descartado). Em 32 bpp com a ordem B,G,R da tela, a palavra é copiada como está,
    /// 16 bytes por instrução (a memória da tela é "normal sem cache": escritas largas juntam).
    pub fn write_span_rgb32(&self, x: u32, y: u32, src: &[u32]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let n = src.len().min((self.width - x) as usize);
        if self.depth == 32 && !self.rgb {
            let dst = (self.row(y) as *mut u32).wrapping_add(x as usize);
            unsafe { copy_words(dst, src.as_ptr(), n) };
            return;
        }
        let row = self.row(y);
        for (i, &p) in src[..n].iter().enumerate() {
            self.write_px(row, x + i as u32, self.color((p >> 16) as u8, (p >> 8) as u8, p as u8));
        }
    }

    /// Pinta `n` pixels da linha `y`, a partir de `x`, com `color` (já no formato da tela, 32 bpp).
    fn fill_span(&self, x: u32, y: u32, n: u32, color: u32) {
        let dst = (self.row(y) as *mut u32).wrapping_add(x as usize);
        unsafe { fill_words(dst, n as usize, color) };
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
        if x >= x_end {
            return;
        }
        for yy in y..y_end {
            if self.depth == 32 {
                self.fill_span(x, yy, x_end - x, color);
                continue;
            }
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

/// Quantos displays o firmware diz ter (tag 0x40013). `None` se ele nao conhece a tag.
pub fn display_count() -> Option<u32> {
    let mut b = Buffer([0; 64]);
    let m = &mut b.0;
    m[0] = 7 * 4;
    m[1] = mailbox::REQUEST;
    m[2] = TAG_GET_NUM_DISPLAYS; m[3] = 4; m[4] = 0; m[5] = 0;
    m[6] = mailbox::TAG_END;
    if !mailbox::call(&mut b, mailbox::CHANNEL_PROPERTY) || b.0[4] & 0x8000_0000 == 0 {
        return None;
    }
    Some(b.0[5])
}

/// Diagnostico de um display: id (tag 0x40016) e as primeiras palavras das configuracoes
/// (tag 0x40014, payload de 64 bytes), em texto cru. O layout nao e documentado, entao
/// mostramos tudo para descobrir no hardware real.
pub fn display_probe(n: u32) -> alloc::string::String {
    use alloc::format;
    let mut b = Buffer([0; 64]);
    let m = &mut b.0;
    m[1] = mailbox::REQUEST;
    // 1) seleciona o display, 2) pergunta o id, 3) pergunta as configuracoes (64 bytes).
    m[2] = TAG_SET_DISPLAY_NUM; m[3] = 4; m[4] = 0; m[5] = n;
    m[6] = TAG_GET_DISPLAY_ID; m[7] = 4; m[8] = 0; m[9] = n;
    m[10] = TAG_GET_DISPLAY_SETTINGS; m[11] = 64; m[12] = 0; m[13] = n;
    m[29] = mailbox::TAG_END;
    m[0] = 30 * 4;
    if !mailbox::call(&mut b, mailbox::CHANNEL_PROPERTY) {
        return format!("display {n}: firmware recusou");
    }
    let r = |i: usize| unsafe { read_volatile(&b.0[i]) };
    let ok = |i: usize| r(i) & 0x8000_0000 != 0;
    let mut s = format!("display {n}: set={} id={}({:#x}) cfg={}(", ok(4) as u8, ok(8) as u8, r(9), ok(12) as u8);
    for i in 0..12 {
        s.push_str(&format!("{}{}", if i > 0 { " " } else { "" }, r(13 + i)));
    }
    s.push(')');
    s
}

/// Copia `n` palavras de 32 bits para a memória da tela. Alinha o destino a 16 bytes e escreve
/// 8 palavras (32 bytes) por volta com `stp`; se a origem não estiver alinhada a 8 bytes, monta
/// cada par a partir de leituras de 32 bits.
unsafe fn copy_words(mut dst: *mut u32, mut src: *const u32, mut n: usize) {
    use core::ptr::{read, write_volatile};
    while n > 0 && (dst as usize) & 15 != 0 {
        unsafe { write_volatile(dst, read(src)) };
        dst = dst.wrapping_add(1);
        src = src.wrapping_add(1);
        n -= 1;
    }
    #[cfg(target_arch = "aarch64")]
    while n >= 8 {
        unsafe {
            if (src as usize) & 7 == 0 {
                core::arch::asm!(
                    "ldp {a}, {b}, [{s}]",
                    "ldp {c}, {d}, [{s}, #16]",
                    "stp {a}, {b}, [{t}]",
                    "stp {c}, {d}, [{t}, #16]",
                    s = in(reg) src, t = in(reg) dst,
                    a = out(reg) _, b = out(reg) _, c = out(reg) _, d = out(reg) _,
                    options(nostack, preserves_flags)
                );
            } else {
                let w = |i: usize| read(src.add(i)) as u64;
                let (a, b) = (w(0) | w(1) << 32, w(2) | w(3) << 32);
                let (c, d) = (w(4) | w(5) << 32, w(6) | w(7) << 32);
                core::arch::asm!(
                    "stp {a}, {b}, [{t}]",
                    "stp {c}, {d}, [{t}, #16]",
                    t = in(reg) dst, a = in(reg) a, b = in(reg) b, c = in(reg) c, d = in(reg) d,
                    options(nostack, preserves_flags)
                );
            }
        }
        dst = dst.wrapping_add(8);
        src = src.wrapping_add(8);
        n -= 8;
    }
    while n > 0 {
        unsafe { write_volatile(dst, read(src)) };
        dst = dst.wrapping_add(1);
        src = src.wrapping_add(1);
        n -= 1;
    }
}

/// Pinta `n` palavras de 32 bits com `color`, 32 bytes por volta (veja `copy_words`).
unsafe fn fill_words(mut dst: *mut u32, mut n: usize, color: u32) {
    use core::ptr::write_volatile;
    while n > 0 && (dst as usize) & 15 != 0 {
        unsafe { write_volatile(dst, color) };
        dst = dst.wrapping_add(1);
        n -= 1;
    }
    #[cfg(target_arch = "aarch64")]
    {
        let v = (color as u64) << 32 | color as u64;
        while n >= 8 {
            unsafe {
                core::arch::asm!(
                    "stp {v}, {v}, [{t}]",
                    "stp {v}, {v}, [{t}, #16]",
                    t = in(reg) dst, v = in(reg) v,
                    options(nostack, preserves_flags)
                );
            }
            dst = dst.wrapping_add(8);
            n -= 8;
        }
    }
    while n > 0 {
        unsafe { write_volatile(dst, color) };
        dst = dst.wrapping_add(1);
        n -= 1;
    }
}
