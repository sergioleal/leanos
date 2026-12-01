//! raytrace: ray tracer em tempo real (3 esferas espelhadas, chão xadrez, sombras e reflexos) renderizado em
//! software, em inteiros (ponto fixo Q14), com THREADS: **F1..F4 escolhem 1 a 4 threads** (a principal mais até 3
//! no mesmo processo, uma por núcleo) para ver o desempenho crescer com os núcleos. O rodapé mostra os milhões de
//! pixels por segundo de cada contagem de threads que você já experimentou e o ganho sobre 1 thread.
//!
//! F5 pausa o movimento, F6 liga/desliga a resolução automática (1:N: a imagem é calculada em blocos N x N para
//! manter a fluidez; o desempenho em Mpix/s não depende disso). `q` ou Menu sai.
//!
//! A linha abaixo é o que leva a biblioteca ao kernel e ao cartão.
//@ usa: gfx
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::fmt::Write;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use ulib::app::{self, App};
use ulib::gfx::{Gfx, TRANSPARENT};
use ulib::println;
use ulib::text::Text;
use ulib::thread::{self, Stack};
use ulib::util::{tick_freq, ticks};

ulib::entry!(main);

const ICONS: [(usize, &[u8]); 6] = [
    (0, ulib::icon!("raytrace/k0")),
    (1, ulib::icon!("raytrace/k1")),
    (2, ulib::icon!("raytrace/k2")),
    (3, ulib::icon!("raytrace/k3")),
    (4, ulib::icon!("raytrace/k4")),
    (5, ulib::icon!("raytrace/k5")),
];

const Q: i64 = 1 << 14; // ponto fixo Q14: 1,0 = 16384
const MAX_THREADS: usize = 4;
const WORKERS: usize = MAX_THREADS - 1;

// ------------------------------------------------------------------ vetores em ponto fixo

#[derive(Clone, Copy, Default)]
struct V {
    x: i64,
    y: i64,
    z: i64,
}

#[inline(always)]
fn v(x: i64, y: i64, z: i64) -> V {
    V { x, y, z }
}
#[inline(always)]
fn add(a: V, b: V) -> V {
    v(a.x + b.x, a.y + b.y, a.z + b.z)
}
#[inline(always)]
fn sub(a: V, b: V) -> V {
    v(a.x - b.x, a.y - b.y, a.z - b.z)
}
#[inline(always)]
fn scale(a: V, k: i64) -> V {
    v(a.x * k >> 14, a.y * k >> 14, a.z * k >> 14)
}
#[inline(always)]
fn dot(a: V, b: V) -> i64 {
    (a.x * b.x + a.y * b.y + a.z * b.z) >> 14
}
#[inline(always)]
fn cross(a: V, b: V) -> V {
    v((a.y * b.z - a.z * b.y) >> 14, (a.z * b.x - a.x * b.z) >> 14, (a.x * b.y - a.y * b.x) >> 14)
}

/// Raiz quadrada inteira (Newton a partir de uma estimativa por cima). A estimativa já é um passo de Newton
/// a partir da potência de 2 mais próxima (só deslocamentos, sem divisão): erro de no máximo 25%, então
/// o laço termina em 3 ou 4 divisões em vez de 5 ou 6. O resultado é o mesmo (piso da raiz).
#[inline(always)]
fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let e = (63 - n.leading_zeros()) / 2; // 2^e <= sqrt(n) < 2^(e+1)
    let mut x = ((1i64 << e) + (n >> e)) >> 1;
    loop {
        let y = (x + n / x) >> 1;
        if y >= x {
            return x;
        }
        x = y;
    }
}
#[inline(always)]
fn len(a: V) -> i64 {
    isqrt(dot(a, a) << 14)
}
#[inline(always)]
fn norm(a: V) -> V {
    // Uma divisão só (o inverso em Q28) em vez de três; erro < 0,01% do vetor unitário.
    let inv = (1i64 << 28) / len(a).max(1);
    v(a.x * inv >> 14, a.y * inv >> 14, a.z * inv >> 14)
}

// ------------------------------------------------------------------ cena

#[derive(Clone, Copy, Default)]
struct Sphere {
    c: V,
    r: i64,
    r2: i64,
    inv_r: i64, // Q28 / r: para normalizar sem dividir por pixel
    color: [i64; 3],
    refl: i64, // Q14
}

struct Scene {
    w: usize,
    h: usize,
    scale: usize,
    cam: V,
    f: V,
    r: V,
    u: V,
    spheres: [Sphere; 3],
    light: V,
}

struct Big<T>(UnsafeCell<T>);
// Escrito só pela thread principal entre quadros; lido pelas outras depois do `Acquire` do número do quadro.
unsafe impl<T> Sync for Big<T> {}

static SCENE: Big<Scene> = Big(UnsafeCell::new(Scene {
    w: 0,
    h: 0,
    scale: 4,
    cam: V { x: 0, y: 0, z: 0 },
    f: V { x: 0, y: 0, z: 0 },
    r: V { x: 0, y: 0, z: 0 },
    u: V { x: 0, y: 0, z: 0 },
    spheres: [Sphere { c: V { x: 0, y: 0, z: 0 }, r: 0, r2: 0, inv_r: 0, color: [0; 3], refl: 0 }; 3],
    light: V { x: 0, y: 0, z: 0 },
}));
fn scene() -> &'static mut Scene {
    unsafe { &mut *SCENE.0.get() }
}

// Sincronização entre as threads: número do quadro, quantas participam, quantas terminaram, buffer de saída.
static FRAME: AtomicU32 = AtomicU32::new(0);
static ACTIVE: AtomicUsize = AtomicUsize::new(1);
static DONE: AtomicU32 = AtomicU32::new(0);
/// Próxima linha ainda não pega por nenhuma thread (fila dinâmica: quem acaba primeiro pega mais linhas).
static NEXT_ROW: AtomicUsize = AtomicUsize::new(0);
/// Diagnóstico por thread (0 = principal): núcleo em que rodou no último quadro e quantas linhas pegou.
static CORE_OF: [AtomicU32; MAX_THREADS] = [const { AtomicU32::new(0) }; MAX_THREADS];
static ROWS_OF: [AtomicU32; MAX_THREADS] = [const { AtomicU32::new(0) }; MAX_THREADS];
static QUIT: AtomicU32 = AtomicU32::new(0);
static OUT_PTR: AtomicUsize = AtomicUsize::new(0);
static STACKS: [Stack<65536>; WORKERS] = [const { Stack::new() }; WORKERS];

#[inline(always)]
fn sky(d: V) -> [i64; 3] {
    let l = ((d.x.abs() + d.y.abs() + d.z.abs()) * 10 / 17).max(1);
    let t = (d.y * Q / l).clamp(0, Q); // 0 no horizonte, 1 em cima
    let mix = |a: i64, b: i64| (a * (Q - t) + b * t) >> 14;
    [mix(190, 60), mix(215, 110), mix(255, 200)]
}

/// Interseção de um raio (origem `o`, direção `d`, não normalizada) com uma esfera: t em Q14 ou None.
#[inline(always)]
fn hit_sphere(o: V, d: V, a: i64, s: &Sphere) -> Option<i64> {
    let oc = sub(o, s.c);
    let b = dot(d, oc);
    let c = dot(oc, oc) - s.r2;
    if b >= 0 && c > 0 {
        return None; // fora da esfera e se afastando dela: as duas raízes são negativas
    }
    let disc = b * b - a * c;
    if disc <= 0 {
        return None;
    }
    let t = ((-b - isqrt(disc)) << 14) / a;
    (t > 200).then_some(t)
}

enum Obj {
    Sphere(usize),
    Floor,
}

#[inline(always)]
fn nearest(sc: &Scene, o: V, d: V) -> Option<(i64, Obj)> {
    let mut best: Option<(i64, Obj)> = None;
    let a = dot(d, d).max(1); // igual para as três esferas
    for (i, s) in sc.spheres.iter().enumerate() {
        if let Some(t) = hit_sphere(o, d, a, s) {
            if best.as_ref().is_none_or(|b| t < b.0) {
                best = Some((t, Obj::Sphere(i)));
            }
        }
    }
    if d.y < 0 {
        let t = (o.y << 14) / -d.y;
        if t > 200 && best.as_ref().is_none_or(|b| t < b.0) {
            best = Some((t, Obj::Floor));
        }
    }
    best
}

/// Cor (0xRRGGBB) do raio `(o, d)`: luz difusa, sombra e até 2 reflexos.
fn trace(sc: &Scene, mut o: V, mut d: V) -> u32 {
    let mut acc = [0i64; 3]; // 0..255 * Q
    let mut weight = Q;
    for depth in 0..3 {
        let Some((t, obj)) = nearest(sc, o, d) else {
            let s = sky(d);
            for k in 0..3 {
                acc[k] += weight * s[k];
            }
            break;
        };
        let p = add(o, scale(d, t));
        let (n, base, refl) = match obj {
            Obj::Sphere(i) => {
                let s = &sc.spheres[i];
                (v((p.x - s.c.x) * s.inv_r >> 14, (p.y - s.c.y) * s.inv_r >> 14, (p.z - s.c.z) * s.inv_r >> 14), s.color, s.refl)
            }
            Obj::Floor => {
                let check = ((p.x >> 14) + (p.z >> 14)) & 1;
                (v(0, Q, 0), if check == 0 { [210, 210, 220] } else { [50, 60, 90] }, Q / 5)
            }
        };
        // Luz: difusa com sombra.
        let ldir = sub(sc.light, p);
        let po = add(p, scale(n, 120)); // um pouco para fora, contra auto-sombra
        let la = dot(ldir, ldir).max(1);
        let shadow = sc.spheres.iter().any(|s| hit_sphere(po, ldir, la, s).is_some_and(|t| t < Q));
        let diff = dot(n, norm(ldir)).max(0);
        let lit = Q * 28 / 100 + if shadow { 0 } else { diff * 72 / 100 };
        for k in 0..3 {
            acc[k] += weight * (Q - refl) / Q * (base[k] * lit >> 14);
        }
        if refl == 0 || depth == 2 {
            // o resto da luz refletida é só o céu (ou nada, no último nível)
            if depth == 2 {
                let s = sky(d);
                for k in 0..3 {
                    acc[k] += weight * refl / Q * s[k];
                }
            }
            break;
        }
        // Reflexo: continua o raio refletido com o peso que sobrou.
        weight = weight * refl / Q;
        let dn = dot(d, n);
        d = sub(d, scale(n, 2 * dn));
        o = po;
    }
    let c = |k: usize| ((acc[k] >> 14).clamp(0, 255)) as u32;
    c(0) << 16 | c(1) << 8 | c(2)
}

/// Renderiza as linhas `y` (em blocos de `scale`) com `y % n == id`, direto no buffer da biblioteca gráfica.
fn render_rows(id: usize) {
    let mut rows = 0u32;
    let sc = scene();
    let out = OUT_PTR.load(Relaxed) as *mut u32;
    let (w, h, s) = (sc.w, sc.h, sc.scale);
    let (cw, ch) = (w.div_ceil(s), h.div_ceil(s));
    let half = 14746i64; // 0,9 * Q: campo de visão
    loop {
        let y = NEXT_ROW.fetch_add(1, Relaxed);
        if y >= ch {
            break;
        }
        rows += 1;
        let sy = -((2 * y as i64 + 1 - ch as i64) * half) / ch as i64;
        let ydir = add(sc.f, scale(sc.u, sy));
        for x in 0..cw {
            let sx = ((2 * x as i64 + 1 - cw as i64) * half) / ch as i64;
            let d = add(ydir, scale(sc.r, sx));
            let color = trace(sc, sc.cam, d);
            for dy in 0..s {
                let py = y * s + dy;
                if py >= h {
                    break;
                }
                for dx in 0..s {
                    let px = x * s + dx;
                    if px < w {
                        unsafe { out.add(py * w + px).write(color) };
                    }
                }
            }
        }
    }
    ROWS_OF[id].store(rows, Relaxed);
    CORE_OF[id].store(ulib::cpu() as u32, Relaxed);
}

/// Corpo das threads auxiliares: esperam o próximo quadro, renderizam a parte delas e avisam.
fn worker(id: usize) {
    let mut seen = 0u32;
    loop {
        // Thread fora do quadro (o usuário pediu menos threads): dorme em vez de girar, para o núcleo ficar livre.
        if id >= ACTIVE.load(Relaxed) {
            if QUIT.load(Relaxed) != 0 {
                break;
            }
            ulib::sleep(5);
            continue;
        }
        let f = FRAME.load(Acquire);
        if f == seen {
            // Gira um pouco antes de ceder o núcleo (o próximo quadro costuma vir em poucos µs).
            for _ in 0..300 {
                if FRAME.load(Relaxed) != seen {
                    break;
                }
                core::hint::spin_loop();
            }
            if FRAME.load(Acquire) == seen {
                ulib::yield_now();
            }
            continue;
        }
        seen = f;
        if QUIT.load(Relaxed) != 0 {
            break;
        }
        if id < ACTIVE.load(Relaxed) {
            render_rows(id);
            DONE.fetch_add(1, Release);
        }
    }
}

// ------------------------------------------------------------------ o app

fn sin_cos(a: i64) -> (i64, i64) {
    const S: [i64; 64] = [
        0, 98, 195, 290, 383, 471, 556, 634, 707, 773, 831, 882, 924, 957, 981, 995, 1000, 995, 981, 957, 924, 882, 831,
        773, 707, 634, 556, 471, 383, 290, 195, 98, 0, -98, -195, -290, -383, -471, -556, -634, -707, -773, -831, -882,
        -924, -957, -981, -995, -1000, -995, -981, -957, -924, -882, -831, -773, -707, -634, -556, -471, -383, -290,
        -195, -98,
    ];
    // a em 1/1024 de volta; interpola a tabela de 64 passos
    let i = (a.rem_euclid(1024) * 4) as usize; // 0..4096 em 1/4096
    let (k, f) = (i >> 6, (i & 63) as i64);
    let s = |k: usize| S[k & 63];
    let sin = s(k) + (s(k + 1) - s(k)) * f / 64;
    let kc = k + 16;
    let cos = s(kc) + (s(kc + 1) - s(kc)) * f / 64;
    (sin * Q / 1000, cos * Q / 1000)
}

struct Ray {
    g: Option<Gfx>,
    hud: ulib::hud::Hud,
    error: Option<&'static str>,
    spawned: usize,
    threads: usize,
    paused: bool,
    auto_scale: bool,
    scale: usize,
    t_ms: u64,
    frames: u32,
    px_total: u64,
    render_ticks: u64,
    report_at: u64,
    /// Milhões de pixels por segundo medidos com 1, 2, 3 e 4 threads (décimos), 0 = ainda não medido.
    rate: [u32; MAX_THREADS],
    fps: u32,
    render_us: u64,
    /// Autoteste (tecla k): renderiza um quadro fixo (t = 12345 ms, 1:2) e imprime um hash da imagem; serve para
    /// provar que uma otimização não mudou nenhum pixel.
    selftest: bool,
    test_start: u64,
}

impl Ray {
    fn setup_scene(&mut self) {
        let sc = scene();
        let g = self.g.as_ref().unwrap();
        sc.w = g.width as usize;
        sc.h = g.height as usize;
        sc.scale = self.scale;
        let a = (self.t_ms / 20) as i64; // câmera dá uma volta a cada ~20 s
        let (s, c) = sin_cos(a);
        let r = 8 * Q;
        sc.cam = v(s * 8, 2 * Q + Q / 3 * s / Q, -c * 8);
        let target = v(0, Q, 0);
        sc.f = norm(sub(target, sc.cam));
        sc.r = norm(cross(v(0, Q, 0), sc.f));
        sc.u = cross(sc.f, sc.r);
        let _ = r;
        let t = (self.t_ms / 8) as i64;
        let orb = |ph: i64, rad: i64, y: i64, speed: i64| {
            let (s, c) = sin_cos(t * speed / 8 + ph);
            v(s * rad / Q, y, c * rad / Q)
        };
        let mk = |c: V, rad: i64, color: [i64; 3], refl: i64| Sphere { c, r: rad, r2: rad * rad >> 14, inv_r: (1i64 << 28) / rad, color, refl };
        sc.spheres = [
            mk(v(0, Q + Q / 8, 0), Q + Q / 8, [235, 60, 60], Q * 55 / 100),
            mk(orb(0, 3 * Q, Q * 7 / 10, 7), Q * 7 / 10, [60, 200, 90], Q * 35 / 100),
            mk(orb(340, 4 * Q + Q / 2, Q / 2, -5), Q / 2, [70, 120, 245], Q * 35 / 100),
        ];
        sc.light = v(6 * Q, 9 * Q, -5 * Q);
    }

    fn render_frame(&mut self) {
        self.setup_scene();
        let sc = scene();
        if let Some(g) = self.g.as_mut() {
            OUT_PTR.store(g.buffer().as_mut_ptr() as usize, Relaxed);
        }
        let n = self.threads;
        ACTIVE.store(n, Relaxed);
        DONE.store(0, Relaxed);
        NEXT_ROW.store(0, Relaxed);
        FRAME.fetch_add(1, Release); // acorda as auxiliares
        render_rows(0);
        // Espera as auxiliares (todas contam, participem ou não).
        let mut spins = 0u32;
        while (DONE.load(Acquire) as usize) < n - 1 {
            spins += 1;
            if spins > 300 {
                ulib::yield_now();
            } else {
                core::hint::spin_loop();
            }
        }
        let _ = sc;
    }

    fn frame(&mut self) {
        if self.selftest {
            self.selftest = false;
            let (old_t, old_scale, old_auto) = (self.t_ms, self.scale, self.auto_scale);
            self.t_ms = 12345;
            self.scale = 2;
            self.auto_scale = false;
            self.render_frame();
            if let Some(g) = self.g.as_mut() {
                let mut h: u64 = 0xcbf29ce484222325;
                let mut sum: u64 = 0;
                for &px in g.buffer().iter() {
                    h = (h ^ px as u64).wrapping_mul(0x100000001b3);
                    sum += ((px >> 16 & 255) + (px >> 8 & 255) + (px & 255)) as u64;
                }
                println!("[raytrace] hash {:016x} soma {}", h, sum);
            }
            self.t_ms = old_t;
            self.scale = old_scale;
            self.auto_scale = old_auto;
        }
        let t0 = ticks();
        self.render_frame();
        let render = ticks().saturating_sub(t0);
        let (w, h) = self.g.as_ref().map_or((0, 0), |g| (g.width as usize, g.height as usize));
        let (cw, ch) = (w.div_ceil(self.scale), h.div_ceil(self.scale));
        let shown_scale = self.scale; // a escala deste quadro (a automática pode mudar a do próximo)
        self.px_total += (cw * ch) as u64;
        self.render_ticks += render;
        self.frames += 1;

        // Resolução automática, sem meta fixa de fps: usa a imagem mais nítida que ainda anima (até ~70 ms por
        // quadro, uns 14 fps). Só afina se a previsão do custo na escala menor (cresce com (s/(s-1))²) ainda couber.
        if self.auto_scale && self.frames > 1 {
            let ms = render * 1000 / tick_freq().max(1);
            let s = self.scale as u64;
            if ms > 70 && self.scale < 16 {
                self.scale += 1;
            } else if self.scale > 1 && ms * s * s / ((s - 1) * (s - 1)) < 60 {
                self.scale -= 1;
            }
        }

        let Some(g) = self.g.as_mut() else { return };
        g.mark_all();
        let (w, h) = (w as i32, h as i32);
        let mut head = Text::<128>::new();
        let _ = write!(
            head,
            " RAY TRACER | {} thread{} | {} fps | render {}.{} ms | resolucao 1:{} ({}x{}) ",
            self.threads,
            if self.threads > 1 { "s" } else { "" },
            self.fps,
            self.render_us / 1000,
            self.render_us % 1000 / 100,
            shown_scale,
            cw,
            ch
        );
        g.fill_rect(0, 0, w, 24, 0x101828);
        g.text(4, 4, 2, head.as_str(), 0x7CD992, TRANSPARENT);
        let mut foot = Text::<160>::new();
        let _ = write!(foot, " Mpix/s: ");
        for k in 0..MAX_THREADS {
            if self.rate[k] > 0 {
                let gain = if self.rate[0] > 0 { self.rate[k] * 100 / self.rate[0] } else { 0 };
                let _ = write!(foot, "{}thr {}.{} (x{}.{:02})  ", k + 1, self.rate[k] / 10, self.rate[k] % 10, gain / 100, gain % 100);
            } else {
                let _ = write!(foot, "{}thr --  ", k + 1);
            }
        }
        g.fill_rect(0, h - 44, w, 44, 0x101828);
        g.text(4, h - 40, 2, foot.as_str(), 0xFFE0A0, TRANSPARENT);
        g.text(4, h - 20, 1, "F1-F4 threads | F5 pausa | F6 resolucao automatica | h painel | q sai", 0xC0C8D8, TRANSPARENT);
        // Diagnóstico: em que núcleo cada thread rodou e quantas linhas pegou no último quadro.
        if self.hud.visible() {
            let (x, y) = (w - 210, 28 + 88 + 6);
            g.fill_rect(x, y, 204, 12 * self.threads as i32 + 6, 0x0A0F1C);
            for t in 0..self.threads.min(MAX_THREADS) {
                let mut l = Text::<40>::new();
                let _ = write!(l, "T{} nucleo {} linhas {}", t, CORE_OF[t].load(Relaxed), ROWS_OF[t].load(Relaxed));
                g.text(x + 4, y + 4 + 12 * t as i32, 1, l.as_str(), 0xC0C8D8, TRANSPARENT);
            }
            g.mark_rect(x, y, 204, 12 * self.threads as i32 + 6);
        }
        self.hud.draw(g);
        g.present();

        if !self.paused {
            self.t_ms = ulib::uptime_ms();
        }
    }

    fn update_stats(&mut self, now: u64) {
        if now.saturating_sub(self.report_at) < 1000 {
            return;
        }
        self.report_at = now;
        if self.frames > 0 {
            self.fps = self.frames;
            self.render_us = self.render_ticks * 1_000_000 / tick_freq().max(1) / self.frames as u64;
            let secs_us = self.render_ticks * 1_000_000 / tick_freq().max(1);
            if secs_us > 0 {
                // pixels por microssegundo = Mpix/s; em décimos
                self.rate[self.threads - 1] = (self.px_total * 10 / secs_us.max(1)) as u32;
            }
        }
        println!(
            "[raytrace] threads {} | {} quadros/s | render {} us | resolucao 1:{} | {} Mpix/s*10",
            self.threads, self.fps, self.render_us, self.scale, self.rate[self.threads - 1]
        );
        self.frames = 0;
        self.px_total = 0;
        self.render_ticks = 0;
    }
}

impl App for Ray {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn idle_ms(&self) -> u64 {
        5
    }
    fn on_start(&mut self) {
        match Gfx::open() {
            Ok(g) => {
                println!("[raytrace] modo grafico {}x{}", g.width, g.height);
                self.g = Some(g);
            }
            Err(e) => {
                println!("[raytrace] ERRO: {e}");
                self.error = Some(e);
                return;
            }
        }
        for i in 0..WORKERS {
            if thread::spawn(&STACKS[i], worker, i + 1).is_some() {
                self.spawned += 1;
            }
        }
        println!("[raytrace] {} threads auxiliares", self.spawned);
        self.threads = self.spawned + 1; // comeca usando todos os nucleos (F1 volta a 1)
        if ulib::app::selftest_active() {
            // Autoteste: ~2 s com 1 thread e ~2 s com todas, na mesma resolução fixa (1:2), para medir o ganho.
            self.threads = 1;
            self.auto_scale = false;
            self.scale = 2;
        }
        self.t_ms = ulib::uptime_ms();
        self.report_at = self.t_ms;
        self.test_start = self.t_ms;
    }
    fn wants_exit(&self) -> bool {
        self.error.is_some()
    }
    fn on_press(&mut self, pos: usize) {
        match pos {
            0..=3 => {
                // Só até o número de threads que existem (a principal + as auxiliares criadas).
                self.threads = (pos + 1).min(self.spawned + 1);
                self.frames = 0;
                self.px_total = 0;
                self.render_ticks = 0;
                self.report_at = ulib::uptime_ms();
            }
            4 => self.paused = !self.paused,
            5 => self.auto_scale = !self.auto_scale,
            _ => {}
        }
    }
    fn on_char(&mut self, c: u8) {
        match c {
            b'1'..=b'4' => self.on_press((c - b'1') as usize),
            b' ' => self.on_press(4),
            b'h' | b'H' => self.hud.toggle(),
            b'k' | b'K' => self.selftest = true,
            b'+' | b'=' => {
                self.auto_scale = false;
                self.scale = (self.scale.saturating_sub(1)).max(1);
            }
            b'-' => {
                self.auto_scale = false;
                self.scale = (self.scale + 1).min(16);
            }
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        if self.g.is_none() {
            return false;
        }
        let now = ulib::uptime_ms();
        if ulib::app::selftest_active() && self.threads == 1 && now.saturating_sub(self.test_start) > 2100 {
            self.threads = self.spawned + 1;
        }
        self.frame();
        self.update_stats(now);
        true
    }
    fn on_exit(&mut self) {
        if ulib::app::selftest_active() {
            use ulib::app::{selftest_check, selftest_info};
            let (r1, rn) = (self.rate[0] as u64, self.rate[self.spawned.min(MAX_THREADS - 1)] as u64);
            selftest_info("raytrace_1_thread", format_args!("{}.{} Mpix/s (1:2)", r1 / 10, r1 % 10));
            selftest_info("raytrace_todas_threads", format_args!("{}.{} Mpix/s com {} threads", rn / 10, rn % 10, self.spawned + 1));
            if self.spawned >= 3 {
                selftest_check("raytrace_threads_criadas", true, format_args!(""));
                selftest_check("raytrace_ganho", r1 > 0 && rn * 10 >= r1 * 17, format_args!("ganho x{}.{} (esperado >= 1.7)", rn * 10 / r1.max(1) / 10, rn * 10 / r1.max(1) % 10));
            } else {
                selftest_check("raytrace_threads_criadas", false, format_args!("so {} auxiliares", self.spawned));
            }
            let mut seen = [false; 4];
            for t in 0..self.threads.min(MAX_THREADS) {
                let c = CORE_OF[t].load(Relaxed) as usize;
                selftest_info("raytrace_thread", format_args!("T{} nucleo {} linhas {}", t, c, ROWS_OF[t].load(Relaxed)));
                if c < 4 {
                    seen[c] = true;
                }
            }
            let distintos = seen.iter().filter(|&&b| b).count();
            selftest_check("raytrace_nucleos_distintos", distintos >= self.threads.min(4).saturating_sub(1), format_args!("so {distintos} nucleos distintos para {} threads", self.threads));
        }
        // Pede para as auxiliares saírem (o processo todo termina de qualquer jeito ao sair).
        QUIT.store(1, Relaxed);
        FRAME.fetch_add(1, Release);
        println!("[raytrace] fim");
        self.g = None;
    }
}

fn main() {
    app::run(&mut Ray {
        g: None,
        hud: ulib::hud::Hud::new(),
        error: None,
        spawned: 0,
        threads: 1,
        paused: false,
        auto_scale: true,
        scale: 2,
        selftest: false,
        test_start: 0,
        t_ms: 0,
        frames: 0,
        px_total: 0,
        render_ticks: 0,
        report_at: 0,
        rate: [0; MAX_THREADS],
        fps: 0,
        render_us: 0,
    });
}
