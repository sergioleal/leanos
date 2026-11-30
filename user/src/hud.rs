//! ulib::hud: mini painel do sistema no canto da tela dos apps gráficos, para ver o quanto cada app pede da
//! máquina enquanto roda: carga de cada núcleo, temperatura, clock, memória e estrangulamento (`ulib::stats`).
//!
//! ```ignore
//! let mut hud = Hud::new();          // no estado do app
//! hud.toggle();                      // na tecla 'h' (liga/desliga)
//! hud.draw(&mut g);                  // no fim de cada quadro, antes de `g.present()`
//! ```
//! `draw` amostra sozinho (a cada ~0,5 s), desenha no canto superior direito (abaixo da faixa do título) e
//! marca o retângulo como sujo.

use crate::gfx::{Gfx, TRANSPARENT};
use crate::stats::{self, Stats};
use core::fmt::Write;

/// Versao deste build (commit + hora), mostrada no painel para saber qual imagem esta no cartao.
pub const VERSION: &str = env!("LEANOS_VERSION");

const W: i32 = 204;
const H: i32 = 88;
const BG: u32 = 0x0A0F1C;
const LINE: u32 = 0x3A4A6A;
const TXT: u32 = 0xC0C8D8;

pub struct Hud {
    on: bool,
    prev: Option<Stats>,
    last_ms: u64,
    busy: [u32; 4],
    cur: Option<Stats>,
}

/// Texto pequeno sem alocar (cabe numa linha do painel).
struct Line {
    buf: [u8; 40],
    len: usize,
}
impl Write for Line {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            if self.len < self.buf.len() {
                self.buf[self.len] = b;
                self.len += 1;
            }
        }
        Ok(())
    }
}
impl Line {
    fn new() -> Self {
        Line { buf: [0; 40], len: 0 }
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl Hud {
    pub const fn new() -> Self {
        Hud { on: true, prev: None, last_ms: 0, busy: [0; 4], cur: None }
    }

    /// Liga/desliga o painel.
    pub fn toggle(&mut self) {
        self.on = !self.on;
    }

    pub fn visible(&self) -> bool {
        self.on
    }

    /// Lê os contadores do kernel de tempos em tempos e calcula a carga de cada núcleo.
    fn sample(&mut self) {
        let now = crate::uptime_ms();
        if self.prev.is_some() && now.saturating_sub(self.last_ms) < 500 {
            return;
        }
        let Some(s) = stats::read() else { return };
        if let Some(p) = self.prev {
            let dms = s.uptime_ms.saturating_sub(p.uptime_ms).max(1);
            for c in 0..4 {
                let idle_ms = s.idle[c].saturating_sub(p.idle[c]) * 1000 / s.tick_hz;
                self.busy[c] = 100u64.saturating_sub(idle_ms * 100 / dms).min(100) as u32;
            }
        }
        self.prev = Some(s);
        self.cur = Some(s);
        self.last_ms = now;
    }

    /// Desenha o painel (se ligado) no canto superior direito. Chame antes de `present`.
    pub fn draw(&mut self, g: &mut Gfx) {
        if !self.on {
            return;
        }
        self.sample();
        let (x, y) = (g.width as i32 - W - 6, 28);
        g.fill_rect(x, y, W, H, BG);
        g.rect(x, y, W, H, LINE);
        let cores = self.cur.map_or(4, |s| (s.cores as usize).clamp(1, 4));
        for c in 0..cores {
            let ry = y + 5 + c as i32 * 11;
            let mut l = Line::new();
            let _ = write!(l, "{}", c);
            g.text(x + 6, ry, 1, l.as_str(), TXT, TRANSPARENT);
            let pct = self.busy[c];
            let color = if pct < 60 { 0x5BD98A } else if pct < 85 { 0xF0C040 } else { 0xFF5A5A };
            g.fill_rect(x + 18, ry, 110, 8, 0x1A2438);
            g.fill_rect(x + 18, ry, 110 * pct as i32 / 100, 8, color);
            let mut l = Line::new();
            let _ = write!(l, "{:3}%", pct);
            g.text(x + 134, ry, 1, l.as_str(), TXT, TRANSPARENT);
        }
        // Rodapé: temperatura, clock, memória usada.
        let mut l = Line::new();
        if let Some(s) = self.cur {
            if let Some(t) = s.temp_millic {
                let _ = write!(l, "{}C ", t / 1000);
            }
            if let Some(h) = s.clock_hz {
                let _ = write!(l, "{}MHz ", h / 1_000_000);
            }
            if s.ram_total_kib > 0 {
                let used = s.ram_total_kib.saturating_sub(s.ram_free_kib);
                let _ = write!(l, "RAM {}%", used * 100 / s.ram_total_kib);
            }
            if s.throttled.map_or(false, |t| t & 0xF != 0) {
                g.text(x + W - 14, y + H - 24, 1, "!", 0xFF5A5A, TRANSPARENT);
            }
        }
        g.text(x + 6, y + H - 24, 1, l.as_str(), 0xFFE0A0, TRANSPARENT);
        let mut v = Line::new();
        let _ = write!(v, "{} {}x{}", VERSION, g.width, g.height);
        g.text(x + 6, y + H - 12, 1, v.as_str(), 0x8090B0, TRANSPARENT);
        g.mark_rect(x, y, W, H);
    }

    /// Versão em UMA linha (para telas sem espaço no canto): quatro barras pequenas + temperatura, clock e RAM,
    /// no canto inferior direito.
    pub fn draw_strip(&mut self, g: &mut Gfx) {
        if !self.on {
            return;
        }
        self.sample();
        const SW: i32 = 300;
        const SH: i32 = 30;
        let (x, y) = (g.width as i32 - SW - 6, g.height as i32 - SH - 4);
        g.fill_rect(x, y, SW, SH, BG);
        g.rect(x, y, SW, SH, LINE);
        let cores = self.cur.map_or(4, |s| (s.cores as usize).clamp(1, 4));
        for c in 0..cores {
            let bx = x + 5 + c as i32 * 44;
            let mut l = Line::new();
            let _ = write!(l, "{}", c);
            g.text(bx, y + 5, 1, l.as_str(), TXT, TRANSPARENT);
            let pct = self.busy[c];
            let color = if pct < 60 { 0x5BD98A } else if pct < 85 { 0xF0C040 } else { 0xFF5A5A };
            g.fill_rect(bx + 10, y + 5, 30, 8, 0x1A2438);
            g.fill_rect(bx + 10, y + 5, 30 * pct as i32 / 100, 8, color);
        }
        let mut l = Line::new();
        if let Some(s) = self.cur {
            if let Some(t) = s.temp_millic {
                let _ = write!(l, "{}C ", t / 1000);
            }
            if s.ram_total_kib > 0 {
                let used = s.ram_total_kib.saturating_sub(s.ram_free_kib);
                let _ = write!(l, "RAM {}%", used * 100 / s.ram_total_kib);
            }
        }
        g.text(x + 184, y + 5, 1, l.as_str(), 0xFFE0A0, TRANSPARENT);
        let mut v = Line::new();
        let _ = write!(v, "{} tela {}x{}", VERSION, g.width, g.height);
        g.text(x + 5, y + 18, 1, v.as_str(), 0x8090B0, TRANSPARENT);
        g.mark_rect(x, y, SW, SH);
    }
}
