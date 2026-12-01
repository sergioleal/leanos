//! ulib::gfxsuite: o roteiro de testes automáticos da sessão gfx (docs/TESTES.md), embutido em todo app: rode
//! `<qualquer app gráfico> suite <pasta>` (o `sdcard/files/testes/gfx/teste.sh` faz isso). Ele:
//!   1. confere a biblioteca /lib/gfx (abre, tamanho da tela, buffer, velocidade de desenho e de envio à tela);
//!   2. roda cada app gráfico presente em /bin em modo autoteste (`<app> teste <pasta>/<app>.txt gfx`, ~4 s cada),
//!      com limite de tempo, e junta o que cada um mediu e conferiu;
//!   3. confere que a memória voltou depois que os apps saíram (endereçamentos liberados);
//!   4. grava `<pasta>/resultado.txt` (1ª linha `RESULTADO gfx OK|FALHA|PARCIAL passou/total`).
//! Apps ausentes do pacote viram `INFO` (não `FALHA`). Dura ~25 s.

use crate::gfx::Gfx;
use crate::text::Text;
use crate::{fs, kill, spawn, stats, uptime_ms, wait};
use core::fmt::Write;

/// Apps gráficos testados (em /bin) e se exigem modo gráfico.
const APPS: [&str; 5] = ["showcase", "sysmon", "gfxdemo", "espectro", "raytrace"];
/// Tempo máximo de cada app (o autoteste dura ~4 s; passou disso, travou).
const APP_TIMEOUT_MS: u64 = 20_000;

struct Out {
    t: Text<7168>,
    ok: u32,
    fail: u32,
}

impl Out {
    fn ok(&mut self, name: &str) {
        let _ = writeln!(self.t, "OK {name}");
        self.ok += 1;
    }
    fn fail(&mut self, name: &str, why: core::fmt::Arguments) {
        let _ = writeln!(self.t, "FALHA {name}: {why}");
        self.fail += 1;
    }
    fn info(&mut self, name: &str, v: core::fmt::Arguments) {
        let _ = writeln!(self.t, "INFO {name}: {v}");
    }
    fn check(&mut self, name: &str, ok: bool, why: core::fmt::Arguments) {
        if ok {
            self.ok(name)
        } else {
            self.fail(name, why)
        }
    }
    /// Junta um arquivo de resultado de um app (linhas OK/FALHA/INFO) contando as verificações.
    fn merge(&mut self, path: &str) -> bool {
        let mut buf = [0u8; 2048];
        let Some(n) = fs::read_at(path, 0, &mut buf) else { return false };
        let Ok(s) = core::str::from_utf8(&buf[..n]) else { return false };
        for line in s.lines() {
            if line.starts_with("OK ") {
                self.ok += 1;
            } else if line.starts_with("FALHA ") {
                self.fail += 1;
            } else if !line.starts_with("INFO ") {
                continue;
            }
            let _ = writeln!(self.t, "{line}");
        }
        true
    }
}

fn lib_checks(o: &mut Out) {
    match Gfx::open() {
        Err(e) => o.fail("lib_gfx_abre", format_args!("{e}")),
        Ok(mut g) => {
            o.ok("lib_gfx_abre");
            let (w, h) = (g.width as usize, g.height as usize);
            o.info("tela", format_args!("{w}x{h}"));
            o.check("tela_plausivel", w >= 640 && h >= 480, format_args!("{w}x{h} e pequena demais"));
            o.check("buffer_do_tamanho_da_tela", g.buffer().len() == w * h, format_args!("buffer de {} pixels para {w}x{h}", g.buffer().len()));
            // Desenho e envio à tela: 12 quadros inteiros e 40 retângulos pequenos.
            let t0 = uptime_ms();
            for i in 0..12u32 {
                g.clear(0x202020 + i * 0x0A0A0A);
                g.present();
            }
            let full = uptime_ms().saturating_sub(t0).max(1);
            let t1 = uptime_ms();
            for i in 0..40u32 {
                g.fill_rect(100 + i as i32, 100, 120, 120, 0x203040 + i);
                g.present();
            }
            let part = uptime_ms().saturating_sub(t1).max(1);
            o.info("present_tela_cheia", format_args!("{} ms por quadro ({} fps)", full / 12, 12_000 / full));
            o.info("present_retangulo", format_args!("{} ms cada (120x120)", part / 40));
            o.check("present_nao_trava", full < 12_000, format_args!("12 quadros levaram {full} ms"));
            g.text(10, 10, 2, "teste gfx", 0xFFFFFF, 0);
            g.present();
        } // fechar o modo grafico aqui
    }
}

enum Run {
    Absent,
    Hung,
    Code(i64),
}

/// Roda o app em autoteste e espera (com limite).
fn run_app(name: &str, dir: &str) -> Run {
    let mut path = Text::<32>::new();
    let _ = write!(path, "/bin/{name}");
    let mut args = Text::<96>::new();
    let _ = write!(args, "teste {dir}/{name}.txt gfx");
    let Some(pid) = spawn(path.as_str(), args.as_str()) else { return Run::Absent };
    let t0 = uptime_ms();
    loop {
        // wait sem bloquear: RUNNING = u64::MAX - 1 ainda roda; ERR = u64::MAX pid desconhecido.
        let r = crate::syscall(crate::sys::WAIT, pid, 0);
        match r {
            u64::MAX => return Run::Hung,
            r if r != u64::MAX - 1 => return Run::Code(r as i64),
            _ => {
                if uptime_ms().saturating_sub(t0) > APP_TIMEOUT_MS {
                    kill(pid);
                    let _ = wait(pid);
                    return Run::Hung;
                }
                crate::sleep(100);
            }
        }
    }
}

/// Roteiro completo; grava `<dir>/resultado.txt` e sai.
pub fn run(dir: &str) -> ! {
    let mut o = Out { t: Text::new(), ok: 0, fail: 0 };
    let _ = writeln!(o.t, "INFO versao: {}", crate::hud::VERSION);
    lib_checks(&mut o);
    let ram0 = stats::read().map_or(0, |s| s.ram_free_kib);
    for app in APPS {
        let mut name = Text::<40>::new();
        let _ = write!(name, "app_{app}");
        match run_app(app, dir) {
            Run::Absent => {
                o.info(app, format_args!("app fora do pacote (ponha numa tecla do D6 para testar)"));
                continue;
            }
            Run::Hung => o.fail(name.as_str(), format_args!("nao terminou em {} s (travou?)", APP_TIMEOUT_MS / 1000)),
            Run::Code(0) => o.ok(name.as_str()),
            Run::Code(c) => o.fail(name.as_str(), format_args!("terminou com {c} falha(s) no proprio autoteste")),
        }
        let mut file = Text::<96>::new();
        let _ = write!(file, "{dir}/{app}.txt");
        if !o.merge(file.as_str()) {
            o.info(app, format_args!("sem arquivo de resultado ({})", file.as_str()));
        }
    }
    if let (Some(s), true) = (stats::read(), ram0 > 0) {
        let lost = ram0.saturating_sub(s.ram_free_kib);
        o.info("ram_livre", format_args!("antes dos apps {} KiB, depois {} KiB (threads {})", ram0, s.ram_free_kib, s.threads));
        o.check("memoria_devolvida", lost < 2048, format_args!("{lost} KiB a menos depois que os apps sairam (vazamento de enderecamento?)"));
    }
    let total = o.ok + o.fail;
    let verdict = if o.fail > 0 {
        "FALHA"
    } else if total == 0 {
        "PARCIAL"
    } else {
        "OK"
    };
    let mut res = Text::<7600>::new();
    let _ = writeln!(res, "RESULTADO gfx {} {}/{}", verdict, o.ok, total);
    res.push_str(o.t.as_str());
    let mut path = Text::<96>::new();
    let _ = write!(path, "{dir}/resultado.txt");
    let wrote = fs::write(path.as_str(), res.as_str().as_bytes());
    crate::print!("{}", res.as_str());
    if !wrote {
        crate::println!("[gfxsuite] nao consegui gravar {}", path.as_str());
    }
    crate::exit(0)
}
