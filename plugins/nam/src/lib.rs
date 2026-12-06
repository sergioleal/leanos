//! Plugin LOPS `com.leanos.nam`: amplificador NAM A2. O motor e o crate `nam` (o mesmo codigo que
//! rodava dentro do host), agora atras da ABI.
//!
//! - asset 0 `model` (`.nbn`, convertido por `scripts/nam2nbn.py`);
//! - parametro 0 `size`: 0..1, escolhe o submodelo (1 = Full, valores menores = Lite);
//! - bloco escolhido na criacao (16, 32, 64 ou 128 amostras; `FLAG_BLOCK_IS_ARG`): blocos menores dao menos
//!   latencia, e o motor guarda uma janela de historico maior (a mesma ~128 amostras entre os recortes);
//!   a saida e identica qualquer que seja o bloco. Sem modelo carregado a saida e silencio.
#![no_std]

extern crate alloc;

use alloc::vec;
use lops::{AssetDesc, AssetError, ParamDesc, Plugin, PluginDesc};
use nam::{Model, Nam};

/// Quantas amostras de folga a janela de historico tem entre dois recortes (o motor recorta o historico a
/// cada `ring_blocks` blocos): mantida em ~128 para qualquer tamanho de bloco (blocos de 64: 2 blocos, o padrao).
const RING_SAMPLES: usize = 128;

static PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"size", c"", 0.0, 1.0, 1.0)];
static ASSETS: [AssetDesc; 1] = [AssetDesc::new(c"model", c"nbn")];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.nam", c"Neural Amp Modeler", c"LeanOS", c"MIT", 2, &PARAMS, &ASSETS, 0, 0).block_from_create();

pub struct NamPlugin {
    sample_rate: u32,
    block: usize,
    size: f32,
    nam: Option<Nam>,
}

impl Plugin for NamPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, max_block: u32) -> Self {
        NamPlugin { sample_rate: sample_rate as u32, block: max_block as usize, size: 1.0, nam: None }
    }

    fn supports_block(block: u32) -> bool {
        // 16/32/64/128 do contrato + 6/12/24/48 (blocos alinhados ao USB: 1/2/4/8 microquadros a 48 kHz) e 256/512 da campanha de latencia (o NAM aceita qualquer bloco; IR nao: continua 16..128)
        (block.is_power_of_two() && (16..=128).contains(&block)) || matches!(block, 6 | 12 | 24 | 48 | 256 | 512)
    }

    fn set_param(&mut self, index: u32, value: f32) {
        if index == 0 {
            self.size = value;
            if let Some(n) = &mut self.nam {
                n.set_size(value);
            }
        }
    }

    fn param(&self, _index: u32) -> f32 {
        self.size
    }

    fn load_asset(&mut self, index: u32, data: &[u8]) -> Result<(), AssetError> {
        if index != 0 {
            return Err(AssetError::BadIndex);
        }
        let model = Model::parse(data).map_err(|_| AssetError::BadData)?;
        if model.sample_rate != self.sample_rate {
            return Err(AssetError::BadData);
        }
        let ring = (RING_SAMPLES / self.block).max(2);
        let mut n = Nam::new_with_ring(&model, self.block, ring);
        n.set_size(self.size);
        self.nam = Some(n);
        Ok(())
    }

    fn reset(&mut self) {
        if let Some(n) = &mut self.nam {
            n.reset();
        }
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        match &mut self.nam {
            Some(n) => n.process(input, output),
            None => output.fill(0.0),
        }
    }

    fn memory(&self) -> usize {
        // O motor nao informa o proprio tamanho: so a estrutura (os pesos ficam no heap do host).
        core::mem::size_of::<Self>() + vec![0u8; 0].capacity()
    }
}
