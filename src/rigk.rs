//! KERNEL-RIG v0 (feature `rig_kernel`, docs/RIG_KERNEL.md): so o caminho de audio da interface USB e a medida de
//! ida e volta. Sem MIDI, sem DSP, sem rede, sem teclado/D6, sem processos de usuario.
//!
//! Uma thread de kernel mede sozinha, em ciclos, a latencia "escrita -> leitura" com um cabo da saida principal L para a
//! entrada 1 (como o `audio lat` do kernel normal) em varios adiantamentos (lead), nos dois modos de fila (atual e
//! tardio), e imprime na tela uma linha por passo e a tabela final. A regua e a mesma da varredura `lead*.sh`.
//!
//! Como se divide o total (docs/AUDIO.md §7): software = o lead que escolhemos; USB + hardware = total - lead. Esta
//! divisao NAO separa USB de hardware (so estimativas: USB ~0,4 ms, hardware ~1,0 ms); o que se mede e o total.

use crate::arch::timer;
use crate::drivers::usb_audio as ua;
use crate::task;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::Ordering::Relaxed;

/// Passos da varredura: (lead em us, modo tardio?). Modo atual em volta do piso conhecido; tardio ate 250 us.
const STEPS: [(u32, bool); 13] = [
    (3000, false),
    (2500, false),
    (2400, false),
    (2300, false),
    (2500, true),
    (2000, true),
    (1750, true),
    (1500, true),
    (1250, true),
    (1000, true),
    (750, true),
    (500, true),
    (250, true),
];

const ROUNDS: usize = 20;
/// Acima disto (de 8388607) o clique "voltou" (-43 dBFS), igual ao `audio lat`.
const THRESHOLD: i32 = 60_000;

fn ms(us: u32) -> String {
    alloc::format!("{}.{:03}", us / 1000, us % 1000)
}

/// Resultado de um passo da varredura.
struct Step {
    line: String,
    late: bool,
    eff_us: u32,
    med_us: u32,
    /// Sem perdas, erros nem underruns (o criterio de aceite sem o jitter, que vai na linha).
    stable: bool,
}

/// Mede um passo e devolve a linha de resultado.
fn step(lead_us: u32, late: bool) -> Step {
    let arg = lead_us | if late { ua::LATE_FLAG } else { 0 };
    let (e0, u0) = (ua::ERRORS.load(Relaxed), ua::UNDERRUN.load(Relaxed));
    ua::set_latency(arg);
    task::ksleep(300); // a fila antiga (58 ms no modo normal) escoa
    let mut click = [0i32; 96];
    for v in click.iter_mut() {
        *v = 6_000_000;
    }
    let mut rd = [0i32; 512];
    let mut res: Vec<u32> = Vec::new();
    let mut lost = 0u32;
    for _ in 0..ROUNDS {
        task::ksleep(150);
        while ua::cap_read(&mut rd) > 0 {}
        let t0 = timer::uptime_us();
        if ua::pcm_write(&click) < 48 {
            lost += 1;
            continue;
        }
        let mut found = false;
        while timer::uptime_us() - t0 < 500_000 && !found {
            let n = ua::cap_read(&mut rd);
            for i in 0..n {
                if rd[2 * i].abs() > THRESHOLD {
                    res.push((timer::uptime_us() - t0) as u32);
                    found = true;
                    break;
                }
            }
            if n == 0 {
                task::kyield();
            }
        }
        if !found {
            lost += 1;
        }
    }
    ua::set_latency(0);
    let (de, du) = (ua::ERRORS.load(Relaxed).saturating_sub(e0), ua::UNDERRUN.load(Relaxed).saturating_sub(u0));
    let tag = if late { "tardio" } else { "atual " };
    let eff = if late { ua::lead_packets_for(lead_us, true) } else { ua::lead_packets_for(lead_us, false) } * 125;
    if res.is_empty() {
        return Step { line: alloc::format!("lead {} {tag}: NADA VOLTOU ({lost}/{ROUNDS} perdidos) erros +{de} underruns +{du}", ms(eff)), late, eff_us: eff, med_us: 0, stable: false };
    }
    res.sort_unstable();
    let med = res[res.len() / 2];
    let (min, max) = (res[0], res[res.len() - 1]);
    // Divisao do total: software (o lead) x [USB + hardware] (o resto). USB e hardware nao sao separaveis aqui.
    let line = alloc::format!(
        "lead {} {tag}: total {} (min {} max {}) jitter {} | soft {} + usb/hw {} | perdas {lost}/{ROUNDS} erros +{de} underruns +{du}",
        ms(eff),
        ms(med),
        ms(min),
        ms(max),
        ms(max - min),
        ms(eff),
        ms(med.saturating_sub(eff))
    );
    Step { line, late, eff_us: eff, med_us: med, stable: lost == 0 && de == 0 && du == 0 }
}

/// Grava o resultado do ciclo em /dados/testes/rig/kernel-rig.txt (para colher no Windows com testes-colher.ps1).
/// So entre ciclos: escrever no cartao durante a medida mexeria no jitter.
fn save(history: &[String]) {
    if !crate::fs::dados_montado() {
        crate::println!("[rig-kernel] /dados nao montado: resultado so na tela");
        return;
    }
    let _ = crate::fs::mkdir("/dados/testes");
    let _ = crate::fs::mkdir("/dados/testes/rig");
    let mut text = String::new();
    for h in history.iter().rev() {
        text.push_str(h);
    }
    match crate::fs::write_file("/dados/testes/rig/kernel-rig.txt", text.as_bytes()) {
        Ok(()) => crate::println!("[rig-kernel] resultado gravado em /dados/testes/rig/kernel-rig.txt ({} bytes)", text.len()),
        Err(e) => crate::println!("[rig-kernel] nao gravei o resultado em /dados: {e}"),
    }
}

/// Primeira linha de /pacote.txt (numero e commit do pacote gravado), ou "?".
fn pacote() -> String {
    match crate::fs::read_file("/pacote.txt") {
        Ok(d) => String::from_utf8_lossy(&d).lines().next().unwrap_or("?").trim().into(),
        Err(_) => String::from("?"),
    }
}

extern "C" fn bench_thread(_: usize) {
    let mut cycle = 0u32;
    let mut history: Vec<String> = Vec::new();
    loop {
        // Espera a interface de audio (saida e entrada) ficar ativa.
        let mut waited = 0;
        while ua::ACTIVE.load(Relaxed) == 0 || !ua::cap_active() {
            if waited % 5 == 0 {
                crate::println!("[rig-kernel] esperando a interface de audio USB (saida e entrada) ...");
            }
            waited += 1;
            task::ksleep(1000);
        }
        cycle += 1;
        crate::println!();
        crate::println!("[rig-kernel] v0 ciclo {cycle}: cabo Main 1 -> entrada 1, ganho no minimo. Varredura do lead:");
        let mut steps: Vec<Step> = Vec::new();
        for (lead, late) in STEPS {
            let s = step(lead, late);
            crate::println!("  {}", s.line);
            steps.push(s);
        }
        // Menor lead que passou (sem perdas, erros nem underruns) em cada modo.
        let best = |late: bool| steps.iter().filter(|s| s.late == late && s.stable).min_by_key(|s| s.eff_us);
        let fmt = |b: Option<&Step>| match b {
            Some(s) => alloc::format!("lead {} ms (total {} ms)", ms(s.eff_us), ms(s.med_us)),
            None => String::from("nenhum passou"),
        };
        let summary = alloc::format!("MENOR LEAD ESTAVEL: atual {} | tardio {}", fmt(best(false)), fmt(best(true)));
        crate::println!("[rig-kernel] {summary}");
        // Historico dos ciclos (os mais novos primeiro no arquivo): cabecalho + passos + resumo.
        let secs = timer::uptime_us() / 1_000_000;
        let mut block = alloc::format!("KERNEL-RIG v0 ciclo {cycle} (uptime {secs} s; pacote: {})
", pacote());
        for s in &steps {
            block.push_str(&s.line);
            block.push('\n');
        }
        block.push_str(&summary);
        block.push_str("
(soft = lead escolhido; usb/hw = total - lead; usb ~0.4 e hw ~1.0 ms sao ESTIMATIVAS)

");
        history.push(block);
        if history.len() > 8 {
            history.remove(0);
        }
        save(&history);
        crate::println!("[rig-kernel] fim do ciclo {cycle}. soft = lead escolhido; usb/hw = total - lead (usb ~0.4 e hw ~1.0 ms sao ESTIMATIVAS).");
        task::ksleep(15_000);
    }
}

/// Teste no QEMU (feature `rigk_fake`): um "aparelho" falso fecha o laco saida -> entrada com 3 pacotes de atraso, para
/// validar a logica da varredura sem a Quantum. NAO mede nada real.
#[cfg(feature = "rigk_fake")]
extern "C" fn fake_device(_: usize) {
    ua::ACTIVE.store(1, Relaxed);
    ua::CAP_ACTIVE.store(1, Relaxed);
    let mut delay: [[i32; 12]; 3] = [[0; 12]; 3];
    let mut k = 0usize;
    let mut next = timer::uptime_us();
    loop {
        if timer::uptime_us() >= next {
            next += 125;
            let mut now = [0i32; 12];
            ua::pcm_take(&mut now);
            let out = delay[k % 3];
            delay[k % 3] = now;
            k += 1;
            for f in 0..6 {
                ua::cap_push(out[2 * f], out[2 * f + 1]);
            }
        } else {
            task::kyield();
        }
    }
}

/// Liga a thread de audio do kernel e a de medida. Chamado no boot do kernel-rig (no lugar do poll de USB/menu).
pub fn start() {
    #[cfg(not(feature = "rigk_fake"))]
    task::spawn_kernel("audio", crate::drivers::usb::audio_thread, 0);
    #[cfg(feature = "rigk_fake")]
    task::spawn_kernel("fake", fake_device, 0);
    task::spawn_kernel("rig-bench", bench_thread, 0);
}
