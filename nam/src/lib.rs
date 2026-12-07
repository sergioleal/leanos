//! Inferencia de modelos NAM A2 (Neural Amp Modeler) para o LeanOS.
//!
//! `#![no_std]` + `alloc`. Fluxo: no PC, `scripts/nam2nbn.py` converte o `.nam` (JSON)
//! em `.nbn`; aqui, `Model::parse` le o `.nbn` e `Nam` processa audio em blocos.
//!
//! ```ignore
//! let model = nam::Model::parse(&bytes)?;
//! let mut amp = nam::Nam::new(&model, 128);
//! amp.set_size(1.0);                // 1.0 = Full, 0.0..0.5 = Lite
//! amp.process(&entrada, &mut saida);
//! ```

#![no_std]

extern crate alloc;

pub mod chain;
pub mod conv;
pub mod format;
pub mod fx;
mod minfase;
pub mod multitaxa;
mod wavenet;

pub use chain::Chain;
pub use conv::{Convolver, Ir, LongConvolver};
pub use format::{Error, Model, SubSpec};
pub use wavenet::WaveNet;

use alloc::vec::Vec;

/// Um modelo NAM completo: o contêiner "slimmable" com um `WaveNet` por submodelo.
pub struct Nam {
    nets: Vec<WaveNet>,
    max_values: Vec<f32>,
    active: usize,
    pub sample_rate: u32,
}

impl Nam {
    /// `max_block`: maior bloco que cada submodelo processa de uma vez (define a memoria).
    /// O submodelo inicial e o maior (Full).
    pub fn new(model: &Model, max_block: usize) -> Nam {
        Nam {
            nets: model.subs.iter().map(|s| WaveNet::new(s, max_block)).collect(),
            max_values: model.subs.iter().map(|s| s.max_value).collect(),
            active: model.subs.len() - 1,
            sample_rate: model.sample_rate,
        }
    }

    /// Como `new`, com a janela deslizante de `ring_blocks` blocos (veja `WaveNet::new_with`).
    pub fn new_with_ring(model: &Model, max_block: usize, ring_blocks: usize) -> Nam {
        Nam {
            nets: model.subs.iter().map(|s| WaveNet::new_with(s, max_block, ring_blocks)).collect(),
            max_values: model.subs.iter().map(|s| s.max_value).collect(),
            active: model.subs.len() - 1,
            sample_rate: model.sample_rate,
        }
    }

    pub fn submodels(&self) -> usize {
        self.nets.len()
    }

    pub fn active(&self) -> usize {
        self.active
    }

    /// Escolhe o submodelo pelo valor "slimmable" (mesma regra do NAM Core): o primeiro
    /// cujo `max_value` e maior que `v`; se nenhum, o ultimo. Trocar zera o estado.
    pub fn set_size(&mut self, v: f32) {
        let idx = self.max_values.iter().position(|&m| v < m).unwrap_or(self.max_values.len() - 1);
        self.select(idx);
    }

    /// Escolhe o submodelo pelo indice (0 = menor). Trocar zera o estado do novo submodelo.
    pub fn select(&mut self, idx: usize) {
        let idx = idx.min(self.nets.len() - 1);
        if idx != self.active {
            self.nets[idx].reset();
            self.active = idx;
        }
    }

    pub fn reset(&mut self) {
        self.nets[self.active].reset();
    }

    /// Forca o caminho escalar em todos os submodelos (para comparar com o NEON).
    pub fn set_force_generic(&mut self, on: bool) {
        for n in &mut self.nets {
            n.set_force_generic(on);
        }
    }

    /// O submodelo ativo roda pelo caminho NEON?
    pub fn uses_neon(&self) -> bool {
        self.nets[self.active].uses_neon()
    }

    /// Processa audio mono. `input` e `output` com o mesmo tamanho (qualquer tamanho).
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        self.nets[self.active].process(input, output);
    }
}
