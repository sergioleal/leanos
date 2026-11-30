//! ulib::capture: amostras da ENTRADA de áudio USB (a guitarra na Quantum ES 2), para osciloscópio,
//! analisador de espectro, afinador e efeitos. A saída fica em `ulib::audio`.
//!
//! O kernel guarda ~340 ms de quadros (L, R) a 48 kHz; leia com frequência para não perder amostras.

use crate::{sys, syscall6, ERR};

/// Taxa de amostragem da captura.
pub const RATE: u32 = 48_000;

/// Tira quadros novos da captura. `buf` recebe L, R, L, R... (i32 de 24 bits com sinal); retorna quantos
/// QUADROS foram copiados (até `buf.len() / 2`, no máximo 4096) ou `None` se não há entrada de áudio
/// (sem a Quantum ligada, ou sem interface de captura). Não bloqueia: 0 = nada novo ainda.
pub fn read(buf: &mut [i32]) -> Option<usize> {
    let frames = (buf.len() / 2).min(4096);
    let r = syscall6(sys::AUDIO_READ, buf.as_mut_ptr() as u64, frames as u64, 0, 0, 0, 0);
    (r != ERR).then_some(r as usize)
}
