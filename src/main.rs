//! RustOS: kernel monolítico de estudo para o Raspberry Pi 500.

#![no_std] // sem biblioteca padrão: não existe sistema operacional por baixo
#![no_main] // quem chama o kernel é o boot.s, não um runtime

extern crate alloc;

mod arch;
mod board;
mod console;
mod drivers;
mod fs;
mod input;
mod irq;
mod mm;
mod smp;
mod sync;
mod syscall;
mod task;

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use arch::{mmu, timer};
use core::panic::PanicInfo;
use drivers::gic;

/// Chamado pelo boot.s, já em EL1, com pilha e BSS prontos.
/// `dtb` = endereço do device tree que o firmware deixou na memória.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_main(dtb: usize, boot_el: u64) -> ! {
    // --- Fase 1: tela -------------------------------------------------
    let screen = console::init();
    arch::exception::init();

    title(&alloc_free_str("RustOS v", env!("CARGO_PKG_VERSION")));
    println!("Placa      : {}", board::NAME);
    match screen {
        Some((w, h, bpp)) => println!("Tela       : {w}x{h}, {bpp} bpp"),
        None => println!("Tela       : falhou ao obter framebuffer"),
    }
    println!("CPU        : {}, EL{} (entrou em EL{})", arch::cpu_name(), arch::current_el(), boot_el);
    println!("Timer      : {} Hz", timer::frequency());

    // --- Fase 3: memória ---------------------------------------------
    let fb = console::framebuffer_region();
    let map = mm::memmap::build(dtb, fb);
    match (map.from_dtb, map.model) {
        (true, Some(m)) => println!("Device tree: {dtb:#x} \"{m}\""),
        _ => println!("Device tree: nenhum, usando mapa fixo da placa"),
    }
    for r in map.ram.iter() {
        println!("  RAM       {:#012x}-{:#012x} ({} MiB)", r.start, r.end, r.size() >> 20);
    }
    for r in map.reserved.iter() {
        println!("  reservado {:#012x}-{:#012x} ({} KiB)", r.start, r.end, r.size() >> 10);
    }
    mm::frame::init(&map);

    let before = bench_memory();
    // Framebuffer e pool de DMA são lidos por hardware: ficam sem cache.
    let nc =[fb.unwrap_or((0, 0)), drivers::dma::region()];
    mmu::build_kernel_tables(&map, &nc);
    mmu::enable();
    sync::enable_atomics();
    let after = bench_memory();
    println!("MMU        : ligada, caches ligados");
    println!("  teste de memoria: {before} us sem cache -> {after} us com cache");

    let (heap_base, heap_size) = mm::heap::init();
    let (free, total) = mm::frame::stats();
    println!("Heap       : {} MiB em {:#x}", heap_size >> 20, heap_base);
    println!("Paginas    : {} livres de {} ({} MiB livres)", free, total, (free * mm::PAGE_SIZE) >> 20);
    heap_selftest();

    #[cfg(feature = "demo_fault")]
    {
        println!("demo_fault: lendo um endereco nao mapeado de proposito...");
        let _ = unsafe { core::ptr::read_volatile(0x40_0000_0000 as *const u32) };
    }

    // --- Fase 6: cartão SD e FAT32 ------------------------------------
    match fs::init() {
        Ok(desc) => println!("Cartao SD  : {desc}"),
        Err(e) => println!("Cartao SD  : nao disponivel ({e})"),
    }

    // --- Fase 7: USB -------------------------------------------------
    for line in drivers::usb::init() {
        println!("USB        : {line}");
    }

    // --- Fase 4: processos -------------------------------------------
    task::init_core(0);
    task::spawn_kernel("kdemo", kernel_demo_thread, 3);
    if drivers::usb::keyboard_count() > 0 {
        task::spawn_kernel("usb", drivers::usb::poll_thread, 0);
    }
    if fs::is_mounted() {
        // Programas lidos do cartão.
        for path in SD_PROGRAMS {
            match fs::read_file(path).map_err(|e| e.into()).and_then(|img| {
                task::spawn_user(&path[5..].to_ascii_lowercase(), &img).map(|pid| (pid, img.len()))
            }) {
                Ok((pid, size)) => println!("Processo   : {path} do cartao (pid {pid}, {} KiB)", size >> 10),
                Err(e) => println!("Processo   : {path} falhou: {e}"),
            }
        }
    } else {
        // Sem cartão: programas embutidos no kernel.
        for (name, image) in USER_PROGRAMS {
            match task::spawn_user(name, image) {
                Ok(pid) => println!("Processo   : {name} embutido (pid {pid}, {} KiB)", image.len() >> 10),
                Err(e) => println!("Processo   : {name} falhou: {e}"),
            }
        }
    }

    // --- Fase 2: interrupções ----------------------------------------
    gic::init();
    gic::enable(timer::IRQ_ID);
    timer::init();
    println!("IRQ        : GIC-400 ligado, timer a {} Hz, escalonador ativo", timer::TICK_HZ);

    // --- Fase 5: multicore -------------------------------------------
    // Os outros cores já começam a pegar processos da fila assim que entram.
    let cores = smp::start_secondaries();
    println!("Cores      : {cores} de {} ligados", arch::MAX_CORES);
    println!();
    arch::irq_enable();

    // Daqui em diante este é a thread "idle" do core 0: só roda quando ninguém
    // mais quer a CPU. Dorme em wfi e atualiza a barra de status a cada segundo.
    let mut last = u64::MAX;
    let mut last_idle = task::idle_ticks();
    loop {
        arch::wait_for_interrupt();
        let secs = timer::ticks() / timer::TICK_HZ;
        if secs != last {
            last = secs;
            let idle = task::idle_ticks();
            update_status_bar(secs, &last_idle, &idle);
            last_idle = idle;
        }
    }
}

/// Programas iniciados a partir do cartão SD, se houver.
const SD_PROGRAMS: &[&str] = &["/BIN/LS", "/BIN/CAT", "/BIN/HELLO", "/BIN/SPIN", "/BIN/CRASH", "/BIN/ECO"];

/// Executáveis embutidos no kernel: usados quando não há cartão SD.
const USER_PROGRAMS: &[(&str, &[u8])] = &[
    ("hello", include_bytes!(concat!(env!("USER_BIN_DIR"), "/hello"))),
    ("spin", include_bytes!(concat!(env!("USER_BIN_DIR"), "/spin"))),
    ("crash", include_bytes!(concat!(env!("USER_BIN_DIR"), "/crash"))),
    ("eco", include_bytes!(concat!(env!("USER_BIN_DIR"), "/eco"))),
];

/// Uma thread de kernel: imprime algumas vezes e termina (retornando).
extern "C" fn kernel_demo_thread(times: usize) {
    for i in 1..=times {
        println!("[kdemo] thread de kernel, rodada {i}/{times}");
        task::ksleep(1000);
    }
}

fn update_status_bar(secs: u64, idle_before: &[u64], idle_now: &[u64]) {
    let (free, _) = mm::frame::stats();
    // Uso de cada core no último segundo = 100% - tempo na thread idle.
    let mut cpu = String::new();
    for c in 0..smp::online() {
        let idle = (idle_now[c] - idle_before[c]).min(timer::TICK_HZ);
        let busy = 100 - idle * 100 / timer::TICK_HZ;
        cpu.push_str(&format!(" {busy:>3}%"));
    }
    console::status(&format!(
        " RustOS  {:02}:{:02}:{:02}  threads {}  RAM livre {} MiB  CPU{}",
        secs / 3600,
        secs / 60 % 60,
        secs % 60,
        task::count(),
        (free * mm::PAGE_SIZE) >> 20,
        cpu
    ));
}

fn title(s: &str) {
    console::set_fg(0x7C, 0xD9, 0x92);
    println!("{s}");
    console::set_fg(0xE0, 0xE0, 0xE0);
}

/// Concatena sem heap (o heap ainda não existe no começo do boot).
fn alloc_free_str(a: &'static str, b: &'static str) -> heapless_str::Str<32> {
    let mut s = heapless_str::Str::new();
    s.push(a);
    s.push(b);
    s
}

mod heapless_str {
    pub struct Str<const N: usize> {
        buf: [u8; N],
        len: usize,
    }
    impl<const N: usize> Str<N> {
        pub const fn new() -> Self {
            Self { buf: [0; N], len: 0 }
        }
        pub fn push(&mut self, s: &str) {
            for &b in s.as_bytes() {
                if self.len < N {
                    self.buf[self.len] = b;
                    self.len += 1;
                }
            }
        }
    }
    impl<const N: usize> core::ops::Deref for Str<N> {
        type Target = str;
        fn deref(&self) -> &str {
            core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
        }
    }
}

/// Lê a imagem do kernel várias vezes e mede o tempo, em microssegundos.
fn bench_memory() -> u64 {
    let start = mm::kernel_start();
    let end = mm::kernel_end().min(start + (256 << 10));
    let t0 = timer::uptime_us();
    let mut sum = 0u64;
    for _ in 0..16 {
        let mut p = start;
        while p < end {
            sum = sum.wrapping_add(unsafe { core::ptr::read_volatile(p as *const u64) });
            p += 8;
        }
    }
    core::hint::black_box(sum);
    timer::uptime_us() - t0
}

/// Prova de que o heap funciona: Vec, String e BTreeMap.
fn heap_selftest() {
    let v: Vec<u64> = (1..=1000).collect();
    let sum: u64 = v.iter().sum();
    let mut s = String::new();
    for w in ["heap", "do", "kernel", "ok"] {
        s.push_str(w);
        s.push(' ');
    }
    let mut m = BTreeMap::new();
    m.insert("MIDImix", 1);
    m.insert("KeyStep", 2);
    let (used, _) = mm::heap::stats();
    println!(
        "  teste: soma(1..1000)={sum}, \"{}\", mapa com {} itens, {} bytes em uso",
        s.trim_end(),
        m.len(),
        used
    );
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    arch::irq_disable();
    console::force_unlock();
    console::set_fg(0xFF, 0x60, 0x60);
    println!("\n\n*** KERNEL PANIC ***\n{info}");
    arch::halt();
}
