//! sh: o shell do LeanOS. Lê comandos do teclado e os executa.
//!
//! Comandos internos: help, ls, cd, pwd, cat, echo, ps, kill, info, uptime,
//! clear, reboot, poweroff, exit. Qualquer outro nome roda /BIN/<NOME>;
//! terminar a linha com '&' deixa o programa em segundo plano.
//! Teclas: Backspace apaga, setas cima/baixo navegam no histórico,
//! Ctrl+C cancela a linha, Ctrl+L limpa a tela.
#![no_std]
#![no_main]

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use ulib::{print, println};

ulib::entry!(main);

const LINE: usize = 128;
const HIST: usize = 8;

/// Texto de tamanho fixo (os programas ainda não têm heap).
#[derive(Clone, Copy)]
struct Str<const N: usize> {
    b: [u8; N],
    n: usize,
}

impl<const N: usize> Str<N> {
    const fn new() -> Self {
        Self { b: [0; N], n: 0 }
    }
    fn push(&mut self, s: &str) {
        for &c in s.as_bytes() {
            if self.n < N {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
    }
    fn pop_byte(&mut self) -> bool {
        if self.n > 0 {
            self.n -= 1;
            true
        } else {
            false
        }
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    fn clear(&mut self) {
        self.n = 0;
    }
}

struct Shell {
    cwd: Str<128>,
    history: [Str<LINE>; HIST],
    hist_count: usize,
}

const ICON_MENU: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/home.jpg"));
static DECK_READY: AtomicBool = AtomicBool::new(false);
static LAST_CHECK: AtomicU64 = AtomicU64::new(0);

/// Mantém o D6 mostrando a tecla "Menu" (ele pode ser ligado depois do boot).
fn deck_tick() {
    let now = ulib::uptime_ms();
    let last = LAST_CHECK.load(Ordering::Relaxed);
    if now.saturating_sub(last) < 1000 && last != 0 {
        return;
    }
    LAST_CHECK.store(now.max(1), Ordering::Relaxed);
    let present = ulib::deck_present();
    if present && !DECK_READY.load(Ordering::Relaxed) {
        ulib::deck_brightness(80);
        ulib::deck_clear();
        ulib::deck_image(0, ICON_MENU);
        ulib::deck_commit();
        DECK_READY.store(true, Ordering::Relaxed);
    } else if !present {
        DECK_READY.store(false, Ordering::Relaxed);
    }
}

/// Próxima tecla do teclado. A tecla Menu do D6 vira o código 0xFE (volta ao menu).
fn next_key() -> u8 {
    loop {
        deck_tick();
        if let Some(c) = ulib::try_getchar() {
            return c;
        }
        if let Some((0, true)) = ulib::deck_event() {
            return 0xFE;
        }
        ulib::sleep(10);
    }
}

fn main() {
    let mut sh = Shell { cwd: Str::new(), history: [Str::new(); HIST], hist_count: 0 };
    sh.cwd.push("/");
    while ulib::deck_event().is_some() {} // descarta toques que sobraram do menu
    println!();
    println!("LeanOS shell (pid {}). Digite 'help' para ver os comandos.", ulib::getpid());
    println!("Voltar ao menu: tecla Menu do D6 (sem o D6 ligado: comando exit).");
    loop {
        let line = sh.read_line();
        sh.execute(line.as_str());
    }
}

impl Shell {
    fn prompt(&self) {
        print!("leanos:{}$ ", self.cwd.as_str());
    }

    /// Lê uma linha do teclado, com edição e histórico.
    fn read_line(&mut self) -> Str<LINE> {
        let mut line = Str::<LINE>::new();
        let mut hist_pos = self.hist_count; // "depois do último" = linha nova
        self.prompt();
        loop {
            match next_key() {
                0xFE => ulib::exit(0), // tecla Menu do D6: volta ao menu inicial
                b'\n' => {
                    println!();
                    return line;
                }
                0x08 | 0x7F => {
                    if line.pop_byte() {
                        print!("\x08");
                    }
                }
                3 => {
                    // Ctrl+C: desiste da linha.
                    println!("^C");
                    line.clear();
                    return line;
                }
                12 => {
                    // Ctrl+L: limpa a tela e redesenha a linha.
                    print!("\x0c");
                    self.prompt();
                    print!("{}", line.as_str());
                }
                key @ (ulib::KEY_UP | ulib::KEY_DOWN) if self.hist_count > 0 => {
                    let oldest = self.hist_count.saturating_sub(HIST);
                    hist_pos = if key == ulib::KEY_UP {
                        hist_pos.saturating_sub(1).max(oldest)
                    } else {
                        (hist_pos + 1).min(self.hist_count)
                    };
                    // Apaga o que está na tela e mostra a linha do histórico.
                    for _ in 0..line.n {
                        print!("\x08");
                    }
                    line = if hist_pos < self.hist_count { self.history[hist_pos % HIST] } else { Str::new() };
                    print!("{}", line.as_str());
                }
                c if (b' '..0x7F).contains(&c) && line.n < LINE => {
                    line.push(core::str::from_utf8(&[c]).unwrap_or("?"));
                    print!("{}", c as char);
                }
                _ => {}
            }
        }
    }

    fn remember(&mut self, line: &str) {
        let mut s = Str::<LINE>::new();
        s.push(line);
        self.history[self.hist_count % HIST] = s;
        self.hist_count += 1;
    }

    /// Transforma um caminho (absoluto ou relativo ao diretório atual) em absoluto,
    /// resolvendo "." e "..".
    fn resolve(&self, path: &str) -> Str<128> {
        let mut out = Str::<128>::new();
        let full_rel = if path.starts_with('/') { "" } else { self.cwd.as_str() };
        for part in full_rel.split('/').chain(path.split('/')) {
            match part {
                "" | "." => {}
                ".." => {
                    // Remove o último componente.
                    while out.n > 0 && out.b[out.n - 1] != b'/' {
                        out.n -= 1;
                    }
                    out.pop_byte();
                }
                p => {
                    out.push("/");
                    out.push(p);
                }
            }
        }
        if out.n == 0 {
            out.push("/");
        }
        out
    }

    fn execute(&mut self, line: &str) {
        let mut line = line.trim();
        if line.is_empty() {
            return;
        }
        self.remember(line);
        let background = line.ends_with('&');
        if background {
            line = line.trim_end_matches('&').trim_end();
        }
        let (cmd, rest) = match line.split_once(' ') {
            Some((c, r)) => (c, r.trim()),
            None => (line, ""),
        };
        match cmd {
            "help" => help(),
            "ls" => {
                let dir = self.resolve(rest);
                ls(dir.as_str());
            }
            "cd" => {
                let dir = self.resolve(if rest.is_empty() { "/" } else { rest });
                let mut buf = [0u8; 16];
                if ulib::readdir(dir.as_str(), &mut buf).is_some() {
                    self.cwd = dir;
                } else {
                    println!("cd: {}: diretorio nao encontrado", dir.as_str());
                }
            }
            "pwd" => println!("{}", self.cwd.as_str()),
            "cat" => {
                if rest.is_empty() {
                    println!("uso: cat ARQUIVO");
                } else {
                    let path = self.resolve(rest);
                    cat(path.as_str());
                }
            }
            "echo" => println!("{rest}"),
            "ps" => {
                let mut buf = [0u8; 2048];
                print!("{}", ulib::ps(&mut buf));
            }
            "kill" => match rest.parse::<u64>() {
                Ok(pid) if ulib::kill(pid) => println!("processo {pid} morto"),
                Ok(pid) => println!("kill: nao foi possivel matar {pid}"),
                Err(_) => println!("uso: kill PID"),
            },
            "info" => {
                let mut buf = [0u8; 1024];
                print!("{}", ulib::sysinfo(&mut buf));
            }
            "dmesg" => {
                // Mensagens do kernel (boot, USB...). "dmesg 100" mostra mais linhas.
                let lines = rest.parse::<usize>().unwrap_or(40);
                static mut LOG: [u8; 16384] = [0; 16384];
                let buf = unsafe { &mut *(&raw mut LOG) };
                print!("{}", ulib::dmesg(buf, lines));
            }
            "lsusb" => {
                let mut buf = [0u8; 2048];
                print!("{}", ulib::usb_list(&mut buf));
            }
            "uptime" => {
                let s = ulib::uptime_ms() / 1000;
                println!("ligado ha {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
            }
            "clear" => print!("\x0c"),
            "reboot" => ulib::reboot(),
            "poweroff" => ulib::poweroff(),
            "exit" => {
                // A navegação entre aplicativos é pelo D6; sem ele o comando serve de plano B.
                if ulib::deck_present() {
                    println!("Use a tecla Menu do D6 para voltar ao menu.");
                } else {
                    ulib::exit(0)
                }
            }
            _ => self.run(cmd, rest, background),
        }
    }

    /// Roda um programa: "nome" vira /BIN/NOME; "algo/com/barra" é um caminho.
    fn run(&self, cmd: &str, args: &str, background: bool) {
        let path = if cmd.contains('/') {
            self.resolve(cmd)
        } else {
            let mut p = Str::<128>::new();
            p.push("/BIN/");
            p.push(cmd);
            p
        };
        let Some(pid) = ulib::spawn(path.as_str(), args) else {
            println!("{cmd}: comando nao encontrado (digite 'help')");
            return;
        };
        if background {
            println!("[{pid}] {cmd} em segundo plano");
            return;
        }
        match ulib::wait(pid) {
            Some(0) | None => {}
            Some(-9) => println!("[{cmd} foi morto]"),
            Some(code) => println!("[{cmd} terminou com codigo {code}]"),
        }
    }
}

fn help() {
    println!("Comandos:");
    println!("  ls [DIR]      lista um diretorio        cd [DIR]     muda de diretorio");
    println!("  pwd           mostra o diretorio atual  cat ARQ      mostra um arquivo");
    println!("  echo TEXTO    repete o texto            clear        limpa a tela");
    println!("  ps            lista os processos        kill PID     mata um processo");
    println!("  info          informacoes do sistema    uptime       tempo ligado");
    println!("  reboot        reinicia                  poweroff     desliga");
    println!("  lsusb         lista os dispositivos USB dmesg [N]    mensagens do kernel (boot, USB)");
    println!("  exit          volta ao menu (so sem o D6; com o D6 use a tecla Menu)");
    println!("Programas em /BIN: midimon (MIDI ao vivo), deck (painel D6), hello, spin, eco, ls, cat.");
    println!("Teclas: setas = historico, Ctrl+C = cancela linha, Ctrl+L = limpa tela.");
}

fn ls(dir: &str) {
    let mut buf = [0u8; 2048];
    let Some(text) = ulib::readdir(dir, &mut buf) else {
        println!("ls: {dir}: diretorio nao encontrado");
        return;
    };
    // Até 5 nomes por linha, em colunas de 16.
    let mut col = 0;
    for name in text.lines() {
        print!("{name:<16}");
        col += 1;
        if col == 5 {
            println!();
            col = 0;
        }
    }
    if col != 0 {
        println!();
    }
}

fn cat(path: &str) {
    static mut BUF: [u8; 16384] = [0; 16384];
    let buf = unsafe { &mut *(&raw mut BUF) };
    match ulib::read_file(path, buf) {
        Some(n) => match core::str::from_utf8(&buf[..n]) {
            Ok(text) => {
                // Escreve em pedaços (o write do kernel aceita até 4 KiB por vez),
                // sem cortar um caractere UTF-8 no meio.
                let mut start = 0;
                while start < text.len() {
                    let mut end = (start + 1024).min(text.len());
                    while !text.is_char_boundary(end) {
                        end -= 1;
                    }
                    print!("{}", &text[start..end]);
                    start = end;
                }
                if !text.ends_with('\n') {
                    println!();
                }
            }
            Err(_) => println!("cat: {path}: arquivo binario ({n} bytes)"),
        },
        None => println!("cat: {path}: arquivo nao encontrado"),
    }
}
