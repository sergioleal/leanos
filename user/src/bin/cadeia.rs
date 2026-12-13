//! cadeia: editor gráfico da cadeia de plugins LOPS, da entrada até a saída. É só uma cara gráfica para o que
//! já existe: lê e grava o MESMO `rig.txt` (docs/RIG.md) com o MESMO código do `rig` (`rigpkg`: leitura, escrita,
//! catálogo `KNOWN` dos plugins LOPS e verificador). Nada aqui define formato, plugin ou regra própria.
//!
//! Legenda fixa na tela (5 x 3, como o deck) mostra o que cada F faz agora; `:` abre a linha de comando estilo vi
//! (:w :q :q! :wq :x :e :e! :u :red; ZZ = :wq, ZQ = :q!), `u` desfaz e Ctrl+R refaz (100 níveis); [+] = não gravado.
//!
//! Tela: ENTRADA -> estágios (plugins LOPS, EQ, RAMO) -> SAÍDA, um board por vez. A tecla n do D6 = a tecla Fn do
//! teclado (veja `ICONS`): F1 plugin novo, F2 tira, F3/F4 nó anterior/seguinte, F5/F6 parâmetro acima/abaixo,
//! F7/F8 valor -/+, F9/F10 board anterior/seguinte, F11 board novo, F12 grava, S-F1 desfaz (volta/cancela nos diálogos), S-F2 OK
//! (Enter), S-F3 = Menu. Só no teclado: `[` `]` movem o estágio, `x` apaga o board, `r` renomeia, PgUp/PgDn = valor x10.
//!
//! Pasta do pacote: `/dados/rig` se existir `rig.txt` lá, senão `/rig` (como o `rig`); modelos em `models/*.nbn`
//! e IRs em `ir/*.nbi` dentro dela. Compilado hardfloat como o `rig` (usa `rigpkg`). O desenho reaproveita memória (alocador com listas livres).
//@ usa: gfx
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::fmt::Write;
use rigpkg::{Board, EqBand, EqKind, Gate, Package, PluginStage, Severity, Stage, TaxaDsp, KNOWN};
use ulib::app::{self, App};
use ulib::gfx::{Gfx, TRANSPARENT};
use ulib::text::Text;
use ulib::{KEY_DEL, KEY_DOWN, KEY_INS, KEY_LEFT, KEY_PGDN, KEY_PGUP, KEY_RIGHT, KEY_UP};

ulib::entry!(main);

// ---- alocador com listas livres por potência de 2 (o app aloca ao editar, revalidar e desenhar; a memória volta à lista) --------
const HEAP_SIZE: usize = 12 << 20;
#[repr(align(4096))]
struct Heap(UnsafeCell<[u8; HEAP_SIZE]>);
unsafe impl Sync for Heap {}
static HEAP: Heap = Heap(UnsafeCell::new([0; HEAP_SIZE]));
struct Al(UnsafeCell<AlState>);
struct AlState {
    next: usize,
    free: [usize; 32], // cabeça da lista livre de cada classe (endereço, 0 = vazia)
}
unsafe impl Sync for Al {}
static ALLOC_STATE: Al = Al(UnsafeCell::new(AlState { next: 0, free: [0; 32] }));
struct Pool;
fn classe(l: &Layout) -> usize {
    let n = l.size().max(l.align()).max(16).next_power_of_two();
    n.trailing_zeros() as usize
}
unsafe impl GlobalAlloc for Pool {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let s = unsafe { &mut *ALLOC_STATE.0.get() };
        let c = classe(&l);
        if s.free[c] != 0 {
            let p = s.free[c] as *mut usize;
            s.free[c] = unsafe { *p };
            return p as *mut u8;
        }
        let tam = 1usize << c;
        let base = HEAP.0.get() as usize;
        let al = tam.min(4096);
        let ini = (base + s.next + al - 1) & !(al - 1);
        if ini + tam > base + HEAP_SIZE {
            return core::ptr::null_mut();
        }
        s.next = ini + tam - base;
        ini as *mut u8
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let s = unsafe { &mut *ALLOC_STATE.0.get() };
        let c = classe(&l);
        unsafe { *(p as *mut usize) = s.free[c] };
        s.free[c] = p as usize;
    }
}
#[global_allocator]
static ALLOC: Pool = Pool;

// ---- modelo de edição -------------------------------------------------------------------------------------------

/// Um item da cadeia: um estágio ou o começo de um novo ramo em paralelo (`ramo`).
#[derive(Clone)]
enum Item {
    St(Stage),
    Ramo,
}

#[derive(Clone)]
struct BoardEd {
    name: String,
    in_gain: f32,
    gate: Option<Gate>,
    items: Vec<Item>,
    volume: f32,
}

impl BoardEd {
    fn novo(name: &str) -> BoardEd {
        BoardEd { name: name.to_string(), in_gain: 0.0, gate: None, items: Vec::new(), volume: 0.0 }
    }
    fn de(b: &Board) -> BoardEd {
        let mut items = Vec::new();
        for (i, s) in b.stages.iter().enumerate() {
            if b.ramos.contains(&i) {
                items.push(Item::Ramo);
            }
            items.push(Item::St(s.clone()));
        }
        BoardEd { name: b.name.clone(), in_gain: b.in_gain, gate: b.gate, items, volume: b.volume }
    }
    fn para(&self) -> Board {
        let mut o = Board::new(&self.name);
        o.in_gain = self.in_gain;
        o.gate = self.gate;
        o.volume = self.volume;
        for it in &self.items {
            match it {
                Item::Ramo => o.ramos.push(o.stages.len()),
                Item::St(s) => o.stages.push(s.clone()),
            }
        }
        o
    }
}

const MAX_NAME: usize = rigpkg::MAX_NAME;
const BLOCOS: [u32; 4] = [16, 32, 64, 128];
const EQ_NOMES: [&str; 5] = ["hp", "lp", "lowshelf", "highshelf", "peak"];
const EQ_KINDS: [EqKind; 5] = [EqKind::HighPass, EqKind::LowPass, EqKind::LowShelf, EqKind::HighShelf, EqKind::Peak];
const GATE_NOMES: [&str; 6] = ["abre (dB)", "histerese (dB)", "ataque (ms)", "hold (ms)", "soltura (ms)", "piso (dB)"];
const GATE_LIM: [(f32, f32, f32); 6] = [(-90.0, 0.0, 1.0), (0.0, 24.0, 1.0), (0.1, 50.0, 0.5), (0.0, 500.0, 10.0), (1.0, 1000.0, 10.0), (-90.0, 0.0, 1.0)];

fn arred(v: f32) -> f32 {
    let x = v * 1000.0;
    let i = if x >= 0.0 { (x + 0.5) as i32 } else { (x - 0.5) as i32 };
    i as f32 / 1000.0
}
fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo { lo } else if v > hi { hi } else { v }
}
fn eq_idx(k: EqKind) -> usize {
    EQ_KINDS.iter().position(|x| *x == k).unwrap_or(4)
}
fn curto(id: &str) -> &str {
    id.strip_prefix("com.leanos.").unwrap_or(id)
}

/// Nomes de parâmetro de valor inteiro (passo 1); os demais usam um passo derivado da faixa.
fn inteiro(nome: &str) -> bool {
    matches!(nome, "kind" | "mode" | "on" | "bypass" | "quality" | "mute" | "ratio" | "beats" | "unit" | "groups" | "restart" | "accent" | "fase" | "note" | "a4" | "shift" | "bpm" | "hold")
}
fn passo(nome: &str, lo: f32, hi: f32, v: f32) -> f32 {
    if nome == "freq" {
        let s = v * 0.05;
        return if s < 1.0 { 1.0 } else { s };
    }
    if inteiro(nome) {
        return 1.0;
    }
    let r = hi - lo;
    if r <= 1.0 { 0.1 } else if r <= 30.0 { 0.5 } else if r <= 200.0 { 1.0 } else { 10.0 }
}

fn valor_arg(p: &PluginStage, nome: &str, def: f32) -> f32 {
    p.get(nome).and_then(|v| parse_f(v)).unwrap_or(def)
}
fn parse_f(s: &str) -> Option<f32> {
    s.trim().parse::<f32>().ok()
}
fn set_arg(p: &mut PluginStage, nome: &str, val: &str) {
    if let Some(e) = p.args.iter_mut().find(|(k, _)| k == nome) {
        e.1 = val.to_string();
    } else {
        p.args.push((nome.to_string(), val.to_string()));
    }
}
fn fnum(v: f32) -> String {
    format!("{}", arred(v))
}

// ---- o app ------------------------------------------------------------------------------------------------------

const BG: u32 = 0x10141C;
const CARD: u32 = 0x1A2030;
const LINE: u32 = 0x2E3850;
const TXT: u32 = 0xE6E8EC;
const DIM: u32 = 0x8A93A6;
const ACC: u32 = 0x4AA3FF;
const OKC: u32 = 0x46C97A;
const ERC: u32 = 0xFF5D5D;
const WAC: u32 = 0xF0B429;

#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Normal,
    Escolhe, // lista de plugins para acrescentar
    Texto(u8), // 1 = nome do board, 2 = nome do pacote
    Cmd,       // linha de comando estilo vi (:w :q ...)
}

/// Teclas do D6 (a tecla n = Fn do teclado; a 15 e o Menu): F1 plugin +, F2 tira, F3/F4 no, F5/F6 parametro,
/// F7/F8 valor -/+, F9/F10 board, F11 board novo, F12 grava, S-F1 volta (cancela), S-F2 OK (Enter).
const ICONS: [(usize, &[u8]); 14] = [
    (0, ulib::icon!("cadeia/k0")),
    (1, ulib::icon!("cadeia/k1")),
    (2, ulib::icon!("cadeia/k2")),
    (3, ulib::icon!("cadeia/k3")),
    (4, ulib::icon!("cadeia/k4")),
    (5, ulib::icon!("cadeia/k5")),
    (6, ulib::icon!("cadeia/k6")),
    (7, ulib::icon!("cadeia/k7")),
    (8, ulib::icon!("cadeia/k8")),
    (9, ulib::icon!("cadeia/k9")),
    (10, ulib::icon!("cadeia/k10")),
    (11, ulib::icon!("cadeia/k11")),
    (12, ulib::icon!("cadeia/k12")),
    (13, ulib::icon!("cadeia/k13")),
];

/// Estado do modelo para desfazer/refazer (boards, pacote, cursor) e a versão dele.
#[derive(Clone)]
struct Snap {
    base: Package,
    boards: Vec<BoardEd>,
    b: usize,
    cur: usize,
    ver: u64,
}
const MAX_UNDO: usize = 100;
const TECLAS: [&str; 15] = ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "S-F1", "S-F2", "S-F3"];

struct Cadeia {
    g: Option<Gfx>,
    error: Option<&'static str>,
    base: Package,
    boards: Vec<BoardEd>,
    dir: String,
    modelos: Vec<String>,
    irs: Vec<String>,
    b: usize,   // board atual
    cur: usize, // nó: 0 pacote, 1 entrada, 2.. estágios, último = saída
    row: usize,
    modo: Modo,
    pick: usize,
    buf: Text<40>,
    msg: Text<120>,
    msg_ate: u64,
    ver: u64,
    salvo_ver: u64,
    prox: u64,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    quit: bool,
    z_pend: bool,
    nao_entendi: usize,
    issues: Vec<(Severity, Option<usize>, String)>,
    custo: Vec<f32>,
    ultimo: u64,
}

fn lista_arquivos(dir: &str, sub: &str, ext: &str) -> Vec<String> {
    let mut buf = [0u8; 8192];
    let path = format!("{dir}/{sub}");
    let mut v = Vec::new();
    if let Some(s) = ulib::readdir(&path, &mut buf) {
        for l in s.lines() {
            let l = l.trim();
            if l.ends_with(ext) && !l.ends_with('/') {
                v.push(format!("{sub}/{l}"));
            }
        }
    }
    v.sort();
    v
}

impl Cadeia {
    fn sujo(&self) -> bool {
        self.ver != self.salvo_ver
    }
    fn snapshot(&self) -> Snap {
        Snap { base: self.base.clone(), boards: self.boards.clone(), b: self.b, cur: self.cur, ver: self.ver }
    }
    fn registra(&mut self, s: Snap) {
        if self.undo.len() >= MAX_UNDO {
            self.undo.remove(0);
        }
        self.undo.push(s);
        self.redo.clear();
        self.ver = self.prox;
        self.prox += 1;
    }
    /// Executa uma edição e, se o rig.txt mudou, guarda o estado anterior para desfazer.
    fn aplica<F: FnOnce(&mut Self)>(&mut self, f: F) {
        let s = self.snapshot();
        let antes = self.pkg().to_text();
        f(self);
        if self.pkg().to_text() != antes {
            self.registra(s);
        }
    }
    fn restaura(&mut self, s: Snap) {
        self.base = s.base;
        self.boards = s.boards;
        self.b = s.b.min(self.boards.len() - 1);
        self.ver = s.ver;
        self.cur = s.cur.min(self.nos() - 1);
        self.row = 0;
        self.revalida();
    }
    fn desfaz(&mut self) {
        match self.undo.pop() {
            Some(s) => {
                let atual = self.snapshot();
                self.redo.push(atual);
                self.restaura(s);
                let m = format!("desfeito ({} restam)", self.undo.len());
                self.avisa(&m);
            }
            None => self.avisa("nada para desfazer"),
        }
    }
    fn refaz(&mut self) {
        match self.redo.pop() {
            Some(s) => {
                let atual = self.snapshot();
                self.undo.push(atual);
                self.restaura(s);
                let m = format!("refeito ({} para refazer)", self.redo.len());
                self.avisa(&m);
            }
            None => self.avisa("nada para refazer"),
        }
    }
    /// A linha de comando estilo vi (`:w`, `:q`, `:q!`, `:wq`, `:x`, `:e`, `:e!`, `:u`, `:red`).
    fn comando(&mut self) {
        let c = self.buf.as_str().trim().to_string();
        match c.as_str() {
            "" => {}
            "w" => self.salva(),
            "q" => {
                if self.sujo() {
                    self.avisa("alterações não gravadas, use :q! ou :wq");
                } else {
                    self.quit = true;
                }
            }
            "q!" => self.quit = true,
            "wq" | "x" => {
                self.salva();
                if !self.sujo() {
                    self.quit = true;
                }
            }
            "e" => {
                if self.sujo() {
                    self.avisa("alterações não gravadas, use :e! para descartar");
                } else {
                    self.carrega();
                }
            }
            "e!" => self.carrega(),
            "u" | "undo" => self.desfaz(),
            "red" | "redo" => self.refaz(),
            _ => {
                let m = format!("comando desconhecido: :{c}");
                self.avisa(&m);
            }
        }
    }
    fn legenda(&self) -> [&'static str; 15] {
        let mut l = [""; 15];
        l[14] = "menu";
        match self.modo {
            Modo::Normal => {
                l = ["+ plugin", "- plugin", "no <", "no >", "param ^", "param v", "valor -", "valor +", "board <", "board >", "board novo", "grava", "desfaz", "OK", "menu"];
            }
            Modo::Escolhe => {
                l[4] = "sobe";
                l[5] = "desce";
                l[12] = "volta";
                l[13] = "escolhe";
            }
            Modo::Texto(_) | Modo::Cmd => {
                l[12] = "cancela";
                l[13] = "OK";
            }
        }
        l
    }
    fn pkg(&self) -> Package {
        let mut p = self.base.clone();
        p.boards = self.boards.iter().map(|b| b.para()).collect();
        p
    }

    fn items_len(&self) -> usize {
        self.boards[self.b].items.len()
    }
    /// Nós: 0 pacote, 1 entrada, 2..2+n estágios/ramos, 2+n saída.
    fn nos(&self) -> usize {
        self.items_len() + 3
    }

    fn avisa(&mut self, t: &str) {
        self.msg = Text::from_str(t);
        self.msg_ate = ulib::uptime_ms() + 6000;
    }

    fn revalida(&mut self) {
        let p = self.pkg();
        self.issues.clear();
        for i in rigpkg::check(&p) {
            self.issues.push((i.severity, i.board, i.msg));
        }
        self.custo = p.boards.iter().map(|b| rigpkg::board_cost_us_at(b, p.block)).collect();
    }

    fn carrega(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.ver = 0;
        self.salvo_ver = 0;
        self.prox = 1;
        self.b = 0;
        self.cur = 1;
        self.row = 0;
        let dados = ulib::fs::stat("/dados/rig/rig.txt").is_some();
        let rig = ulib::fs::stat("/rig/rig.txt").is_some();
        self.dir = String::from(if dados || (!rig && ulib::fs::stat("/dados").is_some()) { "/dados/rig" } else { "/rig" });
        let mut text = alloc::vec![0u8; 60 * 1024];
        let n = ulib::read_file(&format!("{}/rig.txt", self.dir), &mut text);
        let mut ok = false;
        if let Some(n) = n {
            if let Ok(s) = core::str::from_utf8(&text[..n]) {
                let parsed = rigpkg::parse(s);
                self.nao_entendi = parsed.errors.len();
                if let Some(p) = parsed.package {
                    self.boards = p.boards.iter().map(BoardEd::de).collect();
                    self.base = p;
                    self.base.boards = Vec::new();
                    ok = true;
                }
            }
        }
        if !ok {
            self.base = Package::default();
            self.base.name = "rig".to_string();
            self.boards = Vec::new();
        }
        if self.boards.is_empty() {
            self.boards.push(BoardEd::novo("board 1"));
        }
        self.modelos = lista_arquivos(&self.dir, "models", ".nbn");
        self.irs = lista_arquivos(&self.dir, "ir", ".nbi");
        let (d, nm, ni) = (self.dir.clone(), self.modelos.len(), self.irs.len());
        if ok {
            self.avisa(&format!("{d}/rig.txt lido ({} boards, {nm} modelos, {ni} IRs)", self.boards.len()));
        } else {
            self.avisa(&format!("sem {d}/rig.txt: pacote novo ({nm} modelos, {ni} IRs na pasta)"));
        }
        self.revalida();
    }

    fn salva(&mut self) {
        self.revalida();
        let erros = self.issues.iter().filter(|i| i.0 == Severity::Error).count();
        if erros > 0 {
            self.avisa(&format!("nao gravei: {erros} erro(s) (veja a lista abaixo)"));
            return;
        }
        let texto = self.pkg().to_text();
        if texto.len() > 60 * 1024 {
            self.avisa("rig.txt passa de 60 KiB: nao gravei");
            return;
        }
        let _ = ulib::fs::mkdir(&self.dir);
        let path = format!("{}/rig.txt", self.dir);
        if ulib::fs::write(&path, texto.as_bytes()) {
            self.salvo_ver = self.ver;
            self.avisa(&format!("gravado {path} ({} bytes)", texto.len()));
        } else {
            self.avisa(&format!("ERRO ao gravar {path}"));
        }
    }

    // ---- acrescentar / tirar / mover
    fn lista_novos(&self) -> usize {
        KNOWN.len() + 2 // plugins LOPS + EQ interno + RAMO
    }
    fn nome_novo(&self, i: usize) -> String {
        if i < KNOWN.len() {
            curto(KNOWN[i].id).to_string()
        } else if i == KNOWN.len() {
            "eq (estagio interno)".to_string()
        } else {
            "ramo (em paralelo)".to_string()
        }
    }
    fn acrescenta(&mut self, i: usize) {
        let it = if i < KNOWN.len() {
            let k = &KNOWN[i];
            let mut p = PluginStage::new(k.id);
            for (nome, _) in k.assets {
                p.args.push((nome.to_string(), String::new()));
            }
            Item::St(Stage::Plugin(p))
        } else if i == KNOWN.len() {
            Item::St(Stage::Eq(EqBand { kind: EqKind::Peak, freq: 1000.0, gain_db: 0.0, q: 0.707 }))
        } else {
            Item::Ramo
        };
        let pos = if self.cur >= 2 { (self.cur - 1).min(self.items_len()) } else { 0 };
        self.boards[self.b].items.insert(pos, it);
        self.cur = pos + 2;
        self.row = 0;
        self.revalida();
    }
    fn tira(&mut self) {
        let n = self.items_len();
        if self.cur >= 2 && self.cur < 2 + n {
            self.boards[self.b].items.remove(self.cur - 2);
            self.cur = self.cur.min(self.nos() - 2).max(1);
            self.row = 0;
            self.revalida();
        }
    }
    fn move_item(&mut self, dir: i32) {
        let n = self.items_len();
        if self.cur < 2 || self.cur >= 2 + n {
            return;
        }
        let i = self.cur - 2;
        let j = i as i32 + dir;
        if j < 0 || j as usize >= n {
            return;
        }
        self.boards[self.b].items.swap(i, j as usize);
        self.cur = j as usize + 2;
        self.revalida();
    }
    fn novo_board(&mut self) {
        if self.boards.len() >= rigpkg::MAX_BOARDS {
            self.avisa("limite de boards");
            return;
        }
        let nome = format!("board {}", self.boards.len() + 1);
        self.boards.push(BoardEd::novo(&nome));
        self.b = self.boards.len() - 1;
        self.cur = 1;
        self.row = 0;
        self.revalida();
    }
    fn apaga_board(&mut self) {
        if self.boards.len() <= 1 {
            self.avisa("o pacote precisa de pelo menos um board");
            return;
        }
        self.boards.remove(self.b);
        self.b = self.b.min(self.boards.len() - 1);
        self.cur = 1;
        self.row = 0;
        self.revalida();
    }
    fn troca_board(&mut self, d: i32) {
        let n = self.boards.len() as i32;
        self.b = ((self.b as i32 + d).rem_euclid(n)) as usize;
        self.cur = self.cur.min(self.nos() - 1);
        self.row = 0;
    }

    // ---- parâmetros do nó atual: (rótulo, valor) por linha
    fn linhas(&self) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = Vec::new();
        let n = self.items_len();
        if self.cur == 0 {
            v.push(("nome".into(), self.base.name.clone()));
            v.push(("bloco".into(), format!("{} amostras (rig.txt: 16/32/64/128)", self.base.block)));
            v.push(("entrada".into(), format!("canal {}", self.base.input)));
            v.push(("taxa do dsp".into(), taxa_txt(self.base.taxa_dsp).to_string()));
            v.push(("threads".into(), format!("{}", self.base.threads)));
        } else if self.cur == 1 {
            let b = &self.boards[self.b];
            v.push(("ganho (dB)".into(), fnum(b.in_gain)));
            v.push(("gate".into(), if b.gate.is_some() { "ligado".into() } else { "desligado".into() }));
            if let Some(g) = b.gate {
                for (i, x) in [g.open_db, g.hyst_db, g.attack_ms, g.hold_ms, g.release_ms, g.floor_db].iter().enumerate() {
                    v.push((GATE_NOMES[i].into(), fnum(*x)));
                }
            }
        } else if self.cur == n + 2 {
            v.push(("volume (dB)".into(), fnum(self.boards[self.b].volume)));
        } else {
            match &self.boards[self.b].items[self.cur - 2] {
                Item::Ramo => v.push(("ramo".into(), "novo ramo em paralelo (mesma entrada; saidas somadas)".into())),
                Item::St(Stage::Eq(e)) => {
                    v.push(("tipo".into(), EQ_NOMES[eq_idx(e.kind)].into()));
                    v.push(("freq (Hz)".into(), fnum(e.freq)));
                    v.push(("ganho (dB)".into(), fnum(e.gain_db)));
                    v.push(("q".into(), fnum(e.q)));
                }
                Item::St(Stage::Plugin(p)) => {
                    if let Some(k) = rigpkg::known(&p.id) {
                        for (nome, _) in k.assets {
                            let s = p.get(nome).unwrap_or("");
                            v.push(((*nome).into(), if s.is_empty() { "(escolha com + / -)".into() } else { s.into() }));
                        }
                        for (nome, _, _, def) in k.params {
                            v.push(((*nome).into(), fnum(valor_arg(p, nome, *def))));
                        }
                    } else {
                        v.push(("plugin".into(), format!("{} (desconhecido)", p.id)));
                    }
                }
            }
        }
        v
    }

    fn ajusta(&mut self, dir: i32, grande: bool) {
        let n = self.items_len();
        let row = self.row;
        let mult = if grande { 10.0 } else { 1.0 };
        let d = dir as f32;
        if self.cur == 0 {
            match row {
                1 => {
                    let i = BLOCOS.iter().position(|b| *b == self.base.block).unwrap_or(2) as i32;
                    self.base.block = BLOCOS[(i + dir).rem_euclid(4) as usize];
                }
                2 => self.base.input = clamp(self.base.input as f32 + d, 1.0, 6.0) as u8,
                3 => {
                    const T: [TaxaDsp; 5] = [TaxaDsp::Legado, TaxaDsp::Fluxo, TaxaDsp::Baixa { qualidade: 0 }, TaxaDsp::Baixa { qualidade: 1 }, TaxaDsp::Baixa { qualidade: 2 }];
                    let i = T.iter().position(|t| *t == self.base.taxa_dsp).unwrap_or(0) as i32;
                    self.base.taxa_dsp = T[(i + dir).rem_euclid(5) as usize];
                }
                4 => self.base.threads = if self.base.threads == 1 { 2 } else { 1 },
                _ => {}
            }
        } else if self.cur == 1 {
            let b = &mut self.boards[self.b];
            match row {
                0 => b.in_gain = clamp(arred(b.in_gain + d * 0.5 * mult), -60.0, 60.0),
                1 => {
                    b.gate = if b.gate.is_some() {
                        None
                    } else {
                        Some(Gate { open_db: -60.0, hyst_db: 6.0, attack_ms: 1.0, hold_ms: 50.0, release_ms: 100.0, floor_db: -80.0 })
                    }
                }
                r if r >= 2 => {
                    if let Some(g) = b.gate.as_mut() {
                        let i = r - 2;
                        let (lo, hi, st) = GATE_LIM[i];
                        let f = [&mut g.open_db, &mut g.hyst_db, &mut g.attack_ms, &mut g.hold_ms, &mut g.release_ms, &mut g.floor_db];
                        let x = f.into_iter().nth(i).unwrap();
                        *x = clamp(arred(*x + d * st * mult), lo, hi);
                    }
                }
                _ => {}
            }
        } else if self.cur == n + 2 {
            let b = &mut self.boards[self.b];
            b.volume = clamp(arred(b.volume + d * 0.5 * mult), -60.0, 60.0);
        } else {
            let (modelos, irs) = (self.modelos.clone(), self.irs.clone());
            let it = &mut self.boards[self.b].items[self.cur - 2];
            match it {
                Item::Ramo => {}
                Item::St(Stage::Eq(e)) => match row {
                    0 => e.kind = EQ_KINDS[(eq_idx(e.kind) as i32 + dir).rem_euclid(5) as usize],
                    1 => e.freq = clamp(arred(e.freq + d * passo("freq", 10.0, 20000.0, e.freq) * mult), 10.0, 20000.0),
                    2 => e.gain_db = clamp(arred(e.gain_db + d * 0.5 * mult), -24.0, 24.0),
                    3 => e.q = clamp(arred(e.q + d * 0.1 * mult), 0.1, 20.0),
                    _ => {}
                },
                Item::St(Stage::Plugin(p)) => {
                    if let Some(k) = rigpkg::known(&p.id) {
                        let na = k.assets.len();
                        if row < na {
                            let (nome, ext) = k.assets[row];
                            let lista = if ext == "nbi" { &irs } else { &modelos };
                            if lista.is_empty() {
                                self.msg = Text::from_str("pasta sem arquivos desse tipo (copie para models/ ou ir/ do pacote)");
                                self.msg_ate = ulib::uptime_ms() + 6000;
                            } else {
                                let atual = p.get(nome).unwrap_or("");
                                let i = lista.iter().position(|f| f == atual).map(|i| i as i32).unwrap_or(if dir > 0 { -1 } else { 0 });
                                let novo = &lista[(i + dir).rem_euclid(lista.len() as i32) as usize];
                                set_arg(p, nome, novo);
                            }
                        } else if let Some((nome, lo, hi, def)) = k.params.get(row - na) {
                            let v = valor_arg(p, nome, *def);
                            let nv = clamp(arred(v + d * passo(nome, *lo, *hi, v) * mult), *lo, *hi);
                            set_arg(p, nome, &fnum(nv));
                        }
                    }
                }
            }
        }
        self.revalida();
    }

    fn nrows(&self) -> usize {
        self.linhas().len()
    }

    // ---- desenho
    fn resumo(&self, i: usize, t: &mut Text<24>) {
        // i = nó (1 = entrada, ..., saída)
        let n = self.items_len();
        let b = &self.boards[self.b];
        if i == 1 {
            let _ = write!(t, "{} dB", arred(b.in_gain));
        } else if i == n + 2 {
            let _ = write!(t, "{} dB", arred(b.volume));
        } else {
            match &b.items[i - 2] {
                Item::Ramo => {}
                Item::St(Stage::Eq(e)) => {
                    let _ = write!(t, "{} {}", EQ_NOMES[eq_idx(e.kind)], arred(e.freq));
                }
                Item::St(Stage::Plugin(p)) => match p.args.first() {
                    Some((k, v)) if v.contains('/') || v.is_empty() => {
                        let _ = k;
                        t.push_str(v.rsplit('/').next().unwrap_or(""));
                    }
                    Some((k, v)) => {
                        let _ = write!(t, "{} {}", k, v);
                    }
                    None => {
                        if let Some((k, _, _, d)) = rigpkg::known(&p.id).and_then(|k| k.params.first()) {
                            let _ = write!(t, "{} {}", k, arred(*d));
                        }
                    }
                },
            }
        }
    }

    fn desenha(&mut self) {
        let Some(mut g) = self.g.take() else { return };
        let w = g.width as i32;
        let h = g.height as i32;
        g.clear(BG);
        g.text(24, 14, 3, "CADEIA LOPS", TXT, TRANSPARENT);
        let mut v = Text::<64>::new();
        let _ = write!(v, "{}", ulib::hud::VERSION);
        g.text(w - 8 * v.chars() as i32 - 20, 20, 1, v.as_str(), DIM, TRANSPARENT);

        // linha do pacote (nó 0)
        let sel0 = self.cur == 0;
        g.fill_rect(16, 60, w - 32, 32, if sel0 { 0x1B2A44 } else { CARD });
        g.rect(16, 60, w - 32, 32, if sel0 { ACC } else { LINE });
        let mut t = Text::<200>::new();
        let b = &self.base;
        let prazo_us = b.block as u64 * 1_000_000 / 48000;
        let _ = write!(t, "{} Hz  bloco {} ({} us)  entrada {}  dsp {}  threads {}  pacote \"{}\"", b.sample_rate, b.block, prazo_us, b.input, taxa_txt(b.taxa_dsp), b.threads, b.name);
        g.text(24, 68, 2, t.as_str(), TXT, TRANSPARENT);
        if self.sujo() {
            g.text(340, 14, 3, "[+]", WAC, TRANSPARENT);
        }

        // board atual
        let mut t = Text::<200>::new();
        let c = self.custo.get(self.b).copied().unwrap_or(0.0);
        let _ = write!(t, "board {}/{}: {}{}   custo {} us de {} us (por bloco de 64)", self.b + 1, self.boards.len(), self.boards[self.b].name, "", c as i32, rigpkg::COST_LIMIT_US as i32);
        g.text(24, 104, 2, t.as_str(), if c > rigpkg::COST_LIMIT_US { ERC } else { TXT }, TRANSPARENT);
        let bw = 360;
        g.fill_rect(24, 134, bw, 8, 0x0A0F1C);
        let pct = ((c / rigpkg::COST_LIMIT_US) * 100.0) as i32;
        g.fill_rect(25, 135, (bw - 2) * pct.clamp(0, 100) / 100, 6, if pct > 100 { ERC } else if pct > 70 { WAC } else { OKC });

        // a cadeia: ENTRADA -> itens -> SAÍDA
        let n = self.items_len();
        let total = n + 2;
        let (bw, bh, gap) = (156, 76, 30);
        let por_linha = (((w - 48) / (bw + gap)) as usize).max(1);
        let y0 = 156;
        let mut fim_y = y0;
        let mut ramo = 0;
        for k in 0..total {
            let no = k + 1; // nó 1 = entrada
            let (r, col) = (k / por_linha, k % por_linha);
            let x = 24 + col as i32 * (bw + gap);
            let y = y0 + r as i32 * (bh + 18);
            fim_y = y + bh;
            let sel = self.cur == no;
            let (titulo, cor): (Text<16>, u32) = if no == 1 {
                (Text::from_str("ENTRADA"), ACC)
            } else if no == n + 2 {
                (Text::from_str("SAIDA"), ACC)
            } else {
                match &self.boards[self.b].items[no - 2] {
                    Item::Ramo => {
                        ramo += 1;
                        let mut t = Text::<16>::new();
                        let _ = write!(t, "RAMO {}", ramo + 1);
                        (t, WAC)
                    }
                    Item::St(Stage::Eq(_)) => (Text::from_str("EQ"), OKC),
                    Item::St(Stage::Plugin(p)) => {
                        let c = match curto(&p.id) {
                            "nam" => 0xC07CFF,
                            "ir" => 0xFFA94A,
                            _ => 0x5CC8FF,
                        };
                        let mut t = Text::<16>::new();
                        for ch in curto(&p.id).chars().take(9) {
                            let _ = t.write_char(ch.to_ascii_uppercase());
                        }
                        (t, c)
                    }
                }
            };
            g.fill_rect(x, y, bw, bh, if sel { 0x1B2A44 } else { CARD });
            g.rect(x, y, bw, bh, cor);
            if sel {
                g.rect(x - 2, y - 2, bw + 4, bh + 4, 0xFFFFFF);
            }
            g.text(x + 8, y + 8, 2, titulo.as_str(), cor, TRANSPARENT);
            let mut s = Text::<24>::new();
            self.resumo(no, &mut s);
            let mut cut = Text::<10>::new();
            cut.push_str(s.as_str());
            g.text(x + 8, y + 40, 2, cut.as_str(), TXT, TRANSPARENT);
            if k + 1 < total && col + 1 < por_linha {
                let ax = x + bw + 4;
                g.line(ax, y + bh / 2, ax + gap - 10, y + bh / 2, DIM);
                g.line(ax + gap - 10, y + bh / 2, ax + gap - 16, y + bh / 2 - 4, DIM);
                g.line(ax + gap - 10, y + bh / 2, ax + gap - 16, y + bh / 2 + 4, DIM);
            }
        }

        // parâmetros do nó atual
        let py = fim_y + 22;
        let linhas = self.linhas();
        let mut t = Text::<80>::new();
        let nome_no: &str = if self.cur == 0 { "PACOTE" } else if self.cur == 1 { "ENTRADA" } else if self.cur == n + 2 { "SAIDA" } else { "ESTAGIO" };
        let _ = write!(t, "{} - parametros", nome_no);
        g.text(24, py, 2, t.as_str(), ACC, TRANSPARENT);
        let ini_y = py + 28;
        let vis = (((h - 240 - ini_y) / 26).max(1)) as usize;
        let first = if self.row >= vis { self.row + 1 - vis } else { 0 };
        for (i, (rot, val)) in linhas.iter().enumerate().skip(first).take(vis) {
            let y = ini_y + (i - first) as i32 * 26;
            let sel = i == self.row;
            if sel {
                g.fill_rect(20, y - 3, w - 40, 24, 0x23406B);
            }
            let mut r = Text::<24>::new();
            let _ = write!(r, "{:<16}", rot.as_str());
            g.text(28, y, 2, r.as_str(), if sel { 0xFFFFFF } else { DIM }, TRANSPARENT);
            let mut vv = Text::<96>::new();
            vv.push_str(val.as_str());
            g.text(28 + 16 * 17, y, 2, vv.as_str(), TXT, TRANSPARENT);
        }

        // erros e avisos (os do board atual e os do pacote)
        let mut iy = h - 232;
        let mut mostrados = 0;
        for (sev, bi, m) in self.issues.iter() {
            if bi.is_some() && *bi != Some(self.b) {
                continue;
            }
            if mostrados >= 3 {
                break;
            }
            let mut t = Text::<200>::new();
            let _ = write!(t, "{} {}", if *sev == Severity::Error { "ERRO" } else { "aviso" }, m);
            g.text(24, iy, 2, t.as_str(), if *sev == Severity::Error { ERC } else { WAC }, TRANSPARENT);
            iy += 24;
            mostrados += 1;
        }
        if mostrados == 0 {
            g.text(24, iy, 2, "cadeia valida pelo rigpkg: pode gravar (F12 ou s)", OKC, TRANSPARENT);
        }
        if self.modo == Modo::Cmd {
            let mut t = Text::<48>::new();
            let _ = write!(t, ":{}_", self.buf.as_str());
            g.text(24, h - 146, 2, t.as_str(), 0xFFFFFF, TRANSPARENT);
        } else if ulib::uptime_ms() < self.msg_ate {
            g.text(24, h - 146, 2, self.msg.as_str(), 0xFFE0A0, TRANSPARENT);
        }
        g.text(24, h - 124, 1, ":w :q :q! :wq :x :e :u :red | u desfaz  Ctrl+R refaz  ZZ ZQ | [ ] move  x apaga board  r nome | block=6 so na linha do rig", DIM, TRANSPARENT);
        // legenda das teclas do D6 (mesma ordem e mesmo desenho 5 x 3 do deck: tecla n = Fn)
        let leg = self.legenda();
        let cw = ((w - 48) / 5).min(300);
        let ly = h - 108;
        let sc: u32 = if cw >= 240 { 2 } else { 1 };
        for (i, txt) in leg.iter().enumerate() {
            let (r, c) = (i / 5, i % 5);
            let x = 24 + c as i32 * cw;
            let y = ly + r as i32 * 34;
            let on = !txt.is_empty();
            g.fill_rect(x, y, cw - 6, 30, if on { CARD } else { 0x0C1018 });
            g.rect(x, y, cw - 6, 30, if on { LINE } else { 0x1A2030 });
            let ty = y + if sc == 2 { 7 } else { 11 };
            g.text(x + 6, ty, sc, TECLAS[i], ACC, TRANSPARENT);
            g.text(x + 6 + (TECLAS[i].len() as i32 + 1) * 8 * sc as i32, ty, sc, txt, TXT, TRANSPARENT);
        }

        // seletor de plugin novo
        if self.modo == Modo::Escolhe {
            let qtd = self.lista_novos();
            let ph = qtd as i32 * 26 + 50;
            let pw = 420;
            let (px, pyy) = (w / 2 - pw / 2, h / 2 - ph / 2);
            g.fill_rect(px, pyy, pw, ph, 0x0D1424);
            g.rect(px, pyy, pw, ph, ACC);
            g.text(px + 16, pyy + 10, 2, "Acrescentar (Enter, Esc cancela)", ACC, TRANSPARENT);
            for i in 0..qtd {
                let y = pyy + 40 + i as i32 * 26;
                if i == self.pick {
                    g.fill_rect(px + 8, y - 3, pw - 16, 24, 0x23406B);
                }
                let nm = self.nome_novo(i);
                let mut t = Text::<40>::new();
                t.push_str(&nm);
                g.text(px + 20, y, 2, t.as_str(), TXT, TRANSPARENT);
            }
        }
        if let Modo::Texto(_) = self.modo {
            let (px, pyy, pw) = (w / 2 - 320, h / 2 - 40, 640);
            g.fill_rect(px, pyy, pw, 80, 0x0D1424);
            g.rect(px, pyy, pw, 80, ACC);
            g.text(px + 16, pyy + 10, 2, "Nome (Enter confirma, Esc cancela)", ACC, TRANSPARENT);
            let mut t = Text::<48>::new();
            let _ = write!(t, "{}_", self.buf.as_str());
            g.text(px + 16, pyy + 44, 2, t.as_str(), TXT, TRANSPARENT);
        }
        g.present();
        self.g = Some(g);
    }
}

fn taxa_txt(t: TaxaDsp) -> &'static str {
    match t {
        TaxaDsp::Legado => "legado",
        TaxaDsp::Fluxo => "fluxo",
        TaxaDsp::Baixa { qualidade: 0 } => "48000 q0",
        TaxaDsp::Baixa { qualidade: 1 } => "48000 q1",
        TaxaDsp::Baixa { .. } => "48000 q2",
    }
}

impl App for Cadeia {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn idle_ms(&self) -> u64 {
        20
    }
    fn text_input(&self) -> bool {
        true // o `q` não sai: como no vi, sai-se com :q (ou :wq, :q!); o Menu (S-F3) volta sem perguntar
    }
    fn wants_exit(&self) -> bool {
        self.error.is_some() || self.quit
    }
    fn on_start(&mut self) {
        match Gfx::open() {
            Ok(g) => self.g = Some(g),
            Err(e) => self.error = Some(e),
        }
        self.carrega();
        self.desenha();
    }
    fn on_press(&mut self, pos: usize) {
        // a tecla n do D6 = Fn do teclado: o mesmo caminho do teclado (setas, + -, Enter, Esc)
        self.ultimo = 0;
        let c = match pos {
            0 => b'a',
            1 => KEY_DEL,
            2 => KEY_LEFT,
            3 => KEY_RIGHT,
            4 => KEY_UP,
            5 => KEY_DOWN,
            6 => b'-',
            7 => b'+',
            8 => b',',
            9 => b'.',
            10 => b'b',
            11 => b's',
            12 => {
                if self.modo == Modo::Normal {
                    b'u'
                } else {
                    0x1B
                }
            }
            13 => b'\n',
            _ => return,
        };
        self.on_char(c);
    }
    fn on_char(&mut self, c: u8) {
        self.ultimo = 0;
        match self.modo {
            Modo::Texto(alvo) => {
                match c {
                    0x1B => self.modo = Modo::Normal,
                    b'\n' | b'\r' => {
                        let s = self.buf.as_str().trim().to_string();
                        if !s.is_empty() {
                            self.aplica(|me| {
                                if alvo == 1 {
                                    me.boards[me.b].name = s;
                                } else {
                                    me.base.name = s;
                                }
                            });
                            self.revalida();
                        }
                        self.modo = Modo::Normal;
                    }
                    0x08 | 0x7F => {
                        self.buf.pop();
                    }
                    32..=126 if c != b'"' && c != b'#' && self.buf.len() < MAX_NAME => {
                        let mut b = [0u8; 4];
                        self.buf.push_str((c as char).encode_utf8(&mut b));
                    }
                    _ => {}
                }
                return;
            }
            Modo::Escolhe => {
                let q = self.lista_novos();
                match c {
                    0x1B => self.modo = Modo::Normal,
                    KEY_UP => self.pick = (self.pick + q - 1) % q,
                    KEY_DOWN => self.pick = (self.pick + 1) % q,
                    b'\n' | b'\r' => {
                        self.modo = Modo::Normal;
                        let p = self.pick;
                        self.aplica(|me| me.acrescenta(p));
                    }
                    _ => {}
                }
                return;
            }
            Modo::Cmd => {
                match c {
                    0x1B => self.modo = Modo::Normal,
                    b'\n' | b'\r' => {
                        self.modo = Modo::Normal;
                        self.comando();
                    }
                    0x08 | 0x7F => {
                        if !self.buf.pop() {
                            self.modo = Modo::Normal;
                        }
                    }
                    32..=126 if self.buf.len() < 30 => {
                        let mut b = [0u8; 4];
                        self.buf.push_str((c as char).encode_utf8(&mut b));
                    }
                    _ => {}
                }
                return;
            }
            Modo::Normal => {}
        }
        if self.z_pend {
            self.z_pend = false;
            let cmd = match c {
                b'Z' => "wq",
                b'Q' => "q!",
                _ => return,
            };
            self.buf = Text::from_str(cmd);
            self.comando();
            return;
        }
        match c {
            b':' => {
                self.buf.clear();
                self.modo = Modo::Cmd;
            }
            b'u' => self.desfaz(),
            0x12 => self.refaz(),
            b'Z' => self.z_pend = true,
            KEY_LEFT => {
                self.cur = self.cur.saturating_sub(1);
                self.row = 0;
            }
            KEY_RIGHT => {
                self.cur = (self.cur + 1).min(self.nos() - 1);
                self.row = 0;
            }
            KEY_UP => self.row = self.row.saturating_sub(1),
            KEY_DOWN => self.row = (self.row + 1).min(self.nrows().saturating_sub(1)),
            b'+' | b'=' => self.aplica(|me| me.ajusta(1, false)),
            b'-' | b'_' => self.aplica(|me| me.ajusta(-1, false)),
            KEY_PGUP => self.aplica(|me| me.ajusta(1, true)),
            KEY_PGDN => self.aplica(|me| me.ajusta(-1, true)),
            b'a' | KEY_INS => {
                self.modo = Modo::Escolhe;
                self.pick = 0;
            }
            KEY_DEL | b'd' => self.aplica(|me| me.tira()),
            b'[' => self.aplica(|me| me.move_item(-1)),
            b']' => self.aplica(|me| me.move_item(1)),
            b',' | b'<' => self.troca_board(-1),
            b'.' | b'>' => self.troca_board(1),
            b'b' => self.aplica(|me| me.novo_board()),
            b'x' => self.aplica(|me| me.apaga_board()),
            b'r' | b'\n' | b'\r' => {
                if self.cur == 0 && (c != b'r') && self.row == 0 {
                    self.buf = Text::from_str(&self.base.name);
                    self.modo = Modo::Texto(2);
                } else if c == b'r' || (self.cur == 1) {
                    self.buf = Text::from_str(&self.boards[self.b].name);
                    self.modo = Modo::Texto(1);
                }
            }
            b's' => self.salva(),
            _ => {}
        }
    }
    fn on_tick(&mut self) -> bool {
        let now = ulib::uptime_ms();
        if now.saturating_sub(self.ultimo) >= 500 || self.ultimo == 0 {
            self.ultimo = now.max(1);
            self.desenha();
            return true;
        }
        false
    }
    fn on_exit(&mut self) {
        self.g = None;
    }
}

fn main() {
    app::run(&mut Cadeia {
        g: None,
        error: None,
        base: Package::default(),
        boards: Vec::new(),
        dir: String::new(),
        modelos: Vec::new(),
        irs: Vec::new(),
        b: 0,
        cur: 1,
        row: 0,
        modo: Modo::Normal,
        pick: 0,
        buf: Text::new(),
        msg: Text::new(),
        msg_ate: 0,
        ver: 0,
        salvo_ver: 0,
        prox: 1,
        undo: Vec::new(),
        redo: Vec::new(),
        quit: false,
        z_pend: false,
        nao_entendi: 0,
        issues: Vec::new(),
        custo: Vec::new(),
        ultimo: 0,
    });
}
