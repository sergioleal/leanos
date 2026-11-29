//! gfxdemo: exemplo de app em modo gráfico, usando a biblioteca compartilhada /LIB/GFX.
//!
//! Mostra o que a biblioteca oferece: gradiente de fundo, formas (retângulos, linhas, círculos),
//! texto em escalas diferentes, uma bolinha quicando e um relógio de ponteiros. Espaço pausa,
//! `+`/`-` mudam a velocidade; a tecla Menu do D6 (ou `q`) volta ao menu.
//!
//! A linha abaixo é o que leva a biblioteca ao kernel e ao cartão: sem nenhum app escolhido
//! que a declare, o /LIB/GFX nem é gravado.
//@ usa: gfx
#![no_std]
#![no_main]

use ulib::app::{self, App};
use ulib::gfx::{Gfx, TRANSPARENT};
use ulib::println;

ulib::entry!(main);

const BG: u32 = 0x101828;
const FRAME_MS: u64 = 33;

/// Seno e cosseno de um ângulo em "passos" de 1/64 de volta (tabela de 64 entradas, escala 1000).
fn sin_cos(step: i32) -> (i32, i32) {
    const SIN: [i32; 64] = [
        0, 98, 195, 290, 383, 471, 556, 634, 707, 773, 831, 882, 924, 957, 981, 995, 1000, 995, 981, 957, 924, 882, 831,
        773, 707, 634, 556, 471, 383, 290, 195, 98, 0, -98, -195, -290, -383, -471, -556, -634, -707, -773, -831, -882,
        -924, -957, -981, -995, -1000, -995, -981, -957, -924, -882, -831, -773, -707, -634, -556, -471, -383, -290,
        -195, -98,
    ];
    let i = step.rem_euclid(64) as usize;
    (SIN[i], SIN[(i + 16) % 64])
}

struct Demo {
    g: Option<Gfx>,
    error: Option<&'static str>,
    t: i32,
    paused: bool,
    speed: i32,
    ball: (i32, i32, i32, i32), // x, y, vx, vy
    last: u64,
    frames: u32,
    started: u64,
}

impl Demo {
    fn frame(&mut self) {
        let Some(g) = self.g.as_mut() else { return };
        let (w, h) = (g.width as i32, g.height as i32);

        // Fundo em degradê vertical.
        for y in (0..h).step_by(4) {
            let k = (y * 255 / h) as u32;
            g.fill_rect(0, y, w, 4, (0x10 + k / 8) << 16 | (0x18 + k / 10) << 8 | (0x28 + k / 3));
        }

        g.text(24, 20, 4, "LeanOS - modo grafico", 0xFFFFFF, TRANSPARENT);
        g.text(24, 64, 2, "biblioteca compartilhada /LIB/GFX", 0x7CD992, TRANSPARENT);
        g.text(24, 92, 1, "texto 8x8 ampliado: ola, acentuacao: coracao, pao, voce!", 0xC0C8D8, TRANSPARENT);

        // Barras de cor.
        let cores = [0xE04040, 0xE0A040, 0xE0E040, 0x40C060, 0x40A0E0, 0x6060E0, 0xB060E0, 0xE0E0E0];
        let bw = (w - 48) / cores.len() as i32;
        for (i, c) in cores.iter().enumerate() {
            g.fill_rect(24 + i as i32 * bw, 130, bw - 6, 50, *c);
        }
        g.rect(22, 128, w - 44, 54, 0xFFFFFF);

        // Relógio de ponteiros.
        let (cx, cy, r) = (w / 4, h / 2 + 90, h / 5);
        g.fill_circle(cx, cy, r, 0x1C2A44);
        g.circle(cx, cy, r, 0xFFFFFF);
        g.circle(cx, cy, r - 3, 0x5070A0);
        for i in 0..12 {
            let (s, c) = sin_cos(i * 64 / 12);
            g.line(cx + s * (r - 12) / 1000, cy - c * (r - 12) / 1000, cx + s * (r - 4) / 1000, cy - c * (r - 4) / 1000, 0xFFFFFF);
        }
        let (s, c) = sin_cos(self.t / 4);
        g.line(cx, cy, cx + s * (r - 10) / 1000, cy - c * (r - 10) / 1000, 0xFF6060);
        let (s, c) = sin_cos(self.t / 48);
        g.line(cx, cy, cx + s * (r * 6 / 10) / 1000, cy - c * (r * 6 / 10) / 1000, 0xFFFFFF);
        g.fill_circle(cx, cy, 5, 0xFFD060);

        // Bolinha quicando numa caixa.
        let (bx0, by0, bx1, by1) = (w / 2, 210, w - 24, h - 24);
        g.fill_rect(bx0, by0, bx1 - bx0, by1 - by0, 0x0A1020);
        g.rect(bx0, by0, bx1 - bx0, by1 - by0, 0x7CD992);
        let b = &mut self.ball;
        b.0 += b.2 * self.speed;
        b.1 += b.3 * self.speed;
        if b.0 < bx0 + 22 || b.0 > bx1 - 22 {
            b.2 = -b.2;
            b.0 = b.0.clamp(bx0 + 22, bx1 - 22);
        }
        if b.1 < by0 + 22 || b.1 > by1 - 22 {
            b.3 = -b.3;
            b.1 = b.1.clamp(by0 + 22, by1 - 22);
        }
        g.fill_circle(b.0 + 4, b.1 + 6, 22, 0x050810); // sombra
        g.fill_circle(b.0, b.1, 22, 0xFFA040);
        g.fill_circle(b.0 - 7, b.1 - 7, 7, 0xFFE0A0);

        // Rodapé.
        g.fill_rect(0, h - 20, w, 20, 0x7CD992);
        g.text(8, h - 16, 1, "Espaco pausa | + e - mudam a velocidade | Menu (D6) ou q sai", BG, TRANSPARENT);

        g.present();
        self.frames += 1;
    }
}

impl App for Demo {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &[]
    }
    fn idle_ms(&self) -> u64 {
        5
    }
    fn on_start(&mut self) {
        match Gfx::open() {
            Ok(g) => {
                println!("[gfxdemo] modo grafico {}x{}", g.width, g.height);
                self.ball = (g.width as i32 * 3 / 4, 320, 5, 4);
                self.g = Some(g);
            }
            Err(e) => {
                println!("[gfxdemo] ERRO: {e}");
                self.error = Some(e);
            }
        }
        self.started = ulib::uptime_ms();
    }
    fn wants_exit(&self) -> bool {
        self.error.is_some()
    }
    fn on_char(&mut self, c: u8) {
        match c {
            b' ' => self.paused = !self.paused,
            b'+' | b'=' => self.speed = (self.speed + 1).min(8),
            b'-' => self.speed = (self.speed - 1).max(1),
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        let now = ulib::uptime_ms();
        if self.g.is_none() || now.saturating_sub(self.last) < FRAME_MS {
            return false;
        }
        self.last = now;
        if !self.paused {
            self.t += 1;
        }
        self.frame();
        true
    }
    fn on_exit(&mut self) {
        let ms = ulib::uptime_ms().saturating_sub(self.started).max(1);
        println!("[gfxdemo] {} quadros em {} ms", self.frames, ms);
        self.g = None; // Drop: sai do modo gráfico e o console volta a desenhar
    }
}

fn main() {
    app::run(&mut Demo {
        g: None,
        error: None,
        t: 0,
        paused: false,
        speed: 2,
        ball: (0, 0, 5, 4),
        last: 0,
        frames: 0,
        started: 0,
    });
}
