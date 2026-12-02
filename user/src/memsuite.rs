//! ulib::memsuite: roteiro de teste de MEMÓRIA (sessão gfx, docs/MEMORIA.md): `<app> memsuite <pasta>`.
//! Mede quanto de RAM cada app do pacote usa (pico enquanto roda, resíduo depois que sai, pico do heap do kernel,
//! threads) abrindo cada um em modo de autoteste, soma os picos (pior caso: todos abertos ao mesmo tempo), e calcula se
//! o LeanOS cabe em 1 GiB e em 2 GiB. Grava `<pasta>/resultado.txt` (formato docs/TESTES.md). Dura ~30 s.
//!
//! A medida é a RAM livre do kernel (`ulib::stats`) lida a cada 50 ms enquanto o app roda: inclui tudo o que o app
//! pede ao kernel (páginas do programa, pilhas, buffers, tabelas de página, pilhas de kernel das threads). Um pico
//! mais curto que 50 ms pode escapar: por isso a conta final soma uma margem.

use crate::text::Text;
use crate::{fs, kill, sleep, spawn, stats, uptime_ms};
use core::fmt::Write;

/// Apps medidos: (nome, usa `teste` do framework). Os que não usam `app::run` são mortos depois de 2,5 s.
const APPS: [(&str, bool); 10] = [
    ("calc", true),
    ("fc", true),
    ("midimon", true),
    ("gfxdemo", true),
    ("showcase", true),
    ("sysmon", true),
    ("espectro", true),
    ("raytrace", true),
    ("netdemo", true),
    ("sh", false),
];

/// RAM utilizável estimada de um Pi com 1 GiB e com 2 GiB (MiB): a região baixa do Pi de 1 GiB é de 1012 MiB, menos as
/// reservas do firmware e o framebuffer/CMA (estimativa conservadora de 40 MiB).
const CAP_1G_MIB: u64 = 1012 - 40;
const CAP_2G_MIB: u64 = 2036 - 40;
/// Margem de segurança da conta (fragmentação, picos curtos, buffers dos drivers).
const MARGIN_MIB: u64 = 64;

struct Out {
    t: Text<7168>,
    ok: u32,
    fail: u32,
}

impl Out {
    fn info(&mut self, name: &str, v: core::fmt::Arguments) {
        let _ = writeln!(self.t, "INFO {name}: {v}");
    }
    fn check(&mut self, name: &str, ok: bool, why: core::fmt::Arguments) {
        if ok {
            let _ = writeln!(self.t, "OK {name}");
            self.ok += 1;
        } else {
            let _ = writeln!(self.t, "FALHA {name}: {why}");
            self.fail += 1;
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Meas {
    ran: bool,
    peak_kib: u64,
    heap_kib: u64,
    threads: u32,
    residue_kib: i64,
}

fn free_kib() -> u64 {
    stats::read().map_or(0, |s| s.ram_free_kib)
}

/// Roda `name` e mede o pico de RAM enquanto ele vive.
fn measure(name: &str, framework: bool) -> Meas {
    sleep(300); // deixa a memória do app anterior ser devolvida
    let Some(base) = stats::read() else { return Meas::default() };
    let mut path = Text::<32>::new();
    let _ = write!(path, "/bin/{name}");
    let mut args = Text::<96>::new();
    if framework {
        let _ = write!(args, "teste /mem_{name}.txt gfx ms=1500");
    }
    let Some(pid) = spawn(path.as_str(), args.as_str()) else { return Meas::default() };
    let t0 = uptime_ms();
    let (mut min_free, mut max_heap, mut max_thr) = (base.ram_free_kib, base.heap_used_kib, base.threads);
    let limit = if framework { 12_000 } else { 2_500 };
    loop {
        if let Some(s) = stats::read() {
            min_free = min_free.min(s.ram_free_kib);
            max_heap = max_heap.max(s.heap_used_kib);
            max_thr = max_thr.max(s.threads);
        }
        let r = crate::syscall(crate::sys::WAIT, pid, 0);
        if r != u64::MAX - 1 {
            break; // terminou
        }
        if uptime_ms().saturating_sub(t0) > limit {
            kill(pid);
            let _ = crate::wait(pid);
            break;
        }
        sleep(50);
    }
    sleep(300);
    let after = free_kib();
    Meas {
        ran: true,
        peak_kib: base.ram_free_kib.saturating_sub(min_free),
        heap_kib: max_heap.saturating_sub(base.heap_used_kib),
        threads: max_thr,
        residue_kib: base.ram_free_kib as i64 - after as i64,
    }
}

fn mib(kib: u64) -> u64 {
    kib.div_ceil(1024)
}

pub fn run(dir: &str) -> ! {
    let mut o = Out { t: Text::new(), ok: 0, fail: 0 };
    let _ = writeln!(o.t, "INFO versao: {}", crate::hud::VERSION);
    let Some(boot) = stats::read() else {
        o.check("stats", false, format_args!("syscall stats indisponivel"));
        finish(dir, o)
    };
    // A biblioteca /lib/gfx fica residente no kernel depois da primeira vez (modelo compartilhado): carrega e fecha aqui
    // para não contar como "vazamento" do primeiro app gráfico, e informa quanto ela custa.
    let screen = match crate::gfx::Gfx::open() {
        Ok(g) => Some((g.width as u64, g.height as u64)),
        Err(_) => None,
    };
    sleep(300);
    let Some(s0) = stats::read() else { finish(dir, o) };
    o.info("biblioteca_gfx", format_args!("carregar e fechar a /lib/gfx custou {} KiB de RAM (fica residente; inclui o buffer do processo de teste)", boot.ram_free_kib.saturating_sub(s0.ram_free_kib)));
    // Em telas menores que 1080p os buffers dos apps gráficos crescem na proporção dos pixels: o pico é corrigido.
    let scale_1080 = match screen {
        Some((w, h)) if w * h > 0 && w * h < 1920 * 1080 => (1920 * 1080 * 100) / (w * h),
        _ => 100,
    };
    o.info("tela", format_args!("{}x{} (fator para 1080p dos apps graficos: {}.{:02})", screen.map_or(0, |s| s.0), screen.map_or(0, |s| s.1), scale_1080 / 100, scale_1080 % 100));
    let used0 = s0.ram_total_kib.saturating_sub(s0.ram_free_kib);
    o.info("ram_total", format_args!("{} MiB", mib(s0.ram_total_kib)));
    o.info("ram_livre_agora", format_args!("{} MiB (usado {} MiB = kernel + menu + este processo)", mib(s0.ram_free_kib), mib(used0)));
    o.info(
        "heap_kernel",
        format_args!("{} KiB em uso de {} KiB ({} KiB livres)", s0.heap_used_kib, s0.heap_used_kib + s0.heap_free_kib, s0.heap_free_kib),
    );

    // Cache de arquivos / exFAT: ler um arquivo grande e listar /dados mexe no heap do kernel?
    let h0 = stats::read().map_or(0, |s| s.heap_used_kib);
    let mut buf = [0u8; 4096];
    let mut lido = 0u64;
    if let Some(mut f) = fs::Reader::open("/bin/showcase") {
        while let Some(n) = f.read(&mut buf) {
            if n == 0 {
                break;
            }
            lido += n as u64;
        }
    }
    let dados = fs::stat("/dados").is_some();
    if dados {
        let mut lb = [0u8; 2048];
        let _ = fs::list("/dados", &mut lb);
    }
    let h1 = stats::read().map_or(0, |s| s.heap_used_kib);
    o.info(
        "cache_arquivos",
        format_args!("ler {} KiB da FAT{} mudou o heap em {} KiB", lido / 1024, if dados { " e listar /dados (exFAT)" } else { " (sem /dados montado)" }, h1 as i64 - h0 as i64),
    );

    let (mut worst, mut worst_name, mut sum) = (0u64, "", 0u64);
    let (mut heap_peak, mut thr_peak) = (s0.heap_used_kib, s0.threads);
    for (name, fw) in APPS {
        let m = measure(name, fw);
        if !m.ran {
            o.info(name, format_args!("app fora do pacote"));
            continue;
        }
        let mut label = Text::<24>::new();
        let _ = write!(label, "mem_{name}");
        o.info(
            label.as_str(),
            format_args!("pico {} KiB ({} MiB), heap do kernel +{} KiB, threads {}, residuo apos sair {} KiB", m.peak_kib, mib(m.peak_kib), m.heap_kib, m.threads, m.residue_kib),
        );
        let mut chk = Text::<32>::new();
        let _ = write!(chk, "sem_vazamento_{name}");
        o.check(chk.as_str(), m.residue_kib < 1024, format_args!("{} KiB nao voltaram depois que o app saiu", m.residue_kib));
        let is_gfx = matches!(name, "gfxdemo" | "showcase" | "sysmon" | "espectro" | "raytrace");
        let peak = if is_gfx { m.peak_kib * scale_1080 / 100 } else { m.peak_kib };
        if is_gfx && scale_1080 > 100 {
            o.info("mem_1080p", format_args!("{name}: pico corrigido para 1080p = {} KiB ({} MiB)", peak, mib(peak)));
        }
        sum += peak;
        if peak > worst {
            worst = peak;
            worst_name = name;
        }
        heap_peak = heap_peak.max(s0.heap_used_kib + m.heap_kib);
        thr_peak = thr_peak.max(m.threads);
    }

    // Dados dos modelos/plugins (memória de trabalho do rig, só informativo): tamanho dos arquivos.
    for path in ["/plugins/nam.plg", "/plugins/ir.plg", "/plugins/gain.plg", "/lib/gfx", "/lib/net"] {
        if let Some((sz, _)) = fs::stat(path) {
            o.info("arquivo", format_args!("{path} {} KiB (a memoria de trabalho e pelo menos o tamanho do arquivo)", sz / 1024));
        }
    }
    for dir_path in ["/rig", "/pb"] {
        let mut lb = [0u8; 512];
        if let Some(names) = fs::list(dir_path, &mut lb) {
            for n in names.lines().take(4) {
                let mut p = Text::<80>::new();
                let _ = write!(p, "{}/{}", dir_path, n.trim_end_matches('/'));
                if let Some((sz, d)) = fs::stat(p.as_str()) {
                    if !d {
                        o.info("arquivo", format_args!("{} {} KiB (modelo/pacote do rig: carregado inteiro na RAM)", p.as_str(), sz / 1024));
                    }
                }
            }
        }
    }

    // Contas.
    let heap_total = s0.heap_used_kib + s0.heap_free_kib;
    o.info("heap_kernel_pico", format_args!("{} KiB de {} KiB do heap do kernel", heap_peak, heap_total));
    o.info("threads_pico", format_args!("{thr_peak} (cada thread: 16 KiB de pilha de kernel + a pilha de usuario do programa; ja contados nos picos)"));
    o.info("pior_app", format_args!("{} com {} MiB", worst_name, mib(worst)));
    o.info("soma_de_todos", format_args!("{} MiB (todos abertos ao mesmo tempo: pior caso, so teorico, o menu abre um por vez)", mib(sum)));
    let used_mib = mib(used0);
    let need_one = used_mib + mib(worst) + MARGIN_MIB;
    let need_all = used_mib + mib(sum) + MARGIN_MIB;
    o.info("conta_um_app", format_args!("usado agora {used_mib} MiB + pior app {} MiB + margem {MARGIN_MIB} MiB = {need_one} MiB", mib(worst)));
    o.info("conta_todos", format_args!("usado agora {used_mib} MiB + soma {} MiB + margem {MARGIN_MIB} MiB = {need_all} MiB", mib(sum)));
    o.info("capacidade", format_args!("1 GiB: ~{CAP_1G_MIB} MiB uteis (regiao baixa 1012 MiB - 40 MiB de firmware/framebuffer); 2 GiB: ~{CAP_2G_MIB} MiB"));
    let v = |need: u64, cap: u64| if need <= cap { "SIM" } else { "NAO" };
    o.info("veredito_1GiB", format_args!("{} com um app por vez ({} de {} MiB); {} com todos abertos ({} de {} MiB)", v(need_one, CAP_1G_MIB), need_one, CAP_1G_MIB, v(need_all, CAP_1G_MIB), need_all, CAP_1G_MIB));
    o.info("veredito_2GiB", format_args!("{} com um app por vez ({} de {} MiB); {} com todos abertos ({} de {} MiB)", v(need_one, CAP_2G_MIB), need_one, CAP_2G_MIB, v(need_all, CAP_2G_MIB), need_all, CAP_2G_MIB));
    o.check("heap_dentro_do_limite", heap_peak < heap_total, format_args!("heap do kernel estourou"));
    finish(dir, o)
}

fn finish(dir: &str, o: Out) -> ! {
    let total = o.ok + o.fail;
    let verdict = if o.fail > 0 {
        "FALHA"
    } else if total == 0 {
        "PARCIAL"
    } else {
        "OK"
    };
    let mut res = Text::<7600>::new();
    let _ = writeln!(res, "RESULTADO mem {} {}/{}", verdict, o.ok, total);
    res.push_str(o.t.as_str());
    let mut path = Text::<96>::new();
    let _ = write!(path, "{dir}/resultado.txt");
    let wrote = fs::write(path.as_str(), res.as_str().as_bytes());
    crate::print!("{}", res.as_str());
    if !wrote {
        crate::println!("[memsuite] nao consegui gravar {}", path.as_str());
    }
    crate::exit(0)
}
