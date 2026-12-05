//! Plugin LOPS `com.leanos.eq`: EQ de UMA banda (biquad, receitas do "Audio EQ Cookbook"). E o MESMO codigo do
//! estagio `eq` do `rig` (`nam::fx::Eq`); a saida e identica bit a bit (teste `bitexact`). Varias bandas = varias instancias.
//!
//! Parametros (a ordem e a da instrucao `eq` do `rig.txt`): `kind` (inteiro: 0 hp, 1 lp, 2 lowshelf, 3 highshelf,
//! 4 peak), `freq` (Hz), `gain` (dB; so vale para peak e prateleiras), `q` (0,707 = plano). Mudar um parametro ao vivo
//! mantem o estado do filtro e nao aloca. Sem latencia. Mono.
#![no_std]

use lops::{ParamDesc, Plugin, PluginDesc};
use nam::fx::{Band, BandKind, Eq};

static PARAMS: [ParamDesc; 4] = [
    ParamDesc::new(c"kind", c"", 0.0, 4.0, 4.0).stepped(),
    ParamDesc::new(c"freq", c"Hz", 10.0, 20000.0, 1000.0),
    ParamDesc::new(c"gain", c"dB", -24.0, 24.0, 0.0),
    ParamDesc::new(c"q", c"", 0.1, 20.0, 0.707),
];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.eq", c"EQ (1 banda)", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

fn tipo(v: f32) -> BandKind {
    match (v + 0.5) as u32 {
        0 => BandKind::HighPass,
        1 => BandKind::LowPass,
        2 => BandKind::LowShelf,
        3 => BandKind::HighShelf,
        _ => BandKind::Peak,
    }
}

pub struct EqPlugin {
    fs: f32,
    p: [f32; 4],
    eq: Eq,
}

impl EqPlugin {
    fn banda(&self) -> Band {
        Band { kind: tipo(self.p[0]), freq: self.p[1], gain_db: self.p[2], q: self.p[3] }
    }
}

impl Plugin for EqPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        let p = [4.0, 1000.0, 0.0, 0.707];
        let mut s = EqPlugin { fs: sample_rate, p, eq: Eq::flat() };
        let b = s.banda();
        s.eq = Eq::new(sample_rate, &[b]); // aloca aqui, nunca no process
        s
    }

    fn set_param(&mut self, index: u32, value: f32) {
        if let Some(slot) = self.p.get_mut(index as usize) {
            *slot = value;
            let b = self.banda();
            self.eq.set_band(0, self.fs, &b);
        }
    }

    fn param(&self, index: u32) -> f32 {
        self.p.get(index as usize).copied().unwrap_or(0.0)
    }

    fn reset(&mut self) {
        self.eq.reset();
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let n = input.len().min(output.len());
        output[..n].copy_from_slice(&input[..n]);
        self.eq.process(&mut output[..n]);
    }
}
