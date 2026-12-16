//! Microbenchmark do WFE ISOLADO (docs/PLANO_WFE_ISOLADO.md): produtor no nucleo 3 -> consumidor no nucleo 2, SEM USB, DSP, filas de audio, guarda,
//! G2, prazo periodico nem atomico no laco (exceto no braco C, que e justamente o teste do atomico). So mede; nao mexe em nada do audio.
//! Syscall AUDIO_SOAK: op 60 = inicia (arg empacotado, ver `inicia`), 61 = texto do resultado, 62 = estado (0 livre, 1 rodando, 2 pronto).
//!
//! Protocolo (o mesmo em todos os bracos): o produtor, em instantes absolutos, escreve o carimbo do evento k em `PUB_T[k-1]`, depois `SEQ = k` (stlr) e
//! (bracos A-C) `dsb ish; sev`. O consumidor trata `SEQ` como a FONTE DE VERDADE: le, compara com o ultimo visto, so entao dorme (`wfe`) e RELE ao acordar;
//! um SEV entre a checagem e o WFE fica pendente no registrador de evento e o WFE retorna na hora (nenhuma notificacao se perde). Braco E: o monitor
//! exclusivo armado por `ldaxr SEQ` antes do `wfe`; a escrita do produtor o limpa e gera o evento (sem SEV).
use crate::arch::{self, timer};
use crate::task;
use alloc::string::String;
use alloc::vec::Vec;
use core::arch::asm;
use core::cell::UnsafeCell;
use core::fmt::Write;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::*};

const MAXN: usize = 51_200;
pub const ARM_A: u32 = 0;
pub const ARM_B: u32 = 1;
pub const ARM_C: u32 = 2;
pub const ARM_D: u32 = 3;
pub const ARM_E: u32 = 4;

#[repr(align(128))]
struct L<T>(T);
/// Cada escritor tem a sua linha de cache (128 B): SEQ e do produtor; PRONTO/CFIM/PDONE de quem os sinaliza.
static SEQ: L<AtomicU64> = L(AtomicU64::new(0));
static PRONTO: L<AtomicU32> = L(AtomicU32::new(0));
static CFIM: L<AtomicU32> = L(AtomicU32::new(0));
static PDONE: L<AtomicU32> = L(AtomicU32::new(0));
/// Contadores dos bracos B (volatile, nao atomico) e C (fetch_add atomico): cada um na sua linha.
static CNT_B: L<UnsafeCell<u64>> = L(UnsafeCell::new(0));
static CNT_C: L<AtomicU64> = L(AtomicU64::new(0));
unsafe impl<T> Sync for L<T> {}

struct Arr<T>(UnsafeCell<[T; MAXN]>);
unsafe impl<T> Sync for Arr<T> {}
/// Carimbos por evento: do produtor (antes da escrita de SEQ; depois do SEV) e do consumidor (ao ver SEQ novo). Cada vetor tem UM escritor.
static PUB_T: Arr<u64> = Arr(UnsafeCell::new([0; MAXN]));
static SEV_T: Arr<u64> = Arr(UnsafeCell::new([0; MAXN]));
static RET_T: Arr<u64> = Arr(UnsafeCell::new([0; MAXN]));

// configuracao da rodada (escrita antes de criar as threads) e estado
static ESTADO: AtomicU32 = AtomicU32::new(0);
static CFG_ARM: AtomicU32 = AtomicU32::new(0);
static CFG_MEAS: AtomicU32 = AtomicU32::new(0);
static CFG_IRQ: AtomicU32 = AtomicU32::new(0);
static CFG_PMU: AtomicU32 = AtomicU32::new(0);
static CFG_NOSIG: AtomicU32 = AtomicU32::new(0);
static CFG_T_US: AtomicU64 = AtomicU64::new(0);
static CFG_N: AtomicU32 = AtomicU32::new(0);

/// Resultado do consumidor (escrito por ele ao fim; lido depois).
#[derive(Clone, Copy)]
struct Res {
    wfe: u64,
    com: u64,
    sem: u64,
    hist: [u64; 7],
    tsum: u64,
    tmax: u64,
    t_total: u64,
    cnt_ok: u64, // B ou C: o contador do proprio braco
    core_c: u32,
    core_p: u32,
    ctx: [u64; 5], // cntkctl, sctlr, currentel, midr, daif no laco
    pmu_ok: u32,
    pmu_cyc: u64,
    pmu_inst: u64,
    rescue: u32,
    p_nao_acordou: u32,
}
struct ResCell(UnsafeCell<Res>);
unsafe impl Sync for ResCell {}
const RES0: Res = Res { wfe: 0, com: 0, sem: 0, hist: [0; 7], tsum: 0, tmax: 0, t_total: 0, cnt_ok: 0, core_c: 99, core_p: 99, ctx: [0; 5], pmu_ok: 0, pmu_cyc: 0, pmu_inst: 0, rescue: 0, p_nao_acordou: 0 };
static RES: ResCell = ResCell(UnsafeCell::new(RES0));

#[inline(always)]
fn cnt() -> u64 {
    timer::counter()
}
#[inline(always)]
fn wfe() {
    // SEM `nomem`: o asm e barreira do compilador (o `SEQ.load` nao pode ser levantado para fora do laco)
    unsafe { asm!("wfe", options(nostack)) };
}

/// Braco A, medicao M0: WFE minimo, sem contador nenhum, sequencia exata no `asm!` (ldar; cmp; b.ne; wfe; b).
#[inline(never)]
unsafe fn espera_a(last: u64) -> u64 {
    let r: u64;
    unsafe { asm!("2: ldar {v}, [{p}]", "cmp {v}, {l}", "b.ne 3f", "wfe", "b 2b", "3:", v = out(reg) r, p = in(reg) SEQ.0.as_ptr(), l = in(reg) last, options(nostack)) };
    r
}
/// Braco D, M0: polling minimo (sem WFE).
#[inline(never)]
unsafe fn espera_d(last: u64) -> u64 {
    let r: u64;
    unsafe { asm!("2: ldar {v}, [{p}]", "cmp {v}, {l}", "b.eq 2b", v = out(reg) r, p = in(reg) SEQ.0.as_ptr(), l = in(reg) last, options(nostack)) };
    r
}
/// Braco E, M0: o monitor exclusivo e armado por `ldaxr` ANTES do WFE; a escrita do produtor o limpa e gera o evento (sem SEV). Ordem correta sem SEVL.
#[inline(never)]
unsafe fn espera_e(last: u64) -> u64 {
    let r: u64;
    unsafe { asm!("2: ldaxr {v}, [{p}]", "cmp {v}, {l}", "b.ne 3f", "wfe", "b 2b", "3: clrex", v = out(reg) r, p = in(reg) SEQ.0.as_ptr(), l = in(reg) last, options(nostack)) };
    r
}
/// Braco B, M0: A + contador local NAO atomico (ldr/add/str volatil, sem ldxr) depois de cada WFE.
#[inline(never)]
unsafe fn espera_b(last: u64) -> u64 {
    loop {
        let s = SEQ.0.load(Acquire);
        if s != last {
            return s;
        }
        wfe();
        unsafe {
            let p = CNT_B.0.get();
            core::ptr::write_volatile(p, core::ptr::read_volatile(p) + 1);
        }
    }
}
/// Braco C, M0: A + `fetch_add` ATOMICO (LL/SC: ldxr/add/stxr) depois de cada WFE.
#[inline(never)]
unsafe fn espera_c(last: u64) -> u64 {
    loop {
        let s = SEQ.0.load(Acquire);
        if s != last {
            return s;
        }
        wfe();
        CNT_C.0.fetch_add(1, Relaxed);
    }
}

struct St {
    wfe: u64,
    com: u64,
    sem: u64,
    hist: [u64; 7],
    tsum: u64,
    tmax: u64,
}
/// Medicao M1: o mesmo laco do braco, mais `cntpct` antes e depois de CADA wfe (tempo dentro do WFE em faixas), contagem de WFE e de acordadas com e
/// sem trabalho. `th` = limites das faixas em ticks (100 ns, 1 us, 10 us, 100 us, 1 ms, 10 ms).
#[inline(never)]
unsafe fn espera_m1<const ARM: u32>(last: u64, st: &mut St, th: &[u64; 6]) -> u64 {
    loop {
        let s = if ARM == ARM_E {
            let v: u64;
            unsafe { asm!("ldaxr {v}, [{p}]", v = out(reg) v, p = in(reg) SEQ.0.as_ptr(), options(nostack)) };
            v
        } else {
            SEQ.0.load(Acquire)
        };
        if s != last {
            if ARM == ARM_E {
                unsafe { asm!("clrex", options(nostack)) };
            }
            return s;
        }
        let a = cnt();
        wfe();
        let b = cnt();
        match ARM {
            ARM_B => unsafe {
                let p = CNT_B.0.get();
                core::ptr::write_volatile(p, core::ptr::read_volatile(p) + 1);
            },
            ARM_C => {
                CNT_C.0.fetch_add(1, Relaxed);
            }
            _ => {}
        }
        let d = b.wrapping_sub(a);
        st.wfe += 1;
        st.tsum += d;
        if d > st.tmax {
            st.tmax = d;
        }
        let mut i = 0;
        while i < 6 && d >= th[i] {
            i += 1;
        }
        st.hist[i] += 1;
        // com ou sem trabalho: se SEQ mudou, esta acordada tinha dado (para o E a releitura e o proprio laco)
        if SEQ.0.load(Relaxed) != last {
            st.com += 1;
        } else {
            st.sem += 1;
        }
    }
}

fn pmu_ler() -> Option<(u64, u64)> {
    unsafe {
        let (c, i): (u64, u64);
        asm!("mrs {c}, pmccntr_el0", "mrs {i}, pmevcntr0_el0", c = out(reg) c, i = out(reg) i, options(nomem, nostack));
        Some((c, i))
    }
}
fn pmu_liga() -> bool {
    unsafe {
        let dfr: u64;
        asm!("mrs {d}, id_aa64dfr0_el1", d = out(reg) dfr, options(nomem, nostack));
        let ver = (dfr >> 8) & 0xF;
        if ver == 0 || ver == 0xF {
            return false;
        }
        // PMCR_EL0.E (contadores) e .C (zera o de ciclos); evento 0x08 = INST_RETIRED no contador 0; liga o de ciclos (bit 31) e o 0
        let mut pmcr: u64;
        asm!("mrs {p}, pmcr_el0", p = out(reg) pmcr, options(nomem, nostack));
        pmcr |= 0b101; // E | C
        asm!("msr pmcr_el0, {p}", p = in(reg) pmcr, options(nomem, nostack));
        asm!("msr pmevtyper0_el0, {e}", e = in(reg) 0x08u64, options(nomem, nostack));
        asm!("msr pmcntenset_el0, {m}", m = in(reg) (1u64 << 31) | 1, options(nomem, nostack));
        asm!("isb", options(nomem, nostack));
    }
    true
}

fn ctx_ler() -> [u64; 5] {
    let (mut k, mut s, mut e, mut m, mut d): (u64, u64, u64, u64, u64);
    unsafe {
        k = 0;
        s = 0;
        e = 0;
        m = 0;
        d = 0;
        asm!("mrs {k}, cntkctl_el1", "mrs {s}, sctlr_el1", "mrs {e}, currentel", "mrs {m}, midr_el1", "mrs {d}, daif", k = inout(reg) k, s = inout(reg) s, e = inout(reg) e, m = inout(reg) m, d = inout(reg) d, options(nomem, nostack));
    }
    [k, s, e, m, d]
}

/// Prepara o nucleo de quem chama para a rodada: fixa no nucleo `core`, desliga o tick e (irq = 0) mascara as IRQ.
fn isola(core: usize, irq: bool) {
    task::kpin_core(core);
    if !irq {
        timer::tick_off();
        unsafe { asm!("msr daifset, #2", options(nomem, nostack)) };
    }
}
fn restaura(irq: bool) {
    if !irq {
        unsafe { asm!("msr daifclr, #2", options(nomem, nostack)) };
        timer::tick_on();
    }
}

extern "C" fn consumidor(_: usize) {
    let (arm, meas, irq, pmu) = (CFG_ARM.load(Relaxed), CFG_MEAS.load(Relaxed), CFG_IRQ.load(Relaxed) != 0, CFG_PMU.load(Relaxed) != 0);
    let n = CFG_N.load(Relaxed) as u64;
    isola(2, irq);
    let core = arch::core_id() as u32;
    let f = timer::frequency().max(1);
    let th = [f / 10_000_000, f / 1_000_000, f / 100_000, f / 10_000, f / 1_000, f / 100]; // 100 ns, 1 us, 10 us, 100 us, 1 ms, 10 ms
    let th = [th[0].max(1), th[1], th[2], th[3], th[4], th[5]];
    let mut st = St { wfe: 0, com: 0, sem: 0, hist: [0; 7], tsum: 0, tmax: 0 };
    let pmu_ok = pmu && pmu_liga();
    let ctx = ctx_ler();
    let (pc0, pi0) = if pmu_ok { pmu_ler().unwrap_or((0, 0)) } else { (0, 0) };
    CNT_C.0.store(0, Relaxed);
    unsafe { *CNT_B.0.get() = 0 };
    PRONTO.0.store(1, Release);
    let t_ini = cnt();
    let mut last = 0u64;
    loop {
        let s = unsafe {
            if meas == 0 {
                match arm {
                    ARM_A => espera_a(last),
                    ARM_B => espera_b(last),
                    ARM_C => espera_c(last),
                    ARM_D => espera_d(last),
                    _ => espera_e(last),
                }
            } else {
                match arm {
                    ARM_A => espera_m1::<ARM_A>(last, &mut st, &th),
                    ARM_B => espera_m1::<ARM_B>(last, &mut st, &th),
                    ARM_C => espera_m1::<ARM_C>(last, &mut st, &th),
                    ARM_E => espera_m1::<ARM_E>(last, &mut st, &th),
                    _ => espera_d(last),
                }
            }
        };
        let t = cnt();
        if s > n {
            break; // FIM (ou, no cenario sem sinalizacao, o unico SEV externo)
        }
        let i = (s - 1) as usize;
        if i < MAXN {
            unsafe { (*RET_T.0.get())[i] = t };
        }
        last = s;
    }
    let t_fim = cnt();
    let (pc1, pi1) = if pmu_ok { pmu_ler().unwrap_or((0, 0)) } else { (0, 0) };
    restaura(irq);
    unsafe {
        let r = &mut *RES.0.get();
        r.wfe = st.wfe;
        r.com = st.com;
        r.sem = st.sem;
        r.hist = st.hist;
        r.tsum = st.tsum;
        r.tmax = st.tmax;
        r.t_total = t_fim.wrapping_sub(t_ini);
        r.cnt_ok = match arm {
            ARM_B => core::ptr::read_volatile(CNT_B.0.get()),
            ARM_C => CNT_C.0.load(Relaxed),
            _ => 0,
        };
        r.core_c = core;
        r.ctx = ctx;
        r.pmu_ok = pmu_ok as u32;
        r.pmu_cyc = pc1.wrapping_sub(pc0);
        r.pmu_inst = pi1.wrapping_sub(pi0);
    }
    CFIM.0.store(1, Release);
    task::exit_kernel_thread(0);
}

extern "C" fn produtor(_: usize) {
    let (arm, irq) = (CFG_ARM.load(Relaxed), CFG_IRQ.load(Relaxed) != 0);
    let (n, t_us, nosig) = (CFG_N.load(Relaxed) as u64, CFG_T_US.load(Relaxed), CFG_NOSIG.load(Relaxed) != 0);
    isola(3, irq);
    let core = arch::core_id() as u32;
    let f = timer::frequency().max(1);
    let com_sev = arm <= ARM_C;
    // espera o consumidor estar no laco (+ ~2 ms) para o 1o evento nao chegar antes dele
    let t_lim = cnt() + f; // ate 1 s
    while PRONTO.0.load(Acquire) == 0 && cnt() < t_lim {
        core::hint::spin_loop();
    }
    let mut t = cnt() + 2 * f / 1000;
    if nosig {
        // sem sinalizacao: nada e publicado por `t_us` us; o encerramento e UM SEV externo no fim
        t += t_us * f / 1_000_000;
        while cnt() < t {
            core::hint::spin_loop();
        }
    } else {
        let step = (t_us * f / 1_000_000).max(1);
        for k in 1..=n {
            t += step;
            while cnt() < t {
                core::hint::spin_loop();
            }
            let tp = cnt();
            unsafe { (*PUB_T.0.get())[(k - 1) as usize] = tp };
            SEQ.0.store(k, Release); // stlr
            if com_sev {
                unsafe { asm!("dsb ish", "sev", options(nostack)) };
                let ts = cnt();
                unsafe { (*SEV_T.0.get())[(k - 1) as usize] = ts };
            }
        }
        // deixa o ultimo evento ser consumido antes do FIM
        let tf = cnt() + 2 * f / 1000;
        while cnt() < tf {
            core::hint::spin_loop();
        }
    }
    SEQ.0.store(n + 1, Release);
    unsafe { asm!("dsb ish", "sev", options(nostack)) };
    // resgate: se o consumidor nao confirmou em 50 ms, repete o SEV a cada 1 ms ate 1 s
    let ta = cnt() + 50 * f / 1000;
    while CFIM.0.load(Acquire) == 0 && cnt() < ta {
        core::hint::spin_loop();
    }
    let mut resg = 0u32;
    let tl = cnt() + f;
    while CFIM.0.load(Acquire) == 0 && cnt() < tl {
        unsafe { asm!("sev", options(nostack)) };
        resg += 1;
        let t1 = cnt() + f / 1000;
        while cnt() < t1 {
            core::hint::spin_loop();
        }
    }
    let nao = CFIM.0.load(Acquire) == 0;
    restaura(irq);
    unsafe {
        let r = &mut *RES.0.get();
        r.rescue = resg;
        r.p_nao_acordou = nao as u32;
        r.core_p = core;
    }
    PDONE.0.store(1, Release);
    task::exit_kernel_thread(0);
}

/// Inicia uma rodada sem bloquear. `arg`: bits 0-2 braco (0 A .. 4 E), bit 3 medicao (0 M0, 1 M1), bit 4 irq (1 = tick e IRQ como estao), bit 5 pmu,
/// bit 6 sem sinalizacao (n = segundos de espera), bits 8-31 intervalo em us (ate 16 s), bits 32-63 n (eventos; <= 51 200). Devolve 0 se iniciou.
pub fn inicia(arg: u64) -> u64 {
    if ESTADO.load(Acquire) == 1 {
        return 1;
    }
    let arm = (arg & 7) as u32;
    let nosig = (arg >> 6) & 1 != 0;
    let mut n = (arg >> 32) as u32;
    let t_us = (arg >> 8) & 0xFF_FFFF;
    if arm > ARM_E || (!nosig && (n == 0 || n as usize > MAXN || t_us == 0)) {
        return 2;
    }
    CFG_ARM.store(arm, Relaxed);
    CFG_MEAS.store(((arg >> 3) & 1) as u32, Relaxed);
    CFG_IRQ.store(((arg >> 4) & 1) as u32, Relaxed);
    CFG_PMU.store(((arg >> 5) & 1) as u32, Relaxed);
    CFG_NOSIG.store(nosig as u32, Relaxed);
    if nosig {
        CFG_T_US.store(n as u64 * 1_000_000, Relaxed);
        n = 0;
    } else {
        CFG_T_US.store(t_us, Relaxed);
    }
    CFG_N.store(n, Relaxed);
    unsafe {
        *RES.0.get() = RES0;
        (*PUB_T.0.get()).fill(0);
        (*SEV_T.0.get()).fill(0);
        (*RET_T.0.get()).fill(0);
    }
    SEQ.0.store(0, Release);
    PRONTO.0.store(0, Release);
    CFIM.0.store(0, Release);
    PDONE.0.store(0, Release);
    ESTADO.store(1, Release);
    if task::spawn_kernel("wfei-c", consumidor, 0).is_none() || task::spawn_kernel("wfei-p", produtor, 0).is_none() {
        ESTADO.store(0, Release);
        return 3;
    }
    0
}

/// 0 = livre, 1 = rodando, 2 = pronto (as duas threads terminaram).
pub fn estado() -> u32 {
    if ESTADO.load(Acquire) == 1 && CFIM.0.load(Acquire) != 0 && PDONE.0.load(Acquire) != 0 {
        ESTADO.store(2, Release);
    }
    ESTADO.load(Acquire)
}

fn pct(v: &[u64], per_mille: usize) -> u64 {
    if v.is_empty() {
        return 0;
    }
    v[(((v.len() * per_mille + 999) / 1000).max(1) - 1).min(v.len() - 1)]
}

pub fn texto() -> String {
    let mut s = String::new();
    if estado() != 2 {
        let _ = write!(s, "wfeiso: estado={}\n", estado());
        return s;
    }
    let f = timer::frequency().max(1);
    let ns = |t: u64| (t as u128 * 1_000_000_000 / f as u128) as u64;
    let nsi = |t: i64| (t as i128 * 1_000_000_000 / f as i128) as i64;
    let r = unsafe { *RES.0.get() };
    let (arm, meas, nosig) = (CFG_ARM.load(Relaxed), CFG_MEAS.load(Relaxed), CFG_NOSIG.load(Relaxed) != 0);
    let n = CFG_N.load(Relaxed) as usize;
    let t_us = CFG_T_US.load(Relaxed);
    let nm = ["A", "B", "C", "D", "E"][arm as usize];
    let _ = write!(s, "wfeiso braco={nm} medicao=M{meas} intervalo_us={} n={n} sem_sinal={} irq={} pmu={}\n", if nosig { 0 } else { t_us }, nosig as u32, CFG_IRQ.load(Relaxed), CFG_PMU.load(Relaxed));
    let _ = write!(s, "nucleos: consumidor={} produtor={} (esperado 2 e 3) | cntfrq={} Hz (resolucao {} ns)\n", r.core_c, r.core_p, f, 1_000_000_000 / f);
    let _ = write!(s, "contexto (nucleo 2): cntkctl_el1={:#x} (EVNTEN bit 2 = {}) sctlr_el1={:#x} (nTWE bit 18 = {}) currentel={} midr_el1={:#x} daif_no_laco={:#x}\n", r.ctx[0], (r.ctx[0] >> 2) & 1, r.ctx[1], (r.ctx[1] >> 18) & 1, (r.ctx[2] >> 2) & 3, r.ctx[3], r.ctx[4]);
    if !nosig && n > 0 {
        // publicacao -> consumo por evento; coalescidas = SEQ avancou mais de 1 entre duas leituras (evento sem RET_T)
        let (mut lat, mut sev): (Vec<u64>, Vec<i64>) = (Vec::new(), Vec::new());
        let (mut perd, mut coal) = (0u32, 0u32);
        let lim = t_us * f / 1_000_000 * 9 / 10;
        unsafe {
            for i in 0..n {
                let (p, rt, sv) = ((*PUB_T.0.get())[i], (*RET_T.0.get())[i], (*SEV_T.0.get())[i]);
                if rt == 0 || p == 0 {
                    coal += 1;
                    continue;
                }
                let l = rt.wrapping_sub(p);
                lat.push(l);
                if sv != 0 {
                    sev.push(rt as i64 - sv as i64);
                }
                if t_us >= 125 && l >= lim {
                    perd += 1;
                }
            }
        }
        lat.sort_unstable();
        sev.sort_unstable();
        let (ln, lmax) = (lat.len(), lat.last().copied().unwrap_or(0));
        let soma: u64 = lat.iter().sum();
        let _ = write!(s, "eventos: publicados={n} consumidos_um_a_um={ln} coalescidos={coal} perdas_de_notificacao(latencia>=90% do intervalo, so >=125 us)={perd} resgate_sev={} produtor_nao_acordou_consumidor={}\n", r.rescue, r.p_nao_acordou);
        let _ = write!(s, "publicacao_ate_consumo_ns: min {} p50 {} p99 {} p99,9 {} max {} media {} (N={ln})\n", ns(lat.first().copied().unwrap_or(0)), ns(pct(&lat, 500)), ns(pct(&lat, 990)), ns(pct(&lat, 999)), ns(lmax), if ln > 0 { ns(soma / ln as u64) } else { 0 });
        if !sev.is_empty() {
            let m = sev.len();
            let q = |p: usize| sev[(((m * p + 999) / 1000).max(1) - 1).min(m - 1)];
            let _ = write!(s, "sev_ate_retorno_ns (retorno - instante depois do SEV; negativo = acordou antes de o SEV terminar): min {} p50 {} p99 {} p99,9 {} max {} (N={m})\n", nsi(sev[0]), nsi(q(500)), nsi(q(990)), nsi(q(999)), nsi(sev[m - 1]));
        }
    } else {
        let _ = write!(s, "sem_sinalizacao: espera {} s; encerramento por 1 SEV externo; resgate_sev={} produtor_nao_acordou_consumidor={}\n", t_us / 1_000_000, r.rescue, r.p_nao_acordou);
    }
    let tot_ns = ns(r.t_total);
    let n_ev = if nosig { 1 } else { n.max(1) as u64 };
    if meas == 1 && arm != ARM_D {
        let _ = write!(s, "wfe: total={} por_s={} acordadas_com_trabalho={} sem_trabalho={}\n", r.wfe, if tot_ns > 0 { r.wfe as u128 * 1_000_000_000 / tot_ns as u128 } else { 0 }, r.com, r.sem);
        let _ = write!(s, "tempo_dentro_do_wfe_ns: soma {} max {} faixas(<100ns,<1us,<10us,<100us,<1ms,<10ms,>=10ms)={:?}\n", ns(r.tsum), ns(r.tmax), r.hist);
        let _ = write!(s, "tempo: total_us {} em_wfe_us {} ativo_us {} ativo_pct_x10 {}\n", tot_ns / 1000, ns(r.tsum) / 1000, tot_ns.saturating_sub(ns(r.tsum)) / 1000, if tot_ns > 0 { tot_ns.saturating_sub(ns(r.tsum)) as u128 * 1000 / tot_ns as u128 } else { 0 });
    } else {
        let _ = write!(s, "wfe: total_pelo_contador_do_braco={} (so B e C contam em M0) por_s={}; tempo_total_us {}\n", r.cnt_ok, if tot_ns > 0 { r.cnt_ok as u128 * 1_000_000_000 / tot_ns as u128 } else { 0 }, tot_ns / 1000);
    }
    let _ = write!(s, "wfe_por_evento_x100={} (eventos {n_ev})\n", if meas == 1 { r.wfe * 100 / n_ev } else { r.cnt_ok * 100 / n_ev });
    if r.pmu_ok != 0 {
        let _ = write!(s, "pmu (nucleo 2, rodada inteira): ciclos={} instrucoes_retiradas={} IPC_x1000={} instrucoes_por_s={}\n", r.pmu_cyc, r.pmu_inst, if r.pmu_cyc > 0 { r.pmu_inst as u128 * 1000 / r.pmu_cyc as u128 } else { 0 }, if tot_ns > 0 { r.pmu_inst as u128 * 1_000_000_000 / tot_ns as u128 } else { 0 });
    } else if CFG_PMU.load(Relaxed) != 0 {
        let _ = write!(s, "pmu: indisponivel (ID_AA64DFR0_EL1.PMUVer = 0)\n");
    }
    s
}
