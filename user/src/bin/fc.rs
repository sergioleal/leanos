//! fc: File Commander, no estilo do Norton Commander do DOS. Dois painéis, navegação, ver
//! (texto/hex), copiar, mover, renomear, criar pasta e apagar (pastas inteiras, recursivo).
//!
//! As teclas do D6 e as F-teclas são as MESMAS (a tecla n do D6 = Fn; as teclas 13-15 = Shift+F1..F3),
//! e as oito primeiras são as do Norton Commander: F1 Ajuda, F2 Renomear, F3 Ver, F4 Hex, F5 Copia,
//! F6 Move, F7 Pasta, F8 Apaga. As outras seis são a navegação: F9 Cima, F10 Baixo, F11 Enter, F12 Tab
//! (troca de painel), S-F1 Voltar (sobe), S-F2 Pág (desce uma página; no fim volta ao topo), S-F3 Menu.
//! Marcar vários: Insert ou Espaço marca/desmarca (e desce), `*` marca/desmarca todos os arquivos; copiar,
//! mover e apagar valem para TODOS os marcados (o D6 não tem tecla de marcar: use o teclado).
//! O teclado ainda tem as setas, PgUp/PgDn/Home/End, Tab, Enter, Backspace, Del (apagar), `?` (ajuda),
//! `r` (atualizar) e `q` (sai).
//!
//! Nomes longos (até 255 caracteres) e com a caixa preservada; "Leia.txt" e "leia.txt" são arquivos
//! diferentes (como no Unix). O fc mostra e opera nomes de até 95 caracteres; maiores aparecem marcados.
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use core::cmp::Ordering;
use core::fmt::Write;
use ulib::app::{self, App};
use ulib::state::{StateReader, StateWriter};
use ulib::text::Text;
use ulib::{print, println};
use ulib::{KEY_DEL, KEY_DOWN, KEY_END, KEY_HOME, KEY_INS, KEY_LEFT, KEY_PGDN, KEY_PGUP, KEY_RIGHT, KEY_UP};

ulib::entry!(main);

/// Largura da tela de texto usada (cabe nos 80 caracteres do QEMU).
const W: usize = 78;
/// Largura de cada painel (borda incluída) e linhas de arquivos visíveis.
const PW: usize = 39;
const ROWS: usize = 20;
/// Total de linhas desenhadas (todas as telas têm o mesmo tamanho, para não deixar sobras).
const SCREEN_ROWS: usize = ROWS + 6;
const MAXE: usize = 100;
const DEPTH_MAX: usize = 4;
/// Maior nome que o fc guarda por entrada (os maiores aparecem com `*` e não podem ser operados).
const NAME_MAX: usize = 96;
/// Buffer de listagem de pasta (um por nível da recursão).
const LIST_BUF: usize = 4096;

// Ícones do D6 (ui_assets/fc/): 0 Cima, 1 Baixo, 2 Enter, 3 Tab, 4 Voltar, 5 Ver, 6 Hex,
// 7 Copia, 8 Move, 9 Pasta, 10 Apaga, 11 Renom, 12 PgUp, 13 PgDn, 14 Menu.
const ICONS: [(usize, &[u8]); 15] = [
    (0, ulib::icon!("fc/k0")),
    (1, ulib::icon!("fc/k1")),
    (2, ulib::icon!("fc/k2")),
    (3, ulib::icon!("fc/k3")),
    (4, ulib::icon!("fc/k4")),
    (5, ulib::icon!("fc/k5")),
    (6, ulib::icon!("fc/k6")),
    (7, ulib::icon!("fc/k7")),
    (8, ulib::icon!("fc/k8")),
    (9, ulib::icon!("fc/k9")),
    (10, ulib::icon!("fc/k10")),
    (11, ulib::icon!("fc/k11")),
    (12, ulib::icon!("fc/k12")),
    (13, ulib::icon!("fc/k13")),
    (14, app::ICON_MENU),
];

// ------------------------------------------------------------------ buffers grandes

struct Big<T>(UnsafeCell<T>);
// O programa tem uma única thread.
unsafe impl<T> Sync for Big<T> {}

const VIEW_MAX: usize = 64 * 1024;
const LINES_MAX: usize = 8192;
static VIEW_BUF: Big<[u8; VIEW_MAX]> = Big(UnsafeCell::new([0; VIEW_MAX]));
static PANELS: Big<[Panel; 2]> = Big(UnsafeCell::new([Panel::new(), Panel::new()]));
static VIEW_LINES: Big<[u32; LINES_MAX]> = Big(UnsafeCell::new([0; LINES_MAX]));

fn view_buf() -> &'static mut [u8; VIEW_MAX] {
    unsafe { &mut *VIEW_BUF.0.get() }
}
fn view_lines() -> &'static mut [u32; LINES_MAX] {
    unsafe { &mut *VIEW_LINES.0.get() }
}

// ------------------------------------------------------------------ caminhos

type Path = Text<256>;

fn join(dir: &str, name: &str) -> Path {
    let mut t = Path::new();
    t.push_str(dir);
    if !dir.ends_with('/') {
        t.push_str("/");
    }
    t.push_str(name);
    t
}

fn parent(path: &str) -> &str {
    match path.trim_end_matches('/').rfind('/') {
        Some(0) | None => "/",
        Some(i) => &path[..i],
    }
}

fn base(path: &str) -> &str {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or(path)
}

fn starts_with_ci(s: &str, prefix: &str) -> bool {
    s.starts_with(prefix) // a caixa conta (nome do contrário de starts_with_ci: mantido para clareza)
}

fn cmp_ci(a: &str, b: &str) -> Ordering {
    a.cmp(b) // por bytes, como o `ls` com LC_ALL=C: a caixa conta
}

fn fmt_size(size: u32) -> Text<12> {
    let mut t = Text::<12>::new();
    let _ = if size < 100_000 {
        write!(t, "{size}")
    } else if size < 100 << 20 {
        write!(t, "{}K", size >> 10)
    } else {
        write!(t, "{}M", size >> 20)
    };
    t
}

// ------------------------------------------------------------------ painéis

#[derive(Clone, Copy)]
struct Entry {
    name: Text<NAME_MAX>,
    /// O nome verdadeiro é maior que NAME_MAX: não dá para operar.
    long: bool,
    dir: bool,
    up: bool,
    size: u32,
    /// Marcado (Insert/Espaço) para copiar, mover ou apagar em lote.
    tag: bool,
}

const EMPTY_ENTRY: Entry = Entry { name: Text::new(), long: false, dir: false, up: false, size: 0, tag: false };

struct Panel {
    path: Path,
    entries: [Entry; MAXE],
    n: usize,
    sel: usize,
    top: usize,
    truncated: bool,
}

impl Panel {
    const fn new() -> Self {
        Self { path: Path::new(), entries: [EMPTY_ENTRY; MAXE], n: 0, sel: 0, top: 0, truncated: false }
    }

    fn at_root(&self) -> bool {
        self.path.as_str().trim_matches('/').is_empty()
    }

    /// Relê a pasta. Retorna false se não foi possível listar.
    fn load(&mut self) -> bool {
        let mut buf = [0u8; LIST_BUF];
        let Some(text) = ulib::fs::list(self.path.as_str(), &mut buf) else { return false };
        self.n = 0;
        // Buffer quase cheio: a pasta tem mais itens do que cabem e o último pode estar cortado.
        let cut = text.len() + 64 >= LIST_BUF;
        let text = if cut { text.rsplit_once('\n').map_or("", |(head, _)| head) } else { text };
        self.truncated = cut;
        if !self.at_root() {
            let mut name = Text::<NAME_MAX>::new();
            name.push_str("..");
            self.entries[0] = Entry { name, long: false, dir: true, up: true, size: 0, tag: false };
            self.n = 1;
        }
        let first = self.n;
        for line in text.lines() {
            let Some((name, size)) = line.split_once('\t') else { continue };
            if self.n >= MAXE {
                self.truncated = true;
                break;
            }
            let dir = name.ends_with('/');
            let full = name.trim_end_matches('/');
            let mut t = Text::<NAME_MAX>::new();
            t.push_str(full);
            self.entries[self.n] = Entry { name: t, long: full.len() > NAME_MAX, dir, up: false, size: size.parse().unwrap_or(0), tag: false };
            self.n += 1;
        }
        // Pastas primeiro, depois por nome (insertion sort: poucos itens).
        for i in first + 1..self.n {
            let mut j = i;
            while j > first && Self::less(&self.entries[j], &self.entries[j - 1]) {
                self.entries.swap(j, j - 1);
                j -= 1;
            }
        }
        self.clamp();
        true
    }

    fn less(a: &Entry, b: &Entry) -> bool {
        if a.dir != b.dir {
            return a.dir;
        }
        cmp_ci(a.name.as_str(), b.name.as_str()) == Ordering::Less
    }

    fn clamp(&mut self) {
        if self.n == 0 {
            self.sel = 0;
            self.top = 0;
            return;
        }
        self.sel = self.sel.min(self.n - 1);
        if self.sel < self.top {
            self.top = self.sel;
        }
        if self.sel >= self.top + ROWS {
            self.top = self.sel + 1 - ROWS;
        }
    }

    fn move_sel(&mut self, delta: isize) {
        self.sel = (self.sel as isize + delta).clamp(0, self.n.max(1) as isize - 1) as usize;
        self.clamp();
    }

    /// Quantas entradas estão marcadas.
    fn tagged(&self) -> usize {
        self.entries[..self.n].iter().filter(|e| e.tag).count()
    }

    /// Marca/desmarca a entrada atual (não o ".." nem nomes grandes demais) e desce.
    fn toggle_tag(&mut self) {
        let i = self.sel;
        if i < self.n && !self.entries[i].up && !self.entries[i].long {
            self.entries[i].tag = !self.entries[i].tag;
        }
        self.move_sel(1);
    }

    /// `*`: se todos os arquivos já estão marcados, desmarca tudo; senão marca todos os arquivos.
    fn toggle_all(&mut self) {
        let files = self.entries[..self.n].iter().filter(|e| !e.up && !e.dir && !e.long).count();
        let marked = self.entries[..self.n].iter().filter(|e| e.tag && !e.dir).count();
        let on = marked < files;
        for e in self.entries[..self.n].iter_mut() {
            e.tag = on && !e.up && !e.dir && !e.long;
        }
    }

    fn current(&self) -> Option<&Entry> {
        self.entries[..self.n].get(self.sel)
    }

    fn select_name(&mut self, name: &str) {
        if let Some(i) = self.entries[..self.n].iter().position(|e| e.name.as_str() == name) {
            self.sel = i;
            self.top = i.saturating_sub(ROWS / 2);
            self.clamp();
        }
    }
}

// ------------------------------------------------------------------ estado do app

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Normal,
    Prompt,
    Confirm,
    Viewer,
    Help,
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    None,
    Copy,
    Move,
    Rename,
    Mkdir,
    Delete,
}

#[derive(Clone, Copy, PartialEq)]
enum K {
    Up,
    Down,
    PgUp,
    PgDn,
    Home,
    End,
    Enter,
    Tab,
    Back,
    Backspace,
    Esc,
    View,
    Hex,
    Copy,
    Move,
    Rename,
    Mkdir,
    Delete,
    Tag,
    Help,
    /// Desce uma página; no fim da lista volta ao topo (a única tecla de página do D6).
    Page,
    Char(u8),
}

fn map_char(c: u8) -> K {
    match c {
        KEY_UP => K::Up,
        KEY_DOWN => K::Down,
        KEY_PGUP => K::PgUp,
        KEY_PGDN => K::PgDn,
        KEY_HOME => K::Home,
        KEY_END => K::End,
        KEY_LEFT | KEY_RIGHT | b'\t' => K::Tab,
        KEY_DEL => K::Delete,
        KEY_INS => K::Tag,
        b'\n' | b'\r' => K::Enter,
        0x08 | 0x7F => K::Backspace,
        0x1B => K::Esc,
        c => K::Char(c),
    }
}

fn map_pos(pos: usize) -> Option<K> {
    Some(match pos {
        0 => K::Help,
        1 => K::Rename,
        2 => K::View,
        3 => K::Hex,
        4 => K::Copy,
        5 => K::Move,
        6 => K::Mkdir,
        7 => K::Delete,
        8 => K::Up,
        9 => K::Down,
        10 => K::Enter,
        11 => K::Tab,
        12 => K::Back,
        13 => K::Page,
        _ => return None,
    })
}

struct View {
    path: Path,
    len: usize,
    hex: bool,
    top: usize,
    nlines: usize,
    truncated: bool,
}

struct Fc {
    /// Os dois painéis ficam fora da pilha (são grandes: 100 nomes de até 96 caracteres cada).
    panels: &'static mut [Panel; 2],
    active: usize,
    mode: Mode,
    op: Op,
    src: Path,
    dst: Path,
    input: Text<256>,
    label: &'static str,
    overwrite: bool,
    asking_overwrite: bool,
    /// Busca pelo começo do nome (digite as letras): o que foi digitado e quando foi a última tecla.
    search: Text<32>,
    search_t: u64,
    /// Operação em lote (itens marcados): quantos e qual está sendo feito.
    batch: bool,
    batch_n: usize,
    batch_i: usize,
    msg: Text<W>,
    free: Option<(u64, u64)>,
    view: View,
    /// Estado restaurado: visualizador que estava aberto (arquivo, hex, linha de cima).
    reopen: Option<(Path, bool, usize)>,
}

impl Fc {
    fn new() -> Self {
        let s = Self {
            panels: unsafe { &mut *PANELS.0.get() },
            active: 0,
            mode: Mode::Normal,
            op: Op::None,
            src: Path::new(),
            dst: Path::new(),
            input: Text::new(),
            label: "",
            overwrite: false,
            asking_overwrite: false,
            search: Text::new(),
            search_t: 0,
            batch: false,
            batch_n: 0,
            batch_i: 0,
            msg: Text::new(),
            free: None,
            view: View { path: Path::new(), len: 0, hex: false, top: 0, nlines: 0, truncated: false },
            reopen: None,
        };
        s.panels[0].path.push_str("/");
        s.panels[1].path.push_str("/bin");
        s
    }

    fn say(&mut self, text: &str) {
        self.msg.clear();
        self.msg.push_str(text);
    }

    /// Mensagem de erro do kernel para a última operação que falhou. Sempre retorna false.
    fn fail(&mut self) -> bool {
        let mut buf = [0u8; 96];
        let e = ulib::fs::error(&mut buf);
        self.msg.clear();
        let _ = write!(self.msg, "ERRO: {}", if e.is_empty() { "falhou" } else { e });
        false
    }

    fn err(&mut self, text: &str) -> bool {
        self.msg.clear();
        let _ = write!(self.msg, "ERRO: {text}");
        false
    }

    fn reload_all(&mut self) {
        for i in 0..2 {
            if !self.panels[i].load() {
                // Pasta sumiu (por exemplo, foi apagada): sobe até a raiz.
                while !self.panels[i].at_root() {
                    let up = Path::from_str(parent(self.panels[i].path.as_str()));
                    self.panels[i].path = up;
                    if self.panels[i].load() {
                        break;
                    }
                }
            }
        }
        self.refresh_free();
    }

    /// Espaço livre do volume do painel ativo ("/dados/..." é o exFAT; o resto, a FAT de boot).
    fn refresh_free(&mut self) {
        let vol = self.panels[self.active].path.as_str();
        self.free = match (ulib::fs::free_kib_at(vol), ulib::fs::total_kib_at(vol)) {
            (Some(f), Some(t)) => Some((f, t)),
            _ => None,
        };
    }

    // ---------------------------------------------------------------- teclas

    fn key(&mut self, k: K) {
        match self.mode {
            Mode::Normal => self.key_normal(k),
            Mode::Prompt => self.key_prompt(k),
            Mode::Confirm => self.key_confirm(k),
            Mode::Viewer => self.key_viewer(k),
            Mode::Help => self.mode = Mode::Normal,
        }
        self.draw();
    }

    fn key_normal(&mut self, k: K) {
        let a = self.active;
        match k {
            K::Up => self.panels[a].move_sel(-1),
            K::Down => self.panels[a].move_sel(1),
            K::PgUp => self.panels[a].move_sel(-(ROWS as isize - 1)),
            K::PgDn => self.panels[a].move_sel(ROWS as isize - 1),
            K::Home => self.panels[a].move_sel(-(MAXE as isize)),
            K::End => self.panels[a].move_sel(MAXE as isize),
            K::Tab => {
                self.active ^= 1;
                self.refresh_free();
            }
            K::Enter => self.enter(),
            K::Back | K::Backspace => self.go_up(),
            K::View => self.open_view(false),
            K::Hex => self.open_view(true),
            K::Copy => self.begin(Op::Copy),
            K::Move => self.begin(Op::Move),
            K::Rename => self.begin(Op::Rename),
            K::Mkdir => self.begin(Op::Mkdir),
            K::Delete => self.begin(Op::Delete),
            K::Help | K::Char(b'?') => self.mode = Mode::Help,
            K::Page => {
                let p = &mut self.panels[a];
                if p.sel + 1 >= p.n {
                    p.move_sel(-(MAXE as isize));
                } else {
                    p.move_sel(ROWS as isize - 1);
                }
            }
            K::Tag | K::Char(b' ') => self.panels[a].toggle_tag(),
            K::Char(b'*') => self.panels[a].toggle_all(),
            K::Char(b'r' | b'R') => {
                self.reload_all();
                self.say("Atualizado.");
            }
            // Qualquer outra letra/número: vai para o primeiro nome que começa com o que foi digitado.
            K::Char(c) if (0x21..0x7F).contains(&c) => self.type_ahead(c),
            K::Esc | K::Char(_) => {}
        }
    }

    /// Busca pelo começo do nome: as letras digitadas em sequência (até 1,5 s entre elas) levam a seleção
    /// ao primeiro nome que começa com elas (a caixa conta). `q` e `r` não servem para começar a busca.
    fn type_ahead(&mut self, c: u8) {
        let now = ulib::uptime_ms();
        if now.saturating_sub(self.search_t) > 1500 {
            self.search.clear();
        }
        self.search_t = now;
        self.search.push_str(core::str::from_utf8(&[c]).unwrap_or(""));
        let want = self.search;
        let p = &mut self.panels[self.active];
        if let Some(i) = p.entries[..p.n].iter().position(|e| !e.up && e.name.as_str().starts_with(want.as_str())) {
            p.sel = i;
            p.clamp();
        }
        let mut m = Text::<64>::new();
        let _ = write!(m, "Busca: {}", want.as_str());
        self.say(m.as_str());
    }

    fn cur_path(&self, name: &str) -> Path {
        join(self.panels[self.active].path.as_str(), name)
    }

    fn go_up(&mut self) {
        let a = self.active;
        if self.panels[a].at_root() {
            return;
        }
        let from = Text::<NAME_MAX>::from_str(base(self.panels[a].path.as_str()));
        self.panels[a].path = Path::from_str(parent(self.panels[a].path.as_str()));
        self.panels[a].sel = 0;
        self.panels[a].top = 0;
        self.panels[a].load();
        self.panels[a].select_name(from.as_str());
    }

    fn enter(&mut self) {
        let a = self.active;
        let Some(e) = self.panels[a].current().copied() else { return };
        if e.up {
            return self.go_up();
        }
        let path = self.cur_path(e.name.as_str());
        if e.dir {
            self.panels[a].path = path;
            self.panels[a].sel = 0;
            self.panels[a].top = 0;
            if !self.panels[a].load() {
                self.fail();
            }
            return;
        }
        if path.as_str().starts_with("/bin/") || !e.name.as_str().contains('.') {
            self.run_program(path);
        } else {
            self.open_view(false);
        }
    }

    fn run_program(&mut self, path: Path) {
        print!("\x0c");
        match ulib::spawn(path.as_str(), "") {
            Some(pid) => {
                ulib::wait(pid);
            }
            None => {
                self.err("nao foi possivel executar");
            }
        }
        print!("\x0c");
        while ulib::deck_event().is_some() {}
        app::show_icons(&ICONS); // o programa trocou as teclas do D6
        self.reload_all();
    }

    // ---------------------------------------------------------------- operações

    fn begin(&mut self, op: Op) {
        let a = self.active;
        let Some(e) = self.panels[a].current().copied() else { return };
        self.op = op;
        self.overwrite = false;
        self.asking_overwrite = false;
        self.msg.clear();
        self.batch = false;
        let tagged = self.panels[a].tagged();
        if tagged > 0 && matches!(op, Op::Copy | Op::Move | Op::Delete) {
            // Lote: vale para todos os marcados (o destino é uma PASTA: a do outro painel por padrão).
            self.batch = true;
            self.batch_n = tagged;
            match op {
                Op::Delete => {
                    let _ = write!(self.msg, "Apagar {tagged} itens marcados?");
                    self.mode = Mode::Confirm;
                }
                _ => {
                    self.label = if op == Op::Copy { "Copiar marcados para (pasta)" } else { "Mover marcados para (pasta)" };
                    self.input.clear();
                    self.input.push_str(self.panels[a ^ 1].path.as_str());
                    self.mode = Mode::Prompt;
                }
            }
            return;
        }
        if op == Op::Mkdir {
            self.label = "Nova pasta";
            self.input.clear();
            self.input.push_str("nova");
            self.mode = Mode::Prompt;
            return;
        }
        if e.up {
            self.op = Op::None;
            self.say("Escolha um arquivo ou pasta (nao o '..').");
            return;
        }
        if e.long {
            self.op = Op::None;
            self.say("Nome grande demais para o fc (mais de 95 caracteres).");
            return;
        }
        self.src = self.cur_path(e.name.as_str());
        // /dados e a raiz de outro volume (exFAT): nao se move, renomeia nem apaga o ponto de montagem.
        if matches!(op, Op::Move | Op::Rename | Op::Delete) && self.src.as_str() == "/dados" {
            self.op = Op::None;
            self.say("/dados e um ponto de montagem (outro volume): entre nele para mexer nos arquivos.");
            return;
        }
        match op {
            Op::Copy | Op::Move => {
                self.label = if op == Op::Copy { "Copiar para" } else { "Mover para" };
                let other = self.panels[a ^ 1].path;
                self.input.clear();
                self.input.push_str(join(other.as_str(), e.name.as_str()).as_str());
                self.mode = Mode::Prompt;
            }
            Op::Rename => {
                self.label = "Novo nome";
                self.input.clear();
                self.input.push_str(e.name.as_str());
                self.mode = Mode::Prompt;
            }
            Op::Delete => {
                self.msg.clear();
                if e.dir {
                    let _ = write!(self.msg, "Apagar a PASTA {} e TUDO dentro dela?", e.name.as_str());
                } else {
                    let _ = write!(self.msg, "Apagar {}?", e.name.as_str());
                }
                self.mode = Mode::Confirm;
            }
            _ => {}
        }
    }

    fn key_prompt(&mut self, k: K) {
        match k {
            K::Esc | K::Back => self.cancel(),
            K::Backspace => {
                self.input.pop();
            }
            K::Enter => self.run_op(),
            K::Char(c) if (0x20..0x7F).contains(&c) => {
                let b = [c];
                self.input.push_str(core::str::from_utf8(&b).unwrap_or(""));
            }
            _ => {}
        }
    }

    fn key_confirm(&mut self, k: K) {
        match k {
            K::Enter | K::Char(b's' | b'S' | b'y' | b'Y') => {
                self.mode = Mode::Normal;
                if self.asking_overwrite {
                    self.overwrite = true;
                    self.asking_overwrite = false;
                    self.run_op();
                } else {
                    self.run_op();
                }
            }
            _ => self.cancel(),
        }
    }

    fn cancel(&mut self) {
        self.mode = Mode::Normal;
        self.op = Op::None;
        self.say("Cancelado.");
    }

    fn finish(&mut self, ok: bool, done: &str) {
        self.mode = Mode::Normal;
        self.op = Op::None;
        if ok {
            self.say(done);
        }
        let name = Text::<NAME_MAX>::from_str(base(self.dst.as_str()));
        self.reload_all();
        // Mostra o resultado no painel que o contém.
        for i in 0..2 {
            if ok && self.panels[i].path.as_str() == parent(self.dst.as_str()) {
                self.panels[i].select_name(name.as_str());
            }
        }
    }

    fn run_op(&mut self) {
        let a = self.active;
        if self.batch {
            return self.run_batch();
        }
        match self.op {
            Op::Mkdir => {
                let path = join(self.panels[a].path.as_str(), self.input.as_str());
                self.dst = path;
                let ok = ulib::fs::mkdir(path.as_str()) || self.fail();
                self.finish(ok, "Pasta criada.");
            }
            Op::Rename => {
                self.dst = join(parent(self.src.as_str()), self.input.as_str());
                self.do_move();
            }
            Op::Copy | Op::Move => {
                self.dst = Path::from_str(self.input.as_str());
                // Destino é uma pasta existente: coloca dentro dela, mantendo o nome.
                if let Some((_, true)) = ulib::fs::stat(self.dst.as_str()) {
                    self.dst = join(self.dst.as_str(), base(self.src.as_str()));
                }
                if self.op == Op::Copy { self.do_copy() } else { self.do_move() }
            }
            Op::Delete => {
                let src = self.src;
                self.dst = src;
                let ok = self.remove_tree(&src, 0);
                self.finish(ok, "Apagado.");
            }
            Op::None => {}
        }
    }

    /// Copia, move ou apaga TODOS os itens marcados do painel ativo.
    fn run_batch(&mut self) {
        let a = self.active;
        let op = self.op;
        let dir = Path::from_str(self.input.as_str());
        let n = self.panels[a].n;
        if op != Op::Delete {
            // O destino tem de ser uma pasta que existe.
            if !matches!(ulib::fs::stat(dir.as_str()), Some((_, true))) {
                self.err("o destino precisa ser uma pasta que existe");
                return self.end_batch(false, "");
            }
            // Algum item já existe lá? Pergunta uma vez se pode sobrescrever tudo.
            if !self.overwrite {
                let mut clash = 0;
                for i in 0..n {
                    let e = self.panels[a].entries[i];
                    if e.tag && ulib::fs::stat(join(dir.as_str(), e.name.as_str()).as_str()).is_some() {
                        clash += 1;
                    }
                }
                if clash > 0 {
                    self.msg.clear();
                    let _ = write!(self.msg, "{clash} item(ns) ja existe(m) em {}. Sobrescrever?", dir.as_str());
                    self.asking_overwrite = true;
                    self.mode = Mode::Confirm;
                    return;
                }
            }
        }
        self.mode = Mode::Normal;
        let (mut done, mut ok) = (0usize, true);
        for i in 0..n {
            let e = self.panels[a].entries[i];
            if !e.tag {
                continue;
            }
            self.batch_i = done + 1;
            let src = join(self.panels[a].path.as_str(), e.name.as_str());
            let dst = join(dir.as_str(), e.name.as_str());
            ok = match op {
                Op::Copy => self.copy_tree(&src, &dst, 0),
                Op::Move => {
                    let mut ok = true;
                    if src.as_str() == dst.as_str() {
                        ok = self.err("origem e destino sao iguais");
                    } else if self.overwrite {
                        match ulib::fs::stat(dst.as_str()) {
                            Some((_, true)) => ok = self.err("o destino e uma pasta"),
                            Some(_) => ok = ulib::fs::remove(dst.as_str()) || self.fail(),
                            None => {}
                        }
                    }
                    self.progress("Movendo", &src);
                    ok && (ulib::fs::rename(src.as_str(), dst.as_str()) || self.fail())
                }
                _ => self.remove_tree(&src, 0),
            };
            if !ok {
                break;
            }
            done += 1;
        }
        self.dst = dir;
        let (what, one) = match op {
            Op::Copy => ("Copiados", "Copiado"),
            Op::Move => ("Movidos", "Movido"),
            _ => ("Apagados", "Apagado"),
        };
        let mut m = Text::<64>::new();
        let _ = if done == 1 { write!(m, "{one} 1 item.") } else { write!(m, "{what} {done} itens.") };
        self.end_batch(ok, m.as_str());
    }

    /// Fim de um lote: limpa as marcas, relê os painéis e mostra o resultado.
    fn end_batch(&mut self, ok: bool, done: &str) {
        for p in self.panels.iter_mut() {
            for e in p.entries[..p.n].iter_mut() {
                e.tag = false;
            }
        }
        self.batch = false;
        self.batch_n = 0;
        self.mode = Mode::Normal;
        self.op = Op::None;
        if ok {
            self.say(done);
        }
        self.reload_all();
    }

    /// Se o destino já existe e ainda não foi autorizado, pergunta. Retorna true se deve parar.
    fn ask_overwrite(&mut self) -> bool {
        if self.overwrite || ulib::fs::stat(self.dst.as_str()).is_none() {
            return false;
        }
        self.msg.clear();
        let _ = write!(self.msg, "{} ja existe. Sobrescrever?", base(self.dst.as_str()));
        self.asking_overwrite = true;
        self.mode = Mode::Confirm;
        true
    }

    fn do_copy(&mut self) {
        if self.ask_overwrite() {
            return;
        }
        let (src, dst) = (self.src, self.dst);
        let ok = self.copy_tree(&src, &dst, 0);
        self.finish(ok, "Copiado.");
    }

    fn do_move(&mut self) {
        if self.src.as_str() == self.dst.as_str() {
            let ok = self.err("origem e destino sao iguais");
            return self.finish(ok, "");
        }
        if self.ask_overwrite() {
            return;
        }
        let (src, dst) = (self.src, self.dst);
        let mut ok = true;
        if self.overwrite {
            match ulib::fs::stat(dst.as_str()) {
                Some((_, true)) => ok = self.err("o destino e uma pasta"),
                Some(_) => ok = ulib::fs::remove(dst.as_str()) || self.fail(),
                None => {}
            }
        }
        if ok {
            ok = ulib::fs::rename(src.as_str(), dst.as_str()) || self.fail();
        }
        self.finish(ok, "Movido.");
    }

    fn progress(&mut self, verb: &str, path: &Path) {
        self.msg.clear();
        if self.batch_n > 0 {
            // Lote: "[3/10] Copiando nome  [#####-----]".
            let (i, n) = (self.batch_i, self.batch_n);
            let filled = (i.saturating_sub(1) * 10) / n.max(1);
            let _ = write!(self.msg, "[{i}/{n}] {verb} {}  [", base(path.as_str()));
            for k in 0..10 {
                let _ = self.msg.write_str(if k < filled { "#" } else { "-" });
            }
            let _ = self.msg.write_str("]");
        } else {
            let _ = write!(self.msg, "{verb} {}...", base(path.as_str()));
        }
        self.draw();
    }

    fn copy_tree(&mut self, src: &Path, dst: &Path, depth: usize) -> bool {
        if depth > DEPTH_MAX {
            return self.err("pastas aninhadas demais");
        }
        let Some((_, is_dir)) = ulib::fs::stat(src.as_str()) else { return self.fail() };
        if !is_dir {
            self.progress("Copiando", src);
            match ulib::fs::stat(dst.as_str()) {
                Some((_, true)) => return self.err("o destino e uma pasta"),
                Some(_) => {
                    if !self.overwrite {
                        return self.err("ja existe");
                    }
                    if !ulib::fs::remove(dst.as_str()) {
                        return self.fail();
                    }
                }
                None => {}
            }
            return ulib::fs::copy(src.as_str(), dst.as_str()) || self.fail();
        }
        let mut with_slash = Path::from_str(src.as_str());
        with_slash.push_str("/");
        if starts_with_ci(dst.as_str(), with_slash.as_str()) {
            return self.err("nao da para copiar uma pasta para dentro dela mesma");
        }
        match ulib::fs::stat(dst.as_str()) {
            None => {
                if !ulib::fs::mkdir(dst.as_str()) {
                    return self.fail();
                }
            }
            Some((_, true)) => {}
            Some(_) => return self.err("existe um arquivo com esse nome"),
        }
        let mut buf = [0u8; LIST_BUF];
        let Some(list) = ulib::fs::list(src.as_str(), &mut buf) else { return self.fail() };
        if list.len() + 64 >= LIST_BUF {
            return self.err("pasta grande demais para copiar de uma vez");
        }
        for line in list.lines() {
            let Some((name, _)) = line.split_once('\t') else { continue };
            let name = name.trim_end_matches('/');
            if !self.copy_tree(&join(src.as_str(), name), &join(dst.as_str(), name), depth + 1) {
                return false;
            }
        }
        true
    }

    fn remove_tree(&mut self, path: &Path, depth: usize) -> bool {
        if depth > DEPTH_MAX {
            return self.err("pastas aninhadas demais");
        }
        let Some((_, is_dir)) = ulib::fs::stat(path.as_str()) else { return self.fail() };
        if is_dir {
            let mut buf = [0u8; LIST_BUF];
            let Some(list) = ulib::fs::list(path.as_str(), &mut buf) else { return self.fail() };
            if list.len() + 64 >= LIST_BUF {
                return self.err("pasta grande demais para apagar de uma vez");
            }
            for line in list.lines() {
                let Some((name, _)) = line.split_once('\t') else { continue };
                if !self.remove_tree(&join(path.as_str(), name.trim_end_matches('/')), depth + 1) {
                    return false;
                }
            }
        }
        self.progress("Apagando", path);
        ulib::fs::remove(path.as_str()) || self.fail()
    }

    // ---------------------------------------------------------------- visualizador

    fn open_view(&mut self, hex: bool) {
        let a = self.active;
        let Some(e) = self.panels[a].current().copied() else { return };
        if e.up || e.dir {
            self.say("Escolha um arquivo para ver.");
            return;
        }
        let path = self.cur_path(e.name.as_str());
        self.open_view_at(path, hex);
    }

    /// Abre o visualizador num arquivo (também usado para reabrir o que estava aberto).
    fn open_view_at(&mut self, path: Path, hex: bool) {
        let buf = view_buf();
        let Some(len) = ulib::read_file(path.as_str(), &mut buf[..]) else {
            self.err("nao foi possivel ler o arquivo");
            return;
        };
        let lines = view_lines();
        let mut n = 1;
        let mut col = 0;
        lines[0] = 0;
        for (i, &b) in buf[..len].iter().enumerate() {
            if b == b'\n' {
                col = 0;
            } else if b != b'\r' {
                col += 1;
                if col < W - 2 {
                    continue;
                }
                col = 0;
            } else {
                continue;
            }
            if n < LINES_MAX {
                lines[n] = i as u32 + 1;
                n += 1;
            }
        }
        self.view = View { path, len, hex, top: 0, nlines: n, truncated: len == VIEW_MAX };
        self.mode = Mode::Viewer;
    }

    fn view_rows(&self) -> usize {
        if self.view.hex { self.view.len.div_ceil(16).max(1) } else { self.view.nlines }
    }

    fn key_viewer(&mut self, k: K) {
        let rows = self.view_rows();
        let page = ROWS + 1;
        let v = &mut self.view;
        match k {
            K::Up => v.top = v.top.saturating_sub(1),
            K::Down => v.top += 1,
            K::PgUp => v.top = v.top.saturating_sub(page),
            K::PgDn => v.top += page,
            K::Page => v.top = if v.top + page >= rows { 0 } else { v.top + page },
            K::Home => v.top = 0,
            K::End => v.top = rows,
            K::Hex | K::Char(b'h' | b'H') => {
                v.hex = !v.hex;
                v.top = 0;
            }
            K::Esc | K::Back | K::View | K::Enter | K::Backspace => self.mode = Mode::Normal,
            _ => {}
        }
        let rows = self.view_rows();
        self.view.top = self.view.top.min(rows.saturating_sub(page));
    }

    // ---------------------------------------------------------------- desenho

    fn draw(&self) {
        print!("\x0b"); // cursor no topo, sem apagar: não pisca
        match self.mode {
            Mode::Viewer => self.draw_viewer(),
            Mode::Help => self.draw_help(),
            _ => self.draw_panels(),
        }
    }

    fn draw_panels(&self) {
        emit_bar(" LeanOS File Commander");
        for row in 0..ROWS + 2 {
            let mut t = Text::<256>::new();
            self.cell(&mut t, 0, row);
            self.cell(&mut t, 1, row);
            emit(&t);
        }
        // Linha de detalhes do item selecionado + espaço livre.
        let mut t = Text::<256>::new();
        let p = &self.panels[self.active];
        if let Some(e) = p.current() {
            if e.up {
                let _ = write!(t, " ..  (pasta acima)");
            } else if e.dir {
                let _ = write!(t, " {}  <pasta>", e.name.as_str());
            } else {
                let _ = write!(t, " {}  {} bytes", e.name.as_str(), e.size);
            }
        }
        if p.truncated {
            let _ = write!(t, "  (lista cortada em {MAXE})");
        }
        if p.tagged() > 0 {
            let _ = write!(t, "  [{} marcados]", p.tagged());
        }
        pad(&mut t, 44);
        match self.free {
            Some((f, tot)) => {
                let _ = write!(t, "Livre: {} MiB de {} MiB", f >> 10, tot >> 10);
            }
            None => {
                let _ = write!(t, "(sem cartao SD)");
            }
        }
        emit(&t);
        // Linha de mensagem / pergunta.
        let mut t = Text::<256>::new();
        match self.mode {
            Mode::Prompt => {
                let _ = write!(t, " {}: {}_", self.label, self.input.as_str());
            }
            Mode::Confirm => {
                let _ = write!(t, " {}  [S]im / [N]ao  (D6: Enter / Voltar)", self.msg.as_str());
            }
            _ => {
                let _ = write!(t, " {}", self.msg.as_str());
            }
        }
        emit(&t);
        emit_bar(" F1 Ajuda  F2 Renom  F3 Ver  F4 Hex  F5 Copia  F6 Move  F7 Pasta  F8 Apaga");
        emit_bar(" F9 Cima  F10 Baixo  F11 Enter  F12 Tab  S-F1 Voltar  S-F2 Pag  S-F3 Menu");
    }

    /// Uma linha (`row`) de um painel, com exatamente PW colunas visíveis.
    fn cell(&self, t: &mut Text<256>, pi: usize, row: usize) {
        let p = &self.panels[pi];
        let active = pi == self.active;
        if row == 0 || row == ROWS + 1 {
            let _ = t.write_str("+");
            let mut used = 0;
            if row == 0 {
                // Título: o caminho (o fim dele, se for longo).
                let path = p.path.as_str();
                let shown = if path.len() > PW - 6 { &path[path.len() - (PW - 9)..] } else { path };
                let dots = if path.len() > PW - 6 { "..." } else { "" };
                if active {
                    let _ = t.write_str("\x0e");
                }
                let _ = write!(t, " {dots}{shown} ");
                if active {
                    let _ = t.write_str("\x0f");
                }
                used = 2 + dots.len() + shown.len();
            }
            for _ in used..PW - 2 {
                let _ = t.write_str("-");
            }
            let _ = t.write_str("+");
            return;
        }
        let idx = p.top + row - 1;
        let _ = t.write_str("|");
        let mut inner = Text::<64>::new();
        if idx < p.n {
            let e = &p.entries[idx];
            let size = if e.up {
                Text::<12>::from_str("<SUBIR>")
            } else if e.dir {
                Text::<12>::from_str("<PASTA>")
            } else {
                fmt_size(e.size)
            };
            let shown = e.name.as_str();
            let mut cut = Text::<40>::new();
            if shown.chars().count() > 23 || e.long {
                // Corta no 22o caractere e marca com ".." (ou "*" se o nome nem coube no fc).
                for c in shown.chars().take(22) {
                    let mut b = [0u8; 4];
                    cut.push_str(c.encode_utf8(&mut b));
                }
                cut.push_str(if e.long { "*" } else { ".." });
            } else {
                cut.push_str(shown);
            }
            let _ = write!(inner, "{}{:<24}{:>11}", if e.tag { "*" } else { " " }, cut.as_str(), size.as_str());
        }
        pad(&mut inner, PW - 2);
        if idx == p.sel && idx < p.n {
            if active {
                let _ = write!(t, "\x0e{}\x0f", inner.as_str());
            } else {
                let _ = write!(t, ">{}", &inner.as_str()[1..]);
            }
        } else {
            let _ = t.write_str(inner.as_str());
        }
        let _ = t.write_str("|");
    }

    fn draw_viewer(&self) {
        let v = &self.view;
        let mut title = Text::<128>::new();
        let rows = self.view_rows();
        let _ = write!(
            title,
            " Ver: {}  [{}]  linha {}/{}{}",
            v.path.as_str(),
            if v.hex { "hex" } else { "texto" },
            (v.top + 1).min(rows),
            rows,
            if v.truncated { "  (so os primeiros 64 KiB)" } else { "" }
        );
        emit_bar(title.as_str());
        let buf = view_buf();
        let lines = view_lines();
        for r in 0..ROWS + 2 {
            let mut t = Text::<256>::new();
            let i = v.top + r;
            if v.hex {
                let off = i * 16;
                if off < v.len {
                    let end = (off + 16).min(v.len);
                    let _ = write!(t, " {off:06X}  ");
                    for j in off..off + 16 {
                        if j < end {
                            let _ = write!(t, "{:02X} ", buf[j]);
                        } else {
                            let _ = t.write_str("   ");
                        }
                    }
                    let _ = t.write_str(" ");
                    for &b in &buf[off..end] {
                        let _ = t.write_str(if (0x20..0x7F).contains(&b) { ascii(b) } else { "." });
                    }
                }
            } else if i < v.nlines {
                let start = lines[i] as usize;
                let end = if i + 1 < v.nlines { lines[i + 1] as usize } else { v.len };
                let _ = t.write_str(" ");
                for &b in &buf[start..end.min(v.len)] {
                    match b {
                        b'\n' | b'\r' => {}
                        b'\t' => {
                            let _ = t.write_str(" ");
                        }
                        0x20..=0x7E => {
                            let _ = t.write_str(ascii(b));
                        }
                        _ => {
                            let _ = t.write_str(".");
                        }
                    }
                }
            }
            emit(&t);
        }
        emit(&Text::<256>::new());
        emit(&{
            let mut t = Text::<256>::new();
            let _ = t.write_str(" Setas/PgUp/PgDn rolam | F4 ou Hex alterna texto/hex | Esc, Enter ou Voltar fecham");
            t
        });
        emit_bar(" S-F3 / Menu (D6) fecha o File Commander");
    }

    fn draw_help(&self) {
        const HELP: [&str; 21] = [
            " File Commander - ajuda",
            "",
            " As teclas do D6 e as F-teclas sao as mesmas (tecla n do D6 = Fn). Como no Norton Commander:",
            "   F1 Ajuda   F2 Renomear   F3 Ver (texto)   F4 Hex   F5 Copia   F6 Move   F7 Pasta   F8 Apaga",
            " e, para navegar sem o teclado completo:",
            "   F9 Cima   F10 Baixo   F11 Enter   F12 Tab (troca de painel)   S-F1 Voltar (sobe)",
            "   S-F2 Pag (desce uma pagina; no fim volta ao topo)   S-F3 Menu (sai)",
            "",
            " So no teclado: setas, PgUp, PgDn, Home, End, Tab, Enter, Backspace (sobe), Del (apaga),",
            "   ? (esta ajuda), r (atualiza), q (sai). Digite o comeco de um nome para ir ate ele. Insert ou Espaco marca; * todos:",
            "   copiar, mover e apagar valem para todos os marcados (so no teclado; o D6 nao tem tecla de marcar).",
            "",
            " Enter abre pasta, roda programa (em /bin) ou mostra o arquivo.",
            " Copiar e mover vao para o outro painel (o campo de nome pode ser editado).",
            " Nos campos de nome: Enter (F11) confirma, Esc (S-F1) cancela.",
            " Nomes longos e a caixa conta (Leia.txt e leia.txt sao diferentes). Qualquer tecla volta.",
            "",
            "",
            "",
            "",
            "",
        ];
        emit_bar(HELP[0]);
        for r in 1..SCREEN_ROWS - 1 {
            let mut t = Text::<256>::new();
            let _ = t.write_str(HELP.get(r).copied().unwrap_or(""));
            emit(&t);
        }
        emit_bar("");
    }
}

// ------------------------------------------------------------------ utilitários de tela

/// Um caractere ASCII imprimível como `&str` (para montar linhas sem alocar).
fn ascii(b: u8) -> &'static str {
    const TABLE: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";
    let i = (b - 0x20) as usize;
    &TABLE[i..i + 1]
}

fn visible(s: &str) -> usize {
    s.chars().filter(|&c| c != '\u{e}' && c != '\u{f}').count()
}

/// Completa com espaços até `cols` colunas visíveis.
fn pad<const N: usize>(t: &mut Text<N>, cols: usize) {
    for _ in visible(t.as_str())..cols {
        let _ = t.write_str(" ");
    }
}

/// Imprime a linha preenchida até a largura da tela (apaga o que havia antes).
fn emit(t: &Text<256>) {
    let mut line = Text::<256>::new();
    let _ = line.write_str(t.as_str());
    pad(&mut line, W);
    println!("{}", line.as_str());
}

/// Barra em vídeo reverso, largura total.
fn emit_bar(text: &str) {
    let mut t = Text::<256>::new();
    let _ = write!(t, "\x0e{text}");
    pad(&mut t, W);
    let _ = t.write_str("\x0f");
    println!("{}", t.as_str());
}

// ------------------------------------------------------------------ framework

impl App for Fc {
    fn state_version(&self) -> u32 {
        2
    }
    /// Painéis (pasta, seleção e rolagem) e qual está ativo: reabre exatamente onde estava.
    fn save_state(&self, w: &mut StateWriter) {
        w.put_u8(self.active as u8);
        for p in self.panels.iter() {
            w.put_str(p.path.as_str());
            w.put_u16(p.sel as u16);
            w.put_u16(p.top as u16);
        }
        // Visualizador aberto: arquivo, modo e posição.
        let viewing = self.mode == Mode::Viewer;
        w.put_bool(viewing);
        if viewing {
            w.put_str(self.view.path.as_str());
            w.put_bool(self.view.hex);
            w.put_u32(self.view.top as u32);
        }
    }
    fn load_state(&mut self, r: &mut StateReader) {
        let active = (r.get_u8() as usize).min(1);
        let mut saved = [(Path::new(), 0usize, 0usize); 2];
        for s in saved.iter_mut() {
            *s = (Path::from_str(r.get_str()), r.get_u16() as usize, r.get_u16() as usize);
        }
        let viewing = r.get_bool();
        let view = if viewing { Some((Path::from_str(r.get_str()), r.get_bool(), r.get_u32() as usize)) } else { None };
        if r.failed() {
            return;
        }
        self.reopen = view;
        self.active = active;
        for (p, (path, sel, top)) in self.panels.iter_mut().zip(saved) {
            if path.as_str().starts_with('/') {
                p.path = path;
                p.sel = sel;
                p.top = top;
            }
        }
    }
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn menu_icon(&self) -> Option<&'static [u8]> {
        None // o ícone do Menu já está em ICONS (tecla 14)
    }
    fn text_input(&self) -> bool {
        self.mode == Mode::Prompt
    }
    fn on_start(&mut self) {
        print!("\x0c");
        self.reload_all();
        self.say("? = ajuda");
        if let Some((path, hex, top)) = self.reopen.take() {
            self.open_view_at(path, hex);
            if self.mode == Mode::Viewer {
                self.view.top = top.min(self.view_rows().saturating_sub(ROWS + 1));
            }
        }
        self.draw();
    }
    fn on_char(&mut self, c: u8) {
        self.key(map_char(c));
    }
    fn on_press(&mut self, pos: usize) {
        if let Some(k) = map_pos(pos) {
            self.key(k);
        }
    }
}

fn main() {
    let mut fc = Fc::new();
    app::run(&mut fc);
    print!("\x0c");
}
