// EXPERIMENTAL (feature `exp_ablacao`, nunca no kernel padrao): fila PCM SPSC (um produtor, um consumidor) SEM trava, so para a ablacao do plano
// de bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md, fase 2). Sem alocacao: a memoria e estatica. Indices monotonicos (`w` so o produtor escreve, `r` so o
// consumidor). So usa `core`, por isso o teste de PC (`rigpkg/tests/spsc.rs`) o inclui com `include!`.
use core::sync::atomic::{AtomicI32, AtomicUsize, Ordering};

/// Capacidade em amostras i32 (2 por quadro): 9600 quadros = 200 ms a 48 kHz, como a fila com trava.
pub const SPSC_CAP: usize = 9600 * 2;

pub struct Spsc {
    buf: [AtomicI32; SPSC_CAP],
    r: AtomicUsize,
    w: AtomicUsize,
}

impl Spsc {
    pub const fn new() -> Self {
        Spsc { buf: [const { AtomicI32::new(0) }; SPSC_CAP], r: AtomicUsize::new(0), w: AtomicUsize::new(0) }
    }
    /// Produtor: poe ate `src.len()` (par) amostras; devolve quantas AMOSTRAS couberam.
    pub fn write(&self, src: &[i32]) -> usize {
        let w = self.w.load(Ordering::Relaxed);
        let r = self.r.load(Ordering::Acquire);
        let n = (src.len() / 2 * 2).min(SPSC_CAP - w.wrapping_sub(r).min(SPSC_CAP));
        for (i, v) in src[..n].iter().enumerate() {
            self.buf[(w + i) % SPSC_CAP].store(*v, Ordering::Relaxed);
        }
        self.w.store(w + n, Ordering::Release);
        n
    }
    /// Consumidor: tira ate `dst.len()` amostras; o que faltar vira silencio. Devolve quantas amostras REAIS saíram.
    pub fn take(&self, dst: &mut [i32]) -> usize {
        let r = self.r.load(Ordering::Relaxed);
        let w = self.w.load(Ordering::Acquire);
        let n = dst.len().min(w.wrapping_sub(r).min(SPSC_CAP));
        for (i, d) in dst[..n].iter_mut().enumerate() {
            *d = self.buf[(r + i) % SPSC_CAP].load(Ordering::Relaxed);
        }
        self.r.store(r + n, Ordering::Release);
        for d in dst[n..].iter_mut() {
            *d = 0;
        }
        n
    }
    /// Amostras esperando.
    pub fn fill(&self) -> usize {
        let r = self.r.load(Ordering::Acquire);
        let w = self.w.load(Ordering::Acquire);
        w.wrapping_sub(r).min(SPSC_CAP)
    }
    /// Esvazia (so com o fluxo parado: o consumidor passa a ver a fila vazia).
    pub fn reset(&self) {
        self.r.store(self.w.load(Ordering::Acquire), Ordering::Release);
    }
}
