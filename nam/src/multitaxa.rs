//! Multitaxa (proposta do usuario 2026-12-07, docs/MULTITAXA.md §10): desacoplar a taxa do TRANSPORTE (USB, 96/192 kHz) da taxa de
//! PROCESSAMENTO (48 kHz, a dos modelos NAM e das IRs gravadas).
//!
//! - [`Multitaxa`]: reamostrador do HOST em blocos. `desce` decima um bloco da taxa alta para 48 kHz (quantas amostras baixas a fase
//!   permitir), o host roda a cadeia inteira nessas amostras, e `sobe` interpola de volta exatamente o mesmo numero de amostras altas
//!   que entraram. A saida e IDENTICA a do plugin `resamp` amostra a amostra (mesmos filtros, mesmo calendario: a amostra baixa
//!   calculada no instante s ja sai no instante s): nenhum buffer alem do atraso do FIR e da fase de alinhamento (0 a m-1 amostras altas).
//!   Filtros: os do `resamp` (qualidade 0 e 1 de fase linear, Kaiser; qualidade 2 de fase minima, tabela `minfase.rs`, copia da do plugin).
//! - [`sobe_ir`]: reamostra uma IR de 48 kHz para 48 kHz x m NO CARREGAMENTO (offline), com um interpolador de fase linear CENTRADO
//!   (sem atraso: o pico da IR fica no mesmo instante em segundos). Ganho: a soma dos taps cresce m vezes, entao a IR sai x 1/m.
//!
//! Sem libm: seno, cosseno, raiz e I0 em f64 so no projeto dos filtros; `desce`/`sobe` nao alocam.

use alloc::vec;
use alloc::vec::Vec;

use crate::fx::{cos_sin, sqrt};
use crate::minfase;

/// Taxa baixa (a das cadeias NAM/IR), em Hz.
pub const TAXA_BAIXA: u32 = 48000;
const PI: f64 = core::f64::consts::PI;

/// seno com reducao de argumento (o `cos_sin` vale para |x| <= pi)
fn sin(x: f64) -> f64 {
    let v = x / (2.0 * PI);
    let k = (v + if v >= 0.0 { 0.5 } else { -0.5 }) as i64;
    cos_sin(x - k as f64 * 2.0 * PI).1
}

/// Bessel modificada de ordem 0 (janela de Kaiser).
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

/// Passa-baixas FIR do decimador/interpolador para a razao `m` (2 = 96 kHz, 4 = 192 kHz), em forma polifasica. Mesmo projeto do plugin `resamp`.
pub struct Filtro {
    m: usize,
    /// taps por fase (ceil(n / m))
    k: usize,
    /// decimador: h[0..k*m], ganho DC 1 (zeros no fim)
    h: Vec<f32>,
    /// interpolador: fase p em hp[p*k .. (p+1)*k], hp[p][j] = m * h[p + j*m]
    hp: Vec<f32>,
    /// atraso de ida e volta nominal (amostras altas): N-1 na fase linear; 2 x atraso de grupo em DC na fase minima
    atraso: usize,
    /// taps do prototipo
    pub taps: usize,
}

impl Filtro {
    fn polifasico(m: usize, hd: Vec<f32>, taps: usize, atraso: usize) -> Filtro {
        let k = hd.len() / m;
        let mut hp = vec![0.0f32; k * m];
        for p in 0..m {
            for j in 0..k {
                hp[p * k + j] = m as f32 * hd[p + j * m];
            }
        }
        Filtro { m, k, h: hd, hp, atraso, taps }
    }

    /// `qualidade`: 0 = fase linear 60 dB, passa ate 16 kHz; 1 = fase linear 90 dB, passa ate 20 kHz; 2 = fase minima 90 dB, passa ate 20 kHz.
    pub fn novo(m: usize, qualidade: u32) -> Filtro {
        if qualidade >= 2 {
            let t: &[f32] = if m == 4 { &minfase::Q2_M4 } else { &minfase::Q2_M2 };
            let n = t.len();
            let mut hd = vec![0.0f32; n.div_ceil(m) * m];
            hd[..n].copy_from_slice(t);
            let (mut num, mut den) = (0.0f64, 0.0f64);
            for (i, v) in t.iter().enumerate() {
                num += i as f64 * *v as f64;
                den += *v as f64;
            }
            return Filtro::polifasico(m, hd, n, (2.0 * num / den + 0.5) as usize);
        }
        let (a, transicao) = if qualidade == 0 { (60.0, 8000.0) } else { (90.0, 4000.0) };
        let fs = TAXA_BAIXA as f64 * m as f64;
        let fc = (TAXA_BAIXA as f64 / 2.0 - transicao / 2.0) / fs;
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
            *v = sinc * i0(beta * sqrt(1.0 - r * r)) / i0b;
        }
        let soma: f64 = h.iter().sum();
        Filtro::polifasico(m, h.iter().map(|v| (*v / soma) as f32).collect(), n, n - 1)
    }
}

/// Reamostrador do host em blocos: taxa alta (48 kHz x m) -> 48 kHz -> taxa alta. Ver o comentario do modulo.
pub struct Multitaxa {
    f: Filtro,
    dh: Vec<f32>,
    dpos: usize,
    fase: usize,
    /// `fase` no inicio do ultimo `desce` (o `sobe` refaz o mesmo calendario)
    fase0: usize,
    /// amostras baixas devolvidas pelo ultimo `desce` (o `sobe` confere)
    nb: usize,
    ih: Vec<f32>,
    ipos: usize,
    fila: [f32; 4],
    qi: usize,
}

impl Multitaxa {
    /// `m` = 2 ou 4 (outro valor vira 4); `qualidade` 0, 1 ou 2.
    pub fn new(m: usize, qualidade: u32) -> Multitaxa {
        let m = if m == 2 { 2 } else { 4 };
        let f = Filtro::novo(m, qualidade);
        let (n, k) = (f.k * f.m, f.k);
        Multitaxa { f, dh: vec![0.0; 2 * n], dpos: 0, fase: 0, fase0: 0, nb: 0, ih: vec![0.0; 2 * k], ipos: 0, fila: [0.0; 4], qi: 0 }
    }

    pub fn razao(&self) -> usize {
        self.f.m
    }

    pub fn taps(&self) -> usize {
        self.f.taps
    }

    /// Atraso de ida e volta (decimador + interpolador) em amostras da taxa ALTA, sem a fase de alinhamento (0 a m-1 amostras).
    pub fn latencia(&self) -> usize {
        self.f.atraso
    }

    /// Maior numero de amostras baixas que um bloco de `n` amostras altas pode gerar.
    pub fn max_baixas(&self, n: usize) -> usize {
        n.div_ceil(self.f.m) + 1
    }

    pub fn reset(&mut self) {
        self.dh.iter_mut().for_each(|v| *v = 0.0);
        self.ih.iter_mut().for_each(|v| *v = 0.0);
        self.dpos = 0;
        self.ipos = 0;
        self.fase = 0;
        self.fase0 = 0;
        self.nb = 0;
        self.fila = [0.0; 4];
        self.qi = 0;
    }

    /// Decima `x` (taxa alta) em `baixa` (48 kHz); devolve quantas amostras baixas saíram (0 a `max_baixas(x.len())`).
    pub fn desce(&mut self, x: &[f32], baixa: &mut [f32]) -> usize {
        let (m, n) = (self.f.m, self.f.k * self.f.m);
        self.fase0 = self.fase;
        let mut j = 0;
        for &v in x {
            self.dpos = if self.dpos == 0 { n - 1 } else { self.dpos - 1 };
            self.dh[self.dpos] = v;
            self.dh[self.dpos + n] = v;
            self.fase += 1;
            if self.fase == m {
                self.fase = 0;
                let janela = &self.dh[self.dpos..self.dpos + n];
                let mut acc = 0.0f32;
                for (a, b) in self.f.h.iter().zip(janela) {
                    acc += a * b;
                }
                if j < baixa.len() {
                    baixa[j] = acc;
                }
                j += 1;
            }
        }
        self.nb = j.min(baixa.len());
        self.nb
    }

    /// Interpola `baixa` (as amostras devolvidas pelo `desce` deste bloco, ja processadas) de volta para `y` (o mesmo tamanho do `x` do `desce`).
    pub fn sobe(&mut self, baixa: &[f32], y: &mut [f32]) {
        let (m, k) = (self.f.m, self.f.k);
        let mut fase = self.fase0;
        let mut j = 0;
        for o in y.iter_mut() {
            fase += 1;
            if fase == m {
                fase = 0;
                let b = if j < baixa.len().min(self.nb) { baixa[j] } else { 0.0 };
                j += 1;
                self.ipos = if self.ipos == 0 { k - 1 } else { self.ipos - 1 };
                self.ih[self.ipos] = b;
                self.ih[self.ipos + k] = b;
                let hist = &self.ih[self.ipos..self.ipos + k];
                for p in 0..m {
                    let fh = &self.f.hp[p * k..(p + 1) * k];
                    let mut acc = 0.0f32;
                    for (a, c) in fh.iter().zip(hist) {
                        acc += a * c;
                    }
                    self.fila[p] = acc;
                }
                self.qi = 0;
            }
            *o = self.fila[self.qi.min(3)];
            self.qi += 1;
        }
    }
}

/// Reamostra a IR `ir` (48 kHz) para 48 kHz x `m` (2 ou 4) no carregamento: interpolador de fase linear CENTRADO (atraso zero), Kaiser
/// 100 dB, passa ate 20 kHz, rejeita as imagens a partir de 28 kHz; saida x 1/m (a soma dos taps nao muda). O comprimento em segundos e o
/// mesmo (+ meia janela do interpolador no fim); o pre-eco do interpolador antes do 1o tap e cortado (instante negativo).
pub fn sobe_ir(ir: &[f32], m: usize) -> Vec<f32> {
    if m <= 1 || ir.is_empty() {
        return ir.to_vec();
    }
    let fs = TAXA_BAIXA as f64 * m as f64;
    let (a, transicao) = (100.0, 8000.0);
    let dw = 2.0 * PI * transicao / fs;
    let mut n = ((a - 7.95) / (2.285 * dw)) as usize + 2;
    if n % 2 == 0 {
        n += 1;
    }
    let l = (n - 1) / 2;
    let beta = 0.1102 * (a - 8.7);
    let i0b = i0(beta);
    // g(t), t = -l..=l (amostras altas): sinc com corte na metade da taxa baixa (g(0) = 1, g(j m) = 0) vezes Kaiser
    let g: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 - l as f64;
            let x = t / m as f64;
            let sinc = if t == 0.0 { 1.0 } else { sin(PI * x) / (PI * x) };
            let r = t / l as f64;
            sinc * i0(beta * sqrt((1.0 - r * r).max(0.0))) / i0b
        })
        .collect();
    let len = ir.len() * m + l;
    let mut out = vec![0.0f64; len];
    for (kk, &h) in ir.iter().enumerate() {
        if h == 0.0 {
            continue;
        }
        let c = kk * m;
        for (i, gv) in g.iter().enumerate() {
            let t = c as isize + i as isize - l as isize;
            if t >= 0 && (t as usize) < len {
                out[t as usize] += h as f64 * gv;
            }
        }
    }
    let s = 1.0 / m as f64;
    out.iter().map(|v| (v * s) as f32).collect()
}
