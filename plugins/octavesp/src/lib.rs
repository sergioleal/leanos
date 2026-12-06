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
use core::cell::Cell;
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
    /// Maximo de amostras em que a busca do SOLA se espalha (0 = tudo no instante do salto, como no octave original).
    spread_max: usize,
    /// Busca em andamento (so com `spread_max > 0`).
    srch: Option<Search>,
    /// Candidatos de correlacao avaliados desde o ultimo zeramento (para medir o pior bloco).
    evals: Cell<u32>,
    /// Total de candidatos avaliados e maximo por chamada de `process` (para testes e medidas).
    pub evals_total: u64,
    pub evals_block_max: u32,
}

/// Busca do SOLA espalhada: cada amostra avalia alguns candidatos; ao fim de `total` amostras o resultado vira a nova cabeca.
/// Todas as posicoes sao relativas ao ponteiro de escrita `pos0` do instante do inicio.
struct Search {
    pos0: usize,
    base: usize,
    /// Parte fracionaria da cabeca atual no inicio (as duas cabecas ficam alinhadas).
    frac: f32,
    drift: f32,
    first: usize,
    last: usize,
    /// Proximo candidato da varredura grossa (de 2 em 2) e candidatos por amostra.
    next: usize,
    per: usize,
    /// Fase de refino (melhor-1, melhor+1 do melhor grosso `coarse`).
    refine: bool,
    ri: u8,
    coarse: usize,
    best: (usize, f32),
    done: bool,
    /// Resultado fixo (faixa vazia: o alvo preso aos limites), no referencial do inicio.
    fixed: Option<f32>,
    /// Amostras desde o inicio ate a troca de cabeca, e quantas faltam.
    total: usize,
    left: usize,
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

    /// Correlacao normalizada entre o trecho de `n` amostras na cabeca `base` e o do atraso `d` (de 2 em 2 amostras), com a linha
    /// vista do ponteiro de escrita `pos0`.
    fn score_at(&self, pos0: usize, base: usize, d: usize) -> f32 {
        self.evals.set(self.evals.get() + 1);
        let len = self.line.len();
        let m = |dd: usize| {
            let v = self.line[(pos0 + len - dd % len) % len];
            v + v
        };
        let (mut xy, mut yy) = (0.0f32, 1e-9f32);
        for j in (0..self.n).step_by(2) {
            let y = m(d + j);
            xy += m(base + j) * y;
            yy += y * y;
        }
        xy / mat::sqrt(yy)
    }

    /// Atraso em `lo..=hi`, perto de `target` (+- `search`), cujo trecho de `n` amostras mais se parece com o da cabeca em
    /// `from` (correlacao normalizada). Procura de 2 em 2 amostras e refina em volta do melhor. Tudo de uma vez (octave original).
    fn best_match(&self, from: f32, target: f32, lo: usize, hi: usize) -> f32 {
        let base = arredonda(from);
        let t = arredonda(target);
        let first = t.saturating_sub(self.search).max(lo);
        let last = (t + self.search).min(hi);
        if first > last {
            return target.clamp(lo as f32, hi as f32);
        }
        let mut best = (first, f32::MIN);
        for d in (first..=last).step_by(2) {
            let s = self.score_at(self.pos, base, d);
            if s > best.1 {
                best = (d, s);
            }
        }
        for d in [best.0.saturating_sub(1), best.0 + 1] {
            if (first..=last).contains(&d) {
                let s = self.score_at(self.pos, base, d);
                if s > best.1 {
                    best = (d, s);
                }
            }
        }
        // Mantem a fracao da cabeca atual: as duas ficam alinhadas.
        best.0 as f32 + (from - base as f32)
    }

    /// Comeca uma busca espalhada em `total` amostras (`total > 0`).
    fn search_start(&mut self, from: f32, target: f32, lo: usize, hi: usize, drift: f32, total: usize) {
        let base = arredonda(from);
        let t = arredonda(target);
        let first = t.saturating_sub(self.search).max(lo);
        let last = (t + self.search).min(hi);
        let frac = from - base as f32;
        let mut s = Search { pos0: self.pos, base, frac, drift, first, last, next: first, per: 1, refine: false, ri: 0, coarse: first, best: (first, f32::MIN), done: false, fixed: None, total, left: total };
        if first > last {
            s.fixed = Some(target.clamp(lo as f32, hi as f32));
            s.done = true;
        } else {
            let candidatos = (last - first) / 2 + 1 + 2;
            s.per = candidatos.div_ceil(total).max(1);
        }
        self.srch = Some(s);
    }

    /// Uma amostra da busca espalhada; no fim devolve o atraso da nova cabeca, ja no referencial do instante atual.
    fn search_step(&mut self) -> Option<f32> {
        let mut s = self.srch.take()?;
        // Mudou a transposicao no meio da busca: o resultado nao serve mais.
        if (1.0 - self.ratio) != s.drift {
            return None;
        }
        let mut budget = s.per;
        while !s.done && (budget > 0 || s.left == 1) {
            if !s.refine {
                if s.next <= s.last {
                    let sc = self.score_at(s.pos0, s.base, s.next);
                    if sc > s.best.1 {
                        s.best = (s.next, sc);
                    }
                    s.next += 2;
                } else {
                    s.refine = true;
                    s.coarse = s.best.0;
                }
            } else if s.ri < 2 {
                let d = if s.ri == 0 { s.coarse.saturating_sub(1) } else { s.coarse + 1 };
                s.ri += 1;
                if (s.first..=s.last).contains(&d) {
                    let sc = self.score_at(s.pos0, s.base, d);
                    if sc > s.best.1 {
                        s.best = (d, sc);
                    }
                }
            } else {
                s.done = true;
            }
            budget = budget.saturating_sub(1);
        }
        s.left -= 1;
        if s.left == 0 {
            let no_inicio = match s.fixed {
                Some(v) => v,
                None => s.best.0 as f32 + s.frac,
            };
            // As duas cabecas andam `drift` por amostra: a nova, achada no referencial do inicio, chega `total` amostras depois.
            return Some(no_inicio + s.drift * (s.total - 1) as f32);
        }
        self.srch = Some(s);
        None
    }

    /// Duracao da busca (em amostras) e quanto o atraso da cabeca anda nela, para a transposicao `drift`; (0, 0) = tudo de uma vez.
    ///
    /// Limites do `lead` = |drift| * m (o que a cabeca anda durante a busca; a busca comeca esse tanto mais cedo):
    /// - descendo (`drift > 0`): os candidatos, vistos do inicio, ficam `lead` amostras mais perto do ponteiro de escrita; se `lead` passa
    ///   de `lo + search` parte da faixa de candidatos cairia no futuro (ainda nao escrito) e o SOLA perde qualidade (medido: de 64 para 48 dB);
    /// - subindo (`drift < 0`): `lead` + o que anda o crossfade (`travel`) tem de caber na janela, senao a cabeca acaba antes do proximo salto.
    fn spread_len(&self, drift: f32, hi: f32, max_d: f32, travel: f32) -> (usize, usize) {
        if self.spread_max == 0 || drift == 0.0 {
            return (0, 0);
        }
        let cap = if drift > 0.0 { (MIN_DELAY + self.search as f32) - 2.0 } else { self.window - travel - 64.0 };
        if cap <= 0.0 {
            return (0, 0);
        }
        let m = ((cap / drift.abs()) as usize).min(self.spread_max);
        let last = (max_d as usize).min(hi as usize + self.search);
        let slack = self.line.len().saturating_sub(last + cap as usize + self.n + 8);
        let m = m.min(slack);
        if m < 8 {
            return (0, 0);
        }
        (m, (drift.abs() * m as f32) as usize + 2)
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
            spread_max: 0,
            srch: None,
            evals: Cell::new(0),
            evals_total: 0,
            evals_block_max: 0,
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
        // Busca do SOLA espalhada em ate ~21 ms (1024 amostras a 48 kHz).
        s.spread_max = s.ms(21.3) as usize;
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
        self.srch = None;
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
        // Busca espalhada: duracao `m` (0 = tudo no salto, como o original) e quanto a cabeca anda nela (antecipa o inicio).
        let (m, lead) = self.spread_len(drift, hi, max_d, travel);
        let lead = lead as f32;
        self.evals.set(0);
        for f in 0..frames {
            self.line[self.pos] = input[f];
            for d in &mut self.delay {
                *d = (*d + drift).clamp(lo, max_d);
            }
            let a = self.active;
            if self.fade.is_none() && self.srch.is_none() {
                // Subindo, o atraso cai ate `lo` e a nova cabeca nasce uma janela atras; descendo, cresce ate `hi` e ela
                // nasce uma janela a frente. Espalhada, a busca comeca `lead` antes, para a troca cair no mesmo ponto.
                let jump = if drift < 0.0 && self.delay[a] <= lo + travel + lead {
                    Some(self.delay[a] + window)
                } else if drift > 0.0 && self.delay[a] >= hi - travel - lead {
                    Some(self.delay[a] - window)
                } else {
                    None
                };
                if let Some(target) = jump {
                    let first_c = lo as usize + search;
                    let last_c = (max_d as usize).min(hi as usize + search);
                    // Espalhada: a nova cabeca chega `m` amostras depois, deslocada por `drift * m`; os limites de busca ficam
                    // deslocados do mesmo tanto no referencial do inicio.
                    let janela = if m == 0 {
                        None
                    } else if drift > 0.0 {
                        Some((first_c.saturating_sub(lead as usize), last_c.saturating_sub(lead as usize)))
                    } else {
                        Some((first_c + lead as usize, (last_c + lead as usize).min(max_d as usize)))
                    };
                    match janela {
                        Some((first, last)) if first <= last => self.search_start(self.delay[a], target, first, last, drift, m),
                        _ => {
                            self.delay[1 - a] = self.best_match(self.delay[a], target, first_c, last_c);
                            self.fade = Some(0);
                        }
                    }
                }
            }
            if self.srch.is_some() {
                if let Some(d) = self.search_step() {
                    self.delay[1 - a] = d.clamp(lo, max_d);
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
        let e = self.evals.get();
        self.evals_total += e as u64;
        self.evals_block_max = self.evals_block_max.max(e);
    }

    fn memory(&self) -> usize {
        core::mem::size_of::<Self>() + (self.line.capacity() + 2 * self.fade_table.capacity()) * 4
    }
}

impl OctavePlugin {
    /// Troca o maximo de amostras em que a busca do SOLA se espalha (0 = tudo no instante do salto, saida identica a do octave original).
    pub fn set_spread(&mut self, max_samples: usize) {
        self.spread_max = max_samples;
        self.srch = None;
    }
}
