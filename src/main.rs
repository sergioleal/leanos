//! LeanOS: kernel monolítico de estudo para o Raspberry Pi 500.

#![no_std] // sem biblioteca padrão: não existe sistema operacional por baixo
#![no_main] // quem chama o kernel é o boot.s, não um runtime

extern crate alloc;

mod arch;
mod board;
mod clock;
mod console;
mod drivers;
mod fs;
mod gfx;
mod input;
mod net;
#[cfg(any(feature = "rig_kernel", feature = "rigk_fake"))]
mod rigk;
mod irq;
mod mm;
mod screenshot;
mod shlib;
mod smp;
mod state;
mod storage;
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
    // Segundo monitor: o firmware aloca um framebuffer por display (tag set display num).
    let displays = drivers::framebuffer::display_count();
    let screen2 = if displays.is_some_and(|n| n > 1) { console::init_second() } else { None };
    arch::exception::init();

    title(&alloc_free_str("LeanOS v", env!("CARGO_PKG_VERSION")));
    println!("Placa      : {}", board::NAME);
    match screen {
        Some((w, h, bpp)) => println!("Tela       : {w}x{h}, {bpp} bpp"),
        None => println!("Tela       : falhou ao obter framebuffer"),
    }
    match (displays, screen2) {
        (_, Some((w, h, bpp))) => println!("Tela 2     : {w}x{h}, {bpp} bpp (livre para programas)"),
        (Some(n), None) => println!("Tela 2     : firmware informa {n} display(s), sem segundo framebuffer"),
        (None, None) => println!("Tela 2     : firmware nao conhece a tag de displays"),
    }
    println!("CPU        : {}, EL{} (entrou em EL{})", arch::cpu_name(), arch::current_el(), boot_el);
    println!("Timer      : {} Hz", timer::frequency());
    // Clock do ARM: no bare metal o firmware pode deixar a CPU abaixo do maximo (quem sobe
    // e o Linux, pelo cpufreq). Mostra o valor e, se estiver abaixo do maximo, pede o maximo.
    match drivers::mailbox::arm_clock() {
        Some((cur, max)) if cur < max => match drivers::mailbox::set_arm_clock(max) {
            Some(now) => println!("Clock ARM  : {} MHz (max {} MHz) -> pedi o maximo, ficou {} MHz", cur / 1_000_000, max / 1_000_000, now / 1_000_000),
            None => println!("Clock ARM  : {} MHz (max {} MHz), o pedido de subir falhou", cur / 1_000_000, max / 1_000_000),
        },
        Some((cur, max)) => println!("Clock ARM  : {} MHz (max {} MHz)", cur / 1_000_000, max / 1_000_000),
        None => println!("Clock ARM  : o firmware nao respondeu"),
    }

    // --- Fase 3: memória ---------------------------------------------
    let fb = console::framebuffer_region();
    let fb2 = console::framebuffer2_region();
    let mut map = mm::memmap::build(dtb, fb);
    if let Some((base, size)) = fb2 {
        map.reserved.push(mm::memmap::Region::new(base, size));
    }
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
    let nc = [fb.unwrap_or((0, 0)), drivers::dma::region(), fb2.unwrap_or((0, 0))];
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
    if let Some(n) = displays {
        for d in 0..n.min(4) {
            println!("  {}", drivers::framebuffer::display_probe(d));
        }
    }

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
    // Segunda partição (exFAT) vira a pasta /DADOS (docs/STORE.md).
    println!("Dados      : {}", fs::init_dados());
    fs::fat32::set_time_source(clock::fat_now); // as entradas novas do FAT levam a hora do relogio
    clock::init(); // hora aproximada: compilacao ou a ultima guardada em /state/clock.bin
    let (y, mo, d, h, mi, _) = clock::civil(clock::now());
    println!("Relogio    : {y:04}-{mo:02}-{d:02} {h:02}:{mi:02} (use `date` no shell para acertar)");

    // --- Fase 7: USB -------------------------------------------------
    drivers::usb::init();

    // --- Fase 4: processos -------------------------------------------
    task::init_core(0);
    // kernel-rig (feature rig_kernel): sem rede (menos interrupcoes, memoria e codigo no caminho do audio).
    #[cfg(not(feature = "rig_kernel"))]
    println!("Rede      : {}", net::init());
    #[cfg(feature = "rig_kernel")]
    println!("Rede      : desligada (kernel-rig)");
    #[cfg(feature = "demo_midi")]
    task::spawn_kernel("midi-demo", drivers::usb_midi::demo_thread, 0);
    #[cfg(feature = "demo_deck")]
    {
        drivers::deck_d6::mark_present();
        task::spawn_kernel("deck-demo", drivers::deck_d6::demo_thread, 0);
    }
    // kernel-rig v0: sem poll de teclado/MIDI/D6; so a thread de audio e a de medida (src/rigk.rs).
    #[cfg(feature = "rig_kernel")]
    rigk::start();
    // so no QEMU: aparelho de audio falso (laco saida -> entrada) para o kernel NORMAL, para testar apps de audio sem a Quantum
    #[cfg(all(feature = "rigk_fake", not(feature = "rig_kernel")))]
    rigk::start_fake_only();
    #[cfg(not(feature = "rig_kernel"))]
    if drivers::usb::has_input_devices() {
        task::spawn_kernel("usb", drivers::usb::poll_thread, 0);
    }
    // --- O primeiro processo é o menu inicial (a "tela" do sistema) -----
    // Se houver o arquivo `/autostart` ("rig /rig lat=3"), o LeanOS liga direto nesse programa (o rig de palco);
    // quando ele termina (tecla Menu), cai no menu como sempre. Sem o arquivo, tudo como antes.
    // Atualizacao A/B pendente (docs/UPDATE.md, fase 3): `/pendente.txt` na FAT => roda `update ab-boot` em segundo plano ANTES
    // do menu: confirma o kernel novo (boot em tryboot) ou registra que voltou ao antigo, e termina a instalacao.
    #[cfg(not(feature = "rig_kernel"))]
    if syscall::MARCA != "ruim" && fs::read_file_limited("/pendente.txt", 256).is_ok() {
        match fs::read_file_limited("/bin/update", fs::MAX_EXEC_BYTES).and_then(|img| task::spawn_user("update", &img, b"ab-boot")) {
            Ok(_) => println!("Sistema    : atualizacao pendente: update ab-boot em segundo plano"),
            Err(e) => println!("Sistema    : atualizacao pendente mas /bin/update nao subiu: {e}"),
        }
    }
    let mut front = if read_autostart().is_some() { Front::Auto } else { Front::Menu };
    #[cfg(feature = "rig_kernel")]
    println!("Sistema    : KERNEL-RIG v0 (so audio USB + medida de ida e volta; sem rede, MIDI, teclado/D6, DSP e processos)");
    // kernel-rig v0: nenhum processo de usuario (nem menu, nem rig, nem shell).
    #[cfg(feature = "rig_kernel")]
    let mut running: Option<u64> = None;
    #[cfg(not(feature = "rig_kernel"))]
    let mut running = start_front(&mut front);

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
    // mais quer a CPU. Dorme em wfi, atualiza a barra de status a cada segundo
    // e, como um "init", reinicia o shell se ele terminar (comando `exit`).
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
            // Se o programa da frente terminar, abre o outro (menu <-> shell).
            if let Some(pid) = running {
                if !matches!(task::wait_status(pid), task::WaitStatus::Running) {
                    let old = front;
                    front = front.other();
                    println!("[kernel] {} encerrado: abrindo {}.", old.label(), front.program().1);
                    running = start_front(&mut front);
                }
            }
        }
    }
}

/// O programa da frente: o menu inicial (o aplicativo do sistema) ou, como
/// manutenção, o shell. Um sempre cobre a falta do outro.
#[derive(Clone, Copy, PartialEq)]
enum Front {
    Menu,
    Shell,
    /// O programa de `/autostart` (so no primeiro lugar da fila; depois dele vem o menu).
    Auto,
}

/// Le o `/autostart`: primeira linha util, "programa [argumentos]" (sem `/`, o programa e `/bin/<nome>`).
/// Devolve (caminho, nome, argumentos).
fn read_autostart() -> Option<(String, String, String)> {
    if cfg!(any(feature = "demo_nambench", feature = "demo_net", feature = "demo_update", feature = "demo_update_relatorio", feature = "demo_update_nuvem", feature = "demo_update_selftest", feature = "demo_update_tryboot", feature = "demo_update_report_on", feature = "demo_update_report_off", feature = "demo_update_coletar", feature = "demo_update_batimento", feature = "demo_update_vazao", feature = "demo_update_auto", feature = "demo_update_auto_em_dia", feature = "demo_update_lento", feature = "demo_update_coletar_lento", feature = "demo_update_range")) {
        return None;
    }
    // kernel-rig: sem /autostart o padrao e o rig (sempre liga nele).
    let data = match fs::read_file("/autostart") {
        Ok(d) => d,
        Err(_) if cfg!(feature = "rig_kernel") => b"rig lat=2.5".to_vec(),
        Err(_) => return None,
    };
    let text = core::str::from_utf8(&data).ok()?;
    let line = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let (cmd, args) = line.split_once(' ').unwrap_or((line, ""));
    let path = if cmd.starts_with('/') { String::from(cmd) } else { format!("/bin/{cmd}") };
    let name = String::from(path.rsplit('/').next().unwrap_or("app"));
    Some((path, name, String::from(args.trim())))
}

impl Front {
    fn other(self) -> Front {
        match self {
            // kernel-rig: nao ha menu; o rig e o shell se alternam (o shell e a saida de emergencia).
            Front::Menu | Front::Auto if cfg!(feature = "rig_kernel") => Front::Shell,
            Front::Shell if cfg!(feature = "rig_kernel") => Front::Auto,
            Front::Menu => Front::Shell,
            Front::Shell | Front::Auto => Front::Menu,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Front::Menu => "menu",
            Front::Shell => "shell",
            Front::Auto => "autostart",
        }
    }
    fn program(self) -> (&'static str, &'static str) {
        match self {
            // demo_nambench: o benchmark NAM toma o lugar do menu (testa no QEMU).
            Front::Menu if cfg!(feature = "demo_nambench") => ("/bin/nambench", "nambench"),
            // demo_net: o app de rede roda sozinho no lugar do menu (testa a pilha no QEMU virt).
            Front::Menu if cfg!(feature = "demo_net") => ("/bin/netdemo", "netdemo"),
            // demo_update: o app de atualizacao roda sozinho no lugar do menu (QEMU virt, servidor no PC).
            Front::Menu if cfg!(any(feature = "demo_update", feature = "demo_update_relatorio", feature = "demo_update_nuvem", feature = "demo_update_selftest", feature = "demo_update_tryboot", feature = "demo_update_report_on", feature = "demo_update_report_off", feature = "demo_update_coletar", feature = "demo_update_batimento", feature = "demo_update_vazao", feature = "demo_update_auto", feature = "demo_update_auto_em_dia", feature = "demo_update_lento", feature = "demo_update_coletar_lento", feature = "demo_update_range")) => ("/bin/update", "update"),
            Front::Menu | Front::Auto => ("/bin/home", "home"),
            Front::Shell => ("/bin/sh", "sh"),
        }
    }
}

/// Inicia o programa da frente (e, se não der, o outro). Retorna o pid.
fn start_front(front: &mut Front) -> Option<u64> {
    if *front == Front::Auto {
        if let Some((path, name, args)) = read_autostart() {
            match fs::read_file_limited(&path, fs::MAX_EXEC_BYTES).and_then(|img| task::spawn_user(&name, &img, args.as_bytes())) {
                Ok(pid) => {
                    println!("Sistema    : autostart: {path} {args}");
                    return Some(pid);
                }
                Err(e) => println!("Sistema    : autostart falhou ({path}): {e}"),
            }
        }
        *front = if cfg!(feature = "rig_kernel") { Front::Shell } else { Front::Menu };
    }
    for _ in 0..2 {
        let (path, name) = front.program();
        let args: &[u8] = if cfg!(feature = "demo_nambench") {
            b"n=20 nowait"
        } else if cfg!(feature = "demo_net") {
            b"selftest /dados/testes/rede http=10.0.2.2:8089/"
        } else if cfg!(feature = "demo_update_report_on") {
            b"report verbose report=on report_url=10.0.2.2:8090 pacote=900 resultado=OK"
        } else if cfg!(feature = "demo_update_report_off") {
            b"report verbose report_url=10.0.2.2:8090 pacote=900 resultado=OK"
        } else if cfg!(feature = "demo_update_range") {
            b"auto verbose url=10.0.2.2:8093 stage=- seg=2048"
        } else if cfg!(feature = "demo_update_lento") {
            b"auto gracioso prazo=10 verbose url=10.0.2.2:8092 stage=-"
        } else if cfg!(feature = "demo_update_coletar_lento") {
            b"coletar demo chave=chave-de-teste retorno_url=10.0.2.2:8092 prazo=10 verbose"
        } else if cfg!(feature = "demo_update_auto_em_dia") {
            b"auto verbose url=10.0.2.2:8090 stage=- instalado=900"
        } else if cfg!(feature = "demo_update_auto") {
            b"auto verbose url=10.0.2.2:8090 stage=-"
        } else if cfg!(feature = "demo_update_vazao") {
            b"vazao n=3 alvo=bin/hello verbose url=10.0.2.2:8093"
        } else if cfg!(feature = "demo_update_batimento") {
            b"batimento demo fim=OK chave=chave-de-teste retorno_url=10.0.2.2:8091 verbose"
        } else if cfg!(feature = "demo_update_coletar") {
            b"coletar demo chave=chave-de-teste retorno_url=10.0.2.2:8091 verbose"
        } else if cfg!(feature = "demo_update_tryboot") {
            b"tryboot-teste /dados/testes/update_tryboot verbose"
        } else if cfg!(feature = "demo_update_selftest") {
            b"selftest /dados/testes/update verbose url=10.0.2.2:8090"
        } else if cfg!(feature = "demo_update_nuvem") {
            b"apply verbose url=leanos-pkg.sergio-leal.workers.dev stage=-"
        } else if cfg!(feature = "demo_update_relatorio") {
            b"report-problema salvar nota=teste QEMU 10.0.2.15 dc:a6:32:12:ab:cd"
        } else if cfg!(feature = "demo_update") {
            b"apply verbose url=10.0.2.2:8090 stage=-"
        } else {
            b""
        };
        match fs::read_file_limited(path, fs::MAX_EXEC_BYTES).and_then(|img| task::spawn_user(name, &img, args)) {
            Ok(pid) => return Some(pid),
            Err(e) => {
                println!("Sistema    : falhou ao iniciar {path}: {e}");
                *front = front.other();
            }
        }
    }
    None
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
    // Plano de testes na tela: ha quanto tempo o passo atual nao avanca (pedido do usuario 2026-12-05 18:25). Na barra, que ja e
    // redesenhada a cada segundo: uma linha fixa, sem rolar a tela. Acima de 60 s vira "SEM PROGRESSO ha N min". Logo depois do
    // uptime: no fim da barra a 1280 px (QEMU) o texto era cortado.
    let passo = match console::step_status() {
        Some((i, n, s)) if s >= 60 => format!("  passo {i}/{n} SEM PROGRESSO ha {} min |", s / 60),
        Some((i, n, s)) => format!("  passo {i}/{n} ha {:02}:{:02} |", s / 60, s % 60),
        None => String::new(),
    };
    console::status(&format!(
        " LeanOS  {:02}:{:02}:{:02}{}  threads {}  RAM livre {} MiB  CPU{}",
        secs / 3600,
        secs / 60 % 60,
        secs % 60,
        passo,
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
