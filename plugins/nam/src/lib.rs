//! Plugin LOSP `com.leanos.nam`: amplificador NAM A2. O motor e o crate `nam` (o mesmo codigo que
//! rodava dentro do host), agora atras da ABI.
//!
//! - asset 0 `model` (`.nbn`, convertido por `scripts/nam2nbn.py`);
//! - parametro 0 `size`: 0..1, escolhe o submodelo (1 = Full, valores menores = Lite);
//! - bloco fixo de 64 amostras; sem modelo carregado a saida e silencio.
#![no_std]

extern crate alloc;

use alloc::vec;
use losp::{AssetDesc, AssetError, ParamDesc, Plugin, PluginDesc};
use nam::{Model, Nam};

const BLOCK: u32 = 64;

static PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"size", c"", 0.0, 1.0, 1.0)];
static ASSETS: [AssetDesc; 1] = [AssetDesc::new(c"model", c"nbn")];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.nam", c"Neural Amp Modeler", c"LeanOS", c"MIT", 1, &PARAMS, &ASSETS, BLOCK, 0);

pub struct NamPlugin {
    sample_rate: u32,
    size: f32,
    nam: Option<Nam>,
}

impl Plugin for NamPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(sample_rate: f32, _max_block: u32) -> Self {
        NamPlugin { sample_rate: sample_rate as u32, size: 1.0, nam: None }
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
        let mut n = Nam::new(&model, BLOCK as usize);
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
