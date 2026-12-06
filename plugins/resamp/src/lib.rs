//! Plugin LOPS `com.leanos.resamp` (PROTOTIPO de estudo, docs/MULTITAXA.md): envelope multitaxa. Recebe audio na taxa da interface
//! (48 kHz x `ratio`), decima para 48 kHz com um FIR polifasico de fase linear, aplica um ganho (`gain`, no lugar de um efeito
//! qualquer) NA TAXA BAIXA e interpola de volta. Serve para medir o custo e o atraso da reamostragem, nao e um efeito.
//!
//! Parametros: `bypass` (0/1, padrao 0: 1 copia a entrada sem reamostrar), `ratio` (2 ou 4, padrao 4), `quality` (0, 1 ou 2, padrao 1),
//! `gain` (-24 a 24 dB, padrao 0).
//!
//! Projeto do filtro (sempre com a taxa baixa FIXA em 48 kHz, taxa alta = 48 kHz x ratio; independe do `sample_rate` informado pelo
//! host, para que a medida no `rig sim` (que roda a 48 kHz) use os mesmos filtros de 96/192 kHz):
//!   quality 1: atenuacao 90 dB, banda de passagem ate 20 kHz, de rejeicao a partir de 24 kHz (transicao de 4 kHz);
//!   quality 0: atenuacao 60 dB, passagem ate 16 kHz, rejeicao a partir de 24 kHz (transicao de 8 kHz);
//!   quality 2: FIR de FASE MINIMA (tabela em `minfase.rs`, gerada por `scripts/resamp_gerar_q2.py`), 90 dB, passagem ate 20 kHz, rejeicao a partir de 28 kHz
//!   (dobra para <= 20 kHz): 129 taps a 192 kHz (64 a 96 kHz) e atraso de ida e volta de ~99 us (contra 1437 us da quality 1); o atraso de grupo varia ~79 us entre 0,1 e 18 kHz.
//! Janela de Kaiser (beta = 0,1102 (A - 8,7), N = (A - 7,95) / (2,285 dw) + 1 taps, N impar). As quatro combinacoes de
//! (ratio, quality) sao calculadas (ou lidas da tabela) em `new` (pode alocar); `process` nao aloca.
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use lops::{ParamDesc, Plugin, PluginDesc};

mod minfase;

/// Taxa baixa (a das cadeias NAM/IR), em Hz.
pub const TAXA_BAIXA: f64 = 48000.0;
const PI: f64 = core::f64::consts::PI;

/// Padroes dos parametros (bypass, ratio, quality, gain).
const PADRAO: [f32; 4] = [0.0, 4.0, 1.0, 0.0];

static PARAMS: [ParamDesc; 4] = [
    ParamDesc::new(c"bypass", c"", 0.0, 1.0, PADRAO[0]),
    ParamDesc::new(c"ratio", c"x", 2.0, 4.0, PADRAO[1]),
    ParamDesc::new(c"quality", c"", 0.0, 2.0, PADRAO[2]),
    ParamDesc::new(c"gain", c"dB", -24.0, 24.0, PADRAO[3]),
];
// Latencia do padrao (ratio 4, quality 1), em amostras na taxa alta: ver `Filtro::atraso` e os testes.
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.resamp", c"Resamp (prototipo)", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 0);

fn sin(x: f64) -> f64 {
    // reduz para [-pi, pi] e soma a serie de Taylor ate x^21 (erro < 1e-10 nesse intervalo)
    let mut x = x - ((x / (2.0 * PI)) as i64 as f64) * 2.0 * PI;
    if x > PI {
        x -= 2.0 * PI;
    } else if x < -PI {
        x += 2.0 * PI;
    }
    let x2 = x * x;
    let mut termo = x;
    let mut soma = x;
    let mut k = 1.0;
    while k < 11.0 {
        termo *= -x2 / ((2.0 * k) * (2.0 * k + 1.0));
        soma += termo;
        k += 1.0;
    }
    soma
}

fn sqrt(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut r = if x > 1.0 { x } else { 1.0 };
    for _ in 0..60 {
        r = 0.5 * (r + x / r);
    }
    r
}

/// Funcao de Bessel modificada de ordem 0 (serie).
fn i0(x: f64) -> f64 {
    let (mut soma, mut termo) = (1.0, 1.0);
    let q = x * x / 4.0;
    let mut k = 1.0;
    while k < 200.0 {
        termo *= q / (k * k);
        soma += termo;
        if termo < soma * 1e-16 {
            break;
        }
        k += 1.0;
    }
    soma
}

/// Um filtro passa-baixas FIR (fase linear) projetado para a razao `m` e a qualidade `q`, em fase polifasica.
struct Filtro {
    m: usize,
    /// taps do filtro, antes do preenchimento com zeros (so informativo)
    #[allow(dead_code)]
    n: usize,
    /// taps por fase (ceil(n / m))
    k: usize,
    /// decimador: h[0..k*m], ganho DC 1 (preenchido com zeros no fim)
    h: Vec<f32>,
    /// interpolador: fase p em hp[p*k .. (p+1)*k], hp[p][j] = m * h[p + j*m]
    hp: Vec<f32>,
    /// atraso de ida e volta nominal (amostras na taxa alta): N-1 nos FIR de fase linear; 2 x atraso de grupo em DC nos de fase minima
    atraso_nom: usize,
}

impl Filtro {
    /// FIR de fase minima a partir da tabela (soma 1): mesmo desenho polifasico dos outros.
    fn de_tabela(m: usize, tabela: &[f32]) -> Filtro {
        let n = tabela.len();
        let k = n.div_ceil(m);
        let mut hd = vec![0.0f32; k * m];
        hd[..n].copy_from_slice(tabela);
        let mut hp = vec![0.0f32; k * m];
        for p in 0..m {
            for j in 0..k {
                hp[p * k + j] = m as f32 * hd[p + j * m];
            }
        }
        // atraso de grupo em DC = sum(i h[i]) / sum(h); ida e volta = o dobro (decimador e interpolador usam o mesmo filtro)
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for (i, v) in tabela.iter().enumerate() {
            num += i as f64 * *v as f64;
            den += *v as f64;
        }
        let atraso_nom = (2.0 * num / den + 0.5) as usize;
        Filtro { m, n, k, h: hd, hp, atraso_nom }
    }

    fn novo(m: usize, qualidade: u32) -> Filtro {
        if qualidade == 2 {
            return Filtro::de_tabela(m, if m == 4 { &minfase::Q2_M4 } else { &minfase::Q2_M2 });
        }
        let (a, transicao) = if qualidade == 0 { (60.0, 8000.0) } else { (90.0, 4000.0) };
        let fs = TAXA_BAIXA * m as f64;
        let fc = (TAXA_BAIXA / 2.0 - transicao / 2.0) / fs; // ciclos por amostra na taxa alta
        let dw = 2.0 * PI * transicao / fs;
        let mut n = ((a - 7.95) / (2.285 * dw)) as usize + 2;
        if n % 2 == 0 {
            n += 1;
        }
        let beta = 0.1102 * (a - 8.7);
        let centro = (n - 1) as f64 / 2.0;
        let k = n.div_ceil(m);
        let mut h = vec![0.0f64; k * m];
        let i0b = i0(beta);
        for (i, v) in h.iter_mut().enumerate().take(n) {
            let t = i as f64 - centro;
            let sinc = if t == 0.0 { 2.0 * fc } else { sin(2.0 * PI * fc * t) / (PI * t) };
            let r = t / centro;
            let janela = i0(beta * sqrt(1.0 - r * r)) / i0b;
            *v = sinc * janela;
        }
        let soma: f64 = h.iter().sum();
        let hd: Vec<f32> = h.iter().map(|v| (*v / soma) as f32).collect();
        let mut hp = vec![0.0f32; k * m];
        for p in 0..m {
            for j in 0..k {
                hp[p * k + j] = m as f32 * hd[p + j * m];
            }
        }
        Filtro { m, n, k, h: hd, hp, atraso_nom: n - 1 }
    }

    /// Atraso do envelope (decimador + interpolador), em amostras na taxa alta, sem contar o alinhamento de fase.
    fn atraso(&self) -> usize {
        self.atraso_nom
    }
}

pub struct ResampPlugin {
    p: [f32; 4],
    /// filtros por (ratio 2/4) x (quality 0/1/2): indice (ratio 4 ? 3 : 0) + quality
    filtros: [Filtro; 6],
    sel: usize,
    ganho: f32,
    bypass: bool,
    /// historico do decimador (anel duplo, mais novo primeiro) e do interpolador
    dh: Vec<f32>,
    dpos: usize,
    ih: Vec<f32>,
    ipos: usize,
    fase: usize,
    fila: [f32; 4],
    qi: usize,
}

/// Qualidade (0, 1 ou 2) a partir do valor do parametro.
fn qualidade(v: f32) -> usize {
    if v >= 1.5 {
        2
    } else if v >= 0.5 {
        1
    } else {
        0
    }
}

impl ResampPlugin {
    fn escolhe(&mut self) {
        let m = if self.p[1] >= 3.0 { 4 } else { 2 };
        let q = qualidade(self.p[2]);
        let novo = (if m == 4 { 3 } else { 0 }) + q;
        if novo != self.sel {
            self.sel = novo;
            self.zera();
        }
    }

    fn zera(&mut self) {
        self.dh.iter_mut().for_each(|v| *v = 0.0);
        self.ih.iter_mut().for_each(|v| *v = 0.0);
        self.fila = [0.0; 4];
        self.qi = 0;
        self.fase = 0;
    }

    /// Atraso total (amostras na taxa alta) da configuracao atual, para os testes e a documentacao.
    pub fn atraso_amostras(&self) -> usize {
        self.filtros[self.sel].atraso()
    }
}

impl Plugin for ResampPlugin {
    const DESC: &'static PluginDesc = &DESC;

    fn new(_sample_rate: f32, _max_block: u32) -> Self {
        let filtros = [Filtro::novo(2, 0), Filtro::novo(2, 1), Filtro::novo(2, 2), Filtro::novo(4, 0), Filtro::novo(4, 1), Filtro::novo(4, 2)];
        let maxn = filtros.iter().map(|f| f.k * f.m).max().unwrap();
        let maxk = filtros.iter().map(|f| f.k).max().unwrap();
        ResampPlugin {
            p: PADRAO,
            filtros,
            sel: (if PADRAO[1] >= 3.0 { 3 } else { 0 }) + qualidade(PADRAO[2]),
            ganho: 1.0,
            bypass: false,
            dh: vec![0.0; 2 * maxn],
            dpos: 0,
            ih: vec![0.0; 2 * maxk],
            ipos: 0,
            fase: 0,
            fila: [0.0; 4],
            qi: 0,
        }
    }

    fn set_param(&mut self, index: u32, value: f32) {
        let i = index as usize;
        if i >= 4 {
            return;
        }
        self.p[i] = value;
        match i {
            0 => self.bypass = value >= 0.5,
            1 | 2 => self.escolhe(),
            _ => {
                // ganho em dB -> linear: 10^(dB/20) = 2^(dB * 0,16609640474)
                let e = value * 0.166_096_4;
                self.ganho = exp2(e);
            }
        }
    }

    fn param(&self, index: u32) -> f32 {
        self.p.get(index as usize).copied().unwrap_or(0.0)
    }

    fn reset(&mut self) {
        self.zera();
    }

    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let frames = input.len().min(output.len());
        if self.bypass {
            output[..frames].copy_from_slice(&input[..frames]);
            return;
        }
        let f = &self.filtros[self.sel];
        let (m, n, k) = (f.m, f.k * f.m, f.k);
        for s in 0..frames {
            // decimador: empurra a amostra (anel duplo, mais nova na posicao dpos)
            self.dpos = if self.dpos == 0 { n - 1 } else { self.dpos - 1 };
            self.dh[self.dpos] = input[s];
            self.dh[self.dpos + n] = input[s];
            self.fase += 1;
            if self.fase == m {
                self.fase = 0;
                let janela = &self.dh[self.dpos..self.dpos + n];
                let mut acc = 0.0f32;
                for (a, b) in f.h.iter().zip(janela) {
                    acc += a * b;
                }
                // "efeito" na taxa baixa
                let baixa = acc * self.ganho;
                // interpolador: entra uma amostra baixa, saem m amostras altas (uma por fase)
                self.ipos = if self.ipos == 0 { k - 1 } else { self.ipos - 1 };
                self.ih[self.ipos] = baixa;
                self.ih[self.ipos + k] = baixa;
                let hist = &self.ih[self.ipos..self.ipos + k];
                for p in 0..m {
                    let fase = &f.hp[p * k..(p + 1) * k];
                    let mut y = 0.0f32;
                    for (a, b) in fase.iter().zip(hist) {
                        y += a * b;
                    }
                    self.fila[p] = y;
                }
                self.qi = 0;
            }
            output[s] = self.fila[self.qi];
            self.qi += 1;
        }
    }

    /// ABI v2: latencia de ida e volta da configuracao atual (ratio, quality), em amostras da taxa alta (a do plugin). Bypass = 0.
    fn latency(&self) -> u32 {
        if self.bypass { 0 } else { self.atraso_amostras() as u32 }
    }

    fn memory(&self) -> usize {
        core::mem::size_of::<Self>()
            + (self.dh.len() + self.ih.len()) * 4
            + self.filtros.iter().map(|f| (f.h.len() + f.hp.len()) * 4).sum::<usize>()
    }
}

/// 2^x para |x| pequeno (x em -4..4): parte inteira por deslocamento de expoente, fracao por polinomio de grau 6.
fn exp2(x: f32) -> f32 {
    let xi = if x >= 0.0 { x as i32 } else { x as i32 - 1 };
    let fr = x - xi as f32;
    // 2^fr em [0, 1): polinomio minimax (erro < 2e-7)
    let p = 1.0 + fr * (0.693_147_2 + fr * (0.240_226_5 + fr * (0.055_504_11 + fr * (0.009_618_129 + fr * (0.001_333_355_8 + fr * 0.000_154_035_3)))));
    p * f32::from_bits(((xi + 127) as u32) << 23)
}
