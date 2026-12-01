//! rig: o player de boards do LeanOS. Toca o pacote que o PluginBoard (modo LeanOS) gera (docs/RIG.md).
//!
//! Uso: `rig [sim] [pasta-do-pacote] [lat=<ms>]`   (padrao: /dados/rig, se tiver rig.txt, senao /rig)
//!   Controles MIDI (instrucoes `midi ...` do rig.txt): CC/nota/Program Change trocam de board, ligam o mudo
//!   e movem o volume de saida e o ganho de entrada (docs/RIG.md).
//!   `block=<16|32|64|128>` troca o bloco do pacote (so para testar); `lat=` e o adiantamento da saida em ms, aceita decimais (padrao 3; abaixo de ~2.4 a saida do Quantum nao volta; 0 = modo normal de 58 ms, sem baixa latencia).
//!   `rig jitter [segundos]`: mede o jitter do sistema (maior intervalo entre voltas de um laco num core
//!   reservado, com e sem a reserva, com carga nos outros cores): decide se o kernel geral basta.
//!   - ao vivo: entrada da Quantum (canal 1 = L, 2 = R) -> cadeia do board atual -> saida (L = R);
//!     teclas 1/2 (ou p/n, setas): board anterior/seguinte, 3 (ou m): mudo; Menu volta ao menu.
//!   - `sim`: sem interface de audio; processa um sinal sintetico em cada board e mostra o custo.
//!
//! Cada board e uma cadeia mono: ganho -> gate -> estagios (plugins LOSP e EQ) -> volume. Os plugins sao
//! modulos `.plg` carregados do cartao pelo kernel (docs/LOSP.md). Todos os boards sao montados antes de
//! tocar (nada de ler o cartao ao trocar), e a troca usa um fade de ~20 ms.
//!
//! Compilado hardfloat (aarch64-unknown-none). Veja user/Cargo.toml.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicUsize, Ordering};
use losp::host::{Instance, Module};
use nam::fx::{Band, BandKind, Eq, Gain, Gate};
use rigpkg::{EqKind, MidiAction, MidiMap, MidiTrigger, Package, Stage};
use ulib::app::{self, App};
use ulib::util::{tick_freq, ticks};
use ulib::{args, print, println, read_file};

ulib::entry!(main);

// ---- alocador simples: um bloco fixo no .bss, sem liberar nada --------------------------

const HEAP_SIZE: usize = 56 << 20;

#[repr(align(64))]
struct Heap(UnsafeCell<[u8; HEAP_SIZE]>);
unsafe impl Sync for Heap {}
static HEAP: Heap = Heap(UnsafeCell::new([0; HEAP_SIZE]));
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Bump;
unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let mut cur = NEXT.load(Ordering::Relaxed);
        loop {
            let start = (cur + l.align() - 1) & !(l.align() - 1);
            let end = start + l.size();
            if end > HEAP_SIZE {
                return core::ptr::null_mut();
            }
            match NEXT.compare_exchange(cur, end, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return unsafe { (HEAP.0.get() as *mut u8).add(start) },
                Err(c) => cur = c,
            }
        }
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}
#[global_allocator]
static ALLOC: Bump = Bump;

// ---- host dos plugins LOSP ---------------------------------------------------------------

unsafe extern "C" fn h_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe { alloc::alloc::alloc(Layout::from_size_align_unchecked(size, align)) }
}
unsafe extern "C" fn h_free(p: *mut u8, size: usize, align: usize) {
    unsafe { alloc::alloc::dealloc(p, Layout::from_size_align_unchecked(size, align)) }
}
unsafe extern "C" fn h_log(msg: *const u8, len: usize) {
    let s = unsafe { core::slice::from_raw_parts(msg, len) };
    println!("[plugin] {}", core::str::from_utf8(s).unwrap_or("?"));
}
unsafe extern "C" fn h_uptime() -> u64 {
    ulib::uptime_ms() * 1000
}
static HOST: losp::HostApi = losp::HostApi { abi: losp::ABI_VERSION, alloc: h_alloc, free: h_free, log: h_log, uptime_us: h_uptime };

/// Tamanho do bloco do pacote (16, 32, 64 ou 128); fixado ao ler o rig.txt, antes de montar os boards.
static BLK: AtomicUsize = AtomicUsize::new(64);
/// `block=N` na linha de comando: troca o bloco do pacote (para testar tamanhos diferentes sem editar o rig.txt).
static BLK_OVERRIDE: AtomicUsize = AtomicUsize::new(0);

fn blk() -> usize {
    BLK.load(Ordering::Relaxed)
}
const RATE: f32 = 48000.0;
/// Fade na troca de board: ~960 amostras = 20 ms, em blocos do tamanho do pacote.
fn fade_blocks() -> usize {
    (960 / blk()).max(1)
}

// ---- pacote em memoria -------------------------------------------------------------------

/// Junta a pasta do pacote com um caminho relativo.
fn join(dir: &str, rel: &str) -> String {
    format!("{}/{}", dir.trim_end_matches('/'), rel)
}

/// Le um arquivo inteiro (ate `limit` bytes) num Vec.
fn read_all(path: &str, buf: &mut Vec<u8>) -> Result<usize, String> {
    let n = read_file(path, buf).ok_or_else(|| format!("{path}: nao achei o arquivo"))?;
    if n == buf.len() {
        return Err(format!("{path}: grande demais (limite {} KiB)", buf.len() / 1024));
    }
    Ok(n)
}

/// Um modulo `.plg` ja carregado (cada um e carregado uma vez por processo).
struct Mods {
    list: Vec<(String, Module)>,
}

impl Mods {
    fn get(&mut self, pkg: &Package, dir: &str, id: &str) -> Result<usize, String> {
        if let Some(i) = self.list.iter().position(|(k, _)| k == id) {
            return Ok(i);
        }
        let path = match pkg.modules.iter().find(|m| m.id == id) {
            Some(m) => join(dir, &m.path),
            None => format!("/plugins/{}.plg", id.rsplit('.').next().unwrap_or(id)),
        };
        let entry = ulib::plugin_load(&path).ok_or_else(|| format!("{path}: o kernel nao carregou o modulo (veja dmesg)"))?;
        let f: extern "C" fn() -> *const losp::PluginTable = unsafe { core::mem::transmute(entry) };
        let m = unsafe { Module::from_table(f()) }.map_err(|e| format!("{path}: modulo recusado ({e:?})"))?;
        if m.desc.id != id {
            return Err(format!("{path}: e o plugin {}, nao {id}", m.desc.id));
        }
        self.list.push((id.to_string(), m));
        Ok(self.list.len() - 1)
    }
}

enum Rt {
    /// O plugin e os nomes dos parametros (para os controles MIDI `param`).
    Plug(Instance, Vec<String>),
    Eq(Eq),
}

/// A cadeia montada de um board.
struct BoardRt {
    name: String,
    in_gain: Gain,
    gate: Option<Gate>,
    stages: Vec<Rt>,
    volume: Gain,
    a: Vec<f32>,
    b: Vec<f32>,
}

impl BoardRt {
    fn process(&mut self, input: &[f32], out: &mut [f32]) {
        self.a.copy_from_slice(input);
        self.in_gain.process(&mut self.a);
        if let Some(g) = &mut self.gate {
            g.process(&mut self.a);
        }
        for s in &mut self.stages {
            match s {
                Rt::Plug(p, _) => {
                    p.process(&self.a, &mut self.b).unwrap();
                    core::mem::swap(&mut self.a, &mut self.b);
                }
                Rt::Eq(e) => e.process(&mut self.a),
            }
        }
        self.volume.process(&mut self.a);
        out.copy_from_slice(&self.a);
    }

    fn reset(&mut self) {
        self.in_gain.snap();
        self.volume.snap();
        if let Some(g) = &mut self.gate {
            g.reset();
        }
        for s in &mut self.stages {
            match s {
                Rt::Plug(p, _) => p.reset(),
                Rt::Eq(e) => e.reset(),
            }
        }
    }
}

fn band_kind(k: EqKind) -> BandKind {
    match k {
        EqKind::HighPass => BandKind::HighPass,
        EqKind::LowPass => BandKind::LowPass,
        EqKind::LowShelf => BandKind::LowShelf,
        EqKind::HighShelf => BandKind::HighShelf,
        EqKind::Peak => BandKind::Peak,
    }
}

/// Monta um board: cria os plugins, aplica parametros e entrega os arquivos (assets).
fn build_board(def: &rigpkg::Board, pkg: &Package, dir: &str, mods: &mut Mods, fbuf: &mut Vec<u8>) -> Result<BoardRt, String> {
    let mut stages = Vec::new();
    for st in &def.stages {
        match st {
            Stage::Eq(e) => stages.push(Rt::Eq(Eq::new(RATE, &[Band { kind: band_kind(e.kind), freq: e.freq, gain_db: e.gain_db, q: e.q }]))),
            Stage::Plugin(p) => {
                let mi = mods.get(pkg, dir, &p.id).map_err(|e| format!("linha {}: {e}", p.line))?;
                let m = &mods.list[mi].1;
                let mut inst = m.instance(&HOST, RATE, blk() as u32).map_err(|e| format!("linha {}: {}: nao criou a instancia ({e:?})", p.line, p.id))?;
                // parametros primeiro, assets depois
                for (k, v) in &p.args {
                    if let Some(i) = m.desc.params.iter().position(|d| &d.name == k) {
                        let val: f32 = v.parse().map_err(|_| format!("linha {}: {k}={v} nao e um numero", p.line))?;
                        inst.set_param(i as u32, val).map_err(|e| format!("linha {}: {k}: {e:?}", p.line))?;
                    } else if !m.desc.assets.iter().any(|a| &a.name == k) {
                        return Err(format!("linha {}: {}: chave desconhecida \"{k}\"", p.line, p.id));
                    }
                }
                for (k, v) in &p.args {
                    if let Some(i) = m.desc.assets.iter().position(|a| &a.name == k) {
                        let path = join(dir, v);
                        let n = read_all(&path, fbuf).map_err(|e| format!("linha {}: {e}", p.line))?;
                        inst.load_asset(i as u32, &fbuf[..n]).map_err(|e| format!("linha {}: {path}: o plugin recusou o arquivo ({e:?})", p.line))?;
                    }
                }
                stages.push(Rt::Plug(inst, m.desc.params.iter().map(|d| d.name.clone()).collect()));
            }
        }
    }
    let gate = def.gate.map(|g| Gate::new(RATE, g.open_db, g.hyst_db, g.attack_ms, g.hold_ms, g.release_ms, g.floor_db));
    let mut b = BoardRt {
        name: def.name.clone(),
        in_gain: Gain::new(RATE, def.in_gain, 10.0),
        gate,
        stages,
        volume: Gain::new(RATE, def.volume, 10.0),
        a: vec![0.0; blk()],
        b: vec![0.0; blk()],
    };
    b.reset();
    Ok(b)
}

/// Carrega o pacote de `dir`: le e valida o rig.txt, monta os boards. Boards com erro ficam `None`.
struct Loaded {
    pkg: Package,
    boards: Vec<Option<BoardRt>>,
    problems: Vec<String>,
}

fn load_package(dir: &str) -> Result<Loaded, String> {
    let mut text = vec![0u8; 256 * 1024];
    let n = read_all(&join(dir, "rig.txt"), &mut text)?;
    let text = core::str::from_utf8(&text[..n]).map_err(|_| "rig.txt nao e UTF-8".to_string())?;
    let parsed = rigpkg::parse(text);
    let mut problems: Vec<String> = parsed.errors.iter().map(|e| format!("rig.txt linha {}: {}", e.line, e.msg)).collect();
    let mut pkg = parsed.package.ok_or_else(|| problems.join("; "))?;
    let ov = BLK_OVERRIDE.load(Ordering::Relaxed);
    if ov != 0 {
        pkg.block = ov as u32;
    }
    if matches!(pkg.block, 16 | 32 | 64 | 128) {
        BLK.store(pkg.block as usize, Ordering::Relaxed);
    }
    let issues = rigpkg::check(&pkg);
    let mut bad_board = vec![false; pkg.boards.len()];
    for i in &issues {
        let tag = if i.severity == rigpkg::Severity::Error { "erro" } else { "aviso" };
        problems.push(format!("{tag}: {}", i.msg));
        if i.severity == rigpkg::Severity::Error {
            match i.board {
                Some(b) => bad_board[b] = true,
                None => return Err(format!("pacote recusado: {}", i.msg)),
            }
        }
    }
    let mut mods = Mods { list: Vec::new() };
    let mut fbuf = vec![0u8; 4 << 20];
    let mut boards = Vec::new();
    for (i, def) in pkg.boards.iter().enumerate() {
        if bad_board[i] {
            boards.push(None);
            continue;
        }
        match build_board(def, &pkg, dir, &mut mods, &mut fbuf) {
            Ok(b) => boards.push(Some(b)),
            Err(e) => {
                problems.push(format!("board \"{}\": {e}", def.name));
                boards.push(None);
            }
        }
    }
    Ok(Loaded { pkg, boards, problems })
}

fn find_package() -> String {
    for d in ["/dados/rig", "/rig"] {
        let mut b = vec![0u8; 16];
        if read_file(&join(d, "rig.txt"), &mut b).is_some() {
            return d.to_string();
        }
    }
    "/rig".to_string()
}

// ---- sinais e conversoes -----------------------------------------------------------------

/// Sinal de teste deterministico (serra + ruido), sem libm.
fn test_signal(n: usize) -> Vec<f32> {
    let mut s = 12345u32;
    (0..n)
        .map(|i| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((s >> 8) as f32 / 8_388_608.0 - 1.0) * 0.05;
            ((i % 109) as f32 / 54.5 - 1.0) * 0.3 + noise
        })
        .collect()
}

fn to_i24(x: f32) -> i32 {
    (x.clamp(-1.0, 1.0) * 8_388_607.0) as i32
}

// ---- modo sim ----------------------------------------------------------------------------

fn sim(dir: &str, runs: usize) {
    println!("rig sim: pacote em {dir}");
    let l = match load_package(dir) {
        Ok(l) => l,
        Err(e) => {
            println!("  ERRO: {e}");
            return;
        }
    };
    println!("  \"{}\": {} boards", l.pkg.name, l.boards.len());
    for p in &l.problems {
        println!("  {p}");
    }
    let f = tick_freq();
    let sig = test_signal(blk() * 64);
    let mut out = vec![0.0f32; blk()];
    println!("  board                        custo medio/pior (us)   % do bloco (med/pior)   estimado (us)");
    for (i, b) in l.boards.into_iter().enumerate() {
        let Some(mut b) = b else {
            println!("  {:<28} pulado (erro)", l.pkg.boards[i].name);
            continue;
        };
        for k in 0..30 {
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut out);
        }
        let mut dt = vec![0u32; runs];
        for (k, d) in dt.iter_mut().enumerate() {
            let t0 = ticks();
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut out);
            *d = (ticks() - t0) as u32;
        }
        dt.sort_unstable();
        let us = |t: u32| t as f64 * 1e6 / f as f64;
        let (med, worst) = (us(dt[runs / 2]), us(dt[runs - 1]));
        let budget = blk() as f64 * 1e6 / 48000.0;
        println!(
            "  {:<28} {:>8.1} / {:>8.1}       {:>5.1}% / {:>5.1}%          {:>6.0}",
            b.name,
            med,
            worst,
            100.0 * med / budget,
            100.0 * worst / budget,
            rigpkg::board_cost_us_at(&l.pkg.boards[i], l.pkg.block) * blk() as f32 / 64.0
        );
    }
}

// ---- modo ao vivo (app do D6) --------------------------------------------------------------

struct Rig {
    dir: String,
    pkg: Package,
    boards: Vec<Option<BoardRt>>,
    problems: Vec<String>,
    cur: usize,
    /// Board que esta saindo durante o fade e quantos blocos de fade faltam.
    prev: Option<usize>,
    fade_left: usize,
    mute: bool,
    /// Mapa MIDI do pacote, estado de cada CC (para pegar so a subida) e os ganhos controlaveis.
    midi: Vec<MidiMap>,
    cc_on: [bool; 128],
    in_gain: Gain,
    master: Gain,
    mbuf: [ulib::MidiEvent; 32],
    last_midi: String,
    inq: Vec<f32>,
    rd: Vec<i32>,
    wr: Vec<i32>,
    o_new: Vec<f32>,
    o_old: Vec<f32>,
    // estatisticas (janela de ~1 s)
    f: u64,
    work: u64,
    worst: u64,
    blocks: u32,
    lost_in: u32,
    lost_out: u32,
    peak_in: f32,
    peak_out: f32,
    has_input: bool,
    last_draw_ms: u64,
    shown: (f64, f64, f32, f32),
    lat_us: u32,
    /// Sem entrada de audio: sinal de demonstracao gerado em tempo real (ultimo instante e posicao).
    demo_last: u64,
    demo_pos: usize,
    demo: Vec<f32>,
    /// Presets de parametros por board: (board, plugin, k-esima instancia, parametro, valor). Gravados em
    /// `<pacote>/presets.txt` no maximo 1x por segundo e reaplicados ao ligar.
    presets: Vec<(usize, String, u8, String, f32)>,
    presets_dirty_ms: u64,
}

/// Blocos de silencio escritos antes de comecar: a folga que absorve o jitter entre o laco do rig e a
/// thread de audio do kernel (1 bloco = 1,3 ms de latencia a mais, mas sem estalos).
const PRIME_BLOCKS: usize = 1;

impl Rig {
    fn new(dir: &str, l: Loaded, lat_us: u32) -> Rig {
        let first = l.boards.iter().position(|b| b.is_some()).unwrap_or(0);
        let midi = l.pkg.midi.clone();
        Rig {
            dir: dir.to_string(),
            pkg: l.pkg,
            boards: l.boards,
            problems: l.problems,
            cur: first,
            prev: None,
            fade_left: 0,
            mute: false,
            midi,
            cc_on: [false; 128],
            in_gain: Gain::new(RATE, 0.0, 10.0),
            master: Gain::new(RATE, 0.0, 10.0),
            mbuf: [ulib::MidiEvent { device: 0, status: 0, data1: 0, data2: 0 }; 32],
            last_midi: String::new(),
            inq: Vec::with_capacity(blk() * 8),
            rd: vec![0; 2 * 512],
            wr: vec![0; 2 * blk()],
            o_new: vec![0.0; blk()],
            o_old: vec![0.0; blk()],
            f: tick_freq(),
            work: 0,
            worst: 0,
            blocks: 0,
            lost_in: 0,
            lost_out: 0,
            peak_in: 0.0,
            peak_out: 0.0,
            has_input: true,
            last_draw_ms: 0,
            shown: (0.0, 0.0, 0.0, 0.0),
            lat_us,
            demo_last: 0,
            demo_pos: 0,
            demo: test_signal(blk() * 109),
            presets: Vec::new(),
            presets_dirty_ms: 0,
        }
    }

    /// Le `<pacote>/presets.txt` (linhas `board plugin:k parametro valor`, board a partir de 1) e aplica.
    fn load_presets(&mut self) {
        let mut buf = vec![0u8; 16 * 1024];
        let Some(n) = read_file(&join(&self.dir, "presets.txt"), &mut buf) else { return };
        let text = String::from_utf8_lossy(&buf[..n]).to_string();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let t: Vec<&str> = line.split_whitespace().collect();
            if t.len() != 4 {
                continue;
            }
            let (Ok(bd), Ok(v)) = (t[0].parse::<usize>(), t[3].parse::<f32>()) else { continue };
            let (id, nth) = match t[1].split_once(':') {
                Some((i, k)) => (i, k.parse::<u8>().unwrap_or(1)),
                None => (t[1], 1),
            };
            if bd >= 1 && self.apply_param_at(bd - 1, id, nth, t[2], v).is_some() {
                self.remember(bd - 1, id, nth, t[2], v);
            }
        }
        println!("rig: presets lidos ({} valores aplicados)", self.presets.len());
    }

    fn remember(&mut self, bd: usize, id: &str, nth: u8, name: &str, v: f32) {
        match self.presets.iter_mut().find(|e| e.0 == bd && e.1 == id && e.2 == nth && e.3 == name) {
            Some(e) => e.4 = v,
            None => self.presets.push((bd, id.to_string(), nth, name.to_string(), v)),
        }
    }

    fn save_presets(&mut self) {
        let mut s = String::from("# presets de parametros por board (gerado pelo rig): board plugin:k parametro valor
");
        for e in &self.presets {
            s += &format!("{} {}:{} {} {}
", e.0 + 1, e.1, e.2, e.3, e.4);
        }
        let ok = ulib::fs::write(&join(&self.dir, "presets.txt"), s.as_bytes());
        println!("rig: presets salvos ({} valores, {})", self.presets.len(), if ok { "ok" } else { "FALHOU" });
    }

    /// Vai direto ao board `idx` (0 = o primeiro), se existir e estiver pronto.
    fn goto(&mut self, idx: usize) {
        if idx < self.boards.len() && self.boards[idx].is_some() && idx != self.cur {
            if let Some(b) = self.boards[idx].as_mut() {
                b.reset();
            }
            self.prev = Some(self.cur);
            self.fade_left = fade_blocks();
            self.cur = idx;
        }
    }

    fn fire(&mut self, a: MidiAction) {
        match a {
            MidiAction::Next => self.step(1),
            MidiAction::Prev => self.step(-1),
            MidiAction::Mute => self.mute = !self.mute,
            MidiAction::Board(n) => self.goto((n as usize).saturating_sub(1)),
            MidiAction::Volume { .. } | MidiAction::InGain { .. } | MidiAction::Param { .. } => {}
        }
    }

    /// Muda o parametro `name` da `nth`-esima instancia de `plugin` no board atual. `None` se nao existe.
    fn apply_param(&mut self, plugin: &str, nth: u8, name: &str, v: f32) -> Option<()> {
        let cur = self.cur;
        self.apply_param_at(cur, plugin, nth, name, v)?;
        self.remember(cur, plugin, nth, name, v);
        if self.presets_dirty_ms == 0 {
            self.presets_dirty_ms = ulib::uptime_ms().max(1); // grava no maximo 1x por segundo, mesmo com o knob em movimento
        }
        Some(())
    }

    fn apply_param_at(&mut self, bd: usize, plugin: &str, nth: u8, name: &str, v: f32) -> Option<()> {
        let def = self.pkg.boards.get(bd)?;
        let mut count = 0;
        let mut idx = None;
        for (i, st) in def.stages.iter().enumerate() {
            if let Stage::Plugin(p) = st {
                if p.id == plugin {
                    count += 1;
                    if count == nth {
                        idx = Some(i);
                        break;
                    }
                }
            }
        }
        let board = self.boards.get_mut(bd)?.as_mut()?;
        if let Rt::Plug(inst, names) = board.stages.get_mut(idx?)? {
            let pi = names.iter().position(|n| n == name)?;
            inst.set_param(pi as u32, v).ok()?;
            return Some(());
        }
        None
    }

    /// Le os eventos MIDI pendentes e aplica o mapa do pacote.
    fn midi_poll(&mut self) {
        if self.midi.is_empty() {
            return;
        }
        let n = ulib::midi_read(&mut self.mbuf);
        for k in 0..n {
            let e = self.mbuf[k];
            let (kind, d1, d2) = (e.status & 0xF0, e.data1, e.data2);
            let maps: Vec<MidiMap> = self.midi.clone();
            for m in maps {
                match (kind, m.trigger) {
                    (0x90, MidiTrigger::Note(x)) if x == d1 && d2 > 0 => {
                        self.last_midi = format!("nota {d1}");
                        self.fire(m.action);
                    }
                    (0xB0, MidiTrigger::Cc(x)) if x == d1 => {
                        self.last_midi = format!("CC {d1} = {d2}");
                        let level = |lo: f32, hi: f32| lo + (hi - lo) * d2 as f32 / 127.0;
                        match m.action {
                            MidiAction::Volume { min_db, max_db } => self.master.set_db(level(min_db, max_db)),
                            MidiAction::InGain { min_db, max_db } => self.in_gain.set_db(level(min_db, max_db)),
                            MidiAction::Param { plugin, nth, name, min, max } => {
                                let v = level(min, max);
                                match self.apply_param(&plugin, nth, &name, v) {
                                    Some(()) => self.last_midi = format!("CC {d1} -> {name} = {v:.2}"),
                                    None => self.last_midi = format!("CC {d1}: {plugin}:{nth} {name} nao existe neste board"),
                                }
                            }
                            a => {
                                // so a subida (valor >= 64 depois de < 64): soltar o botao nao dispara de novo
                                let on = d2 >= 64;
                                let was = self.cc_on[d1 as usize];
                                self.cc_on[d1 as usize] = on;
                                if on && !was {
                                    self.fire(a);
                                }
                            }
                        }
                    }
                    (0xC0, MidiTrigger::Program) => {
                        self.last_midi = format!("PC {d1}");
                        self.goto(d1 as usize);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Vai para o board seguinte (`dir` = 1) ou anterior (-1) que esteja pronto; fade de ~20 ms.
    fn step(&mut self, dir: isize) {
        let n = self.boards.len() as isize;
        if n == 0 {
            return;
        }
        let mut i = self.cur as isize;
        for _ in 0..n {
            i = (i + dir).rem_euclid(n);
            if self.boards[i as usize].is_some() {
                if i as usize != self.cur {
                    if let Some(b) = self.boards[i as usize].as_mut() {
                        b.reset();
                    }
                    self.prev = Some(self.cur);
                    self.fade_left = fade_blocks();
                    self.cur = i as usize;
                }
                return;
            }
        }
    }

    fn process_block(&mut self, x: &[f32]) {
        let t0 = ticks();
        let Some(b) = self.boards.get_mut(self.cur).and_then(|b| b.as_mut()) else {
            self.o_new.fill(0.0);
            return;
        };
        b.process(x, &mut self.o_new);
        if let (Some(p), true) = (self.prev, self.fade_left > 0) {
            if let Some(ob) = self.boards[p].as_mut() {
                ob.process(x, &mut self.o_old);
                let done = fade_blocks() - self.fade_left;
                for k in 0..blk() {
                    let t = (done * blk() + k) as f32 / (fade_blocks() * blk()) as f32;
                    self.o_new[k] = self.o_old[k] * (1.0 - t) + self.o_new[k] * t;
                }
            }
            self.fade_left -= 1;
            if self.fade_left == 0 {
                self.prev = None;
            }
        }
        let dt = ticks() - t0;
        self.work += dt;
        self.worst = self.worst.max(dt);
        self.blocks += 1;
    }

    fn draw(&mut self) {
        let now = ulib::uptime_ms();
        if self.presets_dirty_ms != 0 && now.saturating_sub(self.presets_dirty_ms) > 1000 {
            self.presets_dirty_ms = 0;
            self.save_presets();
        }
        if now.saturating_sub(self.last_draw_ms) < 500 {
            return;
        }
        self.last_draw_ms = now;
        if self.blocks > 0 {
            let us = |t: f64| t * 1e6 / self.f as f64;
            let budget = blk() as f64 * 1e6 / 48000.0;
            let avg = us(self.work as f64 / self.blocks as f64);
            self.shown = (100.0 * avg / budget, 100.0 * us(self.worst as f64) / budget, self.peak_in, self.peak_out);
            self.work = 0;
            self.worst = 0;
            self.blocks = 0;
            self.peak_in = 0.0;
            self.peak_out = 0.0;
        }
        print!("\x0c");
        println!("rig: \"{}\"  ({})   {}", self.pkg.name, self.dir, if self.mute { "[MUDO]" } else { "" });
        let name = self.boards.get(self.cur).and_then(|b| b.as_ref()).map_or("(nenhum board pronto)", |b| b.name.as_str());
        println!("board {}/{}: {}", self.cur + 1, self.boards.len(), name);
        println!();
        println!("entrada: {}{:>3.0}%   saida: {:>3.0}%", if self.has_input { "" } else { "SEM ENTRADA: sinal de demonstracao " }, 100.0 * self.shown.2, 100.0 * self.shown.3);
        println!("CPU do bloco: media {:.1}%  pior {:.1}%   (bloco de {} = {:.0} us)", self.shown.0, self.shown.1, blk(), blk() as f64 * 1e6 / 48000.0);
        println!("perdas: entrada {}  saida {}   adiantamento da saida: {}", self.lost_in, self.lost_out, if self.lat_us == 0 { "58 ms (normal)".to_string() } else { format!("{:.3} ms{}", (self.lat_us & !ulib::audio::LATE_FLAG) as f32 / 1000.0, if self.lat_us & ulib::audio::LATE_FLAG != 0 { " tardio" } else { "" }) });
        println!();
        for (i, b) in self.boards.iter().enumerate() {
            println!("  {} {:>2}. {}{}", if i == self.cur { ">" } else { " " }, i + 1, self.pkg.boards[i].name, if b.is_none() { "   (PULADO: erro)" } else { "" });
        }
        for p in self.problems.iter().take(4) {
            println!("! {p}");
        }
        println!();
        if !self.midi.is_empty() {
            println!("MIDI: {} mapeamentos   ultimo: {}", self.midi.len(), if self.last_midi.is_empty() { "-" } else { self.last_midi.as_str() });
        }
        println!("1/p anterior   2/n seguinte   3/m mudo   Menu volta");
    }
}

impl App for Rig {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &[]
    }

    fn idle_ms(&self) -> u64 {
        1
    }

    fn on_start(&mut self) {
        ulib::rt(true); // cores 2 e 3 reservados ao audio
        ulib::audio_latency(self.lat_us); // baixa latencia: a thread de audio do kernel roda sem dormir
        // Folga inicial: silencio suficiente para o primeiro bloco nao chegar atrasado.
        self.wr.fill(0);
        for _ in 0..PRIME_BLOCKS {
            ulib::audio_write(&self.wr);
        }
        print!("\x0c");
        println!("rig: pronto, {} boards", self.boards.len());
    }

    fn on_press(&mut self, pos: usize) {
        match pos {
            0 => self.step(-1),
            1 => self.step(1),
            2 => self.mute = !self.mute,
            _ => {}
        }
    }

    fn on_char(&mut self, c: u8) {
        match c {
            b'p' | b'P' => self.step(-1),
            b'n' | b'N' => self.step(1),
            b'm' | b'M' => self.mute = !self.mute,
            _ => {}
        }
    }

    fn on_exit(&mut self) {
        ulib::audio_latency(0);
        ulib::rt(false);
    }

    /// Laco quente: gira (sem dormir) por ~0,5 ms processando o que chegar, e volta ao framework (D6,
    /// teclado, tela). Dormir aqui custaria um tick de 10 ms de latencia.
    fn on_tick(&mut self) -> bool {
        let t0 = ticks();
        let spin = self.f / 2000;
        loop {
            if !self.pump() {
                ulib::yield_now();
            }
            if ticks().wrapping_sub(t0) > spin {
                break;
            }
        }
        self.midi_poll();
        self.draw();
        true
    }
}

impl Rig {
    /// Sem entrada USB: gera o sinal de demonstracao no ritmo de 48 kHz (para testar o rig sem a Quantum).
    fn demo_feed(&mut self) {
        let now = ticks();
        if self.demo_last == 0 {
            self.demo_last = now;
            return;
        }
        let n = (now.wrapping_sub(self.demo_last) * 48_000 / self.f) as usize;
        if n == 0 {
            return;
        }
        self.demo_last = self.demo_last.wrapping_add(n as u64 * self.f / 48_000);
        for _ in 0..n.min(blk() * 4) {
            let v = self.demo[self.demo_pos];
            self.demo_pos = (self.demo_pos + 1) % self.demo.len();
            self.peak_in = self.peak_in.max(v.abs());
            if self.inq.len() < blk() * 64 {
                self.inq.push(v);
            }
        }
    }

    /// Uma passada: le a captura, processa os blocos completos e escreve a saida. `true` se fez algo.
    fn pump(&mut self) -> bool {
        let mut did = false;
        // Entrada: quadros (L, R) -> o canal escolhido do pacote.
        let use_right = self.pkg.input == 2;
        loop {
            match ulib::capture::read(&mut self.rd) {
                Some(n) if n > 0 => {
                    self.has_input = true;
                    for k in 0..n {
                        let v = self.rd[2 * k + use_right as usize] as f32 / 8_388_608.0;
                        self.peak_in = self.peak_in.max(v.abs());
                        if self.inq.len() < blk() * 64 {
                            self.inq.push(v);
                        } else {
                            self.lost_in += 1;
                        }
                    }
                    did = true;
                    if n < 512 {
                        break;
                    }
                }
                Some(_) => break,
                None => {
                    self.has_input = false;
                    self.demo_feed();
                    break;
                }
            }
        }
        // Blocos completos: cadeia -> saida.
        while self.inq.len() >= blk() {
            let mut x: Vec<f32> = self.inq.drain(..blk()).collect();
            self.in_gain.process(&mut x);
            self.process_block(&x);
            self.master.process(&mut self.o_new);
            if self.mute {
                self.o_new.fill(0.0);
            }
            for k in 0..blk() {
                let v = to_i24(self.o_new[k]);
                self.peak_out = self.peak_out.max(self.o_new[k].abs());
                self.wr[2 * k] = v;
                self.wr[2 * k + 1] = v;
            }
            // Sem interface de audio nao ha para onde escrever: so mostra o custo e os medidores.
            if self.has_input && ulib::audio_write(&self.wr) < blk() {
                self.lost_out += 1;
            }
            did = true;
        }
        did
    }
}

// ---- teste de jitter do sistema -----------------------------------------------------------

/// Intervalos acima destes limites (us) sao contados.
const JIT_LIMITS: [u32; 7] = [5, 10, 20, 50, 100, 500, 2000];

/// Gira por `secs` segundos medindo o intervalo entre voltas. `reserved`: com a marca rt (cores 2 e 3 so
/// para rt) ou nos cores comuns. Devolve (contagens por limite, maior intervalo us, voltas).
fn jitter_phase(secs: u64, reserved: bool) -> ([u32; 7], u32, u64) {
    ulib::rt(reserved);
    let f = tick_freq();
    let end = ticks() + secs * f;
    let mut last = ticks();
    let mut counts = [0u32; 7];
    let mut max = 0u32;
    let mut loops = 0u64;
    let mut now = last;
    while now < end {
        now = ticks();
        let gap = (now.wrapping_sub(last) * 1_000_000 / f) as u32;
        last = now;
        loops += 1;
        if gap > JIT_LIMITS[0] {
            for (i, l) in JIT_LIMITS.iter().enumerate() {
                if gap > *l {
                    counts[i] += 1;
                }
            }
            max = max.max(gap);
        }
    }
    ulib::rt(false);
    (counts, max, loops)
}

fn jitter(secs: u64) {
    println!("rig jitter: {secs} s por fase, com 2 processos ocupando a CPU (rig spin) durante o teste");
    println!("  (mede o piso de jitter do escalonador, do tick e das interrupcoes; o ideal e tudo baixo de 50 us)");
    for reserved in [true, false] {
        // carga: dois processos que giram sem parar (em cores comuns quando ha reserva)
        let mut pids = [0u64; 2];
        for p in pids.iter_mut() {
            *p = ulib::spawn("/bin/rig", &format!("spin {}", secs + 1)).unwrap_or(0);
        }
        ulib::sleep(300);
        let (c, max, loops) = jitter_phase(secs, reserved);
        println!("  {} :", if reserved { "COM reserva de core (rt)" } else { "SEM reserva (core comum)   " });
        println!(
            "    voltas {loops}, maior intervalo {max} us; acima de: {}",
            JIT_LIMITS.iter().zip(c.iter()).map(|(l, n)| format!("{l} us={n}")).collect::<Vec<_>>().join("  ")
        );
        for p in pids {
            if p != 0 {
                ulib::wait(p);
            }
        }
    }
    println!("fim.");
}

/// Processo de carga do teste de jitter: gira ate `secs` segundos.
fn spin(secs: u64) {
    let end = ulib::uptime_ms() + secs * 1000;
    let mut v = 0u64;
    while ulib::uptime_ms() < end {
        for _ in 0..1000 {
            v = core::hint::black_box(v + 1);
        }
    }
}

fn main() {
    let mut sim_mode = false;
    let mut dir: Option<String> = None;
    let mut runs = 400usize;
    let mut lat_us = 3000u32;
    let mut jit: Option<u64> = None;
    let mut spin_secs: Option<u64> = None;
    let mut prev = "";
    for t in args().split(' ').filter(|t| !t.is_empty()) {
        if t == "jitter" {
            jit = Some(5);
        } else if prev == "jitter" && t.parse::<u64>().is_ok() {
            jit = t.parse().ok();
        } else if t == "spin" {
            spin_secs = Some(5);
        } else if prev == "spin" && t.parse::<u64>().is_ok() {
            spin_secs = t.parse().ok();
        } else if t == "sim" {
            sim_mode = true;
        } else if let Some(v) = t.strip_prefix("n=") {
            runs = v.parse().unwrap_or(400).clamp(10, 20000);
        } else if let Some(v) = t.strip_prefix("block=") {
            BLK_OVERRIDE.store(v.parse().unwrap_or(0), Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("lat=") {
            // aceita decimais (lat=2.5); sufixo `t` (lat=2.5t) liga o modo TARDIO (fila de silencio, audio escrito por cima)
            let (num, late) = match v.strip_suffix('t') {
                Some(n) => (n, true),
                None => (v, false),
            };
            lat_us = (num.parse::<f32>().unwrap_or(3.0).clamp(0.0, 58.0) * 1000.0) as u32 | if late { ulib::audio::LATE_FLAG } else { 0 };
        } else {
            dir = Some(t.to_string());
        }
        prev = t;
    }
    if let Some(s) = spin_secs {
        spin(s);
        return;
    }
    if let Some(s) = jit {
        jitter(s.clamp(1, 60));
        return;
    }
    let dir = dir.unwrap_or_else(find_package);
    if sim_mode {
        sim(&dir, runs);
        println!("fim.");
        return;
    }
    print!("\x0c");
    println!("rig: montando o pacote de {dir} ...");
    match load_package(&dir) {
        Ok(l) => {
            if l.boards.iter().all(|b| b.is_none()) {
                println!("nenhum board pronto:");
                for p in &l.problems {
                    println!("  {p}");
                }
                ulib::sleep(4000);
                return;
            }
            let mut rig = Rig::new(&dir, l, lat_us);
            rig.load_presets();
            // Descarta o que a captura juntou enquanto o pacote carregava (audio velho; sem isso contava como perda de entrada).
            while let Some(n) = ulib::capture::read(&mut rig.rd) {
                if n == 0 {
                    break;
                }
            }
            app::run(&mut rig);
        }
        Err(e) => {
            println!("ERRO: {e}");
            println!("(o pacote fica em {dir}/rig.txt; veja docs/RIG.md)");
            ulib::sleep(5000);
        }
    }
}
