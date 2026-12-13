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
    St(Stage, bool), // (estagio, desligado no rascunho: fica fora do rig.txt ao gravar)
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
            items.push(Item::St(s.clone(), false));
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
                Item::St(s, off) => {
                    if !*off {
                        o.stages.push(s.clone());
                    }
                }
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

/// Pictograma de uma tecla: forma base + símbolo (o mesmo desenho dos ícones do D6, scripts/make-cadeia-icons.py).
#[derive(Clone, Copy, PartialEq)]
enum Base {
    Nada,
    Quadrado, // plugin
    Cartao,   // board
    Controle, // valor
    Barras,   // cadeia paralela
    Disco,    // gravar
    Pagina,
    Liga,    // plugin LIGADO: moldura verde, LED aceso, chave à direita
    Desliga, // plugin DESLIGADO: cinza, LED apagado, chave à esquerda
}
#[derive(Clone, Copy, PartialEq)]
enum Sym {
    Nada,
    Mais,
    Menos,
    Esq,
    Dir,
    Cima,
    Baixo,
    Visto,
    Desfaz,
    Refaz,
}
/// Uma tecla do D6 e da legenda: duas linhas de texto em palavras completas, pictograma e cor do grupo.
#[derive(Clone, Copy)]
struct Tecla {
    l1: &'static str,
    l2: &'static str,
    base: Base,
    sym: Sym,
    cor: u32,
}
const fn t(l1: &'static str, l2: &'static str, base: Base, sym: Sym, cor: u32) -> Tecla {
    Tecla { l1, l2, base, sym, cor }
}
const NAV: u32 = 0x4AA3FF;
const PARAM: u32 = 0xB49CFF;
const EDIT: u32 = 0x46C97A;
const TIRA: u32 = 0xFF6B6B;
const VALOR: u32 = 0xFFA94A;
const BOARD: u32 = 0x3CC8D8;
const CADEIA: u32 = 0xF0D040;
const ARQ: u32 = 0x6EE07A;
const NEUTRO: u32 = 0xC0C6D4;
const VAZIA: Tecla = t("", "", Base::Nada, Sym::Nada, 0x2A3346);
/// Cruz central do deck 5 x 3 (teclas 1-5 / 6-10 / 11-15): tecla 3 = acima, 7 = esquerda, 8 = centro (Gravar), 9 = direita, 13 = abaixo.
/// A tecla n do D6 = Fn do teclado (S-F1 = 13, S-F2 = 14, S-F3 = 15 = Menu).
/// Página 1 (editar). Princípio: a posição espelha a função. Eixo horizontal = ao longo da cadeia (plugin anterior/seguinte
/// no centro, board anterior/seguinte nas pontas); eixo vertical = através (parâmetro acima/abaixo); centro = liga/desliga do
/// plugin selecionado; cantos = ações raras ou perigosas (tirar plugin).
const PAG1: [Tecla; 15] = [
    t("Plugin", "novo", Base::Quadrado, Sym::Mais, EDIT),
    t("Diminuir", "valor", Base::Controle, Sym::Menos, VALOR),
    t("Parâmetro", "acima", Base::Nada, Sym::Cima, PARAM),
    t("Aumentar", "valor", Base::Controle, Sym::Mais, VALOR),
    t("Tirar", "plugin", Base::Quadrado, Sym::Menos, TIRA),
    t("Board", "anterior", Base::Cartao, Sym::Esq, BOARD),
    t("Plugin", "anterior", Base::Nada, Sym::Esq, NAV),
    t("Ligar ou", "desligar", Base::Liga, Sym::Nada, EDIT), // centro: a legenda mostra o plugin selecionado
    t("Plugin", "seguinte", Base::Nada, Sym::Dir, NAV),
    t("Board", "seguinte", Base::Cartao, Sym::Dir, BOARD),
    t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO),
    t("Desfazer", "", Base::Nada, Sym::Desfaz, NEUTRO),
    t("Parâmetro", "abaixo", Base::Nada, Sym::Baixo, PARAM),
    t("Gravar", "", Base::Disco, Sym::Nada, ARQ),
    t("Menu", "", Base::Nada, Sym::Nada, NEUTRO),
];
/// Página 2 (cadeias paralelas = ramos): a cruz muda de significado (3/13 = cadeia anterior/seguinte) mas fica no lugar.
const PAG2: [Tecla; 15] = [
    t("Refazer", "", Base::Nada, Sym::Refaz, NEUTRO),
    t("Plugin para", "cadeia acima", Base::Quadrado, Sym::Cima, EDIT),
    t("Cadeia", "anterior", Base::Barras, Sym::Cima, CADEIA),
    t("Plugin para", "cadeia abaixo", Base::Quadrado, Sym::Baixo, EDIT),
    t("Tirar cadeia", "paralela", Base::Barras, Sym::Menos, TIRA),
    t("Board", "anterior", Base::Cartao, Sym::Esq, BOARD),
    t("Mover plugin", "para trás", Base::Quadrado, Sym::Esq, EDIT),
    t("Nova cadeia", "paralela", Base::Barras, Sym::Mais, CADEIA),
    t("Mover plugin", "para frente", Base::Quadrado, Sym::Dir, EDIT),
    t("Board", "seguinte", Base::Cartao, Sym::Dir, BOARD),
    t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO),
    t("Desfazer", "", Base::Nada, Sym::Desfaz, NEUTRO),
    t("Cadeia", "seguinte", Base::Barras, Sym::Baixo, CADEIA),
    t("Gravar", "", Base::Disco, Sym::Nada, ARQ),
    t("Menu", "", Base::Nada, Sym::Nada, NEUTRO),
];
/// Página 4 (boards).
const PAG4: [Tecla; 15] = [
    t("Refazer", "", Base::Nada, Sym::Refaz, NEUTRO),
    VAZIA,
    VAZIA,
    VAZIA,
    t("Tirar", "board", Base::Cartao, Sym::Menos, TIRA),
    t("Board", "anterior", Base::Cartao, Sym::Esq, BOARD),
    VAZIA,
    t("Novo", "board", Base::Cartao, Sym::Mais, BOARD),
    VAZIA,
    t("Board", "seguinte", Base::Cartao, Sym::Dir, BOARD),
    t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO),
    t("Desfazer", "", Base::Nada, Sym::Desfaz, NEUTRO),
    VAZIA,
    t("Gravar", "", Base::Disco, Sym::Nada, ARQ),
    t("Menu", "", Base::Nada, Sym::Nada, NEUTRO),
];
/// Ícones do D6 (scripts/make-cadeia-icons.py): página 1 = k0..k13, página 2 = q0..q13.
const ICONS_P1: [(usize, &[u8]); 13] = [
    (0, ulib::icon!("cadeia/k0")),
    (1, ulib::icon!("cadeia/k1")),
    (2, ulib::icon!("cadeia/k2")),
    (3, ulib::icon!("cadeia/k3")),
    (4, ulib::icon!("cadeia/k4")),
    (5, ulib::icon!("cadeia/k5")),
    (6, ulib::icon!("cadeia/k6")),
    (8, ulib::icon!("cadeia/k8")),
    (9, ulib::icon!("cadeia/k9")),
    (10, ulib::icon!("cadeia/k10")),
    (11, ulib::icon!("cadeia/k11")),
    (12, ulib::icon!("cadeia/k12")),
    (13, ulib::icon!("cadeia/k13")),
];
/// Nome (rótulo) de cada plugin na página de liga/desliga e o índice dos ícones g{i}a (ligado) / g{i}b (desligado).
const PLUG_NOMES: [&str; 14] = ["NAM", "IR", "Gate", "Gain", "EQ", "Octave", "Delay", "Tuner", "Resamp", "Metronome", "Meter", "Mute", "EQ interno", "Plugin"];
fn plug_idx(st: &Stage) -> usize {
    match st {
        Stage::Eq(_) => 12,
        Stage::Plugin(p) => match curto(&p.id) {
            "nam" => 0,
            "ir" => 1,
            "gate" => 2,
            "gain" => 3,
            "eq" => 4,
            "octave" => 5,
            "delay" => 6,
            "tuner" => 7,
            "resamp" => 8,
            "metronome" => 9,
            "meter" => 10,
            "mute" => 11,
            _ => 13,
        },
    }
}
const ICONS_G: [[&[u8]; 2]; 14] = [
    [ulib::icon!("cadeia/g0a"), ulib::icon!("cadeia/g0b")],
    [ulib::icon!("cadeia/g1a"), ulib::icon!("cadeia/g1b")],
    [ulib::icon!("cadeia/g2a"), ulib::icon!("cadeia/g2b")],
    [ulib::icon!("cadeia/g3a"), ulib::icon!("cadeia/g3b")],
    [ulib::icon!("cadeia/g4a"), ulib::icon!("cadeia/g4b")],
    [ulib::icon!("cadeia/g5a"), ulib::icon!("cadeia/g5b")],
    [ulib::icon!("cadeia/g6a"), ulib::icon!("cadeia/g6b")],
    [ulib::icon!("cadeia/g7a"), ulib::icon!("cadeia/g7b")],
    [ulib::icon!("cadeia/g8a"), ulib::icon!("cadeia/g8b")],
    [ulib::icon!("cadeia/g9a"), ulib::icon!("cadeia/g9b")],
    [ulib::icon!("cadeia/g10a"), ulib::icon!("cadeia/g10b")],
    [ulib::icon!("cadeia/g11a"), ulib::icon!("cadeia/g11b")],
    [ulib::icon!("cadeia/g12a"), ulib::icon!("cadeia/g12b")],
    [ulib::icon!("cadeia/g13a"), ulib::icon!("cadeia/g13b")],
];
const ICON_VOLTA: &[u8] = ulib::icon!("cadeia/v0");
const ICON_MAIS: &[u8] = ulib::icon!("cadeia/v1");
const ICONS_P2: [(usize, &[u8]); 14] = [
    (0, ulib::icon!("cadeia/q0")),
    (1, ulib::icon!("cadeia/q1")),
    (2, ulib::icon!("cadeia/q2")),
    (3, ulib::icon!("cadeia/q3")),
    (4, ulib::icon!("cadeia/q4")),
    (5, ulib::icon!("cadeia/q5")),
    (6, ulib::icon!("cadeia/q6")),
    (7, ulib::icon!("cadeia/q7")),
    (8, ulib::icon!("cadeia/q8")),
    (9, ulib::icon!("cadeia/q9")),
    (10, ulib::icon!("cadeia/q10")),
    (11, ulib::icon!("cadeia/q11")),
    (12, ulib::icon!("cadeia/q12")),
    (13, ulib::icon!("cadeia/q13")),
];
const ICONS_P4: [(usize, &[u8]); 8] = [
    (0, ulib::icon!("cadeia/r0")),
    (4, ulib::icon!("cadeia/r4")),
    (5, ulib::icon!("cadeia/r5")),
    (7, ulib::icon!("cadeia/r7")),
    (9, ulib::icon!("cadeia/r9")),
    (10, ulib::icon!("cadeia/r10")),
    (11, ulib::icon!("cadeia/r11")),
    (13, ulib::icon!("cadeia/r13")),
];
const ICON_SEM_PLUGIN: &[u8] = ulib::icon!("cadeia/v2");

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
    pagina: u8, // teclas do D6: 1 = editar, 2 = cadeias paralelas e boards, 3 = liga/desliga os plugins
    grupo: usize, // página 3: grupo de 12 plugins
    icons3: Vec<(usize, &'static [u8])>,
    centro: i32, // ícone da tecla do centro (página 1): -1 = sem plugin, senão índice*2 + desligado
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
        let antes = self.assina();
        f(self);
        if self.assina() != antes {
            self.registra(s);
        }
    }
    /// Texto do rig.txt + quais plugins estão desligados (para saber se a edição mudou o rascunho).
    fn assina(&self) -> String {
        let mut t = self.pkg().to_text();
        for b in &self.boards {
            for it in &b.items {
                t.push(if matches!(it, Item::St(_, true)) { '0' } else { '1' });
            }
        }
        t
    }
    fn n_off(&self) -> usize {
        self.boards.iter().map(|b| b.items.iter().filter(|x| matches!(x, Item::St(_, true))).count()).sum()
    }
    /// Plugins da cadeia selecionada, na ordem (índices em `items`).
    fn plugins_da_cadeia(&self) -> Vec<usize> {
        let (a, b) = self.cadeias()[self.cadeia_do_no(self.cur)];
        (a..b).collect()
    }
    /// Liga/desliga o n-ésimo plugin (0 = o 1º) da cadeia selecionada; desligado fica só no rascunho.
    fn liga_desliga(&mut self, n: usize, forca: Option<bool>) {
        let v = self.plugins_da_cadeia();
        if n >= v.len() {
            self.avisa("Não há esse plugin na cadeia selecionada");
            return;
        }
        let i = v[n];
        let mut estado = false;
        if let Item::St(_, off) = &mut self.boards[self.b].items[i] {
            *off = forca.map(|f| !f).unwrap_or(!*off);
            estado = *off;
        }
        self.cur = i + 2;
        self.row = 0;
        self.revalida();
        let m = format!("Plugin {} da cadeia: {}", n + 1, if estado { "DESLIGADO (fica fora do rig.txt ao gravar)" } else { "LIGADO" });
        self.avisa(&m);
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
                let m = format!("Desfeito (restam {} para desfazer)", self.undo.len());
                self.avisa(&m);
            }
            None => self.avisa("Não há nada para desfazer"),
        }
    }
    fn refaz(&mut self) {
        match self.redo.pop() {
            Some(s) => {
                let atual = self.snapshot();
                self.undo.push(atual);
                self.restaura(s);
                let m = format!("Refeito (restam {} para refazer)", self.redo.len());
                self.avisa(&m);
            }
            None => self.avisa("Não há nada para refazer"),
        }
    }
    /// A linha de comando estilo vi (`:w`, `:q`, `:q!`, `:wq`, `:x`, `:e`, `:e!`, `:u`, `:red`).
    fn comando(&mut self) {
        let c = self.buf.as_str().trim().to_string();
        if let Some((cmd, n)) = c.split_once(' ') {
            if let (true, Ok(n)) = (cmd == "liga" || cmd == "desliga", n.trim().parse::<usize>()) {
                if n >= 1 {
                    self.aplica(|me| me.liga_desliga(n - 1, Some(cmd == "liga")));
                    return;
                }
            }
        }
        match c.as_str() {
            "" => {}
            "w" => self.salva(),
            "q" => {
                if self.sujo() {
                    self.avisa("Alterações não gravadas: use :q! para sair sem gravar ou :wq para gravar e sair");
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
                    self.avisa("Alterações não gravadas: use :e! para descartar e recarregar");
                } else {
                    self.carrega();
                }
            }
            "e!" => self.carrega(),
            "u" | "undo" => self.desfaz(),
            "red" | "redo" => self.refaz(),
            "nova" | "cadeia+" => {
                self.aplica(|me| me.nova_cadeia());
                self.modo = Modo::Escolhe;
                self.pick = 0;
            }
            "tira" | "cadeia-" => self.aplica(|me| me.tira_cadeia()),
            _ => {
                let m = format!("Comando desconhecido: :{c}");
                self.avisa(&m);
            }
        }
    }
    fn legenda(&self) -> [Tecla; 15] {
        match self.modo {
            Modo::Normal => {
                if self.pagina == 3 {
                    let mut l = [VAZIA; 15];
                    let v = self.plugins_da_cadeia();
                    for i in 0..12 {
                        if let Some(&ix) = v.get(self.grupo * 12 + i) {
                            if let Item::St(st, off) = &self.boards[self.b].items[ix] {
                                let nome = PLUG_NOMES[plug_idx(st)];
                                l[i] = if *off {
                                    t(nome, "DESLIGADO", Base::Desliga, Sym::Nada, 0x606878)
                                } else {
                                    t(nome, "LIGADO", Base::Liga, Sym::Nada, EDIT)
                                };
                            }
                        }
                    }
                    l[12] = t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO);
                    l[13] = t("Mais", "plugins", Base::Pagina, Sym::Nada, NEUTRO);
                    l[14] = PAG1[14];
                    l
                } else if self.pagina == 2 {
                    PAG2
                } else if self.pagina == 4 {
                    PAG4
                } else {
                    let mut l = PAG1;
                    l[7] = match self.plugin_selecionado() {
                        Some((nome, off)) => {
                            if off {
                                t(nome, "DESLIGADO", Base::Desliga, Sym::Nada, 0x606878)
                            } else {
                                t(nome, "LIGADO", Base::Liga, Sym::Nada, EDIT)
                            }
                        }
                        None => t("Selecione", "um plugin", Base::Desliga, Sym::Nada, 0x606878),
                    };
                    l
                }
            }
            Modo::Escolhe => {
                let mut l = [VAZIA; 15];
                l[2] = t("Item", "acima", Base::Nada, Sym::Cima, PARAM);
                l[6] = t("Voltar", "", Base::Nada, Sym::Esq, NEUTRO);
                l[10] = t("Voltar", "", Base::Nada, Sym::Esq, NEUTRO);
                l[7] = t("Escolher", "", Base::Nada, Sym::Visto, NEUTRO);
                l[8] = t("Escolher", "", Base::Nada, Sym::Dir, NEUTRO);
                l[12] = t("Item", "abaixo", Base::Nada, Sym::Baixo, PARAM);
                l[13] = t("OK", "", Base::Nada, Sym::Visto, NEUTRO);
                l[14] = PAG1[14];
                l
            }
            Modo::Texto(_) | Modo::Cmd => {
                let mut l = [VAZIA; 15];
                l[6] = t("Cancelar", "", Base::Nada, Sym::Esq, NEUTRO);
                l[10] = t("Cancelar", "", Base::Nada, Sym::Esq, NEUTRO);
                l[8] = t("OK", "", Base::Nada, Sym::Dir, NEUTRO);
                l[13] = t("OK", "", Base::Nada, Sym::Visto, NEUTRO);
                l[14] = PAG1[14];
                l
            }
        }
    }
    /// (nome, desligado) do plugin selecionado, se o cursor está num plugin.
    fn plugin_selecionado(&self) -> Option<(&'static str, bool)> {
        let n = self.items_len();
        if self.cur >= 2 && self.cur < n + 2 {
            if let Item::St(st, off) = &self.boards[self.b].items[self.cur - 2] {
                return Some((PLUG_NOMES[plug_idx(st)], *off));
            }
        }
        None
    }
    fn centro_atual(&self) -> i32 {
        match self.cur {
            c if c >= 2 && c < self.items_len() + 2 => match &self.boards[self.b].items[c - 2] {
                Item::St(st, off) => (plug_idx(st) * 2 + *off as usize) as i32,
                _ => -1,
            },
            _ => -1,
        }
    }
    fn monta_icones(&mut self) {
        self.icons3.clear();
        match self.pagina {
            3 => {
                let v = self.plugins_da_cadeia();
                for i in 0..12 {
                    if let Some(&ix) = v.get(self.grupo * 12 + i) {
                        if let Item::St(st, off) = &self.boards[self.b].items[ix] {
                            self.icons3.push((i, ICONS_G[plug_idx(st)][*off as usize]));
                        }
                    }
                }
                self.icons3.push((12, ICON_VOLTA));
                self.icons3.push((13, ICON_MAIS));
            }
            2 => self.icons3.extend_from_slice(&ICONS_P2),
            4 => self.icons3.extend_from_slice(&ICONS_P4),
            _ => {
                self.icons3.extend_from_slice(&ICONS_P1);
                self.centro = self.centro_atual();
                let ic = if self.centro < 0 { ICON_SEM_PLUGIN } else { ICONS_G[(self.centro / 2) as usize][(self.centro % 2) as usize] };
                self.icons3.push((7, ic));
            }
        }
    }
    fn envia_icones(&mut self) {
        self.monta_icones();
        ulib::deck_clear();
        for &(p, j) in self.icons() {
            ulib::deck_image(p, j);
        }
        ulib::deck_image(14, app::ICON_MENU);
        ulib::deck_commit();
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
        if self.pagina == 3 {
            self.envia_icones();
        }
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
            self.avisa(&format!("Não gravei: {erros} erro(s), veja a lista de erros"));
            return;
        }
        let texto = self.pkg().to_text();
        if texto.len() > 60 * 1024 {
            self.avisa("Não gravei: o rig.txt passaria de 60 KiB");
            return;
        }
        let _ = ulib::fs::mkdir(&self.dir);
        let path = format!("{}/rig.txt", self.dir);
        if ulib::fs::write(&path, texto.as_bytes()) {
            self.salvo_ver = self.ver;
            let off = self.n_off();
            if off > 0 {
                self.avisa(&format!("Gravado em {path} ({} bytes); {off} plugin(ns) desligado(s) ficaram de fora", texto.len()));
            } else {
                self.avisa(&format!("Gravado em {path} ({} bytes)", texto.len()));
            }
        } else {
            self.avisa(&format!("ERRO ao gravar {path}"));
        }
    }

    // ---- acrescentar / tirar / mover
    fn lista_novos(&self) -> usize {
        KNOWN.len() + 1 // plugins LOPS + EQ interno (a cadeia paralela tem teclas próprias)
    }
    fn nome_novo(&self, i: usize) -> String {
        if i < KNOWN.len() {
            curto(KNOWN[i].id).to_string()
        } else if i == KNOWN.len() {
            "EQ (estágio interno do rig)".to_string()
        } else {
            String::new()
        }
    }
    fn acrescenta(&mut self, i: usize) {
        let it = if i < KNOWN.len() {
            let k = &KNOWN[i];
            let mut p = PluginStage::new(k.id);
            for (nome, _) in k.assets {
                p.args.push((nome.to_string(), String::new()));
            }
            Item::St(Stage::Plugin(p), false)
        } else {
            Item::St(Stage::Eq(EqBand { kind: EqKind::Peak, freq: 1000.0, gain_db: 0.0, q: 0.707 }), false)
        };
        let pos = if self.cur >= 2 { (self.cur - 1).min(self.items_len()) } else { 0 };
        self.boards[self.b].items.insert(pos, it);
        self.cur = pos + 2;
        self.row = 0;
        self.revalida();
    }
    fn tira(&mut self) {
        let n = self.items_len();
        if self.cur >= 2 && self.cur < 2 + n && matches!(self.boards[self.b].items[self.cur - 2], Item::Ramo) {
            self.tira_cadeia();
            return;
        }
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
    /// (início, fim exclusivo) de cada cadeia em `items`: a 1ª é a do começo do board; cada `ramo` abre outra (em paralelo).
    fn cadeias(&self) -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        let mut ini = 0;
        for (i, x) in self.boards[self.b].items.iter().enumerate() {
            if matches!(x, Item::Ramo) {
                v.push((ini, i));
                ini = i + 1;
            }
        }
        v.push((ini, self.items_len()));
        v
    }
    fn cadeia_do_no(&self, no: usize) -> usize {
        let c = self.cadeias();
        if no <= 1 {
            return 0;
        }
        if no >= self.items_len() + 2 {
            return c.len() - 1;
        }
        let i = no - 2;
        for (k, &(a, b)) in c.iter().enumerate() {
            let marca = if k == 0 { 0 } else { a - 1 };
            if i >= marca && i < b {
                return k;
            }
        }
        c.len() - 1
    }
    /// Primeiro nó da cadeia `k` (o 1º plugin; se vazia, a entrada ou o marcador dela).
    fn no_da_cadeia(&self, k: usize) -> usize {
        let (a, b) = self.cadeias()[k];
        if a < b {
            a + 2
        } else if k == 0 {
            1
        } else {
            a + 1
        }
    }
    fn nova_cadeia(&mut self) {
        if self.cadeias().len() >= rigpkg::MAX_STAGES {
            self.avisa("Limite de cadeias paralelas atingido (cada cadeia precisa de um estágio; máximo 64 por board)");
            return;
        }
        self.boards[self.b].items.push(Item::Ramo);
        self.cur = self.items_len() + 1;
        self.row = 0;
        self.revalida();
    }
    fn tira_cadeia(&mut self) {
        let c = self.cadeias();
        if c.len() < 2 {
            self.avisa("Só há uma cadeia: não há cadeia paralela para tirar");
            return;
        }
        let k = self.cadeia_do_no(self.cur);
        let (a, b) = c[k];
        if k == 0 {
            self.boards[self.b].items.drain(0..=b); // a cadeia 1 e o marcador da seguinte, que passa a ser a 1ª
        } else {
            self.boards[self.b].items.drain(a - 1..b);
        }
        let k2 = k.min(self.cadeias().len() - 1);
        self.cur = self.no_da_cadeia(k2);
        self.row = 0;
        self.revalida();
    }
    fn vai_cadeia(&mut self, d: i32) {
        let c = self.cadeias();
        let k = self.cadeia_do_no(self.cur) as i32 + d;
        if k < 0 || k as usize >= c.len() {
            self.avisa(if d < 0 { "Já é a primeira cadeia" } else { "Já é a última cadeia" });
            return;
        }
        self.cur = self.no_da_cadeia(k as usize);
        self.row = 0;
    }
    /// Leva o plugin selecionado ao fim da cadeia de cima (d = -1) ou de baixo (d = +1).
    fn leva_plugin(&mut self, d: i32) {
        let n = self.items_len();
        if self.cur < 2 || self.cur >= 2 + n || matches!(self.boards[self.b].items[self.cur - 2], Item::Ramo) {
            self.avisa("Selecione um plugin para levá-lo a outra cadeia");
            return;
        }
        let k = self.cadeia_do_no(self.cur) as i32 + d;
        if k < 0 || k as usize >= self.cadeias().len() {
            self.avisa(if d < 0 { "Não há cadeia acima" } else { "Não há cadeia abaixo: crie uma (Nova cadeia paralela)" });
            return;
        }
        let it = self.boards[self.b].items.remove(self.cur - 2);
        let fim = self.cadeias()[k as usize].1;
        self.boards[self.b].items.insert(fim, it);
        self.cur = fim + 2;
        self.row = 0;
        self.revalida();
    }
    /// Plugin anterior/seguinte; o marcador de uma cadeia que já tem plugins é pulado.
    fn passo_no(&mut self, d: i32) {
        let n = self.nos() as i32;
        let mut c = self.cur as i32;
        loop {
            c += d;
            if c < 0 || c >= n {
                return;
            }
            let cu = c as usize;
            if cu >= 2 && cu < self.nos() - 1 && matches!(self.boards[self.b].items[cu - 2], Item::Ramo) {
                let it = &self.boards[self.b].items;
                if cu - 1 < it.len() && !matches!(it[cu - 1], Item::Ramo) {
                    continue;
                }
            }
            self.cur = cu;
            self.row = 0;
            return;
        }
    }
    fn novo_board(&mut self) {
        if self.boards.len() >= rigpkg::MAX_BOARDS {
            self.avisa("Limite de boards atingido");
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
            self.avisa("O pacote precisa de pelo menos um board");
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
                Item::Ramo => v.push(("ramo".into(), "cadeia paralela (ramo): mesma entrada, saidas somadas e divididas por K".into())),
                Item::St(Stage::Eq(e), _) => {
                    v.push(("tipo".into(), EQ_NOMES[eq_idx(e.kind)].into()));
                    v.push(("freq (Hz)".into(), fnum(e.freq)));
                    v.push(("ganho (dB)".into(), fnum(e.gain_db)));
                    v.push(("q".into(), fnum(e.q)));
                }
                Item::St(Stage::Plugin(p), _) => {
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
                Item::St(Stage::Eq(e), _) => match row {
                    0 => e.kind = EQ_KINDS[(eq_idx(e.kind) as i32 + dir).rem_euclid(5) as usize],
                    1 => e.freq = clamp(arred(e.freq + d * passo("freq", 10.0, 20000.0, e.freq) * mult), 10.0, 20000.0),
                    2 => e.gain_db = clamp(arred(e.gain_db + d * 0.5 * mult), -24.0, 24.0),
                    3 => e.q = clamp(arred(e.q + d * 0.1 * mult), 0.1, 20.0),
                    _ => {}
                },
                Item::St(Stage::Plugin(p), _) => {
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
                Item::St(Stage::Eq(e), _) => {
                    let _ = write!(t, "{} {}", EQ_NOMES[eq_idx(e.kind)], arred(e.freq));
                }
                Item::St(Stage::Plugin(p), _) => match p.args.first() {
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

        // as cadeias, uma abaixo da outra: [ENTRADA | CADEIA k] -> plugins -> [SAÍDA]
        let n = self.items_len();
        let cads = self.cadeias();
        let ncad = cads.len();
        let kcur = self.cadeia_do_no(self.cur);
        let (bw, gap) = (170, 22);
        let rh: i32 = if ncad <= 2 { 84 } else { 60 };
        let bh = rh - 12;
        let y0 = 168;
        let cap = (((w - 48 + gap) / (bw + gap)) as usize).max(3);
        let mut fim_y = y0;
        // cabeçalho da seleção: cadeia k de N, plugin i de M, estágios do board
        {
            let (a, bf) = cads[kcur];
            let mut t = Text::<120>::new();
            let _ = write!(t, "Cadeia {} de {}", kcur + 1, ncad);
            if self.cur >= 2 && self.cur < n + 2 {
                let i = self.cur - 2;
                if i >= a && i < bf {
                    let _ = write!(t, ",  plugin {} de {}", i - a + 1, bf - a);
                }
            }
            let est = self.boards[self.b].items.iter().filter(|x| !matches!(x, Item::Ramo)).count();
            let _ = write!(t, ",  estagios {}/{}", est, rigpkg::MAX_STAGES);
            g.text(420, 126, 2, t.as_str(), 0xFFFFFF, TRANSPARENT);
        }
        for (k, &(a, bfim)) in cads.iter().enumerate() {
            let y = y0 + k as i32 * rh;
            fim_y = y + bh;
            let mut slots: Vec<usize> = Vec::new();
            slots.push(if k == 0 { 1 } else { a + 1 });
            for i in a..bfim {
                slots.push(i + 2);
            }
            slots.push(n + 2);
            let mut ini = 0usize;
            if slots.len() > cap && k == kcur {
                if let Some(p) = slots.iter().position(|&x| x == self.cur) {
                    ini = (p + 1).saturating_sub(cap).min(slots.len() - cap);
                }
            }
            let fim = (ini + cap).min(slots.len());
            for (j, &no) in slots[ini..fim].iter().enumerate() {
                let x = 24 + j as i32 * (bw + gap);
                let eh_saida = no == n + 2;
                let sel = self.cur == no && (!eh_saida || k == ncad - 1);
                let off = !eh_saida && no >= 2 && matches!(self.boards[self.b].items[no - 2], Item::St(_, true));
                let (titulo, cor): (Text<16>, u32) = if no == 1 {
                    (Text::from_str("ENTRADA"), ACC)
                } else if eh_saida {
                    (Text::from_str("SAÍDA"), ACC)
                } else {
                    match &self.boards[self.b].items[no - 2] {
                        Item::Ramo => {
                            let mut t = Text::<16>::new();
                            let _ = write!(t, "CADEIA {}", k + 1);
                            (t, WAC)
                        }
                        Item::St(Stage::Eq(_), _) => (Text::from_str("EQ"), OKC),
                        Item::St(Stage::Plugin(p), _) => {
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
                if sel {
                    // seleção: fundo forte, borda grossa branca + amarela, texto em negrito e uma seta acima (não depende só da cor)
                    for e in 0..4 {
                        g.rect(x - 4 + e, y - 4 + e, bw + 8 - 2 * e, bh + 8 - 2 * e, if e < 2 { 0xFFFFFF } else { 0xFFD54A });
                    }
                    g.fill_rect(x, y, bw, bh, 0x2F66C8);
                    for e in 0..9 {
                        g.line(x + bw / 2 - 8 + e, y - 12 + e, x + bw / 2 + 8 - e, y - 12 + e, 0xFFD54A);
                    }
                    g.text(x + 8, y + 6, 2, titulo.as_str(), 0xFFFFFF, TRANSPARENT);
                    g.text(x + 9, y + 6, 2, titulo.as_str(), 0xFFFFFF, TRANSPARENT);
                } else {
                    g.fill_rect(x, y, bw, bh, 0x0F131C);
                    g.rect(x, y, bw, bh, 0x39425A);
                    g.text(x + 8, y + 6, 2, titulo.as_str(), cor, TRANSPARENT);
                }
                let mut s = Text::<24>::new();
                if off {
                    s.push_str("DESLIGADO");
                    g.line(x, y + bh, x + bw, y, 0xFF5D5D);
                    g.line(x, y + bh - 1, x + bw, y - 1, 0xFF5D5D);
                } else if eh_saida && k + 1 < ncad {
                    s.push_str("soma");
                } else {
                    self.resumo(no, &mut s);
                }
                if !eh_saida && no >= 2 && matches!(self.boards[self.b].items[no - 2], Item::St(..)) {
                    led(&mut g, x + bw - 12, y + 12, 5, !off);
                    chave(&mut g, x + bw - 38, y + bh - 18, 30, 14, !off);
                    if !off && !sel {
                        g.rect(x, y, bw, bh, 0x2FB863);
                        g.rect(x + 1, y + 1, bw - 2, bh - 2, 0x2FB863);
                    }
                }
                let mut cut = Text::<10>::new();
                cut.push_str(s.as_str());
                if off {
                    g.fill_rect(x + 4, y + bh - 30, bw - 8, 26, 0x2A1214);
                }
                let (vs, vy) = if bh >= 70 { (2, y + bh - 28) } else { (1, y + bh - 16) };
                g.text(x + 8, vy, vs, cut.as_str(), if sel { 0xFFFFFF } else { DIM }, TRANSPARENT);
                if j + 1 < fim - ini {
                    let ax = x + bw + 2;
                    g.line(ax, y + bh / 2, ax + gap - 8, y + bh / 2, DIM);
                    g.line(ax + gap - 8, y + bh / 2, ax + gap - 14, y + bh / 2 - 4, DIM);
                    g.line(ax + gap - 8, y + bh / 2, ax + gap - 14, y + bh / 2 + 4, DIM);
                }
            }
            if ini > 0 {
                g.text(2, y + bh / 2 - 8, 2, "<", WAC, TRANSPARENT);
            }
            if fim < slots.len() {
                g.text(w - 16, y + bh / 2 - 8, 2, ">", WAC, TRANSPARENT);
            }
        }

        // parâmetros do nó atual
        let py = fim_y + 22;
        let linhas = self.linhas();
        let mut t = Text::<80>::new();
        let nome_no: String = if self.cur == 0 {
            "PACOTE".to_string()
        } else if self.cur == 1 {
            "ENTRADA".to_string()
        } else if self.cur == n + 2 {
            "SAÍDA".to_string()
        } else {
            match &self.boards[self.b].items[self.cur - 2] {
                Item::Ramo => format!("CADEIA {}", kcur + 1),
                Item::St(Stage::Eq(_), _) => "EQ".to_string(),
                Item::St(Stage::Plugin(p), _) => curto(&p.id).to_ascii_uppercase(),
            }
        };
        let desl = self.cur >= 2 && self.cur < n + 2 && matches!(self.boards[self.b].items[self.cur - 2], Item::St(_, true));
        let _ = write!(t, "Parâmetros de: {}{}", nome_no, if desl { "  (DESLIGADO: fora do arquivo)" } else { "" });
        g.text(24, py, 2, t.as_str(), 0xFFD54A, TRANSPARENT);
        let ini_y = py + 28;
        let vis = (((h - 240 - ini_y) / 26).max(1)) as usize;
        let first = if self.row >= vis { self.row + 1 - vis } else { 0 };
        for (i, (rot, val)) in linhas.iter().enumerate().skip(first).take(vis) {
            let y = ini_y + (i - first) as i32 * 26;
            let sel = i == self.row;
            if sel {
                g.fill_rect(20, y - 3, w - 40, 24, 0x2F66C8);
                g.fill_rect(20, y - 3, 6, 24, 0xFFD54A);
            }
            let mut r = Text::<24>::new();
            let _ = write!(r, "{}{:<16}", if sel { "> " } else { "  " }, rot.as_str());
            g.text(28, y, 2, r.as_str(), if sel { 0xFFFFFF } else { DIM }, TRANSPARENT);
            let mut vv = Text::<96>::new();
            vv.push_str(val.as_str());
            g.text(28 + 16 * 19, y, 2, vv.as_str(), if sel { 0xFFFFFF } else { TXT }, TRANSPARENT);
        }

        // erros e avisos (os do board atual e os do pacote)
        let mut iy = h - 208;
        if self.n_off() > 0 {
            let mut t = Text::<120>::new();
            let _ = write!(t, "{} plugin(ns) desligado(s) nao serao gravados no rig.txt", self.n_off());
            g.text(24, h - 232, 2, t.as_str(), WAC, TRANSPARENT);
        }
        let mut mostrados = 0;
        for (sev, bi, m) in self.issues.iter() {
            if bi.is_some() && *bi != Some(self.b) {
                continue;
            }
            if mostrados >= 2 {
                break;
            }
            let mut t = Text::<200>::new();
            let _ = write!(t, "{} {}", if *sev == Severity::Error { "ERRO" } else { "aviso" }, m);
            g.text(24, iy, 2, t.as_str(), if *sev == Severity::Error { ERC } else { WAC }, TRANSPARENT);
            iy += 24;
            mostrados += 1;
        }
        if mostrados == 0 {
            g.text(24, iy, 2, "cadeia valida pelo rigpkg: pode gravar (S-F2 ou :w)", OKC, TRANSPARENT);
        }
        if self.modo == Modo::Cmd {
            let mut t = Text::<48>::new();
            let _ = write!(t, ":{}_", self.buf.as_str());
            g.text(24, h - 146, 2, t.as_str(), 0xFFFFFF, TRANSPARENT);
        } else if ulib::uptime_ms() < self.msg_ate {
            g.text(24, h - 146, 2, self.msg.as_str(), 0xFFE0A0, TRANSPARENT);
        }
let pg = match self.pagina {
            2 => "2 de 4 (cadeias paralelas)",
            3 => "3 de 4 (ligar e desligar plugins)",
            4 => "4 de 4 (boards)",
            _ => "1 de 4 (editar)",
        };
        let mut tp = Text::<64>::new();
        let _ = write!(tp, "Teclas do D6, pagina {}", pg);
        g.text(w - 8 * 50 - 8, 148, 1, tp.as_str(), ACC, TRANSPARENT);
        g.text(24, h - 124, 1, ":w :q :q! :wq :x :e :u :red :nova :tira | u/Ctrl+R desfaz/refaz | ZZ ZQ | [ ] mover | r renomear | p pagina | block=6 so na linha do rig", DIM, TRANSPARENT);
        // legenda das teclas do D6 (mesma ordem e mesmo desenho 5 x 3 do deck: tecla n = Fn), com o mesmo pictograma
        let leg = self.legenda();
        let cw = ((w - 48) / 5).min(300);
        let ly = h - 108;
        for (i, tk) in leg.iter().enumerate() {
            let (r, c) = (i / 5, i % 5);
            let x = 24 + c as i32 * cw;
            let y = ly + r as i32 * 34;
            let on = !tk.l1.is_empty();
            g.fill_rect(x, y, cw - 6, 32, if on { CARD } else { 0x0C1018 });
            g.rect(x, y, cw - 6, 32, if on { LINE } else { 0x1A2030 });
            if !on {
                continue;
            }
            glifo(&mut g, x + 3, y + 2, 28, tk);
            let tx = x + 36;
            g.text(tx, y + 2, 1, TECLAS[i], ACC, TRANSPARENT);
            let livre = ((cw - 6 - 40) / 16).max(1) as usize;
            let mut um = Text::<40>::new();
            um.push_str(tk.l1);
            if !tk.l2.is_empty() {
                um.push_str(" ");
                um.push_str(tk.l2);
            }
            if um.as_str().chars().count() <= livre {
                g.text(tx, y + 13, 2, um.as_str(), TXT, TRANSPARENT);
            } else {
                g.text(tx, y + 12, 1, tk.l1, TXT, TRANSPARENT);
                g.text(tx, y + 21, 1, tk.l2, TXT, TRANSPARENT);
            }
        }

        // seletor de plugin novo
        if self.modo == Modo::Escolhe {
            let qtd = self.lista_novos();
            let ph = qtd as i32 * 26 + 50;
            let pw = 420;
            let (px, pyy) = (w / 2 - pw / 2, h / 2 - ph / 2);
            g.fill_rect(px, pyy, pw, ph, 0x0D1424);
            g.rect(px, pyy, pw, ph, ACC);
            g.text(px + 16, pyy + 10, 2, "Plugin novo (Enter escolhe, Esc cancela)", ACC, TRANSPARENT);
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

/// LED desenhado: aceso (verde, com anel branco) ou apagado (cinza escuro).
fn led(g: &mut Gfx, cx: i32, cy: i32, r: i32, on: bool) {
    g.fill_rect(cx - r - 1, cy - r - 1, 2 * r + 3, 2 * r + 3, if on { 0xFFFFFF } else { 0x50566A });
    g.fill_rect(cx - r, cy - r, 2 * r + 1, 2 * r + 1, if on { 0x40FF80 } else { 0x23262E });
}
/// Chave liga/desliga: ligada = pílula verde com o botão à DIREITA; desligada = cinza com o botão à ESQUERDA.
fn chave(g: &mut Gfx, x: i32, y: i32, w: i32, h: i32, on: bool) {
    g.fill_rect(x, y, w, h, if on { 0x2FB863 } else { 0x3A3F4C });
    g.rect(x, y, w, h, if on { 0xFFFFFF } else { 0x6A7088 });
    if on {
        g.fill_rect(x + w - h + 1, y + 1, h - 2, h - 2, 0xFFFFFF);
    } else {
        g.fill_rect(x + 1, y + 1, h - 2, h - 2, 0x9096A8);
    }
}
fn seta(g: &mut Gfx, cx: i32, cy: i32, r: i32, d: Sym, col: u32) {
    for k in 0..=2 * r {
        let m = k / 2;
        match d {
            Sym::Esq => g.line(cx - r + k, cy - m, cx - r + k, cy + m, col),
            Sym::Dir => g.line(cx + r - k, cy - m, cx + r - k, cy + m, col),
            Sym::Cima => g.line(cx - m, cy - r + k, cx + m, cy - r + k, col),
            Sym::Baixo => g.line(cx - m, cy + r - k, cx + m, cy + r - k, col),
            _ => {}
        }
    }
}
fn grosso(g: &mut Gfx, x0: i32, y0: i32, x1: i32, y1: i32, col: u32) {
    for d in 0..3 {
        g.line(x0, y0 + d, x1, y1 + d, col);
        g.line(x0 + d, y0, x1 + d, y1, col);
    }
}
/// Pictograma da tecla (mesma ideia dos ícones do D6): forma base na cor do grupo + símbolo.
fn glifo(g: &mut Gfx, x: i32, y: i32, s: i32, tk: &Tecla) {
    let (cx, cy) = (x + s / 2, y + s / 2);
    g.fill_rect(x, y, s, s, 0x0C1018);
    let c = tk.cor;
    match tk.base {
        Base::Nada => {}
        Base::Quadrado => g.fill_rect(x + 3, y + 3, s - 6, s - 6, c),
        Base::Liga | Base::Desliga => {
            let on = tk.base == Base::Liga;
            let cc = if on { 0x2FB863 } else { 0x606878 };
            g.fill_rect(x, y, s, s, if on { 0x1E4D32 } else { 0x20242E });
            g.rect(x, y, s, s, cc);
            g.rect(x + 1, y + 1, s - 2, s - 2, cc);
            led(g, x + s - 8, y + 8, 3, on);
            chave(g, x + 4, y + s - 12, 20, 8, on);
        }
        Base::Cartao => {
            g.fill_rect(x + 2, y + 5, s - 4, s - 10, c);
            g.fill_rect(x + 2, y + 5, s - 4, 4, 0xFFFFFF);
        }
        Base::Controle => {
            g.fill_rect(x + 2, cy - 2, s - 4, 4, c);
            g.fill_rect(cx - 6, cy - 9, 12, 18, c);
        }
        Base::Barras => {
            for i in 0..3 {
                g.fill_rect(x + 2, y + 2 + i * (s / 3), s - 4, s / 3 - 3, c);
            }
        }
        Base::Disco => {
            g.fill_rect(x + 3, y + 3, s - 6, s - 6, c);
            g.fill_rect(x + 8, y + 3, s - 16, 8, 0xFFFFFF);
            g.fill_rect(x + 8, y + s - 12, s - 16, 9, 0x0C1018);
        }
        Base::Pagina => {
            g.fill_rect(x + 2, y + 7, s - 11, s - 9, c);
            g.fill_rect(x + 9, y + 2, s - 11, s - 9, 0xFFFFFF);
        }
    }
    let (r, sc) = if tk.base == Base::Nada { (s / 2 - 5, c) } else { (s / 4, 0x0C1018) };
    match tk.sym {
        Sym::Mais => {
            g.fill_rect(cx - r, cy - 1, 2 * r + 1, 3, sc);
            g.fill_rect(cx - 1, cy - r, 3, 2 * r + 1, sc);
        }
        Sym::Menos => g.fill_rect(cx - r, cy - 1, 2 * r + 1, 3, sc),
        Sym::Esq | Sym::Dir | Sym::Cima | Sym::Baixo => seta(g, cx, cy, r, tk.sym, sc),
        Sym::Visto => {
            grosso(g, cx - r, cy, cx - r / 3, cy + r / 2, sc);
            grosso(g, cx - r / 3, cy + r / 2, cx + r, cy - r / 2, sc);
        }
        Sym::Desfaz => {
            grosso(g, cx - r / 2, cy - r / 2, cx + r - 2, cy - r / 2, sc);
            grosso(g, cx + r - 2, cy - r / 2, cx + r - 2, cy + r / 2, sc);
            grosso(g, cx - r / 2, cy + r / 2, cx + r - 2, cy + r / 2, sc);
            seta(g, cx - r / 2 - 3, cy + r / 2 + 1, r / 2 + 2, Sym::Esq, sc);
        }
        Sym::Refaz => {
            grosso(g, cx + r / 2, cy - r / 2, cx - r + 2, cy - r / 2, sc);
            grosso(g, cx - r + 2, cy - r / 2, cx - r + 2, cy + r / 2, sc);
            grosso(g, cx + r / 2, cy + r / 2, cx - r + 2, cy + r / 2, sc);
            seta(g, cx + r / 2 + 3, cy + r / 2 + 1, r / 2 + 2, Sym::Dir, sc);
        }
        Sym::Nada => {}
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
        &self.icons3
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
        // a tecla n do D6 = Fn do teclado; nos diálogos (seletor, nome, comando) só valem item acima/abaixo, voltar e OK
        self.ultimo = 0;
        if self.modo == Modo::Normal && self.pagina == 3 {
            match pos {
                0..=11 => {
                    let n = self.grupo * 12 + pos;
                    self.aplica(|me| me.liga_desliga(n, None));
                    self.envia_icones();
                }
                12 => {
                    self.pagina = 4;
                    self.envia_icones();
                }
                13 => {
                    let tot = self.plugins_da_cadeia().len();
                    self.grupo = if (self.grupo + 1) * 12 < tot { self.grupo + 1 } else { 0 };
                    self.envia_icones();
                }
                _ => {}
            }
            return;
        }
        // cruz central: 3 acima, 7 esquerda, 8 centro, 9 direita, 13 abaixo (posições 2, 6, 7, 8, 12)
        let c = if self.modo == Modo::Escolhe {
            match pos {
                2 => KEY_UP,
                12 => KEY_DOWN,
                6 | 10 => 0x1B,
                7 | 8 | 13 => b'\n',
                _ => return,
            }
        } else if self.modo != Modo::Normal {
            match pos {
                6 | 10 => 0x1B,
                8 | 13 => b'\n',
                _ => return,
            }
        } else {
            let tab: [u8; 14] = match self.pagina {
                2 => [0x12, b'{', b'k', b'}', b'N', b',', b'[', b'n', b']', b'.', b'p', b'u', b'j', b's'],
                4 => [0x12, 0, 0, 0, b'x', b',', 0, b'b', 0, b'.', b'p', b'u', 0, b's'],
                _ => [b'a', b'-', KEY_UP, b'+', KEY_DEL, b',', KEY_LEFT, 0, KEY_RIGHT, b'.', b'p', b'u', KEY_DOWN, b's'],
            };
            if pos >= 14 {
                return;
            }
            if self.pagina == 1 && pos == 7 {
                match self.plugin_selecionado() {
                    Some(_) => {
                        let v = self.plugins_da_cadeia();
                        let i = self.cur - 2;
                        if let Some(n) = v.iter().position(|&x| x == i) {
                            self.aplica(|me| me.liga_desliga(n, None));
                        }
                    }
                    None => self.avisa("Selecione um plugin para ligar ou desligar"),
                }
                return;
            }
            let c = tab[pos];
            if c == 0 {
                return;
            }
            c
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
            KEY_LEFT => self.passo_no(-1),
            KEY_RIGHT => self.passo_no(1),
            b'p' => {
                self.pagina = self.pagina % 4 + 1;
                self.grupo = 0;
                self.envia_icones();
            }
            b'n' => {
                self.aplica(|me| me.nova_cadeia());
                self.modo = Modo::Escolhe;
                self.pick = 0;
            }
            b'N' => self.aplica(|me| me.tira_cadeia()),
            b'k' => self.vai_cadeia(-1),
            b'j' => self.vai_cadeia(1),
            b'{' => self.aplica(|me| me.leva_plugin(-1)),
            b'}' => self.aplica(|me| me.leva_plugin(1)),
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
        if self.pagina == 1 && self.modo == Modo::Normal && self.centro_atual() != self.centro {
            self.envia_icones();
        }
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
        pagina: 1,
        grupo: 0,
        icons3: {
            let mut v = ICONS_P1.to_vec();
            v.push((7, ICON_SEM_PLUGIN));
            v
        },
        centro: -1,
        nao_entendi: 0,
        issues: Vec::new(),
        custo: Vec::new(),
        ultimo: 0,
    });
}
