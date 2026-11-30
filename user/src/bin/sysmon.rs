//! sysmon: painel do sistema em modo gráfico (biblioteca compartilhada /LIB/GFX): carga de cada um
//! dos 4 núcleos (agora e nos últimos 30 s), temperatura do SoC, clock medido do ARM, estrangulamento
//! do firmware, RAM e heap, tudo ao vivo (`ulib::stats`).
//!
//! Para ver o painel se mexer, o app gera carga: **F1** (D6 tecla 1) abre mais um "queimador" (outra
//! cópia deste programa, `/BIN/SYSMON burn`, que só calcula) até 4, que o escalonador espalha pelos
//! núcleos; **F2** para todos; **F3** pausa os gráficos; `q` ou Menu sai (e para os queimadores).
//! Com os 4 núcleos a 100% dá para acompanhar a temperatura subir e o clock cair se estrangular.
//!
//! A linha abaixo é o que leva a biblioteca ao kernel e ao cartão.
//@ usa: gfx
#![no_std]
#![no_main]

use core::fmt::Write;
use ulib::app::{self, App};
use ulib::gfx::{Gfx, TRANSPARENT};
use ulib::println;
use ulib::stats::{self, Stats};
use ulib::text::Text;

ulib::entry!(main);

const ICONS: [(usize, &[u8]); 3] =
    [(0, ulib::icon!("sysmon/k0")), (1, ulib::icon!("sysmon/k1")), (2, ulib::icon!("sysmon/k2"))];

/// Amostras guardadas (uma a cada SAMPLE_MS: 120 amostras = 30 s).
const HIST: usize = 120;
const SAMPLE_MS: u64 = 250;
const FRAME_MS: u64 = 100;
const MAX_BURN: usize = 4;

const BG: u32 = 0x0C1220;
const CARD: u32 = 0x162036;
const LINE: u32 = 0x2A3A5C;
const DIM: u32 = 0x8090B0;
const CORE_COLORS: [u32; 4] = [0x40C0FF, 0x60E080, 0xFFC040, 0xFF6090];

/// O programa também é o "queimador": `sysmon burn` só calcula (até ser morto ou 2 minutos).
fn burn() {
    let t0 = ulib::uptime_ms();
    let mut x = 1u64;
    loop {
        for _ in 0..300_000 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        }
        core::hint::black_box(x);
        if ulib::uptime_ms().saturating_sub(t0) > 120_000 {
            break;
        }
    }
}

struct Mon {
    g: Option<Gfx>,
    error: Option<&'static str>,
    paused: bool,
    prev: Option<Stats>,
    now: Option<Stats>,
    busy: [u32; 4],
    load: [[u8; HIST]; 4],
    temp: [u16; HIST],  // décimos de grau
    clock: [u16; HIST], // MHz
    filled: usize,
    burners: [u64; MAX_BURN],
    nburn: usize,
    last_sample: u64,
    last_frame: u64,
    last_log: u64,
}

fn mix(a: u32, b: u32, pct: u32) -> u32 {
    let ch = |s: u32| ((a >> s & 255) * (100 - pct) + (b >> s & 255) * pct) / 100;
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

/// Verde -> amarelo -> vermelho conforme `pct` (0..100).
fn heat_color(pct: u32) -> u32 {
    if pct < 50 { mix(0x40D070, 0xF0D040, pct * 2) } else { mix(0xF0D040, 0xFF4040, (pct - 50) * 2) }
}

fn push<T: Copy, const N: usize>(a: &mut [T; N], v: T) {
    a.copy_within(1.., 0);
    a[N - 1] = v;
}

impl Mon {
    fn sample(&mut self) {
        let Some(s) = stats::read() else { return };
        if let Some(p) = self.prev {
            let dms = s.uptime_ms.saturating_sub(p.uptime_ms).max(1);
            for c in 0..4 {
                let idle_ms = s.idle[c].saturating_sub(p.idle[c]) * 1000 / s.tick_hz;
                self.busy[c] = 100u64.saturating_sub(idle_ms * 100 / dms).min(100) as u32;
                push(&mut self.load[c], self.busy[c] as u8);
            }
            push(&mut self.temp, s.temp_millic.map_or(0, |m| (m / 100) as u16));
            push(&mut self.clock, s.clock_hz.map_or(0, |h| (h / 1_000_000) as u16));
            self.filled = (self.filled + 1).min(HIST);
        }
        self.prev = Some(s);
        self.now = Some(s);
    }

    fn add_burner(&mut self) {
        if self.nburn < MAX_BURN {
            if let Some(pid) = ulib::spawn("/bin/sysmon", "burn") {
                self.burners[self.nburn] = pid;
                self.nburn += 1;
            }
        }
    }

    fn stop_burners(&mut self) {
        for i in 0..self.nburn {
            ulib::kill(self.burners[i]);
        }
        self.nburn = 0;
    }

    fn card(g: &mut Gfx, x: i32, y: i32, w: i32, h: i32) {
        g.fill_rect(x, y, w, h, CARD);
        g.rect(x, y, w, h, LINE);
    }

    fn bar(g: &mut Gfx, x: i32, y: i32, w: i32, h: i32, pct: u32, color: u32) {
        g.fill_rect(x, y, w, h, 0x0A0F1C);
        g.fill_rect(x + 1, y + 1, (w - 2) * pct.min(100) as i32 / 100, h - 2, color);
        g.rect(x, y, w, h, LINE);
    }

    /// Linha do histórico de `vals` (0..=max) dentro do retângulo (x, y, w, h).
    fn plot<T: Copy + Into<u32>>(g: &mut Gfx, x: i32, y: i32, w: i32, h: i32, vals: &[T], max: u32, color: u32) {
        let n = vals.len() as i32;
        let pt = |i: i32, v: u32| (x + i * (w - 1) / (n - 1), y + h - 1 - (v.min(max) as i32 * (h - 1) / max as i32));
        for i in 0..n - 1 {
            let (x0, y0) = pt(i, vals[i as usize].into());
            let (x1, y1) = pt(i + 1, vals[i as usize + 1].into());
            g.line(x0, y0, x1, y1, color);
        }
    }

    fn draw(&mut self) {
        let Some(g) = self.g.as_mut() else { return };
        let Some(s) = self.now else { return };
        let (w, h) = (g.width as i32, g.height as i32);
        let (m, gap) = (24, 16);
        g.clear(BG);

        // Cabeçalho.
        g.text(m, 14, 3, "Painel do sistema", 0xFFFFFF, TRANSPARENT);
        let mut up = Text::<48>::new();
        let secs = s.uptime_ms / 1000;
        let _ = write!(up, "ligado ha {:02}:{:02}:{:02} | {} threads", secs / 3600, secs / 60 % 60, secs % 60, s.threads);
        g.text(w - m - Gfx::text_width(up.as_str(), 2), 20, 2, up.as_str(), DIM, TRANSPARENT);
        g.text(w - m - Gfx::text_width(ulib::hud::VERSION, 1), 42, 1, ulib::hud::VERSION, DIM, TRANSPARENT);

        // Quatro cartões de núcleo.
        let cw = (w - 2 * m - 3 * gap) / 4;
        let cy = 64;
        let ch = (h * 17 / 100).clamp(110, 170);
        for c in 0..4usize {
            let x = m + c as i32 * (cw + gap);
            Self::card(g, x, cy, cw, ch);
            let mut t = Text::<16>::new();
            let _ = write!(t, "NUCLEO {c}");
            g.text(x + 12, cy + 10, 2, t.as_str(), CORE_COLORS[c], TRANSPARENT);
            let active = (c as u32) < s.cores;
            let mut p = Text::<8>::new();
            let _ = if active { write!(p, "{}%", self.busy[c]) } else { write!(p, "--") };
            g.text(x + 12, cy + 38, 5, p.as_str(), 0xFFFFFF, TRANSPARENT);
            Self::bar(g, x + 12, cy + ch - 26, cw - 24, 14, if active { self.busy[c] } else { 0 }, heat_color(self.busy[c]));
        }

        // Gráfico da carga nos últimos 30 s.
        let gy = cy + ch + gap;
        let gh = (h - gy) * 42 / 100;
        Self::card(g, m, gy, w - 2 * m, gh);
        g.text(m + 12, gy + 8, 2, "Carga por nucleo (ultimos 30 s)", DIM, TRANSPARENT);
        let (px, py, pw, ph) = (m + 12, gy + 34, w - 2 * m - 24, gh - 46);
        for q in 0..=4 {
            let y = py + (ph - 1) * q / 4;
            g.line(px, y, px + pw, y, LINE);
            let mut lab = Text::<8>::new();
            let _ = write!(lab, "{}", 100 - q * 25);
            g.text(px + 4, y + 2, 1, lab.as_str(), DIM, TRANSPARENT);
        }
        for c in 0..(s.cores as usize).min(4) {
            Self::plot(g, px, py, pw, ph, &self.load[c], 100, CORE_COLORS[c]);
        }

        // Linha de baixo: temperatura, clock e memória.
        let by = gy + gh + gap;
        let bh = h - by - 44;
        let bw = (w - 2 * m - 2 * gap) / 3;
        // Temperatura.
        Self::card(g, m, by, bw, bh);
        g.text(m + 12, by + 8, 2, "TEMPERATURA", DIM, TRANSPARENT);
        match s.temp_millic {
            Some(mc) => {
                let mut t = Text::<16>::new();
                let _ = write!(t, "{}.{} C", mc / 1000, mc % 1000 / 100);
                let pct = (mc / 1000).saturating_sub(30) * 100 / 55; // 30..85 C
                g.text(m + 12, by + 32, 4, t.as_str(), heat_color(pct), TRANSPARENT);
                Self::bar(g, m + 12, by + 72, bw - 24, 12, pct, heat_color(pct));
                Self::plot(g, m + 12, by + 94, bw - 24, bh - 104, &self.temp, 900, heat_color(pct));
            }
            None => g.text(m + 12, by + 40, 2, "sem sensor (QEMU)", DIM, TRANSPARENT),
        }
        // Clock e estrangulamento.
        let x2 = m + bw + gap;
        Self::card(g, x2, by, bw, bh);
        g.text(x2 + 12, by + 8, 2, "CLOCK DO ARM", DIM, TRANSPARENT);
        match s.clock_hz {
            Some(hz) => {
                let mhz = hz / 1_000_000;
                let mut t = Text::<16>::new();
                let _ = write!(t, "{mhz} MHz");
                g.text(x2 + 12, by + 32, 4, t.as_str(), 0xFFFFFF, TRANSPARENT);
                Self::bar(g, x2 + 12, by + 72, bw - 24, 12, mhz * 100 / 2400, 0x40A0FF);
                Self::plot(g, x2 + 12, by + 94, bw - 24, bh - 130, &self.clock, 2600, 0x40A0FF);
            }
            None => g.text(x2 + 12, by + 40, 2, "sem firmware (QEMU)", DIM, TRANSPARENT),
        }
        let (msg, col) = match s.throttled {
            None => ("estrangulamento: ?", DIM),
            Some(0) => ("sem estrangulamento", 0x60E080),
            Some(f) if f & 0xF != 0 => ("ESTRANGULANDO AGORA", 0xFF5050),
            Some(_) => ("ja estrangulou desde o boot", 0xFFC040),
        };
        g.text(x2 + 12, by + bh - 28, 2, msg, col, TRANSPARENT);
        // Memória.
        let x3 = m + 2 * (bw + gap);
        Self::card(g, x3, by, bw, bh);
        g.text(x3 + 12, by + 8, 2, "MEMORIA", DIM, TRANSPARENT);
        let used = s.ram_total_kib.saturating_sub(s.ram_free_kib);
        let mut t = Text::<48>::new();
        let _ = write!(t, "RAM {} / {} MiB", used >> 10, s.ram_total_kib >> 10);
        g.text(x3 + 12, by + 36, 2, t.as_str(), 0xFFFFFF, TRANSPARENT);
        Self::bar(g, x3 + 12, by + 62, bw - 24, 14, (used * 100 / s.ram_total_kib.max(1)) as u32, 0x40A0FF);
        let heap_total = s.heap_used_kib + s.heap_free_kib;
        let mut t = Text::<48>::new();
        let _ = write!(t, "Heap {} / {} MiB", s.heap_used_kib >> 10, heap_total >> 10);
        g.text(x3 + 12, by + 92, 2, t.as_str(), 0xFFFFFF, TRANSPARENT);
        Self::bar(g, x3 + 12, by + 118, bw - 24, 14, (s.heap_used_kib * 100 / heap_total.max(1)) as u32, 0xB060E0);

        // Rodapé.
        let mut foot = Text::<128>::new();
        let _ = write!(
            foot,
            "F1 +1 nucleo de carga | F2 para a carga | F3 pausa | q sai | cargas ligadas: {}{}",
            self.nburn,
            if self.paused { " | PAUSADO" } else { "" }
        );
        g.text(m, h - 30, 2, foot.as_str(), 0xFFE0A0, TRANSPARENT);
        g.present();
    }
}

impl App for Mon {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn idle_ms(&self) -> u64 {
        10
    }
    fn on_start(&mut self) {
        match Gfx::open() {
            Ok(g) => {
                println!("[sysmon] modo grafico {}x{}", g.width, g.height);
                self.g = Some(g);
            }
            Err(e) => {
                println!("[sysmon] ERRO: {e}");
                self.error = Some(e);
            }
        }
        self.sample();
    }
    fn wants_exit(&self) -> bool {
        self.error.is_some()
    }
    fn on_press(&mut self, pos: usize) {
        match pos {
            0 => self.add_burner(),
            1 => self.stop_burners(),
            2 => self.paused = !self.paused,
            _ => {}
        }
    }
    fn on_char(&mut self, c: u8) {
        match c {
            b'1' | b'+' | b'=' => self.on_press(0),
            b'2' | b'-' => self.on_press(1),
            b'3' | b' ' => self.on_press(2),
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        let now = ulib::uptime_ms();
        let mut busy = false;
        if !self.paused && now.saturating_sub(self.last_sample) >= SAMPLE_MS {
            self.last_sample = now;
            self.sample();
        }
        if now.saturating_sub(self.last_frame) >= FRAME_MS {
            self.last_frame = now;
            self.draw();
            busy = true;
        }
        if now.saturating_sub(self.last_log) >= 1000 {
            self.last_log = now;
            if let Some(s) = self.now {
                println!(
                    "[sysmon] cargas {}% {}% {}% {}% | temp {} mC | clock {} MHz | queimadores {}",
                    self.busy[0],
                    self.busy[1],
                    self.busy[2],
                    self.busy[3],
                    s.temp_millic.map_or(-1, |t| t as i64),
                    s.clock_hz.map_or(0, |h| h / 1_000_000),
                    self.nburn
                );
            }
        }
        busy
    }
    fn on_exit(&mut self) {
        self.stop_burners();
        println!("[sysmon] fim");
        self.g = None; // Drop: sai do modo gráfico e o console volta a desenhar
    }
}

fn main() {
    if ulib::args().trim() == "burn" {
        burn();
        return;
    }
    app::run(&mut Mon {
        g: None,
        error: None,
        paused: false,
        prev: None,
        now: None,
        busy: [0; 4],
        load: [[0; HIST]; 4],
        temp: [0; HIST],
        clock: [0; HIST],
        filled: 0,
        burners: [0; MAX_BURN],
        nburn: 0,
        last_sample: 0,
        last_frame: 0,
        last_log: 0,
    });
}
