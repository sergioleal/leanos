//! ulib::audio: teste da saida de audio USB (Quantum ES 2): uma senoide de teste.
//! Sem float: o seno e uma parabola (erro de ~1,7%, de sobra para um tom de teste).

use crate::{audio_info, audio_write, println, sleep, uptime_ms};

const RATE: u64 = 48_000;
/// Amplitude: 2^21 de 2^23 = -12 dBFS.
const AMP: i32 = 1 << 21;

/// Seno aproximado de uma fase de 16 bits (0..65535 = uma volta), saida em -32768..32768.
fn sin16(p: u32) -> i32 {
    let t = (p & 0x7FFF) as i32;
    let y = (4 * t * (32768 - t)) >> 15; // 0..32768 na primeira metade
    if p & 0x8000 == 0 { y } else { -y }
}

/// Mostra o estado da saida de audio.
pub fn info() {
    let mut buf = [0u8; 1024];
    println!("{}", audio_info(&mut buf).trim_end());
}

/// Toca uma senoide de `freq` Hz por `secs` segundos (estereo, -12 dBFS) e mostra o estado no fim.
pub fn tone(secs: u64, freq: u64) {
    let (secs, freq) = (secs.clamp(1, 600), freq.clamp(20, 20_000));
    info();
    println!("audio: {freq} Hz por {secs} s (-12 dBFS, estereo)");
    let inc = ((freq << 32) / RATE) as u32;
    let mut phase = 0u32;
    let total = secs * RATE;
    let mut sent = 0u64;
    let t0 = uptime_ms();
    let mut chunk = [0i32; 512];
    while sent < total {
        let n = ((total - sent) as usize).min(chunk.len() / 2);
        for k in 0..n {
            let v = sin16(phase >> 16) * (AMP >> 15);
            chunk[2 * k] = v;
            chunk[2 * k + 1] = v;
            phase = phase.wrapping_add(inc);
        }
        // Fila cheia: espera um pouco (a saida consome 48 quadros por ms).
        let mut off = 0;
        while off < n {
            let got = audio_write(&chunk[2 * off..2 * n]);
            if got == 0 {
                sleep(5);
                if uptime_ms() - t0 > secs * 1000 + 5000 {
                    println!("audio: a fila nao esvazia (aparelho parado?)");
                    info();
                    return;
                }
            }
            off += got;
        }
        sent += n as u64;
    }
    sleep(300); // deixa a fila escoar
    info();
    println!("audio: fim ({} ms)", uptime_ms() - t0);
}
