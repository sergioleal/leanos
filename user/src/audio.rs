//! ulib::audio: teste da saida de audio USB (Quantum ES 2): uma senoide de teste.
//! Sem float: o seno e uma parabola (erro de ~1,7%, de sobra para um tom de teste).

use crate::{audio_info, audio_latency, audio_write, println, sleep, uptime_ms};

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

/// Mede a latencia "escrita -> leitura" com um cabo ligando a saida principal (L) a entrada 1 da
/// interface: toca um clique, mede quanto tempo ate ele voltar pela captura. `lead_us` e o adiantamento da
/// saida (modo de baixa latencia); 0 = modo normal (58 ms). Mostra minimo, mediana e maximo de `rounds`
/// medidas. Num rig o caminho todo e esta latencia + o tempo de coletar um bloco (1,3 ms) e o DSP.
pub fn loopback(lead_us: u32, rounds: usize) {
    use crate::util::{tick_freq, ticks};
    println!("loopback: ligue a saida principal L na entrada 1 (volume baixo)");
    crate::rt(true);
    audio_latency(lead_us);
    if lead_us == 0 {
        println!("  adiantamento da saida: modo normal (58 ms)");
    } else {
        println!("  adiantamento da saida: {lead_us} us (modo de baixa latencia)");
    }
    let f = tick_freq();
    let mut rd = [0i32; 2048];
    let mut click = [0i32; 96]; // 48 quadros estereo
    for v in click.iter_mut() {
        *v = 6_000_000; // ~ -3 dBFS
    }
    let mut res = [0u32; 64];
    let mut n_res = 0usize;
    let mut lost = 0;
    let mut peak = 0i32; // maior amostra vista na entrada 1 (diagnostico quando nada volta)
    let rounds = rounds.clamp(1, 64);
    for _ in 0..rounds {
        sleep(200); // a saida esvazia sozinha (silencio) e o clique anterior acaba
        while let Some(n) = crate::capture::read(&mut rd) {
            if n == 0 {
                break;
            }
        }
        let t0 = ticks();
        if audio_write(&click) < 48 {
            lost += 1;
            continue;
        }
        let limit = t0 + f / 2; // meio segundo
        let mut found = false;
        'wait: while ticks() < limit {
            match crate::capture::read(&mut rd) {
                Some(n) if n > 0 => {
                    for i in 0..n {
                        peak = peak.max(rd[2 * i].abs());
                        if rd[2 * i].abs() > 60_000 {
                            res[n_res] = ((ticks() - t0) * 1_000_000 / f) as u32;
                            n_res += 1;
                            found = true;
                            break 'wait;
                        }
                    }
                }
                Some(_) => crate::yield_now(),
                None => {
                    println!("  sem entrada de audio (Quantum ligada?)");
                    audio_latency(0);
                    crate::rt(false);
                    return;
                }
            }
        }
        if !found {
            lost += 1;
        }
    }
    audio_latency(0);
    crate::rt(false);
    let res = &mut res[..n_res];
    if res.is_empty() {
        println!("  nenhum clique voltou: cabo, volume do aparelho ou entrada 1? ({lost} perdidos; pico visto na entrada 1: {peak} de 8388607, precisa passar de 60000)");
        return;
    }
    res.sort_unstable();
    let ms = |us: u32| us as f32 / 1000.0;
    println!(
        "  escrita -> leitura: minimo {:.2} ms, mediana {:.2} ms, maximo {:.2} ms  ({} medidas, {} perdidas)",
        ms(res[0]),
        ms(res[res.len() / 2]),
        ms(res[res.len() - 1]),
        res.len(),
        lost
    );
    println!("  num rig: some ~1,3 ms (bloco de 64) e o DSP (~0,1 ms)");
    info();
}
