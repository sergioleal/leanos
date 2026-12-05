//! Plugin LOPS `com.leanos.delay`: dobra humanizada. Porte, mono e sem `spread`, do bloco Delay do PluginBoard
//! (`crates/engine/src/delay.rs`, codigo do mesmo autor). Soma ao som original uma copia que soa como outro musico
//! tocando junto, nao como um eco: o atraso passeia ao acaso dentro de uma faixa (timing); esse passeio, com velocidade
//! limitada, desafina a copia alguns cents (afinacao); o volume da copia oscila ao acaso (dinamica); e a copia passa por
//! um filtro proprio, sem graves (timbre).
//!
//! Diferencas para o original (de proposito): mono (uma linha, nao duas; o resultado e o do original alimentado com o
//! mesmo sinal nos dois canais, canal 0); sem `spread` (lados opostos) nem `double_recorded` (audio gravado); `no_std`
//! (sem `exp`/`powf` da `std`: usa `nam::fx`); o gerador de numeros ao acaso comeca sempre da mesma semente (`SEED`), entao a
//! mesma entrada da a mesma saida depois de `reset`; os coeficientes sao calculados quando um parametro muda, nao a cada bloco.
//!
//! Parametros: `min` e `max` (ms, 0 a 100; faixa em que o atraso passeia; `max` nunca fica abaixo de `min`), `level` (dB,
//! -60 = mudo, nivel da copia), `detune` (cents, 0 a 50; 0 = atraso parado no meio da faixa), `dynamics` (dB, 0 a 12),
//! `tone` (0 = escura, 2 kHz .. 1 = aberta, 20 kHz). Os padroes de `detune`, `dynamics` e `tone` sao os do exemplo
//! `dobra.rs` do PluginBoard (6 cents, 1,5 dB, 0,6).
//! Memoria: uma linha de atraso de ~75 KiB, alocada em `new` (nunca em `process`). Latencia declarada 0 (a copia e que atrasa).
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::TAU;
use lops::{ParamDesc, Plugin, PluginDesc};
use nam::fx;

/// Maior atraso aceito, em ms.
pub const MAX_DELAY_MS: f32 = 100.0;
/// Maior taxa de amostragem prevista para a linha de atraso.
const MAX_RATE: f32 = 192_000.0;
/// Corte do passa-altas da copia: graves dobrados so embolam a fase.
const COPY_HIGHPASS_HZ: f32 = 120.0;
const MIN_DB: f32 = -60.0;
const MAX_DB: f32 = 12.0;
/// Semente do gerador: fixa, para a saida ser repetivel.
pub const SEED: u32 = 0x5eed_0001;

static PARAMS: [ParamDesc; 6] = [
    ParamDesc::new(c"min", c"ms", 0.0, MAX_DELAY_MS, 12.0),
    ParamDesc::new(c"max", c"ms", 0.0, MAX_DELAY_MS, 25.0),
    ParamDesc::new(c"level", c"dB", MIN_DB, MAX_DB, 0.0),
    ParamDesc::new(c"detune", c"cents", 0.0, 50.0, 6.0),
    ParamDesc::new(c"dynamics", c"dB", 0.0, 12.0, 1.5),
    ParamDesc::new(c"tone", c"", 0.0, 1.0, 0.6),
];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.delay", c"Delay", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

/// Funcoes numericas do plugin (as mesmas usadas pelo teste de referencia).
pub mod mat {
    use super::*;

    /// e^x em f32 (via `nam::fx::exp`).
    pub fn exp(x: f32) -> f32 {
        fx::exp(x as f64) as f32
    }

    /// 10^x em f32.
    pub fn pow10(x: f32) -> f32 {
        fx::exp(x as f64 * core::f64::consts::LN_10) as f32
    }

    /// dB -> ganho linear; `MIN_DB` ou menos e mudo.
    pub fn db_to_linear(db: f32) -> f32 {
        if db <= MIN_DB {
            0.0
        } else {
            pow10(db / 20.0)
        }
    }
}

/// Gerador xorshift: barato e sem alocacao.
struct Rng(u32);

impl Rng {
    /// Uniforme em [0, 1).
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// Ajustes convertidos para a taxa de amostragem.
#[derive(Clone, Copy)]
struct Coefs {
    lo: f32,
    hi: f32,
    level_db: f32,
    dynamics: f32,
    /// Velocidade maxima do atraso, em ms por amostra.
    slew: f32,
    lp: f32,
    hp: f32,
    gain_glide: f32,
}

impl Coefs {
    fn new(p: &[f32; 6], sr: f32) -> Self {
        let lo = p[0].clamp(0.0, MAX_DELAY_MS);
        let hi = p[1].clamp(lo, MAX_DELAY_MS);
        let detune = p[3].clamp(0.0, 50.0);
        let cutoff = 2000.0 * mat::pow10(p[5].clamp(0.0, 1.0));
        Self {
            lo,
            hi,
            level_db: p[2].clamp(MIN_DB, MAX_DB),
            dynamics: p[4].clamp(0.0, 12.0),
            // Mudar o atraso a uma taxa r (s/s) desloca a altura em ~1731*r cents: daqui a velocidade que da `detune` cents.
            slew: detune / 1731.0 * 1000.0 / sr,
            lp: 1.0 - mat::exp(-TAU * cutoff / sr),
            hp: mat::exp(-TAU * COPY_HIGHPASS_HZ / sr),
            gain_glide: 1.0 - mat::exp(-1.0 / (0.25 * sr)),
        }
    }
}

/// O "outro musico": quanto ele se afasta do original (sempre dentro da faixa) e com que volume toca, amostra a amostra.
struct Humanizer {
    rng: Rng,
    /// Afastamento atual e o alvo para onde ele anda, em ms.
    cur_ms: f32,
    target_ms: f32,
    /// Amostras ate sortear o proximo alvo de afastamento / de volume.
    until_target: u32,
    until_gain: u32,
    /// Volume da copia (dB): atual e alvo.
    gain_db: f32,
    gain_target_db: f32,
    started: bool,
}

impl Humanizer {
    fn new(seed: u32) -> Self {
        Self { rng: Rng(seed.max(1)), cur_ms: 0.0, target_ms: 0.0, until_target: 0, until_gain: 0, gain_db: 0.0, gain_target_db: 0.0, started: false }
    }

    /// Avanca uma amostra: (afastamento em ms, ganho linear da copia).
    fn step(&mut self, k: &Coefs, sr: f32) -> (f32, f32) {
        let (lo, hi) = (k.lo, k.hi);
        if !self.started {
            self.started = true;
            self.cur_ms = self.rng.range(lo, hi);
            self.target_ms = self.cur_ms;
            self.gain_db = 0.0;
        }
        // Timing: novo alvo dentro da faixa a cada 0,4-1,5 s; o atraso anda ate ele com a velocidade limitada pela afinacao.
        if self.until_target == 0 {
            self.target_ms = self.rng.range(lo, hi);
            self.until_target = (self.rng.range(0.4, 1.5) * sr) as u32;
        }
        self.until_target -= 1;
        // A faixa pode ter mudado: o alvo nunca sai dela. Sem afinacao o atraso nao anda (saltar estalaria): fica no meio.
        self.target_ms = self.target_ms.clamp(lo, hi);
        if k.slew > 0.0 {
            let step = (self.target_ms - self.cur_ms).clamp(-k.slew, k.slew);
            self.cur_ms = (self.cur_ms + step).clamp(lo, hi);
        } else {
            self.cur_ms = (lo + hi) / 2.0;
        }
        // Dinamica: o volume da copia oscila +-`dynamics` dB.
        if self.until_gain == 0 {
            self.gain_target_db = self.rng.range(-k.dynamics, k.dynamics);
            self.until_gain = (self.rng.range(0.3, 1.2) * sr) as u32;
        }
        self.until_gain -= 1;
        self.gain_db += (self.gain_target_db - self.gain_db) * k.gain_glide;
        (self.cur_ms, mat::db_to_linear(k.level_db + self.gain_db))
    }
}

/// Timbre da copia: passa-baixas (brilho) e passa-altas (sem graves).
#[derive(Default, Clone, Copy)]
struct CopyFilter {
    lowpass: f32,
    highpass_in: f32,
    highpass_out: f32,
}

impl CopyFilter {
    fn run(&mut self, x: f32, k: &Coefs) -> f32 {
        self.lowpass += (x - self.lowpass) * k.lp;
        let high = k.hp * (self.highpass_out + self.lowpass - self.highpass_in);
        self.highpass_in = self.lowpass;
        self.highpass_out = high;
        high
    }
}

pub struct DelayPlugin {
    sr: f32,
    /// Parametros em unidades reais.
    p: [f32; 6],
    k: Coefs,
    line: Vec<f32>,
    pos: usize,
    human: Humanizer,
    filter: CopyFilter,
}

impl Plugin for DelayPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        let len = (MAX_RATE * MAX_DELAY_MS / 1000.0) as usize + 4;
        let p = [12.0, 25.0, 0.0, 6.0, 1.5, 0.6];
        DelayPlugin { sr: sample_rate, p, k: Coefs::new(&p, sample_rate), line: vec![0.0; len], pos: 0, human: Humanizer::new(SEED), filter: CopyFilter::default() }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        if let Some(slot) = self.p.get_mut(index as usize) {
            *slot = value;
            self.k = Coefs::new(&self.p, self.sr);
        }
    }

    fn param(&self, index: u32) -> f32 {
        self.p.get(index as usize).copied().unwrap_or(0.0)
    }

    fn reset(&mut self) {
        // Zera a linha, o filtro e o gerador; mantem parametros.
        self.line.fill(0.0);
        self.pos = 0;
        self.human = Humanizer::new(SEED);
        self.filter = CopyFilter::default();
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let frames = input.len().min(output.len());
        let sr = self.sr;
        let len = self.line.len();
        let k = self.k;
        for f in 0..frames {
            let (ms, g) = self.human.step(&k, sr);
            let d = (ms * sr / 1000.0).clamp(0.0, (len - 2) as f32);
            let read = self.pos as f32 + len as f32 - d;
            let fl = (read as usize) as f32; // read >= 0: truncar = floor
            let i0 = fl as usize % len;
            let i1 = (i0 + 1) % len;
            let frac = read - fl;
            let x = input[f];
            self.line[self.pos] = x;
            let wet = self.line[i0] * (1.0 - frac) + self.line[i1] * frac;
            let copy = self.filter.run(wet, &k) * g;
            output[f] = x + copy;
            self.pos = (self.pos + 1) % len;
        }
    }

    fn memory(&self) -> usize {
        core::mem::size_of::<Self>() + self.line.capacity() * 4
    }
}
