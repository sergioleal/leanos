//! gfx: a biblioteca gráfica compartilhada do LeanOS (vira /LIB/GFX).
//!
//! Um ELF ligado na janela de bibliotecas (user/lib/gfx.ld). O kernel o carrega uma vez e mapeia
//! as páginas de código/constantes (as mesmas na RAM) em cada programa que o pede; .data/.bss
//! (o back buffer, o estado) são privados de cada processo. O ponto de entrada devolve a tabela de
//! funções (`GfxApi`, definida em `ulib::gfx`); os apps usam o cliente `ulib::gfx::Gfx`.
//!
//! Desenha num back buffer (0xRRGGBB, até 1920x1080) e `present` manda só as linhas alteradas
//! para a tela pela syscall `gfx`. Só entra no kernel/cartão se um app escolhido tiver
//! `//@ usa: gfx` (veja build.rs e scripts/sd-stage.ps1).
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use font8x8::legacy::{BASIC_LEGACY, LATIN_LEGACY};
use ulib::gfx::{sys_blit, sys_enter, sys_leave, GfxApi, API_VERSION};

const MAX_W: usize = 1920;
const MAX_H: usize = 1080;

struct State {
    back: [u32; MAX_W * MAX_H],
    w: i32,
    h: i32,
    open: bool,
    /// Faixa de linhas alteradas desde o último `present` (dirty_a..dirty_b).
    dirty_a: i32,
    dirty_b: i32,
}

struct Global(UnsafeCell<State>);
// Cada processo tem a sua cópia (o .bss é privado) e o programa tem uma thread só.
unsafe impl Sync for Global {}

static STATE: Global = Global(UnsafeCell::new(State { back: [0; MAX_W * MAX_H], w: 0, h: 0, open: false, dirty_a: 0, dirty_b: 0 }));

fn st() -> &'static mut State {
    unsafe { &mut *STATE.0.get() }
}

impl State {
    fn mark(&mut self, y0: i32, y1: i32) {
        self.dirty_a = self.dirty_a.min(y0.max(0));
        self.dirty_b = self.dirty_b.max(y1.min(self.h));
    }
    #[inline]
    fn put(&mut self, x: i32, y: i32, rgb: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.back[(y * self.w + x) as usize] = rgb & 0x00FF_FFFF;
        }
    }
    fn hspan(&mut self, x0: i32, x1: i32, y: i32, rgb: u32) {
        if y < 0 || y >= self.h {
            return;
        }
        let (a, b) = (x0.max(0), x1.min(self.w - 1));
        if a > b {
            return;
        }
        let row = (y * self.w) as usize;
        self.back[row + a as usize..=row + b as usize].fill(rgb & 0x00FF_FFFF);
    }
}

// ------------------------------------------------------------------ funções exportadas

extern "C" fn open() -> u64 {
    let Some((w, h)) = sys_enter() else { return 0 };
    let s = st();
    s.w = (w as usize).min(MAX_W) as i32;
    s.h = (h as usize).min(MAX_H) as i32;
    s.open = true;
    s.dirty_a = 0;
    s.dirty_b = s.h;
    (s.w as u64) | (s.h as u64) << 32
}

extern "C" fn close() {
    let s = st();
    if s.open {
        s.open = false;
        sys_leave();
    }
}

extern "C" fn clear(rgb: u32) {
    let s = st();
    let n = (s.w * s.h) as usize;
    s.back[..n].fill(rgb & 0x00FF_FFFF);
    s.mark(0, s.h);
}

extern "C" fn pixel(x: i32, y: i32, rgb: u32) {
    let s = st();
    s.put(x, y, rgb);
    s.mark(y, y + 1);
}

extern "C" fn fill_rect(x: i32, y: i32, w: i32, h: i32, rgb: u32) {
    let s = st();
    for yy in y.max(0)..(y.saturating_add(h)).min(s.h) {
        s.hspan(x, x.saturating_add(w) - 1, yy, rgb);
    }
    s.mark(y, y.saturating_add(h));
}

extern "C" fn rect(x: i32, y: i32, w: i32, h: i32, rgb: u32) {
    if w <= 0 || h <= 0 {
        return;
    }
    fill_rect(x, y, w, 1, rgb);
    fill_rect(x, y + h - 1, w, 1, rgb);
    fill_rect(x, y, 1, h, rgb);
    fill_rect(x + w - 1, y, 1, h, rgb);
}

extern "C" fn line(x0: i32, y0: i32, x1: i32, y1: i32, rgb: u32) {
    // Bresenham.
    let s = st();
    let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
    let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (x0, y0, dx + dy);
    // Limita o trabalho: linhas absurdamente longas (fora da tela) não travam o programa.
    let mut guard = 1 << 16;
    loop {
        s.put(x, y, rgb);
        if (x == x1 && y == y1) || guard == 0 {
            break;
        }
        guard -= 1;
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    s.mark(y0.min(y1), y0.max(y1) + 1);
}

extern "C" fn circle(cx: i32, cy: i32, r: i32, rgb: u32, filled: u32) {
    if r < 0 {
        return;
    }
    let s = st();
    let (mut x, mut y, mut d) = (r, 0, 1 - r);
    while x >= y {
        if filled != 0 {
            s.hspan(cx - x, cx + x, cy + y, rgb);
            s.hspan(cx - x, cx + x, cy - y, rgb);
            s.hspan(cx - y, cx + y, cy + x, rgb);
            s.hspan(cx - y, cx + y, cy - x, rgb);
        } else {
            for (px, py) in [(x, y), (y, x), (-x, y), (-y, x), (x, -y), (y, -x), (-x, -y), (-y, -x)] {
                s.put(cx + px, cy + py, rgb);
            }
        }
        y += 1;
        if d < 0 {
            d += 2 * y + 1;
        } else {
            x -= 1;
            d += 2 * (y - x) + 1;
        }
    }
    s.mark(cy - r, cy + r + 1);
}

fn glyph(ch: char) -> [u8; 8] {
    match ch {
        ' '..='~' => BASIC_LEGACY[ch as usize],
        '\u{A0}'..='\u{FF}' => LATIN_LEGACY[ch as usize - 0xA0],
        _ => BASIC_LEGACY[b'?' as usize],
    }
}

extern "C" fn text(x: i32, y: i32, scale: u32, ptr: *const u8, len: usize, fg: u32, bg: u32) {
    if ptr.is_null() || len > 4096 {
        return;
    }
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    let Ok(text) = core::str::from_utf8(bytes) else { return };
    let (s, sc) = (st(), scale.clamp(1, 32) as i32);
    let transparent = bg & (1 << 24) != 0;
    for (i, ch) in text.chars().enumerate() {
        let x0 = x + i as i32 * 8 * sc;
        if x0 >= s.w {
            break;
        }
        for (gy, bits) in glyph(ch).iter().enumerate() {
            for gx in 0..8 {
                let on = bits & (1 << gx) != 0; // nesta fonte o bit 0 é o pixel da esquerda
                if !on && transparent {
                    continue;
                }
                let color = if on { fg } else { bg };
                for yy in 0..sc {
                    let py = y + gy as i32 * sc + yy;
                    s.hspan(x0 + gx * sc, x0 + gx * sc + sc - 1, py, color);
                }
            }
        }
    }
    s.mark(y, y + 8 * sc);
}

extern "C" fn blit(x: i32, y: i32, w: i32, h: i32, pixels: *const u32) {
    if pixels.is_null() || w <= 0 || h <= 0 || (w as usize).saturating_mul(h as usize) > MAX_W * MAX_H {
        return;
    }
    let src = unsafe { core::slice::from_raw_parts(pixels, (w * h) as usize) };
    let s = st();
    for row in 0..h {
        let py = y + row;
        if py < 0 || py >= s.h {
            continue;
        }
        for col in 0..w {
            let p = src[(row * w + col) as usize];
            if p & (1 << 24) == 0 {
                s.put(x + col, py, p);
            }
        }
    }
    s.mark(y, y + h);
}

extern "C" fn bmp(x: i32, y: i32, data: *const u8, len: usize) -> u32 {
    if data.is_null() || len < 54 || len > 1 << 26 {
        return 0;
    }
    let d = unsafe { core::slice::from_raw_parts(data, len) };
    let le32 = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
    if &d[0..2] != b"BM" || le32(30) != 0 {
        return 0; // só sem compressão
    }
    let (off, w, h_raw, bpp) = (le32(10) as usize, le32(18) as i32, le32(22) as i32, u16::from_le_bytes([d[28], d[29]]));
    if (bpp != 24 && bpp != 32) || w <= 0 || h_raw == 0 {
        return 0;
    }
    let (h, top_down) = (h_raw.abs(), h_raw < 0);
    let bytes = (bpp / 8) as usize;
    let stride = (w as usize * bytes).div_ceil(4) * 4;
    if off.saturating_add(stride.saturating_mul(h as usize)) > len {
        return 0;
    }
    let s = st();
    for row in 0..h {
        let src_row = if top_down { row } else { h - 1 - row } as usize;
        let base = off + src_row * stride;
        for col in 0..w as usize {
            let p = &d[base + col * bytes..];
            s.put(x + col as i32, y + row, (p[2] as u32) << 16 | (p[1] as u32) << 8 | p[0] as u32);
        }
    }
    s.mark(y, y + h);
    1
}

extern "C" fn present() {
    let s = st();
    if !s.open || s.dirty_a >= s.dirty_b {
        return;
    }
    let (a, b) = (s.dirty_a.max(0), s.dirty_b.min(s.h));
    let w = s.w as usize;
    let (from, to) = (a as usize * w, b as usize * w);
    sys_blit(a as u32, w as u32, &s.back[from..to]);
    s.dirty_a = s.h;
    s.dirty_b = 0;
}

// ------------------------------------------------------------------ ponto de entrada

static API: GfxApi = GfxApi {
    version: API_VERSION,
    size: core::mem::size_of::<GfxApi>() as u32,
    open,
    close,
    clear,
    pixel,
    fill_rect,
    rect,
    line,
    circle,
    text,
    blit,
    bmp,
    present,
};

/// Ponto de entrada do ELF: devolve a tabela de funções.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.gfx_entry")]
pub extern "C" fn gfx_entry() -> *const GfxApi {
    &API
}
