//! Leitor do formato binario `.nbn` (gerado por `scripts/nam2nbn.py`).
//!
//! O `.nam` original e JSON; para nao precisar de parser JSON no kernel, o conversor
//! no PC valida o modelo e grava este formato compacto. Veja o docstring do script
//! para o layout exato dos bytes.

use alloc::vec::Vec;

/// Limites de sanidade (o inferidor usa vetores de pilha de tamanho fixo).
pub const MAX_WIDTH: usize = 64;
pub const MAX_LAYERS: usize = 64;
/// Orcamento de memoria de um submodelo: pesos + historico das camadas (em bytes).
/// Os limites por campo sozinhos permitiriam dezenas de GiB (kernel 4096 x dilatacao 2^20).
pub const MAX_MODEL_BYTES: usize = 24 << 20;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    BadMagic,
    Version(u32),
    Truncated,
    Invalid(&'static str),
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub kernel: usize,
    pub dilation: usize,
}

/// Um submodelo WaveNet (1 array de camadas, entrada/condicao de 1 canal).
#[derive(Clone, Debug)]
pub struct SubSpec {
    /// Limite superior do tamanho "slimmable" que usa este submodelo.
    pub max_value: f32,
    /// Canais da corrente residual (C).
    pub channels: usize,
    /// Largura do caminho ativado dentro da camada (B).
    pub bottleneck: usize,
    pub layers: Vec<Layer>,
    pub head_kernel: usize,
    pub head_bias: bool,
    pub negative_slope: f32,
    /// Pesos na ordem do NAM Core; o ultimo e o `head_scale`.
    pub weights: Vec<f32>,
}

impl SubSpec {
    /// Quantidade de pesos que a configuracao exige.
    pub fn expected_weights(&self) -> usize {
        let (c, b) = (self.channels, self.bottleneck);
        let mut n = c; // rechannel 1 -> C, sem bias
        for l in &self.layers {
            n += b * c * l.kernel + b; // conv C -> B + bias
            n += b; // input_mixin 1 -> B, sem bias
            n += c * b + c; // layer1x1 B -> C + bias
        }
        n += b * self.head_kernel + self.head_bias as usize; // head conv B -> 1
        n + 1 // head_scale
    }

    /// Amostras de historico que o modelo "enxerga" para tras (campo receptivo).
    pub fn receptive_field(&self) -> usize {
        1 + self.layers.iter().map(|l| (l.kernel - 1) * l.dilation).sum::<usize>() + (self.head_kernel - 1)
    }

    /// Multiplicacoes-acumulacoes por amostra (so as convolucoes e matrizes).
    pub fn macs_per_sample(&self) -> usize {
        let (c, b) = (self.channels, self.bottleneck);
        let mut n = c;
        for l in &self.layers {
            n += b * c * l.kernel + b + c * b;
        }
        n + b * self.head_kernel
    }
}

#[derive(Clone, Debug)]
pub struct Model {
    pub sample_rate: u32,
    /// NaN quando o modelo nao informa.
    pub loudness: f32,
    pub input_level_dbu: f32,
    pub output_level_dbu: f32,
    /// Em ordem crescente de `max_value`; o ultimo tem `max_value >= 1`.
    pub subs: Vec<SubSpec>,
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let end = self.pos.checked_add(n).ok_or(Error::Truncated)?;
        let s = self.b.get(self.pos..end).ok_or(Error::Truncated)?;
        self.pos = end;
        Ok(s)
    }
    fn u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> Result<f32, Error> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn usize(&mut self) -> Result<usize, Error> {
        Ok(self.u32()? as usize)
    }
}

impl Model {
    pub fn parse(bytes: &[u8]) -> Result<Model, Error> {
        let mut r = Reader { b: bytes, pos: 0 };
        if r.take(4)? != b"NAMB" {
            return Err(Error::BadMagic);
        }
        let ver = r.u32()?;
        if ver != 1 {
            return Err(Error::Version(ver));
        }
        let sample_rate = r.u32()?;
        let loudness = r.f32()?;
        let input_level_dbu = r.f32()?;
        let output_level_dbu = r.f32()?;
        let n_sub = r.usize()?;
        if n_sub == 0 || n_sub > 16 {
            return Err(Error::Invalid("numero de submodelos"));
        }
        let mut subs: Vec<SubSpec> = Vec::new();
        for _ in 0..n_sub {
            let max_value = r.f32()?;
            let channels = r.usize()?;
            let bottleneck = r.usize()?;
            let n_layers = r.usize()?;
            let head_kernel = r.usize()?;
            let head_bias = r.u32()? != 0;
            let negative_slope = r.f32()?;
            if channels == 0 || channels > MAX_WIDTH || bottleneck == 0 || bottleneck > MAX_WIDTH {
                return Err(Error::Invalid("largura (canais/bottleneck)"));
            }
            if n_layers == 0 || n_layers > MAX_LAYERS {
                return Err(Error::Invalid("numero de camadas"));
            }
            if head_kernel == 0 || head_kernel > 4096 {
                return Err(Error::Invalid("kernel do head"));
            }
            if !negative_slope.is_finite() || !max_value.is_finite() {
                return Err(Error::Invalid("valor nao finito"));
            }
            let mut layers = Vec::with_capacity(n_layers);
            for _ in 0..n_layers {
                let kernel = r.usize()?;
                let dilation = r.usize()?;
                if kernel == 0 || kernel > 4096 || dilation == 0 || dilation > 1 << 20 {
                    return Err(Error::Invalid("kernel/dilatacao"));
                }
                layers.push(Layer { kernel, dilation });
            }
            let mut spec = SubSpec {
                max_value,
                channels,
                bottleneck,
                layers,
                head_kernel,
                head_bias,
                negative_slope,
                weights: Vec::new(),
            };
            let n_weights = r.usize()?;
            if n_weights != spec.expected_weights() {
                return Err(Error::Invalid("numero de pesos"));
            }
            // Historico de cada camada: (kernel-1)*dilatacao amostras de C canais, f32.
            let mut bytes = n_weights.checked_mul(4).ok_or(Error::Invalid("orcamento de memoria"))?;
            for l in &spec.layers {
                bytes = (l.kernel - 1)
                    .checked_mul(l.dilation)
                    .and_then(|h| h.checked_mul(channels * 4))
                    .and_then(|h| h.checked_add(bytes))
                    .ok_or(Error::Invalid("orcamento de memoria"))?;
            }
            if bytes > MAX_MODEL_BYTES {
                return Err(Error::Invalid("modelo grande demais (orcamento de memoria)"));
            }
            let raw = r.take(n_weights.checked_mul(4).ok_or(Error::Truncated)?)?;
            spec.weights = raw
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
                .collect();
            if spec.weights.iter().any(|w| !w.is_finite()) {
                return Err(Error::Invalid("peso nao finito"));
            }
            if let Some(p) = subs.last() {
                if max_value < p.max_value {
                    return Err(Error::Invalid("submodelos fora de ordem"));
                }
            }
            subs.push(spec);
        }
        if subs.last().unwrap().max_value < 1.0 {
            return Err(Error::Invalid("ultimo max_value < 1"));
        }
        Ok(Model { sample_rate, loudness, input_level_dbu, output_level_dbu, subs })
    }
}
