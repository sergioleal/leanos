//! Convolucao com respostas ao impulso (IR de caixas e reverbs), por particoes uniformes com
//! FFT (overlap-save). `no_std` + `alloc`, sem libm.
//!
//! O sinal chega em blocos de `b` amostras (potencia de 2; o NAM tambem usa blocos de 64). A IR
//! e cortada em `p = ceil(len / b)` particoes de `b` amostras, cada uma transformada uma vez
//! (FFT real de `2b` pontos, `b + 1` bins). A cada bloco: uma FFT da entrada, `p` produtos
//! complexos acumulados (linha de atraso no dominio da frequencia) e uma FFT inversa. A latencia
//! alem do proprio bloco e zero (a particao 0 atua no bloco corrente).
//!
//! Layout dos espectros: separados em partes real e imaginaria (`[particao][bin]`), com os bins
//! completados ate multiplo de 4, para o laco de acumulo vetorizar em NEON.

use crate::format::Error;
use alloc::vec;
use alloc::vec::Vec;

const PI: f64 = core::f64::consts::PI;

/// (cos x, sin x) em f64 por serie de Taylor (sem libm). Exato o bastante para |x| <= pi.
fn cos_sin(x: f64) -> (f64, f64) {
    let x2 = x * x;
    let (mut c, mut s) = (1.0f64, x);
    let (mut tc, mut ts) = (1.0f64, x);
    for n in 1..30u32 {
        tc *= -x2 / ((2 * n - 1) as f64 * (2 * n) as f64);
        ts *= -x2 / ((2 * n) as f64 * (2 * n + 1) as f64);
        c += tc;
        s += ts;
    }
    (c, s)
}

/// FFT complexa de `m` pontos (potencia de 2), radix-2, no lugar.
struct Fft {
    m: usize,
    rev: Vec<u32>,
    /// exp(-2*pi*i*k/m) para k < m/2.
    tw_re: Vec<f32>,
    tw_im: Vec<f32>,
}

impl Fft {
    fn new(m: usize) -> Fft {
        assert!(m.is_power_of_two() && m >= 2);
        let bits = m.trailing_zeros();
        let rev = (0..m as u32).map(|i| i.reverse_bits() >> (32 - bits)).collect();
        let mut tw_re = Vec::with_capacity(m / 2);
        let mut tw_im = Vec::with_capacity(m / 2);
        for k in 0..m / 2 {
            let (c, s) = cos_sin(-2.0 * PI * k as f64 / m as f64);
            tw_re.push(c as f32);
            tw_im.push(s as f32);
        }
        Fft { m, rev, tw_re, tw_im }
    }

    /// `inverse`: usa o sinal oposto e divide por `m`.
    fn run(&self, re: &mut [f32], im: &mut [f32], inverse: bool) {
        let m = self.m;
        for i in 0..m {
            let j = self.rev[i] as usize;
            if j > i {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let sign = if inverse { -1.0f32 } else { 1.0 };
        let mut len = 2;
        while len <= m {
            let half = len / 2;
            let step = m / len;
            let mut i = 0;
            while i < m {
                for j in 0..half {
                    let (wr, wi) = (self.tw_re[j * step], sign * self.tw_im[j * step]);
                    let (a, b) = (i + j, i + j + half);
                    let tr = re[b] * wr - im[b] * wi;
                    let ti = re[b] * wi + im[b] * wr;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
                i += len;
            }
            len *= 2;
        }
        if inverse {
            let s = 1.0 / m as f32;
            for v in re.iter_mut() {
                *v *= s;
            }
            for v in im.iter_mut() {
                *v *= s;
            }
        }
    }
}

/// FFT real de `2m` pontos feita com uma FFT complexa de `m` pontos (dados pares/impares
/// empacotados em parte real/imaginaria) mais um passo de "desembaralhar".
struct RealFft {
    m: usize,
    fft: Fft,
    /// exp(-2*pi*i*k/(2m)) para k = 0..=m.
    w_re: Vec<f32>,
    w_im: Vec<f32>,
    zr: Vec<f32>,
    zi: Vec<f32>,
}

impl RealFft {
    fn new(m: usize) -> RealFft {
        let n = 2 * m;
        let mut w_re = Vec::with_capacity(m + 1);
        let mut w_im = Vec::with_capacity(m + 1);
        for k in 0..=m {
            let (c, s) = cos_sin(-2.0 * PI * k as f64 / n as f64);
            w_re.push(c as f32);
            w_im.push(s as f32);
        }
        RealFft { m, fft: Fft::new(m), w_re, w_im, zr: vec![0.0; m], zi: vec![0.0; m] }
    }

    /// `x`: `2m` amostras reais. Saida: `m + 1` bins (re, im) nas primeiras posicoes.
    fn forward(&mut self, x: &[f32], out_re: &mut [f32], out_im: &mut [f32]) {
        let m = self.m;
        for n in 0..m {
            self.zr[n] = x[2 * n];
            self.zi[n] = x[2 * n + 1];
        }
        self.fft.run(&mut self.zr, &mut self.zi, false);
        for k in 0..=m {
            let k1 = if k == m { 0 } else { k };
            let km = (m - k) % m;
            let (ar, ai) = (self.zr[k1], self.zi[k1]);
            let (br, bi) = (self.zr[km], -self.zi[km]);
            let (er, ei) = ((ar + br) * 0.5, (ai + bi) * 0.5);
            let (dr, di) = ((ar - br) * 0.5, (ai - bi) * 0.5);
            // xo = d / i = (d_im, -d_re)
            let (or, oi) = (di, -dr);
            let (wr, wi) = (self.w_re[k], self.w_im[k]);
            out_re[k] = er + (wr * or - wi * oi);
            out_im[k] = ei + (wr * oi + wi * or);
        }
    }

    /// Inversa: `m + 1` bins -> `2m` amostras reais (com a normalizacao correta).
    fn inverse(&mut self, in_re: &[f32], in_im: &[f32], out: &mut [f32]) {
        let m = self.m;
        for k in 0..m {
            let (xr, xi) = (in_re[k], in_im[k]);
            let (yr, yi) = (in_re[m - k], -in_im[m - k]);
            let (er, ei) = ((xr + yr) * 0.5, (xi + yi) * 0.5);
            let (dr, di) = ((xr - yr) * 0.5, (xi - yi) * 0.5);
            // xo = d * conj(W^k)
            let (wr, wi) = (self.w_re[k], -self.w_im[k]);
            let (or, oi) = (dr * wr - di * wi, dr * wi + di * wr);
            // Z = xe + i * xo
            self.zr[k] = er - oi;
            self.zi[k] = ei + or;
        }
        self.fft.run(&mut self.zr, &mut self.zi, true);
        for n in 0..m {
            out[2 * n] = self.zr[n];
            out[2 * n + 1] = self.zi[n];
        }
    }
}

/// Convolucao em blocos de `b` amostras com uma IR de qualquer tamanho.
pub struct Convolver {
    b: usize,
    bins: usize,
    /// `bins` completado ate multiplo de 4 (passo do acumulo vetorizado).
    stride: usize,
    p: usize,
    taps: usize,
    rfft: RealFft,
    h_re: Vec<f32>,
    h_im: Vec<f32>,
    /// Linha de atraso no dominio da frequencia: os `p` ultimos espectros de entrada.
    x_re: Vec<f32>,
    x_im: Vec<f32>,
    pos: usize,
    prev: Vec<f32>,
    frame: Vec<f32>,
    acc_re: Vec<f32>,
    acc_im: Vec<f32>,
    y: Vec<f32>,
}

impl Convolver {
    /// `ir`: amostras da resposta ao impulso (mono). `b`: tamanho do bloco (potencia de 2 >= 4).
    pub fn new(ir: &[f32], b: usize) -> Convolver {
        assert!(b.is_power_of_two() && b >= 4);
        let bins = b + 1;
        let stride = (bins + 3) & !3;
        let p = ir.len().div_ceil(b).max(1);
        let mut rfft = RealFft::new(b);
        let mut h_re = vec![0.0f32; p * stride];
        let mut h_im = vec![0.0f32; p * stride];
        let mut frame = vec![0.0f32; 2 * b];
        for j in 0..p {
            frame.fill(0.0);
            let seg = &ir[(j * b).min(ir.len())..((j + 1) * b).min(ir.len())];
            frame[..seg.len()].copy_from_slice(seg);
            rfft.forward(&frame, &mut h_re[j * stride..][..bins], &mut h_im[j * stride..][..bins]);
        }
        Convolver {
            b,
            bins,
            stride,
            p,
            taps: ir.len(),
            rfft,
            h_re,
            h_im,
            x_re: vec![0.0; p * stride],
            x_im: vec![0.0; p * stride],
            pos: 0,
            prev: vec![0.0; b],
            frame,
            acc_re: vec![0.0; stride],
            acc_im: vec![0.0; stride],
            y: vec![0.0; 2 * b],
        }
    }

    pub fn block_size(&self) -> usize {
        self.b
    }

    pub fn partitions(&self) -> usize {
        self.p
    }

    pub fn taps(&self) -> usize {
        self.taps
    }

    /// Memoria dos espectros (IR + linha de atraso), em bytes.
    pub fn memory_bytes(&self) -> usize {
        4 * 4 * self.p * self.stride
    }

    /// Zera o estado (sinal anterior), mantendo a IR.
    pub fn reset(&mut self) {
        self.x_re.fill(0.0);
        self.x_im.fill(0.0);
        self.prev.fill(0.0);
        self.pos = 0;
    }

    /// Processa exatamente um bloco de `b` amostras.
    pub fn process_block(&mut self, input: &[f32], output: &mut [f32]) {
        let (b, bins, stride, p) = (self.b, self.bins, self.stride, self.p);
        assert!(input.len() == b && output.len() == b);
        self.frame[..b].copy_from_slice(&self.prev);
        self.frame[b..].copy_from_slice(input);
        let pos = self.pos;
        self.rfft.forward(&self.frame, &mut self.x_re[pos * stride..][..bins], &mut self.x_im[pos * stride..][..bins]);

        self.acc_re.fill(0.0);
        self.acc_im.fill(0.0);
        for k in 0..p {
            let slot = if k <= pos { pos - k } else { pos + p - k };
            mac(
                &mut self.acc_re,
                &mut self.acc_im,
                &self.x_re[slot * stride..][..stride],
                &self.x_im[slot * stride..][..stride],
                &self.h_re[k * stride..][..stride],
                &self.h_im[k * stride..][..stride],
            );
        }
        self.rfft.inverse(&self.acc_re[..bins], &self.acc_im[..bins], &mut self.y);
        output.copy_from_slice(&self.y[b..]);
        self.prev.copy_from_slice(input);
        self.pos = if pos + 1 == p { 0 } else { pos + 1 };
    }

    /// Processa `input` (tamanho multiplo de `b`) em blocos.
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let b = self.b;
        assert!(input.len() == output.len() && input.len() % b == 0);
        for (i, o) in input.chunks_exact(b).zip(output.chunks_exact_mut(b)) {
            self.process_block(i, o);
        }
    }
}

/// `acc += x * h` (complexos, partes separadas), sobre `stride` bins (multiplo de 4).
#[inline]
fn mac(acc_re: &mut [f32], acc_im: &mut [f32], xr: &[f32], xi: &[f32], hr: &[f32], hi: &[f32]) {
    let n = acc_re.len();
    let (acc_im, xr, xi, hr, hi) = (&mut acc_im[..n], &xr[..n], &xi[..n], &hr[..n], &hi[..n]);
    for i in 0..n {
        acc_re[i] += xr[i] * hr[i] - xi[i] * hi[i];
        acc_im[i] += xr[i] * hi[i] + xi[i] * hr[i];
    }
}

// ---------------------------------------------------------------------------------------
// Convolucao NAO uniforme (para IRs longas: reverbs de sala)
// ---------------------------------------------------------------------------------------

/// Uma etapa da convolucao nao uniforme: particoes de `m` amostras (FFT de `2m` pontos) que
/// cobrem as amostras da IR a partir de `q * m`, calculadas **uma vez a cada `m` amostras de
/// entrada** (e nao a cada bloco), com o acumulo espalhado pelas chamadas do periodo anterior.
///
/// Causalidade: o bloco de saida `k` usa os quadros de entrada `G_{k-q-p}`, onde
/// `G_j = FFT(x[(j-1)m, (j+1)m))`. Com `q >= 2`, todos ja existem um periodo antes, entao o
/// acumulo de `Y_{k+1}` roda durante o periodo `k` e na fronteira so sobra a FFT inversa.
struct Stage {
    m: usize,
    q: usize,
    parts: usize,
    bins: usize,
    stride: usize,
    /// Tamanho do anel de quadros (`parts + q + 1`).
    ring: usize,
    rfft: RealFft,
    h_re: Vec<f32>,
    h_im: Vec<f32>,
    f_re: Vec<f32>,
    f_im: Vec<f32>,
    acc_re: Vec<f32>,
    acc_im: Vec<f32>,
    next_p: usize,
    per_call: usize,
    yblk: Vec<f32>,
    frame: Vec<f32>,
    y: Vec<f32>,
    /// Chamadas (blocos base) por periodo: `m / b`.
    pm: usize,
}

impl Stage {
    /// `seg`: as amostras da IR cobertas por esta etapa (comecam em `q * m`).
    fn new(seg: &[f32], b: usize, m: usize, q: usize) -> Stage {
        assert!(q >= 2 && m % b == 0);
        let bins = m + 1;
        let stride = (bins + 3) & !3;
        let parts = seg.len().div_ceil(m).max(1);
        let ring = parts + q + 1;
        let pm = m / b;
        let mut rfft = RealFft::new(m);
        let mut h_re = vec![0.0f32; parts * stride];
        let mut h_im = vec![0.0f32; parts * stride];
        let mut frame = vec![0.0f32; 2 * m];
        for p in 0..parts {
            frame.fill(0.0);
            let s = &seg[(p * m).min(seg.len())..((p + 1) * m).min(seg.len())];
            frame[..s.len()].copy_from_slice(s);
            rfft.forward(&frame, &mut h_re[p * stride..][..bins], &mut h_im[p * stride..][..bins]);
        }
        Stage {
            m,
            q,
            parts,
            bins,
            stride,
            ring,
            rfft,
            h_re,
            h_im,
            f_re: vec![0.0; ring * stride],
            f_im: vec![0.0; ring * stride],
            acc_re: vec![0.0; stride],
            acc_im: vec![0.0; stride],
            next_p: parts, // nada a acumular antes da primeira fronteira
            per_call: parts.div_ceil(pm),
            yblk: vec![0.0; m],
            frame,
            y: vec![0.0; 2 * m],
            pm,
        }
    }

    fn memory_bytes(&self) -> usize {
        4 * (self.h_re.len() + self.h_im.len() + self.f_re.len() + self.f_im.len())
    }

    fn reset(&mut self) {
        self.f_re.fill(0.0);
        self.f_im.fill(0.0);
        self.acc_re.fill(0.0);
        self.acc_im.fill(0.0);
        self.yblk.fill(0.0);
        self.next_p = self.parts;
    }

    /// Acumula as particoes `[from, to)` de `Y_target`.
    fn accumulate(&mut self, from: usize, to: usize, target: i64) {
        let (stride, ring) = (self.stride, self.ring as i64);
        for p in from..to {
            let j = target - self.q as i64 - p as i64;
            let slot = j.rem_euclid(ring) as usize;
            mac(
                &mut self.acc_re,
                &mut self.acc_im,
                &self.f_re[slot * stride..][..stride],
                &self.f_im[slot * stride..][..stride],
                &self.h_re[p * stride..][..stride],
                &self.h_im[p * stride..][..stride],
            );
        }
    }

    /// Chamada `c` (indice do bloco base). `hist`/`wpos`: entrada recebida ate agora (ANTES
    /// do bloco desta chamada). Soma a contribuicao desta etapa em `out`.
    fn step(&mut self, c: usize, b: usize, hist: &[f32], wpos: usize, out: &mut [f32]) {
        let mask = hist.len() - 1;
        let k = (c / self.pm) as i64;
        if c % self.pm == 0 {
            // (i) termina Y_k e transforma de volta: o bloco de saida do periodo k.
            self.accumulate(self.next_p, self.parts, k);
            let (bins, m) = (self.bins, self.m);
            self.rfft.inverse(&self.acc_re[..bins], &self.acc_im[..bins], &mut self.y);
            self.yblk.copy_from_slice(&self.y[m..]);
            // (ii) quadro G_{k-1} = FFT das ultimas 2m amostras de entrada.
            let start = wpos.wrapping_sub(2 * m);
            for (i, f) in self.frame.iter_mut().enumerate() {
                *f = hist[start.wrapping_add(i) & mask];
            }
            let slot = ((k - 1).rem_euclid(self.ring as i64)) as usize;
            let stride = self.stride;
            self.rfft.forward(&self.frame, &mut self.f_re[slot * stride..][..bins], &mut self.f_im[slot * stride..][..bins]);
            // (iii) recomeca o acumulo (agora de Y_{k+1}).
            self.acc_re.fill(0.0);
            self.acc_im.fill(0.0);
            self.next_p = 0;
        }
        let r = c % self.pm;
        for (o, y) in out.iter_mut().zip(&self.yblk[r * b..(r + 1) * b]) {
            *o += *y;
        }
        // Fatia do acumulo de Y_{k+1}, espalhada pelas chamadas deste periodo.
        let to = (self.next_p + self.per_call).min(self.parts);
        self.accumulate(self.next_p, to, k + 1);
        self.next_p = to;
    }
}

/// Convolucao nao uniforme de latencia zero para IRs longas: uma cabeca uniforme (as primeiras
/// `16 b` amostras, particoes de `b`) e etapas de particoes de `4 b` e `16 b` para o resto.
/// Cada etapa maior so processa seus dados a cada `m` amostras, entao o trafego de memoria por
/// bloco cai ~10x em relacao a particoes uniformes (e o espectro longo deixa de varrer o cache
/// a cada bloco). Em troca, ha um pequeno pico (uma FFT direta e uma inversa) na fronteira de
/// cada periodo.
pub struct LongConvolver {
    b: usize,
    head: Convolver,
    stages: Vec<Stage>,
    hist: Vec<f32>,
    wpos: usize,
    call: usize,
    taps: usize,
}

impl LongConvolver {
    pub fn new(ir: &[f32], b: usize) -> LongConvolver {
        assert!(b.is_power_of_two() && b >= 4 && !ir.is_empty());
        let head_taps = (16 * b).min(ir.len());
        let head = Convolver::new(&ir[..head_taps], b);
        let mut stages = Vec::new();
        let mut off = 16 * b;
        // (multiplo do bloco, maximo de particoes): 16b..48b com blocos de 4b; depois blocos de 16b.
        for (mult, max_parts) in [(4usize, 8usize), (16, usize::MAX)] {
            if off >= ir.len() {
                break;
            }
            let m = mult * b;
            debug_assert!(off % m == 0);
            let parts = (ir.len() - off).div_ceil(m).min(max_parts);
            let end = (off + parts * m).min(ir.len());
            stages.push(Stage::new(&ir[off..end], b, m, off / m));
            off += parts * m;
        }
        let max_m = stages.iter().map(|s| s.m).max().unwrap_or(b);
        let cap = (2 * max_m + b).next_power_of_two();
        LongConvolver { b, head, stages, hist: vec![0.0; cap], wpos: 0, call: 0, taps: ir.len() }
    }

    pub fn block_size(&self) -> usize {
        self.b
    }

    pub fn taps(&self) -> usize {
        self.taps
    }

    /// Particoes da cabeca + de cada etapa.
    pub fn partitions(&self) -> usize {
        self.head.partitions() + self.stages.iter().map(|s| s.parts).sum::<usize>()
    }

    pub fn memory_bytes(&self) -> usize {
        self.head.memory_bytes() + self.stages.iter().map(|s| s.memory_bytes()).sum::<usize>() + 4 * self.hist.len()
    }

    pub fn reset(&mut self) {
        self.head.reset();
        for s in &mut self.stages {
            s.reset();
        }
        self.hist.fill(0.0);
        self.wpos = 0;
        self.call = 0;
    }

    /// Processa exatamente um bloco de `b` amostras.
    pub fn process_block(&mut self, input: &[f32], output: &mut [f32]) {
        let b = self.b;
        assert!(input.len() == b && output.len() == b);
        self.head.process_block(input, output);
        let (c, wpos) = (self.call, self.wpos);
        for s in &mut self.stages {
            s.step(c, b, &self.hist, wpos, output);
        }
        let mask = self.hist.len() - 1;
        for (i, &x) in input.iter().enumerate() {
            self.hist[(wpos + i) & mask] = x;
        }
        self.wpos = wpos + b;
        self.call = c + 1;
    }

    /// Processa `input` (tamanho multiplo de `b`) em blocos.
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let b = self.b;
        assert!(input.len() == output.len() && input.len() % b == 0);
        for (i, o) in input.chunks_exact(b).zip(output.chunks_exact_mut(b)) {
            self.process_block(i, o);
        }
    }
}

/// Uma IR convertida por `scripts/ir2nbi.py`: mono, f32, na taxa `sample_rate`.
///
/// Formato `.nbi` (little-endian): `"NAMI"`, `u32` versao (1), `u32` taxa, `u32` n, `f32[n]`.
pub struct Ir {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

impl Ir {
    pub fn parse(bytes: &[u8]) -> Result<Ir, Error> {
        let rd = |o: usize| -> Result<u32, Error> {
            let s = bytes.get(o..o + 4).ok_or(Error::Truncated)?;
            Ok(u32::from_le_bytes(s.try_into().unwrap()))
        };
        if bytes.get(..4).ok_or(Error::Truncated)? != b"NAMI" {
            return Err(Error::BadMagic);
        }
        let ver = rd(4)?;
        if ver != 1 {
            return Err(Error::Version(ver));
        }
        let sample_rate = rd(8)?;
        let n = rd(12)? as usize;
        if n == 0 || n > 1 << 22 {
            return Err(Error::Invalid("tamanho da IR"));
        }
        let raw = bytes.get(16..16 + n * 4).ok_or(Error::Truncated)?;
        let samples: Vec<f32> = raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        if samples.iter().any(|v| !v.is_finite()) {
            return Err(Error::Invalid("amostra nao finita"));
        }
        Ok(Ir { sample_rate, samples })
    }
}
