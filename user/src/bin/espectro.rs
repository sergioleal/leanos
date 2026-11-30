//! espectro: analisador de áudio em modo gráfico (biblioteca compartilhada /LIB/GFX): OSCILOSCÓPIO
//! (forma de onda com gatilho), ANALISADOR DE ESPECTRO (FFT de 4096 pontos em escala log, com
//! picos) e AFINADOR (nota e cents, detecção de altura por autocorrelação normalizada, estilo YIN),
//! mais os medidores de pico da entrada, tudo em inteiros e ao vivo.
//!
//! A fonte é a ENTRADA de áudio USB (a guitarra na Quantum ES 2, `ulib::capture`). Sem entrada o app
//! mostra um sinal de DEMONSTRAÇÃO (as 6 cordas soltas do violão, E2 A2 D3 G3 B3 E4, 2 s cada) para o
//! painel poder ser visto e testado, e o rótulo no topo diz qual fonte está em uso.
//!
//! **F1** congela a tela, **F2** muda a faixa do espectro (60/90/120 dB), **F3** zera os picos; `q` ou Menu sai.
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

ulib::entry!(main);

const ICONS: [(usize, &[u8]); 3] =
    [(0, ulib::icon!("espectro/k0")), (1, ulib::icon!("espectro/k1")), (2, ulib::icon!("espectro/k2"))];

const RATE: u32 = 48_000;
const N: usize = 4096; // pontos da FFT (bins de 11,7 Hz)
const HIST: usize = 8192; // amostras guardadas (~170 ms)
const FRAME_MS: u64 = 30;

const BG: u32 = 0x0C1220;
const CARD: u32 = 0x162036;
const LINE: u32 = 0x2A3A5C;
const DIM: u32 = 0x8090B0;

// ------------------------------------------------------------------ memória grande (.bss)

struct Big<T>(UnsafeCell<T>);
// O programa tem uma thread só.
unsafe impl<T> Sync for Big<T> {}

struct Tables {
    sin: [i32; N], // seno de N passos por volta, Q14
    rev: [u16; N], // inversão de bits
    win: [i32; N], // janela de Hann, Q14
}
/// Áreas de trabalho da FFT (grandes demais para a pilha).
struct Work {
    re: [i32; N],
    im: [i32; N],
    lmag: [i32; N / 2], // log2 do módulo de cada bin, Q8
}
struct Signal {
    l: [i32; HIST], // últimas amostras (24 bits), anel
    r: [i32; HIST],
    pos: usize, // próxima posição de escrita
}
static TABLES: Big<Tables> = Big(UnsafeCell::new(Tables { sin: [0; N], rev: [0; N], win: [0; N] }));
static WORK: Big<Work> = Big(UnsafeCell::new(Work { re: [0; N], im: [0; N], lmag: [0; N / 2] }));
static SIGNAL: Big<Signal> = Big(UnsafeCell::new(Signal { l: [0; HIST], r: [0; HIST], pos: 0 }));

fn tab() -> &'static mut Tables {
    unsafe { &mut *TABLES.0.get() }
}
fn work() -> &'static mut Work {
    unsafe { &mut *WORK.0.get() }
}
fn sig() -> &'static mut Signal {
    unsafe { &mut *SIGNAL.0.get() }
}

/// Tabelas: seno por série de Taylor em ponto fixo (Q30, um quarto de volta, o resto por simetria).
fn init_tables() {
    let t = tab();
    const STEP: i64 = 1_647_099; // 2*pi/4096 em Q30
    for k in 0..=(N / 4) as i64 {
        let x = k * STEP;
        let x2 = x * x >> 30;
        let x3 = x2 * x >> 30;
        let x5 = x3 * x2 >> 30;
        let x7 = x5 * x2 >> 30;
        let x9 = x7 * x2 >> 30;
        let v = x - x3 / 6 + x5 / 120 - x7 / 5040 + x9 / 362_880;
        let q = (v >> 16) as i32; // Q14
        let k = k as usize;
        t.sin[k] = q;
        t.sin[N / 2 - k] = q;
        t.sin[N / 2 + k] = -q;
        t.sin[(N - k) & (N - 1)] = -q;
    }
    for i in 0..N {
        t.rev[i] = (i as u16).reverse_bits() >> (16 - 12);
        // Hann: 0,5 - 0,5 cos(2 pi i / N)
        let cos = t.sin[(i + N / 4) & (N - 1)];
        t.win[i] = (16384 - cos) / 2;
    }
}

/// log2 de `x` em Q8 (0 se x == 0), aproximação com erro < 0,01.
fn log2_q8(x: u32) -> i32 {
    if x == 0 {
        return 0;
    }
    let lz = x.leading_zeros();
    let int = 31 - lz as i32;
    let f = ((x << lz) >> 23) & 0xFF; // mantissa em Q8
    let frac = (f * (345 - (89 * f >> 8))) >> 8;
    int * 256 + frac as i32
}

/// log2 de `x` em Q16 (algoritmo binário, erro < 0,0001 = 0,1 cent): para o afinador.
fn log2_q16(x: u64) -> i64 {
    if x == 0 {
        return 0;
    }
    let lz = x.leading_zeros() as i64;
    let int = 63 - lz;
    let mut m = (x << lz) >> 32; // mantissa em [2^31, 2^32): 1,xxx em Q31
    let mut frac = 0i64;
    for _ in 0..16 {
        m = (m * m) >> 31;
        frac <<= 1;
        if m >= 1 << 32 {
            m >>= 1;
            frac |= 1;
        }
    }
    int * 65536 + frac
}

/// FFT complexa de N pontos, no lugar (entrada já na ordem normal).
fn fft() {
    let t = tab();
    let w = work();
    let (re, im) = (&mut w.re, &mut w.im);
    for i in 0..N {
        let j = t.rev[i] as usize;
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= N {
        let step = N / len;
        for start in (0..N).step_by(len) {
            for k in 0..len / 2 {
                let idx = k * step;
                let (wr, wi) = (t.sin[(idx + N / 4) & (N - 1)] as i64, -(t.sin[idx] as i64));
                let (a, b) = (start + k, start + k + len / 2);
                let tr = ((re[b] as i64 * wr - im[b] as i64 * wi) >> 14) as i32;
                let ti = ((re[b] as i64 * wi + im[b] as i64 * wr) >> 14) as i32;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len *= 2;
    }
}

// ------------------------------------------------------------------ sinal de demonstração

fn sin16(p: u32) -> i32 {
    // parábola: erro de ~1,7%, de sobra para uma demonstração
    let t = (p & 0x7FFF) as i32;
    let y = (4 * t * (32768 - t)) >> 15;
    if p & 0x8000 == 0 { y } else { -y }
}

/// As 6 cordas soltas do violão (Hz): E2 A2 D3 G3 B3 E4.
const STRINGS: [u32; 6] = [82, 110, 147, 196, 247, 330];

struct Demo {
    phase: [u32; 3],
    noise: u32,
    sec: u32,
}

impl Demo {
    /// Gera `n` quadros no anel: um dedilhado com 3 harmônicos e um pouco de ruído.
    fn feed(&mut self, n: usize, t_ms: u64) {
        let s = sig();
        let string = ((t_ms / 2000) % 6) as usize;
        self.sec = string as u32;
        let f0 = STRINGS[string] as u64;
        let incs = [((f0 << 32) / RATE as u64) as u32, ((2 * f0 << 32) / RATE as u64) as u32, ((3 * f0 << 32) / RATE as u64) as u32];
        // Envelope: ataque e decaimento a cada 2 s.
        let env = 32768 - ((t_ms % 2000) as i32 * 24).min(30000);
        for _ in 0..n {
            let mut v = 0i32;
            for (k, inc) in incs.iter().enumerate() {
                self.phase[k] = self.phase[k].wrapping_add(*inc);
                v += sin16(self.phase[k] >> 16) >> k; // 1, 1/2, 1/4
            }
            self.noise ^= self.noise << 13;
            self.noise ^= self.noise >> 17;
            self.noise ^= self.noise << 5;
            v = v * env / 32768 / 2 + (self.noise as i32 >> 24) / 4;
            let p = s.pos % HIST;
            s.l[p] = v << 8; // 16 bits -> 24 bits
            s.r[p] = (v / 2) << 8;
            s.pos = s.pos.wrapping_add(1);
        }
    }
}

// ------------------------------------------------------------------ análise

const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// Altura (Hz * 16) por autocorrelação normalizada (YIN simplificado) nas últimas amostras do canal esquerdo.
/// Retorna None se não há sinal periódico claro.
fn detect_pitch(x: &[i32; 2048]) -> Option<u32> {
    const W: usize = 1024;
    const TMAX: usize = 700; // ~69 Hz
    const TMIN: usize = 40; // 1,2 kHz
    let mut d = [0u32; TMAX + 2];
    let mut cm = [0u32; TMAX + 2]; // diferença cumulativa normalizada, Q10
    let mut run: u64 = 0;
    for tau in 1..=TMAX + 1 {
        let mut sum: u64 = 0;
        for j in 0..W {
            let e = (x[j] - x[j + tau]) as i64;
            sum += (e * e) as u64;
        }
        d[tau] = (sum >> 12).min(u32::MAX as u64) as u32;
        run += d[tau] as u64;
        cm[tau] = if run == 0 { 1024 } else { ((d[tau] as u64 * tau as u64 * 1024) / run).min(4096) as u32 };
    }
    // Primeiro mínimo local abaixo do limiar.
    let mut tau = TMIN;
    while tau <= TMAX {
        if cm[tau] < 160 {
            while tau < TMAX && cm[tau + 1] < cm[tau] {
                tau += 1;
            }
            // interpolação parabólica (em Q8)
            let (a, b, c) = (cm[tau - 1] as i64, cm[tau] as i64, cm[tau + 1] as i64);
            let den = a - 2 * b + c;
            let off = if den != 0 { (((a - c) * 256) / (2 * den)).clamp(-128, 128) } else { 0 };
            let tau_q8 = tau as i64 * 256 + off;
            return Some(((RATE as i64 * 16 * 256) / tau_q8.max(1)) as u32);
        }
        tau += 1;
    }
    None
}

/// (nome com oitava, cents) de uma frequência em Hz*16.
fn note_of(f16: u32) -> (Text<8>, i32) {
    let semis_q16 = 12 * (log2_q16(f16 as u64) - log2_q16(440 * 16)); // semitons em Q16
    let q = 69 * 65536 + semis_q16;
    let note = ((q + 32768) >> 16) as i32;
    let cents = (((q - note as i64 * 65536) * 100) >> 16) as i32;
    let mut t = Text::<8>::new();
    let n = note.rem_euclid(12) as usize;
    let _ = write!(t, "{}{}", NOTES[n], note / 12 - 1);
    (t, cents)
}

// ------------------------------------------------------------------ o app

struct Scope {
    g: Option<Gfx>,
    hud: ulib::hud::Hud,
    error: Option<&'static str>,
    real: bool,
    demo: Demo,
    frozen: bool,
    range_db: i32,
    last_frame: u64,
    last_read: u64,
    last_log: u64,
    started: u64,
    bars: [i32; 128], // altura atual de cada coluna do espectro (0..1000)
    peaks: [i32; 128],
    peak_db: [i32; 2], // pico de cada canal (dBFS * 10), com decaimento
    pitch: Option<(Text<8>, i32, u32)>, // nota, cents, Hz*16
    level_db: i32,
    pitch_at: u64,
    fft_ms: u64,
}

fn mix(a: u32, b: u32, pct: u32) -> u32 {
    let ch = |s: u32| ((a >> s & 255) * (100 - pct) + (b >> s & 255) * pct) / 100;
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

impl Scope {
    /// Puxa amostras novas da fonte (entrada USB, ou a demonstração).
    fn pull(&mut self, now: u64) {
        let mut buf = [0i32; 2 * 1024];
        match ulib::capture::read(&mut buf) {
            Some(n) => {
                self.real = true;
                let s = sig();
                for k in 0..n {
                    let p = s.pos % HIST;
                    s.l[p] = buf[2 * k];
                    s.r[p] = buf[2 * k + 1];
                    s.pos = s.pos.wrapping_add(1);
                }
            }
            None => {
                self.real = false;
                let dt = now.saturating_sub(self.last_read).min(100);
                self.demo.feed((dt * RATE as u64 / 1000) as usize, now.saturating_sub(self.started));
            }
        }
        self.last_read = now;
    }

    /// As últimas `out.len()` amostras do canal (16 bits, mais antiga primeiro).
    fn latest(ch: usize, out: &mut [i32]) {
        let s = sig();
        let n = out.len();
        let src = if ch == 0 { &s.l } else { &s.r };
        for (i, o) in out.iter_mut().enumerate() {
            *o = src[(s.pos.wrapping_add(HIST * 2 - n + i)) % HIST] >> 8;
        }
    }

    fn analyse(&mut self, t0: u64) {
        let mut x = [0i32; 2048];
        Self::latest(0, &mut x);
        // Espectro: janela de Hann nas últimas N amostras do canal esquerdo.
        let t = tab();
        let w = work();
        {
            let sg = sig();
            for i in 0..N {
                let v = sg.l[(sg.pos.wrapping_add(HIST * 2 - N + i)) % HIST] >> 8; // 16 bits
                w.re[i] = (v * t.win[i]) >> 14;
                w.im[i] = 0;
            }
        }
        fft();
        let w = work();
        for k in 1..N / 2 {
            let (a, b) = (w.re[k].unsigned_abs(), w.im[k].unsigned_abs());
            let mag = a.max(b) + (a.min(b) * 3 >> 3); // |X| ~ max + 3/8 min
            w.lmag[k] = log2_q8(mag.max(1));
        }
        // 0 dB = senoide de escala cheia = 2^23 de módulo no bin (com a janela de Hann e N = 1024); com N
        // maior o módulo cresce com N/1024.
        let n_gain = log2_q8((N / 1024) as u32);
        let (wd, _) = self.g.as_ref().map_or((1280, 0), |g| (g.width as i32, g.height as i32));
        let cols = ((wd as usize - 48) / 8).clamp(32, 128);
        let range = self.range_db * 256;
        for c in 0..cols {
            // intervalo de bins (em Q8) da coluna, escala log de 50 Hz a 18 kHz
            let (b0, b1) = (bin_q8(c, cols), bin_q8(c + 1, cols));
            let lm = if b1 - b0 < 384 {
                // coluna mais estreita que 1,5 bin: interpola entre os dois bins vizinhos do centro
                let ctr = (b0 + b1) / 2;
                let k = ((ctr >> 8) as usize).clamp(1, N / 2 - 2);
                let fr = (ctr & 255) as i32;
                w.lmag[k] + (w.lmag[k + 1] - w.lmag[k]) * fr / 256
            } else {
                let (lo, hi) = (((b0 >> 8) as usize).max(1), ((b1 >> 8) as usize + 1).min(N / 2 - 1));
                w.lmag[lo..hi.max(lo + 1)].iter().copied().max().unwrap_or(0)
            };
            let db_q8 = (lm - 23 * 256 - n_gain) * 6; // ~ dB * 256
            let h = ((db_q8 + range) * 1000 / range).clamp(0, 1000);
            self.bars[c] = if h > self.bars[c] { h } else { (self.bars[c] - 25).max(h) };
            self.peaks[c] = self.peaks[c].max(self.bars[c]).saturating_sub(4).max(self.bars[c]);
        }
        // Nível e picos por canal (últimas 1024 amostras).
        let mut level = i32::MIN;
        for ch in 0..2 {
            let mut y = [0i32; 1024];
            Self::latest(ch, &mut y);
            let pk = y.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0).max(1);
            let db10 = (log2_q8(pk) - 15 * 256) * 60 / 256; // dBFS * 10 (16 bits: 0 dB = 2^15)
            self.peak_db[ch] = if db10 > self.peak_db[ch] { db10 } else { (self.peak_db[ch] - 12).max(db10) };
            level = level.max(db10);
        }
        self.level_db = level;
        // Afinador: 5 vezes por segundo (a conta é grande).
        if t0.saturating_sub(self.pitch_at) >= 200 {
            self.pitch_at = t0;
            self.pitch = if level > -500 {
                detect_pitch(&x).map(|f16| {
                    let (name, cents) = note_of(f16);
                    (name, cents, f16)
                })
            } else {
                None
            };
        }
    }

    fn draw(&mut self) {
        let Some(g) = self.g.as_mut() else { return };
        let (w, h) = (g.width as i32, g.height as i32);
        let (m, gap) = (24, 16);
        g.clear(BG);

        g.text(m, 12, 3, "Analisador de audio", 0xFFFFFF, TRANSPARENT);
        let src = if self.real { "ENTRADA: Quantum ES 2" } else { "DEMONSTRACAO (sem entrada de audio)" };
        let col = if self.real { 0x60E080 } else { 0xFFC040 };
        g.text(w - m - Gfx::text_width(src, 2), 20, 2, src, col, TRANSPARENT);

        // Osciloscópio (esquerda em cima).
        let top = 56;
        let sh = h * 36 / 100;
        let sw = w * 62 / 100 - m;
        g.fill_rect(m, top, sw, sh, CARD);
        g.rect(m, top, sw, sh, LINE);
        g.text(m + 10, top + 6, 2, "OSCILOSCOPIO", DIM, TRANSPARENT);
        let mid = top + sh / 2;
        g.line(m + 1, mid, m + sw - 2, mid, LINE);
        for q in 1..4 {
            g.line(m + q * sw / 4, top + 24, m + q * sw / 4, top + sh - 2, 0x1E2A44);
        }
        let mut x = [0i32; 2048];
        Self::latest(0, &mut x);
        // gatilho: primeiro cruzamento por zero subindo na primeira metade
        let trig = (1..1024).find(|&i| x[i - 1] < 0 && x[i] >= 0).unwrap_or(0);
        let peak = x[trig..trig + 1024].iter().map(|v| v.unsigned_abs()).max().unwrap_or(1).max(256) as i32;
        let amp = sh / 2 - 28;
        let pw = (sw - 4).max(2);
        let mut prev = (m + 2, mid);
        for px in 0..pw {
            let v = x[trig + px as usize * 1023 / (pw as usize - 1)];
            let p = (m + 2 + px, mid - (v as i64 * amp as i64 / peak as i64) as i32);
            if px > 0 {
                g.line(prev.0, prev.1, p.0, p.1, 0x40E0A0);
            }
            prev = p;
        }

        // Medidores e afinador (direita em cima).
        let rx = m + sw + gap;
        let rw = w - rx - m;
        g.fill_rect(rx, top, rw, sh, CARD);
        g.rect(rx, top, rw, sh, LINE);
        g.text(rx + 10, top + 6, 2, "AFINADOR", DIM, TRANSPARENT);
        match &self.pitch {
            Some((name, cents, f16)) => {
                g.text(rx + 10, top + 30, 8, name.as_str(), 0xFFFFFF, TRANSPARENT);
                let mut t = Text::<32>::new();
                let _ = write!(t, "{}.{} Hz  {:+} cents", f16 / 16, (f16 % 16) * 10 / 16, cents);
                g.text(rx + 10, top + 100, 2, t.as_str(), 0xFFE0A0, TRANSPARENT);
                // agulha: -50..+50 cents
                let (bx, by, bw) = (rx + 14, top + 132, rw - 28);
                g.fill_rect(bx, by, bw, 14, 0x0A0F1C);
                g.fill_rect(bx + bw / 2 - 2, by - 4, 4, 22, 0x60E080);
                let nx = bx + bw / 2 + (*cents).clamp(-50, 50) * bw / 100;
                let c = if cents.abs() <= 5 { 0x60E080 } else { 0xFF6050 };
                g.fill_rect(nx - 4, by - 6, 8, 26, c);
                g.rect(bx, by, bw, 14, LINE);
            }
            None => g.text(rx + 10, top + 40, 2, "toque uma nota...", DIM, TRANSPARENT),
        }
        for ch in 0..2usize {
            let y = top + sh - 58 + ch as i32 * 26;
            let db10 = self.peak_db[ch].clamp(-900, 0);
            let pct = ((db10 + 900) / 9) as u32; // -90..0 dB
            g.fill_rect(rx + 40, y, rw - 130, 16, 0x0A0F1C);
            g.fill_rect(rx + 41, y + 1, (rw - 132) * pct as i32 / 100, 14, mix(0x40D070, 0xFF4040, pct.saturating_sub(60) * 100 / 40));
            g.rect(rx + 40, y, rw - 130, 16, LINE);
            g.text(rx + 10, y + 1, 2, if ch == 0 { "L" } else { "R" }, DIM, TRANSPARENT);
            let mut t = Text::<16>::new();
            let _ = write!(t, "{}.{} dB", db10 / 10, (db10 % 10).abs());
            g.text(rx + rw - 84, y + 1, 1, t.as_str(), 0xFFFFFF, TRANSPARENT);
        }

        // Espectro (embaixo).
        let by = top + sh + gap;
        let bh = h - by - 40;
        g.fill_rect(m, by, w - 2 * m, bh, CARD);
        g.rect(m, by, w - 2 * m, bh, LINE);
        let mut t = Text::<64>::new();
        let _ = write!(t, "ESPECTRO (FFT {N}, faixa {} dB)  {} ms", self.range_db, self.fft_ms);
        g.text(m + 10, by + 6, 2, t.as_str(), DIM, TRANSPARENT);
        let (px, py, pw2, ph) = (m + 12, by + 30, w - 2 * m - 24, bh - 52);
        let cols = ((w as usize - 48) / 8).clamp(32, 128);
        let cwid = pw2 / cols as i32;
        for q in 0..=4 {
            g.line(px, py + ph * q / 4, px + pw2, py + ph * q / 4, 0x1E2A44);
        }
        for c in 0..cols {
            let bar = self.bars[c] * ph / 1000;
            let col = mix(0x2060FF, 0xFF4060, (self.bars[c] / 10) as u32);
            let x0 = px + c as i32 * cwid;
            g.fill_rect(x0, py + ph - bar, cwid - 1, bar, col);
            let pk = self.peaks[c] * ph / 1000;
            g.fill_rect(x0, py + ph - pk - 2, cwid - 1, 2, 0xFFE0A0);
        }
        // marcas de frequência
        for (f, label) in [(100u32, "100"), (1000, "1k"), (10000, "10k")] {
            let c = (0..cols).find(|&c| (bin_q8(c, cols) * RATE as i64 / N as i64) >> 8 >= f as i64).unwrap_or(cols - 1);
            let x0 = px + c as i32 * cwid;
            g.line(x0, py, x0, py + ph, 0x3A4A6C);
            g.text(x0 + 3, py + ph + 6, 1, label, DIM, TRANSPARENT);
        }

        let foot = if self.frozen { "CONGELADO | F1 continua | F2 faixa dB | F3 zera picos | h painel | q sai" } else { "F1 congela | F2 faixa dB | F3 zera picos | h painel | q sai" };
        g.text(m, h - 26, 2, foot, 0xFFE0A0, TRANSPARENT);
        self.hud.draw_strip(g);
        g.present();
    }
}

/// Posição (em bins da FFT, Q8) do começo da coluna `c` (de `cols`): escala log de 50 Hz a 18 kHz.
fn bin_q8(c: usize, cols: usize) -> i64 {
    // hz = 50 * (360)^(c/cols): 2^(l2/256) com a parte inteira por shift e a fração por 1 + f (0,6565 + 0,3435 f)
    let l2 = log2_q8(360) as i64 * c as i64 / cols as i64;
    let (int, frac) = (l2 >> 8, l2 & 255);
    let hz_q8 = ((50i64 << 8) << int) * (256 + frac * (168 + 88 * frac / 256) / 256) / 256;
    hz_q8 * N as i64 / RATE as i64
}

impl App for Scope {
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
                println!("[espectro] modo grafico {}x{}", g.width, g.height);
                self.g = Some(g);
            }
            Err(e) => {
                println!("[espectro] ERRO: {e}");
                self.error = Some(e);
            }
        }
        self.started = ulib::uptime_ms();
        self.last_read = self.started;
    }
    fn wants_exit(&self) -> bool {
        self.error.is_some()
    }
    fn on_press(&mut self, pos: usize) {
        match pos {
            0 => self.frozen = !self.frozen,
            1 => self.range_db = if self.range_db == 60 { 90 } else if self.range_db == 90 { 120 } else { 60 },
            2 => {
                self.peaks = [0; 128];
                self.peak_db = [-900; 2];
            }
            _ => {}
        }
    }
    fn on_char(&mut self, c: u8) {
        match c {
            b' ' | b'1' => self.on_press(0),
            b'2' => self.on_press(1),
            b'3' => self.on_press(2),
            b'h' | b'H' => self.hud.toggle(),
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        let now = ulib::uptime_ms();
        if self.g.is_none() {
            return false;
        }
        // Puxa as amostras sempre (o anel do kernel é pequeno), mesmo congelado.
        self.pull(now);
        if now.saturating_sub(self.last_frame) < FRAME_MS {
            return false;
        }
        self.last_frame = now;
        if !self.frozen {
            let t0 = ulib::uptime_ms();
            self.analyse(now);
            self.fft_ms = ulib::uptime_ms().saturating_sub(t0);
        }
        self.draw();
        if now.saturating_sub(self.last_log) >= 1000 {
            self.last_log = now;
            let (nota, cents, hz) = match &self.pitch {
                Some((n, c, f)) => (n.as_str(), *c, *f / 16),
                None => ("--", 0, 0),
            };
            println!(
                "[espectro] fonte {} | nivel {} dB*10 | nota {} {:+} cents ({} Hz) | analise {} ms",
                if self.real { "entrada" } else { "demo" },
                self.level_db,
                nota,
                cents,
                hz,
                self.fft_ms
            );
        }
        true
    }
    fn on_exit(&mut self) {
        println!("[espectro] fim");
        self.g = None; // Drop: sai do modo gráfico e o console volta a desenhar
    }
}

fn main() {
    app::run(&mut Scope {
        g: None,
        hud: ulib::hud::Hud::new(),
        error: None,
        real: false,
        demo: Demo { phase: [0; 3], noise: 0x2545_F491, sec: 0 },
        frozen: false,
        range_db: 90,
        last_frame: 0,
        last_read: 0,
        last_log: 0,
        started: 0,
        bars: [0; 128],
        peaks: [0; 128],
        peak_db: [-900; 2],
        pitch: None,
        level_db: -900,
        pitch_at: 0,
        fft_ms: 0,
    });
}
