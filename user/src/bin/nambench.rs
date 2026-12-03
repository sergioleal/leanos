//! nambench: mede o custo de CPU dos modelos NAM A2 neste hardware (R2.7a).
//!
//! Uso: `nambench [modelo.nbn ...]`   (padrao: /mesa.nbn e /jcm800.nbn do cartao)
//! Se nenhum arquivo for achado, usa um modelo SINTETICO com a mesma forma de um A2
//! (23 camadas, Lite 3 canais e Full 8 canais, pesos pseudo-aleatorios): o custo de CPU
//! e o mesmo, so o som nao existe. Serve para testar no QEMU.
//!
//! Para cada submodelo e tamanho de bloco mede o tempo de cada chamada com o contador
//! do sistema (CNTPCT_EL0) e mostra mediana, p99 e pior caso, em microssegundos e em %
//! do orcamento do bloco (N amostras / taxa de amostragem).
//!
//! Compilado hardfloat (aarch64-unknown-none). Veja user/Cargo.toml.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::arch::asm;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicUsize, Ordering};
use nam::format::{Layer, Model, SubSpec};
use nam::fx::{Band, BandKind, Eq, Gate};
use lops::host::{Instance, Module};
use nam::{Chain, Convolver, Ir, LongConvolver, Nam};
use ulib::app::{self, App};
use ulib::{args, print, println, read_file};

ulib::entry!(main);

/// Marca "tempo real" (reserva dos cores 2 e 3 para o audio) nos filhos: token `rt=1`.
static RT: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

// ---- alocador simples: um bloco fixo no .bss, sem liberar nada --------------------------

const HEAP_SIZE: usize = 56 << 20;

#[repr(align(64))]
struct Heap(UnsafeCell<[u8; HEAP_SIZE]>);
unsafe impl Sync for Heap {}
static HEAP: Heap = Heap(UnsafeCell::new([0; HEAP_SIZE]));
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Bump;
unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let mut cur = NEXT.load(Ordering::Relaxed);
        loop {
            let start = (cur + l.align() - 1) & !(l.align() - 1);
            let end = start + l.size();
            if end > HEAP_SIZE {
                return core::ptr::null_mut();
            }
            match NEXT.compare_exchange(cur, end, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return unsafe { (HEAP.0.get() as *mut u8).add(start) },
                Err(c) => cur = c,
            }
        }
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}
#[global_allocator]
static ALLOC: Bump = Bump;

// ---- contador ---------------------------------------------------------------------------

fn ticks() -> u64 {
    let t: u64;
    unsafe { asm!("isb", "mrs {}, cntpct_el0", out(reg) t, options(nomem, nostack)) };
    t
}

fn freq() -> u64 {
    let f: u64;
    unsafe { asm!("mrs {}, cntfrq_el0", out(reg) f, options(nomem, nostack)) };
    f
}

// ---- modelo sintetico -------------------------------------------------------------------

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

fn synthetic_sub(ch: usize, max_value: f32, seed: u64) -> SubSpec {
    // Mesmo desenho dos A2 baixados: 23 camadas, kernel 6 (15 em duas), dilatacoes ate 239.
    let ks = [6usize, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 15, 15, 6, 6, 6, 6, 6, 6, 6];
    let ds = [1usize, 3, 7, 17, 41, 101, 239, 1, 3, 7, 17, 41, 101, 239, 1, 13, 1, 3, 7, 17, 41, 101, 239];
    let mut s = SubSpec {
        max_value,
        channels: ch,
        bottleneck: ch,
        layers: ks.iter().zip(&ds).map(|(&kernel, &dilation)| Layer { kernel, dilation }).collect(),
        head_kernel: 16,
        head_bias: true,
        negative_slope: 0.01,
        weights: Vec::new(),
    };
    let mut r = Lcg(seed);
    let n = s.expected_weights();
    s.weights = (0..n).map(|_| 0.1 * r.next()).collect();
    *s.weights.last_mut().unwrap() = 0.01;
    s
}

fn synthetic_model() -> Model {
    Model {
        sample_rate: 48000,
        loudness: f32::NAN,
        input_level_dbu: f32::NAN,
        output_level_dbu: f32::NAN,
        subs: vec![synthetic_sub(3, 0.5, 1), synthetic_sub(8, 1.0, 2)],
    }
}

// ---- medicao ----------------------------------------------------------------------------

const RUNS_DEFAULT: usize = 1000;

fn test_input(n: usize) -> Vec<f32> {
    (0..n).map(|i| 0.4 * (((i * 7) % 64) as f32 / 32.0 - 1.0)).collect() // dente de serra (core nao tem sin)
}

/// Mede `runs` chamadas de `process` em blocos de `block` amostras: (mediana, p99, pior) em us.
fn time_blocks(nam: &mut Nam, input: &[f32], output: &mut [f32], block: usize, dt: &mut [u32], f: u64) -> (f64, f64, f64) {
    for _ in 0..50 {
        nam.process(&input[..block], &mut output[..block]); // aquecimento
    }
    for d in dt.iter_mut() {
        let t0 = ticks();
        nam.process(&input[..block], &mut output[..block]);
        *d = (ticks() - t0) as u32;
    }
    dt.sort_unstable();
    let runs = dt.len();
    let us = |t: u32| t as f64 * 1e6 / f as f64;
    (us(dt[runs / 2]), us(dt[runs * 99 / 100]), us(dt[runs - 1]))
}

fn bench(name: &str, model: &Model, f: u64, runs: usize) {
    println!("--- {name}: {} submodelos, {} Hz", model.subs.len(), model.sample_rate);
    let mut nam = Nam::new(model, 256);
    let input = test_input(6000);
    let mut output = vec![0.0f32; 6000];

    // 1) Verificacao: o caminho NEON tem de dar o mesmo resultado que o escalar.
    //    Blocos de 100 (nao multiplo de 4) exercitam o fim do bloco.
    for i in 0..model.subs.len() {
        nam.select(i);
        nam.reset();
        let neon = nam.uses_neon();
        nam.set_force_generic(true);
        nam.reset();
        let mut a = vec![0.0f32; 6000];
        for (ci, co) in input.chunks(100).zip(a.chunks_mut(100)) {
            nam.process(ci, co);
        }
        nam.set_force_generic(false);
        nam.reset();
        let mut b = vec![0.0f32; 6000];
        for (ci, co) in input.chunks(100).zip(b.chunks_mut(100)) {
            nam.process(ci, co);
        }
        let mut worst = 0.0f32;
        let mut peak = 0.0f32;
        for (x, y) in a.iter().zip(&b) {
            worst = worst.max((x - y).abs());
            peak = peak.max(x.abs());
        }
        let ok = worst <= 1e-4 * peak.max(1.0);
        println!(
            "verificacao sub{i}: caminho {} vs escalar, erro max {worst:e} (pico {peak:.3}) {}",
            if neon { "NEON" } else { "(sem NEON)" },
            if ok { "ok" } else { "*** FALHOU ***" }
        );
    }

    // 2) Tempos, para cada caminho.
    let mut dt = vec![0u32; runs];
    println!("caminho sub canais  MACs/am  bloco  mediana(us)  p99(us)  pior(us)  mediana%  p99%  pior%");
    for generic in [false, true] {
        nam.set_force_generic(generic);
        for (i, s) in model.subs.iter().enumerate() {
            nam.select(i);
            let path = if nam.uses_neon() { "NEON" } else { "escalar" };
            if !generic && path == "escalar" {
                continue; // sem NEON: so ha o escalar (impresso na rodada seguinte)
            }
            // 6/12/24/48 = 1/2/4/8 pacotes USB de 125 us (48 kHz); 64 e o bloco atual do rig (docs/AUDIO.md §9)
            for block in [6usize, 12, 24, 48, 64, 128, 256] {
                let (med, p99, worst) = time_blocks(&mut nam, &input, &mut output, block, &mut dt, f);
                let budget = block as f64 * 1e6 / model.sample_rate as f64;
                println!(
                    "{path:>7} {i:>3} {:>6} {:>8} {block:>6} {med:>12.1} {p99:>8.1} {worst:>9.1} {:>8.1}% {:>4.0}% {:>5.0}%",
                    s.channels, s.macs_per_sample(), 100.0 * med / budget, 100.0 * p99 / budget, 100.0 * worst / budget,
                );
            }
        }
    }
    nam.set_force_generic(false);

    // 3) Varias instancias do modelo Full em serie, na mesma thread (bloco de 64).
    let last = model.subs.len() - 1;
    let mut insts: Vec<Nam> = Vec::new();
    println!("instancias do Full em serie (bloco 64): n  mediana(us)  pior(us)  mediana%  pior%");
    for k in 1..=4usize {
        let mut n2 = Nam::new(model, 64);
        n2.select(last);
        insts.push(n2);
        for _ in 0..30 {
            for n in insts.iter_mut() {
                n.process(&input[..64], &mut output[..64]);
            }
        }
        for d in dt.iter_mut() {
            let t0 = ticks();
            for n in insts.iter_mut() {
                n.process(&input[..64], &mut output[..64]);
            }
            *d = (ticks() - t0) as u32;
        }
        dt.sort_unstable();
        let us = |t: u32| t as f64 * 1e6 / f as f64;
        let (med, worst) = (us(dt[runs / 2]), us(dt[runs - 1]));
        let budget = 64.0 * 1e6 / model.sample_rate as f64;
        println!("  {k}  {med:>10.1} {worst:>9.1} {:>8.1}% {:>5.0}%", 100.0 * med / budget, 100.0 * worst / budget);
    }
    core::hint::black_box(&output);
}

/// Calibracao do hardware (microbenchmarks que independem do modelo):
/// 1. frequencia efetiva da CPU: cadeia de somas dependentes (1 ciclo cada);
/// 2. pico de multiplicacao-acumulacao NEON: 8 `fmla` independentes (A76: 2 por ciclo);
/// 3. banda de leitura sequencial NEON para conjuntos de 16 KiB a 4 MiB (L1, L2, L3/DRAM).
/// Assim se separa "o clock/CPU e lento" de "o meu codigo e lento".
fn calib(f: u64) {
    use core::arch::aarch64::*;
    let secs = |t0: u64| (ticks() - t0) as f64 / f as f64;

    // 1) Frequencia efetiva (duas rodadas; vale a segunda, a CPU ja "acordada").
    let n: u64 = 5_000_000;
    let mut ghz = 0.0;
    for _ in 0..2 {
        let nn = n;
        let mut x: u64 = 0;
        let t0 = ticks();
        unsafe {
            asm!(
                "2:",
                "add {x}, {x}, #1", "add {x}, {x}, #1", "add {x}, {x}, #1", "add {x}, {x}, #1",
                "add {x}, {x}, #1", "add {x}, {x}, #1", "add {x}, {x}, #1", "add {x}, {x}, #1",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                x = inout(reg) x, n = inout(reg) nn => _,
                options(nomem, nostack)
            );
        }
        core::hint::black_box(x);
        ghz = 8.0 * n as f64 / secs(t0) / 1e9;
    }

    // 2) Pico NEON: 8 acumuladores independentes (cobrem a latencia de 4 ciclos x 2 pipes).
    let n2: u64 = 20_000_000;
    let mut gmac = 0.0;
    for _ in 0..2 {
        let nn = n2;
        let t0 = ticks();
        unsafe {
            asm!(
                "movi v0.16b, #0", "movi v1.16b, #0", "movi v2.16b, #0", "movi v3.16b, #0",
                "movi v4.16b, #0", "movi v5.16b, #0", "movi v6.16b, #0", "movi v7.16b, #0",
                "fmov v8.4s, #1.0", "fmov v9.4s, #1.0",
                "2:",
                "fmla v0.4s, v8.4s, v9.4s", "fmla v1.4s, v8.4s, v9.4s", "fmla v2.4s, v8.4s, v9.4s", "fmla v3.4s, v8.4s, v9.4s",
                "fmla v4.4s, v8.4s, v9.4s", "fmla v5.4s, v8.4s, v9.4s", "fmla v6.4s, v8.4s, v9.4s", "fmla v7.4s, v8.4s, v9.4s",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                n = inout(reg) nn => _,
                out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _,
                out("v5") _, out("v6") _, out("v7") _, out("v8") _, out("v9") _,
                options(nomem, nostack)
            );
        }
        gmac = 4.0 * 8.0 * n2 as f64 / secs(t0) / 1e9;
    }
    println!(
        "calibracao: CPU efetiva {ghz:.2} GHz | NEON {gmac:.1} GMAC/s (pico teorico 8 x GHz = {:.1})",
        8.0 * ghz
    );

    // 3) Leitura sequencial NEON de conjuntos crescentes.
    let buf = vec![1.0f32; 1 << 20]; // 4 MiB
    let mut line = alloc::string::String::new();
    for kb in [16usize, 128, 1024, 4096] {
        let len = kb * 1024 / 4;
        let passes = (128 * 1024 / kb).max(1); // ~128 MiB lidos por tamanho
        let t0 = ticks();
        let mut acc = unsafe { [vdupq_n_f32(0.0); 4] };
        for _ in 0..passes {
            let mut p = buf.as_ptr();
            for _ in 0..len / 16 {
                unsafe {
                    acc[0] = vaddq_f32(acc[0], vld1q_f32(p));
                    acc[1] = vaddq_f32(acc[1], vld1q_f32(p.add(4)));
                    acc[2] = vaddq_f32(acc[2], vld1q_f32(p.add(8)));
                    acc[3] = vaddq_f32(acc[3], vld1q_f32(p.add(12)));
                    p = p.add(16);
                }
            }
        }
        core::hint::black_box(&acc);
        let gbs = passes as f64 * kb as f64 * 1024.0 / secs(t0) / 1e9;
        use core::fmt::Write;
        let _ = write!(line, " {kb}K={gbs:.1}");
    }
    println!("leitura (GB/s):{line}");
}

// ---- teste paralelo: varios processos, cada um com varias instancias do Full ---------------

struct Stats {
    med: f64,
    p99: f64,
    worst: f64,
    /// Soma de verificacao das saidas: igual em todos os processos se nada foi corrompido.
    sum: u32,
    core0: u64,
    core1: u64,
}

/// Modelo do arquivo, ou o sintetico se nao houver arquivo valido.
fn load_or_synth(path: &str) -> (Model, &'static str) {
    let mut buf = vec![0u8; 256 * 1024];
    if let Some(n) = read_file(path, &mut buf) {
        if let Ok(m) = Model::parse(&buf[..n]) {
            return (m, "arquivo");
        }
    }
    (synthetic_model(), "SINTETICO")
}

/// `k` instancias do Full em serie (bloco 64), `runs` chamadas medidas. Espera `go_ms`
/// (uptime) antes de medir, para os processos largarem juntos.
/// `k` instancias do submodelo maior (Full), bloco maximo 64.
fn make_insts(model: &Model, k: usize) -> Vec<Nam> {
    make_insts_ring(model, k, 2)
}

/// `k` instancias com a janela deslizante de `ring` blocos (1 = copia o historico a cada bloco).
fn make_insts_ring(model: &Model, k: usize, ring: usize) -> Vec<Nam> {
    let last = model.subs.len() - 1;
    let mut insts: Vec<Nam> = Vec::new();
    for _ in 0..k {
        let mut n = Nam::new_with_ring(model, 64, ring);
        n.select(last);
        insts.push(n);
    }
    insts
}

/// IR sintetica: ruido com decaimento exponencial (sem libm: produto acumulado).
fn synth_ir(n: usize, seed: u64) -> Vec<f32> {
    let mut r = Lcg(seed);
    let decay = 1.0 - 6.0 / n.max(8) as f32;
    let mut a = 1.0f32;
    (0..n)
        .map(|_| {
            let v = r.next() * a * 0.3;
            a *= decay;
            v
        })
        .collect()
}

/// Mede `runs` chamadas de um bloco de 64 amostras: (mediana, pior) em us.
fn time_conv(mut proc_block: impl FnMut(&[f32], &mut [f32]), f: u64, runs: usize) -> (f64, f64) {
    let input = test_input(64);
    let mut out = vec![0.0f32; 64];
    let mut dt = vec![0u32; runs];
    for _ in 0..80 {
        proc_block(&input, &mut out);
    }
    for d in dt.iter_mut() {
        let t0 = ticks();
        proc_block(&input, &mut out);
        *d = (ticks() - t0) as u32;
    }
    dt.sort_unstable();
    let us = |t: u32| t as f64 * 1e6 / f as f64;
    (us(dt[runs / 2]), us(dt[runs - 1]))
}

/// Custo da convolucao por tamanho de IR: particoes uniformes de 64 contra a convolucao nao
/// uniforme (cabeca de 64 + etapas de 256 e 1024), por bloco de 64 amostras.
fn ir_bench(f: u64, runs: usize) {
    println!("--- IR por bloco de 64: UNIFORME (particoes de 64) x NAO UNIFORME (cabeca 64 + etapas 256/1024)");
    println!("  taps     ms | uniforme: mem(KB) med/pior(us)  % | nao uniforme: mem(KB) med/pior(us)  %");
    let budget = 64.0 * 1e6 / 48000.0;
    for taps in [2400usize, 9600, 48000, 96000] {
        let ir = synth_ir(taps, 5);
        let mut u = Convolver::new(&ir, 64);
        let (um, uw) = time_conv(|i, o| u.process_block(i, o), f, runs);
        let mut l = LongConvolver::new(&ir, 64);
        let (lm, lw) = time_conv(|i, o| l.process_block(i, o), f, runs);
        println!(
            "  {taps:>6} {:>5.0} | {:>7} {um:>6.1}/{uw:>6.1} {:>5.1}% | {:>7} {lm:>6.1}/{lw:>6.1} {:>5.1}%",
            taps as f64 / 48.0,
            u.memory_bytes() / 1024,
            100.0 * um / budget,
            l.memory_bytes() / 1024,
            100.0 * lm / budget
        );
    }
}

/// Cadeias NAM Full + IR de caixa (2400 taps = 50 ms), em varios processos ao mesmo tempo.
fn chain_sweep(path: &str, f: u64, runs: usize) {
    const TAPS: usize = 2400;
    let (m, _src) = load_or_synth(path);
    let budget = 64.0 * 1e6 / m.sample_rate as f64;
    println!("--- cadeias NAM Full + IR de caixa ({TAPS} taps = 50 ms), bloco 64; mediana do processo mais lento");
    println!("  procs x cadeias = total  mediana(us)  % do orcamento  somas");
    let mut insts = make_insts_ring(&m, 4, 2);
    let mut convs: Vec<Convolver> = (0..4).map(|_| Convolver::new(&synth_ir(TAPS, 5), 64)).collect();
    for (par, inst) in [(1usize, 1usize), (1, 4), (2, 4), (4, 2)] {
        if fw_undervolt() {
            fw_line("antes da config:");
            println!("  *** SUBTENSAO agora: parei os testes para nao derrubar o Pi (troque a fonte/cabo) ***");
            return;
        }
        let alone = run_worker(&mut insts[..inst], &mut convs[..inst], runs, f, 0);
        let go = ulib::uptime_ms() + 1500;
        let mut pids: Vec<u64> = Vec::new();
        for i in 1..par {
            let a = alloc::format!("worker quiet id={i} inst={inst} n={runs} ring=2 chain={TAPS} go={go} ref={:08x} {path}", alone.sum);
            if let Some(p) = ulib::spawn("/bin/nambench", &a) {
                pids.push(p);
            }
        }
        let mine = run_worker(&mut insts[..inst], &mut convs[..inst], runs, f, go);
        let (mut worst, mut bad, mut lost) = (mine.med, mine.sum != alone.sum, 0);
        for p in pids {
            match ulib::wait(p) {
                Some(c) if c >= 0 => {
                    worst = worst.max((c % 1_000_000_000) as f64);
                    bad |= c >= 1_000_000_000;
                }
                _ => lost += 1,
            }
        }
        println!(
            "  {par} x {inst:>2}    = {:>2}   {:>11.1}   {:>12.1}%    {}{}",
            par * inst,
            worst,
            100.0 * worst / budget,
            if bad { "DIFERENTES" } else { "iguais" },
            if lost > 0 { " (processo perdido)" } else { "" }
        );
    }
    fw_line("firmware apos as cadeias:");
}

// ---- cadeia completa com IRs reais (gate -> NAM -> caixa -> EQ -> [sala] -> volume) -------

/// Le uma IR `.nbi` do cartao (None se nao existir ou for invalida).
fn load_ir(path: &str) -> Option<Vec<f32>> {
    let mut buf = vec![0u8; 1 << 20];
    let n = read_file(path, &mut buf)?;
    let ir = Ir::parse(&buf[..n]).ok()?;
    (ir.sample_rate == 48000).then_some(ir.samples)
}

/// Modo da plataforma: 0 = caixa; 1 = caixa + sala propria em cada cadeia; 2 = caixa + uma sala
/// compartilhada por processo (alimentada pela soma das cadeias).
struct Rig {
    chains: Vec<Chain>,
    shared: Option<LongConvolver>,
}

fn make_rig(model: &Model, k: usize, mode: usize, cab: &[f32], room: &[f32]) -> Rig {
    let bands = [
        Band { kind: BandKind::HighPass, freq: 80.0, gain_db: 0.0, q: 0.707 },
        Band { kind: BandKind::Peak, freq: 800.0, gain_db: 3.0, q: 1.0 },
        Band { kind: BandKind::Peak, freq: 3000.0, gain_db: -2.0, q: 1.4 },
        Band { kind: BandKind::LowPass, freq: 9000.0, gain_db: 0.0, q: 0.707 },
    ];
    let mut chains = Vec::new();
    for _ in 0..k {
        let mut nam = Nam::new_with_ring(model, 64, 2);
        nam.select(model.subs.len() - 1);
        let mut c = Chain::new(model.sample_rate, nam);
        c.set_gate(Some(Gate::new(48000.0, -60.0, 6.0, 1.0, 20.0, 50.0, -80.0)));
        c.set_cab(Some(cab));
        c.set_eq(Eq::new(48000.0, &bands));
        c.set_volume_db(-3.0);
        if mode == 1 {
            c.set_room(Some(room), -12.0);
        }
        chains.push(c);
    }
    let shared = (mode == 2).then(|| {
        let e: f32 = room.iter().map(|v| v * v).sum();
        let s = (1.0 / nam::fx::sqrt(e.max(1e-12) as f64)) as f32 * 0.25; // norma L2 = 1, misturada a ~ -12 dB
        let scaled: Vec<f32> = room.iter().map(|v| v * s).collect();
        LongConvolver::new(&scaled, 64)
    });
    Rig { chains, shared }
}

/// Roda as `n` primeiras cadeias do `rig` em serie (e a sala compartilhada, se houver).
fn run_rig(rig: &mut Rig, n: usize, runs: usize, f: u64, go_ms: u64) -> Stats {
    for c in rig.chains.iter_mut() {
        c.reset();
    }
    if let Some(s) = rig.shared.as_mut() {
        s.reset();
    }
    let input = test_input(64);
    let mut out = vec![0.0f32; 64];
    let mut mix = vec![0.0f32; 64];
    let mut wet = vec![0.0f32; 64];
    let mut step = |rig: &mut Rig, sum: &mut u32| {
        mix.fill(0.0);
        for c in rig.chains[..n].iter_mut() {
            c.process_block(&input, &mut out);
            for (m, o) in mix.iter_mut().zip(&out) {
                *m += *o;
            }
            *sum = sum.wrapping_add(out[0].to_bits() ^ out[63].to_bits().rotate_left(7));
        }
        if let Some(s) = rig.shared.as_mut() {
            s.process_block(&mix, &mut wet);
            *sum = sum.wrapping_add(wet[0].to_bits() ^ wet[63].to_bits().rotate_left(3));
        }
    };
    let mut dummy = 0u32;
    for _ in 0..30 {
        step(rig, &mut dummy);
    }
    while ulib::uptime_ms() < go_ms {
        ulib::sleep(1);
    }
    let core0 = ulib::cpu();
    let mut dt = vec![0u32; runs];
    let mut sum = 0u32;
    for d in dt.iter_mut() {
        let t0 = ticks();
        step(rig, &mut sum);
        *d = (ticks() - t0) as u32;
    }
    let core1 = ulib::cpu();
    dt.sort_unstable();
    let us = |t: u32| t as f64 * 1e6 / f as f64;
    Stats { med: us(dt[runs / 2]), p99: us(dt[runs * 99 / 100]), worst: us(dt[runs - 1]), sum, core0, core1 }
}

/// Resultado de uma configuracao de cadeias completas: mediana e pior caso (us), soma diferente,
/// processos perdidos e os cores em que o processo pai comecou e terminou.
struct RigRes {
    med: f64,
    worst: f64,
    bad: bool,
    lost: usize,
    cores: (u64, u64),
}

/// Roda `par` processos x `inst` cadeias no modo `mode`; com `rt_on` todos se marcam como tempo real
/// (cores 2 e 3 reservados) e voltam ao normal no fim.
fn rig_config(rig: &mut Rig, path: &str, mode: usize, par: usize, inst: usize, runs: usize, f: u64, rt_on: bool) -> RigRes {
    let alone = run_rig(rig, inst, runs, f, 0);
    let go = ulib::uptime_ms() + 1500;
    let mut pids: Vec<u64> = Vec::new();
    for i in 1..par {
        let a = alloc::format!("worker quiet id={i} inst={inst} n={runs} rig={mode} rt={} go={go} ref={:08x} {path}", rt_on as u8, alone.sum);
        if let Some(p) = ulib::spawn("/bin/nambench", &a) {
            pids.push(p);
        }
    }
    if rt_on {
        ulib::rt(true);
    }
    let mine = run_rig(rig, inst, runs, f, go);
    if rt_on {
        ulib::rt(false);
    }
    let mut r = RigRes { med: mine.med, worst: mine.worst, bad: mine.sum != alone.sum, lost: 0, cores: (mine.core0, mine.core1) };
    for p in pids {
        match ulib::wait(p) {
            Some(c) if c >= 0 => {
                r.med = r.med.max((c % 100_000) as f64);
                r.worst = r.worst.max(((c / 100_000) % 10_000) as f64);
                r.bad |= c >= 1_000_000_000_000;
            }
            _ => r.lost += 1,
        }
    }
    r
}

/// 8 NAM Full, cada um com a sua IR real: processos x cadeias, em tres modos.
fn real_chain_sweep(path: &str, f: u64, runs: usize) {
    let (Some(cab), Some(room)) = (load_ir("/cab.nbi"), load_ir("/room.nbi")) else {
        println!("--- cadeias com IR real: /CAB.NBI e /ROOM.NBI nao encontrados no cartao; pulei");
        return;
    };
    let (m, _src) = load_or_synth(path);
    let budget = 64.0 * 1e6 / m.sample_rate as f64;
    println!(
        "--- cadeias COMPLETAS (gate, NAM Full, caixa {} taps = {:.0} ms, EQ de 4 bandas, volume) com IR real",
        cab.len(),
        cab.len() as f64 / 48.0
    );
    println!("    sala: {} taps = {:.1} s. modo: A = so caixa; B = sala propria por cadeia; C = uma sala por processo", room.len(), room.len() as f64 / 48000.0);
    println!("  RT=nao/sim: cores 2 e 3 reservados ao audio (o resto do sistema fica nos cores 0 e 1)");
    println!("  modo  RT   procs x cadeias = total  mediana/pior(us)       % do orcamento (med / pior)  somas");
    // Comparacao direta do pior caso sem e com a reserva (2 x 4, modos A e C), depois a tabela com RT.
    let mut plan: Vec<(usize, char, bool, usize, usize)> = Vec::new();
    for (mode, tag) in [(0usize, 'A'), (2, 'C')] {
        plan.push((mode, tag, false, 2, 4));
        plan.push((mode, tag, true, 2, 4));
    }
    for (mode, tag) in [(0usize, 'A'), (1, 'B'), (2, 'C')] {
        for (par, inst) in [(1usize, 1usize), (2, 4), (4, 2)] {
            if !(par == 2 && inst == 4 && mode != 1) {
                plan.push((mode, tag, true, par, inst));
            }
        }
    }
    let mut rigs: Vec<Option<Rig>> = (0..3).map(|_| None).collect();
    for (mode, tag, rt_on, par, inst) in plan {
        if fw_undervolt() {
            fw_line("antes da config:");
            println!("  *** SUBTENSAO agora: parei os testes para nao derrubar o Pi (troque a fonte/cabo) ***");
            return;
        }
        let rig = rigs[mode].get_or_insert_with(|| make_rig(&m, 4, mode, &cab, &room));
        let r = rig_config(rig, path, mode, par, inst, runs, f, rt_on);
        println!(
            "   {tag}    {}   {par} x {inst:>2}    = {:>2}   {:>8.1} / {:>7.1}   {:>6.1}% / {:>6.1}%   {}{}  cores {}->{}",
            if rt_on { "sim" } else { "nao" },
            par * inst,
            r.med,
            r.worst,
            100.0 * r.med / budget,
            100.0 * r.worst / budget,
            if r.bad { "DIFERENTES" } else { "iguais" },
            if r.lost > 0 { " (processo perdido)" } else { "" },
            r.cores.0,
            r.cores.1
        );
    }
    fw_line("firmware apos as cadeias reais:");
}

/// Roda `insts` em serie (e, se `convs` tiver o mesmo tamanho, cada NAM seguido da sua IR).
fn run_worker(insts: &mut [Nam], convs: &mut [Convolver], runs: usize, f: u64, go_ms: u64) -> Stats {
    for n in insts.iter_mut() {
        n.reset(); // estado zerado: a sequencia (e a soma) so depende do modelo e da entrada
    }
    for c in convs.iter_mut() {
        c.reset();
    }
    let input = test_input(64);
    let mut out = vec![0.0f32; 64];
    let mut out2 = vec![0.0f32; 64];
    for _ in 0..30 {
        for (i, n) in insts.iter_mut().enumerate() {
            n.process(&input, &mut out); // aquecimento (parte da sequencia deterministica)
            if let Some(c) = convs.get_mut(i) {
                c.process_block(&out, &mut out2);
            }
        }
    }
    while ulib::uptime_ms() < go_ms {
        ulib::sleep(1);
    }
    let core0 = ulib::cpu();
    let mut dt = vec![0u32; runs];
    let mut sum = 0u32;
    for d in dt.iter_mut() {
        let t0 = ticks();
        for (i, n) in insts.iter_mut().enumerate() {
            n.process(&input, &mut out);
            let res = match convs.get_mut(i) {
                Some(c) => {
                    c.process_block(&out, &mut out2);
                    &out2
                }
                None => &out,
            };
            sum = sum.wrapping_add(res[0].to_bits() ^ res[63].to_bits().rotate_left(7));
        }
        *d = (ticks() - t0) as u32;
    }
    let core1 = ulib::cpu();
    dt.sort_unstable();
    let us = |t: u32| t as f64 * 1e6 / f as f64;
    Stats { med: us(dt[runs / 2]), p99: us(dt[runs * 99 / 100]), worst: us(dt[runs - 1]), sum, core0, core1 }
}

fn print_stats(label: &str, k: usize, st: &Stats, rate: u32, refsum: Option<u32>) {
    let budget = 64.0 * 1e6 / rate as f64;
    let verdict = match refsum {
        Some(r) if r == st.sum => "resultado igual ao de referencia",
        Some(_) => "soma diferente da referencia (diferenca numerica; ver PLAN)",
        None => "",
    };
    println!(
        "  {label}: core {}->{} | {k} Full: mediana {:.1} us ({:.1}%) p99 {:.1} pior {:.1} us ({:.1}%) soma {:08x} {verdict}",
        st.core0, st.core1, st.med, 100.0 * st.med / budget, st.p99, st.worst, 100.0 * st.worst / budget, st.sum
    );
}

/// Integridade dos registradores NEON sob preempcao: 8 acumuladores somam 1.0 `n` vezes
/// (exato em f32 para n <= 2^24). So registradores, sem memoria e sem modelo: se uma
/// preempcao trocar ou perder um v0-v31, a soma final sai errada. Retorna (ok, 1o valor ruim).
fn fp_check(n: u64) -> (bool, f32) {
    let mut out = [[0.0f32; 4]; 8];
    let nn = n;
    unsafe {
        asm!(
            "movi v0.16b, #0", "movi v1.16b, #0", "movi v2.16b, #0", "movi v3.16b, #0",
            "movi v4.16b, #0", "movi v5.16b, #0", "movi v6.16b, #0", "movi v7.16b, #0",
            "fmov v8.4s, #1.0", "fmov v9.4s, #1.0",
            "2:",
            "fmla v0.4s, v8.4s, v9.4s", "fmla v1.4s, v8.4s, v9.4s", "fmla v2.4s, v8.4s, v9.4s", "fmla v3.4s, v8.4s, v9.4s",
            "fmla v4.4s, v8.4s, v9.4s", "fmla v5.4s, v8.4s, v9.4s", "fmla v6.4s, v8.4s, v9.4s", "fmla v7.4s, v8.4s, v9.4s",
            "subs {n}, {n}, #1",
            "b.ne 2b",
            "stp q0, q1, [{p}]", "stp q2, q3, [{p}, #32]", "stp q4, q5, [{p}, #64]", "stp q6, q7, [{p}, #96]",
            n = inout(reg) nn => _, p = in(reg) out.as_mut_ptr(),
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _,
            out("v5") _, out("v6") _, out("v7") _, out("v8") _, out("v9") _,
            options(nostack)
        );
    }
    let want = n as f32;
    for row in &out {
        for &x in row {
            if x != want {
                return (false, x);
            }
        }
    }
    (true, want)
}

fn fp_worker(id: usize, go: u64, n: u64) {
    while ulib::uptime_ms() < go {
        ulib::sleep(1);
    }
    let c0 = ulib::cpu();
    let (ok, v) = fp_check(n);
    let c1 = ulib::cpu();
    if ok {
        println!("  fp proc {id}: core {c0}->{c1}: registradores NEON ok ({n} somas exatas)");
    } else {
        println!("  fp proc {id}: core {c0}->{c1}: *** REGISTRADOR CORROMPIDO: valor {v}, esperado {} ***", n as f32);
    }
}

/// `par` processos fazendo `fp_check` ao mesmo tempo (mais processos que cores forca preempcao).
fn par_fpcheck(par: usize) {
    let n: u64 = 16_000_000;
    println!("--- integridade dos registradores NEON: {par} processos, {n} somas cada");
    let go = ulib::uptime_ms() + 1500;
    let mut pids: Vec<u64> = Vec::new();
    for i in 1..par {
        let a = alloc::format!("worker fpcheck id={i} n={n} go={go}");
        match ulib::spawn("/bin/nambench", &a) {
            Some(p) => pids.push(p),
            None => println!("  nao consegui iniciar o processo {i}"),
        }
    }
    fp_worker(0, go, n);
    for p in pids {
        ulib::wait(p);
    }
    println!("  todos terminaram.");
}

/// Processo filho do teste paralelo.
fn worker_main(path: &str, f: u64, runs: usize, inst: usize, id: usize, go: u64, refsum: Option<u32>, quiet: bool, ring: usize, chain: usize, rig: Option<usize>) {
    if let Some(mode) = rig {
        // Cadeia completa com IR real (filho da varredura `real_chain_sweep`).
        let (Some(cab), Some(room)) = (load_ir("/cab.nbi"), load_ir("/room.nbi")) else { ulib::exit(-1) };
        let (m, _src) = load_or_synth(path);
        let mut r = make_rig(&m, inst, mode, &cab, &room);
        if RT.load(core::sync::atomic::Ordering::Relaxed) {
            ulib::rt(true);
        }
        let st = run_rig(&mut r, inst, runs, f, go);
        let bad = refsum.is_some_and(|x| x != st.sum);
        // mediana (us, ate 99.999) + 100.000 * pior caso (us, ate 9.999) + 1e12 se a soma diferir
        ulib::exit((st.med as i64).min(99_999) + 100_000 * (st.worst as i64).min(9_999) + if bad { 1_000_000_000_000 } else { 0 });
    }
    let (m, src) = load_or_synth(path);
    let mut insts = make_insts_ring(&m, inst, ring);
    let mut convs: Vec<Convolver> = (0..if chain > 0 { inst } else { 0 }).map(|_| Convolver::new(&synth_ir(chain, 5), 64)).collect();
    let st = run_worker(&mut insts, &mut convs, runs, f, go);
    if quiet {
        // Devolve o resultado ao pai pelo codigo de saida: mediana em us (+1e9 se a soma diferir).
        let bad = refsum.is_some_and(|r| r != st.sum);
        ulib::exit(st.med as i64 + if bad { 1_000_000_000 } else { 0 });
    }
    print_stats(&alloc::format!("proc {id} [{src}]"), inst, &st, m.sample_rate, refsum);
}

/// `par` processos ao mesmo tempo, cada um com `inst` instancias do Full.
fn par_test(path: &str, f: u64, runs: usize, par: usize, inst: usize) {
    println!("--- paralelo: {par} processos x {inst} Full = {} NAM Full ao mesmo tempo (bloco 64)", par * inst);
    let (m, src) = load_or_synth(path);
    let mut insts = make_insts(&m, inst);
    let alone = run_worker(&mut insts, &mut [], runs, f, 0);
    print_stats(&alloc::format!("sozinho [{src}]"), inst, &alone, m.sample_rate, None);
    let go = ulib::uptime_ms() + 2500;
    let mut pids: Vec<u64> = Vec::new();
    for i in 1..par {
        let a = alloc::format!("worker id={i} inst={inst} n={runs} go={go} ref={:08x} {path}", alone.sum);
        match ulib::spawn("/bin/nambench", &a) {
            Some(p) => pids.push(p),
            None => println!("  nao consegui iniciar o processo {i}"),
        }
    }
    let mine = run_worker(&mut insts, &mut [], runs, f, go);
    print_stats("proc 0", inst, &mine, m.sample_rate, Some(alone.sum));
    for p in pids {
        ulib::wait(p);
    }
    println!("  todos terminaram.");
}

/// Varredura compacta da escala em paralelo: N processos x K Full, bloco 64. Para cada
/// configuracao mostra a mediana do processo MAIS LENTO. Se a memoria for o gargalo, o custo
/// por processo sobe quando mais cores trabalham juntos (e quando cada processo tem mais dados).
/// Linha "Firmware" do kernel: temperatura, clock do ARM medido pelo firmware e flags de
/// subtensao/estrangulamento (a CPU pode cair de 2,4 para 1,0 GHz sem aviso).
fn fw_line(label: &str) {
    let mut buf = [0u8; 1024];
    if let Some(l) = ulib::sysinfo(&mut buf).lines().find(|l| l.starts_with("Firmware")) {
        println!("  {label} {}", l.trim_start_matches("Firmware  : "));
    }
}

/// O firmware esta avisando SUBTENSAO agora? (fonte/cabo fraco: a CPU cai para 1,0 GHz e
/// cargas em varios cores derrubam o Pi.)
fn fw_undervolt() -> bool {
    let mut buf = [0u8; 1024];
    ulib::sysinfo(&mut buf).lines().any(|l| l.starts_with("Firmware") && l.contains("SUBTENSAO agora"))
}

fn par_sweep(path: &str, f: u64, runs: usize) {
    let (m, _src) = load_or_synth(path);
    let budget = 64.0 * 1e6 / m.sample_rate as f64;
    println!("--- escala em paralelo (bloco 64; mediana do processo mais lento)");
    println!("  janela = blocos de historico antes de copiar (1 = copia a cada bloco)");
    println!("  janela  procs x Full = total  mediana(us)  % do orcamento  somas");
    for ring in [1usize, 2, 4] {
        let mut insts = make_insts_ring(&m, 8, ring);
        for (par, inst) in [(4usize, 1usize), (2, 4), (3, 4), (1, 8), (2, 8)] {
            if fw_undervolt() {
                fw_line("antes da config:");
                println!("  *** SUBTENSAO agora: parei a varredura para nao derrubar o Pi (troque a fonte/cabo) ***");
                return;
            }
            let alone = run_worker(&mut insts[..inst], &mut [], runs, f, 0);
            let go = ulib::uptime_ms() + 1500;
            let mut pids: Vec<u64> = Vec::new();
            for i in 1..par {
                let a = alloc::format!("worker quiet id={i} inst={inst} n={runs} ring={ring} go={go} ref={:08x} {path}", alone.sum);
                if let Some(p) = ulib::spawn("/bin/nambench", &a) {
                    pids.push(p);
                }
            }
            let mine = run_worker(&mut insts[..inst], &mut [], runs, f, go);
            let (mut worst, mut bad, mut lost) = (mine.med, mine.sum != alone.sum, 0);
            for p in pids {
                match ulib::wait(p) {
                    Some(c) if c >= 0 => {
                        worst = worst.max((c % 1_000_000_000) as f64);
                        bad |= c >= 1_000_000_000;
                    }
                    _ => lost += 1,
                }
            }
            println!(
                "  {ring:>5}   {par} x {inst:>2}   = {:>2}   {:>11.1}   {:>12.1}%    {}{}",
                par * inst,
                worst,
                100.0 * worst / budget,
                if bad { "DIFERENTES" } else { "iguais" },
                if lost > 0 { " (processo perdido)" } else { "" }
            );
        }
    }
    fw_line("firmware apos a varredura:");
}

// ---- plugins LOPS (docs/LOPS.md): modulos de /plugins carregados pelo kernel ----------------------

unsafe extern "C" fn h_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe { alloc::alloc::alloc(Layout::from_size_align_unchecked(size, align)) }
}
unsafe extern "C" fn h_free(p: *mut u8, size: usize, align: usize) {
    unsafe { alloc::alloc::dealloc(p, Layout::from_size_align_unchecked(size, align)) }
}
unsafe extern "C" fn h_log(msg: *const u8, len: usize) {
    let s = unsafe { core::slice::from_raw_parts(msg, len) };
    println!("[plugin] {}", core::str::from_utf8(s).unwrap_or("?"));
}
unsafe extern "C" fn h_uptime() -> u64 {
    ulib::uptime_ms() * 1000
}
static HOST: lops::HostApi = lops::HostApi { abi: lops::ABI_VERSION, alloc: h_alloc, free: h_free, log: h_log, uptime_us: h_uptime };

/// Pede ao kernel para carregar o modulo (ELF PIE) e valida o descritor.
fn load_plugin(path: &str) -> Option<Module> {
    let Some(entry) = ulib::plugin_load(path) else {
        println!("  {path}: nao carregou (veja o log do kernel: dmesg)");
        return None;
    };
    let f: extern "C" fn() -> *const lops::PluginTable = unsafe { core::mem::transmute(entry) };
    match unsafe { Module::from_table(f()) } {
        Ok(m) => {
            println!("  {path}: carregado (entrada {entry:#x})");
            Some(m)
        }
        Err(e) => {
            println!("  {path}: modulo recusado ({e:?})");
            None
        }
    }
}

fn show_module(m: &Module) {
    let d = &m.desc;
    println!("    {} \"{}\" v{} por {}, licenca {}, bloco {}, latencia {}", d.id, d.name, d.version, d.vendor, d.license, d.block, d.latency);
    for p in &d.params {
        println!("      parametro {} [{} a {}] {} padrao {}{}", p.name, p.min, p.max, p.unit, p.default, if p.stepped { " (inteiro)" } else { "" });
    }
    for a in &d.assets {
        println!("      asset {} (.{})", a.name, a.ext);
    }
}

/// Sinal de teste deterministico (serra + ruido), sem libm.
fn plug_signal(n: usize) -> Vec<f32> {
    let mut s = 12345u32;
    (0..n)
        .map(|i| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((s >> 8) as f32 / 8_388_608.0 - 1.0) * 0.1;
            ((i % 109) as f32 / 54.5 - 1.0) * 0.3 + noise
        })
        .collect()
}

/// Cadeia por plugins: NAM -> IR de caixa (modo 0) -> IR de sala (modo 1, em paralelo, 0 dB).
struct PChain {
    nam: Instance,
    cab: Instance,
    room: Instance,
    a: Vec<f32>,
    b: Vec<f32>,
}

impl PChain {
    fn new(nam_m: &Module, ir_m: &Module, model: &[u8], cab: &[u8], room: &[u8]) -> Option<PChain> {
        let mut nam = nam_m.instance(&HOST, 48000.0, 64).ok()?;
        nam.load_asset(0, model).ok()?;
        let mut c = ir_m.instance(&HOST, 48000.0, 64).ok()?;
        c.load_asset(0, cab).ok()?;
        let mut r = ir_m.instance(&HOST, 48000.0, 64).ok()?;
        r.set_param(0, 1.0).ok()?;
        r.set_param(1, 0.0).ok()?;
        r.load_asset(0, room).ok()?;
        Some(PChain { nam, cab: c, room: r, a: vec![0.0; 64], b: vec![0.0; 64] })
    }

    fn block(&mut self, x: &[f32], y: &mut [f32]) {
        self.nam.process(x, &mut self.a).unwrap();
        self.cab.process(&self.a, &mut self.b).unwrap();
        self.room.process(&self.b, y).unwrap();
    }
}

fn native_chain(model: &Model, cab: &[f32], room: &[f32]) -> Chain {
    let mut c = Chain::new(model.sample_rate, Nam::new(model, 64));
    c.set_cab(Some(cab));
    c.set_room(Some(room), 0.0);
    c.reset();
    c
}

/// Mediana e pior caso (us) de `runs` chamadas de `f`.
fn time_calls(f: u64, runs: usize, mut call: impl FnMut(usize)) -> (f64, f64) {
    for i in 0..30 {
        call(i);
    }
    let mut dt = vec![0u32; runs];
    for (i, d) in dt.iter_mut().enumerate() {
        let t0 = ticks();
        call(i);
        *d = (ticks() - t0) as u32;
    }
    dt.sort_unstable();
    let us = |t: u32| t as f64 * 1e6 / f as f64;
    (us(dt[runs / 2]), us(dt[runs - 1]))
}

/// Le um arquivo tentando o caminho como esta e depois em minusculas (a imagem de QEMU guarda nomes
/// em minusculas; o cartao real, em maiusculas).
fn read_ci(path: &str, buf: &mut [u8]) -> Option<usize> {
    read_file(path, buf).or_else(|| read_file(&path.to_ascii_lowercase(), buf))
}

/// P3 do LOPS: o NAM e a IR rodando como plugins carregados de /plugins. Confere se a saida e igual
/// a da cadeia nativa (bit a bit) e mede o sobrecusto da ABI.
fn plugin_test(model_path: &str, f: u64, runs: usize) {
    println!("--- plugins LOPS: modulos ELF PIE de /plugins carregados pelo kernel (docs/LOPS.md)");
    if let Some(g) = load_plugin("/plugins/gain.plg") {
        show_module(&g);
        if let Ok(mut p) = g.instance(&HOST, 48000.0, 64) {
            let x = plug_signal(64);
            let mut y = vec![0.0f32; 64];
            let _ = p.set_param(0, 6.0206);
            p.process(&x, &mut y).unwrap();
            let ok = x.iter().zip(&y).all(|(a, b)| (b - 2.0 * a).abs() < 1e-3);
            println!("    teste do ganho +6 dB: {}", if ok { "ok" } else { "ERRADO" });
        }
    }
    let (Some(nam_m), Some(ir_m)) = (load_plugin("/plugins/nam.plg"), load_plugin("/plugins/ir.plg")) else {
        println!("  faltam nam.plg/ir.plg em /plugins: pulei a comparacao");
        return;
    };
    show_module(&nam_m);
    show_module(&ir_m);
    let mut mbuf = vec![0u8; 256 * 1024];
    let (mut cbuf, mut rbuf) = (vec![0u8; 1 << 20], vec![0u8; 1 << 20]);
    let (m_n, c_n, r_n) = (read_ci(model_path, &mut mbuf), read_ci("/cab.nbi", &mut cbuf), read_ci("/room.nbi", &mut rbuf));
    let (Some(mn), Some(cn), Some(rn)) = (m_n, c_n, r_n) else {
        println!("  leitura: {model_path} {m_n:?}, /CAB.NBI {c_n:?}, /ROOM.NBI {r_n:?}: pulei a comparacao");
        let mut dir = vec![0u8; 2048];
        println!("  raiz: {:?}", ulib::readdir("/", &mut dir).map(|s| s.replace('\n', " ")));
        let mut small = vec![0u8; 100000];
        println!("  /mesa.nbn em buffer de 100 KB: {:?}", read_file("/mesa.nbn", &mut small));
        return;
    };
    let (mb, cb, rb) = (&mbuf[..mn], &cbuf[..cn], &rbuf[..rn]);
    let (Ok(model), Ok(cab), Ok(room)) = (Model::parse(mb), Ir::parse(cb), Ir::parse(rb)) else {
        println!("  arquivos de modelo/IR invalidos");
        return;
    };
    let budget = 64.0 * 1e6 / model.sample_rate as f64;

    // 1) Igualdade bit a bit com a cadeia nativa.
    let blocks = 600usize;
    let x = plug_signal(64 * blocks);
    let (Some(mut pc), mut nc) = (PChain::new(&nam_m, &ir_m, mb, cb, rb), native_chain(&model, &cab.samples, &room.samples)) else {
        println!("  nao consegui criar as instancias dos plugins");
        return;
    };
    let (mut a, mut b) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut bad = 0;
    for chunk in x.chunks_exact(64) {
        nc.process_block(chunk, &mut a);
        pc.block(chunk, &mut b);
        if a.iter().zip(&b).any(|(p, q)| p.to_bits() != q.to_bits()) {
            bad += 1;
        }
    }
    println!(
        "  {} blocos, NAM + caixa + sala por plugins x cadeia nativa: {}",
        blocks,
        if bad == 0 { "iguais (bit a bit)".into() } else { alloc::format!("DIFERENTES em {bad} blocos") }
    );

    if bad > 0 {
        // Diagnostico: compara estagio por estagio, alimentando os dois lados com a MESMA entrada.
        let mut n_nam = Nam::new(&model, 64);
        let mut n_cab = Convolver::new(&cab.samples, 64);
        let e: f64 = room.samples.iter().map(|&v| v as f64 * v as f64).sum();
        let s = (1.0 / nam::fx::sqrt(e)) as f32;
        let scaled: Vec<f32> = room.samples.iter().map(|&v| v * s).collect();
        let mut n_room = LongConvolver::new(&scaled, 64);
        let (Ok(mut p_nam), Ok(mut p_cab), Ok(mut p_room)) = (nam_m.instance(&HOST, 48000.0, 64), ir_m.instance(&HOST, 48000.0, 64), ir_m.instance(&HOST, 48000.0, 64)) else {
            println!("  diagnostico: sem memoria");
            return;
        };
        let _ = (p_nam.load_asset(0, mb), p_cab.load_asset(0, cb), p_room.set_param(0, 1.0), p_room.load_asset(0, rb));
        let mut n_nam2 = Nam::new(&model, 64);
        let mut n_gen = Nam::new(&model, 64);
        n_gen.set_force_generic(true);
        println!("    nativo usa NEON: {}", n_nam.uses_neon());
        let (mut y1b, mut y1g) = (vec![0.0f32; 64], vec![0.0f32; 64]);
        let mut cnt_nn = 0usize;
        let mut cnt_ng = 0usize;
        let mut cnt_pg = 0usize;
        let mut first = [usize::MAX; 3];
        let mut count = [0usize; 3];
        let mut maxd = [0.0f32; 3];
        let (mut y1, mut z1, mut y2, mut z2, mut w3, mut z3) = (vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64]);
        for (k, chunk) in x.chunks_exact(64).enumerate() {
            n_nam.process(chunk, &mut y1);
            p_nam.process(chunk, &mut z1).unwrap();
            n_nam2.process(chunk, &mut y1b);
            n_gen.process(chunk, &mut y1g);
            if y1.iter().zip(&y1b).any(|(p, q)| p.to_bits() != q.to_bits()) {
                cnt_nn += 1;
            }
            if y1.iter().zip(&y1g).any(|(p, q)| p.to_bits() != q.to_bits()) {
                cnt_ng += 1;
            }
            if z1.iter().zip(&y1g).any(|(p, q)| p.to_bits() != q.to_bits()) {
                cnt_pg += 1;
            }
            n_cab.process_block(&y1, &mut y2);
            p_cab.process(&y1, &mut z2).unwrap();
            n_room.process_block(&y2, &mut w3);
            p_room.process(&y2, &mut z3).unwrap();
            let want3: Vec<f32> = y2.iter().zip(&w3).map(|(x, w)| *x + 1.0 * w).collect();
            for (st, (u, v)) in [(&y1, &z1), (&y2, &z2), (&want3, &z3)].into_iter().enumerate() {
                let mut d = false;
                for (p, q) in u.iter().zip(v.iter()) {
                    if p.to_bits() != q.to_bits() {
                        d = true;
                        let diff = if p > q { p - q } else { q - p };
                        if diff > maxd[st] {
                            maxd[st] = diff;
                        }
                    }
                }
                if d {
                    count[st] += 1;
                    if first[st] == usize::MAX {
                        first[st] = k;
                    }
                }
            }
        }
        println!("    blocos diferentes: nativo x nativo {cnt_nn}; nativo NEON x nativo escalar {cnt_ng}; plugin x nativo escalar {cnt_pg}");
        for (st, name) in ["NAM", "caixa", "sala"].iter().enumerate() {
            if count[st] == 0 {
                println!("    estagio {name}: igual");
            } else {
                println!("    estagio {name}: {} blocos diferentes, o primeiro e o {}, maior diferenca {:e}", count[st], first[st], maxd[st]);
            }
        }
    }
    // 2) Custo: 1 e 4 cadeias em serie por bloco (4 = uma metade do alvo de 8 NAM Full).
    println!("  cadeias | nativo med/pior (us)   | plugins med/pior (us)  | sobrecusto med / pior | % do orcamento (plugins, med/pior)");
    let mut nat: Vec<Chain> = (0..4).map(|_| native_chain(&model, &cab.samples, &room.samples)).collect();
    let mut plg: Vec<PChain> = Vec::new();
    for _ in 0..4 {
        match PChain::new(&nam_m, &ir_m, mb, cb, rb) {
            Some(p) => plg.push(p),
            None => {
                println!("  sem memoria para 4 cadeias de plugins");
                return;
            }
        }
    }
    let xs = plug_signal(64 * 64);
    for k in [1usize, 4] {
        let mut o = vec![0.0f32; 64];
        let (nm, nw) = time_calls(f, runs, |i| {
            let chunk = &xs[(i % 64) * 64..(i % 64) * 64 + 64];
            for c in nat.iter_mut().take(k) {
                c.process_block(chunk, &mut o);
            }
        });
        let (pm, pw) = time_calls(f, runs, |i| {
            let chunk = &xs[(i % 64) * 64..(i % 64) * 64 + 64];
            for c in plg.iter_mut().take(k) {
                c.block(chunk, &mut o);
            }
        });
        println!(
            "     {k}    | {nm:>8.1} / {nw:>8.1}   | {pm:>8.1} / {pw:>8.1}   | {:>+6.1}% / {:>+6.1}%   | {:>5.1}% / {:>5.1}%",
            100.0 * (pm / nm - 1.0),
            100.0 * (pw / nw - 1.0),
            100.0 * pm / budget,
            100.0 * pw / budget
        );
    }
}

fn main() {
    let f = freq();
    // Argumentos: arquivos .nbn e opcoes: n=NUM (chamadas medidas; padrao 1000), nowait,
    // par=N (processos do teste paralelo; padrao 4, 0 desliga), inst=K (Full por processo; padrao 4).
    // Internos do teste paralelo: worker id=I go=MS ref=HEX.
    let mut runs = RUNS_DEFAULT;
    let mut names: Vec<&str> = Vec::new();
    let mut wait = true;
    let mut only = false;
    let mut fpcheck = false;
    let mut quiet = false;
    let mut chain = 0usize; // taps da IR de cada cadeia (so nos filhos do teste de cadeias)
    let mut rig: Option<usize> = None; // modo da cadeia completa com IR real (so nos filhos)
    let mut full = false; // tambem as tabelas do NAM e as cadeias sinteticas (padrao: so IR e cadeias reais)
    let mut sweep = false; // varredura detalhada da janela do NAM (em vez de IR + cadeias)
    let mut plug = false; // so o teste dos plugins LOPS
    let mut old = false; // as tabelas antigas (IR + cadeias nativas) em vez do teste dos plugins
    let mut ring = 2usize;
    let mut explicit = false; // par= ou inst= dados: roda o par_test detalhado em vez da varredura
    let mut fpn = 16_000_000u64;
    let (mut par, mut inst) = (4usize, 4usize);
    let (mut worker, mut id, mut go, mut refsum) = (false, 0usize, 0u64, None::<u32>);
    for tok in args().split(' ').filter(|t| !t.is_empty()) {
        let num = |p: &str| tok.strip_prefix(p).and_then(|v| v.parse::<u64>().ok());
        if tok == "nowait" {
            wait = false; // testes automaticos: nao espera a tecla Menu no fim
        } else if tok == "only" {
            only = true; // so o teste paralelo (sem calibracao nem tabelas)
        } else if let Some(v) = num("ring=") {
            ring = (v as usize).clamp(1, 64);
        } else if tok == "full" {
            full = true;
        } else if let Some(v) = num("rig=") {
            rig = Some(v as usize);
        } else if tok == "sweep" {
            sweep = true;
        } else if tok == "plug" {
            plug = true;
        } else if tok == "old" {
            old = true;
        } else if let Some(v) = num("chain=") {
            chain = (v as usize).clamp(0, 1 << 20);
        } else if tok == "quiet" {
            quiet = true;
        } else if tok == "fpcheck" {
            fpcheck = true; // teste de integridade dos registradores NEON (sem modelo)
        } else if tok == "worker" {
            worker = true;
        } else if let Some(v) = tok.strip_prefix("ref=") {
            refsum = u32::from_str_radix(v, 16).ok();
        } else if let Some(v) = num("n=") {
            runs = (v as usize).clamp(10, 20000);
            fpn = v.clamp(1, 1 << 24);
        } else if let Some(v) = num("par=") {
            par = (v as usize).min(8);
            explicit = true;
        } else if let Some(v) = num("inst=") {
            inst = (v as usize).clamp(1, 8);
            explicit = true;
        } else if let Some(v) = num("id=") {
            id = v as usize;
        } else if let Some(v) = num("go=") {
            go = v;
        } else if let Some(v) = num("rt=") {
            RT.store(v != 0, core::sync::atomic::Ordering::Relaxed);
        } else {
            names.push(tok);
        }
    }
    if names.is_empty() {
        // So o Mesa por padrao (o JCM800 tem a mesma forma e da o mesmo resultado): a saida
        // inteira cabe na tela. Outros modelos: `nambench /JCM800.NBN`.
        names = vec!["/mesa.nbn"];
    }
    if worker {
        if fpcheck {
            fp_worker(id, go, fpn);
        } else {
            worker_main(names[0], f, runs, inst, id, go, refsum, quiet, ring, chain, rig);
        }
        return;
    }
    if fpcheck {
        print!("");
        par_fpcheck(par.max(2));
        println!("fim.");
        if wait {
            wait_menu();
        }
        return;
    }
    print!("\x0c"); // limpa a tela (o menu fica escrito la atras)
    println!("nambench: contador a {} Hz (resolucao {:.1} ns), heap {} KiB", f, 1e9 / f as f64, HEAP_SIZE / 1024);
    // O clock do ARM esta no log de boot do kernel (linha "Clock ARM").
    let mut log = vec![0u8; 16 * 1024];
    if let Some(line) = ulib::dmesg(&mut log, 500).lines().find(|l| l.contains("Clock ARM")) {
        println!("{line}");
    }
    fw_line("firmware:");
    if !only {
        calib(f);
        fw_line("firmware apos a calibracao:");
    }
    println!("{runs} chamadas medidas por configuracao");
    let mut buf = vec![0u8; 256 * 1024];
    let mut any = only || !full; // so `full` mostra as tabelas do NAM
    for &path in names.iter().filter(|_| !only && full) {
        let Some(n) = read_file(path, &mut buf) else {
            println!("{path}: nao encontrado");
            continue;
        };
        match Model::parse(&buf[..n]) {
            Ok(m) => {
                any = true;
                bench(path, &m, f, runs);
            }
            Err(e) => println!("{path}: modelo invalido ({e:?})"),
        }
    }
    if !any {
        println!("nenhum modelo .nbn achado: usando modelo SINTETICO (mesma forma e custo de um A2)");
        bench("sintetico", &synthetic_model(), f, runs);
    }
    if par > 0 && fw_undervolt() {
        println!("*** SUBTENSAO agora: a CPU esta limitada (ver 'firmware:') e as medidas acima valem para a CPU");
        println!("    estrangulada, nao para 2,4 GHz. Pulei os testes com varios cores para nao derrubar o Pi.");
    } else if par > 0 {
        if plug {
            plugin_test(names[0], f, runs);
        } else if explicit {
            par_test(names[0], f, runs, par, inst);
        } else if sweep {
            par_sweep(names[0], f, runs);
        } else if !old {
            plugin_test(names[0], f, runs);
        } else {
            ir_bench(f, runs);
            if full {
                chain_sweep(names[0], f, runs);
            }
            real_chain_sweep(names[0], f, runs);
        }
        par_fpcheck(par.max(2)); // os registradores NEON sobrevivem a preempcao e migracao?
    }
    fw_line("firmware (fim):");
    println!("fim.");
    if wait {
        wait_menu();
    }
}

/// App sem teclas proprias: so deixa o resultado na tela ate apertar Menu no D6 (ou ).
struct WaitMenu;

impl App for WaitMenu {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &[]
    }
    fn on_start(&mut self) {
        println!("Aperte Menu no D6 (ou q) para voltar.");
    }
}

fn wait_menu() {
    app::run(&mut WaitMenu);
}
