//! Plugin LOPS `com.leanos.octave`: octaver (transposicao de -36 a +36 semitons somada ao som original). Porte, mono, do
//! bloco Octave do PluginBoard (`crates/engine/src/octave.rs`, codigo do mesmo autor): uma cabeca le uma linha de atraso a
//! uma velocidade diferente da de escrita (a razao de frequencia); perto do limite uma segunda cabeca nasce uma janela
//! adiante (ou atras) e assume num crossfade; antes do salto a nova cabeca procura, numa faixa pequena, a posicao cuja
//! forma de onda mais se parece com a da cabeca atual (SOLA), para o crossfade ficar em fase.
//!
//! Diferencas para o original (de proposito): mono (uma linha, nao duas; o resultado e o do original alimentado com o
//! mesmo sinal nos dois canais); `no_std` (sem `powf`/`cos`/`sin` da `std`: usa `nam::fx`); a curva do crossfade e uma
//! tabela calculada em `new` (os mesmos valores, sem custo por amostra); `dry` e `wet` mudam com rampa de ~5 ms (o original
//! trocava o ganho de uma vez, o que estala), sem alterar a saida quando os parametros nao mudam.
//!
//! Parametros: `shift` (semitons, -36 a 36; -12 = oitava abaixo), `dry` (dB, -60 = mudo), `wet` (dB, -60 = mudo).
//! Memoria: uma linha de atraso de ~108 KiB, alocada em `new` (nunca em `process`). Latencia declarada 0: o som original sai
//! sem atraso; a voz transposta tem o atraso proprio do metodo (de 2 amostras a ~50 ms, conforme a razao).
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::FRAC_PI_2;
use lops::{ParamDesc, Plugin, PluginDesc};
use nam::fx;

/// Maior transposicao aceita, em semitons.
pub const MAX_SHIFT_SEMITONES: f32 = 36.0;
const MIN_DB: f32 = -60.0;
const MAX_DB: f32 = 12.0;
/// Distancia entre o salto e o ponto de chegada, em ms.
const WINDOW_MS: f32 = 40.0;
/// Quanto a nova cabeca pode se afastar do ponto de chegada para cair em fase, em ms (±).
const SEARCH_MS: f32 = 8.0;
/// Trecho comparado na busca, em ms.
const MATCH_MS: f32 = 5.0;
/// Crossfade entre as cabecas, em ms.
const FADE_MS: f32 = 10.0;
/// Menor atraso de uma cabeca, em amostras: a interpolacao nunca le a posicao que ainda vai ser escrita.
const MIN_DELAY: f32 = 2.0;
/// Maior taxa de amostragem prevista para a linha de atraso.
const MAX_RATE: f32 = 192_000.0;
/// Constante de tempo da rampa de `dry` e `wet`, em ms.
const RAMP_MS: f64 = 5.0;

static PARAMS: [ParamDesc; 3] = [
    ParamDesc::new(c"shift", c"st", -MAX_SHIFT_SEMITONES, MAX_SHIFT_SEMITONES, -12.0),
    ParamDesc::new(c"dry", c"dB", MIN_DB, MAX_DB, 0.0),
    ParamDesc::new(c"wet", c"dB", MIN_DB, MAX_DB, 0.0),
];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.octave", c"Octave", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

/// Funcoes numericas do plugin (as mesmas usadas pelo teste de referencia).
pub mod mat {
    use super::*;

    /// Razao de frequencia de `st` semitons: 2^(st/12).
    pub fn ratio(st: f32) -> f32 {
        let st = st.clamp(-MAX_SHIFT_SEMITONES, MAX_SHIFT_SEMITONES);
        fx::exp(st as f64 / 12.0 * core::f64::consts::LN_2) as f32
    }

    /// dB -> ganho linear; `MIN_DB` ou menos e mudo.
    pub fn db_to_linear(db: f32) -> f32 {
        let db = db.clamp(MIN_DB, MAX_DB);
        if db <= MIN_DB {
            0.0
        } else {
            fx::db_to_lin(db)
        }
    }

    /// (cos^2, sin^2) de `t * pi/2`: ganhos do crossfade em fase (somam 1).
    pub fn fade_gains(t: f32) -> (f32, f32) {
        let (c, s) = fx::cos_sin((t * FRAC_PI_2) as f64);
        let (c, s) = (c as f32, s as f32);
        (c * c, s * s)
    }

    /// Raiz quadrada de f32 (so para comparar correlacoes).
    pub fn sqrt(x: f32) -> f32 {
        fx::sqrt(x as f64) as f32
    }
}

pub struct OctavePlugin {
    sr: f32,
    /// Parametros em unidades reais.
    p: [f32; 3],
    ratio: f32,
    dry_t: f32,
    wet_t: f32,
    dry: f32,
    wet: f32,
    /// Antes do primeiro `process`, mudar `dry`/`wet` vai direto ao alvo (sem rampa).
    primed: bool,
    ramp: f32,
    line: Vec<f32>,
    pos: usize,
    /// Atraso de cada cabeca, em amostras.
    delay: [f32; 2],
    active: usize,
    /// Posicao no crossfade (indice da tabela); `None` parado.
    fade: Option<usize>,
    /// Ganhos (antigo, novo) de cada amostra do crossfade.
    fade_table: Vec<(f32, f32)>,
    window: f32,
    search: usize,
    n: usize,
}

/// round() para x >= 0 (meio para cima, como f32::round), sem std.
fn arredonda(x: f32) -> usize {
    let t = x as usize;
    if x - t as f32 >= 0.5 { t + 1 } else { t }
}

impl OctavePlugin {
    fn ms(&self, v: f32) -> f32 {
        v * self.sr.min(MAX_RATE) / 1000.0
    }

    /// Amostra com atraso fracionario `d`.
    fn tap(&self, d: f32) -> f32 {
        let len = self.line.len();
        let read = self.pos as f32 + len as f32 - d;
        let fl = (read as usize) as f32; // read >= 0: truncar = floor
        let i0 = fl as usize % len;
        let i1 = (i0 + 1) % len;
        let frac = read - fl;
        self.line[i0] * (1.0 - frac) + self.line[i1] * frac
    }

    /// "Soma dos dois canais" do original (dois canais iguais): 2x a amostra, com atraso inteiro `d`.
    fn mono(&self, d: usize) -> f32 {
        let len = self.line.len();
        let v = self.line[(self.pos + len - d % len) % len];
        v + v
    }

    /// Atraso em `lo..=hi`, perto de `target` (± `search`), cujo trecho de `n` amostras mais se parece com o da cabeca em
    /// `from` (correlacao normalizada). Procura de 2 em 2 amostras e refina em volta do melhor.
    fn best_match(&self, from: f32, target: f32, search: usize, n: usize, lo: usize, hi: usize) -> f32 {
        let base = arredonda(from);
        let score = |d: usize| {
            let (mut xy, mut yy) = (0.0f32, 1e-9f32);
            for j in (0..n).step_by(2) {
                let y = self.mono(d + j);
                xy += self.mono(base + j) * y;
                yy += y * y;
            }
            xy / mat::sqrt(yy)
        };
        let t = arredonda(target);
        let first = t.saturating_sub(search).max(lo);
        let last = (t + search).min(hi);
        if first > last {
            return target.clamp(lo as f32, hi as f32);
        }
        let mut best = (first, f32::MIN);
        for d in (first..=last).step_by(2) {
            let s = score(d);
            if s > best.1 {
                best = (d, s);
            }
        }
        for d in [best.0.saturating_sub(1), best.0 + 1] {
            if (first..=last).contains(&d) {
                let s = score(d);
                if s > best.1 {
                    best = (d, s);
                }
            }
        }
        // Mantem a fracao da cabeca atual: as duas ficam alinhadas.
        best.0 as f32 + (from - base as f32)
    }
}

impl Plugin for OctavePlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        // Janela, busca dos dois lados, trecho comparado e o que uma cabeca a 8x (3 oitavas) anda durante um crossfade.
        let ms_total = WINDOW_MS + 2.0 * SEARCH_MS + MATCH_MS + 8.0 * FADE_MS;
        let len = (MAX_RATE * ms_total / 1000.0) as usize + 8;
        let mut s = OctavePlugin {
            sr: sample_rate,
            p: [-12.0, 0.0, 0.0],
            ratio: 0.5,
            dry_t: 1.0,
            wet_t: 1.0,
            dry: 1.0,
            wet: 1.0,
            primed: false,
            ramp: (1.0 - fx::exp(-1.0 / (RAMP_MS * 1e-3 * sample_rate as f64))) as f32,
            line: vec![0.0; len],
            pos: 0,
            delay: [MIN_DELAY; 2],
            active: 0,
            fade: None,
            fade_table: Vec::new(),
            window: 0.0,
            search: 0,
            n: 0,
        };
        s.window = s.ms(WINDOW_MS);
        s.search = s.ms(SEARCH_MS) as usize;
        s.n = s.ms(MATCH_MS) as usize;
        let fade_len = s.ms(FADE_MS).max(1.0);
        // A sequencia de `t` do crossfade e sempre a mesma (0, 1/L, 2/L, ... em f32): a tabela guarda os ganhos de cada passo.
        let mut t = 0.0f32;
        loop {
            s.fade_table.push(mat::fade_gains(t));
            t += 1.0 / fade_len;
            if t >= 1.0 {
                break;
            }
        }
        s.ratio = mat::ratio(-12.0);
        s
    }

    fn set_param(&mut self, index: u32, value: f32) {
        match index {
            0 => {
                self.p[0] = value;
                self.ratio = mat::ratio(value);
            }
            1 => {
                self.p[1] = value;
                self.dry_t = mat::db_to_linear(value);
                if !self.primed {
                    self.dry = self.dry_t;
                }
            }
            2 => {
                self.p[2] = value;
                self.wet_t = mat::db_to_linear(value);
                if !self.primed {
                    self.wet = self.wet_t;
                }
            }
            _ => {}
        }
    }

    fn param(&self, index: u32) -> f32 {
        self.p.get(index as usize).copied().unwrap_or(0.0)
    }

    fn reset(&mut self) {
        // Zera a linha e as cabecas; mantem parametros.
        self.line.fill(0.0);
        self.pos = 0;
        self.delay = [MIN_DELAY; 2];
        self.active = 0;
        self.fade = None;
        self.dry = self.dry_t;
        self.wet = self.wet_t;
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        self.primed = true;
        let frames = input.len().min(output.len());
        let (window, search, n) = (self.window, self.search, self.n);
        // O atraso de uma cabeca muda (1 - razao) amostras por amostra: e isso que muda a altura.
        let drift = 1.0 - self.ratio;
        // O que a cabeca anda durante um crossfade, mais folga.
        let fade_len = self.ms(FADE_MS).max(1.0);
        let travel = drift.abs() * fade_len + 1.0;
        let lo = MIN_DELAY;
        let hi = lo + window + 2.0 * search as f32 + travel;
        let max_d = (self.line.len() - n - 4) as f32;
        let len = self.line.len();
        let ramp = self.ramp;
        for f in 0..frames {
            self.line[self.pos] = input[f];
            for d in &mut self.delay {
                *d = (*d + drift).clamp(lo, max_d);
            }
            let a = self.active;
            if self.fade.is_none() {
                // Subindo, o atraso cai ate `lo` e a nova cabeca nasce uma janela atras; descendo, cresce ate `hi` e ela
                // nasce uma janela a frente.
                let jump = if drift < 0.0 && self.delay[a] <= lo + travel {
                    Some(self.delay[a] + window)
                } else if drift > 0.0 && self.delay[a] >= hi - travel {
                    Some(self.delay[a] - window)
                } else {
                    None
                };
                if let Some(target) = jump {
                    let first = lo as usize + search;
                    let last = (max_d as usize).min(hi as usize + search);
                    self.delay[1 - a] = self.best_match(self.delay[a], target, search, n, first, last);
                    self.fade = Some(0);
                }
            }
            let (g_old, g_new) = match self.fade {
                Some(k) => self.fade_table[k],
                None => (1.0, 0.0),
            };
            // Rampa dos ganhos (parada quando ja no alvo)
            if self.dry != self.dry_t {
                self.dry += (self.dry_t - self.dry) * ramp;
                if (self.dry - self.dry_t).abs() < 1e-7 {
                    self.dry = self.dry_t;
                }
            }
            if self.wet != self.wet_t {
                self.wet += (self.wet_t - self.wet) * ramp;
                if (self.wet - self.wet_t).abs() < 1e-7 {
                    self.wet = self.wet_t;
                }
            }
            let x = self.line[self.pos];
            let mut wet = self.tap(self.delay[a]) * g_old;
            if g_new > 0.0 {
                wet += self.tap(self.delay[1 - a]) * g_new;
            }
            output[f] = x * self.dry + wet * self.wet;
            if let Some(k) = self.fade {
                if k + 1 >= self.fade_table.len() {
                    self.active = 1 - a;
                    self.fade = None;
                } else {
                    self.fade = Some(k + 1);
                }
            }
            self.pos = (self.pos + 1) % len;
        }
    }

    fn memory(&self) -> usize {
        core::mem::size_of::<Self>() + (self.line.capacity() + 2 * self.fade_table.capacity()) * 4
    }
}
