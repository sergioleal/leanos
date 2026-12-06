//! Plugin LOPS `com.leanos.irbuf`: EXEMPLO da ABI v2 (docs/MULTITAXA.md §7.5). Convolucao com uma IR (`.nbi`, taxa do host) em QUALQUER bloco aceito
//! pela lista declarada (6, 12, 16, 24, 32, 48, 64, 128), por um convolver de bloco fixo de 16 amostras:
//! - bloco multiplo de 16 (16, 32, 48, 64, 128): o plugin processa direto, em fatias de 16; **latencia 0**;
//! - bloco que nao e multiplo de 16 (6, 12, 24): buffer interno (`lops::AdaptadorBloco<16>`) que junta 16 amostras; **latencia 16 amostras**
//!   (0,333 ms a 48 kHz), declarada ao host por `get_latency` (a latencia depende do bloco da instancia, o que o campo estatico do descritor v1 nao diz).
//!
//! Parametros: `mode` (0 = caixa: substitui o sinal; 1 = sala: soma `level` dB de reverb ao seco, IR normalizada para norma L2 = 1), `level` (dB).
//! Na sala o seco tambem e atrasado do mesmo tanto, para ficar alinhado ao reverb. E um exemplo: o `ir` de verdade (e o `Hib` do Player, latencia zero em 6/12/24/48)
//! e o que vai no pacote; este mostra a ABI v2 com latencia declarada.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use lops::{AdaptadorBloco, AssetDesc, AssetError, ParamDesc, Plugin, PluginDesc};
use nam::{Ir, LongConvolver};

const B: usize = 16;

static PARAMS: [ParamDesc; 2] = [ParamDesc::new(c"mode", c"", 0.0, 1.0, 0.0).stepped(), ParamDesc::new(c"level", c"dB", -60.0, 24.0, 0.0)];
static ASSETS: [AssetDesc; 1] = [AssetDesc::new(c"ir", c"nbi")];
/// Blocos aceitos, declarados na ABI v2 (o host recusa os outros na criacao).
static BLOCOS: [u32; 8] = [6, 12, 16, 24, 32, 48, 64, 128];
static DESC: PluginDesc =
    PluginDesc::new(c"com.leanos.irbuf", c"IR com buffer (exemplo v2)", c"LeanOS", c"MIT", 1, &PARAMS, &ASSETS, 0, 0).with_blocks(&BLOCOS).block_from_create();

pub struct IrBufPlugin {
    sample_rate: u32,
    /// Bloco da instancia (o `max_block` da criacao; `process` sempre recebe `n == block`).
    block: usize,
    mode: f32,
    level_db: f32,
    level: f32,
    ir: Vec<f32>,
    conv: Option<LongConvolver>,
    adapt: AdaptadorBloco<B>,
}

impl IrBufPlugin {
    /// O bloco e multiplo de 16: sem buffer interno, latencia 0.
    fn direto(&self) -> bool {
        self.block % B == 0
    }

    fn rebuild(&mut self) {
        self.conv = if self.ir.is_empty() {
            None
        } else if self.mode >= 0.5 {
            let e: f64 = self.ir.iter().map(|&v| v as f64 * v as f64).sum();
            let s = if e > 0.0 { (1.0 / nam::fx::sqrt(e)) as f32 } else { 1.0 };
            let scaled: Vec<f32> = self.ir.iter().map(|&v| v * s).collect();
            Some(LongConvolver::new(&scaled, B))
        } else {
            Some(LongConvolver::new(&self.ir, B))
        };
    }
}

/// Um bloco de 16: saida = convolucao (caixa, vezes `level`) ou seco + `level` x convolucao (sala).
fn combina(sala: bool, level: f32, seco: &[f32], wet: &[f32], saida: &mut [f32]) {
    if sala {
        for ((o, x), w) in saida.iter_mut().zip(seco).zip(wet) {
            *o = *x + level * w;
        }
    } else {
        for (o, w) in saida.iter_mut().zip(wet) {
            *o = level * w;
        }
    }
}

impl Plugin for IrBufPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, max_block: u32) -> Self {
        IrBufPlugin { sample_rate: sample_rate as u32, block: max_block as usize, mode: 0.0, level_db: 0.0, level: 1.0, ir: Vec::new(), conv: None, adapt: AdaptadorBloco::novo() }
    }

    fn supports_block(block: u32) -> bool {
        BLOCOS.contains(&block)
    }

    fn set_param(&mut self, index: u32, value: f32) {
        match index {
            0 => {
                let m = if value >= 0.5 { 1.0 } else { 0.0 };
                if m != self.mode {
                    self.mode = m;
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
        if let Some(c) = &mut self.conv {
            c.reset();
        }
        self.adapt.reset();
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let (sala, level, direto) = (self.mode >= 0.5, self.level, self.direto());
        let Some(c) = self.conv.as_mut() else {
            output.copy_from_slice(input);
            return;
        };
        let mut wet = [0.0f32; B];
        if direto {
            for (x, y) in input.chunks_exact(B).zip(output.chunks_exact_mut(B)) {
                c.process_block(x, &mut wet);
                combina(sala, level, x, &wet, y);
            }
        } else {
            self.adapt.processa(input, output, |e, s| {
                let mut w = [0.0f32; B];
                c.process_block(e, &mut w);
                combina(sala, level, e, &w, s);
            });
        }
    }

    fn memory(&self) -> usize {
        core::mem::size_of::<Self>() + self.ir.capacity() * 4 + self.conv.as_ref().map_or(0, |c| c.memory_bytes())
    }

    /// ABI v2: 0 nos blocos multiplos de 16 (processa direto); 16 amostras nos outros (buffer interno). Sem IR carregada o plugin e transparente (0).
    fn latency(&self) -> u32 {
        if self.conv.is_none() || self.direto() { 0 } else { self.adapt.latencia() }
    }
}
