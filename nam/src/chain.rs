//! Cadeia completa de guitarra: ganho de entrada -> noise gate -> NAM -> IR de caixa -> EQ ->
//! (reverb de sala em paralelo) -> volume. Mono, em blocos de `BLOCK` amostras, sem latencia
//! alem do bloco.

use crate::conv::{Convolver, LongConvolver};
use crate::fx::{Eq, Gain, Gate};
use crate::Nam;
use alloc::vec;
use alloc::vec::Vec;

/// Tamanho do bloco da cadeia (o mesmo do NAM e das IRs nos testes de desempenho).
pub const BLOCK: usize = 64;

pub struct Chain {
    pub sample_rate: u32,
    in_gain: Gain,
    gate: Option<Gate>,
    nam: Nam,
    cab: Option<Convolver>,
    eq: Eq,
    room: Option<LongConvolver>,
    room_mix: f32,
    out_gain: Gain,
    a: Vec<f32>,
    b: Vec<f32>,
    wet: Vec<f32>,
}

impl Chain {
    /// Cadeia "reta" (tudo plano/ligado em 0 dB). Os estagios sao trocados com os `set_*`.
    pub fn new(sample_rate: u32, nam: Nam) -> Chain {
        let fs = sample_rate as f32;
        Chain {
            sample_rate,
            in_gain: Gain::new(fs, 0.0, 10.0),
            gate: None,
            nam,
            cab: None,
            eq: Eq::flat(),
            room: None,
            room_mix: 0.0,
            out_gain: Gain::new(fs, 0.0, 10.0),
            a: vec![0.0; BLOCK],
            b: vec![0.0; BLOCK],
            wet: vec![0.0; BLOCK],
        }
    }

    pub fn set_gate(&mut self, gate: Option<Gate>) {
        self.gate = gate;
    }

    /// IR de caixa (mono, na taxa da cadeia). `None` tira o estagio.
    pub fn set_cab(&mut self, ir: Option<&[f32]>) {
        self.cab = ir.map(|h| Convolver::new(h, BLOCK));
    }

    pub fn set_eq(&mut self, eq: Eq) {
        self.eq = eq;
    }

    /// Reverb de sala em paralelo: a IR e normalizada (norma L2 = 1) para que `mix_db` valha como
    /// "quanto de sala sobre o som seco", e o resultado e somado ao sinal.
    pub fn set_room(&mut self, ir: Option<&[f32]>, mix_db: f32) {
        self.room = ir.map(|h| {
            let e: f64 = h.iter().map(|&v| v as f64 * v as f64).sum();
            let s = if e > 0.0 { (1.0 / crate::fx::sqrt(e)) as f32 } else { 1.0 };
            let scaled: Vec<f32> = h.iter().map(|&v| v * s).collect();
            LongConvolver::new(&scaled, BLOCK)
        });
        self.room_mix = crate::fx::db_to_lin(mix_db);
    }

    pub fn set_input_gain_db(&mut self, db: f32) {
        self.in_gain.set_db(db);
    }

    pub fn set_volume_db(&mut self, db: f32) {
        self.out_gain.set_db(db);
    }

    pub fn nam_mut(&mut self) -> &mut Nam {
        &mut self.nam
    }

    /// Zera o estado dos estagios e leva os ganhos direto aos alvos (sem rampa).
    pub fn reset(&mut self) {
        self.in_gain.snap();
        self.out_gain.snap();
        self.nam.reset();
        if let Some(g) = &mut self.gate {
            g.reset();
        }
        if let Some(c) = &mut self.cab {
            c.reset();
        }
        if let Some(r) = &mut self.room {
            r.reset();
        }
        self.eq.reset();
    }

    /// Memoria extra das IRs (espectros), em bytes.
    pub fn ir_memory_bytes(&self) -> usize {
        self.cab.as_ref().map_or(0, |c| c.memory_bytes()) + self.room.as_ref().map_or(0, |c| c.memory_bytes())
    }

    /// Processa exatamente `BLOCK` amostras.
    pub fn process_block(&mut self, input: &[f32], output: &mut [f32]) {
        assert!(input.len() == BLOCK && output.len() == BLOCK);
        self.a.copy_from_slice(input);
        self.in_gain.process(&mut self.a);
        if let Some(g) = &mut self.gate {
            g.process(&mut self.a);
        }
        self.nam.process(&self.a, &mut self.b);
        match &mut self.cab {
            Some(c) => c.process_block(&self.b, &mut self.a),
            None => self.a.copy_from_slice(&self.b),
        }
        self.eq.process(&mut self.a);
        if let Some(r) = &mut self.room {
            r.process_block(&self.a, &mut self.wet);
            let m = self.room_mix;
            for (x, w) in self.a.iter_mut().zip(&self.wet) {
                *x += m * w;
            }
        }
        self.out_gain.process(&mut self.a);
        output.copy_from_slice(&self.a);
    }

    /// Processa `input` (tamanho multiplo de `BLOCK`).
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        assert!(input.len() == output.len() && input.len() % BLOCK == 0);
        for (i, o) in input.chunks_exact(BLOCK).zip(output.chunks_exact_mut(BLOCK)) {
            self.process_block(i, o);
        }
    }
}
