//! Formato compacto de BOARD e SETLIST: o subconjunto do que o VSTBoard guarda que o LeanOS
//! usa (veja docs/STORE.md, "O que vem do VSTBoard"). O importador (`vstboard`) gera estes
//! blobs a partir dos `.board.toml` / setlist; o kernel só decodifica, sem TOML.
//!
//! O que NÃO vem: o `state` (base64 do estado do VST3, inútil sem o plugin), a posição no canvas,
//! os parâmetros de painel (ids de parâmetro do VST) e o caminho do `.vst3` na máquina do PC.
//! Do plugin ficam só o nome e o class id (o LeanOS mapeia para uma cadeia NAM própria) e o
//! rótulo do preset.

use crate::Error;
use alloc::string::String;
use alloc::vec::Vec;

pub const MAGIC_BOARD: [u8; 4] = *b"LBRD";
pub const MAGIC_SETLIST: [u8; 4] = *b"LSET";
pub const VERSAO: u16 = 1;

/// Uma ponta de ligação (`"in"`, `"bt"`, `"mid"`, `"mid<N>"`, `"out"`, `"rec"`, `"n<id>"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ponta {
    Entrada,
    Backing,
    Midi,
    MidiFaixa(u16),
    Saida,
    Gravacao,
    No(u32),
}

impl Ponta {
    /// Lê a notação do VSTBoard.
    pub fn parse(s: &str) -> Option<Ponta> {
        let s = s.trim();
        Some(match s {
            "in" => Ponta::Entrada,
            "bt" => Ponta::Backing,
            "mid" => Ponta::Midi,
            "out" => Ponta::Saida,
            "rec" => Ponta::Gravacao,
            o if o.starts_with("mid") => Ponta::MidiFaixa(o[3..].parse().ok().filter(|n| *n >= 1)?),
            o => Ponta::No(o.strip_prefix('n')?.parse().ok()?),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ligacao {
    pub de: Ponta,
    pub para: Ponta,
    pub porta_de: u8,
    pub porta_para: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    /// Plugin do VSTBoard: o LeanOS troca por uma cadeia própria, escolhida por nome/class id.
    Plugin { nome: String, class_id: [u8; 16], preset: String },
    Mute,
    /// Uma entrada por porta: (dB, mudo).
    Mixer { portas: Vec<(f32, bool)> },
    Delay { zona: u8, nivel_db: f32, detune_cents: f32, dinamica_db: f32, brilho: f32, abre: bool },
    Octave { acima: bool, oitavas: u8, intervalo: u8, cents: f32, seco_db: f32, molhado_db: f32 },
    Gm { soundfont: String, banco: u16, programa: u8, ganho_db: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct No {
    pub id: u32,
    pub midi: bool,
    pub bypass: bool,
    pub mudo: bool,
    pub in_db: f32,
    pub out_db: f32,
    pub tipo: Tipo,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Board {
    pub nome: String,
    pub in_db: f32,
    pub out_db: f32,
    pub nos: Vec<No>,
    pub ligacoes: Vec<Ligacao>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemSetlist {
    pub nome: String,
    /// Board ativado ao carregar a música (vazio = mantém).
    pub board: String,
    /// Nomes dentro do pacote (`media/...`); vazio = sem.
    pub midi: String,
    pub backing: String,
    /// Faixa MIDI (0-based) cujos eventos são atalhos; -1 = nenhuma.
    pub faixa_controle: i16,
    pub repete: bool,
    pub ganho_backing: f32,
    pub offset_backing_ms: i32,
    /// Faixas silenciadas (0-based).
    pub mudas: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Setlist {
    pub avanca_sozinho: bool,
    pub repete: bool,
    pub atraso_s: f32,
    pub itens: Vec<ItemSetlist>,
}

// ------------------------------------------------------------------ codec

struct W(Vec<u8>);
impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v)
    }
    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes())
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes())
    }
    fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes())
    }
    fn s(&mut self, v: &str) {
        self.u16(v.len() as u16);
        self.0.extend_from_slice(v.as_bytes());
    }
}

struct R<'a>(&'a [u8]);
impl<'a> R<'a> {
    fn n(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if self.0.len() < n {
            return Err(Error::Limites);
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.n(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, Error> {
        Ok(u16::from_le_bytes(self.n(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(self.n(4)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> Result<f32, Error> {
        Ok(f32::from_le_bytes(self.n(4)?.try_into().unwrap()))
    }
    fn s(&mut self) -> Result<String, Error> {
        let l = self.u16()? as usize;
        String::from_utf8(self.n(l)?.to_vec()).map_err(|_| Error::Formato)
    }
}

fn ponta_w(w: &mut W, p: Ponta) {
    let (k, v) = match p {
        Ponta::Entrada => (0, 0),
        Ponta::Backing => (1, 0),
        Ponta::Midi => (2, 0),
        Ponta::MidiFaixa(n) => (3, n as u32),
        Ponta::Saida => (4, 0),
        Ponta::Gravacao => (5, 0),
        Ponta::No(id) => (6, id),
    };
    w.u8(k);
    w.u32(v);
}

fn ponta_r(r: &mut R) -> Result<Ponta, Error> {
    let (k, v) = (r.u8()?, r.u32()?);
    Ok(match k {
        0 => Ponta::Entrada,
        1 => Ponta::Backing,
        2 => Ponta::Midi,
        3 => Ponta::MidiFaixa(v as u16),
        4 => Ponta::Saida,
        5 => Ponta::Gravacao,
        6 => Ponta::No(v),
        _ => return Err(Error::Formato),
    })
}

impl Board {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = W(Vec::new());
        w.0.extend_from_slice(&MAGIC_BOARD);
        w.u16(VERSAO);
        w.s(&self.nome);
        w.f32(self.in_db);
        w.f32(self.out_db);
        w.u16(self.nos.len() as u16);
        w.u16(self.ligacoes.len() as u16);
        for n in &self.nos {
            w.u32(n.id);
            w.u8(n.midi as u8 | (n.bypass as u8) << 1 | (n.mudo as u8) << 2);
            w.f32(n.in_db);
            w.f32(n.out_db);
            match &n.tipo {
                Tipo::Plugin { nome, class_id, preset } => {
                    w.u8(0);
                    w.s(nome);
                    w.0.extend_from_slice(class_id);
                    w.s(preset);
                }
                Tipo::Mute => w.u8(1),
                Tipo::Mixer { portas } => {
                    w.u8(2);
                    w.u8(portas.len() as u8);
                    for (db, m) in portas {
                        w.f32(*db);
                        w.u8(*m as u8);
                    }
                }
                Tipo::Delay { zona, nivel_db, detune_cents, dinamica_db, brilho, abre } => {
                    w.u8(3);
                    w.u8(*zona);
                    w.f32(*nivel_db);
                    w.f32(*detune_cents);
                    w.f32(*dinamica_db);
                    w.f32(*brilho);
                    w.u8(*abre as u8);
                }
                Tipo::Octave { acima, oitavas, intervalo, cents, seco_db, molhado_db } => {
                    w.u8(4);
                    w.u8(*acima as u8);
                    w.u8(*oitavas);
                    w.u8(*intervalo);
                    w.f32(*cents);
                    w.f32(*seco_db);
                    w.f32(*molhado_db);
                }
                Tipo::Gm { soundfont, banco, programa, ganho_db } => {
                    w.u8(5);
                    w.s(soundfont);
                    w.u16(*banco);
                    w.u8(*programa);
                    w.f32(*ganho_db);
                }
            }
        }
        for l in &self.ligacoes {
            ponta_w(&mut w, l.de);
            ponta_w(&mut w, l.para);
            w.u8(l.porta_de);
            w.u8(l.porta_para);
        }
        w.0
    }

    pub fn decode(b: &[u8]) -> Result<Board, Error> {
        let mut r = R(b);
        if r.n(4)? != MAGIC_BOARD || r.u16()? != VERSAO {
            return Err(Error::Formato);
        }
        let mut bd = Board { nome: r.s()?, in_db: r.f32()?, out_db: r.f32()?, ..Default::default() };
        let (nn, ne) = (r.u16()?, r.u16()?);
        for _ in 0..nn {
            let (id, fl, in_db, out_db) = (r.u32()?, r.u8()?, r.f32()?, r.f32()?);
            let tipo = match r.u8()? {
                0 => Tipo::Plugin { nome: r.s()?, class_id: r.n(16)?.try_into().unwrap(), preset: r.s()? },
                1 => Tipo::Mute,
                2 => {
                    let n = r.u8()?;
                    let mut portas = Vec::new();
                    for _ in 0..n {
                        portas.push((r.f32()?, r.u8()? != 0));
                    }
                    Tipo::Mixer { portas }
                }
                3 => Tipo::Delay {
                    zona: r.u8()?,
                    nivel_db: r.f32()?,
                    detune_cents: r.f32()?,
                    dinamica_db: r.f32()?,
                    brilho: r.f32()?,
                    abre: r.u8()? != 0,
                },
                4 => Tipo::Octave {
                    acima: r.u8()? != 0,
                    oitavas: r.u8()?,
                    intervalo: r.u8()?,
                    cents: r.f32()?,
                    seco_db: r.f32()?,
                    molhado_db: r.f32()?,
                },
                5 => Tipo::Gm { soundfont: r.s()?, banco: r.u16()?, programa: r.u8()?, ganho_db: r.f32()? },
                _ => return Err(Error::Formato),
            };
            bd.nos.push(No { id, midi: fl & 1 != 0, bypass: fl & 2 != 0, mudo: fl & 4 != 0, in_db, out_db, tipo });
        }
        for _ in 0..ne {
            let (de, para) = (ponta_r(&mut r)?, ponta_r(&mut r)?);
            bd.ligacoes.push(Ligacao { de, para, porta_de: r.u8()?, porta_para: r.u8()? });
        }
        Ok(bd)
    }
}

impl Setlist {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = W(Vec::new());
        w.0.extend_from_slice(&MAGIC_SETLIST);
        w.u16(VERSAO);
        w.u8(self.avanca_sozinho as u8 | (self.repete as u8) << 1);
        w.f32(self.atraso_s);
        w.u16(self.itens.len() as u16);
        for i in &self.itens {
            w.s(&i.nome);
            w.s(&i.board);
            w.s(&i.midi);
            w.s(&i.backing);
            w.u16(i.faixa_controle as u16);
            w.u8(i.repete as u8);
            w.f32(i.ganho_backing);
            w.u32(i.offset_backing_ms as u32);
            w.u8(i.mudas.len() as u8);
            for m in &i.mudas {
                w.u16(*m);
            }
        }
        w.0
    }

    pub fn decode(b: &[u8]) -> Result<Setlist, Error> {
        let mut r = R(b);
        if r.n(4)? != MAGIC_SETLIST || r.u16()? != VERSAO {
            return Err(Error::Formato);
        }
        let fl = r.u8()?;
        let mut s = Setlist { avanca_sozinho: fl & 1 != 0, repete: fl & 2 != 0, atraso_s: r.f32()?, itens: Vec::new() };
        for _ in 0..r.u16()? {
            let mut i = ItemSetlist { nome: r.s()?, board: r.s()?, midi: r.s()?, backing: r.s()?, ..Default::default() };
            i.faixa_controle = r.u16()? as i16;
            i.repete = r.u8()? != 0;
            i.ganho_backing = r.f32()?;
            i.offset_backing_ms = r.u32()? as i32;
            for _ in 0..r.u8()? {
                i.mudas.push(r.u16()?);
            }
            s.itens.push(i);
        }
        Ok(s)
    }
}
