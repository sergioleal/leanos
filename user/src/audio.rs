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

/// Primeiro numero depois de `key` no texto (ex.: "erros 0 (ultimo" com key "erros ").
fn num_after(text: &str, key: &str) -> u64 {
    let Some(i) = text.find(key) else { return 0 };
    text[i + key.len()..].chars().take_while(|c| c.is_ascii_digit()).fold(0u64, |a, c| a * 10 + (c as u64 - '0' as u64))
}

/// Nivel em dBFS de uma contagem de 24 bits (8388607 = 0 dBFS); 0 vira -120. Sem libm: log2 por expoente + polinomio (erro < 0,1 dB).
pub fn dbfs(v: u32) -> f32 {
    if v == 0 {
        return -120.0;
    }
    let msb = 31 - v.leading_zeros();
    let x = v as f32 / (1u32 << msb) as f32 - 1.0;
    let l2 = msb as f32 + x + 0.346 * x * (1.0 - x);
    6.0206 * (l2 - 23.0)
}

/// Bit 31 do argumento de `audio_latency`: modo TARDIO (ver `usb_audio::LATE_FLAG` no kernel).
pub const LATE_FLAG: u32 = 0x8000_0000;
/// Bit 30: manter o tick ligado no core de audio (so para experimento).
pub const KEEP_TICK_FLAG: u32 = 0x4000_0000;

/// Mede a latencia "escrita -> leitura" com um cabo ligando a saida principal (L) a entrada 1 da
/// interface: toca um clique, mede quanto tempo ate ele voltar pela captura. `arg` e o adiantamento da
/// saida em us (modo de baixa latencia; 0 = modo normal, 58 ms), com `LATE_FLAG` para o modo tardio.
/// Mostra minimo, mediana e maximo de `rounds` medidas e uma linha RESUMO (para colar) com jitter, perdas e
/// os erros/underruns ocorridos durante o teste. Num rig o caminho todo e esta latencia + o tempo de coletar um
/// bloco e o DSP.
pub fn loopback(arg: u32, rounds: usize, quiet: bool) {
    use crate::util::{tick_freq, ticks};
    let late = arg & LATE_FLAG != 0;
    let lead_us = arg & !LATE_FLAG;
    // O kernel arredonda para pacotes de 125 us e tem um minimo (8 no modo normal de baixa latencia, 1 no tardio).
    let eff_us = if lead_us == 0 { 0 } else { (lead_us / 125).clamp(if late { 1 } else { 8 }, 464) * 125 };
    if !quiet {
        println!("loopback: ligue a saida principal L na entrada 1 (volume baixo)");
    }
    crate::rt(true);
    let mut ibuf = [0u8; 1024];
    let (e0, u0) = {
        let t = audio_info(&mut ibuf);
        (num_after(t, "erros "), num_after(t, "underruns "))
    };
    audio_latency(arg);
    if quiet {
    } else if lead_us == 0 {
        println!("  adiantamento da saida: modo normal (58 ms)");
    } else {
        println!(
            "  adiantamento da saida: pedido {lead_us} us, efetivo {eff_us} us{} (modo de baixa latencia)",
            if late { ", TARDIO" } else { "" }
        );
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
    let (mut noise, mut pk_min, mut pk_max) = (0i32, i32::MAX, 0i32); // ruido de fundo e picos dos cliques que voltaram
    let rounds = rounds.clamp(1, 64);
    for _ in 0..rounds {
        sleep(200); // a saida esvazia sozinha (silencio) e o clique anterior acaba
        while let Some(n) = crate::capture::read(&mut rd) {
            if n == 0 {
                break;
            }
        }
        let tn = ticks() + f / 100; // 10 ms de captura SEM clique: ruido de fundo
        while ticks() < tn {
            if let Some(n) = crate::capture::read(&mut rd) {
                for i in 0..n {
                    noise = noise.max(rd[2 * i].abs());
                }
            }
        }
        let t0 = ticks();
        if audio_write(&click) < 48 {
            lost += 1;
            continue;
        }
        let limit = t0 + f / 2; // meio segundo
        let mut found = false;
        let mut cp = 0i32; // pico deste clique
        'wait: while ticks() < limit {
            match crate::capture::read(&mut rd) {
                Some(n) if n > 0 => {
                    for i in 0..n {
                        peak = peak.max(rd[2 * i].abs());
                        cp = cp.max(rd[2 * i].abs());
                        if rd[2 * i].abs() > 60_000 {
                            res[n_res] = ((ticks() - t0) * 1_000_000 / f) as u32;
                            n_res += 1;
                            found = true;
                            break 'wait;
                        }
                    }
                }
                Some(_) => core::hint::spin_loop(), // sem syscall: yield_now martelava a trava do escalonador
                None => {
                    println!("  sem entrada de audio (Quantum ligada?)");
                    audio_latency(0);
                    crate::rt(false);
                    return;
                }
            }
        }
        if found {
            // 3 ms a mais so para achar o PICO do clique (a latencia ja foi fixada)
            let until = ticks() + f * 3 / 1000;
            while ticks() < until {
                if let Some(n) = crate::capture::read(&mut rd) {
                    for i in 0..n {
                        cp = cp.max(rd[2 * i].abs());
                    }
                }
            }
            pk_min = pk_min.min(cp);
            pk_max = pk_max.max(cp);
        } else {
            lost += 1;
        }
    }
    let (e1, u1) = {
        let t = audio_info(&mut ibuf);
        (num_after(t, "erros "), num_after(t, "underruns "))
    };
    audio_latency(0);
    crate::rt(false);
    let (de, du) = (e1.saturating_sub(e0), u1.saturating_sub(u0));
    let res = &mut res[..n_res];
    if res.is_empty() {
        if !quiet {
            println!("  nenhum clique voltou: cabo, volume do aparelho ou entrada 1? ({lost} perdidos; pico visto na entrada 1: {peak} de 8388607, precisa passar de 60000)");
        }
        println!(
            "RESUMO lead {}{}: NADA VOLTOU ({lost}/{rounds} perdidos), erros +{de}, underruns +{du}",
            Ms(eff_us),
            if late { " tardio" } else { "" }
        );
        return;
    }
    res.sort_unstable();
    let ms = |us: u32| us as f32 / 1000.0;
    if !quiet {
        println!(
            "  escrita -> leitura: minimo {:.2} ms, mediana {:.2} ms, maximo {:.2} ms  ({} medidas, {} perdidas)",
            ms(res[0]),
            ms(res[res.len() / 2]),
            ms(res[res.len() - 1]),
            res.len(),
            lost
        );
    }
    println!(
        "RESUMO lead {}{}: mediana {:.2} min {:.2} max {:.2} jitter {:.2} ms, perdas {lost}/{rounds}, erros +{de}, underruns +{du}, pico {:.1}..{:.1} dBFS ({}..{}) ruido {:.1} dBFS ({}) limiar -42.9 dBFS (60000): margem {:.1} dB",
        Ms(eff_us),
        if late { " tardio" } else { "" },
        ms(res[res.len() / 2]),
        ms(res[0]),
        ms(res[res.len() - 1]),
        ms(res[res.len() - 1] - res[0]),
        dbfs(pk_min as u32),
        dbfs(pk_max as u32),
        pk_min,
        pk_max,
        dbfs(noise as u32),
        noise,
        dbfs(pk_min as u32) - dbfs(60_000)
    );
    if !quiet {
        info();
    }
}

/// Mostra microssegundos como milissegundos ("2.375").
struct Ms(u32);

impl core::fmt::Display for Ms {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{:03}", self.0 / 1000, self.0 % 1000)
    }
}

/// Resultado de uma rodada de loopback (sem imprimir nada), para quem monta o proprio relatorio (`rig lead`).
#[derive(Clone, Copy, Default)]
pub struct Measure {
    /// Adiantamento efetivo em us (ja arredondado a pacotes de 125 us e com o minimo do modo).
    pub eff_us: u32,
    pub late: bool,
    pub rounds: u32,
    pub lost: u32,
    /// Erros e underruns ocorridos DURANTE a rodada (diferenca).
    pub errors: u32,
    pub underruns: u32,
    /// Maior amostra vista na entrada 1 (diagnostico quando nada volta).
    pub peak: i32,
    /// Medidas validas (us); `med`/`min`/`max` so valem se `n > 0`.
    pub n: u32,
    pub med: u32,
    pub min: u32,
    pub max: u32,
    /// A captura nao existe (Quantum desligada ou sem alternativa de entrada): nada foi medido.
    pub no_input: bool,
    /// Maior intervalo entre voltas da thread de audio do kernel durante a rodada (us) e quantas voltas passaram de 20 ms:
    /// uma parada longa da thread (descalonada, sem CPU) esvazia a fila e perde cliques sem gerar erro.
    pub max_gap_us: u32,
    pub big_gaps: u32,
    /// Voltas da thread de audio acima de 5 ms durante a rodada.
    pub gaps5: u32,
    /// Pico (contagens de 24 bits, canal 0) do clique MAIS FRACO e do mais forte que voltaram, e o ruido de fundo (sem clique).
    pub pk_min: u32,
    pub pk_max: u32,
    pub noise: u32,
}

/// Mede `rounds` cliques (como `loopback`) e devolve os numeros. Liga e desliga o modo de baixa latencia sozinho.
/// `keep_rt`: o chamador ja esta (e continua) como thread rt durante toda a varredura; assim a reserva dos cores 2 e 3 nao oscila
/// entre os passos (processos de carga nao entram nos cores do audio entre um passo e outro).
pub fn loopback_measure(arg: u32, rounds: usize, keep_rt: bool) -> Measure {
    use crate::util::{tick_freq, ticks};
    let late = arg & LATE_FLAG != 0;
    let lead_us = arg & !LATE_FLAG;
    let eff_us = if lead_us == 0 { 0 } else { (lead_us / 125).clamp(if late { 1 } else { 8 }, 464) * 125 };
    let mut m = Measure { eff_us, late, ..Default::default() };
    let rounds = rounds.clamp(1, 64);
    m.rounds = rounds as u32;
    if !keep_rt {
        crate::rt(true);
    }
    let mut ibuf = [0u8; 2048];
    let (e0, u0) = {
        let t = audio_info(&mut ibuf);
        (num_after(t, "erros "), num_after(t, "underruns "))
    };
    audio_latency(arg);
    let f = tick_freq();
    let mut rd = [0i32; 2048];
    let mut click = [0i32; 96];
    for v in click.iter_mut() {
        *v = 6_000_000;
    }
    let mut res = [0u32; 64];
    let mut n_res = 0usize;
    m.pk_min = u32::MAX;
    'rounds: for _ in 0..rounds {
        sleep(200);
        while let Some(n) = crate::capture::read(&mut rd) {
            if n == 0 {
                break;
            }
        }
        let tn = ticks() + f / 100; // 10 ms de captura SEM clique: ruido de fundo
        while ticks() < tn {
            if let Some(n) = crate::capture::read(&mut rd) {
                for i in 0..n {
                    m.noise = m.noise.max(rd[2 * i].abs() as u32);
                }
            }
        }
        let t0 = ticks();
        if audio_write(&click) < 48 {
            m.lost += 1;
            continue;
        }
        let limit = t0 + f / 2;
        let mut found = false;
        let mut cp = 0i32;
        'wait: while ticks() < limit {
            match crate::capture::read(&mut rd) {
                Some(n) if n > 0 => {
                    for i in 0..n {
                        m.peak = m.peak.max(rd[2 * i].abs());
                        cp = cp.max(rd[2 * i].abs());
                        if rd[2 * i].abs() > 60_000 {
                            res[n_res] = ((ticks() - t0) * 1_000_000 / f) as u32;
                            n_res += 1;
                            found = true;
                            break 'wait;
                        }
                    }
                }
                Some(_) => core::hint::spin_loop(), // sem syscall: yield_now martelava a trava do escalonador
                None => {
                    m.no_input = true;
                    break 'rounds;
                }
            }
        }
        if found {
            let until = ticks() + f * 3 / 1000;
            while ticks() < until {
                if let Some(n) = crate::capture::read(&mut rd) {
                    for i in 0..n {
                        cp = cp.max(rd[2 * i].abs());
                    }
                }
            }
            m.pk_min = m.pk_min.min(cp as u32);
            m.pk_max = m.pk_max.max(cp as u32);
        } else {
            m.lost += 1;
        }
    }
    if m.pk_min == u32::MAX {
        m.pk_min = 0;
    }
    let (e1, u1) = {
        let t = audio_info(&mut ibuf);
        m.max_gap_us = num_after(t, "maior intervalo entre voltas ") as u32;
        m.big_gaps = num_after(t, "acima de 20 ms: ") as u32;
        m.gaps5 = num_after(t, "acima de 5 ms: ") as u32;
        (num_after(t, "erros "), num_after(t, "underruns "))
    };
    audio_latency(0);
    if !keep_rt {
        crate::rt(false);
    }
    m.errors = e1.saturating_sub(e0) as u32;
    m.underruns = u1.saturating_sub(u0) as u32;
    let res = &mut res[..n_res];
    if !res.is_empty() {
        res.sort_unstable();
        m.n = res.len() as u32;
        m.med = res[res.len() / 2];
        m.min = res[0];
        m.max = res[res.len() - 1];
    }
    m
}
