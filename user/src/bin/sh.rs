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
//! Na primeira abertura depois do boot roda o /init.sh, se existir.
//! Redirecionamento: `comando > arq` e `>> arq` (só para comandos internos). Jobs: `cmd &`, `jobs`, `wait`, `fg`.
//! Teclas: Tab completa (comandos, arquivos, variáveis; Tab de novo lista), Backspace apaga,
//! setas cima/baixo navegam no histórico, Ctrl+C cancela a linha (e interrompe um script),
//! Ctrl+L limpa a tela. Edição no meio da linha: setas esquerda/direita, Home/End (ou Ctrl+A/Ctrl+E), Del.
#![no_std]
#![no_main]

use ulib::app::{self, Deck};
use ulib::state::{StateReader, StateWriter};
use ulib::text::Text;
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
/// Um espaço que faz parte de uma palavra (entre aspas ou escapado com `\`, ex.: "arquivo com espaco.txt"):
/// o `expand` o troca por este caractere para o resto do shell não partir a palavra; `unsp` o devolve.
const SP: char = '\u{1f}';
/// Saída capturada de um comando com `>`/`>>` (até esse tamanho) e arquivo lido para o `>>`.
const CAP_MAX: usize = 8 * 1024;
const APPEND_MAX: usize = 24 * 1024;
const MAX_JOBS: usize = 8;

/// Comandos internos (Tab os completa).
const BUILTINS: [&str; 37] = [
    "help", "ls", "cd", "pwd", "cat", "echo", "ps", "kill", "info", "dmesg", "audio", "lsusb", "uptime", "clear",
    "reboot", "poweroff", "exit", "set", "unset", "env", "source", "test", "true", "false", "sleep", "read", "for",
    "mkdir", "rm", "mv", "cp", "touch", "write", "date", "jobs", "wait", "fg",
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
    /// Programas em segundo plano (pid, nome).
    jobs: [(u64, Text<16>); MAX_JOBS],
    njobs: usize,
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
    // Primeira abertura depois do boot: roda o /init.sh (se existir) para montar o ambiente.
    if !restored && ulib::fs::stat("/init.sh").is_some() {
        sh.run_script("/init.sh", "");
    }
    loop {
        let line = sh.edit_line(true, "");
        if let Flow::Exit(_) = sh.execute(line.as_str()) {
            sh.save_state();
            ulib::exit(0)
        }
    }
}

/// "dir" + "/" + "nome" (sem repetir a barra).
fn alloc_join(dir: &str, name: &str) -> Text<256> {
    let mut t = Text::<256>::from_str(dir);
    if !dir.ends_with('/') {
        t.push_str("/");
    }
    t.push_str(name);
    t
}

/// Desenha o cursor da linha: a célula sob ele em vídeo reverso (o console não tem cursor próprio),
/// e volta uma coluna para o cursor continuar em cima dela.
fn draw_cursor(line: &Text<LINE>, pos: usize) {
    let c = line.as_bytes().get(pos).copied().unwrap_or(b' ');
    print!("\x0e{}\x0f\x10", c as char);
}

/// Apaga o desenho do cursor (escreve a célula de novo, em vídeo normal).
fn erase_cursor(line: &Text<LINE>, pos: usize) {
    let c = line.as_bytes().get(pos).copied().unwrap_or(b' ');
    print!("{}\x10", c as char);
}

/// Anda o cursor `n` colunas para a direita (`right`) ou para a esquerda, SEM apagar (\x11 / \x10).
fn cursor(right: bool, n: usize) {
    for _ in 0..n {
        print!("{}", if right { "\x11" } else { "\x10" });
    }
}

/// Insere o caractere `c` na posição `pos` da linha.
fn insert_at(line: &mut Text<LINE>, pos: usize, c: u8) {
    let s = line.as_str();
    let mut t = Text::<LINE>::new();
    t.push_str(&s[..pos]);
    t.push_str(core::str::from_utf8(&[c]).unwrap_or("?"));
    t.push_str(&s[pos..]);
    *line = t;
}

/// Tira o caractere da posição `pos`.
fn remove_at(line: &mut Text<LINE>, pos: usize) {
    let s = line.as_str();
    let mut t = Text::<LINE>::new();
    t.push_str(&s[..pos]);
    t.push_str(&s[pos + 1..]);
    *line = t;
}

/// Reescreve o resto da linha a partir do cursor (mais `extra` espaços para apagar o que sobrou) e
/// volta o cursor para onde estava.
fn redraw_tail(line: &Text<LINE>, pos: usize, extra: usize) {
    let tail = &line.as_str()[pos..];
    print!("{tail}");
    for _ in 0..extra {
        print!(" ");
    }
    cursor(false, tail.len() + extra);
}

/// Separa `comando > arquivo` / `comando >> arquivo` (fora de aspas). Retorna (comando, Some((append, arquivo))).
fn split_redirect(seg: &str) -> (&str, Option<(bool, &str)>) {
    if seg.trim_start().starts_with("for ") {
        return (seg, None);
    }
    let b = seg.as_bytes();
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
                b'>' => {
                    let append = b.get(i + 1) == Some(&b'>');
                    let target = &seg[i + if append { 2 } else { 1 }..];
                    return (seg[..i].trim_end(), Some((append, target.trim())));
                }
                _ => {}
            }
        }
        i += 1;
    }
    (seg, None)
}

/// Devolve os espaços de palavra (SP) a espaços de verdade (para caminhos, textos e argumentos).
fn unsp(s: &str) -> Text<256> {
    let mut t = Text::<256>::new();
    for c in s.chars() {
        let mut b = [0u8; 4];
        t.push_str(if c == SP { " " } else { c.encode_utf8(&mut b) });
    }
    t
}

/// Tira as contrabarras da palavra digitada: `a\ b` vira `a b`.
fn unescape(s: &str) -> Text<256> {
    let mut t = Text::<256>::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        let c = if c == '\\' { it.next().unwrap_or('\\') } else { c };
        let mut b = [0u8; 4];
        t.push_str(c.encode_utf8(&mut b));
    }
    t
}

/// Põe contrabarra antes dos caracteres que o shell interpretaria (espaço, aspas, $ ; & | < > # e a própria `\`).
fn escape(s: &str) -> Text<256> {
    let mut t = Text::<256>::new();
    for c in s.chars() {
        if " \"'\\$;&|<>#".contains(c) {
            t.push_str("\\");
        }
        let mut b = [0u8; 4];
        t.push_str(c.encode_utf8(&mut b));
    }
    t
}

/// Início da palavra que termina o texto: o último espaço que NÃO está escapado com `\`.
fn word_start(text: &str) -> usize {
    let b = text.as_bytes();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] == b' ' {
            start = i + 1;
        }
        i += 1;
    }
    start.min(text.len())
}

fn valid_name(n: &str) -> bool {
    let mut it = n.bytes();
    matches!(it.next(), Some(c) if c.is_ascii_alphabetic() || c == b'_')
        && n.len() <= 12
        && it.all(|c| c.is_ascii_alphanumeric() || c == b'_')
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
            jobs: [(0, Text::new()); MAX_JOBS],
            njobs: 0,
        };
        sh.cwd.push_str("/");
        sh.set_var("PATH", "/bin");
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
                    // Escapa o próximo caractere (um espaço escapado fica dentro da palavra).
                    i += 1;
                    let mut e = i + 1;
                    while e < b.len() && !src.is_char_boundary(e) {
                        e += 1;
                    }
                    let esc = &src[i..e];
                    out.push_str(if esc == " " { "\u{1f}" } else { esc });
                    i = e - 1;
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
                    // Entre aspas, o espaço faz parte da palavra.
                    out.push_str(if c == b' ' && quote != 0 { "\u{1f}" } else { &src[i..e] });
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
    /// `read` de script (mostra `prompt` e não tem histórico nem Tab). A linha pode ser editada no meio:
    /// o cursor anda com as setas/Home/End e as letras entram onde ele está.
    fn edit_line(&mut self, main: bool, prompt: &str) -> Text<LINE> {
        let mut line = Text::<LINE>::new();
        let mut pos = 0usize; // onde está o cursor dentro da linha
        let mut hist_pos = self.hist_count; // "depois do último" = linha nova
        let mut tabs = 0u32; // Tabs seguidos (o segundo lista as opções)
        if main {
            self.report_jobs();
            self.prompt();
        } else {
            print!("{}", unsp(prompt).as_str());
        }
        draw_cursor(&line, pos);
        loop {
            let key = next_key(&mut self.deck);
            erase_cursor(&line, pos); // o cursor é redesenhado onde ficar, depois de tratar a tecla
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
                    // O Tab completa no fim da linha: leva o cursor até lá.
                    cursor(true, line.len() - pos);
                    self.complete(&mut line, tabs);
                    tabs += 1;
                    pos = line.len();
                }
                0x08 | 0x7F => {
                    if pos > 0 {
                        remove_at(&mut line, pos - 1);
                        pos -= 1;
                        cursor(false, 1);
                        redraw_tail(&line, pos, 1);
                    }
                }
                ulib::KEY_DEL => {
                    if pos < line.len() {
                        remove_at(&mut line, pos);
                        redraw_tail(&line, pos, 1);
                    }
                }
                ulib::KEY_LEFT => {
                    if pos > 0 {
                        pos -= 1;
                        cursor(false, 1);
                    }
                }
                ulib::KEY_RIGHT => {
                    if pos < line.len() {
                        pos += 1;
                        cursor(true, 1);
                    }
                }
                ulib::KEY_HOME | 1 => {
                    cursor(false, pos);
                    pos = 0;
                }
                ulib::KEY_END | 5 => {
                    cursor(true, line.len() - pos);
                    pos = line.len();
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
                    pos = line.len();
                }
                key @ (ulib::KEY_UP | ulib::KEY_DOWN) if main && self.hist_count > 0 => {
                    let oldest = self.hist_count.saturating_sub(HIST);
                    hist_pos = if key == ulib::KEY_UP {
                        hist_pos.saturating_sub(1).max(oldest)
                    } else {
                        (hist_pos + 1).min(self.hist_count)
                    };
                    // Apaga o que está na tela (do fim para o começo) e mostra a linha do histórico.
                    cursor(true, line.len() - pos);
                    for _ in 0..line.len() {
                        print!("\x08");
                    }
                    line = if hist_pos < self.hist_count { self.history[hist_pos % HIST] } else { Text::new() };
                    print!("{}", line.as_str());
                    pos = line.len();
                }
                c if (b' '..0x7F).contains(&c) && line.len() < LINE => {
                    insert_at(&mut line, pos, c);
                    pos += 1;
                    print!("{}", c as char);
                    redraw_tail(&line, pos, 0);
                }
                _ => {}
            }
            draw_cursor(&line, pos);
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
                let path = self.get_var("PATH").unwrap_or("/bin");
                for dir in path.split(':').filter(|d| !d.is_empty()) {
                    let mut buf = [0u8; 4096];
                    let Some(list) = ulib::readdir(dir, &mut buf) else { continue };
                    for name in list.lines() {
                        if !BUILTINS.contains(&name) && !name.ends_with('/') {
                            f(name);
                        }
                    }
                }
            }
            Kind::Path => {
                let dir = self.resolve(dir_part);
                let mut buf = [0u8; 4096];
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
        let ws = word_start(text);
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
        // O que foi digitado vem com contrabarras (`a\ b`); a comparação usa o nome sem elas.
        let dir_part = if kind == Kind::Path { unescape(&text[ws..from]) } else { Text::new() };
        let raw_len = text.len() - from; // quantos caracteres da linha o candidato vai substituir
        let prefix = unescape(&text[from..]);

        let (mut count, mut first, mut common) = (0usize, Text::<256>::new(), Text::<256>::new());
        self.each_candidate(kind, dir_part.as_str(), &mut |name| {
            if !name.starts_with(prefix.as_str()) {
                return;
            }
            if count == 0 {
                first = Text::from_str(name);
                common = first;
            } else {
                // Prefixo comum IGUAL (a caixa conta), cortado numa fronteira de caractere.
                let mut n = common.as_bytes().iter().zip(name.as_bytes()).take_while(|(a, b)| a == b).count();
                while !first.as_str().is_char_boundary(n) {
                    n -= 1;
                }
                common = Text::from_str(&first.as_str()[..n]);
            }
            count += 1;
        });
        if count == 0 {
            return;
        }
        let mut new_name = escape(common.as_str());
        if count == 1 && !first.as_str().ends_with('/') {
            new_name.push_str(" ");
        }
        if new_name.len() > raw_len && line.len() - raw_len + new_name.len() <= LINE {
            for _ in 0..raw_len {
                line.pop();
                print!("\x08");
            }
            line.push_str(new_name.as_str());
            print!("{}", new_name.as_str());
            return;
        }
        if count > 1 && tabs >= 1 {
            // Junta os candidatos, ordena (por bytes, como o `ls` do Unix) e mostra em colunas.
            let mut pool = [0u8; 4096];
            let (mut used, mut n) = (0usize, 0usize);
            let mut idx = [(0u16, 0u16); 96];
            self.each_candidate(kind, dir_part.as_str(), &mut |name| {
                if name.starts_with(prefix.as_str()) && n < idx.len() && used + name.len() <= pool.len() {
                    pool[used..used + name.len()].copy_from_slice(name.as_bytes());
                    idx[n] = (used as u16, name.len() as u16);
                    used += name.len();
                    n += 1;
                }
            });
            let at = |i: (u16, u16)| &pool[i.0 as usize..(i.0 + i.1) as usize];
            for i in 1..n {
                let mut j = i;
                while j > 0 && at(idx[j]) < at(idx[j - 1]) {
                    idx.swap(j, j - 1);
                    j -= 1;
                }
            }
            println!();
            let mut col = 0;
            for &e in &idx[..n] {
                let name = core::str::from_utf8(at(e)).unwrap_or("?");
                // Nomes longos ocupam o que precisarem (e uma coluna de folga).
                print!("{name:<16}{}", if name.len() >= 16 { " " } else { "" });
                col += 1;
                if col == 5 || name.len() >= 32 {
                    println!();
                    col = 0;
                }
            }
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
        let path = unsp(path);
        let path = path.as_str();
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
                let (cmd, redir) = split_redirect(seg.trim());
                let flow = match redir {
                    Some((append, target)) => self.run_redirected(cmd, target, append),
                    None => self.run_simple(cmd, background && op == Op::End),
                };
                if let Flow::Exit(c) = flow {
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

    /// `comando > arq` / `comando >> arq`: roda o comando INTERNO guardando o que ele imprime e grava no
    /// arquivo. (Programas de /bin escrevem direto na tela e não podem ser redirecionados.)
    fn run_redirected(&mut self, cmd: &str, target: &str, append: bool) -> Flow {
        static mut CAP: [u8; CAP_MAX] = [0; CAP_MAX];
        static mut OLD: [u8; APPEND_MAX] = [0; APPEND_MAX];
        let target = self.expand(target);
        let target = target.as_str().trim();
        let first = self.expand(cmd);
        let word = first.as_str().split_whitespace().next().unwrap_or("");
        if target.is_empty() || word.is_empty() {
            println!("uso: comando > arquivo   (ou >> para acrescentar)");
            self.status = 1;
            return Flow::Next;
        }
        if !BUILTINS.contains(&word) && !word.contains('=') {
            println!("{word}: o redirecionamento so vale para comandos internos (ls, cat, echo, ps, set...)");
            self.status = 1;
            return Flow::Next;
        }
        let path = self.resolve(target);
        ulib::redirect::start(unsafe { &mut *(&raw mut CAP) });
        let flow = self.run_simple(cmd, false);
        let n = ulib::redirect::stop();
        let cap = unsafe { &*(&raw const CAP) };
        let ok = if append {
            let old = unsafe { &mut *(&raw mut OLD) };
            let have = if ulib::fs::stat(path.as_str()).is_some() { ulib::read_file(path.as_str(), old).unwrap_or(0) } else { 0 };
            if have + n > APPEND_MAX {
                println!(">>: arquivo grande demais ({APPEND_MAX} bytes no maximo)");
                false
            } else {
                old[have..have + n].copy_from_slice(&cap[..n]);
                ulib::fs::write(path.as_str(), &old[..have + n])
            }
        } else {
            ulib::fs::write(path.as_str(), &cap[..n])
        };
        if !ok {
            let mut e = [0u8; 96];
            println!("{}: {}", target, ulib::fs::error(&mut e));
            self.status = 1;
        }
        flow
    }

    /// Avisa dos programas em segundo plano que terminaram (sem esperar os que ainda rodam).
    fn report_jobs(&mut self) {
        let mut i = 0;
        while i < self.njobs {
            let (pid, name) = self.jobs[i];
            match ulib::util::try_wait(pid) {
                Some(code) => {
                    println!("[{pid}] {} terminou (codigo {code})", name.as_str());
                    self.jobs.copy_within(i + 1..self.njobs, i);
                    self.njobs -= 1;
                }
                None => i += 1,
            }
        }
    }

    /// jobs: lista os programas em segundo plano. wait [PID] / fg [PID]: espera terminar.
    fn cmd_jobs(&mut self, cmd: &str, rest: &str) -> bool {
        if cmd == "jobs" {
            self.report_jobs();
            for (pid, name) in &self.jobs[..self.njobs] {
                println!("[{pid}] {} rodando", name.as_str());
            }
            return true;
        }
        let only: Option<u64> = rest.trim().parse().ok();
        if !rest.trim().is_empty() && only.is_none() {
            println!("uso: {cmd} [PID]");
            return false;
        }
        let mut last = 0i64;
        while self.njobs > 0 {
            let (pid, name) = self.jobs[0];
            if only.is_some_and(|p| p != pid) {
                // Só esse: se não é o primeiro, procura.
                let Some(i) = self.jobs[..self.njobs].iter().position(|j| Some(j.0) == only) else {
                    println!("{cmd}: nao ha job {}", only.unwrap_or(0));
                    return false;
                };
                self.jobs.swap(0, i);
                continue;
            }
            last = ulib::wait(pid).unwrap_or(0);
            println!("[{pid}] {} terminou (codigo {last})", name.as_str());
            self.jobs.copy_within(1..self.njobs, 0);
            self.njobs -= 1;
            if only.is_some() {
                break;
            }
        }
        last == 0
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
                println!("{}", unsp(rest).as_str());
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
                    // audio lat [ms] [t]: mede a latencia escrita->leitura com um cabo saida L -> entrada 1 (t = modo tardio)
                    Some("lat") => {
                        // aceita decimais: `audio lat 2.5` = 2500 us de adiantamento
                        let ms = it.next().and_then(|t| t.parse::<f32>().ok()).unwrap_or(3.0);
                        // `audio lat 2.5 t` = modo TARDIO (fila sempre cheia de silencio, audio escrito por cima)
                        let (mut late, mut quiet) = (false, false);
                        for t in it.by_ref() {
                            match t {
                                "t" => late = true,
                                "q" => quiet = true, // so as linhas RESUMO (para a varredura lead.sh)
                                _ => {}
                            }
                        }
                        ulib::audio::loopback((ms * 1000.0) as u32 | if late { ulib::audio::LATE_FLAG } else { 0 }, 20, quiet);
                    }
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
            "mkdir" | "touch" | "rm" | "mv" | "cp" | "write" => self.cmd_files(cmd, rest),
            "date" => cmd_date(rest),
            "jobs" | "wait" | "fg" => self.cmd_jobs(cmd, rest),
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

    /// Comandos de arquivo: mkdir, touch, rm [-r], mv, cp, write ARQ texto.
    fn cmd_files(&self, cmd: &str, rest: &str) -> bool {
        let fail = |what: &str| {
            let mut buf = [0u8; 96];
            println!("{cmd}: {what}: {}", ulib::fs::error(&mut buf));
            false
        };
        let (a, b) = rest.split_once(' ').map(|(x, y)| (x, y.trim())).unwrap_or((rest, ""));
        match cmd {
            "write" => {
                // write ARQ texto...: cria o arquivo (ou troca o conteúdo) com o texto e uma quebra de linha.
                if a.is_empty() {
                    println!("uso: write ARQUIVO [texto]");
                    return false;
                }
                let mut data = Text::<256>::from_str(unsp(b).as_str());
                data.push_str("\n");
                ulib::fs::write(self.resolve(a).as_str(), data.as_bytes()) || fail(a)
            }
            "touch" => {
                let path = self.resolve(a);
                a.is_empty() && { println!("uso: touch ARQUIVO"); true }
                    || ulib::fs::stat(path.as_str()).is_some()
                    || ulib::fs::write(path.as_str(), b"") || fail(a)
            }
            "mkdir" => {
                if a.is_empty() {
                    println!("uso: mkdir PASTA");
                    return false;
                }
                ulib::fs::mkdir(self.resolve(a).as_str()) || fail(a)
            }
            "rm" => {
                // rm ARQ  |  rm -r PASTA (apaga a pasta e tudo dentro)
                let (recursive, target) = if a == "-r" { (true, b) } else { (false, rest) };
                if target.is_empty() {
                    println!("uso: rm [-r] ARQUIVO");
                    return false;
                }
                let path = self.resolve(target);
                if recursive { self.rm_tree(path.as_str(), 0) } else { ulib::fs::remove(path.as_str()) || fail(target) }
            }
            "mv" | "cp" => {
                if a.is_empty() || b.is_empty() {
                    println!("uso: {cmd} ORIGEM DESTINO");
                    return false;
                }
                let (src, mut dst) = (self.resolve(a), self.resolve(b));
                // Destino é uma pasta: coloca dentro dela, com o mesmo nome.
                if let Some((_, true)) = ulib::fs::stat(dst.as_str()) {
                    let name = src.as_str().rsplit('/').next().unwrap_or("");
                    dst = self.resolve(alloc_join(dst.as_str(), name).as_str());
                }
                let ok = if cmd == "mv" { ulib::fs::rename(src.as_str(), dst.as_str()) } else { ulib::fs::copy(src.as_str(), dst.as_str()) };
                ok || fail(a)
            }
            _ => false,
        }
    }

    /// Apaga uma pasta e tudo dentro dela.
    fn rm_tree(&self, path: &str, depth: usize) -> bool {
        if depth > DEPTH_MAX {
            println!("rm: pastas aninhadas demais");
            return false;
        }
        if let Some((_, true)) = ulib::fs::stat(path) {
            let mut buf = [0u8; 2048];
            let Some(list) = ulib::fs::list(path, &mut buf) else { return false };
            for line in list.lines() {
                let Some((name, _)) = line.split_once('\t') else { continue };
                let child = alloc_join(path, name.trim_end_matches('/'));
                if !self.rm_tree(child.as_str(), depth + 1) {
                    return false;
                }
            }
        }
        ulib::fs::remove(path)
    }

    /// `set` sem argumentos lista as variáveis; `set NOME=valor` cria uma.
    fn cmd_set(&mut self, rest: &str) -> bool {
        if rest.is_empty() {
            for v in &self.vars[..self.nvars] {
                println!("{}={}", v.name.as_str(), unsp(v.value.as_str()).as_str());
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
        let is_script = |name: &str| name.ends_with(".sh");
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
        let paths = Text::<64>::from_str(self.get_var("PATH").unwrap_or("/bin"));
        for dir in paths.as_str().split(':').filter(|d| !d.is_empty()) {
            let mut p = Text::<128>::from_str(dir);
            if !dir.ends_with('/') {
                p.push_str("/");
            }
            p.push_str(cmd);
            if let Some(pid) = ulib::spawn(p.as_str(), unsp(args).as_str()) {
                return self.after_spawn(cmd, pid, background);
            }
            // nome.sh em PATH: um script como se fosse um comando.
            p.push_str(".sh");
            if ulib::fs::stat(p.as_str()).is_some() {
                return self.finish_script(p.as_str(), args);
            }
        }
        println!("{cmd}: comando nao encontrado (digite 'help')");
        self.status = 127;
        Flow::Next
    }

    fn spawn_program(&mut self, cmd: &str, path: &str, args: &str, background: bool) -> Flow {
        match ulib::spawn(path, unsp(args).as_str()) {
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
            if self.njobs < MAX_JOBS {
                self.jobs[self.njobs] = (pid, Text::from_str(cmd));
                self.njobs += 1;
            }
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

/// date: mostra a hora; `date AAAA-MM-DD HH:MM[:SS]` acerta o relógio (a hora vale só aproximadamente).
fn cmd_date(rest: &str) -> bool {
    let show = |t: u64| {
        let (y, mo, d, h, mi, s) = ulib::clock::civil(t);
        println!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}");
    };
    if rest.is_empty() {
        show(ulib::clock::now());
        return true;
    }
    // AAAA-MM-DD HH:MM[:SS]
    let parse = |s: &str| -> Option<u64> {
        let (date, time) = s.split_once(' ')?;
        let mut d = date.split('-').map(|x| x.parse::<u32>().ok());
        let mut t = time.trim().split(':').map(|x| x.parse::<u32>().ok());
        let (y, mo, da) = (d.next()??, d.next()??, d.next()??);
        let (h, mi) = (t.next()??, t.next()??);
        let sec = t.next().flatten().unwrap_or(0);
        ulib::clock::from_civil(y, mo, da, h, mi, sec)
    };
    match parse(rest.trim()) {
        Some(t) if ulib::clock::set(t) => {
            show(ulib::clock::now());
            true
        }
        _ => {
            println!("uso: date  |  date AAAA-MM-DD HH:MM[:SS]");
            false
        }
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
    println!("  audio lat [MS] mede a latencia escrita->leitura (cabo saida L -> entrada 1); MS = adiantamento (0 = normal)");
    println!("  mkdir DIR   touch ARQ   rm [-r] ARQ   mv ORIG DEST   cp ORIG DEST   write ARQ texto");
    println!("  cmd > arq   cmd >> arq   grava/acrescenta a saida de um comando INTERNO     jobs   wait [PID]   fg [PID]");
    println!("  date [AAAA-MM-DD HH:MM[:SS]]   mostra ou acerta a hora (guardada ao reiniciar; vale so aproximadamente)");
    println!("  exit [N]      volta ao menu (ou termina um script com codigo N)");
    println!("Nomes de arquivo: caixa conta (Leia.txt e leia.txt sao diferentes), ate 255 caracteres.");
    println!("Variaveis e scripts:");
    println!("  NOME=valor    cria variavel; use $NOME ou ${{NOME}}; $? = ultimo codigo, $# e $0..$9 em scripts");
    println!("  set | unset N lista/remove variaveis     read NOME [txt]  le uma linha para a variavel");
    println!("  cmd1 ; cmd2   em sequencia   cmd1 && cmd2  so se deu certo   cmd1 || cmd2  so se falhou");
    println!("  test ...      -e -f -d ARQ, -n -z TEXTO, A = B, A != B, A -eq|-ne|-lt|-gt|-le|-ge B");
    println!("  for V in a b c do cmd   repete cmd (uma linha)   sleep S   espera   true / false");
    println!("  source ARQ [args]  (ou  . ARQ)  roda um script;  nome.sh roda direto;  /init.sh roda ao abrir");
    println!("  Aspas: 'literal'  \"com $variaveis\"  e \\ escapa. # comeca um comentario (no inicio da linha).");
    println!("Programas ($PATH, padrao /bin): midimon, deck, fc, hello, spin, eco, ls, cat...");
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
