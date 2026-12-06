//! Plugin LOPS `com.leanos.metronome`: metronomo. Porte mono do metronomo do PluginBoard (engine/metronome.rs): soma ao sinal
//! de entrada um clique sintetizado (senoide com decaimento exponencial de 35 ms) a cada tempo do compasso. O tempo vem
//! de PARAMETROS (bpm, compasso, unidade, grupos): a LOPS v1 nao tem MIDI Clock.
//!
//! Parametros (todos em unidades reais; numeros inteiros sao arredondados):
//! - `on` (0/1, padrao 0): liga o metronomo. Desligado, o audio passa intacto (o ultimo clique termina de soar).
//! - `bpm` (20 a 300, padrao 120): seminimas por minuto.
//! - `beats` (1 a 32, padrao 4): numerador do compasso (1 = sem acento).
//! - `unit` (1 a 32, padrao 4): denominador (figura de cada tempo: 4 = seminima, 8 = colcheia...).
//! - `groups` (0 a 16777215, padrao 0): mascara de tempos que iniciam um grupo (bit i = tempo i; ex.: 7/8 em 2+2+3 = tempos 0, 2 e 4 =
//!   0b10101 = 21). Um float guarda 24 bits sem perda: so os tempos 0..23 podem ser grupos.
//! - `accent` (0/1, padrao 1): acentua o tempo 1 (1600 Hz) e os inicios de grupo (1300 Hz); os demais soam a 1000 Hz.
//! - `volume` (dB, -60 a 6, padrao -6 = 0,5 linear): volume do clique.
//! - `restart` (0 a 16777215, padrao 0): mudar o valor recomeca no tempo 1 (tap, botao).
//!
//! Diferencas para o original (de proposito): mono; sem os contadores do `Stats` (tempo atual/ticks, que eram para a interface);
//! o clique usa um oscilador recursivo (rotacao) em vez de `sin` por amostra (a diferenca de amplitude fica abaixo de 1e-5).
//! Latencia 0; sem memoria alem da struct.
#![no_std]

use lops::{ParamDesc, Plugin, PluginDesc};
use nam::fx;

const MIN_BPM: f32 = 20.0;
const MAX_BPM: f32 = 300.0;
const MAX_BEATS: u8 = 32;
/// Duracao do clique (decaimento exponencial ate ~-60 dB), em segundos.
const CLICK_SECS: f32 = 0.035;
const TAU: f64 = core::f64::consts::TAU;
const MAX_INTEIRO: f32 = 16_777_215.0; // 2^24 - 1: o maior inteiro que o f32 guarda sem perda

static PARAMS: [ParamDesc; 8] = [
    ParamDesc::new(c"on", c"", 0.0, 1.0, 0.0),
    ParamDesc::new(c"bpm", c"bpm", MIN_BPM, MAX_BPM, 120.0),
    ParamDesc::new(c"beats", c"", 1.0, MAX_BEATS as f32, 4.0),
    ParamDesc::new(c"unit", c"", 1.0, 32.0, 4.0),
    ParamDesc::new(c"groups", c"", 0.0, MAX_INTEIRO, 0.0),
    ParamDesc::new(c"accent", c"", 0.0, 1.0, 1.0),
    ParamDesc::new(c"volume", c"dB", -60.0, 6.0, -6.0),
    ParamDesc::new(c"restart", c"", 0.0, MAX_INTEIRO, 0.0),
];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.metronome", c"Metronomo", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

/// Arredonda para o inteiro mais proximo (sem `round`, que nao existe em no_std).
fn inteiro(x: f32) -> u32 {
    if x <= 0.0 {
        0
    } else {
        (x + 0.5) as u32
    }
}

pub struct MetronomePlugin {
    sample_rate: f32,
    /// Valores brutos dos parametros (para `param`).
    p: [f32; 8],
    was_on: bool,
    restart: u32,
    /// Amostras ate o proximo tempo.
    until_beat: f64,
    /// Tempo atual dentro do compasso (0 = acento).
    beat: u8,
    /// Oscilador do clique: (cos, sin) da fase atual e a rotacao por amostra.
    cos: f32,
    sin: f32,
    rot_cos: f32,
    rot_sin: f32,
    click_env: f32,
    click_gain: f32,
    decay: f32,
}

impl Plugin for MetronomePlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        MetronomePlugin {
            sample_rate,
            p: [0.0, 120.0, 4.0, 4.0, 0.0, 1.0, -6.0, 0.0],
            was_on: false,
            restart: 0,
            until_beat: 0.0,
            beat: 0,
            cos: 1.0,
            sin: 0.0,
            rot_cos: 1.0,
            rot_sin: 0.0,
            click_env: 0.0,
            click_gain: 0.0,
            decay: fx::exp(-6.9 / (CLICK_SECS * sample_rate) as f64) as f32,
        }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        if let Some(slot) = self.p.get_mut(index as usize) {
            *slot = value;
        }
    }

    fn param(&self, index: u32) -> f32 {
        self.p.get(index as usize).copied().unwrap_or(0.0)
    }

    fn reset(&mut self) {
        // Para o clique e volta ao tempo 1; mantem os parametros.
        self.was_on = false;
        self.until_beat = 0.0;
        self.beat = 0;
        self.click_env = 0.0;
        self.cos = 1.0;
        self.sin = 0.0;
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let on = self.p[0] >= 0.5;
        let restart = inteiro(self.p[7]);
        if !on {
            self.was_on = false;
        } else if !self.was_on || self.restart != restart {
            self.was_on = true;
            self.restart = restart;
            self.until_beat = 0.0;
            self.beat = 0;
        }
        let beats = (inteiro(self.p[2]) as u8).clamp(1, MAX_BEATS);
        let unit = inteiro(self.p[3]).clamp(1, 32);
        let groups = inteiro(self.p[4]);
        let accent = self.p[5] >= 0.5;
        let volume = fx::db_to_lin(self.p[6].clamp(-60.0, 6.0));
        let bpm = self.p[1].clamp(MIN_BPM, MAX_BPM) as f64;
        let quarter = 60.0 * self.sample_rate as f64 / bpm;
        let period = quarter * 4.0 / unit as f64;
        // Mudanca de BPM no meio do tempo: nao espera mais que um periodo.
        if self.until_beat > period {
            self.until_beat = period;
        }
        for (o, &x) in output.iter_mut().zip(input) {
            if on {
                if self.until_beat <= 0.0 {
                    let acento = accent && beats > 1 && self.beat == 0;
                    let grupo = accent && self.beat > 0 && self.beat < 24 && groups & (1u32 << self.beat) != 0;
                    let (freq, gain) = if acento {
                        (1600.0, 1.0)
                    } else if grupo {
                        (1300.0, 0.85)
                    } else {
                        (1000.0, 0.7)
                    };
                    let (c, s) = fx::cos_sin(TAU * freq / self.sample_rate as f64);
                    self.rot_cos = c as f32;
                    self.rot_sin = s as f32;
                    self.cos = 1.0;
                    self.sin = 0.0;
                    self.click_env = 1.0;
                    self.click_gain = gain;
                    self.beat = (self.beat + 1) % beats;
                    self.until_beat += period;
                }
                self.until_beat -= 1.0;
            }
            let mut v = 0.0;
            if self.click_env > 1e-4 {
                v = self.sin * self.click_env * self.click_gain * volume;
                // gira (cos, sin) pelo angulo de um passo; renormaliza de leve para a amplitude nao derivar
                let nc = self.cos * self.rot_cos - self.sin * self.rot_sin;
                let ns = self.sin * self.rot_cos + self.cos * self.rot_sin;
                let corr = 1.5 - 0.5 * (nc * nc + ns * ns);
                self.cos = nc * corr;
                self.sin = ns * corr;
                self.click_env *= self.decay;
            }
            *o = x + v;
        }
    }
}
