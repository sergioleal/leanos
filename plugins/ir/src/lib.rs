//! Plugin LOPS `com.leanos.ir`: convolucao com uma resposta ao impulso (`.nbi`).
//!
//! - asset 0 `ir` (`.nbi`, convertido por `scripts/ir2nbi.py`), na taxa do host; uma IR de 48 kHz num host de 96/192 kHz e REAMOSTRADA no
//!   carregamento (`nam::multitaxa::sobe_ir`: fase linear centrada, sem atraso; cenarios B/C da multitaxa, docs/MULTITAXA.md §10);
//! - parametro 0 `mode` (inteiro): 0 = **caixa** (substitui o sinal pela convolucao, convolver
//!   uniforme); 1 = **sala** (soma ao sinal seco `level` dB de reverb em paralelo; IR normalizada para
//!   norma L2 = 1; convolver nao uniforme);
//! - parametro 1 `level` (dB): no modo 0 e o ganho da saida (0 dB = sem multiplicar); no modo 1 e
//!   "quanto de sala sobre o som seco";
//! - parametro 2 `fase` (inteiro, 0..64; padrao 0 = como sempre): so no `Hib` (blocos 6/12/24/48), adianta o calendario das particoes da
//!   cauda em `fase` x 16 amostras (passa zeros pelo convolver ao montar e no reset; a saida nao muda, e LTI). Serve para DEFASAR os
//!   picos de convolucao entre instancias (H2 do usuario, #0215: as violacoes de 8 IRs vem da coincidencia das particoes alinhadas?).
//! - bloco escolhido na criacao (16, 32, 64 ou 128 amostras; sem `FLAG_BLOCK_IS_ARG` desde 2026-12-06: n variavel so no `Hib`). Com 64 a caixa usa o convolver
//!   uniforme (resultado identico ao do codigo antigo); com os outros tamanhos, caixa e sala usam o nao uniforme
//!   (cabeca de 16 blocos, etapas de 4 e 16 blocos), que tem latencia zero em qualquer bloco. Sem IR a saida e o
//!   proprio sinal.
//! - blocos ALINHADOS AO USB (6, 12, 24, 48 amostras = 1/2/4/8 microquadros a 48 kHz; decisao do usuario 2026-12-06): `Hib`,
//!   cabeca DIRETA de 16 taps + cauda (taps 16..) num convolver nao uniforme de bloco 16 alimentado por um FIFO de 16 amostras.
//!   O atraso de 16 do FIFO e exatamente o deslocamento da cauda: a saida e a convolucao inteira, latencia ZERO, qualquer n.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use lops::{AssetDesc, AssetError, ParamDesc, Plugin, PluginDesc};
use nam::{Convolver, Ir, LongConvolver};

static PARAMS: [ParamDesc; 3] = [
    ParamDesc::new(c"mode", c"", 0.0, 1.0, 0.0).stepped(),
    ParamDesc::new(c"level", c"dB", -60.0, 24.0, 0.0),
    ParamDesc::new(c"fase", c"", 0.0, 64.0, 0.0).stepped(),
];
static ASSETS: [AssetDesc; 1] = [AssetDesc::new(c"ir", c"nbi")];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.ir", c"Convolucao de IR", c"LeanOS", c"MIT", 2, &PARAMS, &ASSETS, 0, 0);

enum Conv {
    None,
    Cab(Convolver),
    /// Caixa em bloco diferente de 64: convolucao nao uniforme, sem normalizar.
    CabLong(LongConvolver),
    Room(LongConvolver),
    /// Bloco alinhado ao USB (nao potencia de 2): cabeca direta + cauda com FIFO (caixa e sala).
    Hib(Hib),
}

/// Bloco interno da cauda (potencia de 2, >= 4): tambem o numero de taps da cabeca direta.
const HIB_B: usize = 16;

/// Convolucao de latencia zero para qualquer n por chamada: y = cabeca (taps 0..B, direta, por amostra) + cauda (taps B.., em
/// blocos de B pelo `LongConvolver`). A cauda processa o bloco j de entrada quando ele fecha e a saida vale para o bloco j+1: o
/// atraso de B e o deslocamento dos taps da cauda, entao nada atrasa (docs/AUTOCONFIG_PROPOSTA.md, degraus D2c/D3).
pub struct Hib {
    head: Vec<f32>,
    dl: Vec<f32>,
    dpos: usize,
    tail: Option<LongConvolver>,
    fin: Vec<f32>,
    tout: Vec<f32>,
    tnew: Vec<f32>,
    pos: usize,
}

impl Hib {
    pub fn new(ir: &[f32]) -> Hib {
        let b = HIB_B;
        let tail = if ir.len() > b { Some(LongConvolver::new(&ir[b..], b)) } else { None };
        Hib { head: ir[..b.min(ir.len())].to_vec(), dl: alloc::vec![0.0; b], dpos: 0, tail, fin: alloc::vec![0.0; b], tout: alloc::vec![0.0; b], tnew: alloc::vec![0.0; b], pos: 0 }
    }

    pub fn reset(&mut self) {
        self.dl.fill(0.0);
        self.fin.fill(0.0);
        self.tout.fill(0.0);
        self.tnew.fill(0.0);
        self.dpos = 0;
        self.pos = 0;
        if let Some(t) = &mut self.tail {
            t.reset();
        }
    }

    pub fn memory_bytes(&self) -> usize {
        4 * (self.head.len() + self.dl.len() + 3 * HIB_B) + self.tail.as_ref().map_or(0, |t| t.memory_bytes())
    }

    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let b = HIB_B;
        for (x, o) in input.iter().zip(output.iter_mut()) {
            // linha de atraso circular: dl[dpos] = amostra mais nova
            self.dl[self.dpos] = *x;
            let mut acc = 0.0f32;
            let mut j = self.dpos;
            for &h in &self.head {
                acc += h * self.dl[j];
                j = if j == 0 { b - 1 } else { j - 1 };
            }
            self.dpos = (self.dpos + 1) % b;
            acc += self.tout[self.pos];
            self.fin[self.pos] = *x;
            self.pos += 1;
            if self.pos == b {
                if let Some(t) = &mut self.tail {
                    t.process_block(&self.fin, &mut self.tnew);
                    core::mem::swap(&mut self.tout, &mut self.tnew);
                }
                self.pos = 0;
            }
            *o = acc;
        }
    }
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
    /// `fase` em blocos de 16 amostras (so `Hib`)
    fase: usize,
}

impl IrPlugin {
    /// `fase`: passa `fase` x 16 zeros pelo `Hib` (adianta o calendario das particoes; saida inalterada).
    fn defasa(&mut self) {
        if let Conv::Hib(h) = &mut self.conv {
            let z = [0.0f32; HIB_B];
            let mut o = [0.0f32; HIB_B];
            for _ in 0..self.fase {
                h.process(&z, &mut o);
            }
        }
    }
    /// (Re)constroi o convolver a partir da IR guardada e do modo atual.
    fn rebuild(&mut self) {
        self.rebuild0();
        self.defasa();
    }
    fn rebuild0(&mut self) {
        if self.ir.is_empty() {
            self.conv = Conv::None;
            return;
        }
        let alinhado = !self.block.is_power_of_two();
        self.conv = if self.mode >= 0.5 {
            // Sala: norma L2 = 1 (como a `Chain` do host fazia), para que `level` valha como mix.
            let e: f64 = self.ir.iter().map(|&v| v as f64 * v as f64).sum();
            let s = if e > 0.0 { (1.0 / nam::fx::sqrt(e)) as f32 } else { 1.0 };
            let scaled: Vec<f32> = self.ir.iter().map(|&v| v * s).collect();
            if alinhado { Conv::Hib(Hib::new(&scaled)) } else { Conv::Room(LongConvolver::new(&scaled, self.block)) }
        } else if alinhado {
            Conv::Hib(Hib::new(&self.ir))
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
            fase: 0,
        }
    }

    fn supports_block(block: u32) -> bool {
        // 16..128 potencia de 2 (convolvers) + 6/12/24/48 alinhados ao USB (`Hib`, latencia zero)
        (block.is_power_of_two() && (16..=128).contains(&block)) || matches!(block, 6 | 12 | 24 | 48)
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
            2 => {
                let f = (value.max(0.0) as usize).min(64);
                if f != self.fase {
                    self.fase = f;
                    self.rebuild();
                }
            }
            _ => {}
        }
    }

    fn param(&self, index: u32) -> f32 {
        match index {
            0 => self.mode,
            1 => self.level_db,
            _ => self.fase as f32,
        }
    }

    fn load_asset(&mut self, index: u32, data: &[u8]) -> Result<(), AssetError> {
        if index != 0 {
            return Err(AssetError::BadIndex);
        }
        let ir = Ir::parse(data).map_err(|_| AssetError::BadData)?;
        self.ir = if ir.sample_rate == self.sample_rate {
            ir.samples
        } else if ir.sample_rate == 48000 && (self.sample_rate == 96000 || self.sample_rate == 192000) {
            nam::multitaxa::sobe_ir(&ir.samples, (self.sample_rate / 48000) as usize)
        } else {
            return Err(AssetError::BadData);
        };
        self.rebuild();
        Ok(())
    }

    fn reset(&mut self) {
        match &mut self.conv {
            Conv::Cab(c) => c.reset(),
            Conv::CabLong(c) | Conv::Room(c) => c.reset(),
            Conv::Hib(h) => h.reset(),
            Conv::None => {}
        }
        self.defasa();
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        // Sem FLAG_BLOCK_IS_ARG o host aceita n <= max_block. So o `Hib` (blocos alinhados ao USB) aceita n variavel; os convolvers
        // de potencia de 2 exigem o bloco exato: n diferente sai em SILENCIO (nunca panico no laco de audio; o rig so usa n variavel
        // com bloco alinhado).
        if input.len() != self.block && !matches!(self.conv, Conv::Hib(_) | Conv::None) {
            output.fill(0.0);
            return;
        }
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
            Conv::Hib(h) => {
                let n = input.len();
                if self.mode >= 0.5 {
                    h.process(input, &mut self.wet[..n]);
                    let m = self.level;
                    for ((o, x), w) in output.iter_mut().zip(input).zip(&self.wet[..n]) {
                        *o = *x + m * w;
                    }
                } else {
                    h.process(input, output);
                    if self.level_db != 0.0 {
                        let g = self.level;
                        output.iter_mut().for_each(|v| *v *= g);
                    }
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
                Conv::Hib(h) => h.memory_bytes(),
                Conv::None => 0,
            }
    }
}
