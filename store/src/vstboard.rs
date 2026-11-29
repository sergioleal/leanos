//! Importador da pasta de dados (ou de um show exportado e descompactado) do VSTBoard:
//! gera SÓ o que o LeanOS usa, em formato compacto (veja `show`).
//!
//! Lê (somente leitura, nunca altera o vstboard):
//! * `boards/*.board.toml`  -> `boards/<nome>` (formato `LBRD`)
//! * `[setlist]` do `config.toml`, ou o arquivo dado em `setlist` -> `setlist` (formato `LSET`)
//! * MIDI e backing da setlist  -> `media/<arquivo>` (copiados como estão)
//! * SoundFonts dos blocos Sinte GM -> `soundfonts/<arquivo>`
//! * com `guarda_estado`: o `state` de cada plugin -> `state/<board>/n<id>` (VSTB, opaco)
//!
//! Fica de fora: skins, mapas MIDI (o LeanOS tem os seus: D6/EC4), catálogo de presets
//! (`presets/`), capas, desktops, gravações, e tudo que é só da UI do host.

use crate::pkg::{build::Builder, kind};
use crate::show::{Board, ItemSetlist, Ligacao, No, Ponta, Setlist, Tipo};
use std::path::{Path, PathBuf};
use toml::Value;

#[derive(Default, Debug)]
pub struct Opcoes {
    /// Setlist `.setlist.toml` (caminhos relativos à pasta dele). Sem isto, usa a do `config.toml`.
    pub setlist: Option<PathBuf>,
    /// Guarda também o estado VST3 de cada plugin (normalmente inútil no LeanOS).
    pub guarda_estado: bool,
}

#[derive(Default, Debug)]
pub struct Relatorio {
    pub boards: usize,
    pub musicas: usize,
    pub midia: usize,
    pub soundfonts: usize,
    pub avisos: Vec<String>,
}

fn f(v: &Value, k: &str, pad: f32) -> f32 {
    v.get(k).and_then(|x| x.as_float().or_else(|| x.as_integer().map(|i| i as f64))).map(|x| x as f32).unwrap_or(pad)
}
fn i(v: &Value, k: &str, pad: i64) -> i64 {
    v.get(k).and_then(|x| x.as_integer()).unwrap_or(pad)
}
fn b(v: &Value, k: &str, pad: bool) -> bool {
    v.get(k).and_then(|x| x.as_bool()).unwrap_or(pad)
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("")
}

fn hex16(h: &str) -> [u8; 16] {
    let mut o = [0u8; 16];
    for (n, c) in h.as_bytes().chunks(2).take(16).enumerate() {
        o[n] = u8::from_str_radix(std::str::from_utf8(c).unwrap_or("0"), 16).unwrap_or(0);
    }
    o
}

/// Base64 padrão (o `state` do board).
pub fn base64(txt: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut acc, mut n) = (0u32, 0);
    for c in txt.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        } as u32;
        acc = acc << 6 | v;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
        }
    }
    out
}

/// Converte um `.board.toml` já lido. Devolve o board e o `state` (base64 decodificado) por nó.
pub fn converte_board(v: &Value, nome_arquivo: &str) -> Result<(Board, Vec<(u32, Vec<u8>)>), String> {
    let mut bd = Board {
        nome: if s(v, "name").is_empty() { nome_arquivo.to_string() } else { s(v, "name").to_string() },
        in_db: f(v, "in_db", 0.0),
        out_db: f(v, "out_db", 0.0),
        ..Default::default()
    };
    let mut estados = Vec::new();
    for n in v.get("nodes").and_then(|x| x.as_array()).map(|a| a.as_slice()).unwrap_or(&[]) {
        let id = i(n, "id", 0) as u32;
        let builtin = s(n, "builtin");
        let tipo = match builtin {
            "" => {
                let p = n.get("plugin").cloned().unwrap_or(Value::Table(Default::default()));
                let st = s(n, "state");
                if !st.is_empty() {
                    estados.push((id, base64(st)));
                }
                Tipo::Plugin { nome: s(&p, "name").to_string(), class_id: hex16(s(&p, "class_id")), preset: s(n, "preset").to_string() }
            }
            "mute" => Tipo::Mute,
            // "join" é o nome antigo do mixer.
            "mixer" | "join" => {
                let portas = (i(n, "ports", 2).clamp(1, 8)) as usize;
                let dbs: Vec<f32> = n.get("port_db").and_then(|x| x.as_array()).map(|a| a.iter().map(|x| x.as_float().or_else(|| x.as_integer().map(|i| i as f64)).unwrap_or(0.0) as f32).collect()).unwrap_or_default();
                let mudas: Vec<bool> = n.get("port_mute").and_then(|x| x.as_array()).map(|a| a.iter().map(|x| x.as_bool().unwrap_or(false)).collect()).unwrap_or_default();
                Tipo::Mixer { portas: (0..portas).map(|k| (dbs.get(k).copied().unwrap_or(0.0), mudas.get(k).copied().unwrap_or(false))).collect() }
            }
            "delay" => {
                let d = n.get("delay").cloned().unwrap_or(Value::Table(Default::default()));
                Tipo::Delay { zona: i(&d, "zone", 1) as u8, nivel_db: f(&d, "level_db", 0.0), detune_cents: f(&d, "detune_cents", 6.0), dinamica_db: f(&d, "dynamics_db", 1.5), brilho: f(&d, "tone", 0.6), abre: b(&d, "spread", false) }
            }
            "octave" => {
                let d = n.get("octave").cloned().unwrap_or(Value::Table(Default::default()));
                Tipo::Octave { acima: b(&d, "up", false), oitavas: i(&d, "octaves", 1) as u8, intervalo: i(&d, "interval", 0) as u8, cents: f(&d, "cents", 0.0), seco_db: f(&d, "dry_db", 0.0), molhado_db: f(&d, "wet_db", 0.0) }
            }
            "gm" => {
                let d = n.get("gm").cloned().unwrap_or(Value::Table(Default::default()));
                Tipo::Gm { soundfont: s(&d, "soundfont").to_string(), banco: i(&d, "bank", 0) as u16, programa: i(&d, "program", 0) as u8, ganho_db: f(&d, "gain_db", 0.0) }
            }
            outro => return Err(format!("bloco desconhecido '{outro}' no board '{}'", bd.nome)),
        };
        bd.nos.push(No { id, midi: b(n, "midi", true), bypass: b(n, "bypass", false), mudo: b(n, "mute", false), in_db: f(n, "in_db", 0.0), out_db: f(n, "out_db", 0.0), tipo });
    }
    for e in v.get("edges").and_then(|x| x.as_array()).map(|a| a.as_slice()).unwrap_or(&[]) {
        let (Some(de), Some(para)) = (Ponta::parse(s(e, "from")), Ponta::parse(s(e, "to"))) else {
            return Err(format!("ligação inválida no board '{}': {} -> {}", bd.nome, s(e, "from"), s(e, "to")));
        };
        bd.ligacoes.push(Ligacao { de, para, porta_de: i(e, "from_port", 0) as u8, porta_para: i(e, "to_port", 0) as u8 });
    }
    Ok((bd, estados))
}

struct Midia<'a> {
    b: &'a mut Builder,
    vistos: Vec<(PathBuf, String)>,
    rel: &'a mut Relatorio,
}

impl Midia<'_> {
    /// Copia o arquivo para `media/<nome>` (ou `soundfonts/`) e devolve o nome no pacote.
    fn adiciona(&mut self, pasta: &str, caminho: &Path) -> String {
        if let Some((_, n)) = self.vistos.iter().find(|(p, _)| p == caminho) {
            return n.clone();
        }
        let base = caminho.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut nome = format!("{pasta}/{base}");
        let mut k = 2;
        while self.vistos.iter().any(|(_, n)| *n == nome) {
            nome = format!("{pasta}/{k}-{base}");
            k += 1;
        }
        match std::fs::read(caminho) {
            Ok(d) => {
                let kd = crate::pkg::build::kind_por_nome(&base);
                let _ = self.b.add(&nome, kd, d);
                if pasta == "soundfonts" {
                    self.rel.soundfonts += 1
                } else {
                    self.rel.midia += 1
                }
            }
            Err(e) => {
                self.rel.avisos.push(format!("arquivo ausente {}: {e}", caminho.display()));
                return String::new();
            }
        }
        self.vistos.push((caminho.to_path_buf(), nome.clone()));
        nome
    }
}

fn resolve(base: &Path, p: &str) -> PathBuf {
    let p = Path::new(p);
    if p.is_absolute() { p.to_path_buf() } else { base.join(p) }
}

/// Importa `dados` para `b`.
pub fn importa(dados: &Path, op: &Opcoes, bld: &mut Builder) -> Result<Relatorio, String> {
    let mut rel = Relatorio::default();
    let le = |p: &Path| -> Result<Value, String> {
        let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        t.parse::<Value>().map_err(|e| format!("{}: {e}", p.display()))
    };

    // Boards, em ordem alfabética do arquivo (é a ordem "board pela posição" do VSTBoard).
    let mut arquivos: Vec<PathBuf> = match std::fs::read_dir(dados.join("boards")) {
        Ok(d) => d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".board.toml")).collect(),
        Err(_) => Vec::new(),
    };
    arquivos.sort();
    let mut soundfonts: Vec<(PathBuf, String)> = Vec::new();
    let mut midia_vistos: Vec<(PathBuf, String)> = Vec::new();
    let mut boards: Vec<(String, Board, Vec<(u32, Vec<u8>)>)> = Vec::new();
    for p in &arquivos {
        let stem = p.file_name().unwrap().to_string_lossy().trim_end_matches(".board.toml").to_string();
        let (bd, est) = converte_board(&le(p)?, &stem)?;
        boards.push((stem, bd, est));
    }
    // SoundFonts dos blocos GM (o nome no board passa a ser o do pacote).
    for (_, bd, _) in &mut boards {
        for n in &mut bd.nos {
            if let Tipo::Gm { soundfont, .. } = &mut n.tipo {
                if !soundfont.is_empty() {
                    let caminho = resolve(&dados.join("soundfonts"), soundfont);
                    let mut m = Midia { b: bld, vistos: std::mem::take(&mut soundfonts), rel: &mut rel };
                    *soundfont = m.adiciona("soundfonts", &caminho);
                    soundfonts = m.vistos;
                }
            }
        }
    }
    for (stem, bd, est) in boards {
        if bld.add(&format!("boards/{stem}"), kind::BLOB, bd.encode()).is_err() {
            rel.avisos.push(format!("board repetido ignorado: {stem}"));
            continue;
        }
        if op.guarda_estado {
            for (id, d) in est {
                let _ = bld.add(&format!("state/{stem}/n{id}"), kind::PRESET, d);
            }
        }
        rel.boards += 1;
    }

    // Setlist.
    let (sl_val, base) = match &op.setlist {
        Some(p) => (Some(le(p)?), p.parent().unwrap_or(Path::new(".")).to_path_buf()),
        None => {
            let cfg = dados.join("config.toml");
            let v = if cfg.is_file() { le(&cfg)?.get("setlist").cloned() } else { None };
            (v, dados.to_path_buf())
        }
    };
    if let Some(sl) = sl_val {
        let mut out = Setlist { avanca_sozinho: b(&sl, "auto_advance", true), repete: b(&sl, "repeat", false), atraso_s: f(&sl, "delay_s", 2.0), itens: Vec::new() };
        for it in sl.get("items").and_then(|x| x.as_array()).map(|a| a.as_slice()).unwrap_or(&[]) {
            let pl = it.get("player").cloned().unwrap_or(Value::Table(Default::default()));
            let mut m = Midia { b: bld, vistos: std::mem::take(&mut midia_vistos), rel: &mut rel };
            let midi = if s(&pl, "file").is_empty() { String::new() } else { m.adiciona("media", &resolve(&base, s(&pl, "file"))) };
            let backing = if s(&pl, "backing").is_empty() { String::new() } else { m.adiciona("media", &resolve(&base, s(&pl, "backing"))) };
            midia_vistos = m.vistos;
            out.itens.push(ItemSetlist {
                nome: s(it, "name").to_string(),
                board: s(it, "board").to_string(),
                midi,
                backing,
                faixa_controle: i(&pl, "control_track", -1) as i16,
                repete: b(&pl, "looping", false),
                ganho_backing: f(&pl, "backing_gain", 1.0),
                offset_backing_ms: i(&pl, "backing_offset_ms", 0) as i32,
                mudas: pl.get("muted").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_integer()).map(|x| x as u16).collect()).unwrap_or_default(),
            });
        }
        rel.musicas = out.itens.len();
        let _ = bld.add("setlist", kind::BLOB, out.encode());
    }
    Ok(rel)
}
