//! showcase: demos gráficas para mostrar o que o Pi 500 faz, tudo por SOFTWARE (sem GPU) e em
//! inteiros (os programas do LeanOS são softfloat), desenhando direto no buffer da biblioteca
//! compartilhada /LIB/GFX:
//!
//! - **F1 Plasma**: o clássico da demoscene, tela inteira, uma paleta que gira.
//! - **F2 Fractal**: Mandelbrot em ponto fixo com zoom contínuo (vai e volta pelo vale dos cavalos-marinhos).
//!   A resolução se ajusta sozinha para manter a fluidez (o rodapé mostra 1:N).
//! - **F3 Partículas**: centenas de milhares de partículas atraídas por 3 corpos em órbita, com rastro.
//! - F4/F5 = mais/menos (velocidade, zoom ou número de partículas), F6 pausa; F1..F6 são as teclas 1..6
//!   do D6, e no teclado também `1`/`2`/`3`, `+`/`-`, espaço. Menu (D6), `q` ou Shift+F3 sai.
//!
//! O topo mostra quadros por segundo e o custo do RENDER (a conta) e do PRESENT (a escrita na tela).
//!
//! A linha abaixo é o que leva a biblioteca ao kernel e ao cartão.
//@ usa: gfx
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::fmt::Write;
use ulib::app::{self, App};
use ulib::gfx::{Gfx, TRANSPARENT};
use ulib::println;
use ulib::text::Text;
use ulib::util::{tick_freq, ticks};

ulib::entry!(main);

const ICONS: [(usize, &[u8]); 6] = [
    (0, ulib::icon!("showcase/k0")),
    (1, ulib::icon!("showcase/k1")),
    (2, ulib::icon!("showcase/k2")),
    (3, ulib::icon!("showcase/k3")),
    (4, ulib::icon!("showcase/k4")),
    (5, ulib::icon!("showcase/k5")),
];

/// ~60 quadros por segundo (o tick do kernel é de 10 ms: na prática uns 50).
const FRAME_MS: u64 = 16;
const MAXP: usize = 1 << 20; // até ~1 milhão de partículas
const MAXW: usize = 1920;
const MAXH: usize = 1080;

// ------------------------------------------------------------------ memória grande (.bss)

struct Big<T>(UnsafeCell<T>);
// O programa tem uma thread só.
unsafe impl<T> Sync for Big<T> {}

struct Parts {
    x: [i32; MAXP], // posição e velocidade em Q16 (pixels * 65536)
    y: [i32; MAXP],
    vx: [i32; MAXP],
    vy: [i32; MAXP],
}

struct Tables {
    sin: [i32; 256], // seno em 256 passos por volta, escala 1000
    pal: [u32; 256], // paleta do plasma e do fractal
    heat: [u32; 256], // paleta de calor das partículas
    frac: [i64; 32], // 2^(-i/32) em Q30
}

static PARTS: Big<Parts> = Big(UnsafeCell::new(Parts { x: [0; MAXP], y: [0; MAXP], vx: [0; MAXP], vy: [0; MAXP] }));
static HEAT: Big<[u8; (MAXW / 2) * (MAXH / 2)]> = Big(UnsafeCell::new([0; (MAXW / 2) * (MAXH / 2)]));
static TABLES: Big<Tables> =
    Big(UnsafeCell::new(Tables { sin: [0; 256], pal: [0; 256], heat: [0; 256], frac: [0; 32] }));
static RNG: Big<u32> = Big(UnsafeCell::new(0x1234_5678));

fn parts() -> &'static mut Parts {
    unsafe { &mut *PARTS.0.get() }
}
fn heat() -> &'static mut [u8; (MAXW / 2) * (MAXH / 2)] {
    unsafe { &mut *HEAT.0.get() }
}
fn tab() -> &'static mut Tables {
    unsafe { &mut *TABLES.0.get() }
}
fn rand() -> u32 {
    let r = unsafe { &mut *RNG.0.get() };
    *r ^= *r << 13;
    *r ^= *r >> 17;
    *r ^= *r << 5;
    *r
}

/// Monta as tabelas (seno, paletas, potências de 2). Só inteiros.
fn init_tables() {
    const SIN64: [i32; 64] = [
        0, 98, 195, 290, 383, 471, 556, 634, 707, 773, 831, 882, 924, 957, 981, 995, 1000, 995, 981, 957, 924, 882, 831,
        773, 707, 634, 556, 471, 383, 290, 195, 98, 0, -98, -195, -290, -383, -471, -556, -634, -707, -773, -831, -882,
        -924, -957, -981, -995, -1000, -995, -981, -957, -924, -882, -831, -773, -707, -634, -556, -471, -383, -290,
        -195, -98,
    ];
    let t = tab();
    for i in 0..256 {
        let (a, b) = (SIN64[i >> 2], SIN64[((i >> 2) + 1) & 63]);
        t.sin[i] = a + (b - a) * (i as i32 & 3) / 4;
    }
    for i in 0..256 {
        let ch = |ph: usize| (128 + t.sin[(i + ph) & 255] * 127 / 1000) as u32;
        t.pal[i] = ch(0) << 16 | ch(85) << 8 | ch(170);
    }
    // Calor: preto -> azul -> magenta -> laranja -> branco.
    let stops: [(u32, u32, u32); 5] = [(0, 0, 0), (20, 20, 160), (190, 30, 140), (255, 150, 30), (255, 255, 230)];
    for i in 0..256usize {
        let seg = (i * 4 / 256).min(3);
        let (a, b) = (stops[seg], stops[seg + 1]);
        let f = (i * 4 - seg * 256) as u32; // 0..255 dentro do trecho
        let mix = |p: u32, q: u32| (p * (255 - f) + q * f) / 255;
        t.heat[i] = mix(a.0, b.0) << 16 | mix(a.1, b.1) << 8 | mix(a.2, b.2);
    }
    t.frac[0] = 1 << 30;
    for i in 1..32 {
        t.frac[i] = (t.frac[i - 1] * 1_050_733_751) >> 30; // 2^(-1/32) em Q30
    }
}

// ------------------------------------------------------------------ efeito 1: plasma

fn plasma(px: &mut [u32], w: usize, h: usize, t: u32) {
    let tb = tab();
    let mut cols = [0i32; MAXW];
    for x in 0..w {
        cols[x] = tb.sin[(x * 5 + t as usize * 3) & 255] + tb.sin[(x * 3 + 256 - (t as usize * 2 & 255)) & 255];
    }
    for y in 0..h {
        let ry = tb.sin[(y * 4 + t as usize * 5) & 255] + tb.sin[(y * 2 + 256 - (t as usize & 255)) & 255];
        let row = &mut px[y * w..y * w + w];
        for x in 0..w {
            let v = cols[x] + ry + tb.sin[((x + y) / 2 + t as usize * 2) & 255] + tb.sin[(x + 256 * 4 - y) / 3 & 255];
            row[x] = tb.pal[(((v >> 4) as u32).wrapping_add(t * 2)) as usize & 255];
        }
    }
}

// ------------------------------------------------------------------ efeito 2: Mandelbrot

/// Centro do zoom (vale dos cavalos-marinhos) em Q28.
const CX: i64 = (-743_643_887_037_151i128 * (1i128 << 28) / 1_000_000_000_000_000i128) as i64;
const CY: i64 = (131_825_904_205_330i128 * (1i128 << 28) / 1_000_000_000_000_000i128) as i64;
const Z_MAX: u32 = 14 * 32; // 14 oitavas de zoom (cada 32 passos = 2x)

fn inside_main(cr: i64, ci: i64) -> bool {
    // Cardioide e bulbo principais: pontos que nunca escapam (poupa as piores iterações).
    let xq = cr - (1 << 26);
    let q = ((xq * xq) >> 28) + ((ci * ci) >> 28);
    if ((q * (q + xq)) >> 28) <= ((ci * ci) >> 30) {
        return true;
    }
    let xp = cr + (1 << 28);
    ((xp * xp) >> 28) + ((ci * ci) >> 28) <= (1 << 28) / 16
}

fn mandel_iter(cr: i64, ci: i64, max: u32) -> u32 {
    if inside_main(cr, ci) {
        return max;
    }
    let (mut zr, mut zi) = (0i64, 0i64);
    for i in 0..max {
        let (zr2, zi2) = ((zr * zr) >> 28, (zi * zi) >> 28);
        if zr2 + zi2 > 4 << 28 {
            return i;
        }
        zi = ((zr * zi) >> 27) + ci;
        zr = zr2 - zi2 + cr;
    }
    max
}

/// Desenha o fractal na escala 1:`s` (cada ponto calculado vira um bloco s x s). Retorna as iterações máximas.
fn mandelbrot(px: &mut [u32], w: usize, h: usize, z: u32, s: usize, t: u32) -> u32 {
    let tb = tab();
    // meia-largura da janela: 1,5 / 2^(z/32)
    let half = (((3i64 << 27) * tb.frac[(z % 32) as usize]) >> 30) >> (z / 32);
    let step = 2 * half / w as i64 * s as i64; // distância entre pontos calculados
    let max = 64 + z / 2;
    let (cw, ch) = (w.div_ceil(s), h.div_ceil(s));
    let mut line = [0u32; MAXW];
    for j in 0..ch {
        let ci = CY - half * h as i64 / w as i64 + j as i64 * step;
        for i in 0..cw {
            let it = mandel_iter(CX - half + i as i64 * step, ci, max);
            line[i] = if it >= max { 0 } else { tb.pal[(it * 7 + t) as usize & 255] };
        }
        for dy in 0..s {
            let y = j * s + dy;
            if y >= h {
                break;
            }
            let row = &mut px[y * w..y * w + w];
            for i in 0..cw {
                let x0 = i * s;
                row[x0..(x0 + s).min(w)].fill(line[i]);
            }
        }
    }
    max
}

// ------------------------------------------------------------------ efeito 3: partículas

fn spawn(p: &mut Parts, i: usize, w: i32, h: i32) {
    p.x[i] = ((rand() % w as u32) as i32) << 16;
    p.y[i] = ((rand() % h as u32) as i32) << 16;
    p.vx[i] = (rand() % 131072) as i32 - 65536;
    p.vy[i] = (rand() % 131072) as i32 - 65536;
}

/// Anda as partículas um quadro e desenha o calor no buffer (escala 2x2). Retorna nada.
fn particles(px: &mut [u32], w: usize, h: usize, n: usize, t: u32) {
    let tb = tab();
    let p = parts();
    let (hw, hh) = (w / 2, h / 2);
    let hm = &mut heat()[..hw * hh];
    // 3 corpos em órbita (Q16).
    let mut at = [(0i32, 0i32); 3];
    for (k, a) in at.iter_mut().enumerate() {
        let ph = k * 85;
        let sx = tb.sin[(t as usize * 3 + ph) & 255];
        let sy = tb.sin[(t as usize * 4 + ph * 2 + 64) & 255];
        *a = (((w as i32 / 2 + sx * (w as i32 / 3) / 1000) << 16), ((h as i32 / 2 + sy * (h as i32 / 3) / 1000) << 16));
    }
    // Rastro: o calor antigo esmaece.
    for v in hm.iter_mut() {
        *v = v.saturating_sub((*v >> 3) + 1);
    }
    let (wq, hq) = ((w as i32) << 16, (h as i32) << 16);
    const K: i64 = 256 * 160; // força ~ 1/r
    for i in 0..n {
        let (mut x, mut y, mut vx, mut vy) = (p.x[i], p.y[i], p.vx[i], p.vy[i]);
        for a in &at {
            let (dx, dy) = ((a.0 - x) as i64, (a.1 - y) as i64);
            let d2 = ((dx >> 12) * (dx >> 12) + (dy >> 12) * (dy >> 12)) + 96; // pixels^2 * 256 (+ suavização)
            vx += (dx * K / d2 >> 8) as i32;
            vy += (dy * K / d2 >> 8) as i32;
        }
        vx -= vx >> 8; // um pouco de atrito
        vy -= vy >> 8;
        x += vx;
        y += vy;
        if x < 0 || y < 0 || x >= wq || y >= hq {
            spawn(p, i, w as i32, h as i32);
            continue;
        }
        p.x[i] = x;
        p.y[i] = y;
        p.vx[i] = vx;
        p.vy[i] = vy;
        let cell = (y >> 17) as usize * hw + (x >> 17) as usize;
        hm[cell] = hm[cell].saturating_add(10); // pouco calor por partícula: o fundo fica escuro, os aglomerados acendem
    }
    // Calor -> cor, em blocos 2x2.
    for cy in 0..hh {
        let (r0, r1) = (cy * 2 * w, (cy * 2 + 1) * w);
        for cx in 0..hw {
            let c = tb.heat[hm[cy * hw + cx] as usize];
            px[r0 + cx * 2] = c;
            px[r0 + cx * 2 + 1] = c;
            px[r1 + cx * 2] = c;
            px[r1 + cx * 2 + 1] = c;
        }
    }
}

// ------------------------------------------------------------------ o app

#[derive(Clone, Copy, PartialEq)]
enum Fx {
    Plasma,
    Fractal,
    Particles,
}

struct Show {
    g: Option<Gfx>,
    hud: ulib::hud::Hud,
    error: Option<&'static str>,
    fx: Fx,
    paused: bool,
    t: u32,
    last: u64,
    // plasma
    speed: u32,
    // fractal
    z: u32,
    zdir: i32,
    scale: usize,
    iters: u32,
    // partículas
    n: usize,
    // medidas
    frames: u32,
    render_ticks: u64,
    present_ticks: u64,
    report_at: u64,
    fps: u32,
    render_us: u64,
    present_us: u64,
}

impl Show {
    fn select(&mut self, fx: Fx) {
        self.fx = fx;
        if fx == Fx::Particles {
            if let Some(g) = &self.g {
                let p = parts();
                for i in 0..self.n {
                    spawn(p, i, g.width as i32, g.height as i32);
                }
                heat().fill(0);
            }
        }
        self.report_at = 0;
    }

    fn plus_minus(&mut self, up: bool) {
        match self.fx {
            Fx::Plasma | Fx::Fractal => {
                self.speed = if up { (self.speed + 1).min(8) } else { self.speed.saturating_sub(1).max(1) };
            }
            Fx::Particles => {
                let old = self.n;
                self.n = if up { (self.n * 2).min(MAXP) } else { (self.n / 2).max(4096) };
                if let Some(g) = &self.g {
                    let p = parts();
                    for i in old.min(self.n)..self.n {
                        spawn(p, i, g.width as i32, g.height as i32);
                    }
                }
            }
        }
    }

    fn frame(&mut self) {
        let Some(g) = self.g.as_mut() else { return };
        let (w, h) = (g.width as usize, g.height as usize);
        let t0 = ticks();
        let t = self.t;
        {
            let px = g.buffer();
            match self.fx {
                Fx::Plasma => plasma(px, w, h, t),
                Fx::Fractal => self.iters = mandelbrot(px, w, h, self.z, self.scale, t),
                Fx::Particles => particles(px, w, h, self.n, t),
            }
        }
        g.mark_all();
        let render = ticks().saturating_sub(t0);

        // Cabeçalho e rodapé (texto por cima do desenho).
        let (name, extra) = match self.fx {
            Fx::Plasma => ("PLASMA", Text::<48>::new()),
            Fx::Fractal => {
                let mut e = Text::<48>::new();
                let _ = write!(e, "zoom x{} | iter {} | 1:{}", 1u64 << (self.z / 32), self.iters, self.scale);
                ("MANDELBROT", e)
            }
            Fx::Particles => {
                let mut e = Text::<48>::new();
                let per_s = self.n as u64 * self.fps as u64;
                let _ = write!(e, "{} particulas | {}.{} M/s", self.n, per_s / 1_000_000, per_s % 1_000_000 / 100_000);
                ("PARTICULAS", e)
            }
        };
        let mut head = Text::<128>::new();
        let _ = write!(
            head,
            " {name} | {} fps | render {}.{} ms | present {}.{} ms | {} ",
            self.fps,
            self.render_us / 1000,
            self.render_us % 1000 / 100,
            self.present_us / 1000,
            self.present_us % 1000 / 100,
            extra.as_str()
        );
        g.fill_rect(0, 0, w as i32, 24, 0x101828);
        g.text(4, 4, 2, head.as_str(), 0x7CD992, TRANSPARENT);
        g.fill_rect(0, h as i32 - 22, w as i32, 22, 0x101828);
        g.text(4, h as i32 - 18, 2, "F1 plasma | F2 fractal | F3 particulas | F4 + | F5 - | F6 pausa | h painel | q sai", 0xC0C8D8, TRANSPARENT);

        self.hud.draw(g);
        let t1 = ticks();
        g.present();
        let present = ticks().saturating_sub(t1);

        self.render_ticks += render;
        self.present_ticks += present;
        self.frames += 1;

        // Animação.
        if !self.paused {
            match self.fx {
                Fx::Plasma => self.t = self.t.wrapping_add(self.speed),
                Fx::Fractal => {
                    self.t = self.t.wrapping_add(1);
                    let zs = self.speed * 2;
                    if self.zdir > 0 {
                        self.z += zs;
                        if self.z >= Z_MAX {
                            self.z = Z_MAX;
                            self.zdir = -1;
                        }
                    } else if self.z > zs {
                        self.z -= zs;
                    } else {
                        self.z = 0;
                        self.zdir = 1;
                    }
                }
                Fx::Particles => self.t = self.t.wrapping_add(1),
            }
        }
        // Resolução do fractal: mantém uns 20 ms de conta por quadro.
        if self.fx == Fx::Fractal {
            let ms = render * 1000 / tick_freq().max(1);
            if ms > 24 && self.scale < 8 {
                self.scale *= 2;
            } else if ms < 8 && self.scale > 1 {
                self.scale /= 2;
            }
        }
    }

    fn update_stats(&mut self, now: u64) {
        if now.saturating_sub(self.report_at) < 1000 {
            return;
        }
        self.report_at = now;
        if self.frames > 0 {
            let f = tick_freq().max(1) * self.frames as u64;
            self.render_us = self.render_ticks * 1_000_000 / f;
            self.present_us = self.present_ticks * 1_000_000 / f;
        }
        self.fps = self.frames;
        let name = match self.fx {
            Fx::Plasma => "plasma",
            Fx::Fractal => "fractal",
            Fx::Particles => "particulas",
        };
        println!(
            "[showcase] {name}: {} quadros/s, render {} us, present {} us (resolucao 1:{}, {} particulas)",
            self.fps, self.render_us, self.present_us, self.scale, self.n
        );
        self.frames = 0;
        self.render_ticks = 0;
        self.present_ticks = 0;
    }
}

impl App for Show {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn idle_ms(&self) -> u64 {
        5
    }
    fn on_start(&mut self) {
        init_tables();
        match Gfx::open() {
            Ok(g) => {
                println!("[showcase] modo grafico {}x{}", g.width, g.height);
                self.g = Some(g);
                self.select(Fx::Plasma);
            }
            Err(e) => {
                println!("[showcase] ERRO: {e}");
                self.error = Some(e);
            }
        }
        self.report_at = ulib::uptime_ms();
    }
    fn wants_exit(&self) -> bool {
        self.error.is_some()
    }
    /// Teclas do D6 (e as F1..F12 do teclado, que o framework converte): 1..3 efeitos, 4/5 mais/menos, 6 pausa.
    fn on_press(&mut self, pos: usize) {
        match pos {
            0 => self.select(Fx::Plasma),
            1 => self.select(Fx::Fractal),
            2 => self.select(Fx::Particles),
            3 => self.plus_minus(true),
            4 => self.plus_minus(false),
            5 => self.paused = !self.paused,
            _ => {}
        }
    }
    fn on_char(&mut self, c: u8) {
        match c {
            b'1' => self.on_press(0),
            b'2' => self.on_press(1),
            b'3' => self.on_press(2),
            b'+' | b'=' => self.on_press(3),
            b'-' => self.on_press(4),
            b' ' => self.on_press(5),
            b'h' | b'H' => self.hud.toggle(),
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        let now = ulib::uptime_ms();
        if self.g.is_none() || now.saturating_sub(self.last) < FRAME_MS {
            return false;
        }
        self.last = now;
        self.frame();
        self.update_stats(now);
        true
    }
    fn on_exit(&mut self) {
        println!("[showcase] fim");
        self.g = None; // Drop: sai do modo gráfico e o console volta a desenhar
    }
}

fn main() {
    app::run(&mut Show {
        g: None,
        hud: ulib::hud::Hud::new(),
        error: None,
        fx: Fx::Plasma,
        paused: false,
        t: 0,
        last: 0,
        speed: 2,
        z: 0,
        zdir: 1,
        scale: 4,
        iters: 0,
        n: 1 << 18,
        frames: 0,
        render_ticks: 0,
        present_ticks: 0,
        report_at: 0,
        fps: 0,
        render_us: 0,
        present_us: 0,
    });
}
