//! Plugin LOPS `com.leanos.gate`: noise gate com histerese e hold. E o MESMO codigo do estagio `gate` do
//! `rig` (`nam::fx::Gate`), agora atras da ABI; a saida e identica bit a bit (teste `bitexact`).
//!
//! Parametros (a ordem e a da instrucao `gate` do `rig.txt`): `open` (dB, nivel que abre), `hyst` (dB, histerese:
//! fecha abaixo de `open - hyst`), `attack` (ms), `hold` (ms), `release` (ms), `floor` (dB, ganho com a porta fechada).
//! Mudar um parametro ao vivo NAO zera o estado (sem salto) e nao aloca. Sem latencia. Mono.
#![no_std]

use lops::{ParamDesc, Plugin, PluginDesc};
use nam::fx::Gate;

static PARAMS: [ParamDesc; 6] = [
    ParamDesc::new(c"open", c"dB", -90.0, 0.0, -60.0),
    ParamDesc::new(c"hyst", c"dB", 0.0, 24.0, 6.0),
    ParamDesc::new(c"attack", c"ms", 0.1, 50.0, 1.0),
    ParamDesc::new(c"hold", c"ms", 0.0, 500.0, 50.0),
    ParamDesc::new(c"release", c"ms", 1.0, 1000.0, 100.0),
    ParamDesc::new(c"floor", c"dB", -90.0, 0.0, -80.0),
];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.gate", c"Noise gate", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

pub struct GatePlugin {
    fs: f32,
    p: [f32; 6],
    gate: Gate,
}

impl GatePlugin {
    fn aplica(&mut self) {
        let p = self.p;
        self.gate.set_params(self.fs, p[0], p[1], p[2], p[3], p[4], p[5]);
    }
}

impl Plugin for GatePlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        let p = [-60.0, 6.0, 1.0, 50.0, 100.0, -80.0];
        GatePlugin { fs: sample_rate, p, gate: Gate::new(sample_rate, p[0], p[1], p[2], p[3], p[4], p[5]) }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        if let Some(slot) = self.p.get_mut(index as usize) {
            *slot = value;
            self.aplica();
        }
    }

    fn param(&self, index: u32) -> f32 {
        self.p.get(index as usize).copied().unwrap_or(0.0)
    }

    fn reset(&mut self) {
        self.gate.reset();
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let n = input.len().min(output.len());
        output[..n].copy_from_slice(&input[..n]);
        self.gate.process(&mut output[..n]);
    }
}
