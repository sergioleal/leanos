//! `rig.txt` v0: o pacote LeanOS do PluginBoard (contrato em `docs/RIG.md`).
//!
//! - [`parse`] le o texto (todos os erros, com numero de linha; um board com erro fica marcado);
//! - [`Package::to_text`] escreve o texto (o PluginBoard usa para gerar o pacote);
//! - [`check`] aplica as regras do modo LeanOS (plugins conhecidos, limites, caminhos, faixas dos
//!   parametros, orcamento de CPU estimado).
//!
//! `no_std` + `alloc`: o mesmo codigo roda no player do LeanOS e no PluginBoard (Windows).

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Versao do formato descrita aqui (`lops-rig 1`).
pub const VERSION: u32 = 1;
pub const MAX_BOARDS: usize = 64;
/// 64 (E-prod, gestora 08:18: 8 cadeias NAM+IR+4 LOPS = 48 estagios num board); era 16. So a validacao usa o limite.
pub const MAX_STAGES: usize = 64;
pub const MAX_NAME: usize = 31;
pub const MAX_MIDI: usize = 64;
/// Orcamento de um bloco de 64 amostras a 48 kHz, em microssegundos.
pub const BLOCK_BUDGET_US: f32 = 1333.0;
/// Meta de custo estimado de uma cadeia: metade do orcamento de um core.
pub const COST_LIMIT_US: f32 = BLOCK_BUDGET_US * 0.5;

// ---------------------------------------------------------------------------------------------
// Modelo
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    pub name: String,
    pub sample_rate: u32,
    /// Tamanho do bloco de audio em amostras (16, 32, 64 ou 128; padrao 64). Blocos menores dao menos latencia.
    pub block: u32,
    /// Canal de entrada da interface (1 a 6).
    pub input: u8,
    pub modules: Vec<Module>,
    pub boards: Vec<Board>,
    /// Mapa de controles MIDI (instrucoes `midi ...`): troca de board, mudo e niveis.
    pub midi: Vec<MidiMap>,
    /// Taxa do PROCESSAMENTO (instrucao `taxa_dsp`, multitaxa: docs/MULTITAXA.md §10).
    pub taxa_dsp: TaxaDsp,
    /// Threads de usuario que processam os RAMOS em paralelo de um board (instrucao `threads 1|2`; fase 3 da linha de base, 2026-12-09).
    /// 1 (padrao) = tudo na thread do rig. 2 = fork-join no MESMO bloco: a 2a thread roda metade dos ramos e a principal espera
    /// (nao e pipeline: nada de bloco a mais). Board em serie (sem `ramo`) ignora: uma serie nao se divide sem pipeline.
    pub threads: u8,
}

/// `taxa_dsp fluxo` | `taxa_dsp 48000 [q0|q1|q2]`: em que taxa os plugins rodam, independente da taxa do transporte USB.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TaxaDsp {
    /// Sem a instrucao (como sempre): os plugins sao criados a 48 kHz e processam as amostras do fluxo como vierem (so correto a 48 kHz).
    #[default]
    Legado,
    /// Os plugins rodam na taxa do FLUXO (48/96/192 kHz); a IR de 48 kHz e reamostrada no carregamento; o NAM de 48 kHz so carrega a 48 kHz.
    Fluxo,
    /// Os plugins rodam a 48 kHz; com o fluxo a 96/192 kHz o host desce/sobe a taxa em volta do board (`nam::multitaxa`, qualidade 0/1/2).
    Baixa { qualidade: u8 },
}

/// O que dispara a acao: um CC, uma nota ou o Program Change (qualquer canal; qualquer aparelho).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiTrigger {
    Cc(u8),
    Note(u8),
    /// Program Change: o numero do programa escolhe o board (programa 0 = board 1).
    Program,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MidiAction {
    /// Board seguinte / anterior (CC: so na subida, valor >= 64; nota: so no note-on).
    Next,
    Prev,
    /// Liga/desliga o mudo.
    Mute,
    /// Vai para o board `n` (1 = o primeiro).
    Board(u16),
    /// So com CC: o valor 0 a 127 vira dB entre `min` e `max` no volume de saida do rig.
    Volume { min_db: f32, max_db: f32 },
    /// So com CC: idem, no ganho de entrada.
    InGain { min_db: f32, max_db: f32 },
    /// So com CC: o valor 0 a 127 vira o parametro `name` entre `min` e `max` da `nth`-esima instancia
    /// (1 = a primeira) do plugin `plugin` no board atual.
    Param { plugin: String, nth: u8, name: String, min: f32, max: f32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct MidiMap {
    pub trigger: MidiTrigger,
    pub action: MidiAction,
    /// Linha no arquivo (0 se nao veio de arquivo).
    pub line: usize,
}

impl Default for Package {
    fn default() -> Self {
        Package { name: String::new(), sample_rate: 48000, block: 64, input: 1, modules: Vec::new(), boards: Vec::new(), midi: Vec::new(), taxa_dsp: TaxaDsp::Legado, threads: 1 }
    }
}

/// `module <id> <caminho>`: de onde vem o modulo `.plg` de um plugin.
#[derive(Clone, Debug, PartialEq)]
pub struct Module {
    pub id: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub name: String,
    /// Linha do `board` no arquivo (0 se o board nao veio de um arquivo).
    pub line: usize,
    pub in_gain: f32,
    pub gate: Option<Gate>,
    pub stages: Vec<Stage>,
    pub volume: f32,
    /// Ramos em PARALELO (`ramo` dentro do board; plano da linha de base, usuario 2026-12-08): indices em `stages` onde comeca
    /// cada ramo depois do primeiro. Vazio = serie (como sempre). Com K ramos, cada um recebe a MESMA entrada (depois do
    /// in_gain/gate do board), roda os seus estagios em serie e as saidas sao SOMADAS e divididas por K (antes do volume).
    /// Mesma thread, mesmo bloco: nao acrescenta latencia.
    pub ramos: Vec<usize>,
}

impl Board {
    pub fn new(name: &str) -> Board {
        Board { name: name.to_string(), line: 0, in_gain: 0.0, gate: None, stages: Vec::new(), volume: 0.0, ramos: Vec::new() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub open_db: f32,
    pub hyst_db: f32,
    pub attack_ms: f32,
    pub hold_ms: f32,
    pub release_ms: f32,
    pub floor_db: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stage {
    Plugin(PluginStage),
    Eq(EqBand),
}

/// `plugin <id> chave=valor ...`: a chave e um asset ou um parametro do descritor do plugin.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginStage {
    pub id: String,
    pub line: usize,
    pub args: Vec<(String, String)>,
}

impl PluginStage {
    pub fn new(id: &str) -> PluginStage {
        PluginStage { id: id.to_string(), line: 0, args: Vec::new() }
    }

    pub fn with(mut self, key: &str, value: &str) -> PluginStage {
        self.args.push((key.to_string(), value.to_string()));
        self
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.args.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EqKind {
    HighPass,
    LowPass,
    LowShelf,
    HighShelf,
    Peak,
}

impl EqKind {
    fn name(self) -> &'static str {
        match self {
            EqKind::HighPass => "hp",
            EqKind::LowPass => "lp",
            EqKind::LowShelf => "lowshelf",
            EqKind::HighShelf => "highshelf",
            EqKind::Peak => "peak",
        }
    }

    fn from_name(s: &str) -> Option<EqKind> {
        Some(match s {
            "hp" => EqKind::HighPass,
            "lp" => EqKind::LowPass,
            "lowshelf" => EqKind::LowShelf,
            "highshelf" => EqKind::HighShelf,
            "peak" => EqKind::Peak,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqBand {
    pub kind: EqKind,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
}

// ---------------------------------------------------------------------------------------------
// Erros e verificacao
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// Linha (1 = primeira); 0 = o arquivo todo.
    pub line: usize,
    pub msg: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    /// Indice do board (`None` = o pacote).
    pub board: Option<usize>,
    pub line: usize,
    pub msg: String,
}

/// Um plugin que o modo LeanOS conhece (espelha o descritor LOPS; um teste confere).
pub struct KnownPlugin {
    pub id: &'static str,
    /// Nomes dos assets (chave que recebe um caminho de arquivo) e a extensao esperada.
    pub assets: &'static [(&'static str, &'static str)],
    /// Parametros: (nome, minimo, maximo, padrao).
    pub params: &'static [(&'static str, f32, f32, f32)],
    /// Custo estimado por bloco de 64 amostras no Pi 500 (microssegundos), a 2,4 GHz (medido com o `rig sim`).
    pub cost_us: f32,
}

/// Os plugins LOPS que existem hoje (o PluginBoard em modo LeanOS so oferece estes).
pub const KNOWN: &[KnownPlugin] = &[
    KnownPlugin { id: "com.leanos.nam", assets: &[("model", "nbn")], params: &[("size", 0.0, 1.0, 1.0)], cost_us: 68.0 },
    KnownPlugin { id: "com.leanos.ir", assets: &[("ir", "nbi")], params: &[("mode", 0.0, 1.0, 0.0), ("level", -60.0, 24.0, 0.0), ("fase", 0.0, 64.0, 0.0)], cost_us: 10.0 },
    // gate e eq: o mesmo codigo dos estagios internos do rig, agora como modulos .plg (plugins/gate, plugins/eq).
    // gate, eq, octave e delay: cost_us = PIOR bloco medido no Pi (#0201, N=6000, bloco 64, 48 kHz; docs/medicao-pi): gate 0,8 us, 1 eq 0,8 us, delay 6,5 us, octave 648 us (media 11-21 us, p99 646,7 us: a busca do SOLA vem em rajadas). Pior e nao media porque o limite do board e de prazo (soma na cadeia).
    KnownPlugin { id: "com.leanos.gate", assets: &[], params: &[("open", -90.0, 0.0, -60.0), ("hyst", 0.0, 24.0, 6.0), ("attack", 0.1, 50.0, 1.0), ("hold", 0.0, 500.0, 50.0), ("release", 1.0, 1000.0, 100.0), ("floor", -90.0, 0.0, -80.0)], cost_us: 0.8 },
    // gain: o LOPS de ganho (plugins/gain) como componente da cadeia (E-prod, gestora 08:08); cost_us provisorio (um produto por amostra) ate medir.
    KnownPlugin { id: "com.leanos.gain", assets: &[], params: &[("gain", -60.0, 24.0, 0.0)], cost_us: 0.8 },
    KnownPlugin { id: "com.leanos.eq", assets: &[], params: &[("kind", 0.0, 4.0, 4.0), ("freq", 10.0, 20000.0, 1000.0), ("gain", -24.0, 24.0, 0.0), ("q", 0.1, 20.0, 0.707)], cost_us: 0.8 },
    // octave: octaver mono (porte do Octave do PluginBoard); cost_us provisorio ate medir no Pi.
    KnownPlugin { id: "com.leanos.octave", assets: &[], params: &[("shift", -36.0, 36.0, -12.0), ("dry", -60.0, 12.0, 0.0), ("wet", -60.0, 12.0, 0.0)], cost_us: 648.0 },
    // delay: dobra humanizada mono sem spread (porte do Delay do PluginBoard); cost_us provisorio ate medir no Pi.
    KnownPlugin { id: "com.leanos.delay", assets: &[], params: &[("min", 0.0, 100.0, 12.0), ("max", 0.0, 100.0, 25.0), ("level", -60.0, 12.0, 0.0), ("detune", 0.0, 50.0, 6.0), ("dynamics", 0.0, 12.0, 1.5), ("tone", 0.0, 1.0, 0.6)], cost_us: 6.5 },
    // tuner: porte mono do PluginBoard (lops-plugins/tuner); cost_us = pior bloco medido no Pi (#0202, N 6000, 48 kHz, bloco 64, com on=1).
    KnownPlugin { id: "com.leanos.tuner", assets: &[], params: &[("on", 0.0, 1.0, 0.0), ("a4", 400.0, 480.0, 440.0), ("freq", 0.0, 2000.0, 0.0), ("note", -1.0, 127.0, -1.0), ("cents", -50.0, 50.0, 0.0), ("level", 0.0, 1.0, 0.0)], cost_us: 64.2 },
    // resamp: PROTOTIPO do estudo MULTITAXA (lops-plugins/resamp): reamostra para 48 kHz por dentro; cost_us MEDIDO no Pi (#0203, bloco 64): media 8,0 us (pior config: 96k q1; 192k q1 7,7; q0 ~3,0).
    KnownPlugin { id: "com.leanos.resamp", assets: &[], params: &[("bypass", 0.0, 1.0, 0.0), ("ratio", 2.0, 4.0, 4.0), ("quality", 0.0, 2.0, 1.0), ("gain", -24.0, 24.0, 0.0)], cost_us: 8.0 },
    // metronome: porte mono do PluginBoard (lops-plugins/metronome); cost_us = pior bloco medido no Pi (#0202, N 6000, 48 kHz, bloco 64, com on=1).
    KnownPlugin { id: "com.leanos.metronome", assets: &[], params: &[("on", 0.0, 1.0, 0.0), ("bpm", 20.0, 300.0, 120.0), ("beats", 1.0, 32.0, 4.0), ("unit", 1.0, 32.0, 4.0), ("groups", 0.0, 16777215.0, 0.0), ("accent", 0.0, 1.0, 1.0), ("volume", -60.0, 6.0, -6.0), ("restart", 0.0, 16777215.0, 0.0)], cost_us: 1.0 },
    // meter: porte mono do PluginBoard (lops-plugins/meter); cost_us = pior bloco medido no Pi (#0202, N 6000, 48 kHz, bloco 64).
    KnownPlugin { id: "com.leanos.meter", assets: &[], params: &[("release", 10.0, 5000.0, 300.0), ("peak", -90.0, 12.0, -90.0), ("rms", -90.0, 12.0, -90.0)], cost_us: 1.1 },
    // mute: porte mono do PluginBoard (lops-plugins/mute); cost_us = pior bloco medido no Pi (#0202, N 6000, 48 kHz, bloco 64).
    KnownPlugin { id: "com.leanos.mute", assets: &[], params: &[("mute", 0.0, 1.0, 0.0)], cost_us: 0.6 },
];

pub fn known(id: &str) -> Option<&'static KnownPlugin> {
    KNOWN.iter().find(|k| k.id == id)
}

/// Custo por amostra em relacao ao bloco 64. Medido no Pi (`rig sim block=32`): blocos menores saem MAIS
/// BARATOS por amostra (historico e espectros cabem melhor no cache e a caixa usa a convolucao nao uniforme):
/// boards de 92/80/36 us por 64 amostras ficaram em ~80/59/23. O bloco 16 ainda nao foi medido (valor conservador).
pub fn block_overhead(block: u32) -> f32 {
    match block {
        0..=16 => 0.9,
        17..=32 => 0.85,
        _ => 1.0,
    }
}

/// Custo estimado de um board com o bloco do pacote, em microssegundos por 64 amostras (o equivalente,
/// para comparar com o mesmo limite qualquer que seja o bloco).
pub fn board_cost_us_at(b: &Board, block: u32) -> f32 {
    board_cost_us(b) * block_overhead(block)
}

/// Custo estimado de um board (microssegundos por bloco de 64 amostras).
pub fn board_cost_us(b: &Board) -> f32 {
    let mut us = 2.0; // ganhos
    if b.gate.is_some() {
        us += 1.0;
    }
    for s in &b.stages {
        us += match s {
            Stage::Eq(_) => 1.0,
            Stage::Plugin(p) => match known(&p.id) {
                // IR em modo sala (mode=1): convolucao nao uniforme de 2 s, custo proprio.
                Some(k) if p.id == "com.leanos.ir" && p.get("mode") == Some("1") => k.cost_us * 0.9,
                // NAM Lite (size < 0,5): o submodelo pequeno custa cerca de um terco do Full (medido no Pi).
                Some(_) if p.id == "com.leanos.nam" && p.get("size").and_then(|v| v.parse::<f32>().ok()).is_some_and(|v| v < 0.5) => 24.0,
                Some(k) => k.cost_us,
                None => 0.0,
            },
        };
    }
    us
}

// ---------------------------------------------------------------------------------------------
// Leitura
// ---------------------------------------------------------------------------------------------

/// Divide a linha em campos (espacos separam, `"..."` agrupa, `#` fora de aspas comeca comentario).
fn tokens(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut in_q, mut has) = (false, false);
    for c in line.chars() {
        if in_q {
            if c == '"' {
                in_q = false;
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_q = true;
            has = true;
        } else if c == '#' {
            break;
        } else if c.is_whitespace() {
            if has || !cur.is_empty() {
                out.push(core::mem::take(&mut cur));
                has = false;
            }
        } else {
            cur.push(c);
        }
    }
    if in_q {
        return Err("aspas sem fechar".to_string());
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    Ok(out)
}

fn num(t: &str, what: &str) -> Result<f32, String> {
    let v: f32 = t.parse().map_err(|_| format!("{what}: \"{t}\" nao e um numero"))?;
    if v.is_finite() { Ok(v) } else { Err(format!("{what}: valor nao finito")) }
}

fn nums(args: &[String], n: usize, what: &str) -> Result<Vec<f32>, String> {
    if args.len() != n {
        return Err(format!("{what} espera {n} valores, vieram {}", args.len()));
    }
    args.iter().map(|a| num(a, what)).collect()
}

/// Resultado de [`parse`]: o pacote com os boards que leram sem erro e a lista de erros. Um erro dentro de
/// um board descarta so aquele board (o player toca os outros); um erro fora de board ou no cabecalho
/// (versao) invalida o pacote (`package` = `None`).
#[derive(Debug)]
pub struct Parsed {
    pub package: Option<Package>,
    pub errors: Vec<ParseError>,
}

impl Parsed {
    /// Modo estrito (PluginBoard): so o pacote, e so se nao houve nenhum erro.
    pub fn strict(self) -> Result<Package, Vec<ParseError>> {
        match (self.package, self.errors.is_empty()) {
            (Some(p), true) => Ok(p),
            (_, _) => Err(self.errors),
        }
    }
}

/// Le o texto (todos os erros, com numero de linha).
pub fn parse(text: &str) -> Parsed {
    let mut errors: Vec<ParseError> = Vec::new();
    let mut pkg = Package::default();
    let mut seen_header = false;
    let mut cur: Option<(Board, bool)> = None; // (board, tem erro)
    let err = |errors: &mut Vec<ParseError>, line: usize, msg: String| errors.push(ParseError { line, msg });

    for (n, raw) in text.lines().enumerate() {
        let line = n + 1;
        let raw = if line == 1 { raw.strip_prefix('\u{feff}').unwrap_or(raw) } else { raw };
        let t = match tokens(raw) {
            Ok(t) => t,
            Err(m) => {
                err(&mut errors, line, m);
                continue;
            }
        };
        let Some(cmd) = t.first().map(|s| s.as_str()) else { continue };
        let args = &t[1..];

        if !seen_header {
            // "losp-rig" = nome antigo (LOSP), aceito por compatibilidade com pacotes ja gerados
            if (cmd == "lops-rig" || cmd == "losp-rig") && args.len() == 1 && args[0].parse::<u32>() == Ok(VERSION) {
                seen_header = true;
            } else if cmd == "lops-rig" || cmd == "losp-rig" {
                err(&mut errors, line, format!("versao do pacote nao suportada: \"{}\" (este leitor entende lops-rig {VERSION})", args.first().map_or("", |s| s.as_str())));
                return Parsed { package: None, errors };
            } else {
                err(&mut errors, line, "o arquivo precisa comecar com \"lops-rig 1\"".to_string());
                return Parsed { package: None, errors };
            }
            continue;
        }

        let r: Result<(), String> = (|| {
            match (cmd, cur.as_mut()) {
                ("board", None) => {
                    if args.len() != 1 {
                        return Err("board espera um nome entre aspas".to_string());
                    }
                    let mut b = Board::new(&args[0]);
                    b.line = line;
                    cur = Some((b, false));
                }
                ("board", Some(_)) => return Err("board dentro de board (falta o \"end\")".to_string()),
                ("end", Some(_)) => {
                    let (b, bad) = cur.take().unwrap();
                    if !bad {
                        pkg.boards.push(b);
                    }
                }
                ("end", None) => return Err("\"end\" sem board".to_string()),
                ("in_gain", Some((b, _))) => b.in_gain = nums(args, 1, "in_gain")?[0],
                ("volume", Some((b, _))) => b.volume = nums(args, 1, "volume")?[0],
                ("gate", Some((b, _))) => {
                    let v = nums(args, 6, "gate")?;
                    b.gate = Some(Gate { open_db: v[0], hyst_db: v[1], attack_ms: v[2], hold_ms: v[3], release_ms: v[4], floor_db: v[5] });
                }
                ("eq", Some((b, _))) => {
                    if args.len() != 4 {
                        return Err(format!("eq espera tipo freq ganho q, vieram {} campos", args.len()));
                    }
                    let kind = EqKind::from_name(&args[0]).ok_or_else(|| format!("tipo de eq desconhecido: \"{}\" (hp lp lowshelf highshelf peak)", args[0]))?;
                    let v = nums(&args[1..], 3, "eq")?;
                    b.stages.push(Stage::Eq(EqBand { kind, freq: v[0], gain_db: v[1], q: v[2] }));
                }
                ("ramo", Some((b, _))) => {
                    // `ramo`: o que vem a seguir e um novo ramo em paralelo (o primeiro ramo comeca no inicio do board)
                    if !args.is_empty() {
                        return Err("ramo nao tem argumentos".to_string());
                    }
                    if b.stages.is_empty() {
                        return Err("ramo antes de qualquer estagio (o primeiro ramo comeca sozinho no inicio do board)".to_string());
                    }
                    b.ramos.push(b.stages.len());
                }
                ("plugin", Some((b, _))) => {
                    let id = args.first().ok_or("plugin espera o id")?;
                    let mut p = PluginStage { id: id.clone(), line, args: Vec::new() };
                    for a in &args[1..] {
                        let (k, v) = a.split_once('=').ok_or_else(|| format!("argumento \"{a}\" sem \"=\" (chave=valor)"))?;
                        if k.is_empty() {
                            return Err(format!("argumento \"{a}\" sem chave"));
                        }
                        if p.get(k).is_some() {
                            return Err(format!("chave \"{k}\" repetida"));
                        }
                        p.args.push((k.to_string(), v.to_string()));
                    }
                    b.stages.push(Stage::Plugin(p));
                }
                ("name", None) => pkg.name = args.first().cloned().ok_or("name espera um texto")?,
                ("sample_rate", None) => {
                    pkg.sample_rate = args.first().and_then(|a| a.parse().ok()).ok_or("sample_rate espera um inteiro")?;
                }
                ("midi", None) => {
                    pkg.midi.push(parse_midi(args, line)?);
                }
                ("taxa_dsp", None) => {
                    pkg.taxa_dsp = match (args.first().map(|a| a.as_str()), args.get(1).map(|a| a.as_str())) {
                        (Some("fluxo"), None) => TaxaDsp::Fluxo,
                        (Some("48000"), q) => TaxaDsp::Baixa {
                            qualidade: match q {
                                None | Some("q2") => 2,
                                Some("q1") => 1,
                                Some("q0") => 0,
                                Some(x) => return Err(format!("taxa_dsp 48000: qualidade \"{x}\" (use q0, q1 ou q2)")),
                            },
                        },
                        _ => return Err(String::from("taxa_dsp espera `fluxo` ou `48000 [q0|q1|q2]`")),
                    };
                }
                ("threads", None) => {
                    pkg.threads = match args.first().map(|a| a.as_str()) {
                        Some("1") => 1,
                        Some("2") => 2,
                        _ => return Err(String::from("threads espera 1 ou 2")),
                    };
                }
                ("block", None) => {
                    pkg.block = args.first().and_then(|a| a.parse().ok()).ok_or("block espera um inteiro (16, 32, 64 ou 128)")?;
                }
                ("input", None) => {
                    pkg.input = args.first().and_then(|a| a.parse().ok()).ok_or("input espera um inteiro (1 a 6)")?;
                }
                ("module", None) => {
                    if args.len() != 2 {
                        return Err("module espera <id> <caminho>".to_string());
                    }
                    pkg.modules.push(Module { id: args[0].clone(), path: args[1].clone() });
                }
                ("name" | "sample_rate" | "block" | "input" | "module" | "midi" | "taxa_dsp" | "threads", Some(_)) => return Err(format!("\"{cmd}\" nao vale dentro de um board")),
                ("in_gain" | "volume" | "gate" | "eq" | "plugin" | "ramo", None) => return Err(format!("\"{cmd}\" so vale dentro de um board")),
                _ => return Err(format!("instrucao desconhecida: \"{cmd}\"")),
            }
            Ok(())
        })();
        if let Err(m) = r {
            err(&mut errors, line, m);
            if let Some((_, bad)) = cur.as_mut() {
                *bad = true;
            }
        }
    }
    if let Some((b, _)) = cur {
        err(&mut errors, b.line, format!("board \"{}\" sem o \"end\"", b.name));
    }
    if !seen_header {
        err(&mut errors, 0, "arquivo vazio: faltou \"lops-rig 1\"".to_string());
        return Parsed { package: None, errors };
    }
    Parsed { package: Some(pkg), errors }
}

/// `midi cc <n> <acao>`, `midi note <n> <acao>` ou `midi pc board`.
fn parse_midi(args: &[String], line: usize) -> Result<MidiMap, String> {
    let kind = args.first().map(|s| s.as_str()).ok_or("midi espera cc, note ou pc")?;
    let int = |t: Option<&String>, what: &str| -> Result<u16, String> {
        t.and_then(|s| s.parse::<u16>().ok()).ok_or_else(|| format!("midi: {what} espera um inteiro"))
    };
    if kind == "pc" {
        if args.len() != 2 || args[1] != "board" {
            return Err("midi pc espera exatamente: midi pc board".to_string());
        }
        return Ok(MidiMap { trigger: MidiTrigger::Program, action: MidiAction::Board(0), line });
    }
    let num = int(args.get(1), "o numero")?;
    if num > 127 {
        return Err(format!("midi: numero {num} fora de 0 a 127"));
    }
    let trigger = match kind {
        "cc" => MidiTrigger::Cc(num as u8),
        "note" => MidiTrigger::Note(num as u8),
        _ => return Err(format!("midi: \"{kind}\" desconhecido (cc, note ou pc)")),
    };
    let act = args.get(2).map(|s| s.as_str()).ok_or("midi: falta a acao (next prev mute board volume in_gain)")?;
    let rest = &args[3..];
    let action = match (act, rest.len()) {
        ("next", 0) => MidiAction::Next,
        ("prev", 0) => MidiAction::Prev,
        ("mute", 0) => MidiAction::Mute,
        ("board", 1) => MidiAction::Board(int(rest.first(), "board")?),
        ("param", 4) => {
            let (id, nth) = match rest[0].split_once(':') {
                Some((id, n)) => (id, n.parse::<u8>().ok().filter(|n| *n >= 1).ok_or("midi: o numero depois de \":\" e a instancia (1, 2, ...)")?),
                None => (rest[0].as_str(), 1),
            };
            MidiAction::Param { plugin: String::from(id), nth, name: rest[1].clone(), min: num_arg(&rest[2])?, max: num_arg(&rest[3])? }
        }
        ("volume", 2) | ("in_gain", 2) => {
            let (lo, hi) = (num_arg(&rest[0])?, num_arg(&rest[1])?);
            if act == "volume" { MidiAction::Volume { min_db: lo, max_db: hi } } else { MidiAction::InGain { min_db: lo, max_db: hi } }
        }
        (a, n) => return Err(format!("midi: acao \"{a}\" com {n} argumento(s) invalida")),
    };
    Ok(MidiMap { trigger, action, line })
}

fn num_arg(t: &str) -> Result<f32, String> {
    num(t, "midi")
}

// ---------------------------------------------------------------------------------------------
// Escrita
// ---------------------------------------------------------------------------------------------

fn q(s: &str) -> String {
    if s.is_empty() || s.chars().any(|c| c.is_whitespace() || c == '"' || c == '#') {
        format!("\"{}\"", s.replace('"', "'"))
    } else {
        s.to_string()
    }
}

impl Package {
    /// O texto do `rig.txt` (deterministico; `parse` do resultado devolve um pacote igual).
    pub fn to_text(&self) -> String {
        let mut s = String::from("lops-rig 1\n");
        s.push_str(&format!("name {}\n", q(&self.name)));
        s.push_str(&format!("sample_rate {}\n", self.sample_rate));
        if self.block != 64 {
            s.push_str(&format!("block {}\n", self.block));
        }
        s.push_str(&format!("input {}\n", self.input));
        match self.taxa_dsp {
            TaxaDsp::Legado => {}
            TaxaDsp::Fluxo => s.push_str("taxa_dsp fluxo\n"),
            TaxaDsp::Baixa { qualidade } => s.push_str(&format!("taxa_dsp 48000 q{qualidade}\n")),
        }
        if self.threads != 1 {
            s.push_str(&format!("threads {}\n", self.threads));
        }
        for m in &self.modules {
            s.push_str(&format!("module {} {}\n", q(&m.id), q(&m.path)));
        }
        for m in &self.midi {
            let trig = match m.trigger {
                MidiTrigger::Cc(n) => format!("cc {n}"),
                MidiTrigger::Note(n) => format!("note {n}"),
                MidiTrigger::Program => String::from("pc"),
            };
            let act = match &m.action {
                MidiAction::Next => String::from("next"),
                MidiAction::Prev => String::from("prev"),
                MidiAction::Mute => String::from("mute"),
                MidiAction::Board(0) => String::from("board"),
                MidiAction::Board(n) => format!("board {n}"),
                MidiAction::Volume { min_db, max_db } => format!("volume {min_db} {max_db}"),
                MidiAction::InGain { min_db, max_db } => format!("in_gain {min_db} {max_db}"),
                MidiAction::Param { plugin, nth, name, min, max } => {
                    if *nth == 1 { format!("param {plugin} {name} {min} {max}") } else { format!("param {plugin}:{nth} {name} {min} {max}") }
                }
            };
            s.push_str(&format!("midi {trig} {act}\n"));
        }
        for b in &self.boards {
            s.push_str(&format!("\nboard {}\n", q(&b.name)));
            if b.in_gain != 0.0 {
                s.push_str(&format!("  in_gain {}\n", b.in_gain));
            }
            if let Some(g) = &b.gate {
                s.push_str(&format!("  gate {} {} {} {} {} {}\n", g.open_db, g.hyst_db, g.attack_ms, g.hold_ms, g.release_ms, g.floor_db));
            }
            for (i, st) in b.stages.iter().enumerate() {
                if b.ramos.contains(&i) {
                    s.push_str("  ramo\n");
                }
                match st {
                    Stage::Eq(e) => s.push_str(&format!("  eq {} {} {} {}\n", e.kind.name(), e.freq, e.gain_db, e.q)),
                    Stage::Plugin(p) => {
                        s.push_str(&format!("  plugin {}", q(&p.id)));
                        for (k, v) in &p.args {
                            s.push_str(&format!(" {}={}", k, q(v)));
                        }
                        s.push('\n');
                    }
                }
            }
            if b.volume != 0.0 {
                s.push_str(&format!("  volume {}\n", b.volume));
            }
            s.push_str("end\n");
        }
        s
    }
}

// ---------------------------------------------------------------------------------------------
// Verificador (regras do modo LeanOS, docs/RIG.md §4)
// ---------------------------------------------------------------------------------------------

/// Caminho valido do pacote: relativo, com `/`, sem `..`, sem barra no inicio, em minusculas.
pub fn path_ok(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.contains(':')
        && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
        && !p.chars().any(|c| c.is_uppercase() || c.is_control())
}

fn ext(p: &str) -> &str {
    p.rsplit_once('.').map_or("", |(_, e)| e)
}

/// Aplica as regras do modo LeanOS. Erros impedem de gerar/tocar o pacote; avisos so informam.
pub fn check(pkg: &Package) -> Vec<Issue> {
    let mut out: Vec<Issue> = Vec::new();
    let mut push = |sev: Severity, board: Option<usize>, line: usize, msg: String| out.push(Issue { severity: sev, board, line, msg });
    use Severity::{Error, Warning};

    if pkg.sample_rate != 48000 {
        push(Error, None, 0, format!("taxa {} Hz: o LeanOS toca so a 48000 Hz", pkg.sample_rate));
    }
    if !matches!(pkg.block, 16 | 32 | 64 | 128) {
        push(Error, None, 0, format!("block {}: use 16, 32, 64 ou 128", pkg.block));
    }
    if !(1..=6).contains(&pkg.input) {
        push(Error, None, 0, format!("canal de entrada {}: use de 1 a 6", pkg.input));
    }
    if pkg.name.chars().count() > MAX_NAME {
        push(Error, None, 0, format!("nome do pacote passa de {MAX_NAME} caracteres"));
    }
    if pkg.boards.is_empty() {
        push(Error, None, 0, "o pacote nao tem nenhum board".to_string());
    }
    if pkg.boards.len() > MAX_BOARDS {
        push(Error, None, 0, format!("{} boards: o maximo e {MAX_BOARDS}", pkg.boards.len()));
    }
    for m in &pkg.modules {
        if known(&m.id).is_none() {
            push(Error, None, 0, format!("modulo \"{}\": plugin desconhecido no modo LeanOS", m.id));
        }
        // relativo ao pacote, ou exatamente /plugins/<nome>.plg (modulo alternativo do cartao, ex.: sessao plugins_custo_alt)
        let ok = path_ok(&m.path) || m.path.strip_prefix("/plugins/").is_some_and(|r| path_ok(r) && !r.contains('/'));
        if !ok || ext(&m.path) != "plg" {
            push(Error, None, 0, format!("modulo \"{}\": caminho \"{}\" invalido (relativo, minusculas, .plg; ou /plugins/<nome>.plg)", m.id, m.path));
        }
    }

    if pkg.midi.len() > MAX_MIDI {
        push(Error, None, 0, format!("{} mapeamentos MIDI: o maximo e {MAX_MIDI}", pkg.midi.len()));
    }
    for (i, m) in pkg.midi.iter().enumerate() {
        if pkg.midi[..i].iter().any(|o| o.trigger == m.trigger) {
            push(Error, None, m.line, format!("midi: {:?} mapeado duas vezes", m.trigger));
        }
        match (m.trigger, &m.action) {
            (MidiTrigger::Program, _) => {}
            (_, MidiAction::Board(n)) if *n == 0 || *n as usize > pkg.boards.len() => {
                push(Error, None, m.line, format!("midi: board {n} nao existe (o pacote tem {})", pkg.boards.len()));
            }
            (MidiTrigger::Note(_), MidiAction::Volume { .. } | MidiAction::InGain { .. } | MidiAction::Param { .. }) => {
                push(Error, None, m.line, "midi: volume, in_gain e param so valem com CC".to_string());
            }
            (_, MidiAction::Param { plugin, nth, name, min, max }) => {
                match known(plugin).and_then(|k| k.params.iter().find(|p| p.0 == name.as_str())) {
                    None => push(Error, None, m.line, format!("midi: {plugin} nao tem o parametro \"{name}\" (ou o plugin e desconhecido)")),
                    Some(&(_, lo, hi, _)) => {
                        if !(min < max && *min >= lo && *max <= hi) {
                            push(Error, None, m.line, format!("midi: faixa {min} a {max} de {name} fora do intervalo do plugin ({lo} a {hi})"));
                        }
                    }
                }
                let uses = pkg.boards.iter().any(|b| b.stages.iter().filter(|s| matches!(s, Stage::Plugin(p) if &p.id == plugin)).count() >= *nth as usize);
                if !uses {
                    push(Warning, None, m.line, format!("midi: nenhum board tem a instancia {nth} de {plugin}: o controle nao faz nada"));
                }
            }
            (_, MidiAction::Volume { min_db, max_db } | MidiAction::InGain { min_db, max_db }) => {
                if !(min_db < max_db && *min_db >= -60.0 && *max_db <= 24.0) {
                    push(Error, None, m.line, format!("midi: faixa {min_db} a {max_db} dB invalida (min < max, de -60 a 24)"));
                }
            }
            _ => {}
        }
    }
    for (bi, b) in pkg.boards.iter().enumerate() {
        let bi = Some(bi);
        if b.name.is_empty() || b.name.chars().count() > MAX_NAME {
            push(Error, bi, b.line, format!("nome do board \"{}\": de 1 a {MAX_NAME} caracteres", b.name));
        }
        if b.stages.is_empty() {
            push(Error, bi, b.line, format!("board \"{}\" sem nenhum estagio", b.name));
        }
        if b.stages.len() > MAX_STAGES {
            push(Error, bi, b.line, format!("board \"{}\": {} estagios (maximo {MAX_STAGES})", b.name, b.stages.len()));
        }
        // ramos: inicios crescentes, nenhum ramo vazio (o ultimo vai ate o fim do board)
        if !b.ramos.is_empty() && (b.ramos.windows(2).any(|w| w[1] <= w[0]) || b.ramos[0] == 0 || *b.ramos.last().unwrap() >= b.stages.len()) {
            push(Error, bi, b.line, format!("board \"{}\": ramo vazio (cada ramo precisa de ao menos um estagio)", b.name));
        }
        for st in &b.stages {
            match st {
                Stage::Eq(e) => {
                    if !(10.0..=20000.0).contains(&e.freq) || !(0.1..=20.0).contains(&e.q) || !(-24.0..=24.0).contains(&e.gain_db) {
                        push(Error, bi, b.line, format!("eq {}: freq {} (10 a 20000), ganho {} (-24 a 24), Q {} (0,1 a 20)", e.kind.name(), e.freq, e.gain_db, e.q));
                    }
                }
                Stage::Plugin(p) => {
                    let Some(k) = known(&p.id) else {
                        push(Error, bi, p.line, format!("plugin \"{}\" desconhecido no modo LeanOS (so LOPS: com.leanos.nam, com.leanos.ir)", p.id));
                        continue;
                    };
                    for (key, val) in &p.args {
                        if let Some((_, want)) = k.assets.iter().find(|(n, _)| n == key) {
                            if !path_ok(val) || ext(val) != *want {
                                push(Error, bi, p.line, format!("{}: {key}=\"{val}\" invalido (caminho relativo do pacote, minusculas, .{want})", p.id));
                            }
                        } else if let Some(&(_, lo, hi, _)) = k.params.iter().find(|(n, _, _, _)| n == key) {
                            match val.parse::<f32>() {
                                Ok(v) if v.is_finite() && v >= lo && v <= hi => {}
                                Ok(v) => push(Error, bi, p.line, format!("{}: {key}={v} fora de {lo} a {hi}", p.id)),
                                Err(_) => push(Error, bi, p.line, format!("{}: {key}=\"{val}\" nao e um numero", p.id)),
                            }
                        } else {
                            push(Error, bi, p.line, format!("{}: chave desconhecida \"{key}\"", p.id));
                        }
                    }
                    for (asset, _) in k.assets {
                        if p.get(asset).is_none() {
                            push(Error, bi, p.line, format!("{}: falta {asset}=<arquivo>", p.id));
                        }
                    }
                    if p.id == "com.leanos.ir" {
                        if let Some(m) = p.get("mode") {
                            if m != "0" && m != "1" {
                                push(Error, bi, p.line, format!("{}: mode deve ser 0 (caixa) ou 1 (sala)", p.id));
                            }
                        }
                    }
                }
            }
        }
        let cost = board_cost_us_at(b, pkg.block);
        if cost > COST_LIMIT_US {
            push(Error, bi, b.line, format!("board \"{}\": custo estimado {cost:.0} us por bloco passa do limite de {COST_LIMIT_US:.0} us (metade do orcamento)", b.name));
        } else if cost > COST_LIMIT_US * 0.7 {
            push(Warning, bi, b.line, format!("board \"{}\": custo estimado {cost:.0} us, perto do limite de {COST_LIMIT_US:.0} us", b.name));
        }
        if b.in_gain.abs() > 60.0 || b.volume.abs() > 60.0 {
            push(Error, bi, b.line, "in_gain/volume fora de -60 a 60 dB".to_string());
        }
    }
    out
}

/// Atalho: o pacote tem algum erro (nao so avisos)?
pub fn has_errors(issues: &[Issue]) -> bool {
    issues.iter().any(|i| i.severity == Severity::Error)
}

/// Latencia declarada somada de uma cadeia de plugins (ABI v2 `get_latency` de cada instancia; v1: o campo do descritor). Cada estagio informa
/// `(amostras, taxa em Hz)` (o `resamp` fala em amostras da taxa alta, os outros na taxa do board); os estagios internos do rig (eq, gate) nao
/// tem latencia e entram como (0, taxa). Devolve (amostras na taxa do board, arredondadas para cima; microssegundos).
pub fn chain_latency(stages: &[(u32, f32)], board_rate_hz: f32) -> (u32, f32) {
    let us: f32 = stages.iter().map(|&(n, hz)| if hz > 0.0 { n as f32 * 1.0e6 / hz } else { 0.0 }).sum();
    let x = us * board_rate_hz / 1.0e6 - 1.0e-3;
    let mut samples = if x > 0.0 { x as u32 } else { 0 };
    if (samples as f32) < x {
        samples += 1;
    }
    (samples, us)
}
