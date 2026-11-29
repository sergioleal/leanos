//! Motor WaveNet, processando em blocos.
//!
//! Implementa o que os modelos A2 usam: 1 array de camadas; entrada e condicao de 1
//! canal; por camada `z = conv(x) + mixin(cond)`, `a = LeakyReLU(z)`, a ativacao soma no
//! acumulador do head e o residual segue `x + 1x1(a)`; o head e uma Conv1D de kernel
//! `head_kernel` (dilatacao 1) sobre o acumulador, escalada por `head_scale`.
//!
//! Estrategia: camada por camada sobre o bloco inteiro. Cada camada tem um buffer
//! tempo-maior (`[tempo][canal]`) com `(K-1)*dilatacao` amostras de historico na frente;
//! no fim do bloco o final do buffer vira o historico do proximo.
//!
//! Canais e bottleneck sao completados com zeros ate multiplo de 4 (`cp`, `bp`): pesos,
//! bias e buffers extras valem 0, e como LeakyReLU(0) = 0 os canais de enchimento ficam 0
//! para sempre (nao mudam o resultado).
//!
//! Dois caminhos de calculo, com o mesmo layout de memoria:
//! - **generico** (escalar): serve de referencia e roda em qualquer CPU;
//! - **NEON** (aarch64 com NEON, `cp == bp` entre 4 e 16): processa 4 amostras de cada vez
//!   com `fmla` por elemento, reaproveitando cada vetor de pesos 4 vezes.

use crate::format::{MAX_WIDTH, SubSpec};
use alloc::vec;
use alloc::vec::Vec;

/// Folga de linhas no fim dos buffers: o caminho NEON calcula ate 3 amostras alem do bloco
/// (lixo descartado), para sempre trabalhar de 4 em 4.
const SLACK: usize = 4;

/// Janela deslizante: cada buffer tem `hist + RING_BLOCKS * max_block` linhas e o bloco avanca
/// por ela; o historico so e copiado para o inicio quando a janela acaba (a cada RING_BLOCKS
/// blocos), em vez de a cada bloco (eram ~200 KB por instancia por bloco no Full).
const RING_BLOCKS: usize = 4;

struct LayerRt {
    k: usize,
    d: usize,
    /// Amostras de historico = (k-1)*d.
    hist: usize,
    /// Conv C->B: `[tap][j (cp)][i (bp)]`.
    wc: Vec<f32>,
    bc: Vec<f32>,
    /// input_mixin 1->B.
    wm: Vec<f32>,
    /// layer1x1 B->C: `[i (bp)][ci (cp)]`.
    w1: Vec<f32>,
    b1: Vec<f32>,
}

pub struct WaveNet {
    /// Largura do residual (`cp`) e do caminho ativado (`bp`), ja completadas para multiplo de 4.
    cp: usize,
    bp: usize,
    slope: f32,
    /// rechannel 1 -> C (comprimento `cp`).
    rechannel: Vec<f32>,
    layers: Vec<LayerRt>,
    /// Head: `[tap][bp]`.
    head_w: Vec<f32>,
    head_bias: f32,
    head_scale: f32,
    hk: usize,
    max_block: usize,
    /// Linhas da janela alem do historico, e quantas ja foram consumidas.
    ring: usize,
    pos: usize,
    /// Entrada do bloco, com zeros ate o proximo multiplo de 4.
    cond: Vec<f32>,
    /// Um buffer de entrada por camada: `(hist + ring + SLACK) * cp`.
    bufs: Vec<Vec<f32>>,
    /// Acumulador do head: `(hk - 1 + ring + SLACK) * bp`.
    head_buf: Vec<f32>,
    /// Caminho NEON disponivel para esta forma de modelo?
    neon_ok: bool,
    force_generic: bool,
}

impl WaveNet {
    /// `spec` ja foi validado por `Model::parse` (contagem de pesos e limites).
    pub fn new(spec: &SubSpec, max_block: usize) -> WaveNet {
        WaveNet::new_with(spec, max_block, RING_BLOCKS)
    }

    /// Como `new`, escolhendo o tamanho da janela deslizante em blocos (1 = copia o historico
    /// a cada bloco; maior = menos copia, mas buffers maiores e mais pressao no cache).
    pub fn new_with(spec: &SubSpec, max_block: usize, ring_blocks: usize) -> WaveNet {
        assert!(max_block > 0);
        let (c, b) = (spec.channels, spec.bottleneck);
        assert!(c <= MAX_WIDTH && b <= MAX_WIDTH);
        assert_eq!(spec.weights.len(), spec.expected_weights());
        let (cp, bp) = ((c + 3) & !3, (b + 3) & !3);
        let w = &spec.weights;
        let mut pos = 0usize;
        let mut take = |n: usize| {
            let s = &w[pos..pos + n];
            pos += n;
            s
        };
        let mut rechannel = vec![0.0f32; cp];
        rechannel[..c].copy_from_slice(take(c));
        let mut layers = Vec::with_capacity(spec.layers.len());
        for l in &spec.layers {
            let k = l.kernel;
            // Arquivo: conv[i][j][tap] (i = saida B, j = entrada C), depois bias[B].
            // Guardado como `[tap][j][i]`: o laco interno corre sobre i (contiguo).
            let raw = take(b * c * k);
            let mut wc = vec![0.0f32; k * cp * bp];
            for i in 0..b {
                for j in 0..c {
                    for tap in 0..k {
                        wc[(tap * cp + j) * bp + i] = raw[(i * c + j) * k + tap];
                    }
                }
            }
            let mut bc = vec![0.0f32; bp];
            bc[..b].copy_from_slice(take(b));
            let mut wm = vec![0.0f32; bp];
            wm[..b].copy_from_slice(take(b));
            // Arquivo: layer1x1[ci][i]; guardado transposto `[i][ci]`.
            let raw1 = take(c * b);
            let mut w1 = vec![0.0f32; bp * cp];
            for ci in 0..c {
                for i in 0..b {
                    w1[i * cp + ci] = raw1[ci * b + i];
                }
            }
            let mut b1 = vec![0.0f32; cp];
            b1[..c].copy_from_slice(take(c));
            layers.push(LayerRt { k, d: l.dilation, hist: (k - 1) * l.dilation, wc, bc, wm, w1, b1 });
        }
        let hk = spec.head_kernel;
        // Arquivo: head[0][j][tap] (1 saida, B entradas), depois bias (opcional).
        let raw = take(b * hk);
        let mut head_w = vec![0.0f32; hk * bp];
        for j in 0..b {
            for tap in 0..hk {
                head_w[tap * bp + j] = raw[j * hk + tap];
            }
        }
        let head_bias = if spec.head_bias { take(1)[0] } else { 0.0 };
        let head_scale = take(1)[0];
        debug_assert_eq!(pos, w.len());

        let ring = (ring_blocks.max(1) * max_block).max(max_block + 3);
        let bufs = layers.iter().map(|l| vec![0.0f32; (l.hist + ring + SLACK) * cp]).collect();
        let head_buf = vec![0.0f32; (hk - 1 + ring + SLACK) * bp];
        let neon_ok = cp == bp && (4..=16).contains(&cp) && (0.0..=1.0).contains(&spec.negative_slope);
        WaveNet {
            cp,
            bp,
            slope: spec.negative_slope,
            rechannel,
            layers,
            head_w,
            head_bias,
            head_scale,
            hk,
            max_block,
            ring,
            pos: 0,
            cond: vec![0.0f32; max_block + SLACK],
            bufs,
            head_buf,
            neon_ok,
            force_generic: false,
        }
    }

    /// Zera o estado (historico), como um modelo recem criado.
    pub fn reset(&mut self) {
        for buf in &mut self.bufs {
            buf.fill(0.0);
        }
        self.head_buf.fill(0.0);
        self.cond.fill(0.0);
        self.pos = 0;
    }

    pub fn max_block(&self) -> usize {
        self.max_block
    }

    /// Forca o caminho escalar (para comparar com o NEON ou depurar).
    pub fn set_force_generic(&mut self, on: bool) {
        self.force_generic = on;
    }

    /// Este modelo esta rodando pelo caminho NEON?
    pub fn uses_neon(&self) -> bool {
        cfg!(all(target_arch = "aarch64", target_feature = "neon")) && self.neon_ok && !self.force_generic
    }

    /// Processa `input` inteiro (qualquer tamanho), em pedacos de ate `max_block`.
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), output.len());
        let mb = self.max_block;
        for (i, o) in input.chunks(mb).zip(output.chunks_mut(mb)) {
            self.process_block(i, o);
        }
    }

    fn process_block(&mut self, inp: &[f32], out: &mut [f32]) {
        let n = inp.len();
        let n4 = (n + 3) & !3;
        let (cp, bp, hk) = (self.cp, self.bp, self.hk);

        if self.pos + n4 > self.ring {
            self.rebase(); // fim da janela: traz o historico de volta para o inicio
        }
        let p = self.pos;

        self.cond[..n].copy_from_slice(inp);
        self.cond[n..n4].fill(0.0);

        // rechannel (1 -> C) para o buffer da camada 0.
        {
            let h0 = self.layers[0].hist;
            let buf = &mut self.bufs[0];
            for t in 0..n4 {
                let row = &mut buf[(h0 + p + t) * cp..][..cp];
                let x = self.cond[t];
                for (r, &wr) in row.iter_mut().zip(&self.rechannel) {
                    *r = wr * x;
                }
            }
        }
        // O acumulador do head comeca zerado na regiao deste bloco.
        self.head_buf[(hk - 1 + p) * bp..(hk - 1 + p + n4) * bp].fill(0.0);

        #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
        if self.uses_neon() {
            match cp / 4 {
                1 => self.run_neon::<1>(n, n4, out),
                2 => self.run_neon::<2>(n, n4, out),
                3 => self.run_neon::<3>(n, n4, out),
                _ => self.run_neon::<4>(n, n4, out),
            }
            self.finish_block(n);
            return;
        }
        self.run_generic(n, out);
        self.finish_block(n);
    }

    /// Avanca a janela. O historico do proximo bloco sao as ultimas `hist` linhas, que ja
    /// estao no lugar: so e preciso copiar quando a janela acabar (`rebase`).
    fn finish_block(&mut self, n: usize) {
        self.pos += n;
    }

    /// Copia as ultimas `hist` linhas de cada buffer para o inicio e recomeca a janela.
    fn rebase(&mut self) {
        let (cp, bp, hk, p) = (self.cp, self.bp, self.hk, self.pos);
        for (lay, buf) in self.layers.iter().zip(self.bufs.iter_mut()) {
            if lay.hist > 0 && p > 0 {
                buf.copy_within(p * cp..(p + lay.hist) * cp, 0);
            }
        }
        if hk > 1 && p > 0 {
            self.head_buf.copy_within(p * bp..(p + hk - 1) * bp, 0);
        }
        self.pos = 0;
    }

    /// Caminho escalar (referencia).
    fn run_generic(&mut self, n: usize, out: &mut [f32]) {
        let (cp, bp, hk, slope) = (self.cp, self.bp, self.hk, self.slope);
        let p = self.pos;
        let nl = self.layers.len();
        for l in 0..nl {
            // Buffer desta camada (leitura) e da proxima (escrita).
            let (cur_part, next_part) = self.bufs.split_at_mut(l + 1);
            let cur = &cur_part[l];
            let lay = &self.layers[l];
            let mut next: Option<(&mut Vec<f32>, usize)> =
                next_part.first_mut().map(|v| (v, self.layers[l + 1].hist));
            let (k, d, hist) = (lay.k, lay.d, lay.hist);
            for t in 0..n {
                let mut zbuf = [0.0f32; MAX_WIDTH];
                let z = &mut zbuf[..bp];
                let x0 = self.cond[t];
                for i in 0..bp {
                    z[i] = lay.bc[i] + lay.wm[i] * x0;
                }
                for tap in 0..k {
                    let xrow = &cur[(p + t + tap * d) * cp..][..cp];
                    let wtap = &lay.wc[tap * cp * bp..][..cp * bp];
                    for j in 0..cp {
                        let xv = xrow[j];
                        let wrow = &wtap[j * bp..][..bp];
                        for i in 0..bp {
                            z[i] += wrow[i] * xv;
                        }
                    }
                }
                // Ativacao e acumulo no head.
                let hrow = &mut self.head_buf[(hk - 1 + p + t) * bp..][..bp];
                for i in 0..bp {
                    let v = z[i];
                    let a = if v > 0.0 { v } else { slope * v };
                    z[i] = a;
                    hrow[i] += a;
                }
                // Residual: proximo x = x + 1x1(a).
                if let Some((nbuf, nhist)) = next.as_mut() {
                    let xcur = &cur[(hist + p + t) * cp..][..cp];
                    let orow = &mut nbuf[(*nhist + p + t) * cp..][..cp];
                    orow.copy_from_slice(&lay.b1);
                    for i in 0..bp {
                        let av = z[i];
                        let wrow = &lay.w1[i * cp..][..cp];
                        for ci in 0..cp {
                            orow[ci] += wrow[ci] * av;
                        }
                    }
                    for ci in 0..cp {
                        orow[ci] += xcur[ci];
                    }
                }
            }
        }
        // Head: Conv1D (dilatacao 1) sobre o acumulador, depois head_scale.
        for t in 0..n {
            let mut acc = self.head_bias;
            for tap in 0..hk {
                let hrow = &self.head_buf[(p + t + tap) * bp..][..bp];
                let wrow = &self.head_w[tap * bp..][..bp];
                for i in 0..bp {
                    acc += wrow[i] * hrow[i];
                }
            }
            out[t] = acc * self.head_scale;
        }
    }

    /// Caminho NEON: `Q` = canais / 4 (1..=4).
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    fn run_neon<const Q: usize>(&mut self, n: usize, n4: usize, out: &mut [f32]) {
        let (cp, bp, hk) = (self.cp, self.bp, self.hk);
        let pos = self.pos;
        let nl = self.layers.len();
        let cond = self.cond.as_ptr();
        let head_rows = unsafe { self.head_buf.as_mut_ptr().add((hk - 1 + pos) * bp) };
        for l in 0..nl {
            let lay = &self.layers[l];
            let p = neon::LayerPtrs {
                wc: lay.wc.as_ptr(),
                bc: lay.bc.as_ptr(),
                wm: lay.wm.as_ptr(),
                w1: lay.w1.as_ptr(),
                b1: lay.b1.as_ptr(),
                k: lay.k,
                d: lay.d,
                hist: lay.hist,
            };
            let cur = unsafe { self.bufs[l].as_ptr().add(pos * cp) };
            let (next, nhist) = if l + 1 < nl {
                (unsafe { self.bufs[l + 1].as_mut_ptr().add(pos * cp) }, self.layers[l + 1].hist)
            } else {
                (core::ptr::null_mut(), 0)
            };
            // Seguro: `cur` e `next` sao buffers diferentes; os indices ficam dentro das
            // alocacoes (ver SLACK e as contas em `neon::layer`).
            unsafe { neon::layer::<Q>(&p, cur, next, nhist, cond, head_rows, self.slope, n4) };
        }
        unsafe {
            neon::head::<Q>(self.head_w.as_ptr(), hk, self.head_buf.as_ptr().add(pos * bp), self.head_bias, self.head_scale, n, out.as_mut_ptr())
        };
    }
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod neon {
    use core::arch::aarch64::*;

    pub struct LayerPtrs {
        pub wc: *const f32,
        pub bc: *const f32,
        pub wm: *const f32,
        pub w1: *const f32,
        pub b1: *const f32,
        pub k: usize,
        pub d: usize,
        pub hist: usize,
    }

    /// Uma camada para `n4` amostras (multiplo de 4), 4 amostras por vez.
    ///
    /// Linhas lidas de `cur`: `t0 + tap*d + s` (ate `n4 - 1 + hist`) e `hist + t0 + s`;
    /// escritas em `next`: `nhist + t0 + s`; em `head`: `t0 + s`. Todas ficam dentro das
    /// alocacoes (`max_block + SLACK` linhas alem do historico) porque `n4 <= max_block + 3`.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn layer<const Q: usize>(
        p: &LayerPtrs,
        cur: *const f32,
        next: *mut f32,
        nhist: usize,
        cond: *const f32,
        head: *mut f32,
        slope: f32,
        n4: usize,
    ) {
        unsafe {
            let n = Q * 4;
            let mut t0 = 0;
            while t0 < n4 {
                // z[s] = bias + mixin * entrada
                let mut z = [[vdupq_n_f32(0.0); Q]; 4];
                for s in 0..4 {
                    let c = *cond.add(t0 + s);
                    for q in 0..Q {
                        z[s][q] = vfmaq_n_f32(vld1q_f32(p.bc.add(4 * q)), vld1q_f32(p.wm.add(4 * q)), c);
                    }
                }
                // Convolucao dilatada: cada vetor de pesos serve as 4 amostras.
                for tap in 0..p.k {
                    let xb = cur.add((t0 + tap * p.d) * n);
                    let mut x = [[vdupq_n_f32(0.0); Q]; 4];
                    for s in 0..4 {
                        for q in 0..Q {
                            x[s][q] = vld1q_f32(xb.add(s * n + 4 * q));
                        }
                    }
                    let wt = p.wc.add(tap * n * n);
                    for jq in 0..Q {
                        macro_rules! step {
                            ($lane:literal) => {{
                                let j = jq * 4 + $lane;
                                for q in 0..Q {
                                    let w = vld1q_f32(wt.add(j * n + 4 * q));
                                    for s in 0..4 {
                                        z[s][q] = vfmaq_laneq_f32::<$lane>(z[s][q], w, x[s][jq]);
                                    }
                                }
                            }};
                        }
                        step!(0);
                        step!(1);
                        step!(2);
                        step!(3);
                    }
                }
                // LeakyReLU (0 <= slope <= 1): max(z, slope*z). Soma no head.
                for s in 0..4 {
                    for q in 0..Q {
                        let v = z[s][q];
                        let a = vmaxq_f32(v, vmulq_n_f32(v, slope));
                        z[s][q] = a;
                        let hp = head.add((t0 + s) * n + 4 * q);
                        vst1q_f32(hp, vaddq_f32(vld1q_f32(hp), a));
                    }
                }
                // Residual: proximo x = x + b1 + 1x1(a).
                if !next.is_null() {
                    let mut r = [[vdupq_n_f32(0.0); Q]; 4];
                    for s in 0..4 {
                        for q in 0..Q {
                            r[s][q] = vld1q_f32(p.b1.add(4 * q));
                        }
                    }
                    for iq in 0..Q {
                        macro_rules! step1 {
                            ($lane:literal) => {{
                                let i = iq * 4 + $lane;
                                for q in 0..Q {
                                    let w = vld1q_f32(p.w1.add(i * n + 4 * q));
                                    for s in 0..4 {
                                        r[s][q] = vfmaq_laneq_f32::<$lane>(r[s][q], w, z[s][iq]);
                                    }
                                }
                            }};
                        }
                        step1!(0);
                        step1!(1);
                        step1!(2);
                        step1!(3);
                    }
                    for s in 0..4 {
                        for q in 0..Q {
                            let xc = vld1q_f32(cur.add((p.hist + t0 + s) * n + 4 * q));
                            vst1q_f32(next.add((nhist + t0 + s) * n + 4 * q), vaddq_f32(r[s][q], xc));
                        }
                    }
                }
                t0 += 4;
            }
        }
    }

    /// Head: Conv1D de `hk` taps sobre o acumulador (linhas `t + tap` de `hbuf`).
    pub unsafe fn head<const Q: usize>(
        hw: *const f32,
        hk: usize,
        hbuf: *const f32,
        bias: f32,
        scale: f32,
        n: usize,
        out: *mut f32,
    ) {
        unsafe {
            let w = Q * 4;
            for t in 0..n {
                let mut acc = [vdupq_n_f32(0.0); Q];
                for tap in 0..hk {
                    let row = hbuf.add((t + tap) * w);
                    let wr = hw.add(tap * w);
                    for q in 0..Q {
                        acc[q] = vfmaq_f32(acc[q], vld1q_f32(wr.add(4 * q)), vld1q_f32(row.add(4 * q)));
                    }
                }
                let mut s = acc[0];
                for q in 1..Q {
                    s = vaddq_f32(s, acc[q]);
                }
                *out.add(t) = (vaddvq_f32(s) + bias) * scale;
            }
        }
    }
}
