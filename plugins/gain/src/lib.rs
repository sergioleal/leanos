//! Plugin LOSP de teste: ganho em dB. Serve para validar o loader de modulos e a ABI no Pi.
#![no_std]

use losp::{ParamDesc, Plugin, PluginDesc};

static PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"gain", c"dB", -60.0, 24.0, 0.0)];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.gain", c"Ganho (teste)", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

pub struct GainPlugin {
    db: f32,
    lin: f32,
}

impl Plugin for GainPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(_sample_rate: f32, _max_block: u32) -> Self {
        GainPlugin { db: 0.0, lin: 1.0 }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        if index == 0 {
            self.db = value;
            self.lin = nam::fx::db_to_lin(value);
        }
    }

    fn param(&self, _index: u32) -> f32 {
        self.db
    }

    fn reset(&mut self) {}

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        for (o, i) in output.iter_mut().zip(input) {
            *o = i * self.lin;
        }
    }
}
