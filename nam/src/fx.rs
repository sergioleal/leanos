//! Efeitos simples da cadeia de guitarra: noise gate, EQ de biquads e ganho com rampa.
//! `no_std`, sem libm (exp, seno/cosseno e raiz quadrada proprios, em f64, so na configuracao).
//! O processamento por amostra e em f32.

use alloc::vec::Vec;

const LN2: f64 = core::f64::consts::LN_2;
const LN10: f64 = core::f64::consts::LN_10;
const PI: f64 = core::f64::consts::PI;

/// e^x por reducao de argumento (x = k ln2 + r) e serie de Taylor.
pub(crate) fn exp(x: f64) -> f64 {
    if x < -700.0 {
        return 0.0;
    }
    let x = x.min(700.0);
    let k = (x / LN2 + if x >= 0.0 { 0.5 } else { -0.5 }) as i64;
    let r = x - k as f64 * LN2;
    let (mut term, mut sum) = (1.0f64, 1.0f64);
    for n in 1..24 {
        term *= r / n as f64;
        sum += term;
    }
    sum * f64::from_bits(((k + 1023) as u64) << 52)
}

pub fn sqrt(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut g = if x > 1.0 { x } else { 1.0 };
    for _ in 0..60 {
        g = 0.5 * (g + x / g);
    }
    g
}

/// (cos x, sin x) para |x| <= pi.
pub(crate) fn cos_sin(x: f64) -> (f64, f64) {
    let x2 = x * x;
    let (mut c, mut s, mut tc, mut ts) = (1.0f64, x, 1.0f64, x);
    for n in 1..30u32 {
        tc *= -x2 / ((2 * n - 1) as f64 * (2 * n) as f64);
        ts *= -x2 / ((2 * n) as f64 * (2 * n + 1) as f64);
        c += tc;
        s += ts;
    }
    (c, s)
}

/// dB -> razao de amplitude.
pub fn db_to_lin(db: f32) -> f32 {
    exp(db as f64 * LN10 / 20.0) as f32
}

/// Coeficiente de um filtro de 1 polo com constante de tempo `ms` (por amostra).
fn pole(sample_rate: f32, ms: f32) -> f32 {
    if ms <= 0.0 {
        return 1.0;
    }
    (1.0 - exp(-1.0 / (ms as f64 * 1e-3 * sample_rate as f64))) as f32
}

// ---------------------------------------------------------------------------------------
// Noise gate
// ---------------------------------------------------------------------------------------

/// Noise gate com histerese e hold: abre quando o nivel passa de `open_db`, fecha quando cai
/// abaixo de `open_db - hyst_db` (depois do hold) e o ganho vai ate `floor_db` com rampas.
pub struct Gate {
    open_thr: f32,
    close_thr: f32,
    env: f32,
    env_decay: f32,
    gain: f32,
    attack: f32,
    release: f32,
    floor: f32,
    hold_len: u32,
    hold: u32,
    open: bool,
}

impl Gate {
    pub fn new(sample_rate: f32, open_db: f32, hyst_db: f32, attack_ms: f32, hold_ms: f32, release_ms: f32, floor_db: f32) -> Gate {
        Gate {
            open_thr: db_to_lin(open_db),
            close_thr: db_to_lin(open_db - hyst_db.max(0.0)),
            env: 0.0,
            env_decay: 1.0 - pole(sample_rate, 8.0), // o pico do detector cai em ~8 ms (o hold segura os ciclos graves)
            gain: 1.0,
            attack: pole(sample_rate, attack_ms),
            release: pole(sample_rate, release_ms),
            floor: db_to_lin(floor_db),
            hold_len: (hold_ms * 1e-3 * sample_rate) as u32,
            hold: 0,
            open: true,
        }
    }

    pub fn reset(&mut self) {
        self.env = 0.0;
        self.gain = 1.0;
        self.hold = 0;
        self.open = true;
    }

    /// Troca os parametros SEM zerar o estado (detector, ganho, hold): mudar o controle ao vivo nao gera salto.
    /// Os mesmos argumentos de `new`; nao aloca.
    pub fn set_params(&mut self, sample_rate: f32, open_db: f32, hyst_db: f32, attack_ms: f32, hold_ms: f32, release_ms: f32, floor_db: f32) {
        self.open_thr = db_to_lin(open_db);
        self.close_thr = db_to_lin(open_db - hyst_db.max(0.0));
        self.attack = pole(sample_rate, attack_ms);
        self.release = pole(sample_rate, release_ms);
        self.floor = db_to_lin(floor_db);
        self.hold_len = (hold_ms * 1e-3 * sample_rate) as u32;
    }

    /// Fator de ganho atual (1.0 = aberto, `floor` = fechado).
    pub fn gain(&self) -> f32 {
        self.gain
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        for x in buf.iter_mut() {
            let a = x.abs();
            self.env = if a > self.env { a } else { self.env * self.env_decay };
            if self.env > self.open_thr {
                self.open = true;
                self.hold = self.hold_len;
            } else if self.open && self.env < self.close_thr {
                if self.hold > 0 {
                    self.hold -= 1;
                } else {
                    self.open = false;
                }
            } else if self.open {
                self.hold = self.hold_len;
            }
            let target = if self.open { 1.0 } else { self.floor };
            let coef = if target > self.gain { self.attack } else { self.release };
            self.gain += (target - self.gain) * coef;
            *x *= self.gain;
        }
    }
}

// ---------------------------------------------------------------------------------------
// EQ (biquads, receitas do "Audio EQ Cookbook")
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BandKind {
    HighPass,
    LowPass,
    LowShelf,
    HighShelf,
    Peak,
}

/// Uma banda do EQ. `gain_db` so vale para Peak e as prateleiras; `q` ~0,707 e "plano".
#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub kind: BandKind,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
}

struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn new(band: &Band, fs: f32) -> Biquad {
        let w0 = 2.0 * PI * (band.freq as f64).clamp(10.0, fs as f64 * 0.49) / fs as f64;
        let (c, s) = cos_sin(w0);
        let alpha = s / (2.0 * (band.q as f64).max(0.05));
        let a = exp(band.gain_db as f64 * LN10 / 40.0);
        let beta = 2.0 * sqrt(a) * alpha;
        let (b0, b1, b2, a0, a1, a2) = match band.kind {
            BandKind::Peak => (1.0 + alpha * a, -2.0 * c, 1.0 - alpha * a, 1.0 + alpha / a, -2.0 * c, 1.0 - alpha / a),
            BandKind::LowShelf => (
                a * ((a + 1.0) - (a - 1.0) * c + beta),
                2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - beta),
                (a + 1.0) + (a - 1.0) * c + beta,
                -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - beta,
            ),
            BandKind::HighShelf => (
                a * ((a + 1.0) + (a - 1.0) * c + beta),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                a * ((a + 1.0) + (a - 1.0) * c - beta),
                (a + 1.0) - (a - 1.0) * c + beta,
                2.0 * ((a - 1.0) - (a + 1.0) * c),
                (a + 1.0) - (a - 1.0) * c - beta,
            ),
            BandKind::HighPass => ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha),
            BandKind::LowPass => ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha),
        };
        Biquad {
            b0: (b0 / a0) as f32,
            b1: (b1 / a0) as f32,
            b2: (b2 / a0) as f32,
            a1: (a1 / a0) as f32,
            a2: (a2 / a0) as f32,
            z1: 0.0,
            z2: 0.0,
        }
    }

    /// Forma transposta II.
    #[inline]
    fn process(&mut self, buf: &mut [f32]) {
        let (b0, b1, b2, a1, a2) = (self.b0, self.b1, self.b2, self.a1, self.a2);
        let (mut z1, mut z2) = (self.z1, self.z2);
        for x in buf.iter_mut() {
            let y = b0 * *x + z1;
            z1 = b1 * *x - a1 * y + z2;
            z2 = b2 * *x - a2 * y;
            *x = y;
        }
        self.z1 = z1;
        self.z2 = z2;
    }
}

/// EQ: uma fila de biquads.
pub struct Eq {
    bands: Vec<Biquad>,
}

impl Eq {
    pub fn new(sample_rate: f32, bands: &[Band]) -> Eq {
        Eq { bands: bands.iter().map(|b| Biquad::new(b, sample_rate)).collect() }
    }

    /// EQ "plano" (sem bandas).
    pub fn flat() -> Eq {
        Eq { bands: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.bands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bands.is_empty()
    }

    pub fn reset(&mut self) {
        for b in &mut self.bands {
            b.z1 = 0.0;
            b.z2 = 0.0;
        }
    }

    /// Troca a banda `index` (coeficientes novos) mantendo o estado do filtro: sem clique ao mover o controle e
    /// sem alocar. Indice fora da faixa e ignorado.
    pub fn set_band(&mut self, index: usize, sample_rate: f32, band: &Band) {
        if let Some(old) = self.bands.get_mut(index) {
            let nb = Biquad::new(band, sample_rate);
            *old = Biquad { z1: old.z1, z2: old.z2, ..nb };
        }
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        for b in &mut self.bands {
            b.process(buf);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Ganho com rampa (volume sem "clique")
// ---------------------------------------------------------------------------------------

/// Ganho que anda ate o alvo com um polo (constante de tempo em ms), sem estalo ao mudar.
pub struct Gain {
    cur: f32,
    target: f32,
    coef: f32,
}

impl Gain {
    pub fn new(sample_rate: f32, db: f32, ramp_ms: f32) -> Gain {
        let g = db_to_lin(db);
        Gain { cur: g, target: g, coef: pole(sample_rate, ramp_ms) }
    }

    pub fn set_db(&mut self, db: f32) {
        self.target = db_to_lin(db);
    }

    pub fn current(&self) -> f32 {
        self.cur
    }

    /// Vai direto ao alvo, sem rampa.
    pub fn snap(&mut self) {
        self.cur = self.target;
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        if (self.cur - self.target).abs() < 1e-7 {
            self.cur = self.target;
            let g = self.cur;
            for x in buf.iter_mut() {
                *x *= g;
            }
            return;
        }
        for x in buf.iter_mut() {
            self.cur += (self.target - self.cur) * self.coef;
            *x *= self.cur;
        }
    }
}
