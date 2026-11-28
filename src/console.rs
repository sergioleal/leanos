//! Terminal de texto sobre o framebuffer + macros print!/println!.

use crate::board;
use crate::drivers::framebuffer::Framebuffer;
use crate::drivers::uart;
use crate::sync::SpinLock;
use core::fmt::{self, Write};
use font8x8::legacy::{BASIC_LEGACY, LATIN_LEGACY};

/// Glifo 8x8 de um caractere: ASCII e Latin-1 (acentos do português: é, ã, ç...).
/// O que a fonte não tem vira '?'.
fn glyph_for(ch: char) -> [u8; 8] {
    match ch {
        ' '..='~' => BASIC_LEGACY[ch as usize],
        '\u{A0}'..='\u{FF}' => LATIN_LEGACY[ch as usize - 0xA0],
        _ => BASIC_LEGACY[b'?' as usize],
    }
}

/// Cada glifo 8x8 é desenhado ampliado neste fator (8x8 fica minúsculo em 1080p).
const SCALE: u32 = 2;
const CELL_W: u32 = 8 * SCALE;
/// Altura da linha: o glifo + 2 pixels de respiro.
const CELL_H: u32 = 8 * SCALE + 2;

pub struct Console {
    fb: Option<Framebuffer>,
    col: u32,
    row: u32,
    cols: u32,
    rows: u32,
    fg: u32,
    bg: u32,
}

static CONSOLE: SpinLock<Console> = SpinLock::new(Console {
    fb: None,
    col: 0,
    row: 0,
    cols: 0,
    rows: 0,
    fg: 0,
    bg: 0,
});

/// Tenta obter um framebuffer. Retorna (largura, altura, bits por pixel).
pub fn init() -> Option<(u32, u32, u32)> {
    // A feature `fb16` pede 16 bpp de propósito (para testar esse caminho no QEMU).
    let depth = if cfg!(feature = "fb16") { 16 } else { 32 };
    let fb: Framebuffer = board::framebuffer(depth)?;
    let size = (fb.width, fb.height, fb.depth);
    CONSOLE.lock(|c| {
        c.cols = fb.width / CELL_W;
        c.rows = fb.height / CELL_H;
        c.row = STATUS_ROWS; // a linha 0 é a barra de status
        c.fg = fb.color(0xE0, 0xE0, 0xE0);
        c.bg = fb.color(0x10, 0x18, 0x28);
        fb.fill_rect(0, 0, fb.width, fb.height, c.bg);
        c.fb = Some(fb);
    });
    Some(size)
}

/// Faixa de memória física do framebuffer (início, tamanho), se houver.
/// A MMU precisa saber disso para mapeá-la sem cache.
pub fn framebuffer_region() -> Option<(usize, usize)> {
    CONSOLE.lock(|c| c.fb.as_ref().map(|fb| fb.region()))
}

/// Muda a cor do texto (r, g, b).
pub fn set_fg(r: u8, g: u8, b: u8) {
    CONSOLE.lock(|c| {
        if let Some(fb) = &c.fb {
            c.fg = fb.color(r, g, b);
        }
    });
}

/// Linhas fixas no topo que não rolam (barra de status).
const STATUS_ROWS: u32 = 1;

/// Escreve `text` na barra de status do topo (não mexe no cursor nem rola).
pub fn status(text: &str) {
    CONSOLE.lock(|c| {
        let Some(fb) = &c.fb else { return };
        let (fg, bg) = (fb.color(0x10, 0x18, 0x28), fb.color(0x7C, 0xD9, 0x92));
        let mut chars = text.chars();
        for col in 0..c.cols {
            let ch = chars.next().unwrap_or(' ');
            c.draw_glyph_at(glyph_for(ch), col, 0, fg, bg);
        }
        // Faixa de 2 px abaixo do texto, na cor da barra.
        fb.fill_rect(0, 8 * SCALE, fb.width, CELL_H - 8 * SCALE, bg);
    });
}

impl Console {
    fn newline(&mut self) {
        self.col = 0;
        self.row += 1;
        if self.row >= self.rows {
            if let Some(fb) = &self.fb {
                fb.scroll_up(STATUS_ROWS * CELL_H, CELL_H, self.bg);
            }
            self.row = self.rows - 1;
        }
    }

    fn draw_glyph(&self, ch: char) {
        self.draw_glyph_at(glyph_for(ch), self.col, self.row, self.fg, self.bg);
    }

    fn draw_glyph_at(&self, glyph: [u8; 8], col: u32, row: u32, fg: u32, bg: u32) {
        let Some(fb) = &self.fb else { return };
        let (x0, y0) = (col * CELL_W, row * CELL_H);
        for (gy, bits) in glyph.iter().enumerate() {
            for gx in 0..8 {
                // Nesta fonte, o bit 0 é o pixel mais à esquerda.
                let color = if bits & (1 << gx) != 0 { fg } else { bg };
                fb.fill_rect(x0 + gx * SCALE, y0 + gy as u32 * SCALE, SCALE, SCALE, color);
            }
        }
    }

    fn put_char(&mut self, ch: char) {
        match ch {
            '\n' => self.newline(),
            '\r' => self.col = 0,
            '\u{c}' => {
                // Form feed: limpa a tela (menos a barra de status) e volta ao topo.
                if let Some(fb) = &self.fb {
                    let top = STATUS_ROWS * CELL_H;
                    fb.fill_rect(0, top, fb.width, fb.height - top, self.bg);
                }
                self.col = 0;
                self.row = STATUS_ROWS;
            }
            '\u{8}' => {
                // Backspace: volta uma coluna e apaga.
                if self.col > 0 {
                    self.col -= 1;
                    self.draw_glyph(' ');
                }
            }
            _ => {
                if self.col >= self.cols {
                    self.newline();
                }
                self.draw_glyph(ch);
                self.col += 1;
            }
        }
    }
}

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        uart::write_str(s);
        if self.fb.is_some() {
            for ch in s.chars() {
                self.put_char(ch);
            }
        }
        Ok(())
    }
}

/// Usado em panics/exceções fatais: garante que dá para imprimir mesmo se o
/// erro aconteceu no meio de um print (com a trava do console presa).
pub fn force_unlock() {
    CONSOLE.force_unlock();
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    CONSOLE.lock(|c| {
        let _ = c.write_fmt(args);
    });
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::console::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}
