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
use ulib::print;

// Toda linha que o sh imprime passa por aqui: vai a tela como antes e, se for ERRO do sh (ERRO, arquivo/comando nao encontrado,
// tabela cheia), vai TAMBEM ao log persistente /dados/testes/autorun.log (decisao do usuario 2026-12-05 16:29, via gestora: "nao pode
// depender de foto da tela, tudo deve ir pro log"; no #0199 o ERRO do eachline so passou pela tela e nao ficou registrado).
// O texto e montado numa funcao NAO inline: um buffer por site de println estourava a pilha do sh (64 KiB) nos scripts aninhados
// (QEMU, 2026-12-05: processo 1 (sh) morto, translation fault no topo da pilha).
macro_rules! println {
    () => { ulib::println!() };
    ($($a:tt)*) => { crate::linha_sh(format_args!($($a)*)) };
}

/// Uptime em hh:mm:ss (prefixo das linhas de progresso e do RESULTADO; o Pi nao tem hora de parede confiavel).
struct Hms(u64);
impl core::fmt::Display for Hms {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let s = self.0 / 1000;
        write!(f, "{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
}

#[inline(never)]
fn linha_sh(a: core::fmt::Arguments) {
    ulib::println!("{}", a);
    let mut l = Text::<320>::new();
    let _ = core::fmt::Write::write_fmt(&mut l, a);
    erro_no_log(l.as_str());
}

/// Log persistente dos erros do sh (ver o `println!` acima). So grava se /dados/testes existe (cartao com DADOS); le o log inteiro
/// (ate ~23 KiB, o /init.sh abre um por boot) e regrava com a linha nova: o FAT/exFAT do kernel nao tem append. Nunca imprime (sem
/// recursao) e nunca para o sh: se nao der para gravar, a linha so fica na tela, como antes.
#[inline(never)]
fn erro_no_log(s: &str) {
    if !(s.contains("ERRO") || s.contains("nao encontrad") || s.contains("cheia")) {
        return;
    }
    const LOG: &str = "/dados/testes/autorun.log";
    if !matches!(ulib::fs::stat("/dados/testes"), Some((_, true))) {
        return;
    }
    static mut ELOG: [u8; 24 * 1024] = [0; 24 * 1024];
    let buf = unsafe { &mut *(&raw mut ELOG) };
    let n = ulib::read_file(LOG, &mut buf[..]).unwrap_or(0);
    // a linha do log cabe sempre inteira (com a quebra de linha): a mensagem e cortada em 300 bytes numa fronteira de caractere
    let mut m = s.trim_end();
    if m.len() > 300 {
        let mut k = 300;
        while !m.is_char_boundary(k) {
            k -= 1;
        }
        m = &m[..k];
    }
    let mut l = Text::<400>::new();
    let (y, mo, d, h, mi, se) = ulib::clock::civil(ulib::clock::now());
    let _ = core::fmt::Write::write_fmt(&mut l, format_args!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{se:02} sh: {m}\n"));
    let b = l.as_str().as_bytes();
    if n + b.len() > buf.len() {
        return;
    }
    buf[n..n + b.len()].copy_from_slice(b);
    let _ = ulib::fs::write(LOG, &buf[..n + b.len()]);
}

ulib::entry!(main);

const LINE: usize = 128;
const HIST: usize = 8;
const MAX_VARS: usize = 28;
/// Scripts dentro de scripts (e `for` dentro de `for`): limite de profundidade.
const DEPTH_MAX: usize = 8;
/// Tamanho máximo de um script.
const SCRIPT_MAX: usize = 12288;
const STATE_VERSION: u32 = 2;
/// Um espaço que faz parte de uma palavra (entre aspas ou escapado com `\`, ex.: "arquivo com espaco.txt"):
/// o `expand` o troca por este caractere para o resto do shell não partir a palavra; `unsp` o devolve.
const SP: char = '\u{1f}';
/// Linha de comando depois de `$(...)` e `$variavel`, em bytes. Passou disso: ERRO e o comando NAO roda. O sh nunca corta calado:
/// no #0184 a lista de cargas do rig foi cortada sem aviso e o teste deu OK com 83 de 251 passos.
const LMAX: usize = 512;
/// Teto do `limite=` de uma linha do plano (tplano). Era 7200 s e cortava em silencio o `autoconf limite=14400` (#0195, #0199):
/// o autoconf tem orcamento interno de 180 min e o limite do plano e >= 4x o esperado (regra do usuario 2026-12-05 14:22).
/// O teto NAO e o limite de nenhum teste (cada plano diz o seu); so barra erro de digitacao. 86400 s = 24 h: 6x o maior limite
/// de hoje (autoconf 14400 s) e cabe o soak longo da camada 5 da validacao (horas). Decisao do usuario 2026-12-05 16:29.
const TETO_LIMITE_S: u64 = 86400;
/// Cada argumento de script ($1..$9), em bytes (passou: ERRO, o script nao roda).
const ARGMAX: usize = 96;
/// Valor de uma variavel, em bytes (passou: ERRO, a variavel nao muda).
const VALMAX: usize = 128;
/// Argumentos de um programa de /bin: o kernel guarda ate 255 bytes (task::spawn_user) e descarta TODOS se passar de 256.
const PROG_ARGS_MAX: usize = 255;
type Lin = Text<LMAX>;
/// Saída capturada de um comando com `>`/`>>` (até esse tamanho) e arquivo lido para o `>>`.
const CAP_MAX: usize = 8 * 1024;
const APPEND_MAX: usize = 24 * 1024;
const MAX_JOBS: usize = 8;

/// Comandos internos (Tab os completa).
const BUILTINS: [&str; 60] = [
    "help", "ls", "cd", "pwd", "cat", "echo", "ps", "kill", "info", "dmesg", "audio", "lsusb", "uptime", "clear",
    "reboot", "poweroff", "exit", "set", "unset", "env", "source", "test", "true", "false", "sleep", "read", "for",
    "mkdir", "rm", "mv", "cp", "touch", "write", "date", "jobs", "wait", "fg", "head", "grep", "timeout", "tstart",
    "ck", "ckeq", "tinfo", "tmanual", "tend", "tedit", "tpass", "drain", "eachline", "history", "tplano",
    "tquiet", "tconta", "tabre", "tmarca", "tstep", "tfecha", "tfim", "tparcial",
];

#[derive(Clone, Copy)]
struct Var {
    name: Text<12>,
    value: Text<VALMAX>,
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
    deck: Deck,
    vars: [Var; MAX_VARS],
    nvars: usize,
    /// Argumentos do script em execução: $0 = o script, $1.. = argumentos.
    args: [Text<ARGMAX>; 10],
    /// A linha em montagem nao coube (Lin): `cortou` vira ERRO.
    cut: core::cell::Cell<bool>,
    /// Dentro de aspas, os curingas do VALOR de uma variavel ou de `$(...)` nao expandem (veja `put`).
    litmode: core::cell::Cell<bool>,
    nargs: usize,
    /// Código de saída do último comando ($?).
    status: i32,
    depth: usize,
    /// Programas em segundo plano (pid, nome).
    jobs: [(u64, Text<16>); MAX_JOBS],
    njobs: usize,
    /// `timeout S cmd`: tempo limite (ms) dos programas e instante (uptime, ms) em que os scripts são cortados.
    limit_ms: u64,
    deadline: u64,
    expired: bool,
    /// Roteiro de teste (`tstart`, `ck`, `ckeq`, `tinfo`, `tmanual`, `tend`): contadores e o tamanho do texto em TBUF.
    tlen: usize,
    tpass: u32,
    tfail: u32,
    /// Passos do plano na tela (docs/TESTES.md, `tconta`/`tabre`/`tstep`/`tfim`): total, atual, falhos e o primeiro que falhou.
    tp_n: u32,
    tp_i: u32,
    tp_fail: u32,
    tp_first: Text<80>,
    tp_cur: Text<80>,
    tp_open: bool,
    tp_marked: bool,
    tp_base: u32,
    tfail_all: u32,
    /// Sessao em andamento (`tabre`): falhas ja contadas, base de falhas e marca, para o caso de a sessao so ter passos de filhos.
    tp_sfail: u32,
    tp_sbase: u32,
    tp_smarked: bool,
    tp_sname: Text<80>,
    /// Alguma sessao terminou PARCIAL (rodada intermediaria de teste com reinicios): estado neutro, nao falha.
    tp_parcial: bool,
    /// Teclas simuladas por `tedit` (a edição de linha as lê antes do teclado).
    keys: [u8; 96],
    nkeys: usize,
    kpos: usize,
    scripted: bool,
    /// Ctrl+C: a rodada (scripts, for, eachline) é abortada até o próximo prompt.
    aborted: bool,
}

/// Linhas do resultado de um roteiro de teste (`ck`, `ckeq`...), gravadas por `tend`.
static mut TBUF: [u8; 6144] = [0; 6144];
/// Arquivo de resultado montado por `tend` (cabeçalho + TBUF).
static mut OUTBUF: [u8; 6400] = [0; 6400];
/// Saída capturada de `$(...)` e de `ck`.
static mut SUBBUF: [u8; 2048] = [0; 2048];
static mut CKBUF: [u8; 1024] = [0; 1024];
/// Arquivo lido por `head` e `grep`. Tamanho (OK do usuario 2026-12-07, via gestora): era 16 KB e o `grep` do `real_pareado` do #0213
/// falhou porque a linha estava no byte 18268 de um resumo de 19578 B. A maior saida de teste que nao e traco, na colheita do #0213,
/// e um resultado.txt do rig de 150681 B (rig_p2c/a192000): 256 KB cobre com ~70% de folga. E .bss (o ELF nao cresce; o carregador so
/// aloca as paginas). Arquivo maior que o buffer: `head`/`grep` avisam que leram so os primeiros 256 KB.
const TXTMAX: usize = 256 * 1024;
static mut TXTBUF: [u8; TXTMAX] = [0; TXTMAX];
/// Lista do plano lida por `tconta`.
static mut LISTBUF: [u8; 4096] = [0; 4096];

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

/// Modo `sh script LIMITE CAMINHO [args]`: devolve o status do roteiro (124 se o prazo estourou).
fn run_script_mode(rest: &str) -> i32 {
    let mut sh = Shell::new();
    let (lim, resto) = rest.split_once(' ').unwrap_or((rest, ""));
    let (path, args) = resto.trim().split_once(' ').unwrap_or((resto.trim(), ""));
    let secs = lim.parse::<u64>().unwrap_or(0);
    if path.is_empty() {
        println!("uso: sh script LIMITE CAMINHO [args]");
        return 2;
    }
    if secs > 0 {
        sh.limit_ms = secs * 1000;
        sh.deadline = ulib::uptime_ms() + secs * 1000;
    }
    sh.expired = false;
    let ok = sh.run_script(path, args.trim());
    if sh.expired {
        124
    } else if !ok && sh.status == 0 {
        1
    } else {
        sh.status
    }
}

fn main() {
    // `sh script LIMITE CAMINHO [args]` (usado pelo app `testes`): roda UM roteiro e sai com o status (124 = cortado por tempo),
    // sem laco interativo, sem restaurar nem salvar /state/sh.bin e sem /init.sh: cada sessao do plano comeca com a tabela de
    // variaveis e a pilha do sh zeradas. LIMITE em segundos (0 = sem limite); o limite vale para o roteiro e seus filhos.
    if let Some(rest) = ulib::args().trim().strip_prefix("script ") {
        ulib::exit(run_script_mode(rest.trim()) as i64)
    }
    let mut sh = Shell::new();
    let restored = ulib::state::load(STATE_VERSION, |r| sh.load_state(r));
    hist_load(); // o histórico vem do arquivo (/dados/historico_sh.txt)
    println!();
    println!("LeanOS shell (pid {}). Digite 'help' para ver os comandos.", ulib::getpid());
    println!("Voltar ao menu: tecla Menu do D6 (S-F3, ou o comando exit).");
    // Primeira abertura depois do boot: roda o /init.sh (se existir) para montar o ambiente.
    // `sh autorun` (linha do /autostart do pacote): roda o /init.sh MESMO com estado restaurado. Sem isso o autorun dos testes
    // parava em silencio depois do 1o desligamento pelo menu (o estado do sh vai para /state/sh.bin). docs/TESTES.md, "Autorun".
    let autorun = ulib::args().split_whitespace().any(|a| a == "autorun");
    if (!restored || autorun) && ulib::fs::stat("/init.sh").is_some() {
        sh.run_script("/init.sh", "");
    }
    loop {
        // Se um runner de testes foi abortado no meio (Ctrl+C), a tela volta a mostrar tudo.
        ulib::redirect::mute(false);
        ulib::quiet(false);
        let line = sh.edit_line(true, "");
        sh.aborted = false;
        if let Flow::Exit(_) = sh.execute(line.as_str()) {
            sh.save_state();
            ulib::exit(0)
        }
        sh.aborted = false;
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

/// Apaga os bytes [a, b) da linha (a cursor em `b`): o cursor volta para `a` e o resto da linha e redesenhado.
fn delete_range(line: &mut Text<LINE>, a: usize, b: usize) {
    let s = line.as_str();
    let mut t = Text::<LINE>::new();
    t.push_str(&s[..a]);
    t.push_str(&s[b..]);
    cursor(false, b - a);
    *line = t;
    redraw_tail(line, a, b - a);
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
    if is_loop(seg) {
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
                b'$' if b.get(i + 1) == Some(&b'(') => {
                    i = skip_paren(b, i + 2);
                    continue;
                }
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

/// Caracteres de padrao que vieram entre aspas ou escapados: viram estes marcadores ate o fim da expansao (nao casam como curinga).
const LIT_STAR: u8 = 0x1d;
const LIT_QUEST: u8 = 0x1c;
const LIT_BRACK: u8 = 0x1b;

/// Um `[...]` que comeca em `p[pi]`: Some((casou com c, indice depois do ']')). None = nao ha ']' (o '[' e literal).
fn glob_class(p: &[u8], pi: usize, c: u8) -> Option<(bool, usize)> {
    let mut j = pi + 1;
    let neg = matches!(p.get(j), Some(b'!') | Some(b'^'));
    if neg {
        j += 1;
    }
    let ini = j;
    let mut ok = false;
    loop {
        let &a = p.get(j)?;
        if a == b']' && j > ini {
            return Some((ok != neg, j + 1));
        }
        if p.get(j + 1) == Some(&b'-') && p.get(j + 2).is_some_and(|&z| z != b']') {
            if a <= c && c <= p[j + 2] {
                ok = true;
            }
            j += 3;
        } else {
            if a == c {
                ok = true;
            }
            j += 1;
        }
    }
}

/// `*` (qualquer sequencia), `?` (um caractere), `[abc]`, `[a-z]`, `[!abc]`. A caixa conta. Marcadores LIT_* casam como o proprio caractere.
fn glob_match(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    while si < s.len() {
        let mut advance = None;
        if pi < p.len() {
            match p[pi] {
                b'*' => {
                    star = Some((pi + 1, si));
                    pi += 1;
                    continue;
                }
                b'?' => advance = Some((pi + 1, si + 1)),
                b'[' => {
                    if let Some((ok, next)) = glob_class(p, pi, s[si]) {
                        if ok {
                            advance = Some((next, si + 1));
                        }
                    } else if s[si] == b'[' {
                        advance = Some((pi + 1, si + 1));
                    }
                }
                m => {
                    let lit = match m {
                        LIT_STAR => b'*',
                        LIT_QUEST => b'?',
                        LIT_BRACK => b'[',
                        o => o,
                    };
                    if lit == s[si] {
                        advance = Some((pi + 1, si + 1));
                    }
                }
            }
        }
        match advance {
            Some((np, ns)) => {
                pi = np;
                si = ns;
            }
            None => match star {
                Some((sp, ss)) => {
                    pi = sp;
                    si = ss + 1;
                    star = Some((sp, ss + 1));
                }
                None => return false,
            },
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

/// A palavra tem curinga de verdade (nao entre aspas/escapado)? `[` so conta com um `]` depois.
fn has_glob(w: &str) -> bool {
    let b = w.as_bytes();
    b.iter().enumerate().any(|(i, &c)| c == b'*' || c == b'?' || (c == b'[' && b[i + 1..].contains(&b']')))
}

/// Volta os marcadores LIT_* aos caracteres de verdade.
fn restore_lit(s: &str) -> Lin {
    let mut t = Lin::new();
    for c in s.chars() {
        let mut b = [0u8; 4];
        let r: &str = match c {
            '\u{1d}' => "*",
            '\u{1c}' => "?",
            '\u{1b}' => "[",
            _ => c.encode_utf8(&mut b),
        };
        t.push_str(r);
    }
    t
}

/// Devolve os espaços de palavra (SP) a espaços de verdade (para caminhos, textos e argumentos).
fn unsp(s: &str) -> Lin {
    let mut t = Lin::new();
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


/// `for ...` e `eachline ...` levam a linha inteira (o corpo é expandido a cada volta).
fn is_loop(s: &str) -> bool {
    let t = s.trim_start();
    t.starts_with("for ") || t.starts_with("eachline ")
}

/// `i` está logo depois de `$(`: devolve a posição depois do `)` que fecha (ou o fim do texto).
fn skip_paren(b: &[u8], mut i: usize) -> usize {
    let mut depth = 1;
    while i < b.len() && depth > 0 {
        match b[i] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    i
}

// Aritmética de `$((...))`: inteiros com + - * / % e parênteses.
fn ar_skip(b: &[u8], i: &mut usize) {
    while b.get(*i) == Some(&b' ') {
        *i += 1;
    }
}

fn ar_atom(b: &[u8], i: &mut usize) -> Option<i64> {
    ar_skip(b, i);
    match *b.get(*i)? {
        b'-' => {
            *i += 1;
            Some(-ar_atom(b, i)?)
        }
        b'(' => {
            *i += 1;
            let v = ar_sum(b, i)?;
            ar_skip(b, i);
            if b.get(*i) == Some(&b')') {
                *i += 1;
                Some(v)
            } else {
                None
            }
        }
        d if d.is_ascii_digit() => {
            let mut v = 0i64;
            while let Some(&d) = b.get(*i).filter(|d| d.is_ascii_digit()) {
                v = v.checked_mul(10)?.checked_add((d - b'0') as i64)?;
                *i += 1;
            }
            Some(v)
        }
        _ => None,
    }
}

fn ar_prod(b: &[u8], i: &mut usize) -> Option<i64> {
    let mut v = ar_atom(b, i)?;
    loop {
        ar_skip(b, i);
        match b.get(*i) {
            Some(b'*') => {
                *i += 1;
                v = v.checked_mul(ar_atom(b, i)?)?;
            }
            Some(op @ (b'/' | b'%')) => {
                *i += 1;
                let r = ar_atom(b, i)?;
                if r == 0 {
                    return None;
                }
                v = if *op == b'/' { v / r } else { v % r };
            }
            _ => return Some(v),
        }
    }
}

fn ar_sum(b: &[u8], i: &mut usize) -> Option<i64> {
    let mut v = ar_prod(b, i)?;
    loop {
        ar_skip(b, i);
        match b.get(*i) {
            Some(b'+') => {
                *i += 1;
                v = v.checked_add(ar_prod(b, i)?)?;
            }
            Some(b'-') => {
                *i += 1;
                v = v.checked_sub(ar_prod(b, i)?)?;
            }
            _ => return Some(v),
        }
    }
}

/// Pega o próximo comando simples (até `;`, `&&` ou `||` fora de aspas). Retorna (comando, o que o
/// liga ao seguinte, resto). Um `for` leva a linha inteira (o corpo dele pode ter `;`).
fn split_command(s: &str) -> (&str, Op, &str) {
    if is_loop(s) {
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
                b'$' if b.get(i + 1) == Some(&b'(') => {
                    i = skip_paren(b, i + 2);
                    continue;
                }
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

// ---------------------------------------------------------------- histórico persistente
// As linhas digitadas ficam num buffer estático (uma por linha, até HLINES linhas e HBYTES bytes) e vão para o arquivo
// /dados/historico_sh.txt (sem /dados não persiste, sem erro), então sobrevivem a sair do shell e a reiniciar.
// Só as linhas DIGITADAS entram (`execute`): o /init.sh, os scripts e os roteiros de teste não passam por aqui.
const HLINES: usize = 500;
const HBYTES: usize = 48 * 1024;
static mut HBUF: [u8; HBYTES] = [0; HBYTES];
static mut HLEN: usize = 0;
static mut HCOUNT: usize = 0;

fn hist_text() -> &'static str {
    let b = unsafe { &*(&raw const HBUF) };
    core::str::from_utf8(&b[..unsafe { HLEN }]).unwrap_or("")
}

fn hist_count() -> usize {
    unsafe { HCOUNT }
}

/// A linha de índice `i` (0 = a mais antiga; o número mostrado por `history` é i + 1).
fn hist_line(i: usize) -> &'static str {
    hist_text().lines().nth(i).unwrap_or("")
}

fn hist_drop_first() {
    let b = unsafe { &mut *(&raw mut HBUF) };
    let len = unsafe { HLEN };
    let cut = b[..len].iter().position(|&c| c == b'\n').map_or(len, |p| p + 1);
    b.copy_within(cut..len, 0);
    unsafe {
        HLEN = len - cut;
        HCOUNT = HCOUNT.saturating_sub(1);
    }
}

/// Acrescenta uma linha (sem repetir a anterior). Retorna true se entrou.
fn hist_add(line: &str) -> bool {
    let line = line.trim();
    if line.is_empty() || line.len() >= HBYTES / 4 || line.contains('\n') {
        return false;
    }
    if hist_count() > 0 && hist_line(hist_count() - 1) == line {
        return false;
    }
    while hist_count() >= HLINES || unsafe { HLEN } + line.len() + 1 > HBYTES {
        hist_drop_first();
    }
    let b = unsafe { &mut *(&raw mut HBUF) };
    let len = unsafe { HLEN };
    b[len..len + line.len()].copy_from_slice(line.as_bytes());
    b[len + line.len()] = b'\n';
    unsafe {
        HLEN = len + line.len() + 1;
        HCOUNT += 1;
    }
    true
}

fn hist_clear() {
    unsafe {
        HLEN = 0;
        HCOUNT = 0;
    }
}

const HPATH: &str = "/dados/historico_sh.txt";

/// Só existe histórico em disco com o /dados montado; sem ele o shell funciona igual, só que sem persistir (e sem erro).
fn hist_disk() -> bool {
    matches!(ulib::fs::stat("/dados"), Some((_, true)))
}

/// Linhas com segredo nunca vão para o arquivo (continuam nas setas até fechar o shell): chaves, senhas, tokens.
fn hist_secret(line: &str) -> bool {
    let mut low = Text::<256>::new();
    for c in line.bytes().take(255) {
        low.push_str(core::str::from_utf8(&[c.to_ascii_lowercase()]).unwrap_or("?"));
    }
    ["retorno.key", ".key", "senha", "password", "passwd", "token", "secret", "segredo", "apikey", "api_key", "chave"]
        .iter()
        .any(|w| low.as_str().contains(w))
}

/// Grava o histórico no arquivo (só com o /dados montado).
fn hist_save() -> bool {
    if !hist_disk() {
        return true;
    }
    let b = unsafe { &*(&raw const HBUF) };
    let data = &b[..unsafe { HLEN }];
    if data.is_empty() {
        // Historico vazio = sem arquivo. Regravar por cima de um arquivo de 0 bytes no exFAT deixou entradas de diretorio repetidas
        // (hipotese: o driver cria uma entrada nova quando o arquivo nao tem cluster); apagar e recriar evita.
        return ulib::fs::stat(HPATH).is_none() || ulib::fs::remove(HPATH);
    }
    let text = core::str::from_utf8(data).unwrap_or("");
    // Sem segredos: se alguma linha for secreta, grava so as outras (buffer pequeno e estatico, a pilha do sh e de 64 KiB).
    if !text.lines().any(hist_secret) {
        return ulib::fs::write(HPATH, data);
    }
    static mut LIMPO: [u8; HBYTES] = [0; HBYTES];
    let out = unsafe { &mut *(&raw mut LIMPO) };
    let mut n = 0;
    for l in text.lines().filter(|l| !hist_secret(l)) {
        out[n..n + l.len()].copy_from_slice(l.as_bytes());
        out[n + l.len()] = b'\n';
        n += l.len() + 1;
    }
    ulib::fs::write(HPATH, &out[..n])
}

/// Lê o histórico do arquivo do /dados. Retorna quantas linhas leu.
fn hist_load() -> usize {
    hist_clear();
    let b = unsafe { &mut *(&raw mut HBUF) };
    for path in [HPATH] {
        if !hist_disk() || ulib::fs::stat(path).is_none() {
            continue;
        }
        let Some(n) = ulib::read_file(path, b) else { continue };
        let Ok(text) = core::str::from_utf8(&b[..n]) else { continue };
        let lines = text.lines().count();
        // Só aceita arquivo terminado em quebra de linha e dentro dos limites; senão recomeça vazio.
        if text.ends_with('\n') {
            unsafe {
                HLEN = n;
                HCOUNT = lines;
            }
            while hist_count() > HLINES {
                hist_drop_first();
            }
            return lines;
        }
        hist_clear();
    }
    0
}

/// Expansão com `!` (como o bash, só no começo de uma palavra): `!!` a última linha, `!n` a linha número n (do `history`),
/// `!-n` a n-ésima contando de trás, `!texto` a última que começa com texto, `!?texto` a última que contém texto.
/// Aspas simples e `\!` protegem. Retorna Ok(None) se não havia nada a expandir, Err(mensagem) se o evento não existe.
fn bang_expand(line: &str) -> Result<Option<Text<256>>, Text<96>> {
    let b = line.as_bytes();
    let mut out = Text::<256>::new();
    let (mut quote, mut i, mut changed) = (0u8, 0usize, false);
    while i < b.len() {
        let c = b[i];
        let mut e = i + 1;
        while e < b.len() && !line.is_char_boundary(e) {
            e += 1;
        }
        if quote == b'\'' {
            if c == b'\'' {
                quote = 0;
            }
        } else if c == b'\'' {
            quote = b'\'';
        } else if c == b'\\' && i + 1 < b.len() {
            let mut e2 = i + 2;
            while e2 < b.len() && !line.is_char_boundary(e2) {
                e2 += 1;
            }
            out.push_str(&line[i..e2]);
            i = e2;
            continue;
        } else if c == b'!' {
            let start_of_word = i == 0 || matches!(b[i - 1], b' ' | b'\t' | b';' | b'&' | b'|' | b'(');
            let next = b.get(i + 1).copied().unwrap_or(b' ');
            if start_of_word && !matches!(next, b' ' | b'\t' | b'=' | b'(') {
                // a palavra do evento vai até o próximo espaço
                let end = line[i + 1..].find([' ', '\t']).map_or(b.len(), |p| i + 1 + p);
                let word = &line[i + 1..end];
                let count = hist_count();
                let mut ev = || -> Option<usize> {
                    if word == "!" {
                        return count.checked_sub(1);
                    }
                    if let Some(n) = word.strip_prefix('-').and_then(|d| d.parse::<usize>().ok()) {
                        return if n >= 1 && n <= count { Some(count - n) } else { None };
                    }
                    if let Ok(n) = word.parse::<usize>() {
                        return if n >= 1 && n <= count { Some(n - 1) } else { None };
                    }
                    if let Some(t) = word.strip_prefix('?') {
                        let t = t.strip_suffix('?').unwrap_or(t);
                        return (0..count).rev().find(|&k| hist_line(k).contains(t));
                    }
                    (0..count).rev().find(|&k| hist_line(k).starts_with(word))
                };
                let Some(k) = ev() else {
                    let mut m = Text::<96>::new();
                    m.push_str("!");
                    m.push_str(word);
                    m.push_str(": event not found");
                    return Err(m);
                };
                out.push_str(hist_line(k));
                changed = true;
                i = end;
                continue;
            }
        }
        out.push_str(&line[i..e]);
        i = e;
    }
    Ok(if changed { Some(out) } else { None })
}

impl Shell {
    fn new() -> Self {
        let mut sh = Shell {
            cwd: Text::new(),
            deck: Deck::new(),
            vars: [NO_VAR; MAX_VARS],
            nvars: 0,
            args: [Text::new(); 10],
            cut: core::cell::Cell::new(false),
            litmode: core::cell::Cell::new(false),
            nargs: 0,
            status: 0,
            depth: 0,
            jobs: [(0, Text::new()); MAX_JOBS],
            njobs: 0,
            limit_ms: 0,
            deadline: 0,
            expired: false,
            tlen: 0,
            tpass: 0,
            tfail: 0,
            tp_n: 0,
            tp_i: 0,
            tp_fail: 0,
            tp_first: Text::<80>::new(),
            tp_cur: Text::<80>::new(),
            tp_open: false,
            tp_marked: false,
            tp_base: 0,
            tfail_all: 0,
            tp_sfail: 0,
            tp_sbase: 0,
            tp_smarked: false,
            tp_sname: Text::<80>::new(),
            tp_parcial: false,
            keys: [0; 96],
            nkeys: 0,
            kpos: 0,
            scripted: false,
            aborted: false,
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
        // Estados antigos guardavam as últimas 8 linhas aqui: lê e descarta (o histórico agora é o arquivo historico_sh.txt).
        let n = (r.get_u8() as usize).min(HIST);
        for _ in 0..n {
            let _ = r.get_str();
        }
        let nv = (r.get_u8() as usize).min(MAX_VARS);
        let mut vars = [NO_VAR; MAX_VARS];
        for v in vars.iter_mut().take(nv) {
            v.name = Text::from_str(r.get_str());
            v.value = Text::from_str(r.get_str());
        }
        if !r.failed() && cwd.as_str().starts_with('/') {
            self.cwd = cwd;
            self.vars = vars;
            self.nvars = nv;
        }
    }

    fn save_state(&self) {
        ulib::state::save(STATE_VERSION, |w: &mut StateWriter| {
            w.put_str(self.cwd.as_str());
            w.put_u8(0); // sem histórico aqui: ele fica no arquivo historico_sh.txt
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
        if name.len() > 12 || value.len() > VALMAX {
            println!("sh: ERRO: variavel {name}: nome ate 12 bytes e valor ate {VALMAX} (veio {}): NAO gravada", value.len());
            self.status = 2;
            return false;
        }
        if let Some(i) = self.find_var(name) {
            self.vars[i].value = Text::from_str(value);
            return true;
        }
        if self.nvars >= MAX_VARS {
            // nunca falhar calado (#0193: o estado restaurado encheu a tabela e o autorun repetiu o plano sem aviso)
            println!("sh: ERRO: variavel {name}: tabela de variaveis cheia ({MAX_VARS}): NAO gravada (unset libera)");
            self.status = 2;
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

    /// Acrescenta `s` a `out`; se nao couber, marca o corte (o comando vira ERRO em vez de rodar cortado).
    fn put<const N: usize>(&self, out: &mut Text<N>, s: &str) {
        if out.len() + s.len() > N {
            self.cut.set(true);
        }
        if self.litmode.get() && s.bytes().any(|b| matches!(b, b'*' | b'?' | b'[')) {
            // valor entre aspas ("$X"): os curingas dele nao expandem (marcadores LIT_*, restaurados no fim)
            for c in s.chars() {
                let mut b = [0u8; 4];
                out.push_str(match c {
                    '*' => "\u{1d}",
                    '?' => "\u{1c}",
                    '[' => "\u{1b}",
                    _ => c.encode_utf8(&mut b),
                });
            }
            return;
        }
        out.push_str(s);
    }

    /// A linha foi cortada ao montar ou expandir? Avisa, status 2 e true: o chamador NAO roda o comando.
    fn cortou(&mut self, o_que: &str) -> bool {
        if !self.cut.replace(false) {
            return false;
        }
        println!("sh: ERRO: {o_que} passa de {LMAX} bytes: comando NAO executado (o sh nao corta linha)");
        self.status = 2;
        true
    }

    /// Valor de `$nome` (variável do usuário ou especial: ? # PWD 0..9).
    fn value_of(&self, name: &str, out: &mut Lin) {
        use core::fmt::Write;
        match name {
            "?" => {
                let _ = write!(out, "{}", self.status);
            }
            "#" => {
                let _ = write!(out, "{}", self.nargs);
            }
            "PWD" => self.put(out, self.cwd.as_str()),
            d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => {
                self.put(out, self.args[(d.as_bytes()[0] - b'0') as usize].as_str());
            }
            n => {
                if let Some(v) = self.get_var(n) {
                    self.put(out, v);
                }
            }
        }
    }

    /// Expande `$variáveis` e tira as aspas: '...' é literal, "..." expande, `\` escapa o próximo.
    fn expand(&self, src: &str) -> Lin {
        self.expand_g(src, false)
    }

    /// `mark`: `*`, `?` e `[` entre aspas ou escapados viram marcadores LIT_* (para `glob_line` nao expandi-los).
    fn expand_g(&self, src: &str, mark: bool) -> Lin {
        let lit = |c: &str| -> &'static str {
            match (mark, c) {
                (true, "*") => "\u{1d}",
                (true, "?") => "\u{1c}",
                (true, "[") => "\u{1b}",
                _ => "",
            }
        };
        let saved_lit = self.litmode.replace(false);
        let mut out = Lin::new();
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
                    let l = lit(esc);
                    self.put(&mut out, if esc == " " { "\u{1f}" } else if !l.is_empty() { l } else { esc });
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
                        self.put(&mut out, "$"); // "$" sozinho fica como está
                    } else {
                        self.litmode.set(mark && quote != 0);
                        self.value_of(name, &mut out);
                        self.litmode.set(false);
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
                    let l = if quote != 0 { lit(&src[i..e]) } else { "" };
                    self.put(&mut out, if c == b' ' && quote != 0 { "\u{1f}" } else if !l.is_empty() { l } else { &src[i..e] });
                    i = e - 1;
                }
            }
            i += 1;
        }
        self.litmode.set(saved_lit);
        out
    }

    /// Globbing nos argumentos (nao no nome do comando nem em `NOME=valor`): cada palavra com `*`, `?`, `[..]` e sem aspas vira os nomes
    /// que casam no diretorio do trecho antes do ultimo `/` (so o ultimo componente), em ordem de bytes. Sem casamento, fica o texto
    /// literal (como o sh do Unix). No fim os marcadores LIT_* voltam a ser `*`, `?`, `[`. 
    /// A pilha do sh e de 64 KiB e cada nivel de `$(...)`/script empilha run_simple: o caminho comum (sem curinga) nao pode crescer o
    /// quadro. Por isso a expansao de verdade fica fora de linha (`glob_slow`) e so roda quando ha curinga ou marcador.
    #[inline(always)]
    fn glob_line(&self, x: &mut Lin) {
        if x.as_bytes().iter().any(|&b| (LIT_BRACK..=LIT_STAR).contains(&b)) || x.as_str().split(' ').any(has_glob) {
            self.glob_slow(x);
        }
    }

    #[inline(never)]
    fn glob_slow(&self, x: &mut Lin) {
        let mut out = Lin::new();
        let mut first = true;
        let mut plain = false; // NOME=valor: nada a expandir
        for w in x.as_str().split(' ').filter(|w| !w.is_empty()) {
            if first {
                if let Some(eq) = w.find('=') {
                    plain = valid_name(&w[..eq]);
                }
            }
            if !out.is_empty() {
                self.put(&mut out, " ");
            }
            if first || plain || !has_glob(w) || !self.glob_word(w, &mut out) {
                self.put(&mut out, w);
            }
            first = false;
        }
        *x = restore_lit(out.as_str());
    }

    /// Expande uma palavra em `out` (nomes separados por espaco; espaco dentro do nome vira SP). false = nada casou (ou o curinga esta no
    /// diretorio e nao no ultimo componente): o chamador usa a palavra como veio.
    fn glob_word(&self, w: &str, out: &mut Lin) -> bool {
        static mut GBUF: [u8; 16384] = [0; 16384];
        let cut = w.rfind('/').map_or(0, |i| i + 1);
        let (dirp, pat) = (&w[..cut], &w[cut..]);
        if has_glob(dirp) || !has_glob(pat) {
            return false;
        }
        let dir = restore_lit(unsp(dirp).as_str());
        let dir = self.resolve(if dir.is_empty() { "." } else { dir.as_str() });
        let buf = unsafe { &mut *(&raw mut GBUF) };
        let Some(list) = ulib::readdir(dir.as_str(), buf) else { return false };
        let pat_b = pat.as_bytes();
        let mut idx = [(0u16, 0u16); 128];
        let mut n = 0;
        for name in list.lines() {
            let name = name.trim_end_matches('/');
            if name.is_empty() || (name.starts_with('.') && !pat.starts_with('.')) || !glob_match(pat_b, name.as_bytes()) {
                continue;
            }
            if n == idx.len() {
                self.cut.set(true); // mais nomes do que cabe: ERRO, o comando nao roda (nunca corta calado)
                break;
            }
            let at = name.as_ptr() as usize - list.as_ptr() as usize;
            idx[n] = (at as u16, name.len() as u16);
            n += 1;
        }
        if n == 0 {
            return false;
        }
        let nm = |e: (u16, u16)| &list.as_bytes()[e.0 as usize..(e.0 + e.1) as usize];
        for i in 1..n {
            let mut j = i;
            while j > 0 && nm(idx[j]) < nm(idx[j - 1]) {
                idx.swap(j, j - 1);
                j -= 1;
            }
        }
        for (k, &e) in idx[..n].iter().enumerate() {
            if k > 0 {
                self.put(out, " ");
            }
            self.put(out, dirp);
            let name = core::str::from_utf8(nm(e)).unwrap_or("?");
            for c in name.chars() {
                let mut b = [0u8; 4];
                self.put(out, if c == ' ' { "\u{1f}" } else { c.encode_utf8(&mut b) });
            }
        }
        true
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
        let mut hist_pos = hist_count(); // "depois do último" = linha nova
        let mut tabs = 0u32; // Tabs seguidos (o segundo lista as opções)
        if main {
            self.report_jobs();
            self.prompt();
        } else {
            print!("{}", unsp(prompt).as_str());
        }
        draw_cursor(&line, pos);
        loop {
            let key = self.key();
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
                b'\t' if main || self.scripted => {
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
                // Ctrl+U apaga do inicio ate o cursor; Ctrl+K do cursor ate o fim; Ctrl+W a palavra antes do cursor.
                21 => {
                    delete_range(&mut line, 0, pos);
                    pos = 0;
                }
                11 => {
                    let n = line.len();
                    if pos < n {
                        cursor(true, n - pos); // delete_range espera o cursor no fim do trecho
                        delete_range(&mut line, pos, n);
                    }
                }
                23 => {
                    let b = line.as_str().as_bytes();
                    let mut a = pos;
                    while a > 0 && b[a - 1] == b' ' {
                        a -= 1;
                    }
                    while a > 0 && b[a - 1] != b' ' {
                        a -= 1;
                    }
                    if a < pos {
                        delete_range(&mut line, a, pos);
                        pos = a;
                    }
                }
                2 => {
                    // Ctrl+B = seta esquerda
                    if pos > 0 {
                        pos -= 1;
                        cursor(false, 1);
                    }
                }
                6 => {
                    // Ctrl+F = seta direita
                    if pos < line.len() {
                        pos += 1;
                        cursor(true, 1);
                    }
                }
                4 => {
                    // Ctrl+D = Del
                    if pos < line.len() {
                        remove_at(&mut line, pos);
                        redraw_tail(&line, pos, 1);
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
                key @ (ulib::KEY_UP | ulib::KEY_DOWN) if main && hist_count() > 0 => {
                    hist_pos = if key == ulib::KEY_UP { hist_pos.saturating_sub(1) } else { (hist_pos + 1).min(hist_count()) };
                    // Apaga o que está na tela (do fim para o começo) e mostra a linha do histórico.
                    cursor(true, line.len() - pos);
                    for _ in 0..line.len() {
                        print!("\x08");
                    }
                    line = if hist_pos < hist_count() { Text::from_str(hist_line(hist_pos)) } else { Text::new() };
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
                // /bin sempre entra: um PATH guardado no estado (vazio, ou com a caixa de antes de o SO ficar minusculo, ex. /BIN) nao pode
                // deixar o Tab sem os programas do sistema.
                let tem_bin = path.split(':').any(|d| d.trim_end_matches('/') == "/bin");
                let extra = if tem_bin { "" } else { "/bin" };
                for dir in path.split(':').chain(core::iter::once(extra)).filter(|d| !d.is_empty()) {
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
            } else if name == first.as_str() {
                return; // o mesmo nome listado duas vezes (pasta do cartao + embutido, ou 2 pastas do PATH): um candidato so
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
            let mut anterior: &[u8] = &[];
            for &e in &idx[..n] {
                if at(e) == anterior {
                    continue; // repetido
                }
                anterior = at(e);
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

    /// Guarda a linha digitada no histórico e no arquivo (fora de qualquer medição: é antes de o comando rodar).
    fn remember(&mut self, line: &str) {
        if hist_add(line) {
            hist_save();
        }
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
        // `!!`, `!n`, `!texto`...: mostra a linha expandida (como o bash) e é ela que vai ao histórico.
        let expanded;
        let line = match bang_expand(line) {
            Ok(Some(x)) => {
                println!("{}", x.as_str());
                expanded = x;
                expanded.as_str().trim()
            }
            Ok(None) => line,
            Err(msg) => {
                println!("{}", msg.as_str());
                self.status = 1;
                return Flow::Next;
            }
        };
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
        if self.aborted {
            return Flow::Exit(130);
        }
        // `timeout S ...`: passou do prazo, o resto do script/for é cortado.
        if self.deadline != 0 && ulib::uptime_ms() > self.deadline {
            self.expired = true;
            return Flow::Exit(124);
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
                // `$(cmd)` e `$((conta))` viram o resultado antes de partir em `>` e de expandir.
                let seg_s = if seg.contains("$(") && !is_loop(seg) {
                    self.subst(seg)
                } else {
                    if seg.len() > LMAX {
                        self.cut.set(true);
                    }
                    Lin::from_str(seg)
                };
                if self.cortou("a linha") {
                    return Flow::Next;
                }
                let (cmd, redir) = split_redirect(seg_s.as_str().trim());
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
        if self.cortou("a linha expandida") {
            return Flow::Next;
        }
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
        if cmdline.starts_with("eachline ") {
            return self.do_eachline(cmdline);
        }
        let mut x = self.expand_g(cmdline, true);
        self.glob_line(&mut x);
        if self.cortou("a linha expandida") {
            return Flow::Next;
        }
        let line = x.as_str().trim();
        if line.is_empty() {
            return Flow::Next;
        }
        // NOME=valor (o '=' vem antes de qualquer espaço).
        if let Some(eq) = line.find('=') {
            if !line[..eq].contains(' ') && valid_name(&line[..eq]) {
                if !self.set_var(&line[..eq], &line[eq + 1..]) {
                    // nome/valor grande demais ou tabela cheia: o set_var ja avisou (ERRO, status 2)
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
            "ls" | "cat" | "rm" | "cp" | "mv" if self.multi_args(cmd, rest) => self.run_multi(cmd, rest),
            "ls" => {
                let dir = self.resolve(rest);
                // um arquivo (ex.: o que `ls *.txt` achou): mostra o nome, como o Unix
                if let Some((_, false)) = ulib::fs::stat(dir.as_str()) {
                    println!("{}", unsp(rest).as_str());
                    true
                } else {
                    ls(dir.as_str())
                }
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
                let buf = scratch();
                print!("{}", ulib::ps(buf));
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
                let buf = &mut scratch()[..2048]; // sysinfo cresceu (ticks/IRQs por nucleo); buffer estatico
                print!("{}", ulib::sysinfo(buf));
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
                        let (mut late, mut quiet) = (true, false); // padrao: modo TARDIO; `a` = modo atual (fallback)
                        for t in it.by_ref() {
                            match t {
                                "t" => late = true,
                                "a" => late = false,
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
                let buf = scratch();
                print!("{}", ulib::usb_list(buf));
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
            "head" | "grep" => self.cmd_text(cmd, rest),
            "tstart" | "ck" | "ckeq" | "tinfo" | "tmanual" | "tend" | "tpass" => self.cmd_t(cmd, rest),
            "tquiet" | "tconta" | "tabre" | "tmarca" | "tstep" | "tfecha" | "tfim" | "tparcial" => self.cmd_passos(cmd, rest),
            "tplano" => {
                // tplano VAR_LIMITE VAR_RESTO palavras...: tira `limite=SEGUNDOS` (1..TETO_LIMITE_S) das palavras do plano
                // (VAR_LIMITE só muda se ele existir) e guarda as outras, separadas por espaço, em VAR_RESTO.
                use core::fmt::Write;
                let mut it = rest.split_whitespace();
                if let (Some(lv), Some(rv)) = (it.next(), it.next()) {
                    let mut left = Text::<64>::new();
                    for w in it {
                        if let Some(n) = w.strip_prefix("limite=") {
                            if let Ok(v) = n.parse::<u64>() {
                                let mut t = Text::<12>::new();
                                let _ = write!(t, "{}", v.clamp(1, TETO_LIMITE_S));
                                self.set_var(lv, t.as_str());
                            }
                            continue;
                        }
                        if !left.is_empty() {
                            left.push_str(" ");
                        }
                        left.push_str(w);
                    }
                    self.set_var(rv, left.as_str())
                } else {
                    println!("uso: tplano VAR_LIMITE VAR_RESTO palavras...");
                    false
                }
            }
            "history" => self.cmd_history(rest),
            "tedit" => self.cmd_tedit(rest),
            "drain" => {
                // descarta o que estiver na fila do teclado (os testes do QEMU digitam enquanto um script roda)
                while ulib::try_getchar().is_some() {}
                true
            }
            "timeout" => {
                let flow = self.cmd_timeout(rest);
                if let Flow::Exit(_) = flow {
                    return flow;
                }
                return Flow::Next;
            }
            "sleep" => {
                // sleep N: N segundos (aceita décimos: 0.5).
                let (whole, frac) = rest.split_once('.').unwrap_or((rest, ""));
                let ms = whole.parse::<u64>().unwrap_or(0) * 1000
                    + frac.bytes().next().filter(u8::is_ascii_digit).map_or(0, |d| (d - b'0') as u64 * 100);
                // Em fatias, para o `timeout` poder cortar um sleep comprido.
                let end = ulib::uptime_ms() + ms;
                loop {
                    let now = ulib::uptime_ms();
                    if now >= end || (self.deadline != 0 && now > self.deadline) {
                        break;
                    }
                    ulib::sleep((end - now).min(20));
                }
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

    // ------------------------------------------------------------ $(...), tempo limite, testes

    /// Próxima tecla: primeiro as simuladas por `tedit`, depois o teclado.
    fn key(&mut self) -> u8 {
        if self.kpos < self.nkeys {
            self.kpos += 1;
            return self.keys[self.kpos - 1];
        }
        next_key(&mut self.deck)
    }

    /// Troca `$(comando)` pela saída do comando (só internos; as quebras de linha viram espaços) e
    /// `$((conta))` pelo resultado. Aspas simples protegem; o que vem da saída é escapado.
    fn subst(&mut self, src: &str) -> Lin {
        let mut out = Lin::new();
        let b = src.as_bytes();
        let (mut quote, mut i) = (0u8, 0usize);
        while i < b.len() {
            let c = b[i];
            let mut e = i + 1;
            while e < b.len() && !src.is_char_boundary(e) {
                e += 1;
            }
            if quote == b'\'' {
                if c == b'\'' {
                    quote = 0;
                }
                self.put(&mut out, &src[i..e]);
                i = e;
                continue;
            }
            match c {
                b'\\' if i + 1 < b.len() => {
                    let mut e2 = i + 2;
                    while e2 < b.len() && !src.is_char_boundary(e2) {
                        e2 += 1;
                    }
                    self.put(&mut out, &src[i..e2]);
                    i = e2;
                    continue;
                }
                b'"' => quote = if quote == b'"' { 0 } else { b'"' },
                b'\'' => quote = b'\'',
                b'$' if b.get(i + 1) == Some(&b'(') => {
                    let end = skip_paren(b, i + 2);
                    if end > b.len() || b.get(end - 1) != Some(&b')') {
                        self.put(&mut out, "$"); // sem o `)` que fecha: fica como está
                        i += 1;
                        continue;
                    }
                    let inner = &src[i + 2..end - 1];
                    if inner.starts_with('(') && inner.ends_with(')') && inner.len() >= 2 {
                        use core::fmt::Write;
                        let v = self.arith(&inner[1..inner.len() - 1]);
                        let _ = write!(out, "{v}");
                    } else if !ulib::redirect::active() {
                        ulib::redirect::start(unsafe { &mut *(&raw mut SUBBUF) });
                        let saved = self.status;
                        let _ = self.execute_line(inner);
                        let n = ulib::redirect::stop();
                        self.status = saved;
                        let cap = unsafe { &*(&raw const SUBBUF) };
                        let text = core::str::from_utf8(&cap[..n]).unwrap_or("").trim_end_matches('\n');
                        for ch in text.chars() {
                            let mut buf = [0u8; 4];
                            if ch == '\n' || ch == '\r' {
                                self.put(&mut out, " ");
                            } else {
                                if "\\\"'$;&|<>#".contains(ch) {
                                    self.put(&mut out, "\\");
                                }
                                self.put(&mut out, ch.encode_utf8(&mut buf));
                            }
                        }
                    }
                    i = end;
                    continue;
                }
                _ => {}
            }
            self.put(&mut out, &src[i..e]);
            i = e;
        }
        out
    }

    /// Valor de uma conta de `$((...))` (nomes de variável valem o número que guardam; erro = 0).
    fn arith(&self, expr: &str) -> i64 {
        use core::fmt::Write;
        let x = self.expand(expr);
        let mut flat = Lin::new();
        let xb = x.as_str();
        let b = xb.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i].is_ascii_alphabetic() || b[i] == b'_' {
                let n = b[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
                let v: i64 = self.get_var(&xb[i..i + n]).and_then(|t| t.trim().parse().ok()).unwrap_or(0);
                let _ = write!(flat, "{v}");
                i += n;
            } else {
                let mut e = i + 1;
                while e < b.len() && !xb.is_char_boundary(e) {
                    e += 1;
                }
                flat.push_str(&xb[i..e]);
                i = e;
            }
        }
        let fb = flat.as_bytes();
        let mut k = 0;
        match ar_sum(fb, &mut k) {
            Some(v) => {
                ar_skip(fb, &mut k);
                if k == fb.len() { v } else { 0 }
            }
            None => 0,
        }
    }

    /// `timeout S comando`: o comando (programa, script ou `for`) é cortado depois de S segundos (aceita 0.5);
    /// o código de saída é 124.
    fn cmd_timeout(&mut self, rest: &str) -> Flow {
        let (secs, cmd) = rest.split_once(' ').unwrap_or((rest, ""));
        let (whole, frac) = secs.split_once('.').unwrap_or((secs, ""));
        let ms = whole.parse::<u64>().unwrap_or(0) * 1000
            + frac.bytes().next().filter(u8::is_ascii_digit).map_or(0, |d| (d - b'0') as u64 * 100);
        if ms == 0 || cmd.trim().is_empty() {
            println!("uso: timeout SEGUNDOS comando");
            self.status = 1;
            return Flow::Next;
        }
        let (old_limit, old_deadline) = (self.limit_ms, self.deadline);
        let end = ulib::uptime_ms() + ms;
        self.limit_ms = ms;
        let own = old_deadline == 0 || end < old_deadline;
        if own {
            self.deadline = end;
        }
        self.expired = false;
        let flow = self.run_simple(cmd.trim(), false);
        self.limit_ms = old_limit;
        self.deadline = old_deadline;
        let hit = own && self.expired;
        if hit {
            self.expired = false;
            self.status = 124;
            return Flow::Next;
        }
        flow
    }

    /// head [N] ARQ: as N primeiras linhas (padrão 1).  grep [-c] [-q] [-v] TEXTO ARQ: as linhas que têm o texto
    /// (`-c` só conta, `-q` não escreve, `-v` as que NÃO têm); sucesso se achou alguma.
    fn cmd_text(&self, cmd: &str, rest: &str) -> bool {
        let buf = unsafe { &mut *(&raw mut TXTBUF) };
        let mut load = |name: &str| -> Option<usize> {
            let path = self.resolve(name);
            let n = ulib::read_file(path.as_str(), buf);
            match n {
                None => println!("{cmd}: {name}: arquivo nao encontrado"),
                // o kernel le so o que cabe: buffer cheio = o arquivo pode ser maior (o resto nao foi lido)
                Some(k) if k == TXTMAX => println!("{cmd}: {name}: AVISO: arquivo com {TXTMAX} bytes ou mais; so os primeiros {TXTMAX} foram lidos"),
                _ => {}
            }
            n
        };
        if cmd == "head" {
            let (n, file) = match rest.split_once(' ') {
                Some((a, f)) if a.parse::<usize>().is_ok() => (a.parse::<usize>().unwrap_or(1), f.trim()),
                _ => (1, rest.trim()),
            };
            let Some(len) = load(file) else { return false };
            let text = core::str::from_utf8(&buf[..len]).unwrap_or("");
            for line in text.lines().take(n) {
                println!("{line}");
            }
            return true;
        }
        let (mut count_only, mut quiet, mut invert) = (false, false, false);
        let mut words = rest;
        while words.starts_with('-') {
            let (flag, tail) = words.split_once(' ').unwrap_or((words, ""));
            for ch in flag[1..].chars() {
                match ch {
                    'c' => count_only = true,
                    'q' => quiet = true,
                    'v' => invert = true,
                    _ => {}
                }
            }
            words = tail.trim_start();
        }
        let Some((pat, file)) = words.split_once(' ') else {
            println!("uso: grep [-c] [-q] [-v] TEXTO ARQUIVO");
            return false;
        };
        let pat = unsp(pat);
        let Some(len) = load(file.trim()) else { return false };
        let text = core::str::from_utf8(&buf[..len]).unwrap_or("");
        let mut found = 0usize;
        for line in text.lines() {
            if line.contains(pat.as_str()) != invert {
                found += 1;
                if !count_only && !quiet {
                    println!("{line}");
                }
            }
        }
        if count_only && !quiet {
            println!("{found}");
        }
        found > 0
    }

    /// Passos do plano na tela (docs/TESTES.md): so linhas `n/N descricao` e a final; o resto some (modo mudo).
    ///   tquiet on|off      liga/desliga o mudo (shell + processos filhos; o kernel descarta a saida deles)
    ///   tconta             N = soma dos `#passos K` (padrao 1) dos /testes/<sessao>/teste.sh da lista
    ///   tabre SESSAO       comeca a sessao: sem `#passos` no roteiro ela e UM passo (mostra a linha na hora)
    ///   tstep DESCRICAO    comeca o proximo passo (fecha o anterior): `n/N descricao`
    ///   tmarca             o passo atual falhou      tfecha  fecha o passo atual
    ///   tfim               fecha tudo e mostra `RESULTADO plano OK n/N` ou `RESULTADO plano FALHOU p/N: passo`
    fn cmd_passos(&mut self, cmd: &str, rest: &str) -> bool {
        use core::fmt::Write;
        match cmd {
            "tquiet" => {
                let on = rest.trim() == "on";
                ulib::redirect::mute(on);
                ulib::quiet(on);
                true
            }
            "tconta" => {
                let lista = unsafe { &mut *(&raw mut LISTBUF) };
                let Some(len) = ulib::read_file("/testes/lista.txt", lista) else { return false };
                let text = core::str::from_utf8(&lista[..len]).unwrap_or("");
                let mut total = 0u32;
                for l in text.lines() {
                    let Some(s) = l.split_whitespace().next() else { continue };
                    if s.starts_with('#') {
                        continue;
                    }
                    total += self.passos_de(s).0;
                }
                self.tp_n = total;
                self.tp_i = 0;
                self.tp_fail = 0;
                self.tp_first = Text::<80>::new();
                self.tp_open = false;
                self.tp_parcial = false;
                ulib::quiet_steps(0, total);
                true
            }
            "tabre" => {
                self.passo_fecha();
                let s = rest.trim();
                self.tp_sfail = self.tp_fail;
                self.tp_sbase = self.tfail_all;
                self.tp_smarked = false;
                self.tp_sname = Text::<80>::from_str(s);
                if !self.passos_de(s).1 {
                    self.passo_abre(s);
                }
                true
            }
            "tstep" => {
                let d = unsp(rest.trim());
                self.passo_abre(d.as_str());
                true
            }
            "tparcial" => {
                self.tp_parcial = true;
                true
            }
            "tmarca" => {
                self.tp_marked = true;
                self.tp_smarked = true;
                true
            }
            "tfecha" => {
                self.passo_fecha();
                // sessao que so tem passos publicados pelos filhos (`ulib::passo`): a falha conta na sessao
                if self.tp_fail == self.tp_sfail && (self.tfail_all > self.tp_sbase || self.tp_smarked) {
                    self.tp_fail += 1;
                    if self.tp_first.as_str().is_empty() {
                        self.tp_first = Text::<80>::from_str(self.tp_sname.as_str());
                    }
                }
                true
            }
            _ => {
                self.passo_fecha();
                self.passo_sync();
                let (n, i, f) = (self.tp_n, self.tp_i, self.tp_fail);
                let mut l = Text::<160>::new();
                if f == 0 && i >= n && self.tp_parcial {
                    let _ = write!(l, "RESULTADO plano PARCIAL: rode source /testes.sh de novo");
                } else if f == 0 && i >= n {
                    let _ = write!(l, "RESULTADO plano OK {n}/{n}");
                } else if f == 0 {
                    let _ = write!(l, "RESULTADO plano FALHOU {i}/{n}: faltaram {} passo(s)", n - i);
                } else {
                    let _ = write!(l, "RESULTADO plano FALHOU {}/{n}: {}", i.saturating_sub(f), self.tp_first.as_str());
                }
                ulib::redirect::mute(false);
                ulib::quiet(false);
                ulib::logln!("{}", l.as_str());
                ulib::util::diario(l.as_str());
                self.tp_n = 0;
                self.tp_i = 0;
                self.tp_parcial = false;
                ulib::quiet_steps(0, 0);
                true
            }
        }
    }

    /// (passos declarados em `#passos K`, ou 1; true se o roteiro declara). Le /testes/<sessao>/teste.sh.
    fn passos_de(&self, sessao: &str) -> (u32, bool) {
        let mut path = Text::<96>::new();
        let _ = core::fmt::Write::write_fmt(&mut path, format_args!("/testes/{sessao}/teste.sh"));
        let buf = unsafe { &mut *(&raw mut TXTBUF) };
        let Some(n) = ulib::read_file(path.as_str(), buf) else { return (1, false) };
        for l in core::str::from_utf8(&buf[..n]).unwrap_or("").lines() {
            if let Some(v) = l.trim().strip_prefix("#passos ") {
                if let Ok(k) = v.trim().parse::<u32>() {
                    return (k.max(1), true);
                }
            }
        }
        (1, false)
    }

    /// Os filhos avancam o contador no kernel (`ulib::passo`): traz o valor para ca.
    fn passo_sync(&mut self) {
        let k = ulib::quiet_get();
        if k > self.tp_i {
            self.tp_i = k;
        }
    }

    fn passo_fecha(&mut self) {
        self.passo_sync();
        if self.tp_open {
            if self.tp_marked || self.tfail_all > self.tp_base {
                self.tp_fail += 1;
                if self.tp_first.as_str().is_empty() {
                    self.tp_first = Text::<80>::from_str(self.tp_cur.as_str());
                }
            }
            self.tp_open = false;
        }
    }

    fn passo_abre(&mut self, desc: &str) {
        self.passo_fecha();
        self.tp_i += 1;
        ulib::quiet_steps(self.tp_i, self.tp_n);
        self.tp_cur = Text::<80>::from_str(desc);
        self.tp_open = true;
        self.tp_marked = false;
        self.tp_base = self.tfail_all;
        if self.tp_n > 0 {
            let mudo = ulib::redirect::muted();
            ulib::redirect::mute(false);
            // uptime hh:mm:ss na frente (pedido do usuario 2026-12-05 18:25: ver ha quanto tempo esta parado)
            println!("{} {}/{} {}", Hms(ulib::uptime_ms()), self.tp_i, self.tp_n, desc);
            ulib::redirect::mute(mudo);
            // diario de progresso (batimento remoto: so grava no disco local, nunca usa a rede aqui)
            let mut dl = Text::<200>::new();
            let _ = core::fmt::Write::write_fmt(&mut dl, format_args!("{}/{} {}", self.tp_i, self.tp_n, desc));
            ulib::util::diario(dl.as_str());
        }
    }

    /// Guarda uma linha do resultado do roteiro (`pass` = Some(ok) conta no total).
    fn trec(&mut self, pass: Option<bool>, line: &str) {
        match pass {
            Some(true) => self.tpass += 1,
            Some(false) => {
                self.tfail += 1;
                self.tfail_all += 1;
            }
            None => {}
        }
        println!("{line}");
        let buf = unsafe { &mut *(&raw mut TBUF) };
        let b = line.as_bytes();
        if self.tlen + b.len() < buf.len() {
            buf[self.tlen..self.tlen + b.len()].copy_from_slice(b);
            buf[self.tlen + b.len()] = b'\n';
            self.tlen += b.len() + 1;
        }
    }

    /// Roteiros de teste (docs/TESTES.md): `tstart`; `ck NOME comando` (OK se o comando deu certo, senão FALHA
    /// com a saída dele); `ckeq NOME esperado obtido`; `tinfo NOME valor`; `tmanual NOME texto`;
    /// `tend SESSAO ARQ` grava `RESULTADO SESSAO OK|FALHA p/t` e as linhas guardadas; `tpass` sai com
    /// sucesso se nenhuma verificação falhou.
    fn cmd_t(&mut self, cmd: &str, rest: &str) -> bool {
        use core::fmt::Write;
        let (name, tail) = rest.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((rest, ""));
        match cmd {
            "tstart" => {
                self.tlen = 0;
                self.tpass = 0;
                self.tfail = 0;
                true
            }
            "tpass" => self.tfail == 0,
            "ck" => {
                if name.is_empty() || tail.is_empty() {
                    println!("uso: ck NOME comando");
                    return false;
                }
                let command = unsp(tail);
                let nested = ulib::redirect::active();
                if !nested {
                    ulib::redirect::start(unsafe { &mut *(&raw mut CKBUF) });
                }
                let flow = self.execute_line(command.as_str());
                let n = if nested { 0 } else { ulib::redirect::stop() };
                if let Flow::Exit(c) = flow {
                    self.status = c;
                }
                let code = self.status;
                let mut l = Text::<200>::new();
                if code == 0 {
                    let _ = write!(l, "OK {name}");
                } else {
                    let cap = unsafe { &*(&raw const CKBUF) };
                    let out = core::str::from_utf8(&cap[..n]).unwrap_or("");
                    let mut first = Text::<96>::new();
                    for ch in out.lines().find(|x| !x.trim().is_empty()).unwrap_or("").chars().take(80) {
                        let mut cb = [0u8; 4];
                        first.push_str(ch.encode_utf8(&mut cb));
                    }
                    let _ = write!(l, "FALHA {name}: codigo {code} {}", first.as_str());
                }
                self.trec(Some(code == 0), l.as_str());
                code == 0
            }
            "ckeq" => {
                let mut it = tail.splitn(2, ' ');
                let want = unsp(it.next().unwrap_or(""));
                let got = unsp(it.next().unwrap_or(""));
                let ok = want.as_str() == got.as_str().trim();
                let mut l = Text::<200>::new();
                if ok {
                    let _ = write!(l, "OK {name}");
                } else {
                    let _ = write!(l, "FALHA {name}: esperado '{}' e veio '{}'", want.as_str(), got.as_str().trim());
                }
                self.trec(Some(ok), l.as_str());
                ok
            }
            "tinfo" | "tmanual" => {
                let mut l = Text::<200>::new();
                let _ = write!(l, "{} {name}: {}", if cmd == "tinfo" { "INFO" } else { "MANUAL" }, unsp(tail).as_str());
                self.trec(None, l.as_str());
                true
            }
            _ => {
                // tend SESSAO ARQ
                let file = tail;
                if name.is_empty() || file.is_empty() {
                    println!("uso: tend SESSAO ARQUIVO");
                    return false;
                }
                let (pass, fail) = (self.tpass, self.tfail);
                let mut head = Text::<96>::new();
                let _ = write!(head, "RESULTADO {name} {} {}/{}\n", if fail == 0 && pass > 0 { "OK" } else { "FALHA" }, pass, pass + fail);
                let out = unsafe { &mut *(&raw mut OUTBUF) };
                let hb = head.as_bytes();
                out[..hb.len()].copy_from_slice(hb);
                let body = unsafe { &*(&raw const TBUF) };
                let n = self.tlen.min(out.len() - hb.len());
                out[hb.len()..hb.len() + n].copy_from_slice(&body[..n]);
                print!("{}", head.as_str());
                let path = self.resolve(file);
                ulib::fs::write(path.as_str(), &out[..hb.len() + n])
            }
        }
    }

    /// history [N] lista (com número); -c apaga; -r relê o arquivo; -w grava; -s TEXTO acrescenta uma linha;
    /// -p TEXTO mostra a expansão de `!` sem executar (ex.: history -p '!!').
    #[inline(never)]
    fn cmd_history(&mut self, rest: &str) -> bool {
        let (flag, arg) = rest.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((rest, ""));
        match flag {
            "-c" => {
                hist_clear();
                hist_save();
                true
            }
            "-r" => {
                hist_load();
                true
            }
            "-w" => hist_save(),
            "-T" => {
                // mede quanto custa gravar o historico (o que cada Enter paga antes de o comando rodar)
                let t0 = ulib::uptime_ms();
                let ok = hist_save();
                println!("history: gravou {} linhas ({} bytes) em {} ms", hist_count(), unsafe { HLEN }, ulib::uptime_ms() - t0);
                ok
            }
            "-s" => {
                let text = unsp(arg);
                // so acrescenta (como o `history -s` do bash); `history -w` grava
                hist_add(text.as_str());
                true
            }
            "-p" => match bang_expand(unsp(arg).as_str()) {
                Ok(Some(x)) => {
                    println!("{}", x.as_str());
                    true
                }
                Ok(None) => {
                    println!("{}", unsp(arg).as_str());
                    true
                }
                Err(m) => {
                    println!("{}", m.as_str());
                    false
                }
            },
            _ => {
                let count = hist_count();
                let from = match flag.parse::<usize>() {
                    Ok(n) => count.saturating_sub(n),
                    Err(_) if flag.is_empty() => 0,
                    Err(_) => {
                        println!("uso: history [N] | -c | -r | -w | -T | -s TEXTO | -p TEXTO");
                        return false;
                    }
                };
                for (k, l) in hist_text().lines().enumerate().skip(from) {
                    println!("{:>5}  {l}", k + 1);
                }
                true
            }
        }
    }

    /// `tedit NOME teclas`: digita `teclas` na edição de linha (com Tab, setas...) e guarda a linha na variável.
    /// `{L}` esquerda, `{R}` direita, `{H}` Home, `{E}` End, `{D}` Del, `{B}` Backspace, `{T}` Tab, `{U}` cima, `{N}` baixo;
    /// minusculas = Ctrl: `{a}` A, `{e}` E, `{u}` U, `{k}` K, `{w}` W, `{b}` B, `{f}` F, `{d}` D.
    fn cmd_tedit(&mut self, rest: &str) -> bool {
        let (name, seq) = rest.split_once(' ').unwrap_or((rest, ""));
        if !valid_name(name) {
            println!("uso: tedit NOME teclas");
            return false;
        }
        self.nkeys = 0;
        self.kpos = 0;
        let b = seq.as_bytes();
        let mut i = 0;
        while i < b.len() && self.nkeys < self.keys.len() - 1 {
            let mut k = b[i];
            if k == 0x1f {
                k = b' ';
            } else if k == b'{' && i + 2 < b.len() && b[i + 2] == b'}' {
                let m = match b[i + 1] {
                    b'L' => Some(ulib::KEY_LEFT),
                    b'R' => Some(ulib::KEY_RIGHT),
                    b'H' => Some(ulib::KEY_HOME),
                    b'E' => Some(ulib::KEY_END),
                    b'D' => Some(ulib::KEY_DEL),
                    b'B' => Some(0x08),
                    b'T' => Some(b'\t'),
                    b'a' => Some(1),  // Ctrl+A
                    b'e' => Some(5),  // Ctrl+E
                    b'u' => Some(21), // Ctrl+U
                    b'k' => Some(11), // Ctrl+K
                    b'w' => Some(23), // Ctrl+W
                    b'b' => Some(2),  // Ctrl+B
                    b'f' => Some(6),  // Ctrl+F
                    b'd' => Some(4),  // Ctrl+D
                    b'U' => Some(ulib::KEY_UP),
                    b'N' => Some(ulib::KEY_DOWN),
                    _ => None,
                };
                if let Some(m) = m {
                    k = m;
                    i += 2;
                }
            }
            self.keys[self.nkeys] = k;
            self.nkeys += 1;
            i += 1;
        }
        self.keys[self.nkeys] = b'\n';
        self.nkeys += 1;
        self.scripted = true;
        let text = self.edit_line(false, "");
        self.scripted = false;
        self.nkeys = 0;
        self.kpos = 0;
        self.set_var(name, text.as_str())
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
                // um buffer so (a pilha do sh e de 64 KiB): sem espaco para a quebra de linha = ERRO, nao corta
                let mut data = unsp(b);
                if data.len() >= LMAX {
                    println!("write: ERRO: texto com {} bytes (maximo {}): arquivo NAO gravado", data.len(), LMAX - 1);
                    return false;
                }
                data.push_str("\n");
                ulib::fs::write(self.resolve(a).as_str(), data.as_bytes()) || fail(a)
            }
            "touch" => {
                let path = self.resolve(a);
                a.is_empty() && { println!("uso: touch ARQUIVO"); true }
                    || ulib::fs::stat(path.as_str()).is_some()
                    || ulib::fs::write(path.as_str(), unsafe { core::slice::from_raw_parts((&raw const TXTBUF) as *const u8, 0) }) || fail(a)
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

    /// Mais de um argumento onde o comando so aceitava um (`ls *.txt`, `cat a b`, `rm a b`, `cp a b pasta/`)?
    fn multi_args(&self, cmd: &str, rest: &str) -> bool {
        let n = rest.split(' ').filter(|w| !w.is_empty()).count();
        match cmd {
            "ls" | "cat" => n >= 2,
            "rm" => n >= 3 || (n == 2 && !rest.starts_with("-r ")),
            _ => n >= 3, // cp, mv: 2 palavras = ORIGEM DESTINO (o de sempre)
        }
    }

    /// Roda o comando de 1 argumento uma vez por argumento (cp/mv: varias origens e a ultima palavra e a pasta de destino).
    #[inline(never)]
    fn run_multi(&self, cmd: &str, rest: &str) -> bool {
        let words = || rest.split(' ').filter(|w| !w.is_empty());
        let mut ok = true;
        match cmd {
            "cat" => {
                for w in words() {
                    ok &= cat(self.resolve(w).as_str());
                }
            }
            "ls" => {
                let n = words().count();
                for (i, w) in words().enumerate() {
                    let p = self.resolve(w);
                    match ulib::fs::stat(p.as_str()) {
                        Some((_, true)) => {
                            if i > 0 {
                                println!();
                            }
                            println!("{}:", unsp(w).as_str());
                            ok &= ls(p.as_str());
                        }
                        Some(_) => println!("{}", unsp(w).as_str()),
                        None => {
                            println!("ls: {}: nao encontrado", unsp(w).as_str());
                            ok = false;
                        }
                    }
                    let _ = n;
                }
            }
            "rm" => {
                let (flag, skip) = if rest.starts_with("-r ") { ("-r ", 1) } else { ("", 0) };
                for w in words().skip(skip) {
                    let mut a = Text::<256>::from_str(flag);
                    a.push_str(w);
                    ok &= self.cmd_files("rm", a.as_str());
                }
            }
            _ => {
                let dest = words().last().unwrap_or("");
                if !matches!(ulib::fs::stat(self.resolve(dest).as_str()), Some((_, true))) {
                    println!("{cmd}: com varias origens o destino tem de ser uma pasta: {}", unsp(dest).as_str());
                    return false;
                }
                let n = words().count();
                for w in words().take(n - 1) {
                    let mut a = Text::<256>::from_str(w);
                    a.push_str(" ");
                    a.push_str(dest);
                    ok &= self.cmd_files(cmd, a.as_str());
                }
            }
        }
        ok
    }

    /// Apaga uma pasta e tudo dentro dela. A listagem cabe em 2 KiB (~45 nomes): repete até esvaziar.
    fn rm_tree(&self, path: &str, depth: usize) -> bool {
        if depth > DEPTH_MAX {
            println!("rm: pastas aninhadas demais");
            return false;
        }
        if let Some((_, true)) = ulib::fs::stat(path) {
            loop {
                let mut buf = [0u8; 2048];
                let Some(list) = ulib::fs::list(path, &mut buf) else { return false };
                let mut removed = 0;
                for line in list.lines() {
                    let Some((name, _)) = line.split_once('\t') else { continue };
                    if name == "." || name == ".." || name.is_empty() {
                        continue;
                    }
                    let child = alloc_join(path, name.trim_end_matches('/'));
                    if !self.rm_tree(child.as_str(), depth + 1) {
                        println!("rm: nao consegui apagar {}", child.as_str());
                        return false;
                    }
                    removed += 1;
                }
                if removed == 0 {
                    break;
                }
            }
        }
        let ok = ulib::fs::remove(path);
        if !ok {
            let mut e = [0u8; 96];
            println!("rm: {path}: {}", ulib::fs::error(&mut e));
        }
        ok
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
        if list.len() > LMAX {
            self.cut.set(true);
        }
        let list_s = if list.contains("$(") { self.subst(list) } else { Lin::from_str(list) };
        let words0 = self.expand_g(list_s.as_str(), true);
        // glob_line trata a 1a palavra como comando: poe uma na frente e a pula no laco
        let mut words = Lin::from_str("for ");
        self.put(&mut words, words0.as_str());
        self.glob_line(&mut words);
        if self.cortou("a lista do for") {
            return Flow::Next;
        }
        self.depth += 1;
        let mut flow = Flow::Next;
        for w in words.as_str().split_whitespace().skip(1) {
            self.set_var(var, w);
            if let Flow::Exit(c) = self.execute_line(body) {
                flow = Flow::Exit(c);
                break;
            }
        }
        self.depth -= 1;
        flow
    }

    /// `eachline VAR ARQ comando`: roda o comando para cada linha útil de ARQ (sem vazias nem `#`). VAR = a primeira
    /// palavra da linha e VAR_ARGS = o resto (até 1 KiB de arquivo). O comando é expandido a cada volta.
    fn do_eachline(&mut self, cmdline: &str) -> Flow {
        let usage = |sh: &mut Shell| {
            println!("uso: eachline VAR ARQUIVO comando");
            sh.status = 1;
            Flow::Next
        };
        let mut it = cmdline[9..].trim_start().splitn(3, ' ');
        let (Some(var), Some(file), Some(body)) = (it.next(), it.next(), it.next()) else { return usage(self) };
        if !valid_name(var) || var.len() > 7 {
            println!("eachline: nome de variavel invalido (ate 7 letras)");
            self.status = 1;
            return Flow::Next;
        }
        if self.depth >= DEPTH_MAX {
            println!("eachline: aninhado demais");
            self.status = 1;
            return Flow::Next;
        }
        let file = self.expand(file);
        if self.cortou("o arquivo do eachline") {
            return Flow::Next;
        }
        let path = self.resolve(file.as_str());
        // Um buffer por nível (estático: a pilha do app tem 64 KiB e os scripts aninham até 8 níveis).
        static mut EACH: [[u8; 1024]; DEPTH_MAX] = [[0; 1024]; DEPTH_MAX];
        let buf = unsafe { &mut (*(&raw mut EACH))[self.depth] };
        let Some(n) = ulib::read_file(path.as_str(), buf) else {
            println!("eachline: {}: arquivo nao encontrado", path.as_str());
            self.status = 1;
            return Flow::Next;
        };
        if n == buf.len() {
            println!("eachline: ERRO: {} passa de {} bytes: nada executado", path.as_str(), buf.len());
            self.status = 2;
            return Flow::Next;
        }
        let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
        let mut args_name = Text::<12>::from_str(var);
        args_name.push_str("_ARGS");
        self.depth += 1;
        let mut flow = Flow::Next;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (first, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            self.set_var(var, first);
            self.set_var(args_name.as_str(), rest.trim());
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
        // Um buffer por nível de aninhamento (estáticos: a pilha do app tem só 64 KiB).
        static mut SCRIPTS: [[u8; SCRIPT_MAX]; DEPTH_MAX] = [[0; SCRIPT_MAX]; DEPTH_MAX];
        let buf = unsafe { &mut (*(&raw mut SCRIPTS))[self.depth] };
        let Some(n) = ulib::read_file(path, buf) else {
            println!("source: {path}: arquivo nao encontrado");
            return false;
        };
        let Ok(text) = core::str::from_utf8(&buf[..n]) else {
            println!("source: {path}: nao e um script de texto");
            return false;
        };
        if n == SCRIPT_MAX {
            println!("source: ERRO: {path} passa de {SCRIPT_MAX} bytes: script NAO executado");
            self.status = 2;
            return true;
        }
        let nargs = args.split_whitespace().count();
        if let Some(a) = args.split_whitespace().find(|a| a.len() > ARGMAX) {
            let mut e = a.len().min(24);
            while !a.is_char_boundary(e) {
                e -= 1;
            }
            println!("source: ERRO: argumento de {path} com {} bytes (maximo {ARGMAX}): script NAO executado ({}...)", a.len(), &a[..e]);
            self.status = 2;
            return true;
        }
        if nargs > 9 {
            println!("source: ERRO: {path} recebeu {nargs} argumentos (maximo 9): script NAO executado");
            self.status = 2;
            return true;
        }
        // os $1..$9 do nivel de cima ficam num buffer estatico por nivel (na pilha seriam ~1 KiB por `source` aninhado)
        static mut SAVED: [[Text<ARGMAX>; 10]; DEPTH_MAX] = [[Text::new(); 10]; DEPTH_MAX];
        let saved_n = self.nargs;
        unsafe { (*(&raw mut SAVED))[self.depth] = self.args };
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
            if self.aborted || ulib::try_getchar() == Some(3) {
                if !self.aborted {
                    println!("^C");
                }
                self.aborted = true;
                self.status = 130;
                break;
            }
            if let Flow::Exit(c) = self.execute_line(raw) {
                self.status = c;
                break;
            }
        }
        self.depth -= 1;
        self.args = unsafe { (*(&raw const SAVED))[self.depth] };
        self.nargs = saved_n;
        true
    }

    /// Roda um programa ou script: procura em cada pasta de $PATH (ou no caminho dado).
    fn run_program(&mut self, cmd: &str, args: &str, background: bool) -> Flow {
        let is_script = |name: &str| name.ends_with(".sh");
        let na = args.len(); // unsp troca 1 byte por 1 byte: mesmo tamanho
        if !is_script(cmd) && na > PROG_ARGS_MAX {
            println!("sh: ERRO: os argumentos de {cmd} tem {na} bytes (o kernel aceita {PROG_ARGS_MAX}): comando NAO executado");
            self.status = 2;
            return Flow::Next;
        }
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
        // Dentro de `timeout S`, espera com prazo e mata o programa que passar dele.
        let lim = self.deadline;
        // Ctrl+C / Ctrl+\\ matam este programa direto no kernel (ele sabe qual é o de primeiro plano).
        ulib::state::set_foreground(pid);
        let code = if lim == 0 {
            ulib::wait(pid)
        } else {
            loop {
                if let Some(c) = ulib::util::try_wait(pid) {
                    break Some(c);
                }
                if ulib::uptime_ms() > lim {
                    ulib::state::set_foreground(0);
                    ulib::kill(pid);
                    let _ = ulib::wait(pid);
                    self.expired = true;
                    println!("[{cmd} estourou o tempo]");
                    self.status = 124;
                    return Flow::Next;
                }
                ulib::sleep(5);
            }
        };
        ulib::state::set_foreground(0);
        self.status = match code {
            Some(-9) => {
                println!("[{cmd} interrompido]");
                130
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
    println!("  $(cmd) = saida do comando (interno)   $((1+2*3)) = conta   head [N] ARQ   grep [-c|-q|-v] TEXTO ARQ");
    println!("  timeout S cmd   corta o programa/script depois de S segundos (codigo 124)");
    println!("  Testes (docs/TESTES.md): tstart, ck NOME cmd, ckeq NOME esperado obtido, tinfo, tmanual, tend SESSAO ARQ, tedit VAR teclas");
    println!("  source ARQ [args]  (ou  . ARQ)  roda um script;  nome.sh roda direto;  /init.sh roda ao abrir");
    println!("  Aspas: 'literal'  \"com $variaveis\"  e \\ escapa. # comeca um comentario (no inicio da linha).");
    println!("Programas ($PATH, padrao /bin): midimon, deck, fc, hello, spin, eco, ls, cat...");
    println!("Teclas: Tab completa (Tab de novo lista), setas = historico, Ctrl+C = cancela, Ctrl+L = limpa.");
}

/// Area de rascunho unica (ps, info, lsusb): fora da pilha, que e de 64 KiB e fica no limite com scripts dentro de scripts.
fn scratch() -> &'static mut [u8; 2048] {
    static mut SCRATCH: [u8; 2048] = [0; 2048];
    unsafe { &mut *(&raw mut SCRATCH) }
}

#[inline(never)]
fn ls(dir: &str) -> bool {
    // buffer estatico: a pilha do sh (64 KiB) esta no limite quando scripts chamam scripts (cada nivel empilha run_simple)
    static mut LSBUF: [u8; 2048] = [0; 2048];
    let buf = unsafe { &mut *(&raw mut LSBUF) };
    let Some(text) = ulib::readdir(dir, buf) else {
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
