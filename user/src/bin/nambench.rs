//! nambench: mede o custo de CPU dos modelos NAM A2 neste hardware (R2.7a).
//!
//! Uso: `nambench [modelo.nbn ...]`   (padrao: /MESA.NBN e /JCM800.NBN do cartao)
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
use nam::Nam;
use ulib::{args, print, println, read_file};

ulib::entry!(main);

// ---- alocador simples: um bloco fixo no .bss, sem liberar nada --------------------------

const HEAP_SIZE: usize = 8 << 20;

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
    let input = test_input(1500);
    let mut output = vec![0.0f32; 1500];

    // 1) Verificacao: o caminho NEON tem de dar o mesmo resultado que o escalar.
    //    Blocos de 100 (nao multiplo de 4) exercitam o fim do bloco.
    for i in 0..model.subs.len() {
        nam.select(i);
        nam.reset();
        let neon = nam.uses_neon();
        nam.set_force_generic(true);
        nam.reset();
        let mut a = vec![0.0f32; 1500];
        for (ci, co) in input.chunks(100).zip(a.chunks_mut(100)) {
            nam.process(ci, co);
        }
        nam.set_force_generic(false);
        nam.reset();
        let mut b = vec![0.0f32; 1500];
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
            for block in [64usize, 128, 256] {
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

fn main() {
    print!("\x0c"); // limpa a tela (o menu fica escrito la atras)
    let f = freq();
    println!("nambench: contador a {} Hz (resolucao {:.1} ns), heap {} KiB", f, 1e9 / f as f64, HEAP_SIZE / 1024);
    // Argumentos: arquivos .nbn e/ou `n=NUM` (chamadas medidas por configuracao; padrao 1000).
    let mut runs = RUNS_DEFAULT;
    let mut names: Vec<&str> = Vec::new();
    let mut wait = true;
    for tok in args().split(' ').filter(|t| !t.is_empty()) {
        if tok == "nowait" {
            wait = false; // testes automaticos: nao espera a tecla Menu no fim
            continue;
        }
        match tok.strip_prefix("n=").map(|v| v.parse::<usize>()) {
            Some(Ok(v)) => runs = v.clamp(10, 20000),
            Some(Err(_)) => println!("argumento invalido: {tok}"),
            None => names.push(tok),
        }
    }
    if names.is_empty() {
        // So o Mesa por padrao (o JCM800 tem a mesma forma e da o mesmo resultado): a saida
        // inteira cabe na tela. Outros modelos: `nambench /JCM800.NBN`.
        names = vec!["/MESA.NBN"];
    }
    // O clock do ARM esta no log de boot do kernel (linha "Clock ARM").
    let mut log = vec![0u8; 16 * 1024];
    if let Some(line) = ulib::dmesg(&mut log, 500).lines().find(|l| l.contains("Clock ARM")) {
        println!("{line}");
    }
    calib(f);
    println!("{runs} chamadas medidas por configuracao");
    let mut buf = vec![0u8; 256 * 1024];
    let mut any = false;
    for path in names {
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
    println!("fim.");
    if wait {
        wait_menu();
    }
}

const ICON_MENU: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/home.jpg"));

/// Deixa o resultado na tela ate apertar Menu no D6 (ou `q` no teclado).
fn wait_menu() {
    println!("Aperte Menu no D6 (ou q) para voltar.");
    while ulib::deck_event().is_some() {} // descarta toques feitos durante a medicao
    let mut deck_ready = false;
    let mut last = 0u64;
    loop {
        let now = ulib::uptime_ms();
        if now.saturating_sub(last) >= 1000 || last == 0 {
            last = now.max(1);
            let present = ulib::deck_present();
            if present && !deck_ready {
                ulib::deck_brightness(80);
                ulib::deck_clear();
                ulib::deck_image(0, ICON_MENU);
                ulib::deck_commit();
                deck_ready = true;
            } else if !present {
                deck_ready = false;
            }
        }
        if let Some((0, true)) = ulib::deck_event() {
            return;
        }
        if let Some(c) = ulib::try_getchar() {
            if c == b'q' || c == b'Q' {
                return;
            }
        }
        ulib::sleep(10);
    }
}
