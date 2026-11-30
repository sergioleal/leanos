//! sh: o shell do LeanOS. Lê comandos do teclado e os executa.
//!
//! Comandos internos: help, ls, cd, pwd, cat, echo, ps, kill, info, dmesg, audio, lsusb, uptime,
//! clear, reboot, poweroff, exit e os da linguagem (set, unset, env, source, test, for, sleep,
//! read, true, false). Qualquer outro nome roda /BIN/<NOME> (ou NOME.SH, um script);
//! terminar a linha com '&' deixa o programa em segundo plano.
//!
//! Linguagem: variáveis (`NOME=valor`, `$NOME`, `${NOME}`, `$?`, `$#`, `$0..$9`, `$PWD`), aspas
//! (`'literal'`, `"com $variaveis"`, `\` escapa), comandos separados por `;`, `&&` e `||`,
//! `test`, `for V in a b c do comando` (numa linha) e scripts (`source ARQ args` ou `ARQ.SH`).
//! Na primeira abertura depois do boot roda o /INIT.SH, se existir.
//! Teclas: Tab completa (comandos, arquivos, variáveis; Tab de novo lista), Backspace apaga,
//! setas cima/baixo navegam no histórico, Ctrl+C cancela a linha (e interrompe um script),
//! Ctrl+L limpa a tela.
#![no_std]
#![no_main]

use ulib::app::{self, Deck};
use ulib::state::{StateReader, StateWriter};
use ulib::text::Text;
use ulib::util::starts_with_ci;
use ulib::{print, println};

ulib::entry!(main);

const LINE: usize = 128;
const HIST: usize = 8;
const MAX_VARS: usize = 24;
/// Scripts dentro de scripts (e `for` dentro de `for`): limite de profundidade.
const DEPTH_MAX: usize = 4;
/// Tamanho máximo de um script.
const SCRIPT_MAX: usize = 4096;
const STATE_VERSION: u32 = 2;

/// Comandos internos (Tab os completa).
const BUILTINS: [&str; 27] = [
    "help", "ls", "cd", "pwd", "cat", "echo", "ps", "kill", "info", "dmesg", "audio", "lsusb", "uptime", "clear",
    "reboot", "poweroff", "exit", "set", "unset", "env", "source", "test", "true", "false", "sleep", "read", "for",
];

#[derive(Clone, Copy)]
struct Var {
    name: Text<12>,
    value: Text<64>,
}

const NO_VAR: Var = Var { name: Text::new(), value: Text::new() };

#[derive(Clone, Copy, PartialEq)]
enum Flow {
    Next,
    Exit(i32),
}

/// O que liga um comando ao seguinte.
#[derive(Clone, Copy, PartialEq)]
enum Op {
    Always,
    And,
    Or,
    End,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Var,
    Command,
    Path,
}

struct Shell {
    cwd: Text<128>,
    history: [Text<LINE>; HIST],
    hist_count: usize,
    deck: Deck,
    vars: [Var; MAX_VARS],
    nvars: usize,
    /// Argumentos do script em execução: $0 = o script, $1.. = argumentos.
    args: [Text<48>; 10],
    nargs: usize,
    /// Código de saída do último comando ($?).
    status: i32,
    depth: usize,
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
    let mut sh = Shell::new();
    let restored = ulib::state::load(STATE_VERSION, |r| sh.load_state(r));
    println!();
    println!("LeanOS shell (pid {}). Digite 'help' para ver os comandos.", ulib::getpid());
    println!("Voltar ao menu: tecla Menu do D6 (S-F3, ou o comando exit).");
    // Primeira abertura depois do boot: roda o /INIT.SH (se existir) para montar o ambiente.
    if !restored && ulib::fs::stat("/INIT.SH").is_some() {
        sh.run_script("/INIT.SH", "");
    }
    loop {
        let line = sh.edit_line(true, "");
        if let Flow::Exit(_) = sh.execute(line.as_str()) {
            sh.save_state();
            ulib::exit(0)
        }
    }
}

fn valid_name(n: &str) -> bool {
    let mut it = n.bytes();
    matches!(it.next(), Some(c) if c.is_ascii_alphabetic() || c == b'_')
        && n.len() <= 12
        && it.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

fn lower(s: &str) -> Text<16> {
    let mut t = Text::<16>::new();
    for c in s.chars() {
        let mut b = [0u8; 4];
        t.push_str(c.to_ascii_lowercase().encode_utf8(&mut b));
    }
    t
}

/// Pega o próximo comando simples (até `;`, `&&` ou `||` fora de aspas). Retorna (comando, o que o
/// liga ao seguinte, resto). Um `for` leva a linha inteira (o corpo dele pode ter `;`).
fn split_command(s: &str) -> (&str, Op, &str) {
    if s.trim_start().starts_with("for ") {
        return (s, Op::End, "");
    }
    let b = s.as_bytes();
    let (mut quote, mut i) = (0u8, 0usize);
    while i < b.len() {
        let c = b[i];
        if quote != 0 {
            if c == quote {
                quote = 0;
            } else if c == b'\\' && quote == b'"' {
                i += 1;
            }
        } else {
            match c {
                b'\'' | b'"' => quote = c,
                b'\\' => i += 1,
                b';' => return (&s[..i], Op::Always, &s[i + 1..]),
                b'&' if b.get(i + 1) == Some(&b'&') => return (&s[..i], Op::And, &s[i + 2..]),
                b'|' if b.get(i + 1) == Some(&b'|') => return (&s[..i], Op::Or, &s[i + 2..]),
                _ => {}
            }
        }
        i += 1;
    }
    (s, Op::End, "")
}

impl Shell {
    fn new() -> Self {
        let mut sh = Shell {
            cwd: Text::new(),
            history: [Text::new(); HIST],
            hist_count: 0,
            deck: Deck::new(),
            vars: [NO_VAR; MAX_VARS],
            nvars: 0,
            args: [Text::new(); 10],
            nargs: 0,
            status: 0,
            depth: 0,
        };
        sh.cwd.push_str("/");
        sh.set_var("PATH", "/BIN");
        sh.set_var("HOME", "/");
        sh
    }

    // ------------------------------------------------------------ estado

    /// Pasta, histórico e variáveis: o shell reabre como foi deixado.
    fn load_state(&mut self, r: &mut StateReader) {
        let cwd = Text::<128>::from_str(r.get_str());
        let n = (r.get_u8() as usize).min(HIST);
        let mut history = [Text::new(); HIST];
        for h in history.iter_mut().take(n) {
            *h = Text::from_str(r.get_str());
        }
        let nv = (r.get_u8() as usize).min(MAX_VARS);
        let mut vars = [NO_VAR; MAX_VARS];
        for v in vars.iter_mut().take(nv) {
            v.name = Text::from_str(r.get_str());
            v.value = Text::from_str(r.get_str());
        }
        if !r.failed() && cwd.as_str().starts_with('/') {
            self.cwd = cwd;
            self.history = history;
            self.hist_count = n;
            self.vars = vars;
            self.nvars = nv;
        }
    }

    fn save_state(&self) {
        ulib::state::save(STATE_VERSION, |w: &mut StateWriter| {
            w.put_str(self.cwd.as_str());
            let n = self.hist_count.min(HIST);
            w.put_u8(n as u8);
            // Do mais antigo ao mais novo, na ordem em que `load_state` guarda.
            for i in self.hist_count - n..self.hist_count {
                w.put_str(self.history[i % HIST].as_str());
            }
            w.put_u8(self.nvars as u8);
            for v in &self.vars[..self.nvars] {
                w.put_str(v.name.as_str());
                w.put_str(v.value.as_str());
            }
        });
    }

    // ------------------------------------------------------------ variáveis

    fn find_var(&self, name: &str) -> Option<usize> {
        self.vars[..self.nvars].iter().position(|v| v.name.as_str() == name)
    }

    fn get_var(&self, name: &str) -> Option<&str> {
        self.find_var(name).map(|i| self.vars[i].value.as_str())
    }

    /// Cria ou troca uma variável. Retorna false se o nome é inválido ou a tabela está cheia.
    fn set_var(&mut self, name: &str, value: &str) -> bool {
        if !valid_name(name) {
            return false;
        }
        if let Some(i) = self.find_var(name) {
            self.vars[i].value = Text::from_str(value);
            return true;
        }
        if self.nvars >= MAX_VARS {
            return false;
        }
        self.vars[self.nvars] = Var { name: Text::from_str(name), value: Text::from_str(value) };
        self.nvars += 1;
        true
    }

    fn unset_var(&mut self, name: &str) {
        if let Some(i) = self.find_var(name) {
            self.vars.copy_within(i + 1..self.nvars, i);
            self.nvars -= 1;
        }
    }

    /// Valor de `$nome` (variável do usuário ou especial: ? # PWD 0..9).
    fn value_of(&self, name: &str, out: &mut Text<256>) {
        use core::fmt::Write;
        match name {
            "?" => {
                let _ = write!(out, "{}", self.status);
            }
            "#" => {
                let _ = write!(out, "{}", self.nargs);
            }
            "PWD" => out.push_str(self.cwd.as_str()),
            d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => {
                out.push_str(self.args[(d.as_bytes()[0] - b'0') as usize].as_str());
            }
            n => {
                if let Some(v) = self.get_var(n) {
                    out.push_str(v);
                }
            }
        }
    }

    /// Expande `$variáveis` e tira as aspas: '...' é literal, "..." expande, `\` escapa o próximo.
    fn expand(&self, src: &str) -> Text<256> {
        let mut out = Text::<256>::new();
        let b = src.as_bytes();
        let (mut quote, mut i) = (0u8, 0usize);
        while i < b.len() {
            let c = b[i];
            match c {
                b'\'' if quote != b'"' => quote = if quote == b'\'' { 0 } else { b'\'' },
                b'"' if quote != b'\'' => quote = if quote == b'"' { 0 } else { b'"' },
                b'\\' if quote != b'\'' && i + 1 < b.len() => {
                    i += 1;
                    out.push_str(&src[i..i + 1]);
                }
                b'$' if quote != b'\'' => {
                    let rest = &src[i + 1..];
                    let (name, used) = if let Some(inner) = rest.strip_prefix('{') {
                        match inner.find('}') {
                            Some(e) => (&inner[..e], e + 2),
                            None => ("", 0),
                        }
                    } else if rest.starts_with(['?', '#']) {
                        (&rest[..1], 1)
                    } else {
                        let n = rest.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count();
                        (&rest[..n], n)
                    };
                    if used == 0 {
                        out.push_str("$"); // "$" sozinho fica como está
                    } else {
                        self.value_of(name, &mut out);
                        i += used;
                    }
                }
                _ => {
                    // Copia o caractere inteiro (UTF-8).
                    let mut e = i + 1;
                    while e < b.len() && !src.is_char_boundary(e) {
                        e += 1;
                    }
                    out.push_str(&src[i..e]);
                    i = e - 1;
                }
            }
            i += 1;
        }
        out
    }

    // ------------------------------------------------------------ edição da linha

    fn prompt(&self) {
        print!("leanos:{}$ ", self.cwd.as_str());
    }

    /// Lê uma linha. `main` = a linha de comando do shell (prompt, histórico e Tab); senão é um
    /// `read` de script (mostra `prompt` e não tem histórico nem Tab).
    fn edit_line(&mut self, main: bool, prompt: &str) -> Text<LINE> {
        let mut line = Text::<LINE>::new();
        let mut hist_pos = self.hist_count; // "depois do último" = linha nova
        let mut tabs = 0u32; // Tabs seguidos (o segundo lista as opções)
        if main {
            self.prompt();
        } else {
            print!("{prompt}");
        }
        loop {
            let key = next_key(&mut self.deck);
            if key != b'\t' {
                tabs = 0;
            }
            match key {
                0xFE => {
                    // tecla Menu do D6: volta ao menu inicial
                    self.save_state();
                    ulib::exit(0)
                }
                b'\n' => {
                    println!();
                    return line;
                }
                b'\t' if main => {
                    self.complete(&mut line, tabs);
                    tabs += 1;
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
                12 if main => {
                    // Ctrl+L: limpa a tela e redesenha a linha.
                    print!("\x0c");
                    self.prompt();
                    print!("{}", line.as_str());
                }
                key @ (ulib::KEY_UP | ulib::KEY_DOWN) if main && self.hist_count > 0 => {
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

    // ------------------------------------------------------------ Tab: completar

    /// Chama `f` com cada candidato de `kind` (nomes de pasta terminam com '/').
    fn each_candidate(&self, kind: Kind, dir_part: &str, f: &mut dyn FnMut(&str)) {
        match kind {
            Kind::Var => {
                for v in &self.vars[..self.nvars] {
                    f(v.name.as_str());
                }
                f("PWD");
            }
            Kind::Command => {
                for b in BUILTINS {
                    f(b);
                }
                let path = self.get_var("PATH").unwrap_or("/BIN");
                for dir in path.split(':').filter(|d| !d.is_empty()) {
                    let mut buf = [0u8; 2048];
                    let Some(list) = ulib::readdir(dir, &mut buf) else { continue };
                    for name in list.lines() {
                        let l = lower(name);
                        if !BUILTINS.contains(&l.as_str()) && !l.as_str().ends_with('/') {
                            f(l.as_str());
                        }
                    }
                }
            }
            Kind::Path => {
                let dir = self.resolve(dir_part);
                let mut buf = [0u8; 2048];
                if let Some(list) = ulib::readdir(dir.as_str(), &mut buf) {
                    for name in list.lines() {
                        f(name);
                    }
                }
            }
        }
    }

    /// Tab: completa a palavra sob o cursor (o fim da linha). Um candidato só: completa inteiro;
    /// vários: completa o prefixo comum; sem progresso, o segundo Tab lista as opções.
    fn complete(&self, line: &mut Text<LINE>, tabs: u32) {
        let text = line.as_str();
        let ws = text.rfind(' ').map_or(0, |i| i + 1);
        let word = &text[ws..];
        let before = text[..ws].trim_end();
        let is_cmd = before.is_empty() || before.ends_with([';', '&', '|']);
        let (kind, from) = if word.starts_with('$') {
            (Kind::Var, ws + 1)
        } else if is_cmd && !word.contains('/') {
            (Kind::Command, ws)
        } else {
            (Kind::Path, ws + word.rfind('/').map_or(0, |i| i + 1))
        };
        let dir_part = Text::<128>::from_str(if kind == Kind::Path { &text[ws..from] } else { "" });
        let prefix = Text::<LINE>::from_str(&text[from..]);

        let (mut count, mut first, mut common) = (0usize, Text::<24>::new(), Text::<24>::new());
        self.each_candidate(kind, dir_part.as_str(), &mut |name| {
            if !starts_with_ci(name, prefix.as_str()) {
                return;
            }
            if count == 0 {
                first = Text::from_str(name);
                common = first;
            } else {
                let n = common.as_bytes().iter().zip(name.as_bytes()).take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count();
                common = Text::from_str(first.as_str().get(..n).unwrap_or(""));
            }
            count += 1;
        });
        if count == 0 {
            return;
        }
        let mut new_name = common;
        if count == 1 && !first.as_str().ends_with('/') {
            new_name.push_str(" ");
        }
        if new_name.len() > prefix.len() && line.len() - prefix.len() + new_name.len() <= LINE {
            for _ in 0..prefix.len() {
                line.pop();
                print!("\x08");
            }
            line.push_str(new_name.as_str());
            print!("{}", new_name.as_str());
            return;
        }
        if count > 1 && tabs >= 1 {
            println!();
            let mut col = 0;
            self.each_candidate(kind, dir_part.as_str(), &mut |name| {
                if starts_with_ci(name, prefix.as_str()) {
                    print!("{name:<16}");
                    col += 1;
                    if col == 5 {
                        println!();
                        col = 0;
                    }
                }
            });
            if col != 0 {
                println!();
            }
            self.prompt();
            print!("{}", line.as_str());
        }
    }

    // ------------------------------------------------------------ execução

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

    /// Uma linha digitada: guarda no histórico e executa.
    fn execute(&mut self, line: &str) -> Flow {
        let line = line.trim();
        if !line.is_empty() && !line.starts_with('#') {
            self.remember(line);
        }
        self.execute_line(line)
    }

    /// Executa uma linha (que pode ter vários comandos ligados por `;`, `&&` e `||`).
    fn execute_line(&mut self, line: &str) -> Flow {
        let mut line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return Flow::Next;
        }
        let background = line.ends_with('&') && !line.ends_with("&&");
        if background {
            line = line[..line.len() - 1].trim_end();
        }
        let (mut rest, mut prev) = (line, Op::Always);
        loop {
            let (seg, op, remainder) = split_command(rest);
            let run = match prev {
                Op::And => self.status == 0,
                Op::Or => self.status != 0,
                _ => true,
            };
            if run && !seg.trim().is_empty() {
                if let Flow::Exit(c) = self.run_simple(seg.trim(), background && op == Op::End) {
                    return Flow::Exit(c);
                }
            }
            if op == Op::End {
                return Flow::Next;
            }
            prev = op;
            rest = remainder;
        }
    }

    /// Um comando simples: atribuição, `for`, comando interno ou programa.
    fn run_simple(&mut self, cmdline: &str, background: bool) -> Flow {
        if cmdline.starts_with("for ") {
            return self.do_for(cmdline);
        }
        let x = self.expand(cmdline);
        let line = x.as_str().trim();
        if line.is_empty() {
            return Flow::Next;
        }
        // NOME=valor (o '=' vem antes de qualquer espaço).
        if let Some(eq) = line.find('=') {
            if !line[..eq].contains(' ') && valid_name(&line[..eq]) {
                if !self.set_var(&line[..eq], &line[eq + 1..]) {
                    println!("set: tabela de variaveis cheia");
                    self.status = 1;
                } else {
                    self.status = 0;
                }
                return Flow::Next;
            }
        }
        let (cmd, rest) = match line.split_once(' ') {
            Some((c, r)) => (c, r.trim()),
            None => (line, ""),
        };
        self.status = 0;
        let ok = match cmd {
            "help" => {
                help();
                true
            }
            "ls" => {
                let dir = self.resolve(rest);
                ls(dir.as_str())
            }
            "cd" => {
                let dir = self.resolve(if rest.is_empty() { self.get_var("HOME").unwrap_or("/") } else { rest });
                let mut buf = [0u8; 16];
                if ulib::readdir(dir.as_str(), &mut buf).is_some() {
                    self.cwd = dir;
                    true
                } else {
                    println!("cd: {}: diretorio nao encontrado", dir.as_str());
                    false
                }
            }
            "pwd" => {
                println!("{}", self.cwd.as_str());
                true
            }
            "cat" => {
                if rest.is_empty() {
                    println!("uso: cat ARQUIVO");
                    false
                } else {
                    let path = self.resolve(rest);
                    cat(path.as_str())
                }
            }
            "echo" => {
                println!("{rest}");
                true
            }
            "ps" => {
                let mut buf = [0u8; 2048];
                print!("{}", ulib::ps(&mut buf));
                true
            }
            "kill" => match rest.parse::<u64>() {
                Ok(pid) if ulib::kill(pid) => {
                    println!("processo {pid} morto");
                    true
                }
                Ok(pid) => {
                    println!("kill: nao foi possivel matar {pid}");
                    false
                }
                Err(_) => {
                    println!("uso: kill PID");
                    false
                }
            },
            "info" => {
                let mut buf = [0u8; 1024];
                print!("{}", ulib::sysinfo(&mut buf));
                true
            }
            "dmesg" => {
                // Mensagens do kernel (boot, USB...). "dmesg 100" mostra mais linhas.
                let lines = rest.parse::<usize>().unwrap_or(40);
                static mut LOG: [u8; 16384] = [0; 16384];
                let buf = unsafe { &mut *(&raw mut LOG) };
                print!("{}", ulib::dmesg(buf, lines));
                true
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
                true
            }
            "lsusb" => {
                let mut buf = [0u8; 2048];
                print!("{}", ulib::usb_list(&mut buf));
                true
            }
            "uptime" => {
                let s = ulib::uptime_ms() / 1000;
                println!("ligado ha {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
                true
            }
            "clear" => {
                print!("\x0c");
                true
            }
            "reboot" => ulib::reboot(),
            "poweroff" => ulib::poweroff(),
            "exit" => return Flow::Exit(rest.parse().unwrap_or(self.status)),
            "set" | "env" => self.cmd_set(rest),
            "unset" => {
                for name in rest.split_whitespace() {
                    self.unset_var(name);
                }
                true
            }
            "true" => true,
            "false" => false,
            "test" => self.cmd_test(rest),
            "sleep" => {
                // sleep N: N segundos (aceita décimos: 0.5).
                let (whole, frac) = rest.split_once('.').unwrap_or((rest, ""));
                let ms = whole.parse::<u64>().unwrap_or(0) * 1000
                    + frac.bytes().next().filter(u8::is_ascii_digit).map_or(0, |d| (d - b'0') as u64 * 100);
                ulib::sleep(ms);
                true
            }
            "read" => {
                // read NOME [texto do prompt]: lê uma linha do teclado para a variável.
                let (name, prompt) = rest.split_once(' ').unwrap_or((rest, ""));
                if !valid_name(name) {
                    println!("uso: read NOME [prompt]");
                    false
                } else {
                    let text = self.edit_line(false, prompt);
                    self.set_var(name, text.as_str())
                }
            }
            "source" | "." => {
                let (file, args) = rest.split_once(' ').unwrap_or((rest, ""));
                if file.is_empty() {
                    println!("uso: source ARQUIVO [argumentos]");
                    false
                } else {
                    let path = self.resolve(file);
                    return self.finish_script(path.as_str(), args);
                }
            }
            _ => return self.run_program(cmd, rest, background),
        };
        self.status = if ok { 0 } else { 1 };
        Flow::Next
    }

    /// `set` sem argumentos lista as variáveis; `set NOME=valor` cria uma.
    fn cmd_set(&mut self, rest: &str) -> bool {
        if rest.is_empty() {
            for v in &self.vars[..self.nvars] {
                println!("{}={}", v.name.as_str(), v.value.as_str());
            }
            return true;
        }
        match rest.split_once('=') {
            Some((n, v)) if self.set_var(n.trim(), v.trim()) => true,
            _ => {
                println!("uso: set NOME=valor");
                false
            }
        }
    }

    /// test: -e/-f/-d ARQ, -n/-z TEXTO, A = B, A != B, A -eq|-ne|-lt|-gt|-le|-ge B.
    fn cmd_test(&self, rest: &str) -> bool {
        let mut t = [""; 4];
        let mut n = 0;
        for w in rest.split_whitespace() {
            if n == t.len() {
                return false;
            }
            t[n] = w;
            n += 1;
        }
        let num = |s: &str| s.parse::<i64>().unwrap_or(0);
        match n {
            1 => !t[0].is_empty(),
            2 => match t[0] {
                "-n" => !t[1].is_empty(),
                "-z" => t[1].is_empty(),
                "-e" => ulib::fs::stat(self.resolve(t[1]).as_str()).is_some(),
                "-f" => ulib::fs::stat(self.resolve(t[1]).as_str()).is_some_and(|(_, dir)| !dir),
                "-d" => ulib::fs::stat(self.resolve(t[1]).as_str()).is_some_and(|(_, dir)| dir),
                _ => false,
            },
            3 => match t[1] {
                "=" | "==" => t[0] == t[2],
                "!=" => t[0] != t[2],
                "-eq" => num(t[0]) == num(t[2]),
                "-ne" => num(t[0]) != num(t[2]),
                "-lt" => num(t[0]) < num(t[2]),
                "-gt" => num(t[0]) > num(t[2]),
                "-le" => num(t[0]) <= num(t[2]),
                "-ge" => num(t[0]) >= num(t[2]),
                _ => false,
            },
            _ => false,
        }
    }

    /// `for V in a b c do comando`: roda o comando uma vez por palavra, com $V.
    fn do_for(&mut self, cmdline: &str) -> Flow {
        let Some((head, body)) = cmdline[4..].split_once(" do ") else {
            println!("uso: for V in a b c do comando");
            self.status = 1;
            return Flow::Next;
        };
        let Some((var, list)) = head.split_once(" in ") else {
            println!("uso: for V in a b c do comando");
            self.status = 1;
            return Flow::Next;
        };
        let var = var.trim();
        if !valid_name(var) {
            println!("for: nome de variavel invalido");
            self.status = 1;
            return Flow::Next;
        }
        if self.depth >= DEPTH_MAX {
            println!("for: aninhado demais");
            self.status = 1;
            return Flow::Next;
        }
        let words = self.expand(list);
        self.depth += 1;
        let mut flow = Flow::Next;
        for w in words.as_str().split_whitespace() {
            self.set_var(var, w);
            if let Flow::Exit(c) = self.execute_line(body) {
                flow = Flow::Exit(c);
                break;
            }
        }
        self.depth -= 1;
        flow
    }

    // ------------------------------------------------------------ scripts e programas

    /// Roda um script e transforma o `exit` dele em simples fim do script.
    fn finish_script(&mut self, path: &str, args: &str) -> Flow {
        if !self.run_script(path, args) {
            self.status = 1;
        }
        Flow::Next
    }

    /// Executa as linhas de um script ($0 = caminho, $1.. = `args`). Retorna false se não achou.
    fn run_script(&mut self, path: &str, args: &str) -> bool {
        if self.depth >= DEPTH_MAX {
            println!("source: scripts aninhados demais");
            return false;
        }
        let mut buf = [0u8; SCRIPT_MAX];
        let Some(n) = ulib::read_file(path, &mut buf) else {
            println!("source: {path}: arquivo nao encontrado");
            return false;
        };
        let Ok(text) = core::str::from_utf8(&buf[..n]) else {
            println!("source: {path}: nao e um script de texto");
            return false;
        };
        let (saved, saved_n) = (self.args, self.nargs);
        self.args = [Text::new(); 10];
        self.args[0] = Text::from_str(path);
        self.nargs = 0;
        for a in args.split_whitespace().take(9) {
            self.nargs += 1;
            self.args[self.nargs] = Text::from_str(a);
        }
        self.depth += 1;
        for raw in text.lines() {
            // Ctrl+C interrompe o script.
            if ulib::try_getchar() == Some(3) {
                println!("^C");
                self.status = 130;
                break;
            }
            if let Flow::Exit(c) = self.execute_line(raw) {
                self.status = c;
                break;
            }
        }
        self.depth -= 1;
        self.args = saved;
        self.nargs = saved_n;
        true
    }

    /// Roda um programa ou script: procura em cada pasta de $PATH (ou no caminho dado).
    fn run_program(&mut self, cmd: &str, args: &str, background: bool) -> Flow {
        let is_script = |name: &str| name.len() > 3 && name[name.len() - 3..].eq_ignore_ascii_case(".sh");
        if cmd.contains('/') {
            let path = self.resolve(cmd);
            if is_script(cmd) {
                return self.finish_script(path.as_str(), args);
            }
            return self.spawn_program(cmd, path.as_str(), args, background);
        }
        if is_script(cmd) && ulib::fs::stat(self.resolve(cmd).as_str()).is_some() {
            let path = self.resolve(cmd);
            return self.finish_script(path.as_str(), args);
        }
        let paths = Text::<64>::from_str(self.get_var("PATH").unwrap_or("/BIN"));
        for dir in paths.as_str().split(':').filter(|d| !d.is_empty()) {
            let mut p = Text::<128>::from_str(dir);
            if !dir.ends_with('/') {
                p.push_str("/");
            }
            p.push_str(cmd);
            if let Some(pid) = ulib::spawn(p.as_str(), args) {
                return self.after_spawn(cmd, pid, background);
            }
            // NOME.SH em PATH: um script como se fosse um comando.
            p.push_str(".SH");
            if ulib::fs::stat(p.as_str()).is_some() {
                return self.finish_script(p.as_str(), args);
            }
        }
        println!("{cmd}: comando nao encontrado (digite 'help')");
        self.status = 127;
        Flow::Next
    }

    fn spawn_program(&mut self, cmd: &str, path: &str, args: &str, background: bool) -> Flow {
        match ulib::spawn(path, args) {
            Some(pid) => self.after_spawn(cmd, pid, background),
            None => {
                println!("{cmd}: comando nao encontrado (digite 'help')");
                self.status = 127;
                Flow::Next
            }
        }
    }

    fn after_spawn(&mut self, cmd: &str, pid: u64, background: bool) -> Flow {
        if background {
            println!("[{pid}] {cmd} em segundo plano");
            self.status = 0;
            return Flow::Next;
        }
        self.status = match ulib::wait(pid) {
            Some(-9) => {
                println!("[{cmd} foi morto]");
                137
            }
            Some(code) => {
                if code != 0 {
                    println!("[{cmd} terminou com codigo {code}]");
                }
                code as i32
            }
            None => 0,
        };
        Flow::Next
    }
}

fn help() {
    println!("Comandos:");
    println!("  ls [DIR]      lista um diretorio        cd [DIR]     muda de diretorio (sem DIR: $HOME)");
    println!("  pwd           mostra o diretorio atual  cat ARQ      mostra um arquivo");
    println!("  echo TEXTO    repete o texto            clear        limpa a tela");
    println!("  ps            lista os processos        kill PID     mata um processo");
    println!("  info          informacoes do sistema    uptime       tempo ligado");
    println!("  reboot        reinicia                  poweroff     desliga");
    println!("  lsusb         lista os dispositivos USB dmesg [N]    mensagens do kernel (boot, USB)");
    println!("  audio [S] [HZ] toca uma senoide pela saida USB (S segundos, HZ Hz); audio info = estado");
    println!("  exit [N]      volta ao menu (ou termina um script com codigo N)");
    println!("Variaveis e scripts:");
    println!("  NOME=valor    cria variavel; use $NOME ou ${{NOME}}; $? = ultimo codigo, $# e $0..$9 em scripts");
    println!("  set | unset N lista/remove variaveis     read NOME [txt]  le uma linha para a variavel");
    println!("  cmd1 ; cmd2   em sequencia   cmd1 && cmd2  so se deu certo   cmd1 || cmd2  so se falhou");
    println!("  test ...      -e -f -d ARQ, -n -z TEXTO, A = B, A != B, A -eq|-ne|-lt|-gt|-le|-ge B");
    println!("  for V in a b c do cmd   repete cmd (uma linha)   sleep S   espera   true / false");
    println!("  source ARQ [args]  (ou  . ARQ)  roda um script;  nome.sh roda direto;  /INIT.SH roda ao abrir");
    println!("  Aspas: 'literal'  \"com $variaveis\"  e \\ escapa. # comeca um comentario (no inicio da linha).");
    println!("Programas ($PATH, padrao /BIN): midimon, deck, fc, hello, spin, eco, ls, cat...");
    println!("Teclas: Tab completa (Tab de novo lista), setas = historico, Ctrl+C = cancela, Ctrl+L = limpa.");
}

fn ls(dir: &str) -> bool {
    let mut buf = [0u8; 2048];
    let Some(text) = ulib::readdir(dir, &mut buf) else {
        println!("ls: {dir}: diretorio nao encontrado");
        return false;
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
    true
}

fn cat(path: &str) -> bool {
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
                true
            }
            Err(_) => {
                println!("cat: {path}: arquivo binario ({n} bytes)");
                false
            }
        },
        None => {
            println!("cat: {path}: arquivo nao encontrado");
            false
        }
    }
}
