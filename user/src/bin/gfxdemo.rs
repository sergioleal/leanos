//! gfxdemo: exemplo de app em modo gráfico, usando a biblioteca compartilhada /LIB/GFX.
//!
//! Mostra o que a biblioteca oferece: gradiente de fundo, formas (retângulos, linhas, círculos),
//! texto, uma bolinha quicando e um relógio de ponteiros. É também o jeito de MEDIR a tela no Pi:
//!
//! - **Modo** (tecla 1 do D6, ou `m`): alterna entre redesenhar a TELA CHEIA a cada quadro (o pior
//!   caso: manda a tela inteira) e o redesenho PARCIAL, que é como um app de verdade deve usar a
//!   biblioteca: a cena fixa é desenhada uma vez e a cada quadro só mudam a bolinha (apaga a área
//!   onde estava e desenha na nova), o relógio (só quando o ponteiro anda) e o rodapé (1 vez por
//!   segundo). O `present` manda só essas áreas pequenas.
//! - **Bench** (tecla 2 do D6, ou `b`): mede a velocidade de escrita na tela, mandando 10 telas
//!   inteiras e depois um quadradinho 100x100 várias vezes; o resultado aparece no rodapé e na UART.
//! - O rodapé mostra quadros por segundo, o tempo de DESENHO (CPU, no back buffer) e o do PRESENT
//!   (escrita na tela). Espaço pausa, `+`/`-` mudam a velocidade, Menu (D6) ou `q` sai.
//!
//! SEM O D6 tudo funciona igual pelo teclado (as teclas aparecem na tela): F1 ou `m` modo, F2 ou `b`
//! bench, espaço pausa, `+`/`-` velocidade, `q` sai (abra o app pelo menu com a tecla do D6 em hexa).
//!
//! A linha abaixo é o que leva a biblioteca ao kernel e ao cartão: sem nenhum app escolhido
//! que a declare, o /LIB/GFX nem é gravado.
//@ usa: gfx
#![no_std]
#![no_main]

use core::fmt::Write;
use ulib::app::{self, App};
use ulib::gfx::{Gfx, TRANSPARENT};
use ulib::println;
use ulib::text::Text;
use ulib::util::{tick_freq, ticks};

ulib::entry!(main);

const POS_MODE: usize = 0;
const POS_BENCH: usize = 1;
const ICONS: [(usize, &[u8]); 2] =
    [(POS_MODE, ulib::icon!("gfxdemo_mode")), (POS_BENCH, ulib::icon!("gfxdemo_bench"))];
const BG: u32 = 0x101828;
const BOX_COLOR: u32 = 0x0A1020;
/// ~60 quadros por segundo (o tick do kernel é de 10 ms: na prática uns 50).
const FRAME_MS: u64 = 16;
const BALL_R: i32 = 22;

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
    started: u64,
    /// Redesenho parcial (o padrão): a cena fixa é desenhada uma vez.
    partial: bool,
    static_drawn: bool,
    clock_step: i32,
    // Estatísticas (a cada segundo).
    frames: u32,
    total_frames: u32,
    draw_ticks: u64,
    present_ticks: u64,
    report_at: u64,
    draw_us: u64,
    present_us: u64,
    info: Text<96>,
    info_dirty: bool,
    bench: Text<96>,
    bench_until: u64,
    bench_requested: bool,
}

/// Geometria da cena (depende do tamanho da tela).
struct Layout {
    w: i32,
    h: i32,
    clock: (i32, i32, i32), // cx, cy, r
    box_: (i32, i32, i32, i32), // x0, y0, x1, y1
    foot: i32,              // altura do rodapé
}

impl Layout {
    fn new(w: i32, h: i32) -> Layout {
        Layout { w, h, clock: (w / 4, h / 2 + 90, h / 5), box_: (w / 2, 210, w - 24, h - 56), foot: 28 }
    }
}

impl Demo {
    /// Parte fixa da cena: fundo em degradê, títulos, barras de cor e a caixa da bolinha.
    fn draw_static(g: &mut Gfx, l: &Layout) {
        for y in (0..l.h).step_by(4) {
            let k = (y * 255 / l.h) as u32;
            g.fill_rect(0, y, l.w, 4, (0x10 + k / 8) << 16 | (0x18 + k / 10) << 8 | (0x28 + k / 3));
        }
        g.text(24, 20, 4, "LeanOS - modo grafico", 0xFFFFFF, TRANSPARENT);
        g.text(24, 64, 2, "biblioteca compartilhada /LIB/GFX", 0x7CD992, TRANSPARENT);
        g.text(24, 92, 1, "texto 8x8 ampliado: ola, acentuacao: coracao, pao, voce!", 0xC0C8D8, TRANSPARENT);
        // Tudo tem tecla no teclado: o app não depende do D6.
        g.text(24, 104, 2, "F1/m modo | F2/b bench | espaco pausa | + - velocidade | q sai", 0xFFE0A0, TRANSPARENT);
        let cores = [0xE04040, 0xE0A040, 0xE0E040, 0x40C060, 0x40A0E0, 0x6060E0, 0xB060E0, 0xE0E0E0];
        let bw = (l.w - 48) / cores.len() as i32;
        for (i, c) in cores.iter().enumerate() {
            g.fill_rect(24 + i as i32 * bw, 130, bw - 6, 50, *c);
        }
        g.rect(22, 128, l.w - 44, 54, 0xFFFFFF);
        let (bx0, by0, bx1, by1) = l.box_;
        g.fill_rect(bx0, by0, bx1 - bx0, by1 - by0, BOX_COLOR);
        g.rect(bx0, by0, bx1 - bx0, by1 - by0, 0x7CD992);
    }

    fn draw_clock(g: &mut Gfx, l: &Layout, t: i32) {
        let (cx, cy, r) = l.clock;
        g.fill_circle(cx, cy, r, 0x1C2A44); // a face cobre os ponteiros do quadro anterior
        g.circle(cx, cy, r, 0xFFFFFF);
        g.circle(cx, cy, r - 3, 0x5070A0);
        for i in 0..12 {
            let (s, c) = sin_cos(i * 64 / 12);
            g.line(cx + s * (r - 12) / 1000, cy - c * (r - 12) / 1000, cx + s * (r - 4) / 1000, cy - c * (r - 4) / 1000, 0xFFFFFF);
        }
        let (s, c) = sin_cos(t / 4);
        g.line(cx, cy, cx + s * (r - 10) / 1000, cy - c * (r - 10) / 1000, 0xFF6060);
        let (s, c) = sin_cos(t / 48);
        g.line(cx, cy, cx + s * (r * 6 / 10) / 1000, cy - c * (r * 6 / 10) / 1000, 0xFFFFFF);
        g.fill_circle(cx, cy, 5, 0xFFD060);
    }

    fn draw_ball(g: &mut Gfx, x: i32, y: i32) {
        g.fill_circle(x + 4, y + 6, BALL_R, 0x050810); // sombra
        g.fill_circle(x, y, BALL_R, 0xFFA040);
        g.fill_circle(x - 7, y - 7, 7, 0xFFE0A0);
    }

    /// Rodapé com as medidas e, por 15 s depois de um Bench, o resultado dele logo acima.
    fn draw_footer(g: &mut Gfx, l: &Layout, info: &str, bench: Option<&str>) {
        g.fill_rect(0, l.h - l.foot, l.w, l.foot, 0x7CD992);
        g.text(8, l.h - l.foot + 6, 2, info, BG, TRANSPARENT);
        g.text(l.w - Gfx::text_width(ulib::hud::VERSION, 1) - 8, l.h - l.foot + 10, 1, ulib::hud::VERSION, BG, TRANSPARENT);
        if let Some(b) = bench {
            g.fill_rect(0, l.h - l.foot - 28, l.w, 28, 0x1C2A44);
            g.text(8, l.h - l.foot - 22, 2, b, 0xFFE0A0, TRANSPARENT);
        }
    }

    fn toggle_mode(&mut self) {
        self.partial = !self.partial;
        self.static_drawn = false;
        self.clock_step = i32::MIN;
        self.report_at = 0; // atualiza o rodapé e o log na hora
    }

    fn frame(&mut self) {
        let t0 = ticks();
        let (partial, static_drawn, t) = (self.partial, self.static_drawn, self.t);
        let Some(g) = self.g.as_mut() else { return };
        let l = Layout::new(g.width as i32, g.height as i32);
        let mut footer_dirty = self.info_dirty;

        if !partial || !static_drawn {
            Self::draw_static(g, &l);
            self.static_drawn = partial;
            footer_dirty = true;
        }

        // Relógio: no modo parcial só redesenha quando o ponteiro anda (1 vez a cada 4 quadros).
        if !partial || self.clock_step != t / 4 {
            Self::draw_clock(g, &l, t);
            self.clock_step = t / 4;
        }

        // Bolinha: no modo parcial apaga só a área onde estava e desenha na nova posição.
        let (bx0, by0, bx1, by1) = l.box_;
        let old = (self.ball.0, self.ball.1);
        let b = &mut self.ball;
        b.0 += b.2 * self.speed;
        b.1 += b.3 * self.speed;
        let m = BALL_R + 8; // a bolinha e a sombra ficam sempre dentro da borda da caixa
        if b.0 < bx0 + m || b.0 > bx1 - m {
            b.2 = -b.2;
            b.0 = b.0.clamp(bx0 + m, bx1 - m);
        }
        if b.1 < by0 + m || b.1 > by1 - m {
            b.3 = -b.3;
            b.1 = b.1.clamp(by0 + m, by1 - m);
        }
        let new = (b.0, b.1);
        if partial {
            // Área da bolinha (com a sombra) na posição antiga: volta a cor da caixa, sem pisar na borda.
            let (ex0, ey0) = ((old.0 - BALL_R - 1).max(bx0 + 1), (old.1 - BALL_R - 1).max(by0 + 1));
            let (ex1, ey1) = ((old.0 + BALL_R + 6).min(bx1 - 1), (old.1 + BALL_R + 8).min(by1 - 1));
            g.fill_rect(ex0, ey0, ex1 - ex0, ey1 - ey0, BOX_COLOR);
        } else {
            g.fill_rect(bx0, by0, bx1 - bx0, by1 - by0, BOX_COLOR);
            g.rect(bx0, by0, bx1 - bx0, by1 - by0, 0x7CD992);
        }
        Self::draw_ball(g, new.0, new.1);

        if !partial || footer_dirty {
            let bench = (ulib::uptime_ms() < self.bench_until).then_some(self.bench.as_str());
            Self::draw_footer(g, &l, self.info.as_str(), bench);
            self.info_dirty = false;
        }
        let draw = ticks().saturating_sub(t0);

        // Mede o present (a escrita na tela) separado do desenho (CPU, back buffer).
        let t1 = ticks();
        if let Some(g) = self.g.as_mut() {
            g.present();
        }
        self.present_ticks += ticks().saturating_sub(t1);
        self.draw_ticks += draw;
        self.frames += 1;
        self.total_frames += 1;
    }

    /// Teste de velocidade da tela: 10 telas inteiras e depois 200 quadradinhos 100x100.
    fn run_bench(&mut self) {
        let Some(g) = self.g.as_mut() else { return };
        let (w, h) = (g.width as u64, g.height as u64);
        let f = tick_freq().max(1);
        let t0 = ticks();
        for i in 0..10u32 {
            g.clear(0x202020 + i * 0x0A0A0A);
            g.present();
        }
        let full = ticks().saturating_sub(t0).max(1);
        let t1 = ticks();
        for i in 0..200u32 {
            g.fill_rect(300, 300, 100, 100, 0x203040 + i);
            g.present();
        }
        let small = ticks().saturating_sub(t1).max(1);
        let full_us = full * 1_000_000 / f / 10; // por tela
        let small_us = small * 1_000_000 / f / 200; // por quadradinho
        let mbps = w * h * 4 * 10 * f / full / 1_000_000;
        self.bench.clear();
        let _ = write!(
            self.bench,
            "BENCH tela {}x{}: {}.{} ms por tela cheia = {} MB/s | 100x100: {} us",
            w,
            h,
            full_us / 1000,
            full_us % 1000 / 100,
            mbps,
            small_us
        );
        println!("[gfxdemo] {}", self.bench.as_str());
        self.bench_until = ulib::uptime_ms() + 15_000;
        self.static_drawn = false; // o teste sujou a tela: redesenha a cena
        self.clock_step = i32::MIN;
        self.info_dirty = true;
    }

    /// A cada segundo: quadros por segundo, tempo de desenho e de present (na tela e na UART).
    fn update_stats(&mut self, now: u64) {
        if now.saturating_sub(self.report_at) < 1000 {
            return;
        }
        self.report_at = now;
        if self.bench_until != 0 && now >= self.bench_until {
            self.bench_until = 0; // o resultado do Bench sai da tela: redesenha a cena
            self.static_drawn = false;
            self.clock_step = i32::MIN;
        }
        if self.frames > 0 {
            let f = tick_freq().max(1) * self.frames as u64;
            self.draw_us = self.draw_ticks * 1_000_000 / f;
            self.present_us = self.present_ticks * 1_000_000 / f;
        }
        let mode = if self.partial { "parcial" } else { "tela cheia" };
        self.info.clear();
        let _ = write!(
            self.info,
            "{} fps | desenho {}.{} ms | present {}.{} ms | {} (m)",
            self.frames,
            self.draw_us / 1000,
            self.draw_us % 1000 / 100,
            self.present_us / 1000,
            self.present_us % 1000 / 100,
            mode
        );
        println!(
            "[gfxdemo] {} quadros/s, desenho {} us, present {} us, redesenho {}",
            self.frames, self.draw_us, self.present_us, mode
        );
        self.frames = 0;
        self.draw_ticks = 0;
        self.present_ticks = 0;
        self.info_dirty = true;
    }
}

impl App for Demo {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn on_press(&mut self, pos: usize) {
        match pos {
            POS_MODE => self.toggle_mode(),
            POS_BENCH => self.bench_requested = true,
            _ => {}
        }
    }
    fn idle_ms(&self) -> u64 {
        5
    }
    fn on_start(&mut self) {
        match Gfx::open() {
            Ok(g) => {
                println!("[gfxdemo] modo grafico {}x{}", g.width, g.height);
                let l = Layout::new(g.width as i32, g.height as i32);
                self.ball = ((l.box_.0 + l.box_.2) / 2, (l.box_.1 + l.box_.3) / 2, 3, 2);
                self.g = Some(g);
            }
            Err(e) => {
                println!("[gfxdemo] ERRO: {e}");
                self.error = Some(e);
            }
        }
        self.started = ulib::uptime_ms();
        self.report_at = self.started;
    }
    fn wants_exit(&self) -> bool {
        self.error.is_some()
    }
    fn on_char(&mut self, c: u8) {
        match c {
            b' ' => self.paused = !self.paused,
            b'+' | b'=' => self.speed = (self.speed + 1).min(8),
            b'-' => self.speed = (self.speed - 1).max(1),
            b'm' | b'M' => self.toggle_mode(),
            b'b' | b'B' => self.bench_requested = true,
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        let now = ulib::uptime_ms();
        if self.g.is_none() {
            return false;
        }
        if self.bench_requested {
            self.bench_requested = false;
            self.run_bench();
            return true;
        }
        if now.saturating_sub(self.last) < FRAME_MS {
            return false;
        }
        self.last = now;
        if !self.paused {
            self.t += 1;
        }
        self.frame();
        self.update_stats(now);
        true
    }
    fn on_exit(&mut self) {
        let ms = ulib::uptime_ms().saturating_sub(self.started).max(1);
        println!("[gfxdemo] {} quadros em {} ms", self.total_frames, ms);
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
        ball: (0, 0, 3, 2),
        last: 0,
        started: 0,
        partial: true,
        static_drawn: false,
        clock_step: i32::MIN,
        frames: 0,
        total_frames: 0,
        draw_ticks: 0,
        present_ticks: 0,
        report_at: 0,
        draw_us: 0,
        present_us: 0,
        info: Text::new(),
        info_dirty: true,
        bench: Text::new(),
        bench_until: 0,
        bench_requested: false,
    });
}
