//! Plugin LOPS `com.leanos.ir`: convolucao com uma resposta ao impulso (`.nbi`).
//!
//! - asset 0 `ir` (`.nbi`, convertido por `scripts/ir2nbi.py`), na taxa do host;
//! - parametro 0 `mode` (inteiro): 0 = **caixa** (substitui o sinal pela convolucao, convolver
//!   uniforme); 1 = **sala** (soma ao sinal seco `level` dB de reverb em paralelo; IR normalizada para
//!   norma L2 = 1; convolver nao uniforme);
//! - parametro 1 `level` (dB): no modo 0 e o ganho da saida (0 dB = sem multiplicar); no modo 1 e
//!   "quanto de sala sobre o som seco";
//! - bloco escolhido na criacao (16, 32, 64 ou 128 amostras; `FLAG_BLOCK_IS_ARG`). Com 64 a caixa usa o convolver
//!   uniforme (resultado identico ao do codigo antigo); com os outros tamanhos, caixa e sala usam o nao uniforme
//!   (cabeca de 16 blocos, etapas de 4 e 16 blocos), que tem latencia zero em qualquer bloco. Sem IR a saida e o
//!   proprio sinal.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use lops::{AssetDesc, AssetError, ParamDesc, Plugin, PluginDesc};
use nam::{Convolver, Ir, LongConvolver};

static PARAMS: [ParamDesc; 2] = [
    ParamDesc::new(c"mode", c"", 0.0, 1.0, 0.0).stepped(),
    ParamDesc::new(c"level", c"dB", -60.0, 24.0, 0.0),
];
static ASSETS: [AssetDesc; 1] = [AssetDesc::new(c"ir", c"nbi")];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.ir", c"Convolucao de IR", c"LeanOS", c"MIT", 2, &PARAMS, &ASSETS, 0, 0).block_from_create();

enum Conv {
    None,
    Cab(Convolver),
    /// Caixa em bloco diferente de 64: convolucao nao uniforme, sem normalizar.
    CabLong(LongConvolver),
    Room(LongConvolver),
}

pub struct IrPlugin {
    sample_rate: u32,
    block: usize,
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
            Conv::Room(LongConvolver::new(&scaled, self.block))
        } else if self.block == 64 {
            Conv::Cab(Convolver::new(&self.ir, 64))
        } else {
            // Blocos pequenos: o convolver uniforme custaria muito (particoes de 16 ou 32); a convolucao
            // nao uniforme tem o mesmo resultado com muito menos trabalho.
            Conv::CabLong(LongConvolver::new(&self.ir, self.block))
        };
    }
}

impl Plugin for IrPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, max_block: u32) -> Self {
        IrPlugin {
            sample_rate: sample_rate as u32,
            block: max_block as usize,
            mode: 0.0,
            level_db: 0.0,
            level: 1.0,
            ir: Vec::new(),
            conv: Conv::None,
            wet: alloc::vec![0.0; max_block as usize],
        }
    }

    fn supports_block(block: u32) -> bool {
        block.is_power_of_two() && (16..=128).contains(&block)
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
            Conv::CabLong(c) | Conv::Room(c) => c.reset(),
            Conv::None => {}
        }
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        match &mut self.conv {
            Conv::None => output.copy_from_slice(input),
            Conv::Cab(_) | Conv::CabLong(_) => {
                match &mut self.conv {
                    Conv::Cab(c) => c.process_block(input, output),
                    Conv::CabLong(c) => c.process_block(input, output),
                    _ => unreachable!(),
                }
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
                Conv::CabLong(c) | Conv::Room(c) => c.memory_bytes(),
                Conv::None => 0,
            }
    }
}
