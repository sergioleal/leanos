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
                core::hint::spin_loop(); // sem entrar no escalonador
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


const RATES_GO: &str = "/dados/testes/rig/taxas.go";
const RATES_OUT: &str = "/dados/testes/rig/taxas.txt";
const RATES_CFG: &str = "/dados/testes/rig/audio.cfg";
/// Passos por taxa (bloco = 1 microframe, SEM FOLGAS, docs/RIG.md 13.9): so o modo tardio, guarda 1,0 / 0,5 / 0,25 / 0,125 ms.
const RATE_STEPS: [(u32, bool); 4] = [(1000, true), (500, true), (250, true), (125, true)];
/// Segundos de medida da passagem inline por guarda (clique a cada 200 ms; os 3 primeiros sao aquecimento).
const INLINE_SECS: u64 = 5;

fn pct(v: &[u32], p: f64) -> u32 {
    if v.is_empty() {
        return 0;
    }
    let x = v.len() as f64 * p;
    let r0 = x as usize;
    let rank = (if (r0 as f64) < x { r0 + 1 } else { r0 }).clamp(1, v.len());
    v[rank - 1]
}

/// S1 na thread de audio: PASSAGEM INLINE (cadeia vazia, bloco = 1 pacote, sem app/PRIME/syscall), clique do motor de medida.
/// T1 = clique escrito -> 1o retorno (direto); T2 = 1o retorno -> 2o retorno (pela passagem); acrescimo = T2 - T1.
fn step_inline(lead_us: u32) -> (String, bool) {
    use crate::drivers::audio_soak as soak;
    let (e0, u0) = (ua::ERRORS.load(Relaxed), ua::UNDERRUN.load(Relaxed));
    ua::set_latency(lead_us | ua::LATE_FLAG);
    task::ksleep(300);
    soak::set_malha_modo(2);
    soak::start(200);
    task::ksleep(INLINE_SECS * 1000);
    soak::stop();
    task::ksleep(100);
    let pares = soak::pairs_text();
    soak::set_malha_modo(0);
    ua::set_latency(0);
    let (de, du) = (ua::ERRORS.load(Relaxed).saturating_sub(e0), ua::UNDERRUN.load(Relaxed).saturating_sub(u0));
    let (mut t1, mut t2, mut acr) = (Vec::new(), Vec::new(), Vec::new());
    let (mut sem_d, mut sem_c) = (0u32, 0u32);
    for par in pares.split(';').filter(|p| !p.is_empty()) {
        let mut it = par.split(',');
        let a: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let b: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        if a == 0 {
            sem_d += 1;
            continue;
        }
        t1.push(a);
        if b == 0 {
            sem_c += 1;
            continue;
        }
        t2.push(b);
        acr.push(b.saturating_sub(a));
    }
    t1.sort_unstable();
    t2.sort_unstable();
    acr.sort_unstable();
    let eff = ua::lead_packets_for(lead_us, true) * 125;
    let ok = sem_d == 0 && sem_c == 0 && de == 0 && du == 0 && t2.len() >= 5;
    let st = |v: &[u32]| if v.is_empty() { String::from("N/A") } else { alloc::format!("min {} p50 {} p95 {} p99 {} max {} jitter {}", v[0], pct(v, 0.5), pct(v, 0.95), pct(v, 0.99), v[v.len() - 1], v[v.len() - 1] - v[0]) };
    let line = alloc::format!(
        "S1 inline lead {} tardio: cliques {} (sem retorno direto {sem_d}, pela passagem {sem_c}); direto (us) {}; pela passagem (us) {}; acrescimo (us) {}; erros +{de} underruns +{du} => {}",
        ms(eff),
        t1.len() + sem_d as usize,
        st(&t1),
        st(&t2),
        st(&acr),
        if ok { "ESTAVEL" } else { "INSTAVEL" }
    );
    (line, ok)
}

/// Mede a taxa em uso, anota em taxas.txt e prepara a proxima (arquivo de estado + audio.cfg) ou termina.
/// Roda quando existe `taxas.go` (criado por `rig taxas` no kernel normal). So reinicia se conseguiu gravar o estado.
fn rates_run(pend: Vec<u32>) {
    let rate = ua::RATE.load(Relaxed);
    let spp = rate.div_ceil(8000);
    let want = pend.first().copied().unwrap_or(rate);
    crate::println!("[rig-kernel] TAXAS: medindo {rate} Hz ({spp} amostras por pacote de 125 us); pendentes {:?}", pend);
    let mut block = alloc::format!("TAXA {rate} Hz ({spp} amostras por pacote de 125 us){}", if want != rate { alloc::format!(" [FALLBACK: pedida {want} Hz, o aparelho ficou em {rate}]") } else { String::new() });
    block.push('\n');
    let mut best: Option<Step> = None;
    block.push_str(&alloc::format!("taxas aceitas pelo clock: {}\n", ua::rates_text()));
    // diagnostico da abertura (docs/BACKLOG_CANAIS.md 6): 2 s de fluxo parado (sem clique), faixas zeradas antes
    let _ = ua::diag_text();
    task::ksleep(2000);
    let d = ua::diag_text();
    crate::println!("  DIAG abertura: {d}");
    block.push_str(&alloc::format!("DIAG abertura (2 s sem clique): {d}\n"));
    block.push_str("S0 = round trip direto do kernel (clique escrito pela thread de medida -> 1o retorno):\n");
    for (lead, late) in RATE_STEPS {
        let _ = ua::diag_text();
        let s = step(lead, late);
        crate::println!("  S0 {}", s.line);
        block.push_str("S0 ");
        block.push_str(&s.line);
        block.push('\n');
        block.push_str(&alloc::format!("DIAG S0 lead {}: {}\n", ms(lead), ua::diag_text()));
        if s.stable && s.late && best.as_ref().map_or(true, |b| s.eff_us < b.eff_us) {
            best = Some(s);
        }
    }
    block.push_str(&alloc::format!("S1 = cadeia vazia INLINE na thread de audio, bloco = 1 pacote ({spp} amostras), sem folgas:\n"));
    for (lead, _) in RATE_STEPS {
        let _ = ua::diag_text();
        let (l, _) = step_inline(lead);
        crate::println!("  {l}");
        block.push_str(&l);
        block.push('\n');
        block.push_str(&alloc::format!("DIAG S1 lead {}: {}\n", ms(lead), ua::diag_text()));
    }
    let summ = match &best {
        Some(b) => alloc::format!("lead minimo estavel (tardio) entre os testados: {} ms, total {} ms", ms(b.eff_us), ms(b.med_us)),
        None => String::from("nenhum lead tardio testado passou (perdas/erros/underruns)"),
    };
    block.push_str(&summ);
    block.push_str("\nsoft = lead escolhido; usb/hw = total - lead (estimativas: usb ~0.4, hw ~1.0 ms a 48 kHz; em outras taxas nao medido)\n\n");
    crate::println!("[rig-kernel] {summ}");
    let _ = crate::fs::mkdir("/dados/testes");
    let _ = crate::fs::mkdir("/dados/testes/rig");
    let mut all = crate::fs::read_file(RATES_OUT).map(|d| String::from_utf8_lossy(&d).into_owned()).unwrap_or_default();
    all.push_str(&block);
    let wrote = crate::fs::write_file(RATES_OUT, all.as_bytes()).is_ok();
    let rest: Vec<u32> = pend.iter().copied().skip(1).collect();
    if !wrote {
        crate::println!("[rig-kernel] nao consegui gravar {RATES_OUT}: nao reinicio (evita laco); resultado so na tela");
        return;
    }
    if let Some(&next) = rest.first() {
        let ok = crate::fs::write_file(RATES_GO, ua::fmt_pending(&rest).as_bytes()).is_ok()
            && crate::fs::write_file(RATES_CFG, alloc::format!("rate={next}\n").as_bytes()).is_ok();
        if !ok {
            crate::println!("[rig-kernel] nao consegui gravar o estado das taxas: nao reinicio");
            return;
        }
        crate::println!("[rig-kernel] proxima taxa: {next} Hz. Reiniciando em 5 s ...");
        task::ksleep(5000);
        crate::board::reboot();
    }
    // acabou: volta ao padrao (48 kHz) e limpa o estado
    let _ = crate::fs::remove(RATES_CFG);
    let _ = crate::fs::remove(RATES_GO);
    crate::println!("[rig-kernel] TAXAS: fim. Resultado em {RATES_OUT} (colher com testes-colher.ps1). audio.cfg removido: o proximo boot volta a 48 kHz.");
    // Fim do plano: NAO entra nos ciclos v0 (no #0167 eles seguiram na ultima taxa e pareciam laco). Fica parado mostrando o fim.
    loop {
        crate::println!("[rig-kernel] TAXAS: FIM (todas as taxas do plano medidas). Pode desligar, colher e voltar o config-normal.txt.");
        task::ksleep(10_000);
    }
}

extern "C" fn bench_thread(_: usize) {
    let mut rates_done = false;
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
        // Modo taxas: `rig taxas` (kernel normal) deixou /dados/testes/rig/taxas.go com as taxas pendentes.
        if !rates_done {
            rates_done = true;
            if let Ok(d) = crate::fs::read_file(RATES_GO) {
                let pend = ua::parse_pending(&String::from_utf8_lossy(&d));
                if !pend.is_empty() {
                    rates_run(pend);
                }
            }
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
/// validar a logica da varredura sem a Quantum. NAO mede nada real. Roda DENTRO da thread de audio (`Fake::tick`), como o
/// hardware real seria servido por ela (duas threads fixadas no mesmo core nunca rodariam juntas).
#[cfg(feature = "rigk_fake")]
pub struct Fake {
    delay: [[i32; 12]; 3],
    k: usize,
    next: u64,
}

#[cfg(feature = "rigk_fake")]
impl Fake {
    pub fn new() -> Self {
        ua::ACTIVE.store(1, Relaxed);
        ua::CAP_ACTIVE.store(1, Relaxed);
        Fake { delay: [[0; 12]; 3], k: 0, next: timer::uptime_us() }
    }

    pub fn tick(&mut self) {
        if timer::uptime_us() >= self.next {
            self.next += 125;
            // traco T0-T10 (etapa 5 do P2), so no QEMU: o pacote k-1 "concluiu", o k recebe 6 quadros e 6 quadros "chegam" (MFINDEX = k)
            let mf = (self.k & 0x3FFF) as u32;
            crate::drivers::traco::rec(2, mf, 0, self.k as u64, self.k as u64 + 1);
            let mut now = [0i32; 12];
            ua::pcm_take(&mut now);
            crate::drivers::traco::rec(3, mf, 6 | 1 << 16, ua::PCM_OUT_TOT.load(Relaxed), self.k as u64);
            let out = self.delay[self.k % 3];
            self.delay[self.k % 3] = now;
            self.k += 1;
            ua::esp_pub_inicio();
            for f in 0..6 {
                ua::cap_push(out[2 * f], out[2 * f + 1]);
            }
            ua::esp_pub_fim();
            ua::CAP_LAST_PUSH.store(timer::counter(), Relaxed);
            if ua::SYNC_MODE.load(Relaxed) != 0 {
                ua::sync_pronto_in(); // QEMU: a captura "valida" do aparelho falso (o on_cap real nao roda aqui)
            }
            crate::drivers::traco::rec(1, mf, 6, ua::cap_wr_pos() as u64, 0);
        }
    }
}

/// So o aparelho falso (kernel normal com `rigk_fake`, QEMU): apps de audio rodam sem a Quantum.
#[cfg(feature = "rigk_fake")]
pub fn start_fake_only() {
    task::spawn_kernel("audio", crate::drivers::usb::audio_thread, 0);
}

/// Liga a thread de audio do kernel e a de medida. Chamado no boot do kernel-rig (no lugar do poll de USB/menu).
pub fn start() {
    task::spawn_kernel("audio", crate::drivers::usb::audio_thread, 0); // com `rigk_fake` o aparelho falso roda dentro dela
    task::spawn_kernel("rig-bench", bench_thread, 0);
}
