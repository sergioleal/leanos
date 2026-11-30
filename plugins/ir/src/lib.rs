//! Plugin LOSP `com.leanos.ir`: convolucao com uma resposta ao impulso (`.nbi`).
//!
//! - asset 0 `ir` (`.nbi`, convertido por `scripts/ir2nbi.py`), na taxa do host;
//! - parametro 0 `mode` (inteiro): 0 = **caixa** (substitui o sinal pela convolucao, convolver
//!   uniforme); 1 = **sala** (soma ao sinal seco `level` dB de reverb em paralelo; IR normalizada para
//!   norma L2 = 1; convolver nao uniforme);
//! - parametro 1 `level` (dB): no modo 0 e o ganho da saida (0 dB = sem multiplicar); no modo 1 e
//!   "quanto de sala sobre o som seco";
//! - bloco fixo de 64 amostras; sem IR a saida e o proprio sinal.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use losp::{AssetDesc, AssetError, ParamDesc, Plugin, PluginDesc};
use nam::{Convolver, Ir, LongConvolver};

const BLOCK: usize = 64;

static PARAMS: [ParamDesc; 2] = [
    ParamDesc::new(c"mode", c"", 0.0, 1.0, 0.0).stepped(),
    ParamDesc::new(c"level", c"dB", -60.0, 24.0, 0.0),
];
static ASSETS: [AssetDesc; 1] = [AssetDesc::new(c"ir", c"nbi")];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.ir", c"Convolucao de IR", c"LeanOS", c"MIT", 1, &PARAMS, &ASSETS, BLOCK as u32, 0);

enum Conv {
    None,
    Cab(Convolver),
    Room(LongConvolver),
}

pub struct IrPlugin {
    sample_rate: u32,
    mode: f32,
    level_db: f32,
    level: f32,
    ir: Vec<f32>,
    conv: Conv,
    wet: Vec<f32>,
}

impl IrPlugin {
    /// (Re)constroi o convolver a partir da IR guardada e do modo atual.
    fn rebuild(&mut self) {
        if self.ir.is_empty() {
            self.conv = Conv::None;
            return;
        }
        self.conv = if self.mode >= 0.5 {
            // Sala: norma L2 = 1 (como a `Chain` do host fazia), para que `level` valha como mix.
            let e: f64 = self.ir.iter().map(|&v| v as f64 * v as f64).sum();
            let s = if e > 0.0 { (1.0 / nam::fx::sqrt(e)) as f32 } else { 1.0 };
            let scaled: Vec<f32> = self.ir.iter().map(|&v| v * s).collect();
            Conv::Room(LongConvolver::new(&scaled, BLOCK))
        } else {
            Conv::Cab(Convolver::new(&self.ir, BLOCK))
        };
    }
}

impl Plugin for IrPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        IrPlugin {
            sample_rate: sample_rate as u32,
            mode: 0.0,
            level_db: 0.0,
            level: 1.0,
            ir: Vec::new(),
            conv: Conv::None,
            wet: alloc::vec![0.0; BLOCK],
        }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        match index {
            0 => {
                let changed = (value >= 0.5) != (self.mode >= 0.5);
                self.mode = value;
                if changed {
                    self.rebuild();
                }
            }
            1 => {
                self.level_db = value;
                self.level = nam::fx::db_to_lin(value);
            }
            _ => {}
        }
    }

    fn param(&self, index: u32) -> f32 {
        if index == 0 { self.mode } else { self.level_db }
    }

    fn load_asset(&mut self, index: u32, data: &[u8]) -> Result<(), AssetError> {
        if index != 0 {
            return Err(AssetError::BadIndex);
        }
        let ir = Ir::parse(data).map_err(|_| AssetError::BadData)?;
        if ir.sample_rate != self.sample_rate {
            return Err(AssetError::BadData);
        }
        self.ir = ir.samples;
        self.rebuild();
        Ok(())
    }

    fn reset(&mut self) {
        match &mut self.conv {
            Conv::Cab(c) => c.reset(),
            Conv::Room(r) => r.reset(),
            Conv::None => {}
        }
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        match &mut self.conv {
            Conv::None => output.copy_from_slice(input),
            Conv::Cab(c) => {
                c.process_block(input, output);
                if self.level_db != 0.0 {
                    let g = self.level;
                    output.iter_mut().for_each(|v| *v *= g);
                }
            }
            Conv::Room(r) => {
                r.process_block(input, &mut self.wet);
                let m = self.level;
                for ((o, x), w) in output.iter_mut().zip(input).zip(&self.wet) {
                    *o = *x + m * w;
                }
            }
        }
    }

    fn memory(&self) -> usize {
        core::mem::size_of::<Self>()
            + self.ir.capacity() * 4
            + match &self.conv {
                Conv::Cab(c) => c.memory_bytes(),
                Conv::Room(r) => r.memory_bytes(),
                Conv::None => 0,
            }
    }
}
