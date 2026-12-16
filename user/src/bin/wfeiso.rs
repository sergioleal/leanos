//! wfeiso: microbenchmark do WFE ISOLADO (docs/PLANO_WFE_ISOLADO.md). Produtor no nucleo 3, consumidor no nucleo 2, sem USB/DSP/filas.
//!   wfeiso pre                                   preflight do ambiente (AMBIENTE PRONTO / AMBIENTE NAO PRONTO)
//!   wfeiso run <A-E> <0|1> <intervalo_us> <n> [irq] [pmu]    uma rodada com sinalizacao (0 = M0 mecanismo, 1 = M1 instrumentada)
//!   wfeiso nosig <A-E> <0|1> <segundos> [irq] [pmu]          sem sinalizacao: espera N s, encerra com 1 SEV externo
//! `out=ARQUIVO` em qualquer posicao: grava o texto no arquivo (o shell so redireciona comandos internos) e nao imprime (tela minima).
//! Imprime o texto do resultado (o kernel monta). Nao mexe em audio, USB nem no rig.
#![no_std]
#![no_main]

use ulib::{audio_soak_text, audio_soak_val, println, sleep};

ulib::entry!(main);

fn braco(s: &str) -> Option<u64> {
    match s {
        "A" | "a" => Some(0),
        "B" | "b" => Some(1),
        "C" | "c" => Some(2),
        "D" | "d" => Some(3),
        "E" | "e" => Some(4),
        _ => None,
    }
}

/// Inicia a rodada, espera acabar (ate `max_s`) e devolve o texto.
fn roda(arg: u64, max_s: u64, buf: &mut [u8]) -> Option<&str> {
    if audio_soak_val(60, arg) != 0 {
        println!("wfeiso: o kernel recusou iniciar (outra rodada em andamento ou argumento invalido)");
        return None;
    }
    let mut t = 0;
    while audio_soak_val(62, 0) != 2 {
        if t >= max_s * 10 {
            println!("wfeiso: a rodada nao terminou em {max_s} s (travada?)");
            return None;
        }
        sleep(100);
        t += 1;
    }
    Some(audio_soak_text(61, buf))
}

fn num(s: Option<&str>, pad: u64) -> u64 {
    s.and_then(|x| x.parse().ok()).unwrap_or(pad)
}

/// Texto do resultado: no arquivo `out=` se houver (tela minima), senao na tela.
fn saida(out: Option<&str>, t: &str) {
    match out {
        Some(p) => {
            if !ulib::fs::write(p, t.as_bytes()) {
                println!("wfeiso: nao consegui gravar {p}");
            }
        }
        None => println!("{t}"),
    }
}

fn main() {
    let a0 = ulib::args();
    let out = a0.split_whitespace().find_map(|x| x.strip_prefix("out="));
    let mut w = a0.split_whitespace().filter(|x| !x.starts_with("out="));
    let mut buf = [0u8; 4096];
    match w.next() {
        Some("pre") => {
            // 100 eventos de 1 ms, braco A, M0: tem de dar 100/100, sem perda, nos nucleos 2 e 3, em EL1
            let arg = 0 | (1000u64 << 8) | (100u64 << 32);
            let Some(t) = roda(arg, 10, &mut buf) else {
                println!("AMBIENTE NAO PRONTO: a rodada de teste nao rodou. FACA: reinicie o Pi e tente de novo");
                return;
            };
            let ok_n = t.contains("consumidos_um_a_um=100 ");
            let ok_p = t.contains("perdas_de_notificacao(latencia>=90% do intervalo, so >=125 us)=0 ");
            let ok_c = t.contains("consumidor=2 produtor=3");
            let ok_r = t.contains("produtor_nao_acordou_consumidor=0");
            if ok_n && ok_p && ok_c && ok_r {
                println!("AMBIENTE PRONTO (100/100 eventos, nucleos 2 e 3, sem resgate)");
                saida(out, "AMBIENTE PRONTO (100/100 eventos, nucleos 2 e 3, sem resgate)");
            } else {
                println!("AMBIENTE NAO PRONTO: eventos 100/100 {ok_n}, sem perda {ok_p}, nucleos 2/3 {ok_c}, sem resgate {ok_r}. FACA: reinicie o Pi sem rig nem audio ativos e tente de novo");
                saida(out, t);
            }
        }
        Some("run") | Some("nosig") => {
            let nosig = a0.trim_start().starts_with("nosig");
            let Some(arm) = w.next().and_then(braco) else {
                println!("wfeiso: braco A..E");
                return;
            };
            let meas = num(w.next(), 0).min(1);
            let x = num(w.next(), if nosig { 10 } else { 125 });
            let (n, rest): (u64, [Option<&str>; 2]) = if nosig { (x, [w.next(), w.next()]) } else { (num(w.next(), 1000), [w.next(), w.next()]) };
            let irq = num(rest[0], 0).min(1);
            let pmu = num(rest[1], 0).min(1);
            let arg = arm | (meas << 3) | (irq << 4) | (pmu << 5) | ((nosig as u64) << 6) | if nosig { n << 32 } else { (x << 8) | (n << 32) };
            let max_s = if nosig { n + 10 } else { (x * n / 1_000_000) + 15 };
            if let Some(t) = roda(arg, max_s, &mut buf) {
                saida(out, t);
            }
        }
        _ => println!("uso: wfeiso pre | run <A-E> <0|1> <intervalo_us> <n> [irq] [pmu] | nosig <A-E> <0|1> <segundos> [irq] [pmu]"),
    }
}
