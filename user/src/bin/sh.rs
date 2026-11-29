//! sh: o shell do LeanOS. Lê comandos do teclado e os executa.
//!
//! Comandos internos: help, ls, cd, pwd, cat, echo, ps, kill, info, uptime,
//! clear, reboot, poweroff, exit. Qualquer outro nome roda /BIN/<NOME>;
//! terminar a linha com '&' deixa o programa em segundo plano.
//! Teclas: Backspace apaga, setas cima/baixo navegam no histórico,
//! Ctrl+C cancela a linha, Ctrl+L limpa a tela.
#![no_std]
#![no_main]

use ulib::app::{self, Deck};
use ulib::state::{StateReader, StateWriter};
use ulib::text::Text;
use ulib::{print, println};

ulib::entry!(main);

const LINE: usize = 128;
const HIST: usize = 8;

struct Shell {
    cwd: Text<128>,
    history: [Text<LINE>; HIST],
    hist_count: usize,
    deck: Deck,
}

/// Próxima tecla do teclado. A tecla Menu do D6 (padrão do framework) vira o código 0xFE.
fn next_key(deck: &mut Deck) -> u8 {
    loop {
        deck.tick(|| app::show_icons(&[(app::MENU_POS, app::ICON_MENU)]));
        if let Some(c) = ulib::try_getchar() {
            // F-tecla = tecla do D6 de mesmo número: a do Menu (F15, Shift+F3) volta ao menu.
            match app::fkey_pos(c) {
                Some(p) if p == app::MENU_POS => return 0xFE,
                Some(_) => continue,
                None => {}
            }
            return c;
        }
        if deck.press() == Some(app::MENU_POS) {
            return 0xFE;
        }
        ulib::sleep(10);
    }
}

fn main() {
    let mut sh = Shell { cwd: Text::new(), history: [Text::new(); HIST], hist_count: 0, deck: Deck::new() };
    sh.cwd.push_str("/");
    ulib::state::load(STATE_VERSION, |r| sh.load_state(r));
    println!();
    println!("LeanOS shell (pid {}). Digite 'help' para ver os comandos.", ulib::getpid());
    println!("Voltar ao menu: tecla Menu do D6 (sem o D6 ligado: comando exit).");
    loop {
        let line = sh.read_line();
        sh.execute(line.as_str());
    }
}

const STATE_VERSION: u32 = 1;

impl Shell {
    /// Pasta atual e histórico de comandos: o shell reabre como foi deixado.
    fn load_state(&mut self, r: &mut StateReader) {
        let cwd = Text::<128>::from_str(r.get_str());
        let n = (r.get_u8() as usize).min(HIST);
        let mut history = [Text::new(); HIST];
        for h in history.iter_mut().take(n) {
            *h = Text::from_str(r.get_str());
        }
        if !r.failed() && cwd.as_str().starts_with('/') {
            self.cwd = cwd;
            self.history = history;
            self.hist_count = n;
        }
    }

    fn save_state(&self) {
        ulib::state::save(STATE_VERSION, |w: &mut StateWriter| {
            w.put_str(self.cwd.as_str());
            let n = self.hist_count.min(HIST);
            w.put_u8(n as u8);
            for h in &self.history[..n] {
                w.put_str(h.as_str());
            }
        });
    }

    fn prompt(&self) {
        print!("leanos:{}$ ", self.cwd.as_str());
    }

    /// Lê uma linha do teclado, com edição e histórico.
    fn read_line(&mut self) -> Text<LINE> {
        let mut line = Text::<LINE>::new();
        let mut hist_pos = self.hist_count; // "depois do último" = linha nova
        self.prompt();
        loop {
            match next_key(&mut self.deck) {
                0xFE => {
                    // tecla Menu do D6: volta ao menu inicial
                    self.save_state();
                    ulib::exit(0)
                }
                b'\n' => {
                    println!();
                    return line;
                }
                0x08 | 0x7F => {
                    if line.pop() {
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
                    for _ in 0..line.len() {
                        print!("\x08");
                    }
                    line = if hist_pos < self.hist_count { self.history[hist_pos % HIST] } else { Text::new() };
                    print!("{}", line.as_str());
                }
                c if (b' '..0x7F).contains(&c) && line.len() < LINE => {
                    line.push_str(core::str::from_utf8(&[c]).unwrap_or("?"));
                    print!("{}", c as char);
                }
                _ => {}
            }
        }
    }

    fn remember(&mut self, line: &str) {
        let mut s = Text::<LINE>::new();
        s.push_str(line);
        self.history[self.hist_count % HIST] = s;
        self.hist_count += 1;
    }

    /// Transforma um caminho (absoluto ou relativo ao diretório atual) em absoluto,
    /// resolvendo "." e "..".
    fn resolve(&self, path: &str) -> Text<128> {
        let mut out = Text::<128>::new();
        let full_rel = if path.starts_with('/') { "" } else { self.cwd.as_str() };
        for part in full_rel.split('/').chain(path.split('/')) {
            match part {
                "" | "." => {}
                ".." => {
                    // Remove o último componente.
                    while out.as_bytes().last().is_some_and(|&c| c != b'/') {
                        out.pop();
                    }
                    out.pop();
                }
                p => {
                    out.push_str("/");
                    out.push_str(p);
                }
            }
        }
        if out.is_empty() {
            out.push_str("/");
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
            "audio" => {
                // audio [segundos] [hz]: senoide pela saida USB; "audio info": estado do fluxo.
                let mut it = rest.split(' ').filter(|t| !t.is_empty());
                match it.next() {
                    Some("info") => ulib::audio::info(),
                    first => {
                        let secs = first.and_then(|t| t.parse::<u64>().ok()).unwrap_or(5);
                        let hz = it.next().and_then(|t| t.parse::<u64>().ok()).unwrap_or(440);
                        ulib::audio::tone(secs, hz);
                    }
                }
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
                self.save_state();
                ulib::exit(0)
            }
            _ => self.run(cmd, rest, background),
        }
    }

    /// Roda um programa: "nome" vira /BIN/NOME; "algo/com/barra" é um caminho.
    fn run(&self, cmd: &str, args: &str, background: bool) {
        let path = if cmd.contains('/') {
            self.resolve(cmd)
        } else {
            let mut p = Text::<128>::new();
            p.push_str("/BIN/");
            p.push_str(cmd);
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
    println!("  audio [S] [HZ] toca uma senoide pela saida USB (S segundos, HZ Hz); audio info = estado");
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
