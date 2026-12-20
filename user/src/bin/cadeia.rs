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
use rigpkg::{Board, EqBand, EqKind, Gate, MidiAction, MidiMap, MidiTrigger, Package, PluginStage, Severity, Stage, TaxaDsp, KNOWN};
#[path = "../cadeia_ui/ui.rs"]
mod ui;
#[path = "../cadeia_ui/historico.rs"]
mod historico;
use ui::{cos_, sin_};
use ulib::app::{self, App};
use ulib::gfx::{Gfx, TRANSPARENT};
use ulib::text::Text;
use ulib::{KEY_DEL, KEY_DOWN, KEY_INS, KEY_LEFT, KEY_PGDN, KEY_PGUP, KEY_RIGHT, KEY_UP};

ulib::entry!(main);

// ---- alocador com listas livres por potência de 2 (o app aloca ao editar, revalidar e desenhar; a memória volta à lista) --------
const HEAP_SIZE: usize = 64 << 20; // 1080p: fundo em cache (8 MiB), palco e sprites renderizados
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
    Ramo(u8), // início de cadeia paralela; u8 = cor (índice em CORES_CADEIA), fixa enquanto a cadeia existir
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
        let mut nr = 0usize;
        for (i, s) in b.stages.iter().enumerate() {
            if b.ramos.contains(&i) {
                nr += 1;
                items.push(Item::Ramo(cor_paralela(nr)));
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
                Item::Ramo(_) => o.ramos.push(o.stages.len()),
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
/// Displays de 7 segmentos no topo das vistas 2 e 3: desligados, o cabeçalho mostra board/cadeia/plugin/custo/valor.
const MOSTRADORES: bool = false;

/// Corta o texto com reticências para caber em `max` pixels.
fn corta(ui: &mut ui::Ui, e: ui::Est, t: &str, max: i32) -> String {
    if ui.largura(e, t, 0) <= max {
        return t.to_string();
    }
    let mut v: Vec<char> = t.chars().collect();
    while !v.is_empty() {
        v.pop();
        let mut c: String = v.iter().collect();
        c.push('…');
        if ui.largura(e, &c, 0) <= max {
            return c;
        }
    }
    String::new()
}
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
    // por parâmetro: Q em décimos (0.707 -> 0.8); ganhos e níveis em dB de meio em meio dB
    if nome == "q" {
        return 0.1;
    }
    if r > 2.0 && matches!(nome, "gain" | "level" | "dry" | "wet" | "volume" | "open" | "floor" | "hyst" | "peak" | "rms") {
        return 0.5;
    }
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
/// Texto do valor como vai ao rig.txt: a menor forma que volta ao mesmo f32 (0.707, 0.7071, 12), sem "-0".
fn fnum(v: f32) -> String {
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{}", v)
}
fn piso(x: f32) -> f32 {
    let i = x as i64 as f32;
    if i > x { i - 1.0 } else { i }
}
/// Arredonda ao passo: inteiro para passo >= 1, senão 4 casas (evita 0.30000001 depois de somar passos).
fn arred_passo(v: f32, passo: f32) -> f32 {
    let k = if passo >= 1.0 { 1.0 } else { 10000.0 };
    piso(v * k + 0.5) / k
}
/// Passo "redondo" (1, 2 ou 5 × 10^n) que não passa de x: o passo da frequência (5 % do valor).
fn redondo(x: f32) -> f32 {
    let mut e = 1.0f32;
    while e * 10.0 <= x {
        e *= 10.0;
    }
    while e > x && e > 1e-6 {
        e /= 10.0;
    }
    if 5.0 * e <= x { 5.0 * e } else if 2.0 * e <= x { 2.0 * e } else { e }
}
/// Próximo valor ao apertar + / -: anda na grade do passo (0.707 -> 0.8 -> 0.9; 0.707 -> 0.7 -> 0.6) e para no
/// valor padrão quando passa por ele (0.6 -> 0.7 -> 0.707 -> 0.8), dentro da faixa.
fn degrau(v: f32, passo: f32, dir: i32, def: f32, lo: f32, hi: f32) -> f32 {
    let q = v / passo;
    let n = if dir > 0 { piso(q + 1e-3) + 1.0 } else { -piso(-q + 1e-3) - 1.0 };
    let mut nv = arred_passo(n * passo, passo);
    if (def - v) * (nv - def) > 0.0 {
        nv = def;
    }
    clamp(nv, lo, hi)
}
/// Faixa de uma linha numérica: mínimo, máximo, padrão, passo normal, inteiro, frequência (passo = 5 % do valor).
#[derive(Clone, Copy)]
struct Faixa {
    lo: f32,
    hi: f32,
    def: f32,
    passo: f32,
    int: bool,
    freq: bool,
}
impl Faixa {
    fn passo_em(&self, v: f32, grande: bool, fino: bool) -> f32 {
        let mut s = if self.freq { redondo(v.abs() * 0.05).max(1.0) } else { self.passo };
        if grande {
            s *= 10.0;
        }
        if fino && !self.int {
            s /= 10.0;
        }
        s
    }
}
const GATE_PAD: [f32; 6] = [-60.0, 6.0, 1.0, 50.0, 100.0, -80.0];

// ---- o app ------------------------------------------------------------------------------------------------------

const TXT: u32 = 0xE6E8EC;
const DIM: u32 = 0x8A93A6;

#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Normal,
    Erros,    // lista dos erros de validação: mensagem, como corrigir, ir ao item
    Numero,   // digitar o valor do parâmetro selecionado (teclado ou teclado numérico do D6)
    Escolhe, // lista de plugins para acrescentar
    Texto(u8), // 1 = nome do board, 2 = nome do pacote
    Cmd,       // linha de comando estilo vi (:w :q ...)
    MidiLista,    // linhas `midi` do rig.txt (editar, apagar, nova)
    MidiAcao,     // escolher a ação de um mapeamento MIDI
    MidiEspera,   // APRENDER: aguardando a 1ª mensagem MIDI (10 s)
    MidiConfirma, // mostra o que chegou; Enter grava a linha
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
    Pedal,   // vista pedaleira
    Caixas,  // vista de caixas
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
// base, sym e cor descrevem o pictograma: o desenho vem dos ícones do D6 (scripts/make-cadeia-icons.py)
#[allow(dead_code)]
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
    VAZIA, // tecla 5 = troca de vista (a legenda mostra a vista de destino)
    t("Desfazer", "", Base::Nada, Sym::Desfaz, NEUTRO), // tecla 6 (o passo fino foi para a página 4, tecla 4)
    t("Plugin", "anterior", Base::Nada, Sym::Esq, NAV),
    t("Ligar ou", "desligar", Base::Liga, Sym::Nada, EDIT), // centro: a legenda mostra o plugin selecionado
    t("Plugin", "seguinte", Base::Nada, Sym::Dir, NAV),
    t("Digitar", "valor", Base::Controle, Sym::Nada, VALOR), // tecla 10 (boards: página 4)
    t("Página", "anterior", Base::Pagina, Sym::Esq, NEUTRO), // tecla 11 (à esquerda) em todas as páginas
    t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO), // tecla 12 (à direita) em todas as páginas
    t("Parâmetro", "abaixo", Base::Nada, Sym::Baixo, PARAM),
    t("Gravar", "", Base::Disco, Sym::Nada, ARQ),
    t("Menu", "", Base::Nada, Sym::Nada, NEUTRO),
];
/// Página 2 (cadeias paralelas = ramos): a cruz muda de significado (3/13 = cadeia anterior/seguinte) mas fica no lugar.
const PAG2: [Tecla; 15] = [
    t("Tirar cadeia", "paralela", Base::Barras, Sym::Menos, TIRA),
    t("Plugin para", "cadeia acima", Base::Quadrado, Sym::Cima, EDIT),
    t("Cadeia", "anterior", Base::Barras, Sym::Cima, CADEIA),
    t("Plugin para", "cadeia abaixo", Base::Quadrado, Sym::Baixo, EDIT),
    VAZIA, // vista
    t("Tirar", "plugin", Base::Quadrado, Sym::Menos, TIRA),
    t("Mover plugin", "para trás", Base::Quadrado, Sym::Esq, EDIT),
    t("Nova cadeia", "paralela", Base::Barras, Sym::Mais, CADEIA),
    t("Mover plugin", "para frente", Base::Quadrado, Sym::Dir, EDIT),
    VAZIA, // tecla 10: a mesma da página 1 (Trocar modelo/IR ou Digitar valor), montada em legenda_paginas
    t("Página", "anterior", Base::Pagina, Sym::Esq, NEUTRO),
    t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO),
    t("Cadeia", "seguinte", Base::Barras, Sym::Baixo, CADEIA),
    t("Gravar", "", Base::Disco, Sym::Nada, ARQ),
    t("Menu", "", Base::Nada, Sym::Nada, NEUTRO),
];
/// Página 4 (boards).
const PAG4: [Tecla; 15] = [
    t("Tirar", "board", Base::Cartao, Sym::Menos, TIRA),
    t("Refazer", "", Base::Nada, Sym::Refaz, NEUTRO),
    t("MIDI", "aprender", Base::Controle, Sym::Nada, BOARD),
    t("Passo", "fino", Base::Controle, Sym::Menos, VALOR), // tecla 4: alterna passo fino / normal (a legenda mostra o destino)
    VAZIA, // vista
    t("Board", "anterior", Base::Cartao, Sym::Esq, BOARD),
    t("Desfazer", "", Base::Nada, Sym::Desfaz, NEUTRO),
    t("Novo", "board", Base::Cartao, Sym::Mais, BOARD),
    t("Digitar", "valor", Base::Controle, Sym::Nada, VALOR), // tecla 9: digitar sempre alcançável (na pág. 1 a 10 vira Trocar com NAM/IR)
    t("Board", "seguinte", Base::Cartao, Sym::Dir, BOARD),
    t("Página", "anterior", Base::Pagina, Sym::Esq, NEUTRO),
    t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO),
    VAZIA,
    t("Gravar", "", Base::Disco, Sym::Nada, ARQ),
    t("Menu", "", Base::Nada, Sym::Nada, NEUTRO),
];
/// Página 3: teclas dos plugins (ordem de leitura, sem as fixas: 5 vista, 6/10 grupo, 11 página anterior / 12 próxima, 14 Gravar, 15 menu).
const SLOTS3: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7]; // teclas 1 a 8 (a fileira de baixo é fixa)
const N3: usize = SLOTS3.len();
/// Ícones do D6 (scripts/make-cadeia-icons.py): página 1 = k0..k13, página 2 = q0..q13.
const ICONS_P1: [(usize, &[u8]); 11] = [
    (0, ulib::icon!("cadeia/k0")),
    (1, ulib::icon!("cadeia/k1")),
    (2, ulib::icon!("cadeia/k2")),
    (3, ulib::icon!("cadeia/k3")),
    (5, ulib::icon!("cadeia/k5")),
    (6, ulib::icon!("cadeia/k6")),
    (8, ulib::icon!("cadeia/k8")),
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
/// Ícones de pedal no D6: [cor da cadeia][plugin][ligado/desligado]. O fundo da tecla inteira é a cor da cadeia
/// (scripts/make-cadeia-icons.py, gera_plugins); a cor do tipo de plugin fica só na plaquinha do monograma.
const ICONS_G: [[[&[u8]; 2]; 14]; 8] = [
    [
        [ulib::icon!("cadeia/g0ac0"), ulib::icon!("cadeia/g0bc0")],
        [ulib::icon!("cadeia/g1ac0"), ulib::icon!("cadeia/g1bc0")],
        [ulib::icon!("cadeia/g2ac0"), ulib::icon!("cadeia/g2bc0")],
        [ulib::icon!("cadeia/g3ac0"), ulib::icon!("cadeia/g3bc0")],
        [ulib::icon!("cadeia/g4ac0"), ulib::icon!("cadeia/g4bc0")],
        [ulib::icon!("cadeia/g5ac0"), ulib::icon!("cadeia/g5bc0")],
        [ulib::icon!("cadeia/g6ac0"), ulib::icon!("cadeia/g6bc0")],
        [ulib::icon!("cadeia/g7ac0"), ulib::icon!("cadeia/g7bc0")],
        [ulib::icon!("cadeia/g8ac0"), ulib::icon!("cadeia/g8bc0")],
        [ulib::icon!("cadeia/g9ac0"), ulib::icon!("cadeia/g9bc0")],
        [ulib::icon!("cadeia/g10ac0"), ulib::icon!("cadeia/g10bc0")],
        [ulib::icon!("cadeia/g11ac0"), ulib::icon!("cadeia/g11bc0")],
        [ulib::icon!("cadeia/g12ac0"), ulib::icon!("cadeia/g12bc0")],
        [ulib::icon!("cadeia/g13ac0"), ulib::icon!("cadeia/g13bc0")],
    ],
    [
        [ulib::icon!("cadeia/g0ac1"), ulib::icon!("cadeia/g0bc1")],
        [ulib::icon!("cadeia/g1ac1"), ulib::icon!("cadeia/g1bc1")],
        [ulib::icon!("cadeia/g2ac1"), ulib::icon!("cadeia/g2bc1")],
        [ulib::icon!("cadeia/g3ac1"), ulib::icon!("cadeia/g3bc1")],
        [ulib::icon!("cadeia/g4ac1"), ulib::icon!("cadeia/g4bc1")],
        [ulib::icon!("cadeia/g5ac1"), ulib::icon!("cadeia/g5bc1")],
        [ulib::icon!("cadeia/g6ac1"), ulib::icon!("cadeia/g6bc1")],
        [ulib::icon!("cadeia/g7ac1"), ulib::icon!("cadeia/g7bc1")],
        [ulib::icon!("cadeia/g8ac1"), ulib::icon!("cadeia/g8bc1")],
        [ulib::icon!("cadeia/g9ac1"), ulib::icon!("cadeia/g9bc1")],
        [ulib::icon!("cadeia/g10ac1"), ulib::icon!("cadeia/g10bc1")],
        [ulib::icon!("cadeia/g11ac1"), ulib::icon!("cadeia/g11bc1")],
        [ulib::icon!("cadeia/g12ac1"), ulib::icon!("cadeia/g12bc1")],
        [ulib::icon!("cadeia/g13ac1"), ulib::icon!("cadeia/g13bc1")],
    ],
    [
        [ulib::icon!("cadeia/g0ac2"), ulib::icon!("cadeia/g0bc2")],
        [ulib::icon!("cadeia/g1ac2"), ulib::icon!("cadeia/g1bc2")],
        [ulib::icon!("cadeia/g2ac2"), ulib::icon!("cadeia/g2bc2")],
        [ulib::icon!("cadeia/g3ac2"), ulib::icon!("cadeia/g3bc2")],
        [ulib::icon!("cadeia/g4ac2"), ulib::icon!("cadeia/g4bc2")],
        [ulib::icon!("cadeia/g5ac2"), ulib::icon!("cadeia/g5bc2")],
        [ulib::icon!("cadeia/g6ac2"), ulib::icon!("cadeia/g6bc2")],
        [ulib::icon!("cadeia/g7ac2"), ulib::icon!("cadeia/g7bc2")],
        [ulib::icon!("cadeia/g8ac2"), ulib::icon!("cadeia/g8bc2")],
        [ulib::icon!("cadeia/g9ac2"), ulib::icon!("cadeia/g9bc2")],
        [ulib::icon!("cadeia/g10ac2"), ulib::icon!("cadeia/g10bc2")],
        [ulib::icon!("cadeia/g11ac2"), ulib::icon!("cadeia/g11bc2")],
        [ulib::icon!("cadeia/g12ac2"), ulib::icon!("cadeia/g12bc2")],
        [ulib::icon!("cadeia/g13ac2"), ulib::icon!("cadeia/g13bc2")],
    ],
    [
        [ulib::icon!("cadeia/g0ac3"), ulib::icon!("cadeia/g0bc3")],
        [ulib::icon!("cadeia/g1ac3"), ulib::icon!("cadeia/g1bc3")],
        [ulib::icon!("cadeia/g2ac3"), ulib::icon!("cadeia/g2bc3")],
        [ulib::icon!("cadeia/g3ac3"), ulib::icon!("cadeia/g3bc3")],
        [ulib::icon!("cadeia/g4ac3"), ulib::icon!("cadeia/g4bc3")],
        [ulib::icon!("cadeia/g5ac3"), ulib::icon!("cadeia/g5bc3")],
        [ulib::icon!("cadeia/g6ac3"), ulib::icon!("cadeia/g6bc3")],
        [ulib::icon!("cadeia/g7ac3"), ulib::icon!("cadeia/g7bc3")],
        [ulib::icon!("cadeia/g8ac3"), ulib::icon!("cadeia/g8bc3")],
        [ulib::icon!("cadeia/g9ac3"), ulib::icon!("cadeia/g9bc3")],
        [ulib::icon!("cadeia/g10ac3"), ulib::icon!("cadeia/g10bc3")],
        [ulib::icon!("cadeia/g11ac3"), ulib::icon!("cadeia/g11bc3")],
        [ulib::icon!("cadeia/g12ac3"), ulib::icon!("cadeia/g12bc3")],
        [ulib::icon!("cadeia/g13ac3"), ulib::icon!("cadeia/g13bc3")],
    ],
    [
        [ulib::icon!("cadeia/g0ac4"), ulib::icon!("cadeia/g0bc4")],
        [ulib::icon!("cadeia/g1ac4"), ulib::icon!("cadeia/g1bc4")],
        [ulib::icon!("cadeia/g2ac4"), ulib::icon!("cadeia/g2bc4")],
        [ulib::icon!("cadeia/g3ac4"), ulib::icon!("cadeia/g3bc4")],
        [ulib::icon!("cadeia/g4ac4"), ulib::icon!("cadeia/g4bc4")],
        [ulib::icon!("cadeia/g5ac4"), ulib::icon!("cadeia/g5bc4")],
        [ulib::icon!("cadeia/g6ac4"), ulib::icon!("cadeia/g6bc4")],
        [ulib::icon!("cadeia/g7ac4"), ulib::icon!("cadeia/g7bc4")],
        [ulib::icon!("cadeia/g8ac4"), ulib::icon!("cadeia/g8bc4")],
        [ulib::icon!("cadeia/g9ac4"), ulib::icon!("cadeia/g9bc4")],
        [ulib::icon!("cadeia/g10ac4"), ulib::icon!("cadeia/g10bc4")],
        [ulib::icon!("cadeia/g11ac4"), ulib::icon!("cadeia/g11bc4")],
        [ulib::icon!("cadeia/g12ac4"), ulib::icon!("cadeia/g12bc4")],
        [ulib::icon!("cadeia/g13ac4"), ulib::icon!("cadeia/g13bc4")],
    ],
    [
        [ulib::icon!("cadeia/g0ac5"), ulib::icon!("cadeia/g0bc5")],
        [ulib::icon!("cadeia/g1ac5"), ulib::icon!("cadeia/g1bc5")],
        [ulib::icon!("cadeia/g2ac5"), ulib::icon!("cadeia/g2bc5")],
        [ulib::icon!("cadeia/g3ac5"), ulib::icon!("cadeia/g3bc5")],
        [ulib::icon!("cadeia/g4ac5"), ulib::icon!("cadeia/g4bc5")],
        [ulib::icon!("cadeia/g5ac5"), ulib::icon!("cadeia/g5bc5")],
        [ulib::icon!("cadeia/g6ac5"), ulib::icon!("cadeia/g6bc5")],
        [ulib::icon!("cadeia/g7ac5"), ulib::icon!("cadeia/g7bc5")],
        [ulib::icon!("cadeia/g8ac5"), ulib::icon!("cadeia/g8bc5")],
        [ulib::icon!("cadeia/g9ac5"), ulib::icon!("cadeia/g9bc5")],
        [ulib::icon!("cadeia/g10ac5"), ulib::icon!("cadeia/g10bc5")],
        [ulib::icon!("cadeia/g11ac5"), ulib::icon!("cadeia/g11bc5")],
        [ulib::icon!("cadeia/g12ac5"), ulib::icon!("cadeia/g12bc5")],
        [ulib::icon!("cadeia/g13ac5"), ulib::icon!("cadeia/g13bc5")],
    ],
    [
        [ulib::icon!("cadeia/g0ac6"), ulib::icon!("cadeia/g0bc6")],
        [ulib::icon!("cadeia/g1ac6"), ulib::icon!("cadeia/g1bc6")],
        [ulib::icon!("cadeia/g2ac6"), ulib::icon!("cadeia/g2bc6")],
        [ulib::icon!("cadeia/g3ac6"), ulib::icon!("cadeia/g3bc6")],
        [ulib::icon!("cadeia/g4ac6"), ulib::icon!("cadeia/g4bc6")],
        [ulib::icon!("cadeia/g5ac6"), ulib::icon!("cadeia/g5bc6")],
        [ulib::icon!("cadeia/g6ac6"), ulib::icon!("cadeia/g6bc6")],
        [ulib::icon!("cadeia/g7ac6"), ulib::icon!("cadeia/g7bc6")],
        [ulib::icon!("cadeia/g8ac6"), ulib::icon!("cadeia/g8bc6")],
        [ulib::icon!("cadeia/g9ac6"), ulib::icon!("cadeia/g9bc6")],
        [ulib::icon!("cadeia/g10ac6"), ulib::icon!("cadeia/g10bc6")],
        [ulib::icon!("cadeia/g11ac6"), ulib::icon!("cadeia/g11bc6")],
        [ulib::icon!("cadeia/g12ac6"), ulib::icon!("cadeia/g12bc6")],
        [ulib::icon!("cadeia/g13ac6"), ulib::icon!("cadeia/g13bc6")],
    ],
    [
        [ulib::icon!("cadeia/g0ac7"), ulib::icon!("cadeia/g0bc7")],
        [ulib::icon!("cadeia/g1ac7"), ulib::icon!("cadeia/g1bc7")],
        [ulib::icon!("cadeia/g2ac7"), ulib::icon!("cadeia/g2bc7")],
        [ulib::icon!("cadeia/g3ac7"), ulib::icon!("cadeia/g3bc7")],
        [ulib::icon!("cadeia/g4ac7"), ulib::icon!("cadeia/g4bc7")],
        [ulib::icon!("cadeia/g5ac7"), ulib::icon!("cadeia/g5bc7")],
        [ulib::icon!("cadeia/g6ac7"), ulib::icon!("cadeia/g6bc7")],
        [ulib::icon!("cadeia/g7ac7"), ulib::icon!("cadeia/g7bc7")],
        [ulib::icon!("cadeia/g8ac7"), ulib::icon!("cadeia/g8bc7")],
        [ulib::icon!("cadeia/g9ac7"), ulib::icon!("cadeia/g9bc7")],
        [ulib::icon!("cadeia/g10ac7"), ulib::icon!("cadeia/g10bc7")],
        [ulib::icon!("cadeia/g11ac7"), ulib::icon!("cadeia/g11bc7")],
        [ulib::icon!("cadeia/g12ac7"), ulib::icon!("cadeia/g12bc7")],
        [ulib::icon!("cadeia/g13ac7"), ulib::icon!("cadeia/g13bc7")],
    ],
];
const ICON_VOLTA: &[u8] = ulib::icon!("cadeia/v0");
const ICON_ANTERIOR: &[u8] = ulib::icon!("cadeia/v1");
/// Tecla 14 = Gravar em TODAS as páginas (a página 3 usa o mesmo ícone das outras).
const ICON_GRAVAR: &[u8] = ulib::icon!("cadeia/k13");
const ICONS_P2: [(usize, &[u8]); 12] = [
    (0, ulib::icon!("cadeia/q0")),
    (1, ulib::icon!("cadeia/q1")),
    (2, ulib::icon!("cadeia/q2")),
    (3, ulib::icon!("cadeia/q3")),
    (5, ulib::icon!("cadeia/q5")),
    (6, ulib::icon!("cadeia/q6")),
    (7, ulib::icon!("cadeia/q7")),
    (8, ulib::icon!("cadeia/q8")),
    (10, ulib::icon!("cadeia/q10")),
    (11, ulib::icon!("cadeia/q11")),
    (12, ulib::icon!("cadeia/q12")),
    (13, ulib::icon!("cadeia/q13")),
];
const ICONS_P4: [(usize, &[u8]); 10] = [
    (0, ulib::icon!("cadeia/r0")),
    (1, ulib::icon!("cadeia/r1")),
    (2, ulib::icon!("cadeia/r2")),
    (5, ulib::icon!("cadeia/r5")),
    (6, ulib::icon!("cadeia/r6")),
    (7, ulib::icon!("cadeia/r7")),
    (9, ulib::icon!("cadeia/r9")),
    (10, ulib::icon!("cadeia/r10")),
    (11, ulib::icon!("cadeia/r11")),
    (13, ulib::icon!("cadeia/r13")),
];
const ICON_SEM_PLUGIN: &[u8] = ulib::icon!("cadeia/v2");
// teclas dos diálogos (scripts/make-cadeia-icons.py, MODAIS): o D6 sempre mostra os comandos da tela atual
const M_CIMA: &[u8] = ulib::icon!("cadeia/m_cima");
const M_BAIXO: &[u8] = ulib::icon!("cadeia/m_baixo");
const M_RCIMA: &[u8] = ulib::icon!("cadeia/m_rcima");
const M_RBAIXO: &[u8] = ulib::icon!("cadeia/m_rbaixo");
const M_PCIMA: &[u8] = ulib::icon!("cadeia/m_pcima");
const M_PBAIXO: &[u8] = ulib::icon!("cadeia/m_pbaixo");
const M_CANCELAR: &[u8] = ulib::icon!("cadeia/m_cancelar");
const M_FECHAR: &[u8] = ulib::icon!("cadeia/m_fechar");
const M_VOLTAR: &[u8] = ulib::icon!("cadeia/m_voltar");
const M_OK: &[u8] = ulib::icon!("cadeia/m_ok");
const M_ESCOLHER: &[u8] = ulib::icon!("cadeia/m_escolher");
const M_ACRESCENTAR: &[u8] = ulib::icon!("cadeia/m_acrescentar");
const M_GRAVAR: &[u8] = ulib::icon!("cadeia/m_gravar");
const M_APAGAR: &[u8] = ulib::icon!("cadeia/m_apagar");
const M_APRENDER: &[u8] = ulib::icon!("cadeia/m_aprender");
const M_DESFAZER: &[u8] = ulib::icon!("cadeia/m_desfazer");
const M_APAGAR_C: &[u8] = ulib::icon!("cadeia/m_apagar_c");
const P_FINO: &[u8] = ulib::icon!("cadeia/p_fino");
const P_NORMAL: &[u8] = ulib::icon!("cadeia/p_normal");
const P_DIGITAR: &[u8] = ulib::icon!("cadeia/p_digitar");
/// Páginas 1 e 2, tecla 10 com NAM/IR selecionado: abre a lista dos arquivos da pasta (models/ ou ir/).
const P_TROCA_M: &[u8] = ulib::icon!("cadeia/p_troca_m");
const P_TROCA_IR: &[u8] = ulib::icon!("cadeia/p_troca_ir");
const M_IRITEM: &[u8] = ulib::icon!("cadeia/m_iritem");
/// Tecla sem função (preta): o envio por diferença troca só as teclas que mudaram, sem apagar o D6 inteiro.
const ICON_VAZIO: &[u8] = ulib::icon!("cadeia/vazio");
/// Tecla 14 (Gravar) quando há erros: continua "Gravar" (disco), em vermelho com o número de erros (1..9, 9+);
/// apertar tenta gravar e, com erro, abre a lista que diz como corrigir cada um.
const E_ICONS: [&[u8]; 10] = [
    ulib::icon!("cadeia/e1"),
    ulib::icon!("cadeia/e2"),
    ulib::icon!("cadeia/e3"),
    ulib::icon!("cadeia/e4"),
    ulib::icon!("cadeia/e5"),
    ulib::icon!("cadeia/e6"),
    ulib::icon!("cadeia/e7"),
    ulib::icon!("cadeia/e8"),
    ulib::icon!("cadeia/e9"),
    ulib::icon!("cadeia/e9mais"),
];
const E_TXT: [&str; 10] = ["1 erro", "2 erros", "3 erros", "4 erros", "5 erros", "6 erros", "7 erros", "8 erros", "9 erros", "9+ erros"];
/// Log de depuração (fase de testes, sempre ligado): /dados/testes/cadeia/debug-SSSS-PPP.log (S = sessão, P = pedaço),
/// que o scripts/testes-colher.ps1 já traz (copia \testes inteiro). O ulib::fs não anexa: cada pedaço de até 32 KiB é
/// regravado inteiro a cada descarga (1 vez por segundo, junto com a linha "vivo", e na hora em erro e antes de criar
/// cadeia, gravar ou validar); 32 pedaços por sessão (1 MiB), o mais antigo sai. As mesmas linhas vão ao serial.
struct Dbg {
    n: u64,
    sessao: u32,
    k: u32,
    seg: String,
    sujo: bool,
    ok: bool,
    vivo_ms: u64,
    pior_ms: u64,
    inicio: bool, // a linha de início já foi escrita
    intervalo_ms: u64, // descarga periódica: 1 s; passa a 5 s se uma descarga demorar > 100 ms (não pesar na tela)
    desc_ms: u64,
}
const DBG_PASTA: &str = "/dados/testes/cadeia";
const DBG_PEDACO: usize = 32 * 1024;
const DBG_PEDACOS: u32 = 32;
/// Redesenho acima disto vai ao log (µs).
const DBG_DESENHO_US: u32 = 100_000;
impl Dbg {
    fn novo() -> Dbg {
        let ok = ulib::fs::stat("/dados").is_some_and(|(_, d)| d);
        let mut sessao = 1;
        if ok {
            let _ = ulib::fs::mkdir("/dados/testes");
            let _ = ulib::fs::mkdir(DBG_PASTA);
            let ant = historico::le(&format!("{DBG_PASTA}/sessao.txt"), 64).unwrap_or_default();
            sessao = ant.trim().parse::<u32>().unwrap_or(0) + 1;
            let _ = ulib::fs::write(&format!("{DBG_PASTA}/sessao.txt"), format!("{sessao}\n").as_bytes());
        }
        Dbg { n: 0, sessao, k: 0, seg: String::new(), sujo: false, ok, vivo_ms: 0, pior_ms: 0, inicio: false, intervalo_ms: 1000, desc_ms: 0 }
    }
    fn arquivo(&self, k: u32) -> String {
        format!("{DBG_PASTA}/debug-{:04}-{:03}.log", self.sessao, k)
    }
    fn linha(&mut self, tela: &str, txt: &str) {
        self.n += 1;
        let ms = ulib::uptime_ms();
        let s = ms / 1000;
        let l = format!("{:02}:{:02}:{:02}.{:03} #{} [{}] {}", s / 3600, s / 60 % 60, s % 60, ms % 1000, self.n, tela, txt);
        ulib::println!("[dbg] {}", l);
        self.seg.push_str(&l);
        self.seg.push('\n');
        self.sujo = true;
        if self.seg.len() >= DBG_PEDACO {
            self.descarrega();
            self.k += 1;
            self.seg.clear();
            if self.k >= DBG_PEDACOS && self.ok {
                let _ = ulib::fs::remove(&self.arquivo(self.k - DBG_PEDACOS));
            }
        }
    }
    /// Grava o pedaço atual (inteiro). Devolve quanto demorou (ms).
    fn descarrega(&mut self) -> u64 {
        if !self.sujo || !self.ok {
            return 0;
        }
        let t0 = ulib::uptime_ms();
        let ok = ulib::fs::write(&self.arquivo(self.k), self.seg.as_bytes());
        let dt = ulib::uptime_ms().saturating_sub(t0);
        self.sujo = false;
        if !ok {
            self.ok = false;
            ulib::println!("[dbg] não consegui gravar {}: o log segue só no serial", self.arquivo(self.k));
        }
        self.pior_ms = self.pior_ms.max(dt);
        dt
    }
}
/// Cor de cada cadeia (fundo na tela e teclas de cadeia no D6): a principal é a 0; cada paralela guarda o seu índice
/// (1..7) ao nascer e não muda quando outra cadeia entra ou sai. Nenhuma é o vermelho de erro, o âmbar de "não
/// gravado"/aviso nem o verde de ligado (cores reservadas). Igual a CORES de scripts/make-cadeia-icons.py.
const CORES_CADEIA: [(u32, &str); 8] = [
    (0xC62828, "vermelho"),
    (0x1565C0, "azul"),
    (0x2E7D32, "verde"),
    (0xF9A825, "âmbar"),
    (0xEF6C00, "laranja"),
    (0xAD1457, "magenta"),
    (0x00838F, "ciano"),
    (0x6A1B9A, "roxo"),
];
/// Teclas de cadeia no D6, no fundo da cor da cadeia (scripts/make-cadeia-icons.py, gera_cores): liga/desliga tecla 9
/// (cadeia atual; aperte = próxima) e cadeias teclas 3/5 (anterior/seguinte, na cor da cadeia de destino).
const ICONS_COR: [&[u8]; 8] = [
    ulib::icon!("cadeia/cor0"), ulib::icon!("cadeia/cor1"), ulib::icon!("cadeia/cor2"), ulib::icon!("cadeia/cor3"),
    ulib::icon!("cadeia/cor4"), ulib::icon!("cadeia/cor5"), ulib::icon!("cadeia/cor6"), ulib::icon!("cadeia/cor7"),
];
/// Página liga/desliga, tecla 12 = "Cadeia anterior" (seta para a esquerda), no fundo da cor da cadeia de destino.
const ICONS_CP: [&[u8]; 8] = [
    ulib::icon!("cadeia/cp0"), ulib::icon!("cadeia/cp1"), ulib::icon!("cadeia/cp2"), ulib::icon!("cadeia/cp3"),
    ulib::icon!("cadeia/cp4"), ulib::icon!("cadeia/cp5"), ulib::icon!("cadeia/cp6"), ulib::icon!("cadeia/cp7"),
];
const ICONS_CA: [&[u8]; 8] = [
    ulib::icon!("cadeia/ca0"), ulib::icon!("cadeia/ca1"), ulib::icon!("cadeia/ca2"), ulib::icon!("cadeia/ca3"),
    ulib::icon!("cadeia/ca4"), ulib::icon!("cadeia/ca5"), ulib::icon!("cadeia/ca6"), ulib::icon!("cadeia/ca7"),
];
const CAD_TXT: [&str; 9] = ["Cadeia 1", "Cadeia 2", "Cadeia 3", "Cadeia 4", "Cadeia 5", "Cadeia 6", "Cadeia 7", "Cadeia 8", "Cadeia 9+"];
/// Cor da n-ésima cadeia paralela ao carregar (1, 2, ...): 1..7, e recomeça se houver mais de 7.
fn cor_paralela(n: usize) -> u8 {
    ((n.max(1) - 1) % (CORES_CADEIA.len() - 1) + 1) as u8
}
/// Ordem das páginas na tela (códigos internos): liga/desliga é a primeira (a que abre), depois editar, cadeias,
/// boards. Página anterior = tecla 11, próxima = tecla 12, circular (a 15 é o Menu do sistema).
const ORDEM_PAG: [u8; 4] = [3, 1, 2, 4];
/// Número que a tela mostra para o código interno da página (1 a 4).
fn num_pag(p: u8) -> usize {
    ORDEM_PAG.iter().position(|&x| x == p).unwrap_or(0) + 1
}
fn nome_tecla(c: u8) -> String {
    match c {
        KEY_UP => "↑".into(),
        KEY_DOWN => "↓".into(),
        KEY_LEFT => "←".into(),
        KEY_RIGHT => "→".into(),
        KEY_PGUP => "PgUp".into(),
        KEY_PGDN => "PgDn".into(),
        KEY_DEL => "Del".into(),
        0x1B => "Esc".into(),
        b'\n' | b'\r' => "Enter".into(),
        0x08 | 0x7F => "Backspace".into(),
        b' ' => "Espaço".into(),
        0x21..=0x7E => format!("'{}'", c as char),
        _ => format!("0x{c:02x}"),
    }
}

/// Fila do D6 (pacotes de 512 B no kernel) acima da qual o layout novo espera a próxima volta (o último vence).
const D6_FILA_MAX: usize = 40;
/// Teclado numérico do diálogo de valor: 7 8 9 ± Apagar/Cancelar | 4 5 6 . OK | 1 2 3 0 (a 15 é o Menu).
const NUM_ICONS: [&[u8]; 10] = [
    ulib::icon!("cadeia/n0"),
    ulib::icon!("cadeia/n1"),
    ulib::icon!("cadeia/n2"),
    ulib::icon!("cadeia/n3"),
    ulib::icon!("cadeia/n4"),
    ulib::icon!("cadeia/n5"),
    ulib::icon!("cadeia/n6"),
    ulib::icon!("cadeia/n7"),
    ulib::icon!("cadeia/n8"),
    ulib::icon!("cadeia/n9"),
];
const N_PONTO: &[u8] = ulib::icon!("cadeia/n_ponto");
const N_SINAL: &[u8] = ulib::icon!("cadeia/n_sinal");
/// Uma tecla de diálogo: posição (0 = F1 ... 13 = S-F2), legenda, ícone do D6 e o caractere que ela injeta.
type TeclaModal = (usize, Tecla, &'static [u8], u8);
const ICON_VISTA_CAIXAS: &[u8] = ulib::icon!("cadeia/w1");
const ICON_VISTA_PEDAL: &[u8] = ulib::icon!("cadeia/w2");
const ICON_VISTA_REAL: &[u8] = ulib::icon!("cadeia/w3");
/// Cor de cada plugin (mesma ordem de PLUG_NOMES; a mesma dos ícones do D6).
const PLUG_COR: [u32; 14] = [0x8246C8, 0xC8781E, 0x1E78A0, 0x288250, 0xA03C6E, 0x465ABE, 0x1E8282, 0x968214, 0x646496, 0x8C503C, 0x3C783C, 0x783232, 0xA03C6E, 0x5A5A6E];
/// Pedal já desenhado (vista pedaleira): só é redesenhado quando o plugin, o estado ou os valores mudam.
struct Sprite {
    key: u64,
    w: i32,
    h: i32,
    px: Vec<u32>,
}
const MAX_SPRITES: usize = 24;
/// Altura do painel de parâmetros das vistas 2 e 3 (a 720 linhas; ×1,5 a 1080).
const PAINEL_H: i32 = 70;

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
    /// Seletor aberto para trocar o arquivo do NAM/IR selecionado (Modo::Escolhe com a lista da pasta).
    troca: bool,
    buf: Text<128>,
    msg: Text<120>,
    msg_ate: u64,
    ver: u64,
    salvo_ver: u64,
    prox: u64,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    quit: bool,
    z_pend: bool,
    pagina: u8, // código interno da página do D6: 1 = editar, 2 = cadeias, 3 = liga/desliga, 4 = boards (a ordem na tela é ORDEM_PAG)
    grupo: usize, // página liga/desliga: qual bloco de 8 pedais o D6 mostra (0 = pedais 1 a 8, 1 = 9 a 16...)
    icons3: Vec<(usize, &'static [u8])>,
    vista: u8,             // 1 = caixas, 2 = pedaleira, 3 = pedaleira realista
    ajuda: bool,           // tabela de atalhos do teclado aberta (? ou :ajuda)
    texto_ver: Option<(String, Vec<String>)>, // texto rolável aberto (diff depois de gravar, :hist, :diff): título e linhas
    texto_rol: usize,      // primeira linha visível do texto aberto
    roteiro: Vec<String>,  // comandos passados como argumento ("w;diff 1;q!"), um a cada 2 s (prova no QEMU)
    roteiro_t: u64,        // uptime do próximo comando do roteiro
    ui: Option<ui::Ui>,    // texto anti-aliased e formas (cadeia_ui/ui.rs)
    topo: i32,             // onde começa o conteúdo, abaixo do cabeçalho
    modo_ant: Modo,        // para onde a linha ':' volta (o :midi-teste funciona durante o APRENDER)
    midi_ult: Option<(u8, u8, u8)>, // última mensagem MIDI recebida (status, dado1, dado2)
    midi_sel: usize,       // item na lista de mapeamentos
    midi_acao: usize,      // item na lista de ações
    midi_edita: Option<usize>, // mapeamento em edição (None = novo)
    midi_desde: u64,       // início da espera do APRENDER (ms)
    midi_seg: u64,         // último segundo mostrado na contagem
    midi_cap: Option<(MidiTrigger, u8)>, // o que o APRENDER pegou (gatilho, valor)
    cache: Vec<Sprite>,    // pedais já desenhados (vista 2, simples)
    cache_p: Vec<(u64, Img)>, // pedais já compostos (vista 2, sprites)
    atlas: Option<Atlas>,  // sprites da pedaleira (decodificados na 1a vez)
    palco: Option<(i32, i32, i32, Vec<u32>)>, // fundo do palco da vista 3 (largura, y0, y1, pixels), em cache
    redesenha: bool,       // só redesenha quando um evento muda o estado
    desenhos: u32,         // quantos redesenhos (prova de que ocioso = 0)
    us_desenho: u32,       // duração do último redesenho (µs)
    partes: [u32; 5],      // µs de cada parte do último redesenho (fundo, vista, cabeçalho, diálogos, present)
    err_sel: usize,       // erro selecionado na lista
    dbg: Dbg,             // log de depuração (sempre ligado nesta fase)
    dbg_d6: bool,         // a tecla atual veio do D6 (não repete no log como tecla do teclado)
    dbg_issues: Vec<String>, // erros/avisos já registrados (só as mudanças vão ao log)
    d6_quer: bool,        // o layout mudou e ainda não foi ao D6
    d6_no_aparelho: [(usize, usize); 15], // (endereço, tamanho) do JPEG em cada tecla do D6; (0, 0) = desconhecido
    d6_envios: u32,       // trocas de layout enviadas (log)
    fino: bool,           // passo fino (1/10) nas teclas + / -
    num_row: usize,       // linha em edição no diálogo de valor
    num_novo: bool,       // o diálogo ainda mostra o valor atual intacto: o 1º dígito o substitui
    num_erro: String,     // por que o valor digitado não foi aceito
    y_painel: i32,        // topo do painel de parâmetros das vistas 2 e 3 (vista 1: altura da tela)
    d6_tela: u8,          // tela cujo layout o D6 mostra (tela_d6); muda = reenvia os ícones
    cadeia_nova: bool,    // o seletor foi aberto por "Nova cadeia paralela": Cancelar desfaz a cadeia criada
    centro: i32, // ícone da tecla do centro (página 1): -1 = sem plugin, senão índice*2 + desligado
    nao_entendi: usize,
    issues: Vec<(Severity, Option<usize>, String)>,
    custo: Vec<f32>,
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
        self.dbg.descarrega(); // antes de mexer na estrutura (criar/tirar cadeia, plugin, board): o log já está no cartão
        f(self);
        let depois = self.assina();
        if depois != antes {
            self.registra(s);
            // log: o que mudou no rig.txt (linhas que saíram / entraram)
            let a: Vec<&str> = antes.lines().collect();
            let d: Vec<&str> = depois.lines().collect();
            let mut dif = String::new();
            let mut n = 0;
            // (a última linha da assinatura são os liga/desliga: 0/1 por plugin, fora do rig.txt)
            let rig = |l: &&&str| !l.is_empty() && !l.bytes().all(|c| c == b'0' || c == b'1');
            for l in a.iter().filter(|l| !d.contains(l)).filter(rig) {
                if n < 8 {
                    let _ = write!(dif, " | - {}", l.trim());
                }
                n += 1;
            }
            for l in d.iter().filter(|l| !a.contains(l)).filter(rig) {
                if n < 8 {
                    let _ = write!(dif, " | + {}", l.trim());
                }
                n += 1;
            }
            let est: Vec<String> = self.boards.iter().map(|b| format!("{} itens/{} ramos", b.items.len(), b.items.iter().filter(|x| matches!(x, Item::Ramo(_))).count())).collect();
            self.ev(&format!("edição ({} linha(s)): boards [{}]{}", n, est.join(", "), dif));
        } else {
            self.ev("edição sem efeito");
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
        self.row = self.row_inicial();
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
        self.row = self.row_inicial();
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
        if c == "bench-texto" {
            // custo de uma linha de texto anti-aliased (Corpo, 40 caracteres), média de 100 desenhos no back buffer
            if let (Some(g), Some(ui)) = (self.g.as_mut(), self.ui.as_mut()) {
                let (w, h) = (g.width as i32, g.height as i32);
                let linha = "Cadeia válida: pode gravar (µs, ação) ok";
                let us = || ulib::util::ticks() * 1_000_000 / ulib::util::tick_freq().max(1);
                let mut r = [0u64; 3];
                for (k, e) in [ui::Est::Mini, ui::Est::Corpo, ui::Est::Titulo].into_iter().enumerate() {
                    let _ = ui.largura(e, linha, 0); // decodifica o atlas antes de medir
                    let t0 = us();
                    for i in 0..100 {
                        ui.texto(g.buffer(), w, h, 20, 200 + (i % 10) * 20, e, linha, ui::T1, 0);
                    }
                    r[k] = us() - t0;
                }
                let m = format!("texto, 40 caracteres, média de 100: pequeno {} µs, corpo {} µs, título {} µs", r[0] / 100, r[1] / 100, r[2] / 100);
                self.avisa(&m);
            }
            return;
        }
        if c == "midi" {
            self.abre_midi();
            return;
        }
        if let Some(r) = c.strip_prefix("plugin ") {
            // plugin por id (de terceiros, fora do catálogo): `:plugin com.exemplo.coro rate=0.3 mix=0.5`
            let mut it = r.split_whitespace();
            let Some(id) = it.next().filter(|id| id.chars().all(|ch| ch.is_ascii_alphanumeric() || "._-".contains(ch))) else {
                self.avisa("Use :plugin <id> [nome=valor ...]");
                return;
            };
            let mut p = PluginStage::new(id);
            for kv in it {
                match kv.split_once('=') {
                    Some((k, v)) if !k.is_empty() => p.args.push((k.to_string(), v.to_string())),
                    _ => {
                        self.avisa(&format!("Argumento sem nome=valor: {kv}"));
                        return;
                    }
                }
            }
            let id = id.to_string();
            self.aplica(move |me| {
                let pos = if me.cur >= 2 { (me.cur - 1).min(me.items_len()) } else { 0 };
                me.boards[me.b].items.insert(pos, Item::St(Stage::Plugin(p), false));
                me.cur = pos + 2;
                me.row = me.row_inicial();
                me.revalida();
            });
            if rigpkg::known(&id).is_none() {
                self.avisa(&format!("{id} acrescentado; fora do catálogo LOPS: o rig não aceita este pacote até o plugin existir"));
            }
            return;
        }
        if c == "hist" {
            self.mostra_hist();
            return;
        }
        if c == "diff" || c.starts_with("diff ") {
            let a: Vec<u32> = c[4..].split_whitespace().filter_map(|x| x.parse().ok()).collect();
            match a.as_slice() {
                [n] => self.mostra_diff(*n, None),
                [n, m] => self.mostra_diff(*n, Some(*m)),
                _ => self.avisa("Use :diff N (rig.txt -> versão N) ou :diff N M (versão N -> versão M); :hist lista"),
            }
            return;
        }
        if c == "aprender" {
            self.abre_midi();
            self.midi_sel = self.base.midi.len();
            self.midi_edita = None;
            self.midi_acao = 0;
            self.modo = Modo::MidiAcao;
            return;
        }
        if let Some(r) = c.strip_prefix("midi-teste") {
            // simula uma mensagem MIDI pelo mesmo caminho do driver: cc N V | note N V | pc N
            let a: Vec<&str> = r.split_whitespace().collect();
            let num = |i: usize| a.get(i).and_then(|t| t.parse::<u8>().ok()).filter(|v| *v < 128);
            let ev = match (a.first().copied(), num(1), num(2)) {
                (Some("cc"), Some(n), Some(v)) => Some((0xB0, n, v)),
                (Some("note"), Some(n), v) => Some((0x90, n, v.unwrap_or(100).max(1))),
                (Some("pc"), Some(n), _) => Some((0xC0, n, 0)),
                _ => None,
            };
            match ev {
                Some((st, d1, d2)) => self.recebe_midi(st, d1, d2),
                None => self.avisa("Use :midi-teste cc N V, :midi-teste note N V ou :midi-teste pc N (0 a 127)"),
            }
            return;
        }
        if c == "ajuda" || c == "help" {
            self.ajuda = true;
            return;
        }
        if c == "vista" {
            self.troca_vista(0);
            return;
        }
        if let Some(v) = c.strip_prefix("vista ") {
            match v.trim() {
                "1" => self.troca_vista(1),
                "2" => self.troca_vista(2),
                "3" => self.troca_vista(3),
                _ => self.avisa("Use :vista, :vista 1 (caixas), :vista 2 (pedaleira) ou :vista 3 (realista)"),
            }
            return;
        }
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
            "nova" | "cadeia+" => self.abre_nova_cadeia(),
            "tira" | "cadeia-" => self.aplica(|me| me.tira_cadeia()),
            _ => {
                let m = format!("Comando desconhecido: :{c}");
                self.avisa(&m);
            }
        }
    }
    /// Nome da tela atual, para o inventário e o log do D6.
    fn nome_tela(&self) -> &'static str {
        match self.tela_d6() {
            1 => "plugin novo",
            2 => "nova cadeia paralela: primeiro plugin",
            3 => "nome do board",
            4 => "nome do pacote",
            5 => "linha de comando",
            6 => "MIDI: lista",
            7 => "MIDI: ação",
            8 => "MIDI: aprender (espera)",
            9 => "MIDI: confirmar",
            10 => "ajuda",
            11 => "texto (histórico/diff)",
            14 => "lista de erros",
            15 => "trocar arquivo",
            12 => "digitar valor",
            13 => "digitar valor (valor atual intacto)",
            _ => match self.pagina {
                3 => "editar, página 1 (liga/desliga)",
                2 => "editar, página 3 (cadeias)",
                4 => "editar, página 4 (boards)",
                _ => "editar, página 2",
            },
        }
    }
    /// Qual layout o D6 deve mostrar: 0 = páginas de edição; 1.. = um diálogo (o que está por cima na tela).
    fn tela_d6(&self) -> u8 {
        match self.modo {
            Modo::Escolhe => {
                if self.troca {
                    15
                } else if self.cadeia_nova {
                    2
                } else {
                    1
                }
            }
            Modo::Texto(1) => 3,
            Modo::Texto(_) => 4,
            Modo::Cmd => 5,
            Modo::MidiLista => 6,
            Modo::MidiAcao => 7,
            Modo::MidiEspera => 8,
            Modo::MidiConfirma => 9,
            Modo::Erros => 14,
            Modo::Numero => {
                if self.num_novo || self.buf.as_str().is_empty() {
                    13
                } else {
                    12
                }
            }
            Modo::Normal => {
                if self.texto_ver.is_some() {
                    11
                } else if self.ajuda {
                    10
                } else {
                    0
                }
            }
        }
    }
    /// Teclas do diálogo aberto (None = páginas de edição). Fonte única da legenda, dos ícones e do que cada
    /// tecla faz: tecla sem entrada aqui não faz nada (e fica sem ícone). UMA tecla por ação, sempre no mesmo
    /// lugar: tecla 5 = Cancelar/Voltar/Fechar (Esc); nas listas (plugin novo, nova cadeia paralela, trocar
    /// arquivo, escolha, lista de erros) Acrescentar/Escolher/Ir ao item é a tecla 8 (centro, entre item acima 3 e
    /// abaixo 13) e a tecla 10 fica vazia; nos outros diálogos OK segue na tecla 10.
    fn teclas_modal(&self) -> Option<Vec<TeclaModal>> {
        const OKC: u8 = b'\n';
        const ESCC: u8 = 0x1B;
        let tela = self.tela_d6();
        if tela == 0 {
            return None;
        }
        let cancelar = t("Cancelar", "", Base::Nada, Sym::Nada, TIRA);
        let mut v: Vec<TeclaModal> = Vec::new();
        let sai = |v: &mut Vec<TeclaModal>, tk: Tecla, ic: &'static [u8]| v.push((4, tk, ic, ESCC));
        match tela {
            1 | 2 | 7 | 15 => {
                v.push((2, t("Item", "acima", Base::Nada, Sym::Cima, PARAM), M_CIMA, KEY_UP));
                v.push((3, t("Item", "abaixo", Base::Nada, Sym::Baixo, PARAM), M_BAIXO, KEY_DOWN));
                let (ok, ic) = if tela == 7 || tela == 15 { (t("Escolher", "", Base::Nada, Sym::Visto, ARQ), M_ESCOLHER) } else { (t("Acrescentar", "plugin", Base::Quadrado, Sym::Mais, EDIT), M_ACRESCENTAR) };
                v.push((7, ok, ic, OKC));
                sai(&mut v, cancelar, M_CANCELAR);
            }
            3 | 4 | 5 => {
                v.push((9, t("OK", "", Base::Nada, Sym::Visto, ARQ), M_OK, OKC));
                sai(&mut v, cancelar, M_CANCELAR);
            }
            6 => {
                v.push((0, t("Aprender", "", Base::Controle, Sym::Nada, BOARD), M_APRENDER, b'a'));
                v.push((2, t("Item", "acima", Base::Nada, Sym::Cima, PARAM), M_CIMA, KEY_UP));
                v.push((3, t("Item", "abaixo", Base::Nada, Sym::Baixo, PARAM), M_BAIXO, KEY_DOWN));
                v.push((5, t("Apagar", "", Base::Nada, Sym::Menos, TIRA), M_APAGAR, b'd'));
                v.push((9, t("Escolher", "", Base::Nada, Sym::Visto, ARQ), M_ESCOLHER, OKC));
                v.push((1, t("Desfazer", "", Base::Nada, Sym::Desfaz, NEUTRO), M_DESFAZER, b'u'));
                sai(&mut v, t("Voltar", "", Base::Nada, Sym::Esq, NEUTRO), M_VOLTAR);
            }
            8 => sai(&mut v, cancelar, M_CANCELAR),
            9 => {
                v.push((9, t("Gravar", "mapeamento", Base::Disco, Sym::Nada, ARQ), M_GRAVAR, OKC));
                v.push((0, t("Aprender", "", Base::Controle, Sym::Nada, BOARD), M_APRENDER, b'a'));
                sai(&mut v, cancelar, M_CANCELAR);
            }
            10 => sai(&mut v, t("Fechar", "", Base::Nada, Sym::Nada, NEUTRO), M_FECHAR),
            14 => {
                v.push((2, t("Erro", "anterior", Base::Nada, Sym::Cima, PARAM), M_CIMA, KEY_UP));
                v.push((3, t("Erro", "seguinte", Base::Nada, Sym::Baixo, PARAM), M_BAIXO, KEY_DOWN));
                v.push((7, t("Ir ao", "item", Base::Nada, Sym::Dir, ARQ), M_IRITEM, OKC));
                sai(&mut v, t("Fechar", "", Base::Nada, Sym::Nada, NEUTRO), M_FECHAR);
            }
            12 | 13 => {
                // teclado numérico (a 15 é o Menu do sistema: sobram 14 teclas); a tecla 5 é Cancelar enquanto o
                // valor atual está intacto ou o campo vazio, e Apagar depois de digitar
                const DIG: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
                for (pos, d) in [(0usize, 7usize), (1, 8), (2, 9), (5, 4), (6, 5), (7, 6), (10, 1), (11, 2), (12, 3), (13, 0)] {
                    v.push((pos, t(DIG[d], "", Base::Nada, Sym::Nada, NEUTRO), NUM_ICONS[d], b'0' + d as u8));
                }
                v.push((3, t("±", "sinal", Base::Nada, Sym::Nada, VALOR), N_SINAL, b'-'));
                v.push((8, t(".", "decimal", Base::Nada, Sym::Nada, NEUTRO), N_PONTO, b'.'));
                v.push((9, t("OK", "", Base::Nada, Sym::Visto, ARQ), M_OK, OKC));
                if tela == 13 {
                    v.push((4, cancelar, M_CANCELAR, ESCC));
                } else {
                    v.push((4, t("Apagar", "", Base::Nada, Sym::Esq, TIRA), M_APAGAR_C, 0x08));
                }
            }
            _ => {
                v.push((2, t("Rolar", "acima", Base::Nada, Sym::Cima, PARAM), M_RCIMA, KEY_UP));
                v.push((3, t("Rolar", "abaixo", Base::Nada, Sym::Baixo, PARAM), M_RBAIXO, KEY_DOWN));
                v.push((1, t("Página", "acima", Base::Nada, Sym::Cima, PARAM), M_PCIMA, KEY_PGUP));
                v.push((5, t("Página", "abaixo", Base::Nada, Sym::Baixo, PARAM), M_PBAIXO, KEY_PGDN));
                sai(&mut v, t("Fechar", "", Base::Nada, Sym::Nada, NEUTRO), M_FECHAR);
            }
        }
        Some(v)
    }
    /// Uma linha no log de depuração (com a tela atual).
    fn ev(&mut self, txt: &str) {
        let tela = self.nome_tela();
        self.dbg.linha(tela, txt);
    }
    fn n_erros(&self) -> usize {
        self.issues.iter().filter(|i| i.0 == Severity::Error).count()
    }
    fn legenda(&self) -> [Tecla; 15] {
        if let Some(tab) = self.teclas_modal() {
            let mut l = [VAZIA; 15];
            for (pos, tk, _, _) in tab {
                l[pos] = tk;
            }
            self.poe_fixas(&mut l);
            return l;
        }
        let mut l = self.legenda_paginas();
        self.poe_fixas(&mut l);
        l
    }
    /// Teclado numérico do diálogo de valor: ocupa as teclas 11 a 14 (exceção à fileira fixa; só a 15 fica fixa).
    fn tela_numerica(&self) -> bool {
        matches!(self.tela_d6(), 12 | 13)
    }
    /// Fileira de baixo, igual em todas as telas: 11 Página anterior, 12 Vista (só na página 2, editar), 13 Gravar
    /// (todas; "Gravar N erros" se houver erro), 14 Menu (só na página 2), 15 Próxima página. Nos diálogos, página
    /// anterior/próxima e Gravar fecham o diálogo (como Cancelar) antes de agir.
    /// Página das cadeias (a 3ª que o usuário vê) sem diálogo aberto: Gravar na tecla 14 e "Cadeia próxima" na 13.
    fn pag_cadeias(&self) -> bool {
        self.modo == Modo::Normal && self.pagina == 2 && self.tela_d6() == 0
    }
    fn fixas(&self) -> Vec<(usize, Tecla, &'static [u8])> {
        let mut v: Vec<(usize, Tecla, &'static [u8])> = Vec::new();
        let proxima = (14, t("Próxima", "página", Base::Pagina, Sym::Nada, NEUTRO), ICON_VOLTA);
        if self.tela_numerica() {
            v.push(proxima);
            return v;
        }
        let editar = self.tela_d6() == 0 && self.pagina == 1;
        v.push((10, t("Página", "anterior", Base::Pagina, Sym::Esq, NEUTRO), ICON_ANTERIOR));
        if editar {
            let ic = match self.vista {
                1 => ICON_VISTA_PEDAL,
                2 => ICON_VISTA_REAL,
                _ => ICON_VISTA_CAIXAS,
            };
            v.push((11, self.tecla_vista(), ic));
        }
        // na página das cadeias (a 3ª que o usuário vê) Gravar fica na tecla 14 e a 13 é "Cadeia próxima"; nas outras, Gravar = 13
        let pag_cadeias = self.pag_cadeias();
        let pos_gravar = if pag_cadeias { 13 } else { 12 };
        let ne = self.n_erros();
        if ne > 0 {
            v.push((pos_gravar, t("Gravar", E_TXT[(ne - 1).min(9)], Base::Disco, Sym::Nada, TIRA), E_ICONS[(ne - 1).min(9)]));
        } else {
            v.push((pos_gravar, t("Gravar", "", Base::Disco, Sym::Nada, ARQ), ICON_GRAVAR));
        }
        if pag_cadeias && self.cadeias().len() > 1 {
            let n = self.cadeias().len();
            let kp = (self.cadeia_do_no(self.cur) + 1) % n;
            v.push((12, t("Cadeia próxima", CORES_CADEIA[self.cor_idx(kp)].1, Base::Nada, Sym::Dir, self.cor_cadeia(kp)), ICONS_COR[self.cor_idx(kp)]));
        }
        if editar {
            v.push((13, t("Menu", "", Base::Nada, Sym::Nada, NEUTRO), app::ICON_MENU));
        }
        // página liga/desliga (a 1ª que o usuário vê): tecla 12 = cadeia anterior, tecla 14 = cadeia próxima (circulares),
        // cada uma na cor da cadeia de destino; só existem com 2 ou mais cadeias
        if self.modo == Modo::Normal && self.pagina == 3 && self.tela_d6() == 0 && self.cadeias().len() > 1 {
            let n = self.cadeias().len();
            let k = self.cadeia_do_no(self.cur);
            let (ka, kp) = ((k + n - 1) % n, (k + 1) % n);
            v.push((11, t("Cadeia anterior", CORES_CADEIA[self.cor_idx(ka)].1, Base::Nada, Sym::Esq, self.cor_cadeia(ka)), ICONS_CP[self.cor_idx(ka)]));
            v.push((13, t("Cadeia próxima", CORES_CADEIA[self.cor_idx(kp)].1, Base::Nada, Sym::Dir, self.cor_cadeia(kp)), ICONS_COR[self.cor_idx(kp)]));
        }
        v.push(proxima);
        v
    }
    fn poe_fixas(&self, l: &mut [Tecla; 15]) {
        let de = if self.tela_numerica() { 14 } else { 10 };
        for x in l.iter_mut().skip(de) {
            *x = VAZIA;
        }
        for (pos, tk, _) in self.fixas() {
            l[pos] = tk;
        }
    }
    /// Fecha o diálogo aberto (Esc, até 4 níveis); true se voltou às páginas.
    fn fecha_dialogos(&mut self) -> bool {
        for _ in 0..4 {
            if self.tela_d6() == 0 {
                return true;
            }
            self.on_char(0x1B);
        }
        self.tela_d6() == 0
    }
    /// Tecla 10 das páginas 1 e 2: "Trocar modelo"/"Trocar IR" com NAM/IR selecionado, senão Digitar valor.
    fn tecla10(&self) -> Tecla {
        match self.arquivo_sel() {
            Some((_, _, ext)) => t("Trocar", if ext == "nbi" { "IR" } else { "modelo" }, Base::Controle, Sym::Nada, ARQ),
            None => PAG1[9],
        }
    }
    fn legenda_paginas(&self) -> [Tecla; 15] {
        match self.modo {
            Modo::Normal => {
                if self.pagina == 3 {
                    let mut l = [VAZIA; 15];
                    let v = self.plugins_da_cadeia();
                    for (j, &pos) in SLOTS3.iter().enumerate() {
                        if let Some(&ix) = v.get(self.grupo * N3 + j) {
                            if let Item::St(st, off) = &self.boards[self.b].items[ix] {
                                let nome = PLUG_NOMES[plug_idx(st)];
                                l[pos] = if *off {
                                    t(nome, "DESLIGADO", Base::Desliga, Sym::Nada, 0x606878)
                                } else {
                                    t(nome, "LIGADO", Base::Liga, Sym::Nada, EDIT)
                                };
                            }
                        }
                    }
                    l[10] = PAG1[10];
                    l[11] = PAG1[11];
                    l[13] = PAG1[13];
                    l[14] = PAG1[14];
                    l
                } else if self.pagina == 2 {
                    let mut l = PAG2;
                    l[4] = VAZIA; // a "Cadeia seguinte" saiu daqui: agora é a "Cadeia próxima" da tecla 13 (fixas)
                    // anterior/seguinte com o nome (e no D6 a cor) da cadeia de destino
                    let k = self.cadeia_do_no(self.cur);
                    if k > 0 {
                        l[2] = t(CAD_TXT[(k - 1).min(8)], "anterior", Base::Barras, Sym::Cima, self.cor_cadeia(k - 1));
                    }
                    l[9] = self.tecla10();
                    l
                } else if self.pagina == 4 {
                    let mut l = PAG4;
                    if self.fino {
                        l[3] = t("Passo", "normal", Base::Controle, Sym::Mais, VALOR);
                    }
                    l
                } else {
                    let mut l = PAG1;
                    l[4] = PAG1[12]; // Parâmetro abaixo (saiu da tecla 13)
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
                    l[9] = self.tecla10();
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
            Modo::MidiLista | Modo::MidiAcao | Modo::MidiEspera | Modo::MidiConfirma => {
                let mut l = [VAZIA; 15];
                l[0] = t("Aprender", "", Base::Controle, Sym::Nada, BOARD);
                l[2] = t("Item", "acima", Base::Nada, Sym::Cima, PARAM);
                l[5] = t("Apagar", "", Base::Nada, Sym::Menos, TIRA);
                l[6] = t("Voltar", "", Base::Nada, Sym::Esq, NEUTRO);
                l[10] = t("Voltar", "", Base::Nada, Sym::Esq, NEUTRO);
                l[7] = t("OK", "", Base::Nada, Sym::Visto, NEUTRO);
                l[8] = t("OK", "", Base::Nada, Sym::Dir, NEUTRO);
                l[12] = t("Item", "abaixo", Base::Nada, Sym::Baixo, PARAM);
                l[13] = t("OK", "", Base::Nada, Sym::Visto, NEUTRO);
                l[14] = PAG1[14];
                l
            }
            Modo::Texto(_) | Modo::Cmd | Modo::Numero | Modo::Erros => {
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
    /// Botões (knobs) do pedal: (rótulo, posição 0..1) dos parâmetros reais do plugin, e a linha do 1º parâmetro.
    fn knobs(&self, st: &Stage, max: usize) -> (Vec<(String, f32)>, usize) {
        let mut v = Vec::new();
        match st {
            Stage::Eq(e) => {
                let lf = |x: f32, a: f32, b: f32| clamp((ln(x) - ln(a)) / (ln(b) - ln(a)), 0.0, 1.0);
                v.push(("freq".to_string(), lf(e.freq.max(20.0), 20.0, 20000.0)));
                v.push(("ganho".to_string(), clamp((e.gain_db + 24.0) / 48.0, 0.0, 1.0)));
                v.push(("q".to_string(), lf(e.q.max(0.1), 0.1, 10.0)));
                v.truncate(max);
                (v, 1)
            }
            Stage::Plugin(p) => match rigpkg::known(&p.id) {
                Some(k) => {
                    for (nome, lo, hi, def) in k.params.iter().take(max) {
                        let x = valor_arg(p, nome, *def);
                        let f = if hi > lo { clamp((x - lo) / (hi - lo), 0.0, 1.0) } else { 0.0 };
                        v.push(((*nome).to_string(), f));
                    }
                    (v, k.assets.len())
                }
                None => {
                    // plugin fora do catálogo (de terceiros): os argumentos numéricos da linha viram botões; sem a
                    // faixa do parâmetro, o botão fica no valor (se estiver entre 0 e 1) ou no meio
                    for (nome, val) in p.args.iter().filter(|(_, v)| parse_f(v).is_some()).take(max) {
                        let x = parse_f(val).unwrap_or(0.5);
                        v.push((nome.clone(), if (0.0..=1.0).contains(&x) { x } else { 0.5 }));
                    }
                    (v, 0)
                }
            },
        }
    }
    /// Vista 2: os plugins como pedais numa pedaleira, com displays de 7 segmentos. Nada animado; os pedais ficam em
    /// cache (desenhados uma vez por mudança de plugin, estado ou valor) e a tela só é redesenhada quando há evento.
    /// Vista 2 com acabamento realista: displays de LED, carpete, caixas de entrada/saída, pedais (sprites com o
    /// corpo, os botões no ângulo do valor, o LED e a etiqueta, compostos uma vez e guardados), cabos curvos.
    /// Se as fileiras não cabem nem com os pedais pequenos, cai na pedaleira simples.
    fn pedaleira(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        let n = self.items_len();
        let cads = self.cadeias();
        let ncad = cads.len();
        let kcur = self.cadeia_do_no(self.cur);
        let y0 = self.topo + 4;
        let y1 = self.y_painel - 2;
        let area = y1 - y0;
        let maxn = cads.iter().map(|&(a, b)| b - a).max().unwrap_or(0).max(1) as i32;
        // (tamanho, largura, altura, vão, passo da fileira, escala, largura da caixa E/S)
        let gx = ("x", 288, 396, 34, 432, 1.2f32, 84);
        let gr = ("g", 240, 330, 28, 360, 1.0f32, 70);
        let pq = ("p", 112, 154, 16, 178, 112.0 / 240.0, 49);
        let cabe = |t: (&str, i32, i32, i32, i32, f32, i32)| {
            let xa = 24 + t.6 + 22;
            let xb = w - 24 - t.6 - 22;
            let por_fila = (xb - xa + t.3) / (t.1 + t.3);
            let marca = if t.0 != "p" { (22.0 * t.5) as i32 } else { 16 };
            4 + (ncad as i32 - 1) * t.4 + marca + t.2 + 4 <= area && por_fila >= 1 && (ncad == 1 || maxn <= por_fila || t.0 == "p")
        };
        let pq_linhas = |t: (&str, i32, i32, i32, i32, f32, i32)| {
            let marca = if t.0 != "p" { (22.0 * t.5) as i32 } else { 16 };
            (area - 4 - marca - t.2 - 4) / t.4 + 1
        };
        let t = if cabe(gx) && (maxn * (gx.1 + gx.3) - gx.3 <= w - 2 * (24 + gx.6 + 22)) {
            gx
        } else if cabe(gr) && (maxn * (gr.1 + gr.3) - gr.3 <= w - 2 * (24 + gr.6 + 22)) {
            gr
        } else if cabe(pq) {
            pq
        } else if pq_linhas(pq) >= 2 && pq.1 <= w {
            pq // não cabem todas as cadeias: mostra uma janela de fileiras (abaixo), em vez de cair na pedaleira simples
        } else {
            self.pedaleira_simples(g, w, h);
            return;
        };
        let (tam, pw, ph, gap, passo, e, cw) = t;
        // Janela de cadeias: se nem o menor tamanho comporta todas as fileiras, mostra só as que cabem, com a cadeia atual
        // dentro delas (a vista continua sendo a realista; a simples é outra vista).
        let marca0 = if tam != "p" { (22.0 * e) as i32 } else { 16 };
        let linhas_cabem = ((area - 4 - marca0 - ph - 4) / passo + 1).max(1) as usize;
        let (c0, nvis) = if ncad > linhas_cabem {
            let n = linhas_cabem;
            (kcur.saturating_sub(n / 2).min(ncad - n), n)
        } else {
            (0, ncad)
        };
        let tot_cad = ncad;
        let cads: Vec<(usize, usize)> = cads[c0..c0 + nvis].to_vec();
        let (ncad, kcur) = (nvis, kcur - c0);
        // centra a pedaleira na vertical (um terço da folga em cima), em vez de colá-la no cabeçalho
        let usado = 4 + (ncad as i32 - 1) * passo + (22.0 * e) as i32 + ph + (90.0 * e) as i32;
        let y0 = y0 + ((area - usado) / 3).max(0);
        let mut at = self.atlas.take().unwrap_or_else(Atlas::abre);

        // ---- displays de LED (fora: o cabeçalho novo mostra os mesmos números)
        if MOSTRADORES {
        let py = 108;
        let mut px = 24;
        let mut s = Text::<16>::new();
        let _ = write!(s, "{:02}", self.b + 1);
        px = painel_led(g, &mut at, px, py, &[("rvboard", "BOARD")], s.as_str(), 'v') + 8;
        let mut s = Text::<16>::new();
        let _ = write!(s, "{:02}", kcur + 1);
        px = painel_led(g, &mut at, px, py, &[("rvcadeia", "CADEIA")], s.as_str(), 'v') + 8;
        let (a0, b0) = cads[kcur];
        let mut s = Text::<16>::new();
        if self.cur >= 2 && self.cur < n + 2 && self.cur - 2 >= a0 && self.cur - 2 < b0 {
            let _ = write!(s, "{}/{}", self.cur - 2 - a0 + 1, b0 - a0);
        } else {
            s.push_str("-/-");
        }
        px = painel_led(g, &mut at, px, py, &[("rvplugin", "PLUGIN")], s.as_str(), 'v') + 8;
        let c = self.custo.get(self.b).copied().unwrap_or(0.0);
        let mut s = Text::<16>::new();
        let _ = write!(s, "{}", c as i32);
        px = painel_led(g, &mut at, px, py, &[("rvcusto", "CUSTO us (LIMITE 666)")], s.as_str(), 'a') + 8;
        let linhas = self.linhas();
        let (rot, val) = linhas.get(self.row).cloned().unwrap_or_default();
        let num: String = val.chars().filter(|c| c.is_ascii_digit() || *c == '-' || *c == '.').collect();
        let ok = !num.is_empty() && parse_f(&num).is_some() && val.trim().len() == num.len();
        let mut s = Text::<16>::new();
        if ok {
            for ch in num.chars().take(9) {
                let _ = s.write_char(ch);
            }
        } else {
            s.push_str("----");
        }
        let mut rp = Text::<40>::new();
        let _ = write!(rp, "rp{}", rot);
        let mut rt = Text::<40>::new();
        let _ = write!(rt, " {}", rot);
        let fim = painel_led(g, &mut at, px, py, &[("rvvalor", "VALOR"), (rp.as_str(), rt.as_str())], s.as_str(), 'a');
        if !ok {
            let mut vv = Text::<48>::new();
            vv.push_str(&val);
            g.text(fim + 6, py + 20, 2, vv.as_str(), 0xFFB000, TRANSPARENT);
        }
        }

        // ---- palco: luz de recorte suave atrás dos pedais e chão que escurece para baixo, sobre o fundo
        // atmosférico; calculado uma vez por tamanho (depois só cópia de linhas)
        {
            let fy0 = y0 - 10;
            let fy1 = h.min(y1 + 40);
            let ok = matches!(&self.palco, Some((pw0, a0, b0, _)) if *pw0 == w && *a0 == fy0 && *b0 == fy1);
            let buf = g.buffer();
            if !ok {
                let mut px = Vec::with_capacity((w * (fy1 - fy0)) as usize);
                let (cx, cy) = (w as f32 * 0.5, fy0 as f32 + (fy1 - fy0) as f32 * 0.42);
                let (rx, ry) = (w as f32 * 0.46, (fy1 - fy0) as f32 * 0.62);
                for y in fy0..fy1 {
                    let dy = (y as f32 - cy) / ry;
                    let borda = ((y - fy0) as f32 / 60.0).min(1.0); // entra suave a partir do cabeçalho
                    for x in 0..w {
                        let o = buf[(y * w + x) as usize];
                        let dx = (x as f32 - cx) / rx;
                        let d2 = dx * dx + dy * dy;
                        let l = (1.0 - d2).max(0.0);
                        let l = l * l * borda; // pico 1 no centro
                        // luz quente-neutra somada; fora do foco, escurece um pouco (contraste de estúdio)
                        let k = l * 0.20 - (1.0 - l) * 0.18 * borda;
                        let canal = |c: u32, t: f32| -> u32 {
                            let v = c as f32 + if k > 0.0 { (t - c as f32) * k * 0.55 } else { c as f32 * k };
                            v.clamp(0.0, 255.0) as u32
                        };
                        let r = canal((o >> 16) & 255, 70.0);
                        let gg = canal((o >> 8) & 255, 78.0);
                        let bb = canal(o & 255, 110.0);
                        px.push((r << 16) | (gg << 8) | bb);
                    }
                }
                self.palco = Some((w, fy0, fy1, px));
            }
            if let Some((_, a0, _, px)) = &self.palco {
                let n = px.len();
                let o0 = (*a0 * w) as usize;
                buf[o0..o0 + n].copy_from_slice(px);
            }
        }

        let marca = if tam != "p" { (22.0 * e) as i32 } else { 16 };
        let topo = |k: usize| y0 + 4 + k as i32 * passo + marca;
        let jy_de = |k: usize| topo(k) + (99.0 * e) as i32;
        let xa = 24 + cw + 22;
        let xb = w - 24 - cw - 22;
        let cap = (((xb - xa + gap) / (pw + gap)) as usize).max(1);
        // caixas de entrada e saída: a tomada fica um pouco abaixo da altura dos plugues da 1ª fileira
        let ch = (130.0 * if tam != "p" { e } else { 0.7 }) as i32;
        let jack_y = jy_de(0) + 30;
        let cx_ent = 24;
        let cx_sai = w - 24 - cw;
        let caixa_y = jack_y - ch * 55 / 100;
        let mut nm = Text::<24>::new();
        let _ = write!(nm, "entrada{}", tam);
        if let Some(im) = at.pega(nm.as_str()) {
            poe(g, im, cx_ent, caixa_y);
        }
        let mut nm = Text::<24>::new();
        let _ = write!(nm, "saida{}", tam);
        if let Some(im) = at.pega(nm.as_str()) {
            poe(g, im, cx_sai, caixa_y);
        }
        let (ent_j, sai_j) = ((cx_ent + cw / 2) as f32, (cx_sai + cw / 2) as f32);
        let mut cabos: Vec<[(f32, f32); 4]> = Vec::new();
        let mut plugs: Vec<(bool, i32, i32)> = Vec::new(); // (true = plugue à direita do pedal, x, y)
        let mut halo_em: Option<(i32, i32)> = None;
        let mut setas: Vec<(i32, i32, bool)> = Vec::new();
        let pb = (if tam != "p" { 9.0 * e } else { 4.0 }) as f32; // saída do cabo abaixo do centro do plugue

        {
            // fundo de cada cadeia na cor dela, atrás da fileira (rótulo + pedais)
            let mut sb = ui::Sup { b: g.buffer(), w, h };
            for k in 0..ncad {
                let (ft, fb) = fundo_cadeia(self.cor_cadeia(c0 + k), k == kcur);
                sb.painel(12, topo(k) - marca - 2, w - 24, marca + ph + 6, 12, ft, fb, 255);
            }
        }
        for (k, &(a, bfim)) in cads.iter().enumerate() {
            let ty = topo(k);
            let jy = jy_de(k) as f32;
            if ncad > 1 {
                let mut nr = Text::<8>::new();
                let _ = write!(nr, "{}{}", if k == kcur { "rk" } else { "rc" }, c0 + k + 1);
                if let Some(im) = at.pega(nr.as_str()) {
                    poe(g, im, 24, ty + ph - 14);
                }
            }
            let ix: Vec<usize> = (a..bfim).collect();
            let mut ini = 0usize;
            if ix.len() > cap {
                if let Some(p) = ix.iter().position(|&i| i + 2 == self.cur) {
                    ini = (p + 1).saturating_sub(cap).min(ix.len() - cap);
                }
            }
            let fimj = (ini + cap).min(ix.len());
            if ix.is_empty() {
                if let Some(im) = at.pega("rvazia") {
                    poe(g, im, xa + 8, ty + ph / 2 - im.h / 2);
                }
                if self.cur == a + 1 {
                    halo_em = Some((xa, ty));
                }
                cabos.push([(ent_j, jack_y as f32), (ent_j, jack_y as f32 + 60.0), (xa as f32 - 20.0, jy + 60.0), (xa as f32, jy)]);
                continue;
            }
            if ini > 0 {
                setas.push((xa - 20, jy as i32, false));
            }
            if fimj < ix.len() {
                setas.push((xb + 6, jy as i32, true));
            }
            let mut x_ult = xa;
            for (j, &i) in ix[ini..fimj].iter().enumerate() {
                let x = xa + j as i32 * (pw + gap);
                x_ult = x;
                let Item::St(st, off) = &self.boards[self.b].items[i] else { continue };
                let off = *off;
                let (ks, off_row) = self.knobs(st, 6);
                // plugin sem pedal próprio: um dos genéricos (pelo número de botões e pela categoria), se o pacote
                // tiver; o nome, a categoria, os rótulos e o display são escritos depois, nas faixas reservadas
                let mut pi = plug_idx(st);
                let mut generico_de = None;
                if let (13, Stage::Plugin(p)) = (pi, &*st) {
                    let (cat, disp) = categoria(&p.id);
                    if let Some(k) = generico(ks.len(), disp) {
                        let mut nm = Text::<16>::new();
                        let _ = write!(nm, "pedal{}{}", GENERICOS[k].0, tam);
                        if at.garante(nm.as_str()).is_some() {
                            pi = GENERICOS[k].0;
                            generico_de = Some((k, cat, disp));
                        }
                    }
                }
                let sel = self.cur == i + 2;
                let selk = if sel && self.row >= off_row { Some(self.row - off_row) } else { None };
                let quadros: Vec<u8> = ks.iter().map(|(_, f)| (f.clamp(0.0, 1.0) * 63.0 + 0.5) as u8).collect();
                let mut hsh: u64 = 0xcbf2_9ce4_8422_2325;
                let mut vals: Vec<u64> = alloc::vec![pi as u64, off as u64, tam.as_bytes()[0] as u64, selk.map(|x| x as u64 + 1).unwrap_or(0)];
                vals.extend(quadros.iter().map(|&q| q as u64));
                for v in vals {
                    hsh ^= v;
                    hsh = hsh.wrapping_mul(0x100_0000_01b3);
                }
                if !self.cache_p.iter().any(|(k2, _)| *k2 == hsh) {
                    if let Some(sp) = monta_pedal(&mut at, tam, pi, off, e, &quadros, selk) {
                        if self.cache_p.len() >= MAX_SPRITES {
                            self.cache_p.remove(0);
                        }
                        self.cache_p.push((hsh, sp));
                    }
                }
                if let Some((_, sp)) = self.cache_p.iter().find(|(k2, _)| *k2 == hsh) {
                    poe(g, sp, x, ty);
                }
                if let (Some((k, cat, disp)), Stage::Plugin(p)) = (generico_de, &*st) {
                    textos_generico(g, ui, w, h, x, ty, e, k, p, cat, disp, &ks, selk, off);
                }
                if sel {
                    halo_em = Some((x, ty));
                }
                // cabo entre este pedal e o próximo: sai por baixo dos dois plugues, em U
                if j + 1 < fimj - ini {
                    let xs = (x + pw) as f32 + 6.0;
                    let xe = (x + pw + gap) as f32 - 6.0;
                    cabos.push([(xs, jy + pb), (xs + 2.0, jy + 70.0 * e), (xe - 2.0, jy + 70.0 * e), (xe, jy + pb)]);
                }
                plugs.push((false, x, jy as i32));
                plugs.push((true, x + pw, jy as i32));
            }
            // entrada -> 1º pedal e último pedal -> saída (as fileiras paralelas saem e voltam às mesmas caixas)
            let xi = xa as f32 - 6.0;
            let queda = 40.0 + (jy - jack_y as f32).max(0.0) * 0.5;
            cabos.push([(ent_j, jack_y as f32), (ent_j, jack_y as f32 + queda), (xi - 30.0, jy + 70.0 * e), (xi, jy + pb)]);
            let xf = (x_ult + pw) as f32 + 6.0;
            cabos.push([(xf, jy + pb), (xf + 30.0, jy + 70.0 * e), (sai_j, jack_y as f32 + queda), (sai_j, jack_y as f32)]);
        }
        for c in &cabos {
            cabo_curvo(g, &mut at, tam, *c);
        }
        for &(dir, x, y) in &plugs {
            let mut nm = Text::<16>::new();
            let _ = write!(nm, "{}{}", if dir { "plugd" } else { "pluge" }, tam);
            if let Some(im) = at.pega(nm.as_str()) {
                poe(g, im, x, y);
            }
        }
        let mut nm = Text::<16>::new();
        let _ = write!(nm, "plugtopo{}", tam);
        if let Some(im) = at.pega(nm.as_str()) {
            poe(g, im, ent_j as i32, jack_y);
            poe(g, im, sai_j as i32, jack_y);
        }
        if ncad > 1 {
            if let Some(im) = at.pega("rsoma") {
                poe(g, im, cx_sai + cw / 2 - im.w / 2, caixa_y + ch + 10);
            }
        }
        for &(x, y, dir) in &setas {
            g.text(x, y - 12, 3, if dir { ">" } else { "<" }, 0xFFD54A, TRANSPARENT);
        }
        if let Some((x, y)) = halo_em {
            let mut nm = Text::<16>::new();
            let _ = write!(nm, "halo{}", tam);
            if let Some(im) = at.pega(nm.as_str()) {
                poe(g, im, x, y);
            }
        }
        // entrada / saída selecionadas
        for (sel, cx) in [(self.cur == 1, cx_ent), (self.cur == n + 2, cx_sai)] {
            if sel {
                for e2 in 0..3 {
                    g.rect(cx - 4 - e2, caixa_y - 4 - e2, cw + 8 + 2 * e2, ch + 8 + 2 * e2, if e2 < 1 { 0xFFFFFF } else { 0xFFD54A });
                }
            }
        }
        if tot_cad > nvis {
            let mut tx = Text::<48>::new();
            let _ = write!(tx, "cadeias {} a {} de {}", c0 + 1, c0 + nvis, tot_cad);
            g.text(w / 2 - 70, self.topo - 8, 1, tx.as_str(), 0xFFFFFF, TRANSPARENT);
        }
        self.atlas = Some(at);
    }
    /// Pedaleira simples (desenhada com primitivas): só quando as fileiras não cabem com os sprites.
    fn pedaleira_simples(&mut self, g: &mut Gfx, w: i32, _h: i32) {
        let n = self.items_len();
        let cads = self.cadeias();
        let ncad = cads.len();
        let kcur = self.cadeia_do_no(self.cur);
        // ---- displays (fora: o cabeçalho novo mostra os mesmos números)
        if MOSTRADORES {
        let py = 118;
        let mut px = 24;
        let mut t = Text::<16>::new();
        let _ = write!(t, "{:02}", self.b + 1);
        px = painel(g, px, py, "BOARD", t.as_str(), true) + 10;
        let mut t = Text::<16>::new();
        let _ = write!(t, "{:02}", kcur + 1);
        px = painel(g, px, py, "CADEIA", t.as_str(), true) + 10;
        let (a0, b0) = cads[kcur];
        let mut t = Text::<16>::new();
        if self.cur >= 2 && self.cur < n + 2 && self.cur - 2 >= a0 && self.cur - 2 < b0 {
            let _ = write!(t, "{}/{}", self.cur - 2 - a0 + 1, b0 - a0);
        } else {
            t.push_str("-/-");
        }
        px = painel(g, px, py, "PLUGIN", t.as_str(), true) + 10;
        let c = self.custo.get(self.b).copied().unwrap_or(0.0);
        let mut t = Text::<16>::new();
        let _ = write!(t, "{}", c as i32);
        px = painel(g, px, py, "CUSTO US (LIMITE 666)", t.as_str(), false) + 10;
        let linhas = self.linhas();
        let (rot, val) = linhas.get(self.row).cloned().unwrap_or_default();
        let num: String = val.chars().filter(|c| c.is_ascii_digit() || *c == '-' || *c == '.').collect();
        let ok = !num.is_empty() && parse_f(&num).is_some() && val.trim().len() == num.len();
        let mut lab = Text::<40>::new();
        let _ = write!(lab, "VALOR: {}", rot);
        let mut t = Text::<16>::new();
        if ok {
            for ch in num.chars().take(8) {
                let _ = t.write_char(ch);
            }
        } else {
            t.push_str("----");
        }
        let fim = painel(g, px, py, lab.as_str(), t.as_str(), false);
        if !ok {
            let mut vv = Text::<48>::new();
            vv.push_str(&val);
            g.text(fim + 10, py + 22, 2, vv.as_str(), 0xFFB000, TRANSPARENT);
        }
        }

        // ---- a pedaleira: placa com chanfro e trilhos, uma fileira por cadeia
        let y0 = self.topo + 12;
        let area = (self.y_painel - 8) - y0;
        g.fill_rect(16, y0, w - 32, area, 0x1C1E23);
        for e in 0..2 {
            g.line(16, y0 + e, w - 17, y0 + e, 0x4A4F58);
            g.line(16, y0 + area - 1 - e, w - 17, y0 + area - 1 - e, 0x08090B);
        }
        let gapv = 10;
        let rowh = (area - 12 - gapv * (ncad as i32 - 1)) / ncad as i32;
        let mut ph = (rowh - 14).min(232).max(40);
        let xa = 16 + 84;
        let xb = w - 16 - 84;
        let gaph = 22;
        let mut pw = (ph * 3 / 4).max(36);
        let maxn = cads.iter().map(|&(a, b)| b - a).max().unwrap_or(0).max(1) as i32;
        let cabe = (xb - xa + gaph) / maxn - gaph;
        if pw > cabe && cabe >= 90 {
            pw = cabe;
            ph = ph.min(pw * 4 / 3);
        } else if pw > cabe {
            pw = pw.min(140);
        }
        let cap = (((xb - xa + gaph) / (pw + gaph)) as usize).max(1);
        let jy0 = y0 + 6 + 4 + ph * 30 / 100;
        let ent_x = 26 + 46;
        let sai_x = w - 26 - 46;
        // entrada e saída (jacks)
        jack(g, 26, jy0, "ENTRADA", self.cur == 1);
        jack(g, sai_x, jy0, "SAÍDA", self.cur == n + 2);
        for (k, &(a, bfim)) in cads.iter().enumerate() {
            let ry = y0 + 6 + k as i32 * (rowh + gapv);
            let ty = ry + 4;
            let jy = ty + ph * 30 / 100;
            g.fill_rect(xa - 12, ry, xb - xa + 24, ph + 14, fundo_cadeia(self.cor_cadeia(k), k == kcur).0);
            g.line(xa - 12, ry, xb + 11, ry, 0x40454E);
            if ncad > 1 {
                let mut lt = Text::<24>::new();
                let _ = write!(lt, "CADEIA {}", k + 1);
                g.text(20, jy + 22, 1, lt.as_str(), texto_sobre(self.cor_cadeia(k)), TRANSPARENT);
                if k == kcur {
                    g.rect(xa - 13, ry - 1, xb - xa + 26, ph + 16, 0xFFD54A);
                }
            }
            // cabos: entrada -> 1º pedal, último -> saída (fileiras paralelas: mesma entrada, saídas somadas)
            if k > 0 {
                cabo(g, ent_x + 10, jy0, ent_x + 10, jy);
                cabo(g, sai_x - 10, jy0, sai_x - 10, jy);
            }
            let ix: Vec<usize> = (a..bfim).collect();
            let mut ini = 0usize;
            if ix.len() > cap {
                if let Some(p) = ix.iter().position(|&i| i + 2 == self.cur) {
                    ini = (p + 1).saturating_sub(cap).min(ix.len() - cap);
                }
            }
            let fimj = (ini + cap).min(ix.len());
            let mut prev_x = if k > 0 { ent_x + 10 } else { ent_x };
            if ix.is_empty() {
                // cadeia vazia: lugar do pedal tracejado
                let x = xa;
                let mut d = 0;
                while d < pw {
                    g.line(x + d, ty, x + (d + 6).min(pw), ty, DIM);
                    g.line(x + d, ty + ph, x + (d + 6).min(pw), ty + ph, DIM);
                    d += 12;
                }
                g.line(x, ty, x, ty + ph, DIM);
                g.line(x + pw, ty, x + pw, ty + ph, DIM);
                g.text(x + 6, ty + ph / 2 - 8, 1, "CADEIA VAZIA", DIM, TRANSPARENT);
                if self.cur == a + 1 {
                    halo(g, x, ty, pw, ph);
                }
                cabo(g, prev_x, jy, x, jy);
                prev_x = x + pw;
            }
            for (j, &i) in ix[ini..fimj].iter().enumerate() {
                let x = xa + j as i32 * (pw + gaph);
                cabo(g, prev_x, jy, x, jy);
                prev_x = x + pw;
                if let Item::St(st, off) = &self.boards[self.b].items[i] {
                    let off = *off;
                    let pi = plug_idx(st);
                    let nome: String = match st {
                        Stage::Eq(_) => "EQ".to_string(),
                        Stage::Plugin(p) => curto(&p.id).to_ascii_uppercase(),
                    };
                    let maxk = if ph >= 180 { 6 } else { 3 };
                    let (ks, off_row) = self.knobs(st, maxk);
                    let sel = self.cur == i + 2;
                    let selk = if sel && self.row >= off_row { Some(self.row - off_row) } else { None };
                    // chave do cache: plugin, estado, tamanho, valores e o botão selecionado
                    let mut hsh: u64 = 0xcbf2_9ce4_8422_2325;
                    let mut vals: Vec<u64> = alloc::vec![pi as u64, off as u64, pw as u64, ph as u64, selk.map(|x| x as u64 + 1).unwrap_or(0)];
                    for (_, f) in &ks {
                        vals.push((f * 1000.0) as u64);
                    }
                    for b in nome.bytes() {
                        vals.push(b as u64);
                    }
                    for v in vals {
                        hsh ^= v;
                        hsh = hsh.wrapping_mul(0x100_0000_01b3);
                    }
                    let key = hsh;
                    let (cw, ch) = (pw + 7, ph + 7);
                    if let Some(sp) = self.cache.iter().find(|s| s.key == key) {
                        g.blit(x, ty, sp.w, sp.h, &sp.px);
                    } else {
                        let lab: Vec<(&str, f32)> = ks.iter().map(|(a, b)| (a.as_str(), *b)).collect();
                        pedal(g, x, ty, pw, ph, PLUG_COR[pi], !off, &nome, &lab, selk);
                        let sw = g.width as i32;
                        let sh = g.height as i32;
                        if x >= 0 && ty >= 0 && x + cw <= sw && ty + ch <= sh {
                            let buf = g.buffer();
                            let mut pxs = Vec::with_capacity((cw * ch) as usize);
                            for yy in 0..ch {
                                let o = ((ty + yy) * sw + x) as usize;
                                pxs.extend_from_slice(&buf[o..o + cw as usize]);
                            }
                            if self.cache.len() >= MAX_SPRITES {
                                self.cache.remove(0);
                            }
                            self.cache.push(Sprite { key, w: cw, h: ch, px: pxs });
                        }
                    }
                    if sel {
                        halo(g, x, ty, pw, ph);
                    }
                }
            }
            cabo(g, prev_x, jy, if k > 0 { sai_x - 10 } else { sai_x }, jy);
            if ini > 0 {
                g.text(xa - 10, jy - 8, 2, "<", 0xFFD54A, TRANSPARENT);
            }
            if fimj < ix.len() {
                g.text(xb + 2, jy - 8, 2, ">", 0xFFD54A, TRANSPARENT);
            }
        }
        if ncad > 1 {
            g.text(sai_x - 30, jy0 + 22, 1, "soma / K", DIM, TRANSPARENT);
        }
    }
    // ---- MIDI (modo OFFLINE: só edita as linhas `midi` do rig.txt; o rig parado, a fila MIDI é só deste app)
    fn abre_midi(&mut self) {
        self.midi_sel = self.midi_sel.min(self.base.midi.len());
        self.modo = Modo::MidiLista;
    }
    /// Ações possíveis para um mapeamento novo: as do rig.txt, e o parâmetro selecionado na tela (se houver).
    fn acoes_midi(&self) -> Vec<(String, MidiAction)> {
        let mut v = Vec::new();
        v.push(("board seguinte".to_string(), MidiAction::Next));
        v.push(("board anterior".to_string(), MidiAction::Prev));
        v.push(("mudo (liga/desliga)".to_string(), MidiAction::Mute));
        v.push((format!("ir para o board {} ({})", self.b + 1, self.boards[self.b].name), MidiAction::Board(self.b as u16 + 1)));
        v.push(("volume de saida, -60 a 6 dB (so CC)".to_string(), MidiAction::Volume { min_db: -60.0, max_db: 6.0 }));
        v.push(("ganho de entrada, -24 a 24 dB (so CC)".to_string(), MidiAction::InGain { min_db: -24.0, max_db: 24.0 }));
        let n = self.items_len();
        if self.cur >= 2 && self.cur < n + 2 {
            if let Item::St(Stage::Plugin(pl), _) = &self.boards[self.b].items[self.cur - 2] {
                if let Some(k) = rigpkg::known(&pl.id) {
                    if let Some((nome, lo, hi, _)) = self.row.checked_sub(k.assets.len()).and_then(|r| k.params.get(r)) {
                        // instância: conta as do mesmo plugin LIGADAS antes desta no board (as desligadas não vão ao rig.txt)
                        let nth = 1 + self.boards[self.b].items[..self.cur - 2]
                            .iter()
                            .filter(|it| matches!(it, Item::St(Stage::Plugin(q), false) if q.id == pl.id))
                            .count() as u8;
                        v.push((
                            format!("parametro {} de {}{} (so CC)", nome, pl.id, if nth > 1 { format!(":{nth}") } else { String::new() }),
                            MidiAction::Param { plugin: pl.id.clone(), nth, name: (*nome).to_string(), min: *lo, max: *hi },
                        ));
                    }
                }
            }
        }
        v
    }
    fn gatilho_txt(t: &MidiTrigger) -> String {
        match t {
            MidiTrigger::Cc(n) => format!("cc {n}"),
            MidiTrigger::Note(n) => format!("note {n}"),
            MidiTrigger::Program => "pc".to_string(),
        }
    }
    /// A linha exatamente como vai ao rig.txt.
    fn linha_midi(m: &MidiMap) -> String {
        let act = match &m.action {
            MidiAction::Next => "next".to_string(),
            MidiAction::Prev => "prev".to_string(),
            MidiAction::Mute => "mute".to_string(),
            MidiAction::Board(0) => "board".to_string(),
            MidiAction::Board(n) => format!("board {n}"),
            MidiAction::Volume { min_db, max_db } => format!("volume {} {}", fnum(*min_db), fnum(*max_db)),
            MidiAction::InGain { min_db, max_db } => format!("in_gain {} {}", fnum(*min_db), fnum(*max_db)),
            MidiAction::Param { plugin, nth, name, min, max } => {
                let id = if *nth == 1 { plugin.clone() } else { format!("{plugin}:{nth}") };
                format!("param {id} {name} {} {}", fnum(*min), fnum(*max))
            }
        };
        format!("midi {} {}", Self::gatilho_txt(&m.trigger), act)
    }
    fn so_cc(a: &MidiAction) -> bool {
        matches!(a, MidiAction::Volume { .. } | MidiAction::InGain { .. } | MidiAction::Param { .. })
    }
    /// Começa o APRENDER: espera a 1ª mensagem MIDI por 10 s.
    fn aprende(&mut self) {
        self.midi_cap = None;
        self.midi_desde = ulib::uptime_ms();
        self.midi_seg = 10;
        self.modo = Modo::MidiEspera;
    }
    /// Uma mensagem MIDI (do driver ou do :midi-teste): atualiza a faixa "último MIDI" e, no APRENDER, captura.
    fn recebe_midi(&mut self, st: u8, d1: u8, d2: u8) {
        self.redesenha = true;
        self.midi_ult = Some((st, d1, d2));
        if self.modo != Modo::MidiEspera {
            return;
        }
        let cap = match st & 0xF0 {
            0xB0 => Some((MidiTrigger::Cc(d1), d2)),
            0x90 if d2 > 0 => Some((MidiTrigger::Note(d1), d2)),
            0xC0 => Some((MidiTrigger::Program, d1)),
            _ => None, // note-off e o resto: continua esperando
        };
        if let Some(c) = cap {
            self.midi_cap = Some(c);
            self.modo = Modo::MidiConfirma;
        }
    }
    /// A ação escolhida para o que o APRENDER pegou (PC só escolhe board: `midi pc board`).
    fn acao_capturada(&self) -> Option<MidiAction> {
        let (t, _) = self.midi_cap.as_ref()?;
        if *t == MidiTrigger::Program {
            return Some(MidiAction::Board(0));
        }
        match self.midi_edita {
            Some(i) if self.midi_acao == usize::MAX => self.base.midi.get(i).map(|m| m.action.clone()),
            _ => self.acoes_midi().get(self.midi_acao).map(|a| a.1.clone()),
        }
    }
    /// Índice do mapeamento que já usa o gatilho (fora o que está em edição).
    fn conflito_midi(&self, t: &MidiTrigger) -> Option<usize> {
        self.base.midi.iter().enumerate().position(|(i, m)| m.trigger == *t && Some(i) != self.midi_edita)
    }
    /// Enter na confirmação: grava a linha (substituindo o conflito, se houver).
    fn grava_midi(&mut self) {
        let Some((t, _)) = self.midi_cap.clone() else { return };
        let Some(a) = self.acao_capturada() else { return };
        if t != MidiTrigger::Program && Self::so_cc(&a) && !matches!(t, MidiTrigger::Cc(_)) {
            self.avisa("Volume, ganho e parametro so com CC (um botao/pedal continuo): mande um CC");
            self.aprende();
            return;
        }
        let conf = self.conflito_midi(&t);
        let ed = self.midi_edita;
        if ed.is_none() && conf.is_none() && self.base.midi.len() >= rigpkg::MAX_MIDI {
            self.avisa("O rig.txt ja tem o maximo de mapeamentos MIDI");
            self.modo = Modo::MidiLista;
            return;
        }
        let m = MidiMap { trigger: t, action: a, line: 0 };
        let linha = Self::linha_midi(&m);
        self.aplica(|me| {
            let mut alvo = ed;
            if let Some(c) = conf {
                me.base.midi[c] = m.clone();
                if let Some(e) = alvo {
                    me.base.midi.remove(e);
                    alvo = None;
                }
                me.midi_sel = if ed.map_or(false, |e| e < c) { c - 1 } else { c };
            }
            if conf.is_none() {
                match alvo {
                    Some(e) => {
                        me.base.midi[e] = m.clone();
                        me.midi_sel = e;
                    }
                    None => {
                        me.base.midi.push(m.clone());
                        me.midi_sel = me.base.midi.len() - 1;
                    }
                }
            }
        });
        self.revalida();
        self.midi_edita = None;
        self.modo = Modo::MidiLista;
        self.avisa(&format!("{}{}", if conf.is_some() { "Substituido: " } else { "Gravado no rascunho: " }, linha));
    }
    /// Teclas dos diálogos MIDI (o teclado e o D6 chegam aqui).
    fn tecla_midi(&mut self, c: u8) {
        let nl = self.base.midi.len();
        match self.modo {
            Modo::MidiLista => match c {
                0x1B | b'q' => self.modo = Modo::Normal,
                KEY_UP => self.midi_sel = (self.midi_sel + nl) % (nl + 1),
                KEY_DOWN => self.midi_sel = (self.midi_sel + 1) % (nl + 1),
                b'\n' | b'\r' => {
                    // Enter: na linha "nova", escolhe a ação e aprende; num mapeamento, troca a ação (mantém o gatilho)
                    self.midi_edita = (self.midi_sel < nl).then_some(self.midi_sel);
                    self.midi_acao = 0;
                    self.modo = Modo::MidiAcao;
                }
                b'a' => {
                    // aprender de novo o gatilho do mapeamento selecionado (mantém a ação)
                    if self.midi_sel < nl {
                        self.midi_edita = Some(self.midi_sel);
                        self.midi_acao = usize::MAX;
                        self.aprende();
                    } else {
                        self.midi_edita = None;
                        self.midi_acao = 0;
                        self.modo = Modo::MidiAcao;
                    }
                }
                b'd' | KEY_DEL => {
                    if self.midi_sel < nl {
                        let i = self.midi_sel;
                        let l = Self::linha_midi(&self.base.midi[i]);
                        self.aplica(|me| {
                            me.base.midi.remove(i);
                        });
                        self.revalida();
                        self.midi_sel = self.midi_sel.min(self.base.midi.len());
                        self.avisa(&format!("Apagado: {l}"));
                    }
                }
                b'u' | 0x1A => self.desfaz(),
                0x12 | 0x19 => self.refaz(),
                _ => {}
            },
            Modo::MidiAcao => {
                let q = self.acoes_midi().len();
                match c {
                    0x1B => self.modo = Modo::MidiLista,
                    KEY_UP => self.midi_acao = (self.midi_acao + q - 1) % q,
                    KEY_DOWN => self.midi_acao = (self.midi_acao + 1) % q,
                    b'\n' | b'\r' | b'a' => match self.midi_edita {
                        Some(i) if c != b'a' => {
                            // troca só a ação: o gatilho continua o mesmo
                            let t = self.base.midi[i].trigger.clone();
                            self.midi_cap = Some((t, 0));
                            self.grava_midi();
                        }
                        _ => self.aprende(),
                    },
                    _ => {}
                }
            }
            Modo::MidiEspera => {
                if c == 0x1B {
                    self.modo = Modo::MidiLista;
                    self.avisa("APRENDER cancelado");
                }
            }
            Modo::MidiConfirma => match c {
                0x1B => {
                    self.modo = Modo::MidiLista;
                    self.avisa("Nada gravado");
                }
                b'\n' | b'\r' => self.grava_midi(),
                b'a' => self.aprende(),
                _ => {}
            },
            _ => {}
        }
    }
    fn desc_midi(st: u8, d1: u8, d2: u8) -> String {
        match st & 0xF0 {
            0xB0 => format!("CC {d1} = {d2} (canal {})", (st & 15) + 1),
            0x90 if d2 > 0 => format!("nota {d1} vel {d2} (canal {})", (st & 15) + 1),
            0x80 | 0x90 => format!("nota {d1} solta (canal {})", (st & 15) + 1),
            0xC0 => format!("PC {d1} (canal {})", (st & 15) + 1),
            _ => format!("{st:02X} {d1} {d2}"),
        }
    }
    /// Janela dos diálogos MIDI (lista, ação, APRENDER, confirmação).
    fn desenha_midi(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let (pw, ph) = ((w - p(80)).min(p(1100)), (h - p(200)).min(p(520)));
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        let (tit, dica) = match self.modo {
            Modo::MidiLista => ("MIDI do rig.txt", "Enter troca a ação · a aprende · d apaga · Esc fecha"),
            Modo::MidiAcao => ("Ação do mapeamento", "↑ ↓ escolhe · Enter confirma · Esc volta"),
            Modo::MidiEspera => ("Aprender", "mexa no controle MIDI · Esc cancela"),
            _ => ("Aprender: chegou", "Enter grava · a aprende de novo · Esc cancela"),
        };
        ui.texto(s.b, w, h, px + p(22), py + p(14), Est::Titulo, tit, ui::T1, 0);
        ui.texto_d(s.b, w, h, px + pw - p(22), py + p(22), Est::Mini, dica, ui::T3, 0);
        let rowh = p(30);
        let y0 = py + p(62);
        let linha = |s: &mut ui::Sup, ui: &mut ui::Ui, i: i32, sel: bool, t: &str, cor: u32| {
            let y = y0 + i * rowh;
            if sel {
                s.painel(px + p(12), y, pw - p(24), rowh - p(2), p(7), 0x24375C, 0x1B2B4A, 255);
                s.caixa(px + p(12), y + p(6), p(3), rowh - p(14), ui::AC, 255);
            }
            let tt = corta(ui, Est::Corpo, t, pw - p(60));
            ui.texto(s.b, w, h, px + p(28), y + p(5), Est::Corpo, &tt, cor, 0);
        };
        match self.modo {
            Modo::MidiLista => {
                let nl = self.base.midi.len();
                let cab = ((ph - p(80)) / rowh).max(1) as usize;
                let ini = (self.midi_sel + 1).saturating_sub(cab);
                for (k, i) in (ini..=nl).take(cab).enumerate() {
                    let sel = i == self.midi_sel;
                    if i < nl {
                        let m = &self.base.midi[i];
                        let erro = self.issues.iter().any(|(sv, _, t)| *sv == Severity::Error && t.starts_with("midi") && (m.line == 0 || t.contains(&Self::gatilho_txt(&m.trigger))));
                        let l = Self::linha_midi(m);
                        linha(&mut s, ui, k as i32, sel, &l, if erro { ui::ERRO } else if sel { ui::T1 } else { ui::T2 });
                    } else {
                        linha(&mut s, ui, k as i32, sel, "+  mapeamento novo", ui::ON);
                    }
                }
            }
            Modo::MidiAcao => {
                for (i, (t, _)) in self.acoes_midi().iter().enumerate() {
                    let sel = i == self.midi_acao;
                    linha(&mut s, ui, i as i32, sel, t, if sel { ui::T1 } else { ui::T2 });
                }
            }
            Modo::MidiEspera => {
                let falta = 10u64.saturating_sub((ulib::uptime_ms().saturating_sub(self.midi_desde)) / 1000);
                // anel de contagem regressiva e o texto grande
                let (cx, cy) = ((px + p(90)) as f32, (py + p(150)) as f32);
                s.anel(cx, cy, p(40) as f32, 5.0 * ui.k(), falta as f32 / 10.0, ui::AC, 0x2A3349);
                let mut t = Text::<8>::new();
                let _ = write!(t, "{falta}");
                let lt = ui.largura(Est::Grande, t.as_str(), 0);
                let (lh, _) = ui.metricas(Est::Grande);
                ui.texto(s.b, w, h, cx as i32 - lt / 2, cy as i32 - lh / 2, Est::Grande, t.as_str(), ui::T1, 0);
                ui.texto(s.b, w, h, px + p(160), py + p(118), Est::Titulo, "Aguardando MIDI…", ui::T1, 0);
                ui.texto(s.b, w, h, px + p(160), py + p(158), Est::Corpo, "CC, nota ou PC: vale o primeiro que chegar (nota solta é ignorada)", ui::T2, 0);
                let a = match self.midi_edita {
                    Some(i) if self.midi_acao == usize::MAX => self.base.midi.get(i).map(|m| Self::linha_midi(m)).unwrap_or_default(),
                    _ => self.acoes_midi().get(self.midi_acao).map(|a| a.0.clone()).unwrap_or_default(),
                };
                let lb = ui.texto(s.b, w, h, px + p(160), py + p(196), Est::Rotulo, "AÇÃO", ui::T3, 2);
                let at = corta(ui, Est::Corpo, &a, pw - p(200) - lb);
                ui.texto(s.b, w, h, px + p(172) + lb, py + p(192), Est::Corpo, &at, ui::T1, 0);
            }
            _ => {
                if let Some((t, v)) = self.midi_cap.clone() {
                    // tipo, número e valor em displays (número grande âmbar com brilho)
                    let (tipo, num) = match t {
                        MidiTrigger::Cc(n) => ("CC", n as i32),
                        MidiTrigger::Note(n) => ("NOTA", n as i32),
                        MidiTrigger::Program => ("PC", v as i32),
                    };
                    let vtxt = if t == MidiTrigger::Program { String::from("–") } else { format!("{v}") };
                    let caixas = [("TIPO", String::from(tipo)), ("NÚMERO", format!("{num}")), ("VALOR", vtxt)];
                    let dw = p(200);
                    for (k, (rot, val)) in caixas.iter().enumerate() {
                        let x = px + p(22) + k as i32 * (dw + p(16));
                        let y = py + p(62);
                        s.painel(x, y, dw, p(96), p(10), 0x07090E, 0x0B0E15, 255);
                        s.contorno(x, y, dw, p(96), p(10), 1.0, 0x3A2E18, 255);
                        ui.texto(s.b, w, h, x + p(12), y + p(10), Est::Rotulo, rot, 0xC08A40, 2);
                        let lv = ui.largura(Est::Grande, val, 0);
                        s.brilho((x + p(14) + lv / 2) as f32, (y + p(62)) as f32, (lv as f32) * 0.7 + 20.0, ui::AC2, 40);
                        ui.texto(s.b, w, h, x + p(14), y + p(36), Est::Grande, val, ui::AC2, 0);
                    }
                    match self.acao_capturada() {
                        Some(a) => {
                            let m = MidiMap { trigger: t.clone(), action: a.clone(), line: 0 };
                            linha(&mut s, ui, 4, true, &Self::linha_midi(&m), ui::T1);
                            if t != MidiTrigger::Program && Self::so_cc(&a) && !matches!(t, MidiTrigger::Cc(_)) {
                                linha(&mut s, ui, 6, false, "Erro: essa ação só vale com CC; Enter volta a aprender", ui::ERRO);
                            } else if let Some(c) = self.conflito_midi(&t) {
                                let l = format!("Já existe: {}", Self::linha_midi(&self.base.midi[c]));
                                linha(&mut s, ui, 6, false, &l, ui::AVISO);
                                linha(&mut s, ui, 7, false, "Enter substitui a linha existente; Esc cancela", ui::AVISO);
                            } else {
                                linha(&mut s, ui, 6, false, "Enter grava esta linha no rascunho (:w grava uma versão nova)", ui::ON);
                            }
                            if t == MidiTrigger::Program {
                                linha(&mut s, ui, 8, false, "PC só escolhe o board pelo número do programa (midi pc board)", ui::T3);
                            }
                        }
                        None => linha(&mut s, ui, 4, false, "sem ação", ui::ERRO),
                    }
                }
            }
        }
    }
    /// Fecha a linha ':' voltando ao modo de onde ela foi aberta (no APRENDER, a contagem recomeça).
    fn volta_do_cmd(&mut self) {
        self.modo = self.modo_ant;
        self.modo_ant = Modo::Normal;
        if self.modo == Modo::MidiEspera {
            self.midi_desde = ulib::uptime_ms();
            self.midi_seg = 10;
        }
    }
    /// Liga/desliga o plugin selecionado (centro da cruz do D6 e a barra de espaço).
    fn liga_desliga_sel(&mut self) {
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
    }
    /// Tecla 5: troca de vista; mostra a vista de DESTINO.
    fn tecla_vista(&self) -> Tecla {
        match self.vista {
            1 => t("Vista", "pedaleira", Base::Pedal, Sym::Nada, CADEIA),
            2 => t("Vista", "realista", Base::Pedal, Sym::Nada, BOARD),
            _ => t("Vista", "caixas", Base::Caixas, Sym::Nada, NAV),
        }
    }
    fn troca_vista(&mut self, v: u8) {
        self.vista = if v == 0 { self.vista % 3 + 1 } else { v };
        self.envia_icones();
        self.avisa(match self.vista {
            2 => "Vista 2: pedaleira",
            3 => "Vista 3: pedaleira realista",
            _ => "Vista 1: caixas",
        });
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
    fn icone10(&self) -> &'static [u8] {
        match self.arquivo_sel() {
            Some((_, _, "nbi")) => P_TROCA_IR,
            Some(_) => P_TROCA_M,
            None => P_DIGITAR,
        }
    }
    fn monta_icones(&mut self) {
        self.icons3.clear();
        if let Some(tab) = self.teclas_modal() {
            for (pos, _, ic, _) in tab {
                self.icons3.push((pos, ic));
            }
            return;
        }
        match self.pagina {
            3 => {
                let v = self.plugins_da_cadeia();
                for (j, &pos) in SLOTS3.iter().enumerate() {
                    if let Some(&ix) = v.get(self.grupo * N3 + j) {
                        if let Item::St(st, off) = &self.boards[self.b].items[ix] {
                            self.icons3.push((pos, ICONS_G[self.cor_idx(self.cadeia_do_no(ix + 2))][plug_idx(st)][*off as usize]));
                        }
                    }
                }
            }
            2 => {
                // a "Cadeia seguinte" (q12) saiu da tecla 13 para a 5
                self.icons3.extend(ICONS_P2.iter().filter(|x| x.0 != 12).map(|&(p, j)| (p, j)));
                self.icons3.push((9, self.icone10()));
                let k = self.cadeia_do_no(self.cur);
                if k > 0 {
                    self.icons3.push((2, ICONS_CA[self.cor_idx(k - 1)]));
                }
            }
            4 => {
                self.icons3.extend_from_slice(&ICONS_P4);
                self.icons3.push((8, P_DIGITAR));
                self.icons3.push((3, if self.fino { P_NORMAL } else { P_FINO }));
            }
            _ => {
                // o "Parâmetro abaixo" (k12) saiu da tecla 13 para a 5
                self.icons3.extend(ICONS_P1.iter().map(|&(p, j)| (if p == 12 { 4 } else { p }, j)));
                self.icons3.push((9, self.icone10()));
                self.centro = self.centro_atual();
                let ic = if self.centro < 0 { ICON_SEM_PLUGIN } else { ICONS_G[self.cor_idx(self.cadeia_do_no(self.cur))][(self.centro / 2) as usize][(self.centro % 2) as usize] };
                self.icons3.push((7, ic));
            }
        }
    }
    /// Monta o layout da tela atual e o marca para envio; quem manda é `d6_envia` (só as teclas que mudaram,
    /// sem bloquear: se a fila do D6 estiver cheia, a troca espera a próxima volta e a última tela vence).
    fn envia_icones(&mut self) {
        self.monta_icones();
        self.d6_tela = self.tela_d6();
        // fileira de baixo fixa (ver `fixas`): tira o que as páginas/diálogos tinham nela e põe a fixa
        let de = if self.tela_numerica() { 14 } else { 10 };
        self.icons3.retain(|x| x.0 < de);
        for (pos, _, ic) in self.fixas() {
            self.icons3.push((pos, ic));
        }
        self.d6_quer = true;
        self.d6_envia();
    }
    /// O layout desejado, tecla a tecla (tecla sem ícone = preta; o Menu vem de `fixas`, só na página 2).
    fn d6_desejado(&self) -> [&'static [u8]; 15] {
        let mut q: [&'static [u8]; 15] = [ICON_VAZIO; 15];
        for &(p, j) in &self.icons3 {
            if p < 15 {
                q[p] = j;
            }
        }
        q
    }
    fn d6_envia(&mut self) {
        if !self.d6_quer {
            return;
        }
        let presente = ulib::deck_present();
        let fila = if presente { ulib::deck_pending() } else { 0 };
        if fila > D6_FILA_MAX {
            return; // o D6 ainda está desenhando a troca anterior: tenta de novo na próxima volta (não espera)
        }
        self.d6_quer = false;
        let q = self.d6_desejado();
        let t0 = ulib::util::ticks();
        let (mut n, mut bytes) = (0usize, 0usize);
        for (pos, j) in q.iter().enumerate() {
            let id = (j.as_ptr() as usize, j.len());
            if self.d6_no_aparelho[pos] != id {
                if presente {
                    ulib::deck_image(pos, j);
                }
                self.d6_no_aparelho[pos] = id;
                n += 1;
                bytes += j.len();
            }
        }
        if n == 0 {
            return;
        }
        if presente {
            ulib::deck_commit();
        }
        self.d6_envios += 1;
        let us = (ulib::util::ticks().saturating_sub(t0) * 1_000_000 / ulib::util::tick_freq().max(1)) as u32;
        let up = ulib::uptime_ms() / 1000;
        // log (não vai à tela): hora, tela, quantas teclas e bytes, a fila do D6 antes e o tempo da chamada
        let mut lg = format!(
            "D6 {:02}:{:02}:{:02} #{} {}: {} teclas, {} bytes, fila antes {} pacotes{}, {} us |",
            up / 3600,
            up / 60 % 60,
            up % 60,
            self.d6_envios,
            self.nome_tela(),
            n,
            bytes,
            fila,
            if presente { "" } else { " (D6 ausente: nada enviado)" },
            us
        );
        for (i, tk) in self.legenda().iter().enumerate() {
            if !tk.l1.is_empty() {
                let _ = write!(lg, " F{}={}{}{}", i + 1, tk.l1, if tk.l2.is_empty() { "" } else { " " }, tk.l2);
            }
        }
        self.ev(&lg);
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
        self.ev(&format!("aviso: {t}"));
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
        let atuais: Vec<String> = self.issues.iter().map(|(sv, _, m)| format!("{} {m}", if *sv == Severity::Error { "erro" } else { "aviso" })).collect();
        if atuais != self.dbg_issues {
            if atuais.is_empty() {
                self.ev("validação: sem erros nem avisos");
            }
            for (er, bi, m, d, onde) in self.lista_erros() {
                let bn = bi.and_then(|b| self.boards.get(b)).map(|b| b.name.clone()).unwrap_or_else(|| "pacote".into());
                let o = onde.map(|(b, c, r)| format!("board {} nó {} linha {}", b + 1, c, r + 1)).unwrap_or_default();
                self.ev(&format!("validação {}: board \"{bn}\" {o}: {m} | como corrigir: {d}", if er { "ERRO" } else { "aviso" }));
            }
            self.dbg_issues = atuais;
            if self.n_erros() > 0 {
                self.dbg.descarrega();
            }
        }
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
        self.row = self.row_inicial();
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

    /// Comando do shell que ativa a versão `n` (o app nunca escreve no rig.txt: decisão do usuário, 2026-12-14).
    fn cmd_ativar(&self, n: u32) -> String {
        format!("cp {}/{}/{} {}/rig.txt", self.dir, historico::PASTA, historico::nome_txt(n), self.dir)
    }

    /// Gravar: NUNCA sobrescreve o rig.txt. Cria `rig_hist/rig-NNNN.txt` (número novo, nada é apagado nem regravado) e
    /// `rig-NNNN.diff` (do rig.txt em uso para a versão nova), e mostra o diff na tela.
    fn salva(&mut self) {
        self.ev("gravar: início");
        self.dbg.descarrega();
        self.revalida();
        let erros = self.issues.iter().filter(|i| i.0 == Severity::Error).count();
        if erros > 0 {
            self.abre_erros();
            self.avisa(&format!("Não gravei: {erros} erro(s); a lista diz o que fazer em cada um"));
            return;
        }
        let texto = self.pkg().to_text();
        if texto.len() > 60 * 1024 {
            self.avisa("Não gravei: o rig.txt passaria de 60 KiB");
            return;
        }
        let hist = format!("{}/{}", self.dir, historico::PASTA);
        let _ = ulib::fs::mkdir(&self.dir);
        let _ = ulib::fs::mkdir(&hist);
        let n = historico::proximo(&self.dir);
        let (ntxt, ndiff) = (historico::nome_txt(n), historico::nome_diff(n));
        let atual_p = format!("{}/rig.txt", self.dir);
        let atual = historico::le(&atual_p, 64 * 1024).unwrap_or_default();
        let crc_atual = historico::crc32(atual.as_bytes());
        // cabeçalho em comentário (o Pi não tem data confiável: número + uptime); o rig ignora linhas com #
        let up = ulib::uptime_ms() / 1000;
        let arq = format!("# {ntxt}: versão {n} gravada pelo cadeia (uptime {}:{:02}:{:02}); o rig.txt em uso não foi alterado\n{texto}", up / 3600, up / 60 % 60, up % 60);
        let (d, mais, menos) = match historico::unificado(&atual, &arq, &atual_p, &format!("{hist}/{ntxt}"), 3) {
            Ok(x) => x,
            Err(e) => {
                self.avisa(&format!("Não gravei: {e}"));
                return;
            }
        };
        let p_txt = format!("{hist}/{ntxt}");
        let p_diff = format!("{hist}/{ndiff}");
        if let Some(x) = [&p_txt, &p_diff].into_iter().find(|x| ulib::fs::stat(x).is_some()) {
            self.avisa(&format!("Não gravei: {x} já existe (o histórico nunca é regravado)"));
            return;
        }
        if !ulib::fs::write(&p_txt, arq.as_bytes()) {
            self.avisa(&format!("ERRO ao gravar {p_txt}"));
            return;
        }
        let ok_diff = ulib::fs::write(&p_diff, d.as_bytes());
        self.salvo_ver = self.ver;
        ulib::println!("[cadeia] gravado {p_txt} ({} bytes) e {ndiff} (+{mais} -{menos}); rig.txt crc32 {crc_atual:08x}, nao alterado", arq.len());
        let off = self.n_off();
        let mut m = format!("Versão {n} gravada em {p_txt} (+{mais} -{menos} linhas); o rig.txt não foi alterado");
        if off > 0 {
            let _ = write!(m, "; {off} plugin(ns) desligado(s) ficaram de fora");
        }
        if !ok_diff {
            m.push_str("; ERRO ao gravar o .diff");
        }
        self.avisa(&m);
        self.abre_texto(format!("Versão {n}: diff do rig.txt em uso para {ntxt}"), &d, Some(n));
    }

    /// Abre o texto rolável (diff ou lista), com o comando de ativação da versão `n` no fim, se houver.
    fn abre_texto(&mut self, titulo: String, corpo: &str, n: Option<u32>) {
        let mut l: Vec<String> = corpo.lines().map(String::from).collect();
        if let Some(n) = n {
            l.push(String::new());
            l.push(format!("# para ativar a versão {n}, no shell (o rig só lê o rig.txt ao iniciar):"));
            l.push(format!("    {}", self.cmd_ativar(n)));
        }
        self.texto_ver = Some((titulo, l));
        self.texto_rol = 0;
    }

    /// `:hist`: versões gravadas, tamanho, +/- linhas do diff de cada uma e o comando para ativar.
    fn mostra_hist(&mut self) {
        let v = historico::versoes(&self.dir);
        let hist = format!("{}/{}", self.dir, historico::PASTA);
        let mut s = String::new();
        if v.is_empty() {
            let _ = writeln!(s, "nenhuma versão em {hist} (:w grava a primeira)");
        }
        let atual = historico::le(&format!("{}/rig.txt", self.dir), 64 * 1024).unwrap_or_default();
        let crc = historico::crc32(atual.as_bytes());
        let _ = writeln!(s, "rig.txt em uso: {} bytes, crc32 {crc:08x}", atual.len());
        for (n, tam) in &v {
            let (mut mais, mut menos) = (0, 0);
            if let Some(d) = historico::le(&format!("{hist}/{}", historico::nome_diff(*n)), 256 * 1024) {
                for l in d.lines() {
                    if l.starts_with('+') && !l.starts_with("+++") {
                        mais += 1;
                    } else if l.starts_with('-') && !l.starts_with("---") {
                        menos += 1;
                    }
                }
            }
            let txt = historico::le(&format!("{hist}/{}", historico::nome_txt(*n)), 64 * 1024).unwrap_or_default();
            let igual = if historico::crc32(txt.lines().skip(1).collect::<Vec<_>>().join("\n").as_bytes()) == historico::crc32(atual.trim_end().as_bytes()) { "  (= rig.txt em uso)" } else { "" };
            let _ = writeln!(s, "{}  {tam} bytes  +{mais} -{menos}{igual}", historico::nome_txt(*n));
            let _ = writeln!(s, "    {}", self.cmd_ativar(*n));
        }
        let _ = writeln!(s, "\n# o rig só lê o rig.txt ao iniciar; :diff N mostra o diff da versão N");
        ulib::println!("[cadeia] :hist\n{s}");
        self.abre_texto(format!("Histórico: {} versão(ões) em {hist}", v.len()), &s, None);
    }

    /// `:diff N` = o .diff gravado com a versão N (rig.txt de então -> N); `:diff N M` = versão N -> versão M.
    fn mostra_diff(&mut self, n: u32, m: Option<u32>) {
        let hist = format!("{}/{}", self.dir, historico::PASTA);
        let corpo = match m {
            None => historico::le(&format!("{hist}/{}", historico::nome_diff(n)), 256 * 1024).ok_or(format!("não achei {hist}/{}", historico::nome_diff(n))),
            Some(m) => {
                let (pa, pb) = (format!("{hist}/{}", historico::nome_txt(n)), format!("{hist}/{}", historico::nome_txt(m)));
                match (historico::le(&pa, 64 * 1024), historico::le(&pb, 64 * 1024)) {
                    (Some(a), Some(b)) => historico::unificado(&a, &b, &pa, &pb, 3).map(|x| x.0),
                    _ => Err(format!("não achei {pa} ou {pb}")),
                }
            }
        };
        match corpo {
            Ok(d) => {
                ulib::println!("[cadeia] :diff {n}{}\n{d}[cadeia] fim do diff", m.map(|m| format!(" {m}")).unwrap_or_default());
                let tit = match m {
                    None => format!("Versão {n}: diff do rig.txt de então para {}", historico::nome_txt(n)),
                    Some(m) => format!("Diff da versão {n} para a versão {m}"),
                };
                self.abre_texto(tit, &d, Some(m.unwrap_or(n)));
            }
            Err(e) => self.avisa(&e),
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
        self.row = self.row_inicial();
        self.revalida();
        if let Some(k) = KNOWN.get(i) {
            if let Some((nome, ext)) = k.assets.first() {
                let (pasta, qtd) = if *ext == "nbi" { ("ir", self.irs.len()) } else { ("models", self.modelos.len()) };
                let _ = nome;
                let oque = if *ext == "nbi" { "o IR" } else { "o modelo" };
                let tecla = self.tecla_troca(ext);
                let m = if qtd == 0 {
                    format!("Falta escolher {oque}: nenhum .{ext} em {}/{pasta}/ ({tecla} mostra onde copiar no PC)", self.dir)
                } else {
                    format!("Falta escolher {oque}: {tecla} abre a lista ({qtd} arquivo(s) .{ext} em {pasta}/)")
                };
                self.avisa(&m);
            }
        }
    }
    fn tira(&mut self) {
        let n = self.items_len();
        if self.cur >= 2 && self.cur < 2 + n && matches!(self.boards[self.b].items[self.cur - 2], Item::Ramo(_)) {
            self.tira_cadeia();
            return;
        }
        if self.cur >= 2 && self.cur < 2 + n {
            self.boards[self.b].items.remove(self.cur - 2);
            self.cur = self.cur.min(self.nos() - 2).max(1);
            self.row = self.row_inicial();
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
            if matches!(x, Item::Ramo(_)) {
                v.push((ini, i));
                ini = i + 1;
            }
        }
        v.push((ini, self.items_len()));
        v
    }
    /// Índice da cor da cadeia k (0 = principal) do board atual.
    fn cor_idx(&self, k: usize) -> usize {
        if k == 0 {
            return 0;
        }
        let it = &self.boards[self.b].items;
        it.iter().filter_map(|x| if let Item::Ramo(c) = x { Some(*c as usize) } else { None }).nth(k - 1).unwrap_or(0).min(CORES_CADEIA.len() - 1)
    }
    fn cor_cadeia(&self, k: usize) -> u32 {
        CORES_CADEIA[self.cor_idx(k)].0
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
    /// Nova cadeia paralela: cria o ramo e abre o seletor do 1º plugin; Cancelar (Esc) desfaz a criação.
    fn abre_nova_cadeia(&mut self) {
        self.ev("nova cadeia paralela: início");
        self.dbg.descarrega();
        let u = self.undo.len();
        self.aplica(|me| me.nova_cadeia());
        if self.undo.len() > u {
            self.cadeia_nova = true;
            self.modo = Modo::Escolhe;
            self.pick = 0;
        }
    }
    /// Arquivo do plugin selecionado (NAM = model .nbn, IR = ir .nbi): (linha, nome do argumento, extensão).
    fn arquivo_sel(&self) -> Option<(usize, &'static str, &'static str)> {
        let b = self.boards.get(self.b)?;
        if self.cur >= 2 && self.cur < b.items.len() + 2 {
            if let Item::St(Stage::Plugin(p), _) = &b.items[self.cur - 2] {
                let k = rigpkg::known(&p.id)?;
                let (nome, ext) = *k.assets.first()?;
                return Some((0, nome, ext));
            }
        }
        None
    }
    fn arquivos_sel(&self) -> &[String] {
        match self.arquivo_sel() {
            Some((_, _, "nbi")) => &self.irs,
            _ => &self.modelos,
        }
    }
    fn valor_arquivo(&self) -> String {
        if let Some((_, nome, _)) = self.arquivo_sel() {
            if let Item::St(Stage::Plugin(p), _) = &self.boards[self.b].items[self.cur - 2] {
                return p.get(nome).unwrap_or("").to_string();
            }
        }
        String::new()
    }
    fn poe_arquivo(&mut self, novo: &str) {
        if let Some((_, nome, _)) = self.arquivo_sel() {
            let cur = self.cur;
            if let Item::St(Stage::Plugin(p), _) = &mut self.boards[self.b].items[cur - 2] {
                set_arg(p, nome, novo);
            }
            self.revalida();
        }
    }
    /// A pasta do tipo (models/ para .nbn, ir/ para .nbi) existe? O que há nela que não serve?
    fn diag_pasta(&self, ext: &str) -> String {
        let sub = if ext == "nbi" { "ir" } else { "models" };
        let path = format!("{}/{sub}", self.dir);
        let fim = format!(".{ext}");
        let mut buf = [0u8; 8192];
        match ulib::readdir(&path, &mut buf) {
            None => format!("a pasta {path}/ não existe"),
            Some(t) => {
                let outros: Vec<&str> = t.lines().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.ends_with(fim.as_str())).collect();
                if outros.is_empty() {
                    format!("a pasta {path}/ existe e está vazia")
                } else {
                    let caixa = outros.iter().any(|l| l.to_ascii_lowercase().ends_with(fim.as_str()));
                    let ex: Vec<&str> = outros.iter().take(3).copied().collect();
                    format!(
                        "a pasta {path}/ existe com {} item(ns), nenhum .{ext} ({}{}){}",
                        outros.len(),
                        ex.join(", "),
                        if outros.len() > 3 { ", ..." } else { "" },
                        if caixa { "; a extensão em maiúsculas não vale: renomeie para minúsculas" } else { "" }
                    )
                }
            }
        }
    }
    /// Lista vazia: onde pôr os arquivos (caminho no Pi e no PC) e com qual extensão.
    fn onde_por(&self, ext: &str) -> [String; 3] {
        let sub = if ext == "nbi" { "ir" } else { "models" };
        let tipo = if ext == "nbi" { "respostas de IR" } else { "modelos NAM" };
        let pc = if self.dir.starts_with("/dados") { "partição DADOS do cartão" } else { "partição de boot (FAT) do cartão" };
        [
            format!("Procurei {}/{sub}/*.{ext}: {}", self.dir, self.diag_pasta(ext)),
            format!("No PC: {pc}, pasta rig\\{sub}\\ ({tipo}, terminados em .{ext}, nomes em minúsculas)"),
            String::from("O cartão não leva modelos nem IRs: cada pessoa copia os seus. Depois, Trocar de novo."),
        ]
    }
    /// Trocar o modelo do NAM / a resposta do IR: lista dos arquivos da pasta do pacote, o atual já marcado.
    /// Como trocar o arquivo daqui, com o nome que o D6 mostra: as páginas 2 (editar) e 3 (cadeias) têm "Trocar"
    /// na tecla 10 (na 1, liga/desliga, e na 4, boards, a tecla 10 é outra coisa); o teclado `o` vale em qualquer página.
    fn tecla_troca(&self, ext: &str) -> String {
        let t = if ext == "nbi" { "IR" } else { "modelo" };
        if self.pagina == 1 || self.pagina == 2 {
            format!("tecla 10 \"Trocar {t}\" (F10 ou o)")
        } else {
            format!("página 2, tecla 10 \"Trocar {t}\" (ou o, daqui)")
        }
    }
    /// D6 página 1 tecla 10 (aparece como "Trocar modelo" / "Trocar IR"), teclado `o`, ou Enter na linha do arquivo.
    fn abre_troca(&mut self) {
        let Some((_, nome, ext)) = self.arquivo_sel() else {
            self.avisa("Selecione um NAM ou IR para trocar o arquivo");
            return;
        };
        let pasta = if ext == "nbi" { "ir" } else { "models" };
        // relê a pasta: arquivos copiados com o app aberto já aparecem
        self.modelos = lista_arquivos(&self.dir, "models", ".nbn");
        self.irs = lista_arquivos(&self.dir, "ir", ".nbi");
        let lista = self.arquivos_sel().to_vec();
        if lista.is_empty() {
            let o = self.onde_por(ext);
            self.ev(&format!("trocar {nome}: lista vazia | {} | {}", o[0], o[1]));
            self.avisa(&o[0]); // a janela continua aberta com o caminho no PC
        }
        let atual = self.valor_arquivo();
        self.pick = lista.iter().position(|f| *f == atual).unwrap_or(0);
        self.troca = true;
        self.modo = Modo::Escolhe;
        self.ev(&format!("trocar {nome}: {} arquivo(s) em {pasta}/, atual \"{atual}\"", lista.len()));
        self.envia_icones();
    }
    /// Linha selecionada ao entrar num nó: num plugin com arquivo (NAM, IR), o 1º botão, não o arquivo.
    fn row_inicial(&self) -> usize {
        // chamada também no meio do carregamento (boards ainda vazio): só olha o que existe
        let Some(b) = self.boards.get(self.b) else { return 0 };
        if self.cur >= 2 && self.cur < b.items.len() + 2 {
            if let Item::St(Stage::Plugin(p), _) = &b.items[self.cur - 2] {
                if let Some(k) = rigpkg::known(&p.id) {
                    // arquivo ainda não escolhido (NAM sem modelo, IR sem resposta): a seleção vai para ele
                    if let Some(i) = k.assets.iter().position(|(n, _)| p.get(n).unwrap_or("").is_empty()) {
                        return i;
                    }
                    if !k.params.is_empty() {
                        return k.assets.len();
                    }
                }
            }
        }
        0
    }
    fn nova_cadeia(&mut self) {
        if self.cadeias().len() >= rigpkg::MAX_STAGES {
            self.avisa("Limite de cadeias paralelas atingido (cada cadeia precisa de um estágio; máximo 64 por board)");
            return;
        }
        // cor nova: a primeira da paleta que nenhuma outra cadeia paralela usa (as outras não mudam de cor)
        let usadas: Vec<u8> = self.boards[self.b].items.iter().filter_map(|x| if let Item::Ramo(c) = x { Some(*c) } else { None }).collect();
        let cor = (1..CORES_CADEIA.len() as u8).find(|c| !usadas.contains(c)).unwrap_or(cor_paralela(usadas.len() + 1));
        self.boards[self.b].items.push(Item::Ramo(cor));
        self.cur = self.items_len() + 1;
        self.row = self.row_inicial();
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
        self.row = self.row_inicial();
        self.revalida();
    }
    /// Página liga/desliga: vai para a cadeia anterior (d = -1) ou próxima (d = 1), circular; o D6 passa a mostrar os pedais dela.
    fn troca_cadeia(&mut self, d: i32) {
        let n = self.cadeias().len();
        if n > 1 {
            let k = (self.cadeia_do_no(self.cur) + n).wrapping_add_signed(d as isize) % n;
            self.cur = self.no_da_cadeia(k);
            self.row = self.row_inicial();
            self.grupo = 0;
            let m = format!("Cadeia {} ({})", k + 1, CORES_CADEIA[self.cor_idx(k)].1);
            self.avisa(&m);
        }
        self.envia_icones();
    }
    fn vai_cadeia(&mut self, d: i32) {
        let c = self.cadeias();
        let k = self.cadeia_do_no(self.cur) as i32 + d;
        if k < 0 || k as usize >= c.len() {
            self.avisa(if d < 0 { "Já é a primeira cadeia" } else { "Já é a última cadeia" });
            return;
        }
        self.cur = self.no_da_cadeia(k as usize);
        self.row = self.row_inicial();
    }
    /// Leva o plugin selecionado ao fim da cadeia de cima (d = -1) ou de baixo (d = +1).
    fn leva_plugin(&mut self, d: i32) {
        let n = self.items_len();
        if self.cur < 2 || self.cur >= 2 + n || matches!(self.boards[self.b].items[self.cur - 2], Item::Ramo(_)) {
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
        self.row = self.row_inicial();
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
            if cu >= 2 && cu < self.nos() - 1 && matches!(self.boards[self.b].items[cu - 2], Item::Ramo(_)) {
                let it = &self.boards[self.b].items;
                if cu - 1 < it.len() && !matches!(it[cu - 1], Item::Ramo(_)) {
                    continue;
                }
            }
            self.cur = cu;
            self.row = self.row_inicial();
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
        self.row = self.row_inicial();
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
        self.row = self.row_inicial();
        self.revalida();
    }
    fn troca_board(&mut self, d: i32) {
        let n = self.boards.len() as i32;
        self.b = ((self.b as i32 + d).rem_euclid(n)) as usize;
        self.cur = self.cur.min(self.nos() - 1);
        self.row = self.row_inicial();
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
                Item::Ramo(_) => v.push(("ramo".into(), "cadeia paralela (ramo): mesma entrada, saidas somadas e divididas por K".into())),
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
                            v.push(((*nome).into(), if s.is_empty() { format!("(escolha: {})", self.tecla_troca(k.assets.first().map(|a| a.1).unwrap_or("nbn"))) } else { s.into() }));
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
        if let (Some(f), Some(v)) = (self.faixa(self.row), self.valor_num(self.row)) {
            let nv = degrau(v, f.passo_em(v, grande, self.fino), dir, f.def, f.lo, f.hi);
            let row = self.row;
            self.poe_valor(row, nv);
            self.revalida();
            return;
        }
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
            // lista vazia: o texto certo por tipo, com o caminho procurado (calculado antes de emprestar o board)
            let vazia_m = if modelos.is_empty() { self.onde_por("nbn")[0].clone() } else { String::new() };
            let vazia_i = if irs.is_empty() { self.onde_por("nbi")[0].clone() } else { String::new() };
            let it = &mut self.boards[self.b].items[self.cur - 2];
            match it {
                Item::Ramo(_) => {}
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
                                let o = if ext == "nbi" { &vazia_i } else { &vazia_m };
                                self.msg = Text::from_str(o);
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

    /// Faixa da linha `row` do nó selecionado, se ela for numérica (as de lista, como tipo do EQ, bloco, taxa,
    /// gate ligado e arquivos, só andam com + / -).
    fn faixa(&self, row: usize) -> Option<Faixa> {
        let f = |lo: f32, hi: f32, def: f32, passo: f32| Some(Faixa { lo, hi, def, passo, int: false, freq: false });
        let n = self.items_len();
        if self.cur == 0 {
            return match row {
                2 => Some(Faixa { lo: 1.0, hi: 6.0, def: 1.0, passo: 1.0, int: true, freq: false }),
                4 => Some(Faixa { lo: 1.0, hi: 2.0, def: 1.0, passo: 1.0, int: true, freq: false }),
                _ => None,
            };
        }
        if self.cur == 1 {
            let b = &self.boards[self.b];
            return match row {
                0 => f(-60.0, 60.0, 0.0, 0.5),
                r if r >= 2 && b.gate.is_some() => GATE_LIM.get(r - 2).and_then(|l| f(l.0, l.1, GATE_PAD[r - 2], l.2)),
                _ => None,
            };
        }
        if self.cur == n + 2 {
            return if row == 0 { f(-60.0, 60.0, 0.0, 0.5) } else { None };
        }
        match self.boards[self.b].items.get(self.cur.wrapping_sub(2))? {
            Item::St(Stage::Eq(_), _) => match row {
                1 => Some(Faixa { lo: 10.0, hi: 20000.0, def: 1000.0, passo: 1.0, int: false, freq: true }),
                2 => f(-24.0, 24.0, 0.0, 0.5),
                3 => f(0.1, 20.0, 0.707, 0.1),
                _ => None,
            },
            Item::St(Stage::Plugin(p), _) => {
                let k = rigpkg::known(&p.id)?;
                let &(nome, lo, hi, def) = k.params.get(row.checked_sub(k.assets.len())?)?;
                let int = inteiro(nome);
                Some(Faixa { lo, hi, def, passo: if nome == "freq" { 1.0 } else { passo(nome, lo, hi, def) }, int, freq: nome == "freq" && !int })
            }
            _ => None,
        }
    }
    fn valor_num(&self, row: usize) -> Option<f32> {
        let n = self.items_len();
        let b = &self.boards[self.b];
        if self.cur == 0 {
            return match row {
                2 => Some(self.base.input as f32),
                4 => Some(self.base.threads as f32),
                _ => None,
            };
        }
        if self.cur == 1 {
            return match row {
                0 => Some(b.in_gain),
                r if r >= 2 => b.gate.map(|g| [g.open_db, g.hyst_db, g.attack_ms, g.hold_ms, g.release_ms, g.floor_db]).and_then(|a| a.get(r - 2).copied()),
                _ => None,
            };
        }
        if self.cur == n + 2 {
            return (row == 0).then_some(b.volume);
        }
        match b.items.get(self.cur.wrapping_sub(2))? {
            Item::St(Stage::Eq(e), _) => match row {
                1 => Some(e.freq),
                2 => Some(e.gain_db),
                3 => Some(e.q),
                _ => None,
            },
            Item::St(Stage::Plugin(p), _) => {
                let k = rigpkg::known(&p.id)?;
                let &(nome, _, _, def) = k.params.get(row.checked_sub(k.assets.len())?)?;
                Some(valor_arg(p, nome, def))
            }
            _ => None,
        }
    }
    /// Grava o valor na linha (já validado na faixa): o mesmo lugar onde + / - gravam.
    fn poe_valor(&mut self, row: usize, v: f32) {
        let antes = self.valor_num(row);
        let rot = self.linhas().get(row).map(|x| x.0.clone()).unwrap_or_default();
        let fonte = if self.modo == Modo::Numero { "digitado" } else if self.fino { "passo fino" } else { "passo" };
        self.ev(&format!("valor: nó {} linha {} {rot}: {} -> {} ({fonte})", self.cur, row + 1, antes.map(fnum).unwrap_or_else(|| "?".into()), fnum(v)));
        self.poe_valor_sem_log(row, v);
    }
    fn poe_valor_sem_log(&mut self, row: usize, v: f32) {
        let n = self.items_len();
        if self.cur == 0 {
            match row {
                2 => self.base.input = v as u8,
                4 => self.base.threads = v as u8,
                _ => {}
            }
            return;
        }
        let b = &mut self.boards[self.b];
        if self.cur == 1 {
            match row {
                0 => b.in_gain = v,
                r if r >= 2 => {
                    if let Some(g) = b.gate.as_mut() {
                        let f = [&mut g.open_db, &mut g.hyst_db, &mut g.attack_ms, &mut g.hold_ms, &mut g.release_ms, &mut g.floor_db];
                        if let Some(x) = f.into_iter().nth(r - 2) {
                            *x = v;
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        if self.cur == n + 2 {
            b.volume = v;
            return;
        }
        match b.items.get_mut(self.cur - 2) {
            Some(Item::St(Stage::Eq(e), _)) => match row {
                1 => e.freq = v,
                2 => e.gain_db = v,
                3 => e.q = v,
                _ => {}
            },
            Some(Item::St(Stage::Plugin(p), _)) => {
                if let Some(k) = rigpkg::known(&p.id) {
                    if let Some(&(nome, _, _, _)) = row.checked_sub(k.assets.len()).and_then(|r| k.params.get(r)) {
                        set_arg(p, nome, &fnum(v));
                    }
                }
            }
            _ => {}
        }
    }
    /// Texto do passo da linha (o que + / - fazem agora), para o painel e a lista.
    fn passo_txt(&self, row: usize) -> Option<String> {
        let f = self.faixa(row)?;
        let v = self.valor_num(row).unwrap_or(f.def);
        Some(format!("{}passo {}", if self.fino && !f.int { "fino · " } else { "" }, fnum(f.passo_em(v, false, self.fino))))
    }
    /// Abre o diálogo de valor com o valor atual (intacto: o 1º dígito o substitui); `pri` = tecla que o abriu.
    fn abre_numero(&mut self, pri: Option<u8>) {
        if self.arquivo_sel().is_some_and(|a| a.0 == self.row) {
            self.abre_troca();
            return;
        }
        let Some(v) = self.valor_num(self.row).filter(|_| self.faixa(self.row).is_some()) else {
            self.avisa("Esta linha não é numérica: escolha com + / -");
            return;
        };
        self.num_row = self.row;
        self.buf = Text::from_str(&fnum(v));
        self.num_novo = true;
        self.num_erro.clear();
        self.modo = Modo::Numero;
        if let Some(c) = pri {
            self.tecla_numero(c);
        }
    }
    fn tecla_numero(&mut self, c: u8) {
        self.num_erro.clear();
        match c {
            0x1B => {
                self.modo = Modo::Normal;
                self.avisa("Valor não alterado");
            }
            0x08 | 0x7F => {
                if self.num_novo {
                    self.buf.clear();
                } else {
                    self.buf.pop();
                }
                self.num_novo = false;
            }
            b'-' | b'_' => {
                // ± troca o sinal do que está no campo
                let s = self.buf.as_str().to_string();
                self.buf = Text::from_str(if let Some(r) = s.strip_prefix('-') { r.to_string() } else { format!("-{s}") }.as_str());
                self.num_novo = false;
            }
            b'0'..=b'9' | b'.' | b',' => {
                if self.num_novo {
                    self.buf.clear();
                    self.num_novo = false;
                }
                let ch = if c == b',' { '.' } else { c as char };
                if ch == '.' && self.buf.as_str().contains('.') {
                    return;
                }
                if self.buf.len() < 16 {
                    let mut b = [0u8; 4];
                    self.buf.push_str(ch.encode_utf8(&mut b));
                }
            }
            b'\n' | b'\r' => {
                let Some(f) = self.faixa(self.num_row) else {
                    self.modo = Modo::Normal;
                    return;
                };
                let txt = self.buf.as_str().trim().to_string();
                match parse_f(&txt).filter(|v| v.is_finite()) {
                    None => self.num_erro = format!("“{txt}” não é um número"),
                    Some(v) if v < f.lo || v > f.hi => self.num_erro = format!("{} fora da faixa: aceita de {} a {}", fnum(v), fnum(f.lo), fnum(f.hi)),
                    Some(v) if f.int && piso(v) != v => self.num_erro = format!("{} não é inteiro: este parâmetro só aceita números inteiros", fnum(v)),
                    Some(v) => {
                        self.modo = Modo::Normal;
                        let row = self.num_row;
                        self.row = row;
                        self.aplica(|me| {
                            me.poe_valor(row, v);
                            me.revalida();
                        });
                        let nome = self.linhas().get(row).map(|x| x.0.clone()).unwrap_or_default();
                        self.avisa(&format!("{nome} = {}", fnum(v)));
                    }
                }
            }
            _ => {}
        }
    }

    /// Caractere de cada tecla (posição 0..14) dos códigos de página 1, 2 e 4 (a 3, liga/desliga, tem tratamento próprio).
    fn tab_pagina(&self) -> [u8; 15] {
        match self.pagina {
            2 => [b'N', b'{', b'k', b'}', 0, KEY_DEL, b'[', b'n', b']', 0x05, b'P', 0, b's', 0, b'p'],
            4 => [b'x', 0x12, b'm', b'f', 0, b',', b'u', b'b', 0x05, b'.', b'P', 0, b's', 0, b'p'],
            _ => [b'a', b'-', KEY_UP, b'+', KEY_DOWN, b'u', KEY_LEFT, 0, KEY_RIGHT, 0x05, b'P', b'v', b's', 0, b'p'],
        }
    }
    /// Ação que um caractere do teclado faz na tela atual (para o log): o rótulo da tecla do D6 que manda o mesmo
    /// caractere, ou o nome da ação das letras sem tecla.
    fn acao_char(&self, c: u8) -> String {
        let rot = |tk: &Tecla| format!("{}{}{}", tk.l1, if tk.l2.is_empty() { "" } else { " " }, tk.l2);
        if let Some(tab) = self.teclas_modal() {
            return match tab.iter().find(|x| x.3 == c || (c == b'\r' && x.3 == b'\n')) {
                Some((_, tk, _, _)) => rot(tk),
                None => String::from("(sem tecla neste diálogo)"),
            };
        }
        if self.modo != Modo::Normal {
            return String::new();
        }
        if c == b'o' {
            return match self.arquivo_sel() {
                Some((_, _, ext)) => format!("Trocar {}", if ext == "nbi" { "IR" } else { "modelo" }),
                None => String::from("Trocar (nenhum NAM/IR selecionado)"),
            };
        }
        if self.pagina != 3 {
            let leg = self.legenda();
            if let Some(pos) = self.tab_pagina().iter().position(|&x| x == c && x != 0) {
                return rot(&leg[pos]);
            }
        }
        String::from(match c {
            b'e' => "Lista de erros",
            b'u' | 0x1A => "Desfazer",
            0x12 | 0x19 => "Refazer",
            0x13 => "Gravar",
            b':' => "Linha de comando",
            b'?' => "Ajuda",
            b'v' | 0x09 => "Vista",
            b'm' => "MIDI",
            b' ' => "Liga/desliga o plugin",
            0x1B => "Página 1 (liga/desliga)",
            KEY_LEFT => "Plugin anterior",
            KEY_RIGHT => "Plugin seguinte",
            b'0'..=b'9' => "Digitar valor",
            _ => "",
        })
    }
    fn on_press_d6(&mut self, pos: usize) {
        if pos >= 10 && !(self.tela_numerica() && pos < 14) {
            if !self.fixas().iter().any(|x| x.0 == pos) {
                return; // tecla vazia nesta tela
            }
            match pos {
                10 => {
                    if self.fecha_dialogos() {
                        self.on_char(b'P');
                    }
                }
                11 if self.pagina == 3 => self.troca_cadeia(-1),
                13 if self.pagina == 3 => self.troca_cadeia(1),
                12 if self.pag_cadeias() => self.troca_cadeia(1), // página das cadeias: tecla 13 = cadeia próxima
                13 if self.pag_cadeias() => {
                    // ...e Gravar passou para a tecla 14
                    if self.fecha_dialogos() {
                        self.on_char(b's');
                    }
                }
                11 => self.troca_vista(0),
                12 => {
                    if self.fecha_dialogos() {
                        self.on_char(b's');
                    }
                }
                14 => {
                    if self.fecha_dialogos() {
                        self.on_char(b'p');
                    }
                }
                _ => {} // 13 = Menu: o framework trata (menu_pos)
            }
            return;
        }
        if let Some(tab) = self.teclas_modal() {
            // num diálogo só valem as teclas que o D6 está mostrando
            if let Some(&(_, _, _, c)) = tab.iter().find(|x| x.0 == pos) {
                self.on_char(c);
            }
            return;
        }
        if self.modo == Modo::Normal && self.pagina == 3 {
            match pos {
                _ => {
                    if let Some(j) = SLOTS3.iter().position(|&x| x == pos) {
                        let n = self.grupo * N3 + j;
                        self.aplica(|me| me.liga_desliga(n, None));
                        self.envia_icones();
                    }
                }
            }
            return;
        }
        // cruz central: 3 acima, 7 esquerda, 8 centro, 9 direita, 13 abaixo (posições 2, 6, 7, 8, 12)
        let c = {
            let tab = self.tab_pagina();
            if pos >= 10 {
                return; // fileira de baixo: tratada no começo de on_press_d6
            }
            if self.pagina == 1 && pos == 7 {
                self.liga_desliga_sel();
                return;
            }
            if (self.pagina == 1 || self.pagina == 2) && pos == 9 && self.arquivo_sel().is_some() {
                self.abre_troca();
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
    /// Como corrigir cada mensagem do verificador (rigpkg::check), em palavras e com a tecla.
    fn dica(msg: &str) -> String {
        let m = msg;
        let arquivo = |k: &str, ext: &str, pasta: &str| {
            let t = if ext == "nbi" { "IR" } else { "modelo" };
            format!("Escolha o arquivo: Ir ao item (F8) e, na página 2 ou 3, a tecla 10 \"Trocar {t}\" (F10 ou o) abre a lista dos .{ext} da pasta {pasta}/ do pacote ({k})")
        };
        if (m.contains("model=") || m.contains("falta model")) && (m.contains("invalido") || m.contains("falta")) {
            return arquivo("model", "nbn", "models");
        }
        if (m.contains(": ir=") || m.contains("falta ir")) && (m.contains("invalido") || m.contains("falta")) {
            return arquivo("ir", "nbi", "ir");
        }
        if m.contains("ramo vazio") {
            return "Acrescente um plugin à cadeia paralela vazia (página 2, tecla 1 Plugin novo) ou tire-a (página 3, tecla 1 Tirar cadeia paralela)".into();
        }
        if m.contains("nao e um numero") || m.contains("fora de ") {
            return "Ponha o valor dentro da faixa: Digitar valor (tecla 10) ou + / -".into();
        }
        if m.contains("desconhecido") {
            return "Plugin fora do catálogo LOPS: tire-o (página 3, tecla 6 Tirar plugin)".into();
        }
        if m.contains("chave desconhecida") {
            return "O plugin não tem esse argumento: tire o plugin e acrescente de novo".into();
        }
        if m.contains("custo estimado") {
            return "Board pesado demais: desligue (página 1) ou tire plugins até o custo ficar abaixo do limite".into();
        }
        if m.contains("sem nenhum estagio") {
            return "Acrescente ao menos um plugin (página 2, tecla 1 Plugin novo)".into();
        }
        if m.starts_with("eq ") {
            return "Ajuste freq, ganho e Q do EQ para dentro da faixa".into();
        }
        if m.starts_with("midi") {
            return "Abra os mapeamentos MIDI (m) e corrija ou apague a linha".into();
        }
        if m.starts_with("block") {
            return "Escolha o bloco 16, 32, 64 ou 128 (Pacote, linha bloco)".into();
        }
        if m.contains("in_gain/volume") {
            return "Ganho de entrada e volume de saída entre -60 e 60 dB".into();
        }
        if m.contains("nome") {
            return "Renomeie: r = board, Enter na linha nome do Pacote".into();
        }
        "Corrija o item indicado e grave de novo".into()
    }
    /// Onde está o problema da k-ésima mensagem igual: (board, nó, linha) para levar a seleção até lá.
    fn onde_erro(&self, bi: Option<usize>, msg: &str, k: usize) -> Option<(usize, usize, usize)> {
        let Some(bi) = bi else {
            return match msg {
                m if m.starts_with("block") => Some((self.b, 0, 1)),
                m if m.starts_with("canal") => Some((self.b, 0, 2)),
                m if m.starts_with("nome do pacote") => Some((self.b, 0, 0)),
                _ => None,
            };
        };
        let b = self.boards.get(bi)?;
        if msg.contains("ramo vazio") {
            let it = &b.items;
            let i = (0..it.len()).find(|&i| matches!(it[i], Item::Ramo(_)) && (i + 1 >= it.len() || matches!(it[i + 1], Item::Ramo(_))))?;
            return Some((bi, i + 2, 0));
        }
        if msg.starts_with("eq ") {
            let i = b.items.iter().position(|x| matches!(x, Item::St(Stage::Eq(_), false)))?;
            return Some((bi, i + 2, 0));
        }
        if let Some((id, resto)) = msg.split_once(": ") {
            if id.starts_with("com.") || rigpkg::known(id).is_some() {
                // chave: "model=..." / "falta model=..." / "chave desconhecida "x""
                let chave: &str = resto.strip_prefix("falta ").unwrap_or(resto).split(['=', ' ']).next().unwrap_or("");
                let k_ok = rigpkg::known(id);
                let ruim = |p: &PluginStage| -> bool {
                    let Some(kk) = k_ok else { return true };
                    if let Some((_, ext)) = kk.assets.iter().find(|(n, _)| *n == chave) {
                        let v = p.get(chave).unwrap_or("");
                        return v.is_empty() || !rigpkg::path_ok(v) || !v.ends_with(&format!(".{ext}"));
                    }
                    if let Some(&(_, lo, hi, _)) = kk.params.iter().find(|(n, _, _, _)| *n == chave) {
                        return p.get(chave).and_then(parse_f).is_none_or(|v| !(lo..=hi).contains(&v));
                    }
                    true
                };
                let cands: Vec<usize> = b
                    .items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, x)| match x {
                        Item::St(Stage::Plugin(p), false) if p.id == id && ruim(p) => Some(i),
                        _ => None,
                    })
                    .collect();
                let i = *cands.get(k).or(cands.first())?;
                let row = k_ok
                    .map(|kk| {
                        kk.assets
                            .iter()
                            .position(|(n, _)| *n == chave)
                            .or_else(|| kk.params.iter().position(|(n, _, _, _)| *n == chave).map(|r| r + kk.assets.len()))
                            .unwrap_or(0)
                    })
                    .unwrap_or(0);
                return Some((bi, i + 2, row));
            }
        }
        Some((bi, 1, 0))
    }
    /// Erros e avisos com o texto completo do verificador, como corrigir e onde: (erro?, board, msg, dica, onde).
    fn lista_erros(&self) -> Vec<(bool, Option<usize>, String, String, Option<(usize, usize, usize)>)> {
        let mut v = Vec::new();
        for (j, (sv, bi, m)) in self.issues.iter().enumerate() {
            let chave = m.split('"').next().unwrap_or(m);
            let k = self.issues[..j].iter().filter(|(_, b2, m2)| b2 == bi && m2.split('"').next().unwrap_or(m2) == chave).count();
            v.push((*sv == Severity::Error, *bi, m.clone(), Self::dica(m), self.onde_erro(*bi, m, k)));
        }
        // erros primeiro, depois os avisos
        v.sort_by_key(|x| !x.0);
        v
    }
    fn abre_erros(&mut self) {
        self.revalida();
        let l = self.lista_erros();
        if l.is_empty() {
            self.avisa("Nenhum erro: pode gravar");
            return;
        }
        for (i, (er, bi, m, d, _)) in l.iter().enumerate() {
            let bn = bi.and_then(|b| self.boards.get(b)).map(|b| format!("board \"{}\"", b.name)).unwrap_or_else(|| "pacote".into());
            let lg = format!("lista de erros {} {}/{} ({}): {} | como corrigir: {}", if *er { "erro" } else { "aviso" }, i + 1, l.len(), bn, m, d);
            self.dbg.linha("lista de erros", &lg);
        }
        self.err_sel = 0;
        self.modo = Modo::Erros;
    }
    fn tecla_erros(&mut self, c: u8) {
        let l = self.lista_erros();
        let n = l.len().max(1);
        match c {
            0x1B | b'e' => self.modo = Modo::Normal,
            KEY_UP => self.err_sel = (self.err_sel + n - 1) % n,
            KEY_DOWN => self.err_sel = (self.err_sel + 1) % n,
            b'\n' | b'\r' => {
                self.modo = Modo::Normal;
                if let Some((_, _, _, d, Some((b, cur, row)))) = l.get(self.err_sel).cloned() {
                    self.b = b.min(self.boards.len() - 1);
                    self.cur = cur.min(self.nos() - 1);
                    self.row = row;
                    self.avisa(&d);
                }
            }
            _ => {}
        }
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
                Item::Ramo(_) => {}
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
        let t0 = ulib::util::ticks();
        self.desenha_tela();
        let dt = ulib::util::ticks().saturating_sub(t0);
        self.us_desenho = (dt * 1_000_000 / ulib::util::tick_freq().max(1)) as u32;
        self.desenhos += 1;
        if self.desenhos == 1 || self.us_desenho > DBG_DESENHO_US {
            let (w, h) = self.g.as_ref().map(|g| (g.width, g.height)).unwrap_or((0, 0));
            let txt = format!("redesenho {} em {} ms ({}x{})", self.desenhos, self.us_desenho / 1000, w, h);
            self.ev(&txt);
        }
    }
    fn desenha_tela(&mut self) {
        let Some(mut g) = self.g.take() else { return };
        let w = g.width as i32;
        let h = g.height as i32;
        let mut ui = self.ui.take().unwrap_or_else(ui::Ui::abre);
        ui.tela(w, h);
        let us = || (ulib::util::ticks() * 1_000_000 / ulib::util::tick_freq().max(1)) as u32;
        let t0 = us();
        ui.fundo(g.buffer(), w, h, |s, ui| Self::cromo(s, ui, w));
        g.mark_all();
        let t1 = us();
        self.topo = ui.px(160);
        self.y_painel = if self.vista == 1 { h } else { h - ui.px(6) - ui.px(PAINEL_H) };
        match self.vista {
            2 => self.pedaleira_simples(&mut g, w, h),
            3 => self.pedaleira(&mut g, &mut ui, w, h),
            _ => self.vista_caixas(&mut g, &mut ui, w, h),
        }
        if self.vista != 1 {
            self.painel_parametros(&mut g, &mut ui, w, h);
        }
        let t2 = us();
        self.cabecalho(&mut g, &mut ui, w, h);
        let t3 = us();
        self.rodape(&mut g, &mut ui, w, h);
        let midi = matches!(self.modo, Modo::MidiLista | Modo::MidiAcao | Modo::MidiEspera | Modo::MidiConfirma);
        if midi || (self.modo == Modo::Cmd && self.modo_ant != Modo::Normal) {
            let ant = self.modo;
            if ant == Modo::Cmd {
                self.modo = self.modo_ant; // a janela de onde a linha ':' foi aberta
            }
            self.desenha_midi(&mut g, &mut ui, w, h);
            self.modo = ant;
            if ant == Modo::Cmd {
                self.rodape(&mut g, &mut ui, w, h);
            }
        }
        if self.modo == Modo::Escolhe {
            self.dlg_escolhe(&mut g, &mut ui, w, h);
        }
        if let Modo::Texto(_) = self.modo {
            self.dlg_nome(&mut g, &mut ui, w, h);
        }
        if self.modo == Modo::Numero {
            self.dlg_numero(&mut g, &mut ui, w, h);
        }
        if self.modo == Modo::Erros {
            self.dlg_erros(&mut g, &mut ui, w, h);
        }
        if self.ajuda {
            self.dlg_ajuda(&mut g, &mut ui, w, h);
        }
        if self.texto_ver.is_some() {
            self.dlg_texto(&mut g, &mut ui, w, h);
        }
        let t4 = us();
        g.mark_all();
        g.present();
        let t5 = us();
        self.partes = [t1 - t0, t2 - t1, t3 - t2, t4 - t3, t5 - t4];
        self.g = Some(g);
        self.ui = Some(ui);
    }

    /// Valor do parâmetro selecionado: (rótulo, texto, fração 0..1 na faixa, se houver faixa).
    fn valor_sel(&self) -> (String, String, Option<f32>) {
        self.valor_de(self.row)
    }
    /// (rótulo, texto, fração 0..1 na faixa) da linha `row` do nó selecionado.
    fn valor_de(&self, row: usize) -> (String, String, Option<f32>) {
        let linhas = self.linhas();
        let (rot, val) = linhas.get(row).cloned().unwrap_or_default();
        let n = self.items_len();
        let num: String = val.chars().take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.').collect();
        let v = parse_f(&num);
        let fr = |lo: f32, hi: f32| v.map(|x| if hi > lo { clamp((x - lo) / (hi - lo), 0.0, 1.0) } else { 0.0 });
        let frac = if self.cur == 1 {
            match row {
                0 => fr(-60.0, 60.0),
                r if r >= 2 => GATE_LIM.get(r - 2).and_then(|l| fr(l.0, l.1)),
                _ => None,
            }
        } else if self.cur == n + 2 {
            fr(-60.0, 60.0)
        } else if self.cur >= 2 && self.cur < n + 2 {
            match &self.boards[self.b].items[self.cur - 2] {
                Item::St(Stage::Eq(_), _) => match row {
                    1 => v.map(|x| clamp((ln(x.max(10.0)) - ln(10.0)) / (ln(20000.0) - ln(10.0)), 0.0, 1.0)),
                    2 => fr(-24.0, 24.0),
                    3 => fr(0.1, 20.0),
                    _ => None,
                },
                Item::St(Stage::Plugin(p), _) => rigpkg::known(&p.id).and_then(|k| {
                    row.checked_sub(k.assets.len()).and_then(|r| k.params.get(r)).and_then(|(_, lo, hi, _)| fr(*lo, *hi))
                }),
                _ => None,
            }
        } else {
            None
        };
        (rot, val, frac)
    }

    /// Cabeçalho em vidro fosco: marca, vistas, OFFLINE e versão; depois os controles (valor e custo em anéis,
    /// medidor do custo, board, cadeia/plugin/estágios, chave do plugin, estado do rigpkg e último MIDI).
    fn cabecalho(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let kf = ui.k();
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let (hx, hy, hw, hh) = (p(12), p(8), w - p(24), p(104));

        // ---- linha de cima: marca, [não gravado], vistas, OFFLINE, versão
        let ya = hy + p(9);
        let mut x = hx + p(18);
        s.contorno(x, ya + p(8), p(18), p(12), p(6), 1.8 * kf, ui::AC, 255);
        s.contorno(x + p(11), ya + p(8), p(18), p(12), p(6), 1.8 * kf, ui::AC, 255);
        x += p(38);
        x += ui.texto(s.b, w, h, x, ya, Est::Titulo, "Cadeia", ui::T1, 0) + p(8);
        x += ui.texto(s.b, w, h, x, ya, Est::Titulo, "LOPS", ui::AC, 0);
        if self.sujo() {
            x += p(16);
            s.disco((x + p(4)) as f32, (ya + p(15)) as f32, 3.5 * kf, ui::AC2, 255);
            ui.texto(s.b, w, h, x + p(12), ya + p(8), Est::Mini, "não gravado", ui::AC2, 0);
        }
        // vistas: 3 ícones, o ativo com fundo de tinta suave e um ponto embaixo
        let (cw, ch, gp) = (p(44), p(28), p(6));
        let x0 = w / 2 - (3 * cw + 2 * gp) / 2;
        let lv = ui.largura(Est::Rotulo, "VISTA", 2);
        ui.texto(s.b, w, h, x0 - lv - p(12), ya + p(8), Est::Rotulo, "VISTA", ui::T3, 2);
        for i in 0..3 {
            let cx = x0 + i * (cw + gp);
            let ativo = self.vista as i32 == i + 1;
            if ativo {
                s.painel(cx, ya, cw, ch, p(8), 0x33405F, 0x2A3550, 255);
                s.contorno(cx, ya, cw, ch, p(8), 1.0, 0x4A5A80, 255);
                s.disco((cx + cw / 2) as f32, (ya + ch + p(5)) as f32, 2.2 * kf, ui::AC, 255);
            }
            let c = if ativo { ui::T1 } else { ui::T3 };
            let (mx, my) = (cx + cw / 2, ya + ch / 2);
            match i {
                0 => {
                    for k in 0..3 {
                        s.contorno(mx - p(15) + k * p(11), my - p(5), p(8), p(10), p(2), 1.4 * kf, c, 255);
                    }
                }
                1 => {
                    s.contorno(mx - p(7), my - p(10), p(14), p(20), p(3), 1.4 * kf, c, 255);
                    s.contorno(mx - p(3), my - p(7), p(6), p(6), p(3), 1.2 * kf, c, 255);
                    s.contorno(mx - p(3), my + p(3), p(6), p(5), p(2), 1.2 * kf, c, 255);
                }
                _ => {
                    s.painel(mx - p(8), my - p(10), p(16), p(20), p(3), if ativo { 0xE04A4A } else { 0x6A7084 }, if ativo { 0x9C2630 } else { 0x4A5064 }, 255);
                    s.disco((mx - p(3)) as f32, (my - p(5)) as f32, 2.0 * kf, 0xE8E8EE, 255);
                    s.disco((mx + p(3)) as f32, (my - p(5)) as f32, 2.0 * kf, 0xE8E8EE, 255);
                    s.disco(mx as f32, (my + p(5)) as f32, 2.6 * kf, 0xC8CCD6, 255);
                }
            }
        }
        // versão e OFFLINE à direita
        let mut v = Text::<64>::new();
        let _ = write!(v, "{}", ulib::hud::VERSION);
        let lvv = ui.largura(Est::Mini, v.as_str(), 0);
        let xr = hx + hw - p(18);
        ui.texto(s.b, w, h, xr - lvv, ya + p(9), Est::Mini, v.as_str(), ui::T3, 0);
        let lo = ui.largura(Est::Rotulo, "OFFLINE", 1);
        let (ox, ow) = (xr - lvv - p(16) - lo - p(20), lo + p(20));
        s.painel(ox, ya + p(4), ow, p(20), p(10), 0x2A3142, 0x222838, 255);
        s.contorno(ox, ya + p(4), ow, p(20), p(10), 1.0, 0x3C4559, 255);
        ui.texto(s.b, w, h, ox + p(10), ya + p(7), Est::Rotulo, "OFFLINE", ui::T2, 1);

        // ---- linha dos controles
        let yb = hy + p(46);
        let mut x = hx + p(18);
        let (rot, val, frac) = self.valor_sel();
        let sep = |s: &mut ui::Sup, x: i32| s.caixa(x, yb + p(4), 1, p(46), 0x2E3852, 255);
        // VALOR (anel)
        let rr = p(18) as f32;
        let (cx, cy) = ((x + p(20)) as f32, (yb + p(26)) as f32);
        s.disco(cx, cy, rr - 4.0 * kf, 0x0C111C, 255);
        s.anel(cx, cy, rr, 3.2 * kf, frac.unwrap_or(0.0), ui::AC, 0x2A3349);
        if let Some(f) = frac {
            // ponteiro
            let a = core::f32::consts::PI * (0.75 + 1.5 * f);
            let (ca, sa) = (cos_(a), sin_(a));
            s.traco(cx + ca * rr * 0.25, cy + sa * rr * 0.25, cx + ca * (rr - 6.0 * kf), cy + sa * (rr - 6.0 * kf), 2.0 * kf, ui::T1, 255);
        }
        x += p(48);
        let mut lab = Text::<40>::new();
        for ch in rot.chars().take(14) {
            let _ = lab.write_char(ch.to_ascii_uppercase());
        }
        if lab.as_str().is_empty() {
            lab.push_str("VALOR");
        }
        ui.texto(s.b, w, h, x, yb + p(6), Est::Rotulo, lab.as_str(), ui::T3, 1);
        let vtxt = corta(ui, Est::Valor, &val, p(150));
        let lw = ui.texto(s.b, w, h, x, yb + p(22), Est::Valor, &vtxt, ui::T1, 0).max(ui.largura(Est::Rotulo, lab.as_str(), 1));
        x += lw.max(p(60)) + p(18);
        sep(&mut s, x);
        x += p(18);
        // CUSTO (anel + medidor vertical)
        let c = self.custo.get(self.b).copied().unwrap_or(0.0);
        let fc = c / rigpkg::COST_LIMIT_US;
        let corc = if fc > 1.0 { ui::ERRO } else if fc > 0.7 { ui::AVISO } else { ui::ON };
        let (cx, cy) = ((x + p(20)) as f32, (yb + p(26)) as f32);
        s.disco(cx, cy, rr - 4.0 * kf, 0x0C111C, 255);
        s.anel(cx, cy, rr, 3.2 * kf, fc, corc, 0x2A3349);
        let mut pc = Text::<16>::new();
        let _ = write!(pc, "{}%", (fc * 100.0) as i32);
        let lp = ui.largura(Est::Mini, pc.as_str(), 0);
        ui.texto(s.b, w, h, cx as i32 - lp / 2, cy as i32 - p(7), Est::Mini, pc.as_str(), ui::T2, 0);
        x += p(48);
        ui.texto(s.b, w, h, x, yb + p(6), Est::Rotulo, "CUSTO DO BOARD", ui::T3, 1);
        let mut ct = Text::<32>::new();
        let _ = write!(ct, "{} µs", c as i32);
        let l1 = ui.texto(s.b, w, h, x, yb + p(22), Est::Valor, ct.as_str(), if fc > 1.0 { ui::ERRO } else { ui::T1 }, 0);
        let mut lim = Text::<32>::new();
        let _ = write!(lim, "de {} µs", rigpkg::COST_LIMIT_US as i32);
        ui.texto(s.b, w, h, x + l1 + p(6), yb + p(28), Est::Mini, lim.as_str(), ui::T3, 0);
        x += (l1 + p(6) + ui.largura(Est::Mini, lim.as_str(), 0)).max(ui.largura(Est::Rotulo, "CUSTO DO BOARD", 1)) + p(12);
        s.medidor(x, yb + p(4), p(6), p(46), fc, corc);
        x += p(24);
        sep(&mut s, x);
        x += p(18);
        // BOARD (campo de preset)
        let mut bl = Text::<32>::new();
        let _ = write!(bl, "BOARD {} DE {}", self.b + 1, self.boards.len());
        ui.texto(s.b, w, h, x, yb + p(4), Est::Rotulo, bl.as_str(), ui::T3, 1);
        let fw = p(210);
        s.painel(x, yb + p(20), fw, p(30), p(7), 0x0B0F1A, 0x0E1320, 255);
        s.contorno(x, yb + p(20), fw, p(30), p(7), 1.0, 0x2E3852, 255);
        let nb = corta(ui, Est::Corpo, &self.boards[self.b].name, fw - p(40));
        ui.texto(s.b, w, h, x + p(10), yb + p(26), Est::Corpo, &nb, ui::T1, 0);
        let (vx, vy) = ((x + fw - p(18)) as f32, (yb + p(35)) as f32);
        s.traco(vx - 4.0 * kf, vy - 2.0 * kf, vx, vy + 2.0 * kf, 1.6 * kf, ui::T2, 255);
        s.traco(vx, vy + 2.0 * kf, vx + 4.0 * kf, vy - 2.0 * kf, 1.6 * kf, ui::T2, 255);
        x += fw + p(18);
        sep(&mut s, x);
        x += p(18);
        // CADEIA / PLUGIN / ESTÁGIOS
        let n = self.items_len();
        let cads = self.cadeias();
        let kcur = self.cadeia_do_no(self.cur);
        let (a0, b0) = cads[kcur];
        let mut c1 = Text::<16>::new();
        let _ = write!(c1, "{}/{}", kcur + 1, cads.len());
        let mut c2 = Text::<16>::new();
        if self.cur >= 2 && self.cur < n + 2 && self.cur - 2 >= a0 && self.cur - 2 < b0 {
            let _ = write!(c2, "{}/{}", self.cur - 2 - a0 + 1, b0 - a0);
        } else {
            c2.push_str("–");
        }
        let est = self.boards[self.b].items.iter().filter(|x| !matches!(x, Item::Ramo(_))).count();
        let mut c3 = Text::<16>::new();
        let _ = write!(c3, "{}/{}", est, rigpkg::MAX_STAGES);
        let cor_k = self.cor_cadeia(kcur);
        for (l, v) in [("CADEIA", c1.as_str()), ("PLUGIN", c2.as_str()), ("ESTÁGIOS", c3.as_str())] {
            ui.texto(s.b, w, h, x, yb + p(6), Est::Rotulo, l, if l == "CADEIA" { cor_k } else { ui::T3 }, 1);
            if l == "CADEIA" {
                // faixa da cor da cadeia atual sob o número
                s.painel(x, yb + p(46), ui.largura(Est::Rotulo, l, 1), p(4), p(2), cor_k, cor_k, 255);
            }
            let a = ui.texto(s.b, w, h, x, yb + p(22), Est::Valor, v, if l == "CADEIA" { cor_k } else { ui::T1 }, 0);
            x += a.max(ui.largura(Est::Rotulo, l, 1)) + p(20);
        }
        sep(&mut s, x);
        x += p(18);
        // chave do plugin selecionado
        match self.plugin_selecionado() {
            Some((nome, off)) => {
                let mut nm = Text::<24>::new();
                for ch in nome.chars().take(12) {
                    let _ = nm.write_char(ch.to_ascii_uppercase());
                }
                ui.texto(s.b, w, h, x, yb + p(6), Est::Rotulo, nm.as_str(), ui::T3, 1);
                s.pilula(x, yb + p(24), p(40), p(20), !off);
                ui.texto(s.b, w, h, x + p(48), yb + p(26), Est::Rotulo, if off { "OFF" } else { "ON" }, if off { ui::T3 } else { ui::ON }, 1);
                x += p(48) + ui.largura(Est::Rotulo, "OFF", 1).max(ui.largura(Est::Rotulo, nm.as_str(), 1) - p(48)) + p(18);
            }
            None => {
                ui.texto(s.b, w, h, x, yb + p(6), Est::Rotulo, "PLUGIN", ui::T3, 1);
                ui.texto(s.b, w, h, x, yb + p(24), Est::Corpo, "nenhum", ui::T3, 0);
                x += p(80);
            }
        }
        sep(&mut s, x);
        x += p(18);
        // estado (rigpkg::check), último MIDI e dicas
        let livre = xr - x;
        let mut st = Text::<240>::new();
        let mut cor = ui::ON;
        let mut ok = true;
        match self.issues.iter().find(|(_, bi, _)| bi.is_none() || *bi == Some(self.b)) {
            Some((sev, bi, m)) => {
                // o estado é do board inteiro: diz EM QUAL cadeia e plugin está o problema, para não parecer que é
                // do plugin selecionado (ex.: cadeia 2 com NAM sem arquivo, a cadeia 1 está certa)
                if let Some((_, no, _)) = self.onde_erro(*bi, m, 0) {
                    let n = self.items_len();
                    if no >= 2 && no < n + 2 {
                        let nome = match &self.boards[self.b].items[no - 2] {
                            Item::St(Stage::Plugin(p), _) => curto(&p.id).to_ascii_uppercase(),
                            Item::St(Stage::Eq(_), _) => "EQ".to_string(),
                            Item::Ramo(_) => "ramo".to_string(),
                        };
                        let _ = write!(st, "cadeia {}, {}: ", self.cadeia_do_no(no) + 1, nome);
                    }
                }
                let _ = write!(st, "{}", m);
                cor = if *sev == Severity::Error { ui::ERRO } else { ui::AVISO };
                ok = false;
            }
            None => st.push_str("cadeia válida: pode gravar"),
        }
        if self.n_off() > 0 && ok {
            st.clear();
            let _ = write!(st, "{} desligado(s) fora do rig.txt", self.n_off());
            cor = ui::AVISO;
            ok = false;
        }
        let (ix, iy) = (x as f32 + 6.0 * kf, (yb + p(12)) as f32);
        if ok {
            s.traco(ix - 5.0 * kf, iy, ix - 1.5 * kf, iy + 4.0 * kf, 2.2 * kf, cor, 255);
            s.traco(ix - 1.5 * kf, iy + 4.0 * kf, ix + 6.0 * kf, iy - 5.0 * kf, 2.2 * kf, cor, 255);
        } else {
            s.traco(ix - 6.0 * kf, iy + 5.0 * kf, ix, iy - 6.0 * kf, 1.8 * kf, cor, 255);
            s.traco(ix, iy - 6.0 * kf, ix + 6.0 * kf, iy + 5.0 * kf, 1.8 * kf, cor, 255);
            s.traco(ix - 6.0 * kf, iy + 5.0 * kf, ix + 6.0 * kf, iy + 5.0 * kf, 1.8 * kf, cor, 255);
            s.traco(ix, iy - 2.0 * kf, ix, iy + 1.5 * kf, 1.6 * kf, cor, 255);
        }
        let sttxt = corta(ui, Est::Corpo, st.as_str(), livre - p(22));
        ui.texto(s.b, w, h, x + p(20), yb + p(4), Est::Corpo, &sttxt, cor, 0);
        let mut mi = Text::<96>::new();
        match self.midi_ult {
            Some((a, b, c)) => {
                let _ = write!(mi, "último MIDI: {}", Self::desc_midi(a, b, c));
            }
            None => mi.push_str("último MIDI: nenhum"),
        }
        let mi2 = corta(ui, Est::Mini, mi.as_str(), livre);
        ui.texto(s.b, w, h, x, yb + p(26), Est::Mini, &mi2, ui::T3, 0);
        let mut dk = Text::<96>::new();
        let _ = write!(dk, "? ajuda · m MIDI · página {} de 4", num_pag(self.pagina));
        let dk2 = corta(ui, Est::Mini, dk.as_str(), livre);
        ui.texto(s.b, w, h, x, yb + p(40), Est::Mini, &dk2, ui::T3, 0);

        // ---- linha do pacote (nó 0)
        let (py, ph) = (hy + hh + p(8), p(32));
        if self.cur == 0 {
            // a moldura normal já está no fundo (cromo); selecionada, redesenha por cima
            s.painel(hx, py, hw, ph, p(9), 0x1C2A44, 0x15213A, 255);
            s.contorno(hx, py, hw, ph, p(9), 1.0, ui::AC, 255);
            s.caixa(hx + p(4), py + p(7), p(3), ph - p(14), ui::AC, 255);
        }
        let b = &self.base;
        let prazo_us = b.block as u64 * 1_000_000 / 48000;
        let mut itens: Vec<(&str, String)> = Vec::new();
        itens.push(("TAXA", format!("{} kHz", b.sample_rate / 1000)));
        itens.push(("BLOCO", format!("{} · {} µs", b.block, prazo_us)));
        itens.push(("ENTRADA", format!("{}", b.input)));
        itens.push(("DSP", taxa_txt(b.taxa_dsp).to_string()));
        itens.push(("THREADS", format!("{}", b.threads)));
        itens.push(("PACOTE", b.name.clone()));
        let mut x = hx + p(18);
        for (l, v) in &itens {
            let a = ui.texto(s.b, w, h, x, py + p(10), Est::Rotulo, l, ui::T3, 1);
            let bb = ui.texto(s.b, w, h, x + a + p(8), py + p(7), Est::Corpo, v, ui::T1, 0);
            x += a + p(8) + bb + p(26);
        }
        let mut rd = Text::<120>::new();
        let _ = write!(rd, "redesenhos {} · último {}.{} ms", self.desenhos, self.us_desenho / 1000, (self.us_desenho % 1000) / 100);
        let lr = ui.largura(Est::Mini, rd.as_str(), 0);
        if x < xr - lr - p(10) {
            ui.texto(s.b, w, h, xr - lr, py + p(10), Est::Mini, rd.as_str(), ui::T3, 0);
        }
    }

    /// O que nunca muda no cabeçalho (sombra, vidro, contornos, moldura da linha do pacote): vai para o fundo em cache.
    fn cromo(s: &mut ui::Sup, ui: &ui::Ui, w: i32) {
        let p = |v: i32| ui.px(v);
        let (hx, hy, hw, hh) = (p(12), p(8), w - p(24), p(104));
        s.sombra(hx, hy, hw, hh, p(14), p(18), p(6), 150);
        s.painel(hx, hy, hw, hh, p(14), 0x1C2439, 0x111726, 228);
        s.contorno(hx, hy, hw, hh, p(14), 1.0, 0x2E3852, 255);
        s.caixa(hx + p(14), hy + 1, hw - p(28), 1, 0xFFFFFF, 24);
        let (py, ph) = (hy + hh + p(8), p(32));
        s.painel(hx, py, hw, ph, p(9), 0x141B2A, 0x0F1420, 232);
        s.contorno(hx, py, hw, ph, p(9), 1.0, 0x283149, 255);
    }

    /// Vista 1: as cadeias como cartões, uma fileira por cadeia, e a lista de parâmetros do nó selecionado.
    fn vista_caixas(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let kf = ui.k();
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let n = self.items_len();
        let cads = self.cadeias();
        let ncad = cads.len();
        let kcur = self.cadeia_do_no(self.cur);
        let (bw, gap) = (p(170), p(24));
        let rh: i32 = if ncad <= 2 { p(88) } else { p(64) };
        let bh = rh - p(14);
        let r = p(10);
        let y0 = self.topo + p(18);
        let cap = (((w - p(48) + gap) / (bw + gap)) as usize).max(3);
        let mut fim_y = y0;
        for (k, &(a, bfim)) in cads.iter().enumerate() {
            let y = y0 + k as i32 * rh;
            fim_y = y + bh;
            // fundo da cadeia na cor dela (mais forte na cadeia atual)
            // (faixa cheia e opaca: o fundo inteiro da linha é da cadeia, visível à distância; a atual leva contorno dourado)
            let ck = self.cor_cadeia(k);
            let (ft, fb) = fundo_cadeia(ck, k == kcur);
            let tx_faixa = texto_sobre(ck);
            s.painel(p(12), y - p(5), w - p(24), bh + p(10), r + p(3), ft, fb, 255);
            if k == kcur && ncad > 1 {
                s.contorno(p(12), y - p(5), w - p(24), bh + p(10), r + p(3), 3.0 * kf, if lum(ck) > 150 { 0x10131A } else { 0xFFD54A }, 255);
            }
            let mut slots: Vec<usize> = Vec::new();
            slots.push(if k == 0 { 1 } else { a + 1 });
            for i in a..bfim {
                slots.push(i + 2);
            }
            slots.push(n + 2);
            let mut ini = 0usize;
            if slots.len() > cap && k == kcur {
                if let Some(pp) = slots.iter().position(|&x| x == self.cur) {
                    ini = (pp + 1).saturating_sub(cap).min(slots.len() - cap);
                }
            }
            let fim = (ini + cap).min(slots.len());
            for (j, &no) in slots[ini..fim].iter().enumerate() {
                let x = p(24) + j as i32 * (bw + gap);
                let eh_saida = no == n + 2;
                let sel = self.cur == no && (!eh_saida || k == ncad - 1);
                let eh_plug = !eh_saida && no >= 2 && matches!(self.boards[self.b].items[no - 2], Item::St(..));
                let off = eh_plug && matches!(self.boards[self.b].items[no - 2], Item::St(_, true));
                let (titulo, cor): (String, u32) = if no == 1 {
                    ("ENTRADA".to_string(), ui::AC)
                } else if eh_saida {
                    ("SAÍDA".to_string(), ui::AC)
                } else {
                    match &self.boards[self.b].items[no - 2] {
                        Item::Ramo(_) => (format!("CADEIA {}", k + 1), self.cor_cadeia(k)),
                        Item::St(Stage::Eq(_), _) => ("EQ".to_string(), 0x3BE0C0),
                        Item::St(Stage::Plugin(pl), _) => {
                            let c = match curto(&pl.id) {
                                "nam" => 0xC08CFF,
                                "ir" => 0xFFA24A,
                                "gate" => 0x36D1C4,
                                "gain" => 0x5FD08A, // verde (como no D6): vermelho fica só para erro
                                "delay" => 0x5C9DFF,
                                "octave" => 0xB98CFF,
                                _ => 0x6CC4FF,
                            };
                            (curto(&pl.id).to_ascii_uppercase(), c)
                        }
                    }
                };
                // cartão no TOM da cadeia (mais escuro que a faixa; o selecionado, menos escuro e com contorno
                // branco grosso). Nada de cinza: o cartão é inequivocamente da cor da cadeia.
                let cc = if sel { escurece(ck, 45) } else { escurece(ck, 105) };
                let tx = texto_sobre(cc);
                if sel {
                    s.sombra(x, y, bw, bh, r, p(18), p(6), 190);
                    s.painel(x, y, bw, bh, r, cc, cc, 255);
                    s.contorno(x - 1, y - 1, bw + 2, bh + 2, r + 1, 3.0 * kf, 0xFFFFFF, 255);
                    let cx = (x + bw / 2) as f32;
                    let ty = (y - p(5)) as f32;
                    s.traco(cx - 6.0 * kf, ty - 5.0 * kf, cx, ty, 2.0 * kf, tx_faixa, 255);
                    s.traco(cx, ty, cx + 6.0 * kf, ty - 5.0 * kf, 2.0 * kf, tx_faixa, 255);
                } else {
                    s.sombra(x, y, bw, bh, r, r + 6, 4, 120);
                    s.painel(x, y, bw, bh, r, cc, cc, 255);
                    s.contorno(x, y, bw, bh, r, 1.0, escurece(ck, 160), 255);
                }
                if eh_plug && !off {
                    // filete da cor da categoria no topo do cartão
                    s.painel(x + r, y + 1, bw - 2 * r, p(3), p(1), cor, cor, 200);
                }
                ui.texto(s.b, w, h, x + p(12), y + p(9), Est::Valor, &titulo, if off { mistura(cc, tx, 120) } else { tx }, 1);
                let mut sm = Text::<24>::new();
                if off {
                    ui.texto(s.b, w, h, x + p(12), y + bh - p(22), Est::Rotulo, "DESLIGADO", tx, 1);
                } else {
                    if eh_saida && k + 1 < ncad {
                        sm.push_str("soma");
                    } else {
                        self.resumo(no, &mut sm);
                    }
                    let t = corta(ui, Est::Corpo, sm.as_str(), bw - p(if eh_plug { 60 } else { 20 }));
                    ui.texto(s.b, w, h, x + p(12), y + bh - p(26), Est::Corpo, &t, tx, 0);
                }
                if eh_plug {
                    let (lx, ly) = ((x + bw - p(16)) as f32, (y + p(17)) as f32);
                    if off {
                        s.disco(lx, ly, 4.0 * kf, 0x343B4C, 255);
                    } else {
                        s.brilho(lx, ly, 13.0 * kf, ui::ON, 110);
                        s.disco(lx, ly, 4.0 * kf, 0xB8FFD6, 255);
                    }
                    s.pilula(x + bw - p(42), y + bh - p(24), p(30), p(15), !off);
                }
                if j + 1 < fim - ini {
                    let (ax, ay) = ((x + bw + p(5)) as f32, (y + bh / 2) as f32);
                    let bx = ax + (gap - p(10)) as f32;
                    s.traco(ax, ay, bx, ay, 2.0 * kf, tx_faixa, 255);
                    s.traco(bx - 4.0 * kf, ay - 4.0 * kf, bx, ay, 2.0 * kf, tx_faixa, 255);
                    s.traco(bx - 4.0 * kf, ay + 4.0 * kf, bx, ay, 2.0 * kf, tx_faixa, 255);
                }
            }
            let cy = (y + bh / 2) as f32;
            if ini > 0 {
                s.traco(p(12) as f32, cy - 6.0 * kf, p(6) as f32, cy, 2.2 * kf, ui::AVISO, 255);
                s.traco(p(6) as f32, cy, p(12) as f32, cy + 6.0 * kf, 2.2 * kf, ui::AVISO, 255);
            }
            if fim < slots.len() {
                let xx = (w - p(8)) as f32;
                s.traco(xx - 6.0 * kf, cy - 6.0 * kf, xx, cy, 2.2 * kf, ui::AVISO, 255);
                s.traco(xx, cy, xx - 6.0 * kf, cy + 6.0 * kf, 2.2 * kf, ui::AVISO, 255);
            }
        }

        // ---- parâmetros do nó atual
        let py = fim_y + p(18);
        let nome_no: String = if self.cur == 0 {
            "Pacote".to_string()
        } else if self.cur == 1 {
            "Entrada".to_string()
        } else if self.cur == n + 2 {
            "Saída".to_string()
        } else {
            match &self.boards[self.b].items[self.cur - 2] {
                Item::Ramo(_) => format!("Cadeia {}", kcur + 1),
                Item::St(Stage::Eq(_), _) => "EQ".to_string(),
                Item::St(Stage::Plugin(pl), _) => curto(&pl.id).to_ascii_uppercase(),
            }
        };
        let desl = self.cur >= 2 && self.cur < n + 2 && matches!(self.boards[self.b].items[self.cur - 2], Item::St(_, true));
        let a = ui.texto(s.b, w, h, p(26), py + p(5), Est::Rotulo, "PARÂMETROS", ui::T3, 2);
        let b2 = ui.texto(s.b, w, h, p(26) + a + p(12), py, Est::Valor, &nome_no, ui::T1, 0);
        if desl {
            ui.texto(s.b, w, h, p(26) + a + p(24) + b2, py + p(5), Est::Rotulo, "DESLIGADO · FORA DO ARQUIVO", ui::ERRO, 1);
        }
        let linhas = self.linhas();
        let rowh = p(30);
        let ini_y = py + p(32);
        let vis = (((h - p(52) - ini_y) / rowh).max(1)) as usize;
        let first = if self.row >= vis { self.row + 1 - vis } else { 0 };
        let mostra = linhas.len().saturating_sub(first).min(vis) as i32;
        if mostra > 0 {
            s.cartao(p(16), ini_y - p(6), w - p(32), mostra * rowh + p(12), p(12), false);
        }
        let xv = p(36) + p(250);
        for (i, (rot, val)) in linhas.iter().enumerate().skip(first).take(vis) {
            let y = ini_y + (i - first) as i32 * rowh;
            let sel = i == self.row;
            if sel {
                s.painel(p(22), y, w - p(44), rowh - p(2), p(7), 0x24375C, 0x1B2B4A, 255);
                s.caixa(p(22), y + p(6), p(3), rowh - p(14), ui::AC, 255);
            } else if i > first {
                s.caixa(p(36), y - 1, w - p(72), 1, 0x232B3E, 255);
            }
            let (_, asc) = ui.metricas(Est::Corpo);
            let ty = y + (rowh - p(2)) / 2 - asc * 2 / 3;
            ui.texto(s.b, w, h, p(36), ty, Est::Corpo, rot, if sel { ui::T1 } else { ui::T2 }, 0);
            let vt = corta(ui, Est::Corpo, val, w - xv - p(240));
            ui.texto(s.b, w, h, xv, ty, Est::Corpo, &vt, if sel { 0xFFFFFF } else { ui::T1 }, 0);
            if sel {
                if let Some(pt) = self.passo_txt(i) {
                    ui.texto_d(s.b, w, h, w - p(36), ty, Est::Corpo, &format!("{pt} · Enter digita"), if self.fino { ui::AC2 } else { ui::T3 }, 0);
                }
            }
            if let Some((0, _, ext)) = self.arquivo_sel().filter(|a| a.0 == i) {
                ui.texto_d(s.b, w, h, w - p(36), ty, Est::Corpo, &format!("Trocar: {}", self.tecla_troca(ext)), ui::AC2, 0);
            }
        }
    }

    /// Painel de parâmetros das vistas 2 e 3, embaixo (como a lista da vista 1), no material da pedaleira:
    /// placa de alumínio escuro anodizado com parafusos, nome do nó com o LED do pedal, e uma célula por
    /// parâmetro (rótulo, valor e régua da faixa); a célula selecionada leva o dourado do halo do pedal.
    fn painel_parametros(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let kf = ui.k();
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let (x0, y0, pw, ph) = (p(12), self.y_painel, w - p(24), p(PAINEL_H));
        const OURO: u32 = 0xFFD54A;
        s.sombra(x0, y0, pw, ph, p(10), p(14), p(4), 170);
        s.painel(x0, y0, pw, ph, p(10), 0x2B2E35, 0x16181D, 255);
        s.contorno(x0, y0, pw, ph, p(10), 1.0, 0x41464F, 255);
        s.caixa(x0 + p(10), y0 + 1, pw - p(20), 1, 0xFFFFFF, 40);
        s.caixa(x0 + p(10), y0 + ph - 2, pw - p(20), 1, 0x000000, 120);
        for sx in [x0 + p(11), x0 + pw - p(11)] {
            for sy in [y0 + p(11), y0 + ph - p(11)] {
                s.disco(sx as f32, sy as f32, 3.4 * kf, 0x8C929C, 255);
                s.traco(sx as f32 - 2.2 * kf, sy as f32, sx as f32 + 2.2 * kf, sy as f32, 1.1 * kf, 0x3A3E46, 255);
            }
        }
        // nó selecionado: LED + nome + o que é
        let n = self.items_len();
        let (nome, sub, cor, off): (String, String, u32, bool) = if self.cur == 0 {
            ("Pacote".into(), "PARÂMETROS".into(), ui::AC, false)
        } else if self.cur == 1 {
            ("Entrada".into(), "GANHO E GATE".into(), ui::AC, false)
        } else if self.cur == n + 2 {
            ("Saída".into(), "VOLUME".into(), ui::AC, false)
        } else {
            match &self.boards[self.b].items[self.cur - 2] {
                Item::Ramo(_) => (format!("Cadeia {}", self.cadeia_do_no(self.cur) + 1), "CADEIA PARALELA".into(), ui::AVISO, false),
                Item::St(st, off) => {
                    let nm = match st {
                        Stage::Eq(_) => "EQ".to_string(),
                        Stage::Plugin(pl) => curto(&pl.id).to_ascii_uppercase(),
                    };
                    let cat = match st {
                        Stage::Plugin(pl) => categoria(&pl.id).0.to_ascii_uppercase(),
                        _ => "EQ INTERNO".to_string(),
                    };
                    (nm, if *off { "DESLIGADO".into() } else { cat }, PLUG_COR[plug_idx(st)], *off)
                }
            }
        };
        let lx = x0 + p(30);
        let (ledx, ledy) = (lx as f32, (y0 + ph / 2) as f32);
        let sem_arquivo = self.linhas().iter().any(|(_, v)| v.starts_with("(escolha"));
        if sem_arquivo {
            s.brilho(ledx, ledy, 14.0 * kf, ui::ERRO, 140);
            s.disco(ledx, ledy, 5.0 * kf, 0xFF9AA6, 255);
        } else if off {
            s.disco(ledx, ledy, 5.0 * kf, 0x3A1C1E, 255);
        } else {
            s.brilho(ledx, ledy, 14.0 * kf, ui::ON, 120);
            s.disco(ledx, ledy, 5.0 * kf, 0xB8FFD6, 255);
        }
        let nx = lx + p(16);
        let bloco = p(210);
        let nt = corta(ui, Est::Titulo, &nome, bloco - p(30));
        ui.texto(s.b, w, h, nx, y0 + p(12), Est::Titulo, &nt, if off { ui::T2 } else { ui::T1 }, 0);
        s.caixa(nx, y0 + p(44), p(18), p(3), if off { 0x5A5F6A } else { cor }, 255);
        ui.texto(s.b, w, h, nx + p(24), y0 + p(40), Est::Rotulo, &sub, if off { ui::ERRO } else { ui::T2 }, 1);
        let sx = x0 + bloco + p(20);
        s.caixa(sx, y0 + p(12), 1, ph - p(24), 0x0B0C0F, 255);
        s.caixa(sx + 1, y0 + p(12), 1, ph - p(24), 0x464B55, 255);
        // células dos parâmetros (janela em volta do selecionado se não couberem)
        let linhas = self.linhas();
        let nl = linhas.len();
        let cx0 = sx + p(14);
        let disp = x0 + pw - p(26) - cx0;
        if nl == 0 {
            ui.texto(s.b, w, h, cx0, y0 + p(26), Est::Corpo, "sem parâmetros", ui::T3, 0);
            return;
        }
        let minw = p(150);
        let vis = ((disp / minw).max(1) as usize).min(nl);
        let first = if self.row >= vis { self.row + 1 - vis } else { 0 }.min(nl - vis);
        // um parâmetro só, de texto (ramo, arquivo): a célula se alarga para o texto caber
        let larga = nl == 1 && self.valor_de(0).2.is_none();
        let cw = if larga { disp.min(p(900)) } else { (disp / vis as i32).min(p(230)) };
        for (j, i) in (first..first + vis).enumerate() {
            let (rot, val, frac) = self.valor_de(i);
            let x = cx0 + j as i32 * cw;
            let sel = i == self.row;
            let (iw, iy, ih) = (cw - p(8), y0 + p(8), ph - p(16));
            let falta = val.starts_with("(escolha");
            if falta {
                s.painel(x, iy, iw, ih, p(8), 0x3A1C22, 0x2A1418, 255);
                s.contorno(x, iy, iw, ih, p(8), if sel { 2.0 * kf } else { 1.5 * kf }, ui::ERRO, 255);
            } else if sel {
                s.painel(x, iy, iw, ih, p(8), 0x3A3422, 0x272317, 255);
                s.contorno(x, iy, iw, ih, p(8), 1.5 * kf, OURO, 255);
            } else {
                s.painel(x, iy, iw, ih, p(8), 0x20232A, 0x1A1C21, 255);
                s.contorno(x, iy, iw, ih, p(8), 1.0, 0x30343C, 255);
            }
            let mut lab = String::new();
            for ch in rot.chars() {
                lab.extend(ch.to_uppercase());
            }
            if falta {
                lab.push_str(" · FALTA");
            }
            if self.arquivo_sel().is_some_and(|a| a.0 == i) {
                lab.push_str(if self.pagina <= 2 { " · TECLA 10 TROCAR" } else { " · TROCAR: PÁG. 2 TECLA 10 OU O" });
            }
            let lab = corta(ui, Est::Rotulo, &lab, iw - p(20));
            ui.texto(s.b, w, h, x + p(10), iy + p(7), Est::Rotulo, &lab, if sel { OURO } else { ui::T2 }, 1);
            if sel {
                if let Some(pt) = self.passo_txt(i) {
                    ui.texto_d(s.b, w, h, x + iw - p(10), iy + p(8), Est::Mini, &pt, if self.fino { OURO } else { ui::T3 }, 0);
                }
            }
            let vt: &str = if val.contains('/') && !val.starts_with('(') { val.rsplit('/').next().unwrap_or("") } else { &val };
            let vt = corta(ui, Est::Valor, vt, iw - p(20));
            ui.texto(s.b, w, h, x + p(10), iy + p(22), Est::Valor, &vt, if off { ui::T2 } else { ui::T1 }, 0);
            if let Some(f) = frac {
                let (bx, by, bw) = (x + p(10), iy + ih - p(11), iw - p(20));
                s.painel(bx, by, bw, p(4), p(2), 0x0B0C10, 0x0B0C10, 255);
                let fw = ((bw as f32) * f.clamp(0.0, 1.0)) as i32;
                if fw > 0 {
                    s.painel(bx, by, fw.max(p(4)), p(4), p(2), if sel { OURO } else { 0xAEB6C4 }, if sel { 0xE0A92A } else { 0x8C94A4 }, 255);
                }
            }
        }
        // há mais parâmetros fora da janela: setas nas pontas
        let my = (y0 + ph / 2) as f32;
        if first > 0 {
            let xx = (cx0 - p(6)) as f32;
            s.traco(xx, my - 6.0 * kf, xx - 5.0 * kf, my, 2.0 * kf, OURO, 255);
            s.traco(xx - 5.0 * kf, my, xx, my + 6.0 * kf, 2.0 * kf, OURO, 255);
        }
        if first + vis < nl {
            let xx = (cx0 + vis as i32 * cw - p(2)) as f32;
            s.traco(xx, my - 6.0 * kf, xx + 5.0 * kf, my, 2.0 * kf, OURO, 255);
            s.traco(xx + 5.0 * kf, my, xx, my + 6.0 * kf, 2.0 * kf, OURO, 255);
        }
    }

    /// Linha ':' e a mensagem da última ação, numa faixa no rodapé (some na próxima tecla).
    fn rodape(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let fh = p(38);
        // nas vistas 2 e 3 a faixa fica logo acima do painel de parâmetros (não cobre os valores)
        let h = if self.vista == 1 { h } else { self.y_painel - p(4) };
        if self.modo == Modo::Cmd {
            s.caixa(0, h - fh, w, fh, 0x05070C, 235);
            s.caixa(0, h - fh, w, 1, ui::AC, 160);
            let a = ui.texto(s.b, w, h, p(24), h - fh + p(9), Est::Valor, ":", ui::AC, 0);
            let b = ui.texto(s.b, w, h, p(24) + a + p(4), h - fh + p(9), Est::Valor, self.buf.as_str(), ui::T1, 0);
            s.caixa(p(24) + a + p(6) + b, h - fh + p(10), p(2), p(20), ui::AC, 255);
        } else if !self.msg.as_str().is_empty() {
            s.caixa(0, h - fh, w, fh, 0x05070C, 235);
            s.caixa(0, h - fh, w, 1, 0x2E3852, 255);
            s.disco(p(30) as f32, (h - fh / 2) as f32, 3.5 * ui.k(), ui::AC2, 255);
            let m = corta(ui, Est::Corpo, self.msg.as_str(), w - p(80));
            ui.texto(s.b, w, h, p(44), h - fh + p(9), Est::Corpo, &m, ui::T1, 0);
        }
    }

    /// Fundo escurecido e um cartão centrado para os diálogos; devolve (x, y) do cartão.
    fn modal(s: &mut ui::Sup, w: i32, h: i32, pw: i32, ph: i32, r: i32) -> (i32, i32) {
        s.escurece(0, 0, w, h);
        let (x, y) = (w / 2 - pw / 2, (h / 2 - ph / 2).max(4));
        s.sombra(x, y, pw, ph, r, r + 16, 8, 200);
        s.painel(x, y, pw, ph, r, 0x1A2234, 0x111725, 255);
        s.contorno(x, y, pw, ph, r, 1.0, 0x34405E, 255);
        s.caixa(x + r, y + 1, pw - 2 * r, 1, 0xFFFFFF, 26);
        (x, y)
    }

    fn dlg_escolhe(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        if self.troca {
            self.dlg_troca(g, ui, w, h);
            return;
        }
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let qtd = self.lista_novos();
        let rowh = p(30);
        let ph = qtd as i32 * rowh + p(86);
        let pw = p(460);
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        let (tit, dica) = if self.cadeia_nova {
            ("Nova cadeia paralela: primeiro plugin", "↑ ↓ escolhe · Enter ou Acrescentar (F8) · Esc ou Cancelar (F5): não cria a cadeia")
        } else {
            ("Plugin novo", "↑ ↓ escolhe · Enter ou Acrescentar (F8) · Esc ou Cancelar (F5) desiste")
        };
        ui.texto(s.b, w, h, px + p(22), py + p(16), Est::Titulo, tit, ui::T1, 0);
        ui.texto(s.b, w, h, px + p(22), py + p(48), Est::Mini, dica, ui::T3, 0);
        for i in 0..qtd {
            let y = py + p(70) + i as i32 * rowh;
            let sel = i == self.pick;
            if sel {
                s.painel(px + p(12), y, pw - p(24), rowh - p(2), p(7), 0x24375C, 0x1B2B4A, 255);
                s.caixa(px + p(12), y + p(6), p(3), rowh - p(14), ui::AC, 255);
            }
            let nm = self.nome_novo(i);
            ui.texto(s.b, w, h, px + p(28), y + p(5), Est::Corpo, &nm, if sel { ui::T1 } else { ui::T2 }, 0);
        }
    }

    /// Trocar arquivo: os .nbn (models/) ou .nbi (ir/) da pasta do pacote, com o atual marcado; rola com a seleção.
    fn dlg_troca(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let lista = self.arquivos_sel().to_vec();
        let atual = self.valor_arquivo();
        let ext = self.arquivo_sel().map(|x| x.2).unwrap_or("nbn");
        let rowh = p(30);
        if lista.is_empty() {
            let o = self.onde_por(ext);
            let pw = (w - p(40)).min(p(1100));
            let (px, py) = Self::modal(&mut s, w, h, pw, p(200), p(14));
            let tit = if ext == "nbi" { "Trocar IR: nenhum arquivo" } else { "Trocar modelo do NAM: nenhum arquivo" };
            ui.texto(s.b, w, h, px + p(22), py + p(16), Est::Titulo, tit, ui::ERRO, 0);
            for (k, l) in o.iter().enumerate() {
                let t = corta(ui, Est::Corpo, l, pw - p(44));
                ui.texto(s.b, w, h, px + p(22), py + p(62) + k as i32 * p(32), Est::Corpo, &t, if k == 1 { ui::AC2 } else { ui::T1 }, 0);
            }
            ui.texto(s.b, w, h, px + p(22), py + p(166), Est::Mini, "Esc ou Cancelar (F5) fecha", ui::T3, 0);
            return;
        }
        let cabem = (((h - p(150)) / rowh).max(1) as usize).min(lista.len().max(1));
        let ini = if self.pick >= cabem { self.pick + 1 - cabem } else { 0 };
        let ph = cabem as i32 * rowh + p(86);
        let pw = (w - p(40)).min(p(760));
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        let tit = if ext == "nbi" {
            format!("Trocar IR ({} arquivo(s) em ir/)", lista.len())
        } else {
            format!("Trocar modelo do NAM ({} arquivo(s) em models/)", lista.len())
        };
        ui.texto(s.b, w, h, px + p(22), py + p(16), Est::Titulo, &tit, ui::T1, 0);
        ui.texto(s.b, w, h, px + p(22), py + p(48), Est::Mini, "↑ ↓ escolhe · Enter ou Escolher (F8) troca · Esc ou Cancelar (F5) desiste", ui::T3, 0);
        for i in ini..(ini + cabem).min(lista.len()) {
            let y = py + p(70) + (i - ini) as i32 * rowh;
            let sel = i == self.pick;
            if sel {
                s.painel(px + p(12), y, pw - p(24), rowh - p(2), p(7), 0x24375C, 0x1B2B4A, 255);
                s.caixa(px + p(12), y + p(6), p(3), rowh - p(14), ui::AC, 255);
            }
            let nm = if lista[i] == atual { format!("{}   · atual", lista[i]) } else { lista[i].clone() };
            let nm = corta(ui, Est::Corpo, &nm, pw - p(60));
            ui.texto(s.b, w, h, px + p(28), y + p(5), Est::Corpo, &nm, if sel { ui::T1 } else { ui::T2 }, 0);
        }
    }

    fn dlg_nome(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let (pw, ph) = (p(640), p(132));
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        let tit = if self.modo == Modo::Texto(1) { "Nome do board" } else { "Nome do pacote" };
        ui.texto(s.b, w, h, px + p(22), py + p(16), Est::Titulo, tit, ui::T1, 0);
        ui.texto_d(s.b, w, h, px + pw - p(22), py + p(24), Est::Mini, "Enter confirma · Esc cancela", ui::T3, 0);
        let (fx, fy, fw, fh) = (px + p(22), py + p(64), pw - p(44), p(40));
        s.painel(fx, fy, fw, fh, p(8), 0x0A0E18, 0x0D121E, 255);
        s.contorno(fx, fy, fw, fh, p(8), 1.5, ui::AC, 255);
        let a = ui.texto(s.b, w, h, fx + p(12), fy + p(10), Est::Valor, self.buf.as_str(), ui::T1, 0);
        s.caixa(fx + p(14) + a, fy + p(9), p(2), p(22), ui::AC, 255);
    }

    /// Lista de erros: cada um com o texto completo do verificador, onde está e como corrigir; Enter leva ao item.
    fn dlg_erros(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let l = self.lista_erros();
        let ne = l.iter().filter(|x| x.0).count();
        let rowh = p(84);
        let pw = (w - p(40)).min(p(1180));
        let cab = p(64);
        let cabem = (((h - p(60) - cab - p(40)) / rowh).max(1) as usize).min(l.len().max(1));
        let ph = cab + cabem as i32 * rowh + p(40);
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        let tit = format!("{} erro{} · {} aviso{}", ne, if ne == 1 { "" } else { "s" }, l.len() - ne, if l.len() - ne == 1 { "" } else { "s" });
        ui.texto(s.b, w, h, px + p(22), py + p(16), Est::Titulo, &tit, if ne > 0 { ui::ERRO } else { ui::T1 }, 0);
        ui.texto_d(s.b, w, h, px + pw - p(22), py + p(24), Est::Mini, "↑ ↓ escolhe · Enter ou Ir ao item (F8) · Esc ou Fechar (F5)", ui::T3, 0);
        let sel = self.err_sel.min(l.len().saturating_sub(1));
        let ini = if sel >= cabem { sel + 1 - cabem } else { 0 };
        for (k, (er, bi, m, d, onde)) in l.iter().enumerate().skip(ini).take(cabem) {
            let y = py + cab + (k - ini) as i32 * rowh;
            if k == sel {
                s.painel(px + p(12), y, pw - p(24), rowh - p(6), p(8), 0x24375C, 0x1B2B4A, 255);
                s.caixa(px + p(12), y + p(8), p(3), rowh - p(22), ui::AC, 255);
            }
            let bn = bi.and_then(|b| self.boards.get(b)).map(|b| format!("BOARD \"{}\"", b.name)).unwrap_or_else(|| "PACOTE".into());
            let lugar = match onde {
                Some((_, c, _)) if *c >= 2 => format!("{bn} · ITEM {}", c - 1),
                _ => bn,
            };
            let a = ui.texto(s.b, w, h, px + p(28), y + p(8), Est::Rotulo, if *er { "ERRO" } else { "AVISO" }, if *er { ui::ERRO } else { ui::AVISO }, 1);
            ui.texto(s.b, w, h, px + p(40) + a, y + p(8), Est::Rotulo, &lugar, ui::T2, 1);
            let mt = corta(ui, Est::Corpo, m, pw - p(60));
            ui.texto(s.b, w, h, px + p(28), y + p(26), Est::Corpo, &mt, ui::T1, 0);
            let dt = corta(ui, Est::Corpo, &format!("Como corrigir: {d}"), pw - p(60));
            ui.texto(s.b, w, h, px + p(28), y + p(50), Est::Corpo, &dt, ui::AC2, 0);
        }
        if l.len() > cabem {
            let info = format!("{}–{} de {}", ini + 1, ini + cabem, l.len());
            ui.texto_d(s.b, w, h, px + pw - p(22), py + ph - p(28), Est::Mini, &info, ui::T3, 0);
        }
    }

    /// Diálogo "digitar valor": nó e parâmetro, campo com o valor (o atual selecionado até o 1º dígito), faixa,
    /// padrão e passo do plugin, e o erro de validação (o diálogo fica aberto até o valor ser aceito ou cancelado).
    fn dlg_numero(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let (pw, ph) = (p(620), p(232));
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        let n = self.items_len();
        let no = if self.cur == 0 {
            "Pacote".to_string()
        } else if self.cur == 1 {
            "Entrada".to_string()
        } else if self.cur == n + 2 {
            "Saída".to_string()
        } else {
            match &self.boards[self.b].items[self.cur - 2] {
                Item::St(Stage::Eq(_), _) => "EQ".to_string(),
                Item::St(Stage::Plugin(pl), _) => curto(&pl.id).to_ascii_uppercase(),
                _ => String::new(),
            }
        };
        let par = self.linhas().get(self.num_row).map(|x| x.0.clone()).unwrap_or_default();
        ui.texto(s.b, w, h, px + p(22), py + p(16), Est::Titulo, &format!("{no} · {par}"), ui::T1, 0);
        ui.texto_d(s.b, w, h, px + pw - p(22), py + p(24), Est::Mini, "Enter OK · Esc cancela", ui::T3, 0);
        let (fx, fy, fw, fh) = (px + p(22), py + p(60), pw - p(44), p(46));
        s.painel(fx, fy, fw, fh, p(8), 0x0A0E18, 0x0D121E, 255);
        s.contorno(fx, fy, fw, fh, p(8), 1.5, if self.num_erro.is_empty() { ui::AC } else { ui::ERRO }, 255);
        let txt = self.buf.as_str().to_string();
        let lt = ui.largura(Est::Titulo, &txt, 0);
        if self.num_novo && !txt.is_empty() {
            // valor atual selecionado: o 1º dígito o substitui
            s.caixa(fx + p(12), fy + p(8), lt + p(4), fh - p(16), ui::AC, 90);
        }
        ui.texto(s.b, w, h, fx + p(14), fy + p(8), Est::Titulo, &txt, ui::T1, 0);
        if !self.num_novo {
            s.caixa(fx + p(16) + lt, fy + p(9), p(2), fh - p(18), ui::AC, 255);
        }
        if let Some(f) = self.faixa(self.num_row) {
            let v = self.valor_num(self.num_row).unwrap_or(f.def);
            let info = format!(
                "faixa {} a {} · padrão {} · {}{}",
                fnum(f.lo),
                fnum(f.hi),
                fnum(f.def),
                self.passo_txt(self.num_row).unwrap_or_default(),
                if f.int { " · só inteiros" } else { "" }
            );
            let _ = v;
            ui.texto(s.b, w, h, px + p(22), py + p(120), Est::Corpo, &info, ui::T2, 0);
        }
        if !self.num_erro.is_empty() {
            let e = corta(ui, Est::Corpo, &self.num_erro, pw - p(44));
            ui.texto(s.b, w, h, px + p(22), py + p(150), Est::Corpo, &e, ui::ERRO, 0);
        }
        let dica = if self.num_novo { "o valor atual está selecionado: o primeiro dígito o substitui · Backspace apaga · - troca o sinal" } else { "dígitos, ponto ou vírgula · - troca o sinal · Backspace apaga" };
        ui.texto(s.b, w, h, px + p(22), py + ph - p(36), Est::Mini, dica, ui::T3, 0);
    }

    /// Texto rolável (diff com cores: removido em vermelho, acrescentado em verde, blocos em azul).
    fn dlg_texto(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        let Some((tit, l)) = self.texto_ver.as_ref() else { return };
        let rowh = p(19);
        let pw = (w - p(40)).min(p(1180));
        let ph = h - p(40);
        let cab = p(60);
        let cabem = ((ph - cab - p(16)) / rowh).max(1) as usize;
        let ini = self.texto_rol.min(l.len().saturating_sub(cabem));
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        ui.texto(s.b, w, h, px + p(22), py + p(14), Est::Titulo, tit, ui::T1, 0);
        let fim = (ini + cabem).min(l.len());
        let dica = format!("linhas {}–{} de {} · ↑↓ PgUp PgDn rolam · Esc fecha", ini + 1, fim, l.len());
        ui.texto_d(s.b, w, h, px + pw - p(22), py + p(22), Est::Mini, &dica, ui::T3, 0);
        for (k, li) in l[ini..fim].iter().enumerate() {
            let y = py + cab + k as i32 * rowh;
            let (cor, fundo) = if li.starts_with("+++") || li.starts_with("---") {
                (ui::T1, None)
            } else if li.starts_with('+') {
                (ui::ON, Some(0x3BE08A))
            } else if li.starts_with('-') {
                (ui::ERRO, Some(0xFF5468))
            } else if li.starts_with("@@") {
                (ui::AC, None)
            } else if li.starts_with('#') || li.starts_with("    cp ") {
                (ui::AC2, None)
            } else {
                (ui::T2, None)
            };
            if let Some(f) = fundo {
                s.caixa(px + p(14), y - p(2), pw - p(28), rowh, f, 22);
            }
            ui.texto(s.b, w, h, px + p(22), y, Est::Corpo, li, cor, 0);
        }
    }

    fn dlg_ajuda(&mut self, g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32) {
        use ui::Est;
        let alta = ui.alta;
        let p = move |v: i32| if alta { v * 3 / 2 } else { v };
        let mut s = ui::Sup { b: g.buffer(), w, h };
        const AJ: [(&str, &str); 24] = [
            ("↑  ↓", "parâmetro acima / abaixo"),
            ("←  →", "plugin anterior / seguinte"),
            ("Espaço", "liga / desliga o plugin selecionado"),
            ("-   +", "diminuir / aumentar o valor"),
            ("PgDn  PgUp", "diminuir / aumentar em passo grande"),
            ("Enter  0-9", "digitar o valor (Esc cancela)"),
            ("f", "passo fino / normal"),
            ("e", "lista de erros: como corrigir e ir ao item"),
            ("o", "trocar o modelo do NAM / a resposta do IR (lista)"),
            (",   .", "board anterior / seguinte"),
            ("[   ]", "mover o plugin para trás / frente"),
            ("{   }", "plugin para a cadeia acima / abaixo"),
            ("k   j", "cadeia anterior / seguinte"),
            ("n   N", "nova cadeia paralela / tirar cadeia"),
            ("a  Insert", "plugin novo"),
            ("d  Delete", "tirar o plugin"),
            ("b   x   r", "novo board / tirar board / renomear"),
            ("u  Ctrl+Z", "desfazer  (Ctrl+R ou Ctrl+Y refaz)"),
            (":w  ZZ  Ctrl+S", "gravar versão nova (:hist, :diff N); :q sai"),
            (":plugin id k=v", "acrescentar plugin pelo id (de terceiros)"),
            ("v  Tab", "vista: caixas, pedaleira, realista"),
            ("m  :midi", "mapeamentos MIDI  (:aprender = novo)"),
            ("Enter  Esc", "OK / voltar ou cancelar  (p = página do D6)"),
            ("F1–F12, Shift+F1–F3", "as 15 teclas do D6 (tecla n = Fn)"),
        ];
        let rowh = p(22);
        let leg_h = p(3 * 40 + 10);
        let pw = (w - p(40)).min(p(1180));
        let ph = (AJ.len() as i32 * rowh + p(76) + leg_h).min(h - p(16));
        let (px, py) = Self::modal(&mut s, w, h, pw, ph, p(14));
        ui.texto(s.b, w, h, px + p(22), py + p(14), Est::Titulo, "Teclado", ui::T1, 0);
        let dica = "qualquer tecla fecha";
        ui.texto_d(s.b, w, h, px + pw - p(22), py + p(22), Est::Mini, dica, ui::T3, 0);
        let kx = px + p(28);
        let dx = px + p(28) + p(230);
        for (i, (k, d)) in AJ.iter().enumerate() {
            let y = py + p(56) + i as i32 * rowh;
            if i % 2 == 0 {
                s.caixa(px + p(14), y - p(2), pw - p(28), rowh, 0xFFFFFF, 6);
            }
            ui.texto(s.b, w, h, kx, y, Est::Corpo, k, ui::AC, 0);
            ui.texto(s.b, w, h, dx, y, Est::Corpo, d, ui::T2, 0);
        }
        // legenda das 15 teclas do D6 da página atual (tecla n = Fn)
        let leg = self.legenda();
        let ly = py + p(56) + AJ.len() as i32 * rowh + p(10);
        let cw = (pw - p(44)) / 5;
        for (i, tk) in leg.iter().enumerate() {
            let (rr, cc) = (i as i32 / 5, i as i32 % 5);
            let (x, y) = (px + p(22) + cc * cw, ly + rr * p(40));
            if y + p(36) > py + ph {
                break;
            }
            let on = !tk.l1.is_empty();
            s.painel(x, y, cw - p(6), p(36), p(7), if on { 0x1C2538 } else { 0x121826 }, if on { 0x161E2E } else { 0x0F1420 }, 255);
            s.contorno(x, y, cw - p(6), p(36), p(7), 1.0, if on { 0x2E3852 } else { 0x1C2232 }, 255);
            let a = ui.texto(s.b, w, h, x + p(10), y + p(11), Est::Rotulo, TECLAS[i], if on { ui::AC } else { ui::T3 }, 1);
            if on {
                let mut um = String::from(tk.l1);
                if !tk.l2.is_empty() {
                    um.push(' ');
                    um.push_str(tk.l2);
                }
                let t = corta(ui, Est::Corpo, &um, cw - p(30) - a);
                ui.texto(s.b, w, h, x + p(18) + a, y + p(8), Est::Corpo, &t, ui::T1, 0);
            }
        }
    }
}

// ---- vista pedaleira (acabamento realista): só composição (alfa) de sprites gerados no PC por
// scripts/make-pedaleira.py; nada é desenhado com linhas nem girado por quadro.

const PAK: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/cadeia/pedaleira/pedaleira.pak"));

/// Imagem decodificada: ARGB com a cor PRÉ-MULTIPLICADA pelo alfa; (ox, oy) = ponto de ancoragem.
struct Img {
    w: i32,
    h: i32,
    ox: i32,
    oy: i32,
    px: Vec<u32>,
}

/// O pacote de sprites: índice lido uma vez; cada imagem é decodificada na primeira vez que é usada.
struct Atlas {
    ent: Vec<(&'static str, i32, i32, i32, i32, usize, usize)>,
    img: Vec<Option<Img>>,
    derivados: Vec<(String, Img)>, // imagens reduzidas de outro tamanho (índices depois de `ent`)
}

/// Redução por área (média ponderada pela cobertura de cada pixel de origem), em ARGB pré-multiplicado:
/// o retângulo (sx, sy, sw, sh) de `src` vira uma imagem dw x dh.
fn reduz_area(src: &Img, sx: i32, sy: i32, sw: i32, sh: i32, dw: i32, dh: i32) -> Vec<u32> {
    let (fx, fy) = (sw as f32 / dw as f32, sh as f32 / dh as f32);
    // passo 1: horizontal (sh linhas x dw colunas, 4 canais em f32)
    let mut tmp = alloc::vec![0f32; (sh * dw * 4) as usize];
    for y in 0..sh {
        let lin = ((sy + y) * src.w + sx) as usize;
        for x in 0..dw {
            let (a, b) = (x as f32 * fx, (x + 1) as f32 * fx);
            let mut acc = [0f32; 4];
            let mut i = a as i32;
            while (i as f32) < b && i < sw {
                let cob = ((i + 1) as f32).min(b) - (i as f32).max(a);
                let p = src.px[lin + i as usize];
                for (c, v) in acc.iter_mut().enumerate() {
                    *v += ((p >> (24 - 8 * c)) & 255) as f32 * cob;
                }
                i += 1;
            }
            let o = ((y * dw + x) * 4) as usize;
            for c in 0..4 {
                tmp[o + c] = acc[c] / fx;
            }
        }
    }
    // passo 2: vertical
    let mut out = alloc::vec![0u32; (dw * dh) as usize];
    for y in 0..dh {
        let (a, b) = (y as f32 * fy, (y + 1) as f32 * fy);
        for x in 0..dw {
            let mut acc = [0f32; 4];
            let mut i = a as i32;
            while (i as f32) < b && i < sh {
                let cob = ((i + 1) as f32).min(b) - (i as f32).max(a);
                let o = ((i * dw + x) * 4) as usize;
                for c in 0..4 {
                    acc[c] += tmp[o + c] * cob;
                }
                i += 1;
            }
            let v = |c: usize| ((acc[c] / fy + 0.5) as u32).min(255);
            out[(y * dw + x) as usize] = (v(0) << 24) | (v(1) << 16) | (v(2) << 8) | v(3);
        }
    }
    out
}

fn le16(o: usize) -> u16 {
    u16::from_le_bytes([PAK[o], PAK[o + 1]])
}
fn le32(o: usize) -> u32 {
    u32::from_le_bytes([PAK[o], PAK[o + 1], PAK[o + 2], PAK[o + 3]])
}

impl Atlas {
    fn abre() -> Atlas {
        let mut ent = Vec::new();
        if PAK.len() >= 8 && &PAK[..4] == b"PDL1" {
            let n = le32(4) as usize;
            for i in 0..n {
                let o = 8 + i * 48;
                let nome = &PAK[o..o + 32];
                let fim = nome.iter().position(|&b| b == 0).unwrap_or(32);
                let nome = core::str::from_utf8(&nome[..fim]).unwrap_or("");
                let (w, h) = (le16(o + 32) as i32, le16(o + 34) as i32);
                let (ox, oy) = (le16(o + 36) as i16 as i32, le16(o + 38) as i16 as i32);
                ent.push((nome, w, h, ox, oy, le32(o + 40) as usize, le32(o + 44) as usize));
            }
        }
        let n = ent.len();
        Atlas { ent, img: (0..n).map(|_| None).collect(), derivados: Vec::new() }
    }
    /// Decodifica (se ainda não) e devolve o índice da imagem. Os corpos e botões do tamanho g (240) não vão no
    /// pacote: saem do tamanho x (288) reduzido por área na primeira vez (fator 240/288).
    fn garante(&mut self, nome: &str) -> Option<usize> {
        if let Some(k) = self.derivados.iter().position(|(n, _)| n == nome) {
            return Some(self.ent.len() + k);
        }
        let Some(k) = self.ent.iter().position(|e| e.0 == nome) else {
            let base = nome.strip_suffix('g').filter(|b| b.starts_with("pedal") || *b == "botoes")?;
            let mut nx = String::from(base);
            nx.push('x');
            let kx = self.garante(&nx)?;
            let src = self.im(kx);
            let botoes = base == "botoes";
            // o atlas de botões é uma grade 8 x 8 de quadros: reduz quadro a quadro (lado inteiro)
            let im = if botoes {
                let lx = src.w / 8;
                let lg = (lx as f32 * 240.0 / 288.0 + 0.5) as i32;
                let mut px = alloc::vec![0u32; (lg * 8 * lg * 8) as usize];
                for q in 0..64 {
                    let qu = reduz_area(src, (q % 8) * lx, (q / 8) * lx, lx, lx, lg, lg);
                    for y in 0..lg {
                        let o = (((q / 8) * lg + y) * lg * 8 + (q % 8) * lg) as usize;
                        px[o..o + lg as usize].copy_from_slice(&qu[(y * lg) as usize..((y + 1) * lg) as usize]);
                    }
                }
                Img { w: lg * 8, h: lg * 8, ox: lg / 2, oy: lg / 2, px }
            } else {
                let (w, h) = ((src.w as f32 * 240.0 / 288.0 + 0.5) as i32, (src.h as f32 * 240.0 / 288.0 + 0.5) as i32);
                let px = reduz_area(src, 0, 0, src.w, src.h, w, h);
                Img { w, h, ox: (src.ox as f32 * 240.0 / 288.0 + 0.5) as i32, oy: (src.oy as f32 * 240.0 / 288.0 + 0.5) as i32, px }
            };
            self.derivados.push((String::from(nome), im));
            return Some(self.ent.len() + self.derivados.len() - 1);
        };
        if self.img[k].is_none() {
            let (_, w, h, ox, oy, off, len) = self.ent[k];
            let px = qoi(PAK.get(off..off + len)?, (w * h) as usize);
            self.img[k] = Some(Img { w, h, ox, oy, px });
        }
        Some(k)
    }
    fn im(&self, k: usize) -> &Img {
        if k >= self.ent.len() {
            return &self.derivados[k - self.ent.len()].1;
        }
        self.img[k].as_ref().unwrap()
    }
    fn pega(&mut self, nome: &str) -> Option<&Img> {
        let k = self.garante(nome)?;
        Some(self.im(k))
    }
}

/// Decodificador QOI (o formato que o script grava), já pré-multiplicando o alfa.
fn qoi(b: &[u8], n: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(n);
    let mut idx = [[0u8; 4]; 64];
    let mut p = [0u8, 0, 0, 255];
    let mut i = 0;
    while out.len() < n && i < b.len() {
        let t = b[i];
        i += 1;
        let mut repete = 1;
        match t {
            0xFE => {
                p = [b[i], b[i + 1], b[i + 2], p[3]];
                i += 3;
            }
            0xFF => {
                p = [b[i], b[i + 1], b[i + 2], b[i + 3]];
                i += 4;
            }
            _ => match t >> 6 {
                0 => p = idx[t as usize],
                1 => {
                    p[0] = p[0].wrapping_add(((t >> 4) & 3).wrapping_sub(2));
                    p[1] = p[1].wrapping_add(((t >> 2) & 3).wrapping_sub(2));
                    p[2] = p[2].wrapping_add((t & 3).wrapping_sub(2));
                }
                2 => {
                    let dg = (t & 63).wrapping_sub(32);
                    let t2 = b[i];
                    i += 1;
                    p[0] = p[0].wrapping_add(dg).wrapping_add((t2 >> 4).wrapping_sub(8));
                    p[1] = p[1].wrapping_add(dg);
                    p[2] = p[2].wrapping_add(dg).wrapping_add((t2 & 15).wrapping_sub(8));
                }
                _ => repete = (t & 63) as usize + 1,
            },
        }
        let h = (p[0] as usize * 3 + p[1] as usize * 5 + p[2] as usize * 7 + p[3] as usize * 11) % 64;
        idx[h] = p;
        let a = p[3] as u32;
        let pm = |c: u8| (c as u32 * a + 127) / 255;
        let v = (a << 24) | (pm(p[0]) << 16) | (pm(p[1]) << 8) | pm(p[2]);
        for _ in 0..repete.min(n - out.len()) {
            out.push(v);
        }
    }
    out.resize(n, 0);
    out
}

/// `s` (pré-multiplicado) sobre `d` (opaco, 0x00RRGGBB).
#[inline]
fn sobre(s: u32, d: u32) -> u32 {
    let a = s >> 24;
    if a == 255 {
        return s & 0xFF_FFFF;
    }
    let k = 255 - a;
    let c = |sh: u32| (((s >> sh) & 255) + ((((d >> sh) & 255) * k + 127) / 255)).min(255);
    (c(16) << 16) | (c(8) << 8) | c(0)
}

/// `s` sobre `d`, os dois pré-multiplicados (com alfa): composição dentro de um sprite.
#[inline]
fn sobre_a(s: u32, d: u32) -> u32 {
    let a = s >> 24;
    if a == 255 {
        return s;
    }
    if a == 0 {
        return d;
    }
    let k = 255 - a;
    let c = |sh: u32| (((s >> sh) & 255) + ((((d >> sh) & 255) * k + 127) / 255)).min(255);
    (c(24) << 24) | (c(16) << 16) | (c(8) << 8) | c(0)
}

/// Cor do pedal DESLIGADO: puxa para o cinza e escurece (a lente do LED também apaga).
#[inline]
fn apaga(s: u32) -> u32 {
    let a = s >> 24;
    let (r, g, b) = ((s >> 16) & 255, (s >> 8) & 255, s & 255);
    let l = (r * 77 + g * 150 + b * 29) >> 8;
    let f = |c: u32| ((c + l * 9) / 10) * 62 / 100; // cinza dessaturado (10% da cor), mais escuro
    (a << 24) | (f(r) << 16) | (f(g) << 8) | f(b)
}

/// Compõe o retângulo (sx, sy, sw, sh) de `im` na tela, com o canto em (dx, dy).
fn poe_rec(g: &mut Gfx, im: &Img, sx: i32, sy: i32, sw: i32, sh: i32, dx: i32, dy: i32, clip: (i32, i32, i32, i32)) {
    let (cx0, cy0, cx1, cy1) = clip;
    let x0 = dx.max(cx0).max(0);
    let y0 = dy.max(cy0).max(0);
    let x1 = (dx + sw).min(cx1).min(g.width as i32);
    let y1 = (dy + sh).min(cy1).min(g.height as i32);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let lw = g.width as usize;
    let buf = g.buffer();
    for y in y0..y1 {
        let so = ((sy + y - dy) * im.w + sx + x0 - dx) as usize;
        let d0 = y as usize * lw + x0 as usize;
        let src = &im.px[so..so + (x1 - x0) as usize];
        let dst = &mut buf[d0..d0 + (x1 - x0) as usize];
        for (d, &s) in dst.iter_mut().zip(src) {
            if s >> 24 != 0 {
                *d = sobre(s, *d);
            }
        }
    }
}
const TELA: (i32, i32, i32, i32) = (0, 0, i32::MAX, i32::MAX);
/// Compõe `im` inteira na tela com a âncora em (x, y).
fn poe(g: &mut Gfx, im: &Img, x: i32, y: i32) {
    poe_rec(g, im, 0, 0, im.w, im.h, x - im.ox, y - im.oy, TELA);
}
/// Compõe o retângulo de `src` dentro de `dst` (sprite em cache), com o canto em (dx, dy).
fn compoe(dst: &mut Img, src: &Img, sx: i32, sy: i32, sw: i32, sh: i32, dx: i32, dy: i32) {
    for y in 0..sh {
        let ty = dy + y;
        if ty < 0 || ty >= dst.h {
            continue;
        }
        for x in 0..sw {
            let tx = dx + x;
            if tx < 0 || tx >= dst.w {
                continue;
            }
            let s = src.px[((sy + y) * src.w + sx + x) as usize];
            if s >> 24 != 0 {
                let o = (ty * dst.w + tx) as usize;
                dst.px[o] = sobre_a(s, dst.px[o]);
            }
        }
    }
}

/// Cabo ao longo de uma curva de Bézier cúbica, desenhado pela distância de cada pixel à curva (antes era um
/// disco carimbado a cada 1,4 px em posição inteira: as bordas semitransparentes se somavam e o cabo ficava
/// serrilhado). Cobertura parcial na borda = antialias exato. O sombreado da seção vem da coluna do meio do sprite
/// `cabo{tam}` (luz de cima); o filete claro em volta e a sombra no palco são as mesmas medidas de antes.
fn cabo_curvo(g: &mut Gfx, at: &mut Atlas, tam: &str, p: [(f32, f32); 4]) {
    let nome = if tam == "x" { "cabox" } else if tam == "g" { "cabog" } else { "cabop" };
    let Some(im) = at.pega(nome) else { return };
    // perfil da seção: linhas opacas da coluna do meio do sprite (cima = lado iluminado)
    let cx = im.w / 2;
    let col: Vec<u32> = (0..im.h).map(|y| im.px[(y * im.w + cx) as usize]).filter(|&c| c >> 24 >= 200).collect();
    if col.is_empty() {
        return;
    }
    let r = (im.w as f32 - 1.0) / 2.0; // raio do cabo
    let rf = r + 1.5; // filete claro (o disco do filete era 2 px maior)
    let (sdx, sdy, sbl) = (3.0f32, 5.0f32, 2.5f32); // sombra: deslocamento e desfoque
    let pts = |t: f32| {
        let u = 1.0 - t;
        let x = u * u * u * p[0].0 + 3.0 * u * u * t * p[1].0 + 3.0 * u * t * t * p[2].0 + t * t * t * p[3].0;
        let y = u * u * u * p[0].1 + 3.0 * u * u * t * p[1].1 + 3.0 * u * t * t * p[2].1 + t * t * t * p[3].1;
        (x, y)
    };
    let mut comp = 0.0f32;
    let mut ant = pts(0.0);
    for k in 1..=16 {
        let q = pts(k as f32 / 16.0);
        let (dx, dy) = ((q.0 - ant.0).abs(), (q.1 - ant.1).abs());
        comp += dx.max(dy) + 0.41 * dx.min(dy);
        ant = q;
    }
    let n = ((comp / 3.0) as usize).clamp(8, 2000); // segmentos de ~3 px: a corda desvia < 0,05 px da curva
    let v: Vec<(f32, f32)> = (0..=n).map(|k| pts(k as f32 / n as f32)).collect();
    // caixa do desenho (cabo + filete + sombra), recortada na tela
    let ext = rf + sbl + 2.0;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in &v {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x + sdx);
        y1 = y1.max(y + sdy);
    }
    let (gw, gh) = (g.width as i32, g.height as i32);
    let bx0 = ((x0 - ext) as i32).max(0);
    let by0 = ((y0 - ext) as i32).max(0);
    let bx1 = ((x1 + ext) as i32 + 1).min(gw);
    let by1 = ((y1 + ext) as i32 + 1).min(gh);
    if bx0 >= bx1 || by0 >= by1 {
        return;
    }
    let (bw, bh) = ((bx1 - bx0) as usize, (by1 - by0) as usize);
    // menor distância² de cada pixel (centro) à poligonal e o lado (positivo = acima do eixo do cabo)
    let mut d2 = alloc::vec![f32::MAX; bw * bh];
    let mut lado = alloc::vec![0.0f32; bw * bh];
    let alc = rf.max(r + sbl) + 1.0;
    for s in v.windows(2) {
        let ((ax, ay), (qx, qy)) = (s[0], s[1]);
        let (ux, uy) = (qx - ax, qy - ay);
        let l2 = (ux * ux + uy * uy).max(1e-6);
        let il = 1.0 / ui::raiz(l2);
        // normal para cima (y da tela cresce para baixo)
        let (mut nx, mut ny) = (-uy * il, ux * il);
        if ny > 0.0 {
            nx = -nx;
            ny = -ny;
        }
        let sx0 = ((ax.min(qx) - alc) as i32).max(bx0);
        let sx1 = ((ax.max(qx) + alc) as i32 + 1).min(bx1);
        let sy0 = ((ay.min(qy) - alc) as i32).max(by0);
        let sy1 = ((ay.max(qy) + alc) as i32 + 1).min(by1);
        for py in sy0..sy1 {
            let fy = py as f32 + 0.5;
            for px in sx0..sx1 {
                let fx = px as f32 + 0.5;
                let (wx, wy) = (fx - ax, fy - ay);
                let tt = ((wx * ux + wy * uy) / l2).clamp(0.0, 1.0);
                let (ex, ey) = (wx - ux * tt, wy - uy * tt);
                let dd = ex * ex + ey * ey;
                let o = (py - by0) as usize * bw + (px - bx0) as usize;
                if dd < d2[o] {
                    d2[o] = dd;
                    lado[o] = -(ex * nx + ey * ny); // acima do eixo -> positivo
                }
            }
        }
    }
    let buf = g.buffer();
    let nl = col.len() as f32 - 1.0;
    let cobre = |raio: f32, d: f32| (raio - d + 0.5).clamp(0.0, 1.0);
    let escala = |c: u32, a: f32| {
        // cor pré-multiplicada vezes a cobertura
        let k = (a * 256.0) as u32;
        (((c >> 24) * k >> 8) << 24) | ((((c >> 16) & 255) * k >> 8) << 16) | ((((c >> 8) & 255) * k >> 8) << 8) | ((c & 255) * k >> 8)
    };
    const FIO: u32 = 0xD7_C6_C8_CB; // (236, 238, 242) com alfa 215, pré-multiplicado
    for py in by0..by1 {
        for px in bx0..bx1 {
            let o = (py - by0) as usize * bw + (px - bx0) as usize;
            let mut dst = buf[(py * gw + px) as usize];
            // sombra: distância do pixel deslocado, borda suave de `sbl` px
            let (qx, qy) = (px - sdx as i32, py - sdy as i32);
            if qx >= bx0 && qx < bx1 && qy >= by0 && qy < by1 {
                let ds = d2[(qy - by0) as usize * bw + (qx - bx0) as usize];
                if ds < (r + sbl) * (r + sbl) {
                    let ds = ui::raiz(ds);
                    let a = ((r + sbl - ds) / (2.0 * sbl)).clamp(0.0, 1.0);
                    let a = a * a * (3.0 - 2.0 * a) * 0.70; // o carimbo antigo somava sombra: 0,70 chega perto
                    dst = sobre(((a * 255.0) as u32) << 24, dst);
                }
            }
            let dd = d2[o];
            if dd < (rf + 0.5) * (rf + 0.5) {
                let d = ui::raiz(dd);
                dst = sobre(escala(FIO, cobre(rf, d)), dst);
                let cb = cobre(r, d);
                if cb > 0.0 {
                    // posição na seção: +r (topo, iluminado) .. -r (baixo)
                    // interpolação linear entre as linhas do perfil (sem faixas ao longo do cabo)
                    let f = (r - lado[o].clamp(-r, r)) / (2.0 * r) * nl;
                    let i0 = (f as usize).min(col.len() - 1);
                    let i1 = (i0 + 1).min(col.len() - 1);
                    let w1 = f - i0 as f32;
                    let mix = |sh: u32| {
                        let (c0, c1) = (((col[i0] >> sh) & 255) as f32, ((col[i1] >> sh) & 255) as f32);
                        ((c0 + (c1 - c0) * w1 + 0.5) as u32).min(255) << sh
                    };
                    dst = sobre(escala(0xFF00_0000 | mix(16) | mix(8) | mix(0), cb), dst);
                }
            }
            buf[(py * gw + px) as usize] = dst;
        }
    }
}

/// Display de LED: moldura de acrílico, rótulo(s) gravado(s) e um sprite por dígito. Devolve a borda direita.
fn painel_led(g: &mut Gfx, at: &mut Atlas, x: i32, y: i32, rotulos: &[(&str, &str)], digitos: &str, cor: char) -> i32 {
    let mut larg_rot = 0;
    for (r, t) in rotulos {
        if let Some(im) = at.pega(r) {
            larg_rot += im.w;
        } else {
            larg_rot += Gfx::text_width(t, 1) + 4;
        }
    }
    let mut larg_dig = 0;
    for ch in digitos.chars() {
        larg_dig += match ch {
            '/' => 14,
            '.' => 0,
            _ => 22,
        };
    }
    let miolo = larg_rot.max(larg_dig) + 4;
    if let Some(im) = at.pega("painele") {
        poe(g, im, x, y);
    }
    let mut cx = x + 8;
    let fim = x + 8 + miolo;
    while cx < fim {
        if let Some(im) = at.pega("painelm") {
            poe_rec(g, im, 0, 0, im.w.min(fim - cx), im.h, cx, y, TELA);
        }
        cx += 4;
    }
    if let Some(im) = at.pega("paineld") {
        poe(g, im, fim, y);
    }
    let mut cx = x + 10;
    for ch in digitos.chars() {
        let mut nome = Text::<16>::new();
        let _ = write!(nome, "d{}", cor);
        match ch {
            '0'..='9' => {
                let _ = nome.write_char(ch);
            }
            '-' => nome.push_str("menos"),
            '/' => nome.push_str("barra"),
            '.' => {
                let mut pn = Text::<16>::new();
                let _ = write!(pn, "ponto{}", cor);
                if let Some(im) = at.pega(pn.as_str()) {
                    poe(g, im, cx - 7, y + 19 + 30 - 7);
                }
                continue;
            }
            _ => nome.push_str("vazio"),
        }
        if let Some(im) = at.pega(nome.as_str()) {
            poe(g, im, cx, y);
            cx += im.w;
        }
    }
    let mut rx = x + 9;
    for (r, t) in rotulos {
        if let Some(im) = at.pega(r) {
            poe(g, im, rx, y + 2);
            rx += im.w;
        } else {
            g.text(rx + 2, y + 6, 1, t, 0xE6AA3C, TRANSPARENT);
            rx += Gfx::text_width(t, 1) + 4;
        }
    }
    fim + 8
}

/// Pedal pronto (posição-independente): corpo (cinza e escuro se desligado), botões no quadro do valor, anel do
/// botão escolhido, lente do LED e etiqueta DESLIGADO. Composto uma vez por mudança e guardado no cache.
/// Pedais genéricos do pedaleira.pak (GENERICOS do scripts/blender-palco.py): (sprite, botões, display, esmalte,
/// tinta). Arte neutra; o app escreve nome, categoria, rótulos e o valor do display nas faixas reservadas.
const GENERICOS: [(usize, usize, bool, u32, u32); 8] = [
    // esmalte = cor MEDIDA no render (mediana nas faixas); tinta = a de maior contraste medido (p5 >= 3,7:1)
    (20, 1, false, 0xB9C0D2, 0x14110D),
    (21, 2, false, 0xECE2CF, 0x14110D),
    (22, 3, false, 0x8E988E, 0x14110D),
    (23, 4, false, 0x585859, 0xF4ECD8),
    (24, 6, false, 0xD0B79B, 0x14110D),
    (25, 1, true, 0x535251, 0xF4ECD8),
    (26, 3, true, 0xA8B0BA, 0x14110D),
    (27, 6, true, 0xF6EDD7, 0x14110D),
];
/// Faixas reservadas (centro x, centro y, largura, altura; pixels de projeto), as mesmas do blender-palco.py.
const FAIXA_NOME: (i32, i32, i32, i32) = (120, 262, 190, 24);
const FAIXA_CAT: (i32, i32, i32, i32) = (120, 48, 150, 12);
const FAIXA_ROT: (i32, i32) = (62, 12);
const FAIXA_DISPLAY: (i32, i32, i32, i32) = (120, 72, 144, 20);

/// Categoria de um plugin sem pedal próprio, pelo nome (id), e se o pedal dele tem display (medição e tempo).
fn categoria(id: &str) -> (&'static str, bool) {
    let n = id.rsplit('.').next().unwrap_or(id).to_ascii_lowercase();
    let tem = |ps: &[&str]| ps.iter().any(|p| n.contains(p));
    if tem(&["tuner", "afina"]) {
        ("AFINADOR", true)
    } else if tem(&["meter", "scope", "analy", "medid"]) {
        ("MEDIDOR", true)
    } else if tem(&["metro", "clock", "bpm", "tempo", "loop"]) {
        ("TEMPO", true)
    } else if tem(&["delay", "echo", "eco"]) {
        ("ECO", false)
    } else if tem(&["reverb", "verb", "hall", "room", "plate"]) {
        ("AMBIÊNCIA", false)
    } else if tem(&["chorus", "flang", "phas", "trem", "vibr", "rotary"]) {
        ("MODULAÇÃO", false)
    } else if tem(&["comp", "limit", "gate", "dyn", "expan"]) {
        ("DINÂMICA", false)
    } else if tem(&["dist", "fuzz", "drive", "satur", "boost", "crush"]) {
        ("SATURAÇÃO", false)
    } else if tem(&["eq", "filt", "wah", "tone"]) {
        ("FILTRO", false)
    } else if tem(&["pitch", "octa", "harm", "shift"]) {
        ("TOM", false)
    } else {
        ("LOPS", false)
    }
}

/// Genérico para `n` parâmetros: o menor com botões suficientes (até 6), com ou sem display; nenhum para 0.
fn generico(n: usize, disp: bool) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let n = n.min(6);
    (0..GENERICOS.len()).filter(|&k| GENERICOS[k].2 == disp && GENERICOS[k].1 >= n).min_by_key(|&k| GENERICOS[k].1)
}

/// Escreve `s` centrado na faixa (cx, cy, largura, altura em pixels de tela): tenta os estilos na ordem e, se nem o
/// último couber na largura, corta com "…" (no mínimo 3 letras; senão não escreve). Nunca sai da faixa.
fn na_faixa(g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32, f: (f32, f32, f32, f32), s: &str, ests: &[(ui::Est, i32)], cor: u32) {
    let (cx, cy, fw, fh) = f;
    let mut esc = None;
    for &(e, trk) in ests {
        let (_, asc) = ui.metricas(e);
        let cap = asc as f32 * 0.75; // altura das maiúsculas (Inter)
        if cap > fh {
            continue;
        }
        esc = Some((e, trk, asc, cap));
        if ui.largura(e, s, trk) as f32 <= fw {
            break;
        }
    }
    let Some((e, trk, asc, cap)) = esc else { return };
    let mut t = String::from(s);
    if ui.largura(e, &t, trk) as f32 > fw {
        let cs: Vec<char> = s.chars().collect();
        let mut k = cs.len();
        loop {
            if k < 3 {
                return;
            }
            k -= 1;
            t = cs[..k].iter().collect::<String>();
            t.push('…');
            if ui.largura(e, &t, trk) as f32 <= fw {
                break;
            }
        }
    }
    let lw = ui.largura(e, &t, trk);
    let x = (cx - lw as f32 / 2.0 + 0.5) as i32;
    let y = (cy + cap / 2.0 - asc as f32 + 0.5) as i32; // maiúsculas centradas na faixa
    ui.texto(g.buffer(), w, h, x, y, e, &t, cor, trk);
}

/// Textos do pedal genérico: nome na placa, categoria, rótulos embaixo dos botões e, se houver, o display com o
/// parâmetro do botão selecionado (ou o primeiro). (x, ty) = canto do pedal na tela; `e` = escala do tamanho.
#[allow(clippy::too_many_arguments)]
fn textos_generico(g: &mut Gfx, ui: &mut ui::Ui, w: i32, h: i32, x: i32, ty: i32, e: f32, k: usize, p: &PluginStage, cat: &str, disp: bool, ks: &[(String, f32)], selk: Option<usize>, off: bool) {
    let (_, nb, _, esmalte, tinta) = GENERICOS[k];
    let cor = if off { ui::mistura(apaga(esmalte), apaga(tinta), 150) } else { tinta };
    let tela = |c: (i32, i32, i32, i32)| (x as f32 + c.0 as f32 * e, ty as f32 + c.1 as f32 * e, c.2 as f32 * e, c.3 as f32 * e);
    let nome = p.id.rsplit('.').next().unwrap_or(&p.id).to_uppercase();
    na_faixa(g, ui, w, h, tela(FAIXA_NOME), &nome, &[(ui::Est::Titulo, 2), (ui::Est::Valor, 1), (ui::Est::Corpo, 1)], cor);
    na_faixa(g, ui, w, h, tela(FAIXA_CAT), cat, &[(ui::Est::Rotulo, 2), (ui::Est::Mini, 1)], cor);
    for (j, (rot, _)) in ks.iter().enumerate().take(nb) {
        let (cols, r, c) = if nb <= 3 { (nb, 0, j) } else if j < 3 { (3, 0, j) } else { (nb - 3, 1, j - 3) };
        let kx = 120.0 + (c as f32 - (cols as f32 - 1.0) / 2.0) * 70.0;
        let ky = [116.0, 188.0][r] + 23.0 + 12.0;
        let f = (x as f32 + kx * e, ty as f32 + ky * e, FAIXA_ROT.0 as f32 * e, FAIXA_ROT.1 as f32 * e);
        na_faixa(g, ui, w, h, f, &rot.to_uppercase(), &[(ui::Est::Rotulo, 1), (ui::Est::Mini, 0)], cor);
    }
    if disp {
        if let Some((nm, _)) = ks.get(selk.unwrap_or(0)) {
            let val = p.get(nm).map(String::from).unwrap_or_else(|| String::from("-"));
            let s = format!("{} {}", nm.to_uppercase(), val);
            let c = if off { 0x1E5A3C } else { ui::ON };
            na_faixa(g, ui, w, h, tela(FAIXA_DISPLAY), &s, &[(ui::Est::Valor, 1), (ui::Est::Corpo, 0), (ui::Est::Mini, 0)], c);
        }
    }
}

fn monta_pedal(at: &mut Atlas, tam: &str, pi: usize, off: bool, e: f32, quadros: &[u8], selk: Option<usize>) -> Option<Img> {
    let mut nm = Text::<16>::new();
    let _ = write!(nm, "pedal{}{}", pi, tam);
    let kc = at.garante(nm.as_str())?;
    let mut nb = Text::<16>::new();
    let _ = write!(nb, "botoes{}", tam);
    let kb = at.garante(nb.as_str());
    let mut na = Text::<16>::new();
    let _ = write!(na, "anel{}", tam);
    let ka = at.garante(na.as_str());
    let mut nl = Text::<16>::new();
    let _ = write!(nl, "{}{}", if off { "ledoff" } else { "ledon" }, tam);
    let kl = at.garante(nl.as_str());
    let mut nd = Text::<16>::new();
    let _ = write!(nd, "desligado{}", tam);
    let kd = at.garante(nd.as_str());
    let at = &*at;
    let corpo = at.im(kc);
    let mut sp = Img { w: corpo.w, h: corpo.h, ox: corpo.ox, oy: corpo.oy, px: corpo.px.clone() };
    if off {
        for p in sp.px.iter_mut() {
            *p = apaga(*p);
        }
    }
    let (bx, by) = (sp.ox as f32, sp.oy as f32);
    // posições dos botões: as mesmas do gerador (até 3 por fileira, 2 fileiras; colunas a 70, fileiras 116/188)
    let nk = quadros.len().min(6);
    let fil = [nk.min(3), nk.saturating_sub(3)];
    let mut pos: Vec<(f32, f32)> = Vec::new();
    for (r, &cols) in fil.iter().enumerate() {
        for c in 0..cols {
            pos.push((120.0 + (c as f32 - (cols - 1) as f32 / 2.0) * 70.0, if r == 0 { 116.0 } else { 188.0 }));
        }
    }
    if let Some(atl) = kb.map(|k| at.im(k)) {
        let lado = atl.w / 8;
        for (k, &q) in quadros.iter().take(6).enumerate() {
            let (kx, ky) = pos[k];
            let (cx, cy) = ((bx + kx * e) as i32, (by + ky * e) as i32);
            let q = q.min(63) as i32;
            compoe(&mut sp, atl, (q % 8) * lado, (q / 8) * lado, lado, lado, cx - lado / 2, cy - lado / 2);
        }
    }
    if let Some(k) = selk.filter(|&k| k < nk) {
        if let Some(an) = ka.map(|k| at.im(k)) {
            let (kx, ky) = pos[k];
            compoe(&mut sp, an, 0, 0, an.w, an.h, (bx + kx * e) as i32 - an.ox, (by + ky * e) as i32 - an.oy);
        }
    }
    // modelo da chave: no "boss" (placa pisável embaixo) o LED fica no topo; o pacote traz o marcador "ledtopo"
    let led_y = if at.ent.iter().any(|x| x.0 == "ledtopo") { 22.0 } else { 250.0 };
    let (lx, ly) = ((bx + 120.0 * e) as i32, (by + led_y * e) as i32);
    if let Some(l) = kl.map(|k| at.im(k)) {
        compoe(&mut sp, l, 0, 0, l.w, l.h, lx - l.ox, ly - l.oy);
    }
    if off {
        if let Some(d) = kd.map(|k| at.im(k)) {
            compoe(&mut sp, d, 0, 0, d.w, d.h, (bx + 138.0 * e) as i32, ly - d.oy);
        }
    }
    Some(sp)
}

// ---- desenho da pedaleira (tudo estático: faixas de cor, linhas de realce e sombra; nada por quadro)

/// Logaritmo natural aproximado (só para a posição dos botões de frequência e Q do EQ).
fn ln(x: f32) -> f32 {
    let bits = x.to_bits();
    let e = ((bits >> 23) & 0xFF) as i32 - 127;
    let m = f32::from_bits((bits & 0x007F_FFFF) | 0x3F80_0000); // 1..2
    let y = (m - 1.0) / (m + 1.0);
    let y2 = y * y;
    e as f32 * 0.693_147_2 + 2.0 * y * (1.0 + y2 / 3.0 + y2 * y2 / 5.0 + y2 * y2 * y2 / 7.0)
}
fn seno(x: f32) -> f32 {
    let pi = core::f32::consts::PI;
    let mut a = x % (2.0 * pi);
    if a > pi {
        a -= 2.0 * pi;
    } else if a < -pi {
        a += 2.0 * pi;
    }
    if a > pi / 2.0 {
        a = pi - a;
    } else if a < -pi / 2.0 {
        a = -pi - a;
    }
    let a2 = a * a;
    a * (1.0 - a2 / 6.0 * (1.0 - a2 / 20.0 * (1.0 - a2 / 42.0)))
}
fn cosseno(x: f32) -> f32 {
    seno(x + core::f32::consts::FRAC_PI_2)
}
fn canais(c: u32) -> (i32, i32, i32) {
    (((c >> 16) & 0xFF) as i32, ((c >> 8) & 0xFF) as i32, (c & 0xFF) as i32)
}
fn rgb(r: i32, g: i32, b: i32) -> u32 {
    ((r.clamp(0, 255) as u32) << 16) | ((g.clamp(0, 255) as u32) << 8) | b.clamp(0, 255) as u32
}
/// Mistura `a` e `b` (t = 0 -> a, 255 -> b).
fn mistura(a: u32, b: u32, t: i32) -> u32 {
    let (r1, g1, b1) = canais(a);
    let (r2, g2, b2) = canais(b);
    rgb(r1 + (r2 - r1) * t / 255, g1 + (g2 - g1) * t / 255, b1 + (b2 - b1) * t / 255)
}
/// Fundo da faixa de uma cadeia: a cor da cadeia CHEIA e opaca, sem mistura com o escuro (a atual se distingue pelo contorno).
/// Devolve (topo, base) do degradê, iguais.
fn fundo_cadeia(c: u32, _atual: bool) -> (u32, u32) {
    (c, c)
}
/// Luminância aproximada (0..255) de uma cor.
fn lum(c: u32) -> i32 {
    let (r, g, b) = canais(c);
    (r * 299 + g * 587 + b * 114) / 1000
}
/// Cor de texto legível sobre o fundo `c`: preto-azulado sobre fundo claro, branco sobre fundo escuro.
fn texto_sobre(c: u32) -> u32 {
    if lum(c) > 118 { 0x10131A } else { 0xFFFFFF }
}
fn clareia(c: u32, t: i32) -> u32 {
    mistura(c, 0xFFFFFF, t)
}
fn escurece(c: u32, t: i32) -> u32 {
    mistura(c, 0x000000, t)
}
fn cinza(c: u32) -> u32 {
    let (r, g, b) = canais(c);
    let l = (r * 30 + g * 59 + b * 11) / 100;
    let l = 60 + l / 3;
    rgb(l, l, l + 6)
}
const DIG7: [u8; 10] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F];
/// Display de 7 segmentos: segmentos acesos na cor `on`, apagados num tom bem escuro. Devolve a largura.
fn seg7(g: &mut Gfx, x: i32, y: i32, dh: i32, s: &str, on: u32, off: u32) -> i32 {
    let dw = dh * 55 / 100;
    let t = (dh / 9).max(2);
    let gap = (dh / 6).max(3);
    let meio = dh / 2;
    let mut cx = x;
    for ch in s.chars() {
        match ch {
            '.' => {
                g.fill_rect(cx - gap + (gap - t) / 2, y + dh - t, t, t, on);
                continue;
            }
            '/' => {
                for e in 0..t {
                    g.line(cx + e, y + dh - 1, cx + dw / 2 + e, y, on);
                }
                cx += dw / 2 + t + gap;
                continue;
            }
            _ => {}
        }
        let m = match ch {
            '0'..='9' => DIG7[(ch as u8 - b'0') as usize],
            '-' => 0x40,
            _ => 0,
        };
        let cor = |bit: u8| if m & bit != 0 { on } else { off };
        g.fill_rect(cx + t, y, dw - 2 * t, t, cor(0x01));
        g.fill_rect(cx + dw - t, y + t, t, meio - t, cor(0x02));
        g.fill_rect(cx + dw - t, y + meio, t, meio - t, cor(0x04));
        g.fill_rect(cx + t, y + dh - t, dw - 2 * t, t, cor(0x08));
        g.fill_rect(cx, y + meio, t, meio - t, cor(0x10));
        g.fill_rect(cx, y + t, t, meio - t, cor(0x20));
        g.fill_rect(cx + t, y + meio - t / 2, dw - 2 * t, t, cor(0x40));
        cx += dw + gap;
    }
    cx - x
}
fn seg7_largura(dh: i32, s: &str) -> i32 {
    let dw = dh * 55 / 100;
    let t = (dh / 9).max(2);
    let gap = (dh / 6).max(3);
    s.chars()
        .map(|c| match c {
            '.' => 0,
            '/' => dw / 2 + t + gap,
            _ => dw + gap,
        })
        .sum()
}
/// Painel preto com rótulo e números luminosos (vermelho ou âmbar). Devolve a borda direita.
fn painel(g: &mut Gfx, x: i32, y: i32, rotulo: &str, digitos: &str, vermelho: bool) -> i32 {
    let dh = 30;
    let wd = seg7_largura(dh, digitos).max(Gfx::text_width(rotulo, 1)) + 16;
    g.fill_rect(x, y, wd, 52, 0x050505);
    g.rect(x, y, wd, 52, 0x3A3A3A);
    g.line(x + 1, y + 51, x + wd - 2, y + 51, 0x5A5A5A);
    let (on, off, lab) = if vermelho { (0xFF3B2F, 0x2A0A08, 0xC05040) } else { (0xFFB000, 0x2A1E05, 0xC09040) };
    g.text(x + 8, y + 4, 1, rotulo, lab, TRANSPARENT);
    seg7(g, x + 8, y + 16, dh, digitos, on, off);
    x + wd
}
/// Jack de entrada/saída.
fn jack(g: &mut Gfx, x: i32, y: i32, nome: &str, sel: bool) {
    g.text(x, y - 30, 1, nome, if sel { 0xFFD54A } else { TXT }, TRANSPARENT);
    g.fill_rect(x + 2, y - 12, 46, 26, 0x0A0B0D);
    g.fill_rect(x, y - 14, 46, 26, 0x9EA3AC);
    g.line(x, y - 14, x + 45, y - 14, 0xE0E3E8);
    g.fill_circle(x + 23, y - 1, 8, 0x2A2D33);
    g.fill_circle(x + 23, y - 1, 4, 0x08090B);
    if sel {
        for e in 0..3 {
            g.rect(x - 4 - e, y - 18 - e, 54 + 2 * e, 34 + 2 * e, 0xFFD54A);
        }
    }
}
/// Cabo entre dois pontos (só horizontal ou vertical): núcleo escuro e um fio de brilho.
fn cabo(g: &mut Gfx, x0: i32, y0: i32, x1: i32, y1: i32) {
    if y0 == y1 {
        g.fill_rect(x0.min(x1), y0 - 2, (x1 - x0).abs(), 5, 0x0A0A0C);
        g.line(x0.min(x1), y0 - 1, x0.max(x1), y0 - 1, 0x4A4E56);
    } else {
        g.fill_rect(x0 - 2, y0.min(y1), 5, (y1 - y0).abs(), 0x0A0A0C);
        g.line(x0 - 1, y0.min(y1), x0 - 1, y0.max(y1), 0x4A4E56);
    }
}
/// Destaque do pedal selecionado: halo branco + amarelo de 4 px e um marcador acima (não depende só da cor).
fn halo(g: &mut Gfx, x: i32, y: i32, pw: i32, ph: i32) {
    for e in 0..4 {
        g.rect(x - 4 - e, y - 4 - e, pw + 8 + 2 * e, ph + 8 + 2 * e, if e < 2 { 0xFFFFFF } else { 0xFFD54A });
    }
    for e in 0..9 {
        g.line(x + pw / 2 - 9 + e, y - 18 + e, x + pw / 2 + 9 - e, y - 18 + e, 0xFFD54A);
    }
}
/// Um pedal (aspecto 3D estático): sombra, corpo em faixas de cor, chanfro, parafusos, LED, botões com o ponteiro
/// na posição do valor, nome gravado e a chave de pé.
#[allow(clippy::too_many_arguments)]
fn pedal(g: &mut Gfx, x: i32, y: i32, pw: i32, ph: i32, cor: u32, on: bool, nome: &str, knobs: &[(&str, f32)], selk: Option<usize>) {
    let base = if on { cor } else { cinza(cor) };
    g.fill_rect(x + 6, y + 6, pw, ph, 0x0B0C0F);
    let nb = 12;
    for k in 0..nb {
        let c = mistura(clareia(base, 50), escurece(base, 70), k * 255 / (nb - 1));
        let yy = y + ph * k / nb;
        let hh = y + ph * (k + 1) / nb - yy;
        g.fill_rect(x, yy, pw, hh, c);
    }
    for e in 0..3 {
        g.line(x + e, y + e, x + pw - 1 - e, y + e, clareia(base, 110 - e * 30));
        g.line(x + e, y + e, x + e, y + ph - 1 - e, clareia(base, 80 - e * 20));
        g.line(x + e, y + ph - 1 - e, x + pw - 1 - e, y + ph - 1 - e, escurece(base, 150 - e * 30));
        g.line(x + pw - 1 - e, y + e, x + pw - 1 - e, y + ph - 1 - e, escurece(base, 120 - e * 30));
    }
    for (sx, sy) in [(x + 9, y + 9), (x + pw - 10, y + 9), (x + 9, y + ph - 10), (x + pw - 10, y + ph - 10)] {
        g.fill_circle(sx, sy, 4, 0x5C6068);
        g.fill_circle(sx - 1, sy - 1, 3, 0xC4C8D0);
        g.line(sx - 2, sy + 2, sx + 2, sy - 2, 0x50545C);
    }
    // LED: aceso verde (com anel) ou apagado
    let (lx, ly) = (x + pw / 2, y + 13);
    if on {
        g.fill_circle(lx, ly, 9, 0x1E5A32);
        g.fill_circle(lx, ly, 6, 0x40FF80);
        g.fill_circle(lx - 2, ly - 2, 2, 0xE0FFE8);
    } else {
        g.fill_circle(lx, ly, 7, 0x50566A);
        g.fill_circle(lx, ly, 5, 0x1A1C22);
    }
    // botões (knobs): ponteiro de -135° a +135° conforme o valor
    let nk = knobs.len();
    let kr = (pw / 9).min(ph / 14).max(5);
    let cols = nk.clamp(1, 3) as i32;
    let linhas_k = ((nk + 2) / 3) as i32;
    let maxc = ((pw / (cols + 1)) / 8).max(2) as usize;
    for (j, (rot, f)) in knobs.iter().enumerate() {
        let (r, c) = ((j / 3) as i32, (j % 3) as i32);
        let kx = x + pw * (c + 1) / (cols + 1);
        let ky = y + 26 + kr + r * (2 * kr + 16);
        g.fill_circle(kx + 2, ky + 2, kr, 0x08090B);
        g.fill_circle(kx, ky, kr, 0x9AA0AA);
        g.fill_circle(kx, ky, kr - 2, 0x1A1C20);
        g.fill_circle(kx - kr / 3, ky - kr / 3, (kr / 3).max(1), 0x3C3F46);
        let ang = (-135.0 + 270.0 * *f) * core::f32::consts::PI / 180.0;
        let (ex, ey) = (kx + (seno(ang) * (kr - 2) as f32) as i32, ky - (cosseno(ang) * (kr - 2) as f32) as i32);
        for d in 0..2 {
            g.line(kx + d, ky, ex + d, ey, 0xF2F2F2);
            g.line(kx, ky + d, ex, ey + d, 0xF2F2F2);
        }
        if selk == Some(j) {
            g.circle(kx, ky, kr + 3, 0xFFD54A);
            g.circle(kx, ky, kr + 4, 0xFFD54A);
        }
        let mut lt = Text::<16>::new();
        for ch in rot.chars().take(maxc) {
            let _ = lt.write_char(ch);
        }
        let lw = Gfx::text_width(lt.as_str(), 1);
        g.text(kx - lw / 2, ky + kr + 4, 1, lt.as_str(), if on { 0xF0F0F0 } else { 0xA8A8A8 }, TRANSPARENT);
    }
    let fim_k = if nk > 0 { y + 26 + linhas_k * (2 * kr + 16) } else { y + 26 };
    // nome gravado (sombra embaixo, letra clara em cima)
    let sc = if pw >= 150 { 2 } else { 1 };
    let mut nt = Text::<16>::new();
    for ch in nome.chars().take(((pw - 8) / (8 * sc as i32)).max(1) as usize) {
        let _ = nt.write_char(ch);
    }
    let nw = Gfx::text_width(nt.as_str(), sc);
    let ny = fim_k + 4;
    g.text(x + (pw - nw) / 2 + 1, ny + 1, sc, nt.as_str(), escurece(base, 170), TRANSPARENT);
    g.text(x + (pw - nw) / 2, ny, sc, nt.as_str(), if on { 0xF6F6F6 } else { 0xC8C8C8 }, TRANSPARENT);
    let mut abaixo = ny + 8 * sc as i32 + 3;
    if !on {
        let dw = Gfx::text_width("DESLIGADO", 1);
        g.fill_rect(x + (pw - dw) / 2 - 3, abaixo, dw + 6, 11, 0x3A1416);
        g.text(x + (pw - dw) / 2, abaixo + 2, 1, "DESLIGADO", 0xFF8080, TRANSPARENT);
        abaixo += 13;
    }
    // chave de pé (footswitch) metálica, no espaço que sobrou embaixo
    let livre = (y + ph - 6) - abaixo;
    let fr = ((livre / 2) - 4).min(pw / 8).max(4);
    let (fx, fy) = (x + pw / 2, abaixo + livre / 2);
    g.fill_circle(fx + 2, fy + 3, fr + 3, 0x0A0B0D);
    g.fill_circle(fx, fy, fr + 3, 0x5E626A);
    g.fill_circle(fx, fy, fr, 0xA8ACB4);
    g.fill_circle(fx, fy, (fr - 3).max(2), 0xD8DCE2);
    g.fill_circle(fx - fr / 3, fy - fr / 3, (fr / 4).max(1), 0xF4F6F8);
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
    /// Menu na tecla 14, só na página 2 (editar) sem diálogo aberto (decisão do usuário, exceção do app cadeia à regra
    /// "Menu = tecla F"); nas outras telas a tecla 14 fica vazia e não sai do app.
    fn menu_pos(&self) -> usize {
        if self.tela_d6() == 0 && self.pagina == 1 {
            13
        } else {
            usize::MAX
        }
    }
    /// O ícone do Menu já vai em `icons` (ver `fixas`).
    fn menu_icon(&self) -> Option<&'static [u8]> {
        None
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
        // argumentos = comandos do editor separados por ';' (ex.: `cadeia "desliga 1;w;diff 1;q!"`), executados em ordem,
        // um a cada 2 s, como se digitados depois de ':'
        self.roteiro = ulib::args().split(';').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).rev().collect();
        self.roteiro_t = ulib::uptime_ms() + 2000;
        self.desenha();
    }
    fn on_press(&mut self, pos: usize) {
        // a tecla n do D6 = Fn do teclado; nos diálogos (seletor, nome, comando) só valem item acima/abaixo, voltar e OK
        self.redesenha = true;
        self.msg.clear();
        let tk = self.legenda().get(pos).copied().unwrap_or(VAZIA);
        self.ev(&format!("tecla D6/F{} = {}{}{}", pos + 1, tk.l1, if tk.l2.is_empty() { "" } else { " " }, tk.l2));
        self.dbg_d6 = true;
        self.on_press_d6(pos);
        self.dbg_d6 = false;
    }
    fn on_char(&mut self, c: u8) {
        self.redesenha = true;
        self.msg.clear();
        if !self.dbg_d6 {
            let a = self.acao_char(c);
            if a.is_empty() {
                self.ev(&format!("tecla teclado/{}", nome_tecla(c)));
            } else {
                self.ev(&format!("tecla teclado/{} = {a}", nome_tecla(c)));
            }
        }
        match self.modo {
            Modo::Numero => {
                self.tecla_numero(c);
                return;
            }
            Modo::Erros => {
                self.tecla_erros(c);
                return;
            }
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
            Modo::Escolhe if self.troca => {
                let q = self.arquivos_sel().len().max(1);
                match c {
                    0x1B => {
                        self.troca = false;
                        self.modo = Modo::Normal;
                        self.avisa("Trocar arquivo cancelado: nada mudou");
                    }
                    KEY_LEFT => self.pick = self.pick.saturating_sub(5),
                    KEY_RIGHT => self.pick = (self.pick + 5).min(q - 1),
                    KEY_UP => self.pick = (self.pick + q - 1) % q,
                    KEY_DOWN => self.pick = (self.pick + 1) % q,
                    b'\n' | b'\r' => {
                        self.troca = false;
                        self.modo = Modo::Normal;
                        if self.arquivos_sel().is_empty() {
                            let ext = self.arquivo_sel().map(|x| x.2).unwrap_or("nbn");
                            let o = self.onde_por(ext);
                            self.avisa(&o[0]);
                        } else if let Some(f) = self.arquivos_sel().get(self.pick).cloned() {
                            let antes = self.valor_arquivo();
                            if antes == f {
                                self.avisa(&format!("{f} já era o arquivo: nada mudou"));
                            } else {
                                self.aplica(|me| me.poe_arquivo(&f));
                                let a = if antes.is_empty() { "(nenhum)".to_string() } else { antes };
                                self.avisa(&format!("Arquivo trocado: {a} → {f}"));
                            }
                        }
                    }
                    _ => {}
                }
                return;
            }
            Modo::Escolhe => {
                let q = self.lista_novos();
                match c {
                    0x1B => {
                        self.modo = Modo::Normal;
                        if self.cadeia_nova {
                            // desistiu da cadeia paralela: volta ao estado de antes de criá-la (sem deixar "refazer")
                            self.cadeia_nova = false;
                            if let Some(s) = self.undo.pop() {
                                self.restaura(s);
                            }
                            self.avisa("Nova cadeia paralela cancelada: nada mudou");
                        }
                    }
                    KEY_LEFT => self.pick = self.pick.saturating_sub(5),
                    KEY_RIGHT => self.pick = (self.pick + 5).min(q - 1),
                    KEY_UP => self.pick = (self.pick + q - 1) % q,
                    KEY_DOWN => self.pick = (self.pick + 1) % q,
                    b'\n' | b'\r' => {
                        self.modo = Modo::Normal;
                        self.cadeia_nova = false;
                        let p = self.pick;
                        self.aplica(|me| me.acrescenta(p));
                    }
                    _ => {}
                }
                return;
            }
            Modo::Cmd => {
                match c {
                    0x1B => self.volta_do_cmd(),
                    b'\n' | b'\r' => {
                        self.volta_do_cmd();
                        self.comando();
                    }
                    0x08 | 0x7F => {
                        if !self.buf.pop() {
                            self.volta_do_cmd();
                        }
                    }
                    32..=126 if self.buf.len() < 120 => {
                        // até 120 caracteres: cabe um :plugin de terceiros com os argumentos
                        let mut b = [0u8; 4];
                        self.buf.push_str((c as char).encode_utf8(&mut b));
                    }
                    _ => {}
                }
                return;
            }
            Modo::MidiLista | Modo::MidiAcao | Modo::MidiEspera | Modo::MidiConfirma => {
                if c == b':' {
                    self.modo_ant = self.modo;
                    self.buf.clear();
                    self.modo = Modo::Cmd;
                } else {
                    self.tecla_midi(c);
                }
                return;
            }
            Modo::Normal => {}
        }
        if let Some((_, l)) = self.texto_ver.as_ref() {
            let n = l.len();
            match c {
                KEY_UP => self.texto_rol = self.texto_rol.saturating_sub(1),
                KEY_DOWN => self.texto_rol = (self.texto_rol + 1).min(n.saturating_sub(1)),
                KEY_PGUP => self.texto_rol = self.texto_rol.saturating_sub(20),
                KEY_PGDN => self.texto_rol = (self.texto_rol + 20).min(n.saturating_sub(1)),
                _ => self.texto_ver = None,
            }
            return;
        }
        if self.ajuda {
            // qualquer tecla fecha a ajuda; ?, Esc e Enter só fecham
            self.ajuda = false;
            if matches!(c, b'?' | 0x1B | b'\n' | b'\r') {
                return;
            }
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
                self.modo_ant = Modo::Normal;
                self.modo = Modo::Cmd;
            }
            b'm' => self.abre_midi(),
            b'u' | 0x1A => self.desfaz(),
            0x12 | 0x19 => self.refaz(),
            0x13 => self.salva(),
            b'?' => self.ajuda = true,
            b'f' => {
                self.fino = !self.fino;
                self.envia_icones();
                let m = match self.faixa(self.row) {
                    Some(f) => {
                        let v = self.valor_num(self.row).unwrap_or(f.def);
                        format!("Passo {}: {} por toque em {}", if self.fino { "fino" } else { "normal" }, fnum(f.passo_em(v, false, self.fino)), self.linhas().get(self.row).map(|x| x.0.clone()).unwrap_or_default())
                    }
                    None => format!("Passo {}", if self.fino { "fino (1/10)" } else { "normal" }),
                };
                self.avisa(&m);
            }
            0x05 => self.abre_numero(None),
            b'e' => self.abre_erros(),
            b'o' => self.abre_troca(),
            b'0'..=b'9' => self.abre_numero(Some(c)),
            b' ' => self.liga_desliga_sel(),
            0x1B => {
                if self.pagina != ORDEM_PAG[0] {
                    self.pagina = ORDEM_PAG[0]; // Esc volta à primeira página (liga/desliga)
                    self.grupo = 0;
                    self.envia_icones();
                }
            }
            b'Z' => self.z_pend = true,
            KEY_LEFT => self.passo_no(-1),
            KEY_RIGHT => self.passo_no(1),
            b'p' | b'P' => {
                // próxima / anterior, circular nos dois sentidos, na ordem da tela (liga/desliga, editar, cadeias, boards)
                let i = num_pag(self.pagina) - 1;
                self.pagina = ORDEM_PAG[if c == b'p' { (i + 1) % 4 } else { (i + 3) % 4 }];
                self.grupo = 0;
                self.envia_icones();
            }
            b'n' => self.abre_nova_cadeia(),
            b'N' => self.aplica(|me| me.tira_cadeia()),
            b'v' | 0x09 => self.troca_vista(0),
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
            b'\n' | b'\r' if self.faixa(self.row).is_some() => self.abre_numero(None),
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
    fn on_deck(&mut self, ligado: bool) {
        // o framework acabou de mandar `icons()` inteiro (com o Menu) ao D6 recém-ligado: é o que está nele agora
        self.d6_no_aparelho = [(0, 0); 15];
        if ligado {
            let q = self.d6_desejado();
            for (pos, j) in q.iter().enumerate() {
                let enviado = pos == 14 || self.icons3.iter().any(|x| x.0 == pos);
                self.d6_no_aparelho[pos] = if enviado { (j.as_ptr() as usize, j.len()) } else { (ICON_VAZIO.as_ptr() as usize, ICON_VAZIO.len()) };
            }
            ulib::println!("[cadeia] D6 ligado: layout {} já está no aparelho", self.nome_tela());
        }
        self.d6_quer = true;
    }
    fn on_tick(&mut self) -> bool {
        self.d6_envia();
        let agora = ulib::uptime_ms();
        if !self.dbg.inicio {
            self.dbg.inicio = true;
            let pac = historico::le("/pacote.txt", 512).unwrap_or_default();
            let pac = pac.lines().next().unwrap_or("?").to_string();
            let txt = format!(
                "início: cadeia {} · pacote {} · log {} (sessão {}) · D6 {}",
                ulib::hud::VERSION,
                pac,
                if self.dbg.ok { DBG_PASTA } else { "só serial (sem /dados)" },
                self.dbg.sessao,
                if ulib::deck_present() { "ligado" } else { "ausente" }
            );
            self.ev(&txt);
        }
        if agora.saturating_sub(self.dbg.vivo_ms) >= 1000 {
            self.dbg.vivo_ms = agora;
            let fila = if ulib::deck_present() { ulib::deck_pending() } else { 0 };
            let txt = format!(
                "vivo: página {} vista {} board {}/{} nó {} linha {} erros {} fila D6 {} · último desenho {} ms · pior descarga do log {} ms",
                num_pag(self.pagina),
                self.vista,
                self.b + 1,
                self.boards.len(),
                self.cur,
                self.row + 1,
                self.n_erros(),
                fila,
                self.us_desenho / 1000,
                self.dbg.pior_ms
            );
            self.ev(&txt);
        }
        if agora.saturating_sub(self.dbg.desc_ms) >= self.dbg.intervalo_ms {
            self.dbg.desc_ms = agora;
            let dt = self.dbg.descarrega();
            if dt > 100 && self.dbg.intervalo_ms < 5000 {
                self.dbg.intervalo_ms = 5000;
                self.ev(&format!("descarga do log lenta ({dt} ms): passa a cada 5 s (erros e operações de risco continuam na hora)"));
            } else if dt > 50 {
                self.ev(&format!("descarga do log: {dt} ms"));
            }
        }
        // sem timer, piscar nem redesenho periódico: só redesenha quando uma tecla ou uma mensagem MIDI mudou o estado
        if !self.roteiro.is_empty() && ulib::uptime_ms() >= self.roteiro_t {
            if let Some(c) = self.roteiro.pop() {
                ulib::println!("[cadeia] roteiro: :{c}");
                self.texto_ver = None;
                self.buf = Text::from_str(&c);
                self.comando();
                self.redesenha = true;
            }
            self.roteiro_t = ulib::uptime_ms() + 2000;
        }
        let mut ev = [ulib::MidiEvent { device: 0, status: 0, data1: 0, data2: 0 }; 16];
        let n = ulib::midi_read(&mut ev);
        for e in ev.iter().take(n) {
            self.recebe_midi(e.status, e.data1, e.data2);
        }
        if self.modo == Modo::MidiEspera {
            // a contagem é a única coisa que redesenha sozinha, 1 vez por segundo e só durante o APRENDER
            let passou = ulib::uptime_ms().saturating_sub(self.midi_desde) / 1000;
            if passou >= 10 {
                self.modo = Modo::MidiLista;
                self.avisa("Nenhuma mensagem MIDI em 10 s: nada aprendido");
                self.redesenha = true;
            } else if 10 - passou != self.midi_seg {
                self.midi_seg = 10 - passou;
                self.redesenha = true;
            }
        }
        if !self.redesenha {
            return false;
        }
        self.redesenha = false;
        self.envia_icones();
        self.desenha();
        true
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
        troca: false,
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
        pagina: ORDEM_PAG[0], // abre na página de liga/desliga
        grupo: 0,
        icons3: {
            let mut v = ICONS_P1.to_vec();
            v.push((5, P_FINO));
            v.push((9, P_DIGITAR));
            v.push((7, ICON_SEM_PLUGIN));
            v.push((4, ICON_VISTA_PEDAL));
            v
        },
        centro: -1,
        d6_tela: 0,
        y_painel: 0,
        fino: false,
        err_sel: 0,
        dbg: Dbg::novo(),
        dbg_d6: false,
        dbg_issues: Vec::new(),
        d6_quer: false,
        d6_no_aparelho: [(0, 0); 15],
        d6_envios: 0,
        num_row: 0,
        num_novo: false,
        num_erro: String::new(),
        cadeia_nova: false,
        vista: 1,
        ajuda: false,
        texto_ver: None,
        texto_rol: 0,
        roteiro: Vec::new(),
        roteiro_t: 0,
        ui: None,
        topo: 160,
        modo_ant: Modo::Normal,
        midi_ult: None,
        midi_sel: 0,
        midi_acao: 0,
        midi_edita: None,
        midi_desde: 0,
        midi_seg: 0,
        midi_cap: None,
        cache: Vec::new(),
        cache_p: Vec::new(),
        atlas: None,
        palco: None,
        redesenha: false,
        desenhos: 0,
        us_desenho: 0,
        partes: [0; 5],
        nao_entendi: 0,
        issues: Vec::new(),
        custo: Vec::new(),
    });
}
