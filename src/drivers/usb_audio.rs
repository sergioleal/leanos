//! USB Audio (classe 1, subclasses 1 "controle" e 2 "streaming"): por enquanto só o
//! **reconhecimento**: decodifica o descritor de configuração e mostra, no `lsusb`, o que a
//! interface de áudio oferece (versão UAC, canais, bits, endpoints isócronos e de feedback,
//! entradas/saídas e fontes de clock). É o "manual" que o driver isócrono (R2.3) vai seguir.
//! Referências: "USB Device Class Definition for Audio Devices" 1.0 e 2.0.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

fn u16le(d: &[u8], i: usize) -> u16 {
    d.get(i).copied().unwrap_or(0) as u16 | (d.get(i + 1).copied().unwrap_or(0) as u16) << 8
}

fn u32le(d: &[u8], i: usize) -> u32 {
    u16le(d, i) as u32 | (u16le(d, i + 2) as u32) << 16
}

/// Tem alguma interface de áudio (controle ou streaming, não MIDI) neste descritor?
pub fn has_audio(cfg: &[u8]) -> bool {
    let mut i = 0;
    while i + 8 < cfg.len() {
        let len = cfg[i] as usize;
        if len == 0 {
            break;
        }
        if cfg[i + 1] == 4 && cfg[i + 5] == 1 && matches!(cfg[i + 6], 1 | 2) {
            return true;
        }
        i += len;
    }
    false
}

/// Linhas legíveis com a estrutura de áudio do descritor de configuração.
pub fn describe(cfg: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let (mut sub, mut proto) = (0u8, 0u8); // subclasse e protocolo da interface atual
    let mut i = 0;
    while i + 1 < cfg.len() {
        let len = cfg[i] as usize;
        if len < 2 || i + len > cfg.len() {
            break;
        }
        let d = &cfg[i..i + len];
        let g = |k: usize| d.get(k).copied().unwrap_or(0); // leitura segura de campo
        match d[1] {
            // Interface: so as de audio (classe 1) interessam; MIDI (3) fica de fora.
            4 if len >= 9 => {
                let (num, alt, neps, class) = (d[2], d[3], d[4], d[5]);
                if class == 1 && matches!(d[6], 1 | 2) {
                    sub = d[6];
                    proto = d[7];
                    let kind = if sub == 1 { "controle" } else { "streaming" };
                    let ver = match proto {
                        0x20 => "UAC2",
                        0x30 => "UAC3 (nao suportado)",
                        0 => "UAC1",
                        _ => "UAC?",
                    };
                    out.push(format!("  iface {num} alt {alt}: audio {kind} {ver}, {neps} endpoints"));
                } else {
                    sub = 0;
                }
            }
            // Descritores especificos da classe (0x24): dependem da subclasse e do subtipo.
            0x24 if sub == 1 && proto == 0x20 && len >= 4 => match d[2] {
                0x01 => out.push(format!("    controle: UAC2 versao {:x}.{:02x}", g(4), g(3))),
                0x0A => out.push(format!("    fonte de clock id {}: attr {:#04x} ({}), controles {:#04x}", g(3), g(4), match g(4) & 3 {
                    0 => "externo",
                    1 => "interno fixo",
                    2 => "interno variavel",
                    _ => "interno programavel",
                }, g(5))),
                0x0B => out.push(format!("    seletor de clock id {}: {} entradas", g(3), g(4))),
                0x0C => out.push(format!("    multiplicador de clock id {} (fonte {})", g(3), g(4))),
                0x02 => out.push(format!("    terminal de ENTRADA id {}: tipo {:#06x}, {} canais, clock {}", g(3), u16le(d, 4), d.get(8).copied().unwrap_or(0), d.get(7).copied().unwrap_or(0))),
                0x03 => out.push(format!("    terminal de SAIDA id {}: tipo {:#06x}, fonte {}, clock {}", g(3), u16le(d, 4), d.get(7).copied().unwrap_or(0), d.get(8).copied().unwrap_or(0))),
                0x06 => out.push(format!("    feature unit id {} (fonte {})", g(3), g(4))),
                t => out.push(format!("    controle: subtipo {t:#04x} ({len} B)")),
            },
            0x24 if sub == 2 && proto == 0x20 && len >= 4 => match d[2] {
                0x01 => out.push(format!(
                    "    AS_GENERAL: terminal {}, {} canais, formatos {:#x}",
                    g(3),
                    d.get(10).copied().unwrap_or(0),
                    u32le(d, 6)
                )),
                0x02 => out.push(format!("    formato tipo {}: {} B por amostra, {} bits", g(3), d.get(4).copied().unwrap_or(0), d.get(5).copied().unwrap_or(0))),
                t => out.push(format!("    streaming: subtipo {t:#04x}")),
            },
            0x24 if sub != 0 && proto != 0 && len >= 4 => out.push(format!("    descritor de classe subtipo {:#04x} ({len} B) de protocolo {proto:#04x}: nao interpretado (so UAC2 e suportado)", d[2])),
            0x24 if sub != 0 && len >= 4 => match (sub, d[2]) {
                (1, 0x01) => out.push(format!("    controle: UAC1 versao {:x}.{:02x}", g(4), g(3))),
                (2, 0x01) => out.push(format!("    AS_GENERAL UAC1: terminal {}, formato {:#06x}", g(3), u16le(d, 5))),
                (2, 0x02) => out.push(format!("    formato UAC1: {} canais, {} B, {} bits", d.get(4).copied().unwrap_or(0), d.get(5).copied().unwrap_or(0), d.get(6).copied().unwrap_or(0))),
                (_, t) => out.push(format!("    subtipo {t:#04x} ({len} B)")),
            },
            // Endpoint de uma interface de audio.
            5 if sub != 0 && len >= 7 => {
                let (addr, attr) = (d[2], d[3]);
                let xfer = match attr & 3 {
                    0 => "controle",
                    1 => "ISOCRONO",
                    2 => "bulk",
                    _ => "interrupt",
                };
                let sync = match (attr >> 2) & 3 {
                    0 => "sem sincronismo",
                    1 => "assincrono",
                    2 => "adaptativo",
                    _ => "sincrono",
                };
                let usage = match (attr >> 4) & 3 {
                    0 => "dados",
                    1 => "FEEDBACK",
                    2 => "dados com feedback implicito",
                    _ => "?",
                };
                let mps = u16le(d, 4);
                out.push(format!(
                    "    endpoint {addr:#04x} {}: {xfer}, {sync}, {usage}, pacote {} B x{}, intervalo {}",
                    if addr & 0x80 != 0 { "IN " } else { "OUT" },
                    mps & 0x7FF,
                    1 + ((mps >> 11) & 3),
                    d[6]
                ));
            }
            _ => {}
        }
        i += len;
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Diagnostico: o que o driver aceita e, quando recusa, POR QUE (para interfaces novas, como a Scarlett).
// ---------------------------------------------------------------------------------------------

/// Nome de um aparelho que o projeto ja conhece (VID, PID), ou `None`. Nao muda o comportamento: o driver segue as regras
/// genericas (UAC2, 24 bits em 4 B, 48 kHz, high-speed, saida com feedback). So serve para o log dizer o que se espera.
pub fn known_device(vid: u16, pid: u16) -> Option<&'static str> {
    match (vid, pid) {
        (0x194f, 0x0609) => Some("PreSonus Quantum ES 2 (funciona: UAC2, 24 bits em 4 B, saida com feedback, entrada com feedback implicito)"),
        // VID 0x1235 = Focusrite. O PID 0x8211 e o que se ESPERA para a Solo 3a geracao (de memoria; confirme no dmesg).
        (0x1235, 0x8211) => Some("Focusrite Scarlett Solo 3a geracao (suposto; sem teste: veja as linhas 'audio-diag')"),
        (0x1235, _) => Some("Focusrite (outro modelo; sem teste)"),
        _ => None,
    }
}

/// Entidades de clock do AudioControl UAC2: (ids das fontes de clock, numero de seletores, numero de multiplicadores).
fn clock_entities(cfg: &[u8]) -> (Vec<u8>, usize, usize) {
    let (mut src, mut sel, mut mul) = (Vec::new(), 0, 0);
    let (mut sub, mut proto) = (0u8, 0u8);
    let mut i = 0;
    while i + 1 < cfg.len() {
        let len = cfg[i] as usize;
        if len < 2 || i + len > cfg.len() {
            break;
        }
        let d = &cfg[i..i + len];
        match d[1] {
            4 if len >= 9 => {
                sub = if d[5] == 1 { d[6] } else { 0 };
                proto = d[7];
            }
            0x24 if sub == 1 && proto == 0x20 && len >= 4 => match d[2] {
                0x0A => src.push(d.get(3).copied().unwrap_or(0)),
                0x0B => sel += 1,
                0x0C => mul += 1,
                _ => {}
            },
            _ => {}
        }
        i += len;
    }
    (src, sel, mul)
}

/// Uma alternativa de streaming (interface, alt) com o que declara, para o diagnostico.
struct Alt {
    iface: u8,
    alt: u8,
    proto: u8,
    channels: u8,
    subslot: u8,
    bits: u8,
    /// AS_GENERAL: bFormatType == 1 (Type I) e bmFormats com o bit de PCM.
    fmt_ok: bool,
    // (endereco, atributos, tamanho de pacote, intervalo) dos endpoints
    eps: Vec<(u8, u8, u32, u8)>,
}

fn alts(cfg: &[u8]) -> Vec<Alt> {
    let mut v: Vec<Alt> = Vec::new();
    let mut cur: Option<Alt> = None;
    let (mut sub, mut proto) = (0u8, 0u8);
    let mut i = 0;
    while i + 1 < cfg.len() {
        let len = cfg[i] as usize;
        if len < 2 || i + len > cfg.len() {
            break;
        }
        let d = &cfg[i..i + len];
        match d[1] {
            4 if len >= 9 => {
                if let Some(a) = cur.take() {
                    v.push(a);
                }
                sub = if d[5] == 1 { d[6] } else { 0 };
                proto = d[7];
                if sub == 2 && d[3] != 0 {
                    cur = Some(Alt { iface: d[2], alt: d[3], proto, channels: 0, subslot: 0, bits: 0, fmt_ok: false, eps: Vec::new() });
                }
            }
            0x24 if sub == 2 && len >= 3 => {
                if let Some(a) = cur.as_mut() {
                    if proto == 0x20 {
                        match d[2] {
                            1 if len >= 11 => {
                                a.channels = d[10];
                                a.fmt_ok = d[5] == 1 && u32le(d, 6) & 1 == 1;
                            }
                            2 if len >= 6 => (a.subslot, a.bits) = (d[4], d[5]),
                            _ => {}
                        }
                    } else if d[2] == 2 && len >= 8 {
                        // UAC1: FORMAT_TYPE_I = canais, subframe, bits
                        (a.channels, a.subslot, a.bits) = (d[4], d[5], d[6]);
                    }
                }
            }
            5 if sub == 2 && len >= 7 => {
                if let Some(a) = cur.as_mut() {
                    a.eps.push((d[2], d[3], (u16le(d, 4) & 0x7FF) as u32, d[6]));
                }
            }
            _ => {}
        }
        i += len;
    }
    if let Some(a) = cur.take() {
        v.push(a);
    }
    v
}

/// Linhas `audio-diag` para o log/`lsusb`: cada alternativa de streaming, se serve e, se nao, o motivo; no fim o veredito
/// de saida e de entrada. E o que o usuario cola para eu ver, sem hardware, por que um aparelho novo nao funciona.
pub fn diagnose(cfg: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let (sources, selectors, multipliers) = clock_entities(cfg);
    if sources.len() > 1 || selectors > 0 || multipliers > 0 {
        out.push(format!(
            "audio-diag: AVISO: {} fonte(s) de clock {sources:?}, {selectors} seletor(es), {multipliers} multiplicador(es); o driver usa a PRIMEIRA fonte de clock e nao segue o clock do terminal",
            sources.len()
        ));
    }
    let all = alts(cfg);
    if all.is_empty() {
        out.push(String::from("audio-diag: nenhuma interface de streaming (alt != 0) neste dispositivo"));
        return out;
    }
    for a in &all {
        let iso_out = a.eps.iter().find(|e| e.1 & 3 == 1 && e.0 & 0x80 == 0);
        let iso_in_data = a.eps.iter().find(|e| e.1 & 3 == 1 && e.0 & 0x80 != 0 && (e.1 >> 4) & 3 != 1);
        let fb = a.eps.iter().find(|e| e.1 & 3 == 1 && e.0 & 0x80 != 0 && (e.1 >> 4) & 3 == 1);
        let dir = if iso_out.is_some() {
            "SAIDA"
        } else if iso_in_data.is_some() {
            "ENTRADA"
        } else {
            "?"
        };
        let ver = if a.proto == 0x20 {
            "UAC2"
        } else if a.proto == 0 {
            "UAC1"
        } else if a.proto == 0x30 {
            "UAC3"
        } else {
            "UAC?"
        };
        let mut why: Vec<String> = Vec::new();
        if a.proto != 0x20 {
            why.push(format!("{ver}: so aceito UAC2"));
        }
        if a.subslot != 4 {
            why.push(format!("amostra de {} B/{} bits: so aceito 4 B (24 bits em 32)", a.subslot, a.bits));
        }
        if a.channels == 0 {
            why.push(String::from("numero de canais nao lido"));
        }
        if a.proto == 0x20 && !a.fmt_ok {
            why.push(String::from("AS_GENERAL sem bFormatType 1 (Type I) e bmFormats com PCM (bit 0)"));
        }
        if let Some(e) = iso_out.or(iso_in_data) {
            if e.3 != 1 {
                why.push(format!("bInterval {} no endpoint de dados (o driver assume 1 pacote por microquadro, bInterval 1)", e.3));
            }
        }
        match dir {
            "SAIDA" if fb.is_none() => why.push(String::from(
                "sem endpoint de FEEDBACK explicito (saida adaptativa/sincrona ou feedback IMPLICITO pelo endpoint de entrada: ainda nao suportado)",
            )),
            "?" => why.push(String::from("sem endpoint isocrono de dados")),
            _ => {}
        }
        let verdict = if why.is_empty() { String::from("SERVE") } else { format!("recusada: {}", why.join("; ")) };
        let eps: Vec<String> = a
            .eps
            .iter()
            .map(|e| {
                format!(
                    "{:#04x} {} {}{} {}B/ival {}",
                    e.0,
                    if e.0 & 0x80 != 0 { "IN" } else { "OUT" },
                    if e.1 & 3 == 1 { "iso " } else { "outro " },
                    match (e.1 >> 2) & 3 {
                        1 => "assinc",
                        2 => "adapt",
                        3 => "sinc",
                        _ => "-",
                    },
                    e.2,
                    e.3
                )
            })
            .collect();
        out.push(format!(
            "audio-diag: iface {} alt {} {ver} {dir} {} canais {} B/{} bits [{}]: {verdict}",
            a.iface,
            a.alt,
            a.channels,
            a.subslot,
            a.bits,
            eps.join(", ")
        ));
    }
    out.push(match find_playback(cfg) {
        Some(p) => format!("audio-diag: SAIDA usara iface {} alt {} (EP {:#04x}, feedback EP {:#04x}, {} canais)", p.iface, p.alt, p.out_ep, p.fb_ep, p.channels),
        None => String::from("audio-diag: NENHUMA alternativa de SAIDA serve (veja os motivos acima)"),
    });
    out.push(match find_capture(cfg) {
        Some(c) => format!("audio-diag: ENTRADA usara iface {} alt {} (EP {:#04x}, {} canais)", c.iface, c.alt, c.in_ep, c.channels),
        None => String::from("audio-diag: NENHUMA alternativa de ENTRADA serve (veja os motivos acima)"),
    });
    out
}

/// Cursor do modo TARDIO: em que pacote (e em que quadro dele) entra o proximo audio. Logica pura (sem hardware) para
/// poder ser testada no PC (`audiotest`).
#[derive(Clone, Copy, Default, Debug)]
pub struct LateCursor {
    pub slot: u64,
    pub off: usize,
    /// Quantas vezes havia audio esperando e a janela de escrita ja tinha passado.
    pub jumps: u32,
    /// Ha um fluxo continuo em andamento (houve escrita e o cursor nao ficou parado em silencio).
    pub active: bool,
    /// P4 (docs/ENVELOPE_OPERACIONAL_XHCI.md): vezes em que havia audio esperando e o cursor estava num pacote JA CONCLUIDO
    /// (`slot < done`). Com guarda 0 (`safe == done`) o `jumps` nunca conta (a janela `done <= slot < safe` e vazia): o atraso so
    /// aparece aqui. Antes do P4 isso nao era contado.
    pub late_done: u32,
    /// O ultimo pulo desta chamada (para o registro do kernel): (tipo 1 = na guarda / 2 = pacote ja concluido, cursor, quadro no
    /// pacote, done, safe, quadros esperando, quadros do pacote do cursor). `None` se nao houve pulo.
    pub ev: Option<(u8, u64, usize, u64, u64, usize, usize)>,
}

impl LateCursor {
    /// Preenche pacotes a partir de `max(cursor, safe)` ate `pushed` (exclusivo). `done` = pacotes ja concluidos.
    /// Conta um "pulo" so quando havia um fluxo continuo (`active`), o cursor ainda estava na janela nao enviada
    /// (`slot >= done`) e havia audio esperando: o audio chegou depois da guarda. Recomecar depois de silencio nao conta.
    /// - `n_of(slot)`: quadros do pacote `slot`;
    /// - `avail()`: quadros de audio esperando;
    /// - `put(slot, off, take)`: tira `take` quadros do audio e escreve no pacote `slot` a partir do quadro `off`.
    pub fn fill(
        &mut self,
        done: u64,
        safe: u64,
        pushed: u64,
        n_of: &dyn Fn(u64) -> usize,
        avail: &mut dyn FnMut() -> usize,
        put: &mut dyn FnMut(u64, usize, usize),
    ) {
        if self.slot < safe {
            let a = avail();
            if a > 0 {
                if self.active && self.slot >= done {
                    self.jumps += 1;
                    self.ev = Some((1, self.slot, self.off, done, safe, a, n_of(self.slot)));
                } else if self.active {
                    self.late_done += 1;
                    self.ev = Some((2, self.slot, self.off, done, safe, a, n_of(self.slot)));
                }
            } else {
                self.active = false; // parado em silencio: so acompanha a guarda
            }
            self.slot = safe;
            self.off = 0;
        }
        while self.slot < pushed {
            let a = avail();
            if a == 0 {
                break;
            }
            let n = n_of(self.slot);
            let take = (n - self.off).min(a);
            put(self.slot, self.off, take);
            self.active = true;
            self.off += take;
            if self.off >= n {
                self.slot += 1;
                self.off = 0;
            } else {
                break; // pacote so preenchido em parte: o resto chega no proximo bloco
            }
        }
    }
}

/// Percentil EXATO de um histograma (`get(i)` = quantas amostras valem exatamente `i`; as latencias sao inteiros em us, entao cada
/// bin de 1 us e uma contagem exata, sem arredondar para a borda ou o meio do bin). Devolve o indice (= o valor) da menor
/// amostra cujo rank acumulado e >= ceil(n * per_mille / 1000): o mesmo que `sorted[ceil(n * pm / 1000) - 1]`. Todos os percentis
/// de um teste saem do MESMO conjunto, entao p50 <= p99 <= p99,9 <= max sempre.
pub fn hist_percentile(bins: usize, get: impl Fn(usize) -> u32, n: u32, per_mille: u32) -> usize {
    if n == 0 {
        return 0;
    }
    let target = ((n as u64 * per_mille as u64 + 999) / 1000).max(1);
    let mut acc = 0u64;
    for i in 0..bins {
        acc += get(i) as u64;
        if acc >= target {
            return i;
        }
    }
    bins - 1
}

/// Os percentis estao coerentes? (p50 <= p99 <= p99,9 <= max). Um resultado incoerente e erro de medida, nao dado.
pub fn percentiles_coherent(p50: u64, p99: u64, p999: u64, max: u64) -> bool {
    p50 <= p99 && p99 <= p999 && p999 <= max
}

// ---------------------------------------------------------------------------------------------
// Taxas de amostragem: o que o clock do aparelho declara (GET_RANGE) e a taxa escolhida para o boot.
// ---------------------------------------------------------------------------------------------

/// Faixas de taxa que a fonte de clock declarou (GET_RANGE, UAC2): (minimo, maximo, passo) em Hz. Vazio = desconhecido.
pub static RATES: crate::sync::SpinLock<Vec<(u32, u32, u32)>> = crate::sync::SpinLock::new(Vec::new());

/// Taxas padrao que o diagnostico testa contra as faixas.
pub const STD_RATES: [u32; 11] = [8000, 11025, 16000, 22050, 32000, 44100, 48000, 88200, 96000, 176400, 192000];

/// Decodifica a resposta de GET_RANGE do clock: `wNumSubRanges` (2 B) e, para cada faixa, MIN, MAX e RES (4 B cada).
pub fn parse_range(b: &[u8]) -> Vec<(u32, u32, u32)> {
    let n = u16le(b, 0) as usize;
    let mut v = Vec::new();
    for k in 0..n.min(16) {
        let o = 2 + 12 * k;
        if o + 12 > b.len() {
            break;
        }
        v.push((u32le(b, o), u32le(b, o + 4), u32le(b, o + 8)));
    }
    v
}

/// A faixa aceita esta taxa? (passo 0 = valor unico `min == max`).
pub fn range_accepts(r: &[(u32, u32, u32)], rate: u32) -> bool {
    r.iter().any(|&(lo, hi, res)| rate >= lo && rate <= hi && (res == 0 || (rate - lo) % res == 0))
}

/// As taxas padrao (`STD_RATES`) que as faixas aceitam, em ordem crescente.
pub fn std_rates_accepted(r: &[(u32, u32, u32)]) -> Vec<u32> {
    STD_RATES.iter().copied().filter(|&x| range_accepts(r, x)).collect()
}

/// "44100 48000 96000 (faixas: 44100-44100/0 ...)" ou "desconhecidas".
pub fn rates_text() -> String {
    let r = RATES.lock(|r| r.clone());
    if r.is_empty() {
        return String::from("desconhecidas (GET_RANGE do clock nao respondeu)");
    }
    let std: Vec<String> = std_rates_accepted(&r).iter().map(|x| format!("{x}")).collect();
    let raw: Vec<String> = r.iter().map(|&(a, b, c)| format!("{a}-{b}/{c}")).collect();
    format!("{} (faixas {})", std.join(" "), raw.join(" "))
}

/// Taxa pedida no texto de configuracao (`rate=96000`, primeira linha util), ou `None`.
pub fn requested_rate(cfg: &str) -> Option<u32> {
    cfg.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).find_map(|l| l.strip_prefix("rate=")).and_then(|v| v.trim().parse().ok())
}

/// Lista de taxas pendentes no arquivo de estado (`pendentes: 44100 96000`), em ordem.
pub fn parse_pending(s: &str) -> Vec<u32> {
    s.lines().find_map(|l| l.trim().strip_prefix("pendentes:")).map(|v| v.split_whitespace().filter_map(|t| t.parse().ok()).collect()).unwrap_or_default()
}

pub fn fmt_pending(v: &[u32]) -> String {
    let mut s = String::from("pendentes:");
    for r in v {
        s.push_str(&format!(" {r}"));
    }
    s.push('\n');
    s
}

// ---------------------------------------------------------------------------------------------
// Reproducao (saida): o que o driver isocrono do xHCI precisa saber da interface de streaming.
// ---------------------------------------------------------------------------------------------

/// Uma interface de streaming UAC2 de SAIDA (host -> aparelho) com endpoint de feedback.
#[derive(Clone, Copy, Debug)]
pub struct Playback {
    pub ac_iface: u8,
    pub clock: u8,
    pub iface: u8,
    pub alt: u8,
    pub channels: u8,
    pub subslot: u8,
    pub bits: u8,
    pub out_ep: u8,
    pub out_mps: u32,
    pub out_ival: u8,
    pub fb_ep: u8,
    pub fb_mps: u32,
    pub fb_ival: u8,
    /// AS_GENERAL: Type I com PCM.
    pub fmt_ok: bool,
}

/// Procura no descritor de configuracao a alternativa de reproducao: isocrona OUT + feedback IN,
/// PCM de 4 bytes por amostra (24 bits). Devolve a primeira que servir.
pub fn find_playback(cfg: &[u8]) -> Option<Playback> {
    let mut ac_iface = 0u8;
    let mut clock = 0u8;
    let mut cur: Option<Playback> = None;
    let mut good: Option<Playback> = None;
    let (mut sub, mut proto) = (0u8, 0u8);
    let mut i = 0;
    while i + 1 < cfg.len() {
        let len = cfg[i] as usize;
        if len < 2 || i + len > cfg.len() {
            break;
        }
        let d = &cfg[i..i + len];
        match d[1] {
            4 if len >= 9 => {
                if let Some(c) = cur.take() {
                    if c.out_ep != 0 && c.fb_ep != 0 && c.subslot == 4 && c.fmt_ok && c.out_ival == 1 && good.is_none() {
                        good = Some(c);
                    }
                }
                sub = if d[5] == 1 { d[6] } else { 0 };
                proto = d[7];
                if sub == 1 && proto == 0x20 && ac_iface == 0 {
                    ac_iface = d[2];
                }
                if sub == 2 && proto == 0x20 && d[3] != 0 {
                    cur = Some(Playback {
                        ac_iface: 0,
                        clock: 0,
                        iface: d[2],
                        alt: d[3],
                        channels: 0,
                        subslot: 0,
                        bits: 0,
                        out_ep: 0,
                        out_mps: 0,
                        out_ival: 0,
                        fb_ep: 0,
                        fb_mps: 0,
                        fb_ival: 0,
                        fmt_ok: false,
                    });
                }
            }
            0x24 if sub == 1 && proto == 0x20 && len >= 5 && d[2] == 0x0A && clock == 0 => clock = d[3],
            0x24 if sub == 2 && len >= 6 => {
                if let Some(c) = cur.as_mut() {
                    match d[2] {
                        1 if len >= 11 => {
                            c.channels = d[10];
                            c.fmt_ok = d[5] == 1 && u32le(d, 6) & 1 == 1;
                        }
                        2 => {
                            c.subslot = d[4];
                            c.bits = d[5];
                        }
                        _ => {}
                    }
                }
            }
            5 if sub == 2 && len >= 7 => {
                if let Some(c) = cur.as_mut() {
                    let (addr, attr) = (d[2], d[3]);
                    let mps = (u16le(d, 4) & 0x7FF) as u32;
                    if attr & 3 == 1 {
                        if addr & 0x80 == 0 && c.out_ep == 0 {
                            (c.out_ep, c.out_mps, c.out_ival) = (addr, mps, d[6]);
                        } else if addr & 0x80 != 0 && (attr >> 4) & 3 == 1 && c.fb_ep == 0 {
                            (c.fb_ep, c.fb_mps, c.fb_ival) = (addr, mps, d[6]);
                        }
                    }
                }
            }
            _ => {}
        }
        i += len;
    }
    if let Some(c) = cur.take() {
        if c.out_ep != 0 && c.fb_ep != 0 && c.subslot == 4 && c.fmt_ok && c.out_ival == 1 && good.is_none() {
            good = Some(c);
        }
    }
    good.map(|mut p| {
        p.ac_iface = ac_iface;
        p.clock = clock;
        p
    })
}

// ---------------------------------------------------------------------------------------------
// Fila de PCM entre os programas (syscall) e o driver: estereo intercalado, amostras de 24 bits
// em i32 (-8388608..8388607).
// ---------------------------------------------------------------------------------------------

use crate::sync::SpinLock;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};

const PCM_FRAMES: usize = 9600; // 200 ms a 48 kHz

struct Pcm {
    buf: Vec<i32>,
    r: usize,
    w: usize,
    fill: usize, // em i32 (2 por quadro)
}

static PCM: SpinLock<Pcm> = SpinLock::new(Pcm { buf: Vec::new(), r: 0, w: 0, fill: 0 });

/// Estatisticas do fluxo (lidas pelo `audio_info`).
pub static EVENTS: AtomicU32 = AtomicU32::new(0);
pub static ERRORS: AtomicU32 = AtomicU32::new(0);
pub static LAST_CC: AtomicU32 = AtomicU32::new(0);
pub static UNDERRUN: AtomicU32 = AtomicU32::new(0);
pub static FB_EVENTS: AtomicU32 = AtomicU32::new(0);
pub static FB_VALUE: AtomicU32 = AtomicU32::new(0);
pub static PLAYED: AtomicU32 = AtomicU32::new(0);
pub static SILENT: AtomicU32 = AtomicU32::new(0);
pub static ACTIVE: AtomicU32 = AtomicU32::new(0);
pub static RATE: AtomicU32 = AtomicU32::new(0);
pub static LEAD: AtomicU32 = AtomicU32::new(0);
/// Adiantamento da saida, em pacotes de 125 us (464 = 58 ms, o modo normal), e se o modo de baixa
/// latencia esta ligado (a thread de audio roda sem dormir num core reservado).
static LEAD_PACKETS: AtomicU32 = AtomicU32::new(464);
static LOW_LAT: AtomicU32 = AtomicU32::new(0);
static LATE: AtomicU32 = AtomicU32::new(0);
/// Bit 31 do argumento de `set_latency`: modo TARDIO (fila de pacotes sempre cheia de silencio; o audio e escrito
/// por cima dos pacotes ainda nao enviados, `lead` pacotes depois do ultimo concluido).
pub const LATE_FLAG: u32 = 0x8000_0000;
/// Bit 30 do argumento de `set_latency`: MANTER o tick do timer ligado no core de audio (por padrao ele e desligado enquanto a thread
/// esta fixada; esta opcao existe para separar, em medida, o efeito de desligar o tick: docs/AUDIO.md §20).
pub const KEEP_TICK_FLAG: u32 = 0x4000_0000;
static KEEP_TICK: AtomicU32 = AtomicU32::new(0);
pub fn keep_tick() -> bool {
    KEEP_TICK.load(Relaxed) != 0
}
/// Quantas vezes o cursor do modo tardio teve que pular porque a janela de escrita ja tinha passado (audio atrasado).
pub static LATE_JUMPS: AtomicU32 = AtomicU32::new(0);
/// P4: vezes em que o audio esperava e o cursor estava num pacote JA CONCLUIDO (`LateCursor::late_done`; com guarda 0 e o unico atraso
/// visivel, porque `LATE_JUMPS` exige `done <= cursor < safe`).
pub static LATE_DONE: AtomicU32 = AtomicU32::new(0);
/// Instante (us desde o boot) da primeira volta do modo tardio desta rodada (0 = ainda nao); zerado por `set_latency`.
pub static LATE_T0_US: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Registro dos primeiros `JLOG_MAX` eventos (pulo na guarda ou pacote ja concluido) da rodada, 3 palavras por evento:
/// [0] us desde o inicio do tardio; [1] MFINDEX << 32 | pacotes do cursor atras do ultimo concluido (tipo 2);
/// [2] tipo << 56 | quadro no pacote << 48 | guarda em pacotes << 40 | quadros esperando << 24 | quadros do pacote << 16.
pub const JLOG_MAX: usize = 24;
pub static JLOG: [core::sync::atomic::AtomicU64; 3 * JLOG_MAX] = [const { core::sync::atomic::AtomicU64::new(0) }; 3 * JLOG_MAX];
pub static JLOG_N: AtomicU32 = AtomicU32::new(0);
/// Eventos por instante desde o inicio do tardio: [tipo-1][faixa], faixas < 1 s, 1-10 s, 10-60 s, >= 60 s. Separa inicio x regime.
pub static JBINS: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];

/// Registra um evento do cursor tardio (chamado pelo xHCI logo depois do `fill`, com o relogio e o MFINDEX que so ele tem).
pub fn late_ev(now_us: u64, mf: u32, ev: (u8, u64, usize, u64, u64, usize, usize)) {
    let (kind, slot, off, done, safe, avail, n) = ev;
    let dt = now_us.saturating_sub(LATE_T0_US.load(Relaxed));
    let faixa = if dt < 1_000_000 { 0 } else if dt < 10_000_000 { 1 } else if dt < 60_000_000 { 2 } else { 3 };
    JBINS[(kind as usize).clamp(1, 2) * 4 - 4 + faixa].fetch_add(1, Relaxed);
    let i = JLOG_N.fetch_add(1, Relaxed) as usize;
    if i < JLOG_MAX {
        let atras = done.saturating_sub(slot);
        JLOG[3 * i].store(dt, Relaxed);
        JLOG[3 * i + 1].store(((mf as u64 & 0x3FFF) << 32) | atras.min(0xFFFF_FFFF), Relaxed);
        JLOG[3 * i + 2].store(
            (kind as u64) << 56
                | (off.min(255) as u64) << 48
                | safe.saturating_sub(done).min(255) << 40
                | (avail.min(0xFFFF) as u64) << 24
                | (n.min(255) as u64) << 16,
            Relaxed,
        );
    }
}

/// Texto dos eventos do cursor tardio (P4): contadores por tipo e faixa de tempo e os primeiros eventos.
pub fn jlog_text() -> String {
    let b = |k: usize| JBINS[k].load(Relaxed);
    let mut s = format!(
        "eventos do cursor tardio: pulos na guarda (done <= cursor < safe) <1 s {}, 1-10 s {}, 10-60 s {}, >=60 s {}; atrasos em pacote JA concluido (cursor < done, nao contados antes do P4) <1 s {}, 1-10 s {}, 10-60 s {}, >=60 s {} (total {})",
        b(0), b(1), b(2), b(3), b(4), b(5), b(6), b(7), LATE_DONE.load(Relaxed)
    );
    let n = (JLOG_N.load(Relaxed) as usize).min(JLOG_MAX);
    if n > 0 {
        s.push_str("; primeiros eventos [us desde o inicio, tipo g=guarda/c=concluido, pacotes atras, quadro no pacote/quadros do pacote, guarda em pacotes, quadros esperando, MFINDEX]:");
        for i in 0..n {
            let dt = JLOG[3 * i].load(Relaxed);
            let w1 = JLOG[3 * i + 1].load(Relaxed);
            let w = JLOG[3 * i + 2].load(Relaxed);
            s.push_str(&format!(
                " [{dt} {} -{} {}/{} g{} q{} mf{}]",
                if (w >> 56) == 1 { "g" } else { "c" },
                w1 & 0xFFFF_FFFF,
                (w >> 48) & 0xFF,
                (w >> 16) & 0xFF,
                (w >> 40) & 0xFF,
                (w >> 24) & 0xFFFF,
                (w1 >> 32) & 0x3FFF
            ));
        }
    }
    s
}

/// Menor numero de pacotes em fila vistos no modo tardio (a fila nunca deveria esvaziar).
pub static LATE_MIN_DEPTH: AtomicU32 = AtomicU32::new(u32::MAX);

/// Profundidade da fila de pacotes do modo TARDIO (padrao 32 = 4 ms de silencio pre-preenchido). Laboratorio (`audio_soak_ctl(16, n)`): menor
/// valor testa "sem a fila de silencio"; o piso real e lead + 2 pacotes (o audio nunca pode ser escrito alem do que ja esta no anel).
pub static LATE_DEPTH_RT: AtomicU32 = AtomicU32::new(32);

/// Sonda da fila do modo TARDIO (so medida): quanto audio ja esta posto a frente do ultimo pacote concluido, em us, lido toda vez que a fila PCM
/// esta vazia (o audio acabou de ser posto): o MINIMO e a profundidade logo antes do proximo bloco do rig (o que o audio espera ate sair).
pub static Q_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
pub static Q_MAX: AtomicU32 = AtomicU32::new(0);
pub static Q_SUM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static Q_N: AtomicU32 = AtomicU32::new(0);

pub static P_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
pub static P_MAX: AtomicU32 = AtomicU32::new(0);
pub static P_SUM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Fila de ENTRADA do kernel (anel da captura: quadros escritos pelo xHCI e ainda nao lidos pelo rig), mesma janela da sonda (bloqueio11).
pub static C_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
pub static C_MAX: AtomicU32 = AtomicU32::new(0);
pub static C_SUM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// `anel` = us ja no anel de saida a frente do ultimo pacote concluido; `pcm` = us esperando na fila PCM (entre o rig e o anel).
pub fn q_probe(anel: u32, pcm: u32) {
    #[cfg(feature = "exp_ablacao")]
    if EXP_Q_OFF.load(Relaxed) != 0 {
        return;
    }
    Q_MIN.fetch_min(anel, Relaxed);
    Q_MAX.fetch_max(anel, Relaxed);
    Q_SUM.fetch_add(anel as u64, Relaxed);
    P_MIN.fetch_min(pcm, Relaxed);
    P_MAX.fetch_max(pcm, Relaxed);
    P_SUM.fetch_add(pcm as u64, Relaxed);
    let cap = cap_wr_pos().wrapping_sub(cap_rd_pos()).min(CAP_FRAMES as u32);
    C_MIN.fetch_min(cap, Relaxed);
    C_MAX.fetch_max(cap, Relaxed);
    C_SUM.fetch_add(cap as u64, Relaxed);
    Q_N.fetch_add(1, Relaxed);
}

/// Texto da sonda (e zera): "q_min=.. q_med=.. q_max=.. q_n=.." em us.
pub fn q_text() -> String {
    let n = Q_N.swap(0, Relaxed);
    let (mn, mx, sum) = (Q_MIN.swap(u32::MAX, Relaxed), Q_MAX.swap(0, Relaxed), Q_SUM.swap(0, Relaxed));
    let (pmn, pmx, psum) = (P_MIN.swap(u32::MAX, Relaxed), P_MAX.swap(0, Relaxed), P_SUM.swap(0, Relaxed));
    let (cmn, cmx, csum) = (C_MIN.swap(u32::MAX, Relaxed), C_MAX.swap(0, Relaxed), C_SUM.swap(0, Relaxed));
    // depois de `n N (us)` vem o que o bloqueio11 acrescentou (o leitor do rig le so os 7 primeiros numeros): entrada do kernel e acumulados de quadros tocados/silencio
    let (tocados, silencio) = (PLAYED.load(Relaxed), SILENT.load(Relaxed));
    if n == 0 {
        return format!("anel min 0 media 0 max 0 | fila_pcm min 0 media 0 max 0 | n 0 (us) | entrada_k min 0 media 0 max 0 (quadros) | tocados {tocados} silencio {silencio} (quadros acumulados)");
    }
    format!("anel min {mn} media {} max {mx} | fila_pcm min {pmn} media {} max {pmx} | n {n} (us) | entrada_k min {cmn} media {} max {cmx} (quadros) | tocados {tocados} silencio {silencio} (quadros acumulados)", sum / n as u64, psum / n as u64, csum / n as u64)
}

// Marcos da PARTIDA da baixa latencia (P0 do determinismo, docs/PLANO_DETERMINISMO_PROXIMO_CICLO.md, bloqueio11). Cada marco guarda UMA vez (o 1o instante em que
// acontece) o contador `cntpct` (o MESMO relogio que o rig le com `ticks()`), o nucleo e um valor. So `store` atomico: sem trava, sem espera, sem alocacao no caminho
// critico (a leitura e o texto ficam no syscall `audio_soak_text` op 26, fora dele). `set_latency` zera tudo: os marcos valem para a rodada que comeca ali.
//  0 set_latency chamado (nucleo = o de quem chamou)      1 a thread de audio viu `low` (v = us desde o ultimo sono do modo normal)
//  2 kpin_audio(true) retornou                            3 1a volta do laco ja fixada (antes de audio_service)
//  4 1o fill_late (v = quadros na fila PCM)               5 1a campainha com pacotes novos (v = pacotes no anel)
//  6 1o pcm_take que levou quadros (v = quadros)          7 1a volta do fill_late com fila PCM > 0 (v = quadros)
//  8 1a volta de audio_service concluida (v = 1 se fez algo) 9 o ultimo ksleep do modo normal da thread de audio (instante)
//  10 1o pacote de captura valido depois de set_latency (v = quadros)   11 1a conclusao de transferencia de SAIDA depois de set_latency (v = pacotes concluidos; NAO e reproducao pelo DAC)
//  12 sincronia: PRONTO_OUT (1a volta COMPLETA fixada no nucleo 3 na epoca aplicada)   13 sincronia: PRONTO_IN (1a captura valida depois de PRONTO_OUT)   14 sincronia: PRIME (o rig declarou silencio escrito e dreno feito)
pub const PARTIDA_N: usize = 15;
pub static PARTIDA_T: [core::sync::atomic::AtomicU64; PARTIDA_N] = [const { core::sync::atomic::AtomicU64::new(0) }; PARTIDA_N];
pub static PARTIDA_V: [AtomicU32; PARTIDA_N] = [const { AtomicU32::new(0) }; PARTIDA_N];
pub static PARTIDA_C: [AtomicU32; PARTIDA_N] = [const { AtomicU32::new(9) }; PARTIDA_N];
/// Instante do ultimo `ksleep` do modo normal da thread de audio (so escreve no modo normal; nao toca o laco de baixa latencia).
/// Voltas da thread de audio em que `audio_service` nao rodou porque `AUDIO_HOLD` estava ligado (motivo de a thread nao progredir); zera em `set_latency`.
pub static HOLD_VOLTAS: AtomicU32 = AtomicU32::new(0);
/// Instante (cntpct) em que a thread de audio entrou pela 1a vez no laco (nao zera em `set_latency`: e o do boot).
pub static THREAD_T0: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static SONO_T: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

#[inline]
pub fn partida_marca(i: usize, v: u32) {
    if PARTIDA_T[i].load(Relaxed) == 0 {
        PARTIDA_V[i].store(v, Relaxed);
        PARTIDA_C[i].store(crate::arch::core_id() as u32, Relaxed);
        PARTIDA_T[i].store(crate::arch::timer::counter().max(1), Relaxed);
    }
}

/// O intervalo que o `GAP_SKIP` engole (a 1a volta de `feed` depois de `set_latency`): fica registrado para ver se ele esconde o gap do regime C (us; 0 = nenhum).
pub static GAP_PULADO_US: AtomicU32 = AtomicU32::new(0);

// Medida da TRAVA da fila PCM (SpinLock<Pcm>), ligada so por `audio_soak_ctl(27, 1)` (rig `trava=mede`): espera para obter a trava e tempo de posse, em ticks do contador
// (1 tick = 1/cntfrq s), por lado: 0 = rig escrevendo (nucleo 2), 1 = thread USB levando quadros (`pcm_take`, nucleo 3), 2 = thread USB lendo `pcm_frames` (nucleo 3).
// Histograma em potencias de 2 (bucket b = [2^(b-1), 2^b) ticks) e maximo; sem alocacao, so `fetch_add`/`fetch_max`. Desligada: um `load` por chamada.
pub static TRAVA_ON: AtomicU32 = AtomicU32::new(0);
static TRAVA_H: [[AtomicU32; 16]; 6] = [const { [const { AtomicU32::new(0) }; 16] }; 6]; // indice lado*2 + (0 espera, 1 posse)
static TRAVA_MAX: [AtomicU32; 6] = [const { AtomicU32::new(0) }; 6];
pub fn trava_liga(on: bool) {
    for i in 0..6 {
        TRAVA_MAX[i].store(0, Relaxed);
        for b in TRAVA_H[i].iter() {
            b.store(0, Relaxed);
        }
    }
    TRAVA_ON.store(on as u32, Relaxed);
}
fn trava_reg(i: usize, t: u64) {
    let b = (64 - t.leading_zeros() as usize).min(15);
    TRAVA_H[i][b].fetch_add(1, Relaxed);
    TRAVA_MAX[i].fetch_max(t.min(u32::MAX as u64) as u32, Relaxed);
}
/// `PCM.lock` com a medida opcional da espera e da posse.
fn pcm_lock<R>(lado: usize, f: impl FnOnce(&mut Pcm) -> R) -> R {
    if TRAVA_ON.load(Relaxed) == 0 {
        return PCM.lock(f);
    }
    let t0 = crate::arch::timer::counter();
    let (mut t1, mut t2) = (0u64, 0u64);
    let r = PCM.lock(|p| {
        t1 = crate::arch::timer::counter();
        let r = f(p);
        t2 = crate::arch::timer::counter();
        r
    });
    trava_reg(lado * 2, t1.wrapping_sub(t0));
    trava_reg(lado * 2 + 1, t2.wrapping_sub(t1));
    r
}
fn trava_texto() -> String {
    let fq = crate::arch::timer::frequency().max(1);
    let ns = |t: u64| t * 1_000_000_000 / fq;
    let mut s = String::new();
    for lado in 0..3 {
        let mut part = format!(" trava_lado{lado}:");
        for (k, nome) in ["espera", "posse"].iter().enumerate() {
            let h = &TRAVA_H[lado * 2 + k];
            let n: u64 = h.iter().map(|x| x.load(Relaxed) as u64).sum();
            let mut acc = 0u64;
            let mut p99 = 0u64;
            for (b, x) in h.iter().enumerate() {
                acc += x.load(Relaxed) as u64;
                if n > 0 && acc * 100 >= n * 99 {
                    p99 = if b == 0 { 0 } else { 1u64 << b };
                    break;
                }
            }
            part.push_str(&format!(" {nome} n={n} max={}ns p99<={}ns", ns(TRAVA_MAX[lado * 2 + k].load(Relaxed) as u64), ns(p99)));
        }
        s.push_str(&part);
    }
    s
}

pub fn partida_zera() {
    GAP_PULADO_US.store(0, Relaxed);
    HOLD_VOLTAS.store(0, Relaxed);
    for i in 0..PARTIDA_N {
        PARTIDA_T[i].store(0, Relaxed);
        PARTIDA_V[i].store(0, Relaxed);
        PARTIDA_C[i].store(9, Relaxed);
    }
}

/// Texto `chave=valor` dos marcos (nao zera): `pN=cntpct,nucleo,valor` (cntpct 0 = o marco nao aconteceu) e `freq`.
pub fn partida_text() -> String {
    let mut s = format!("freq={} thread_t0={} hold_voltas={} gap_pulado_us={}", crate::arch::timer::frequency(), THREAD_T0.load(Relaxed), HOLD_VOLTAS.load(Relaxed), GAP_PULADO_US.load(Relaxed));
    for i in 0..PARTIDA_N {
        s.push_str(&format!(" p{i}={},{},{}", PARTIDA_T[i].load(Relaxed), PARTIDA_C[i].load(Relaxed), PARTIDA_V[i].load(Relaxed)));
    }
    if TRAVA_ON.load(Relaxed) != 0 {
        s.push_str(&trava_texto());
    }
    s
}

pub fn lead_packets() -> u32 {
    LEAD_PACKETS.load(Relaxed)
}

pub fn low_latency() -> bool {
    LOW_LAT.load(Relaxed) != 0
}

pub fn late() -> bool {
    LATE.load(Relaxed) != 0
}

/// Pacotes de adiantamento que `set_latency` efetivamente usa para `lead_us` (arredonda a 125 us e aplica o minimo do modo).
pub fn lead_packets_for(lead_us: u32, late: bool) -> u32 {
    (lead_us / 125).clamp(if late { 0 } else { 8 }, 464)
}

/// Liga (`lead_us` > 0: adiantamento da saida em microssegundos, de 1 a 58 ms) ou desliga (0) o modo
/// de baixa latencia.
pub fn set_latency(arg: u32) {
    partida_zera();
    partida_marca(0, arg);
    KEEP_TICK.store((arg & KEEP_TICK_FLAG != 0) as u32, Relaxed);
    // as estatisticas de intervalo da thread de audio valem para a rodada que comeca agora (o `audio info` as mostra)
    MAX_GAP_US.store(0, Relaxed);
    BIG_GAPS.store(0, Relaxed);
    GAPS_5MS.store(0, Relaxed);
    GAP_SKIP.store(1, Relaxed);
    let desliga = (arg & !(LATE_FLAG | KEEP_TICK_FLAG)) == 0 && arg & LATE_FLAG == 0;
    let epoca = SYNC_EPOCA.fetch_add(1, Relaxed).wrapping_add(1).max(1);
    if SYNC_MODE.load(Relaxed) & 2 != 0 && !desliga {
        // SINCRONIA 2->3 (fase H2): quem chama so ANOTA o pedido; a PROPRIA thread de audio aplica LEAD/LOW/LATE de uma vez, entre duas voltas
        // (`sync_aplica`), de modo que `lead_max`, `late()` e `low` de uma volta vem sempre do mesmo pedido (sem a corrida do `set_latency`).
        SYNC_REQ.store(((epoca as u64) << 32) | arg as u64, Release);
    } else {
        SYNC_REQ.store(0, Relaxed);
        set_latency_aplica(arg);
        SYNC_APLICADO.store(epoca, Release);
    }
}

/// Aplica de uma vez (LEAD, LOW, LATE e os contadores do modo tardio) o pedido de `set_latency`.
fn set_latency_aplica(arg: u32) {
    let lead_us = arg & !(LATE_FLAG | KEEP_TICK_FLAG);
    // `LATE_FLAG` com lead 0 = modo tardio com GUARDA 0 (o audio pode ir no 1o pacote ainda nao concluido, que o xHC talvez ja esteja
    // lendo); so `arg == 0` (sem a flag) desliga o modo de baixa latencia.
    if lead_us == 0 && arg & LATE_FLAG == 0 {
        LEAD_PACKETS.store(464, Relaxed);
        LOW_LAT.store(0, Relaxed);
        LATE.store(0, Relaxed);
    } else if arg & LATE_FLAG != 0 {
        // Tardio: a guarda pode ser pequena, ate 0 pacote (a fila fica cheia de silencio de qualquer jeito).
        LEAD_PACKETS.store((lead_us / 125).clamp(0, 464), Relaxed);
        LOW_LAT.store(1, Relaxed);
        LATE.store(1, Relaxed);
        LATE_JUMPS.store(0, Relaxed);
        LATE_MIN_DEPTH.store(u32::MAX, Relaxed);
        // P4: o registro de eventos vale para a rodada que comeca agora (o xHCI marca o inicio na 1a volta tardia)
        LATE_DONE.store(0, Relaxed);
        LATE_T0_US.store(0, Relaxed);
        JLOG_N.store(0, Relaxed);
        for b in JBINS.iter() {
            b.store(0, Relaxed);
        }
    } else {
        LEAD_PACKETS.store((lead_us / 125).clamp(8, 464), Relaxed);
        LOW_LAT.store(1, Relaxed);
        LATE.store(0, Relaxed);
    }
}

// ---------------------------------------------------------------------------------------------
// SINCRONIA de partida entre os nucleos 3 (thread USB) e 2 (rig) por FLAGS ATOMICOS (bloqueio12, bracos H1/H2/H; docs/PLANO_DETERMINISMO_PROXIMO_CICLO.md 15).
// Estados por EPOCA (cada `set_latency` abre uma epoca): INIT (rig: rt(true)) -> PREPARE (`set_latency` anota o pedido) -> APLICADO (a thread aplica o
// pedido entre duas voltas e zera o cursor do `fill_late`) -> PRONTO_OUT (1a volta COMPLETA fixada no nucleo 3) -> PRONTO_IN (1a captura valida depois
// disso) -> PRIME (o rig escreveu a folga de silencio e fez o dreno) -> RUN (laco). So `store(Release)` / `load(Acquire)`: nada de trava, de espera
// fixa ou de descarte no caminho critico; o rig e que ESPERA (so na inicializacao) pelo estado, e a thread USB so consome a PCM depois do PRIME.
// ---------------------------------------------------------------------------------------------
/// Bit 0 = 3->2 (o rig espera PRONTO_IN antes de comecar); bit 1 = 2->3 (pedido aplicado pela thread, PRONTO_OUT e PRIME). Posto pelo rig (op 28) antes de `set_latency`.
pub static SYNC_MODE: AtomicU32 = AtomicU32::new(0);
static SYNC_EPOCA: AtomicU32 = AtomicU32::new(0);
static SYNC_REQ: AtomicU64 = AtomicU64::new(0);
pub static SYNC_APLICADO: AtomicU32 = AtomicU32::new(0);
pub static SYNC_PRONTO_OUT: AtomicU32 = AtomicU32::new(0);
pub static SYNC_PRONTO_IN: AtomicU32 = AtomicU32::new(0);
pub static SYNC_PRIME: AtomicU32 = AtomicU32::new(0);
/// Pedido da thread ao `service()` do xHCI: zerar o cursor do `fill_late` (o cursor da rodada anterior ou de uma volta da corrida nao vale).
pub static CURSOR_RESET: AtomicU32 = AtomicU32::new(0);

/// Chamada pela thread de audio no TOPO de cada volta (so ela): aplica o pedido pendente de uma vez.
#[inline]
pub fn sync_aplica() {
    let r = SYNC_REQ.load(Relaxed);
    if r == 0 {
        return;
    }
    SYNC_REQ.store(0, Relaxed);
    set_latency_aplica(r as u32);
    CURSOR_RESET.store(1, Relaxed);
    SYNC_APLICADO.store((r >> 32) as u32, Release);
}

/// Chamada pela thread de audio depois de uma volta de `audio_service` ja FIXADA (modo de baixa latencia): publica PRONTO_OUT se o nucleo e o 3.
#[inline]
pub fn sync_pronto_out() {
    let ep = SYNC_APLICADO.load(Acquire);
    if ep != 0 && SYNC_PRONTO_OUT.load(Relaxed) != ep && crate::arch::core_id() == 3 {
        SYNC_PRONTO_OUT.store(ep, Release);
        partida_marca(12, 0);
    }
}

/// Chamada por `on_cap` a cada pacote de captura valido: publica PRONTO_IN na 1a captura depois de PRONTO_OUT.
#[inline]
pub fn sync_pronto_in() {
    let ep = SYNC_APLICADO.load(Relaxed);
    if SYNC_PRONTO_OUT.load(Acquire) == ep && SYNC_PRONTO_IN.load(Relaxed) != ep && ep != 0 {
        SYNC_PRONTO_IN.store(ep, Release);
        partida_marca(13, 0);
    }
}

/// O rig declara PRIME (silencio escrito e dreno feito): a thread USB passa a consumir a PCM.
pub fn sync_prime() {
    let ep = SYNC_APLICADO.load(Acquire);
    SYNC_PRIME.store(ep, Release);
    partida_marca(14, 0);
}

/// A thread USB deve ignorar a PCM (nao levar quadros) enquanto a sincronia 2->3 esta ligada e o PRIME desta epoca ainda nao veio.
#[inline]
pub fn sync_pcm_fechada() -> bool {
    SYNC_MODE.load(Relaxed) & 2 != 0 && SYNC_PRIME.load(Acquire) != SYNC_APLICADO.load(Relaxed)
}

/// Estado para o rig (op 29): epoca | aplicado << 16 | pronto_out << 32 | pronto_in << 48 | prime (bit 63 e prime == aplicado).
pub fn sync_estado() -> u64 {
    let ep = SYNC_EPOCA.load(Relaxed) as u64 & 0xFFFF;
    let ap = SYNC_APLICADO.load(Acquire) as u64 & 0xFFFF;
    let po = SYNC_PRONTO_OUT.load(Acquire) as u64 & 0xFFFF;
    let pi = SYNC_PRONTO_IN.load(Acquire) as u64 & 0x7FFF;
    ep | ap << 16 | po << 32 | pi << 48 | ((SYNC_PRIME.load(Relaxed) == SYNC_APLICADO.load(Relaxed)) as u64) << 63
}
pub static MAX_GAP_US: AtomicU32 = AtomicU32::new(0);
pub static BIG_GAPS: AtomicU32 = AtomicU32::new(0);
/// Voltas da thread de audio que passaram de 5 ms (parada real da thread; o fluxo continuo nao deveria ter nenhuma).
pub static GAPS_5MS: AtomicU32 = AtomicU32::new(0);
/// Os ultimos 16 intervalos > 5 ms da thread de audio: (instante em ms desde o boot << 32) | tamanho em us. Para ver se coincidem
/// com a troca de passo da medida, com um `println` do programa ou com outra coisa (docs/AUDIO.md §17).
pub static GAP_EVENTS: [core::sync::atomic::AtomicU64; 16] = [const { core::sync::atomic::AtomicU64::new(0) }; 16];
pub static GAP_EVENT_N: AtomicU32 = AtomicU32::new(0);
/// Ao trocar o modo (`set_latency`) a thread estava dormindo no modo normal (ksleep de ate 10 ms): a PRIMEIRA volta depois da
/// troca nao conta como intervalo (era um artefato de 12 a 49 ms nos resultados).
pub static GAP_SKIP: AtomicU32 = AtomicU32::new(0);
/// Endereco do registrador MFINDEX do xHCI (indice do microquadro, 14 bits, +1 a cada 125 us): serve para alinhar a escrita do clique
/// ao inicio de um microquadro na medida (docs/AUDIO.md §22).
/// Pedido de REINICIO do fluxo (o `rig soak_inicios` o faz pelo syscall `audio_soak` op 9): a thread USB faz o reset REAL da porta da
/// interface de audio, desfaz o fluxo e o liga de novo pelo mesmo caminho do boot (docs/AUDIO.md §25). Contadores do resultado.
/// Instrumentacao do INICIO do fluxo (docs/AUDIO.md §25.6): MFINDEX (14 bits, +1 por 125 us) nos toques de campainha da captura e da saida,
/// ocupacao das filas do host nesse instante, posicao do anel de eventos, feedback inicial e MFINDEX do primeiro evento de cada fluxo.
pub const ST_MF_CAP_DB: usize = 0;
pub const ST_MF_OUT_DB: usize = 1;
pub const ST_OUT_Q: usize = 2;
pub const ST_CAP_PEND: usize = 3;
pub const ST_EV_POS: usize = 4;
pub const ST_FB0: usize = 5;
pub const ST_FB_FIRST: usize = 6;
pub const ST_MF_FB_EV1: usize = 7;
pub const ST_MF_OUT_EV1: usize = 8;
pub const ST_MF_CAP_EV1: usize = 9;
/// Bits: 1 = campainha da saida registrada, 2 = 1o evento da saida, 4 = 1o evento da captura, 8 = 1o feedback.
pub const ST_FLAGS: usize = 10;
pub static START_INFO: [AtomicU32; 11] = [const { AtomicU32::new(0) }; 11];
/// Carimbos de TEMPO do inicio do fluxo (docs/transport 7.9, fase fina; so leitura, sem efeito no fluxo): contador arquitetural (48 bits) | MFINDEX << 48.
/// Indices: 0 campainha do feedback, 1 da captura, 2 da saida, 3 1o evento do feedback, 4 da captura, 5 da saida. `ST_TF` = quais ja foram gravados.
pub static ST_T: [core::sync::atomic::AtomicU64; 6] = [const { core::sync::atomic::AtomicU64::new(0) }; 6];
pub static ST_TF: AtomicU32 = AtomicU32::new(0);
fn st_pack() -> u64 {
    (crate::arch::timer::counter() & 0xFFFF_FFFF_FFFF) | (mfindex() as u64) << 48
}
/// Grava o carimbo `i` (sempre).
pub fn st_t(i: usize) {
    ST_T[i].store(st_pack(), Relaxed);
    ST_TF.fetch_or(1 << i, Relaxed);
}
/// Grava o carimbo `i` so na primeira vez depois do `start()`.
pub fn st_t_once(i: usize) {
    if ST_TF.fetch_or(1 << i, Relaxed) & (1 << i) == 0 {
        ST_T[i].store(st_pack(), Relaxed);
    }
}
/// Estado do xHC e dos aneis, no INICIO do fluxo (`ini_*`, gravado em `start()`) e ao vivo (`ag_*`, regravado a cada ~1024 voltas da
/// thread de audio). Estados de endpoint: 0 desabilitado, 1 rodando, 2 parado, 3 erro, 4 parado (com TD). Docs/AUDIO.md §26.2.
pub const DG_INI_EP: usize = 0; // +0 saida, +1 feedback, +2 captura
pub const DG_INI_EV_POS: usize = 3;
pub const DG_INI_EV_CYC: usize = 4;
pub const DG_INI_RING: usize = 5; // +0..5: enqueue/ciclo da saida, feedback, captura
pub const DG_AG_EP: usize = 11; // +0 saida, +1 feedback, +2 captura
pub const DG_AG_EV_POS: usize = 14;
pub const DG_AG_EV_CYC: usize = 15;
pub const DG_AG_PUSHED: usize = 16;
pub const DG_AG_DONE: usize = 17;
pub const DG_AG_SLOT: usize = 18;
pub static DIAG: [AtomicU32; 19] = [const { AtomicU32::new(0) }; 19];
pub fn dg_set(i: usize, v: u32) {
    DIAG[i].store(v, Relaxed);
}
/// Dono (grupo do processo) do modo de audio (baixa latencia/tardio/soak): `owner_gone` desfaz tudo se ele morrer (Ctrl+C, kill).
pub static AUDIO_OWNER: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub fn set_owner(group: u64) {
    AUDIO_OWNER.store(group, Relaxed);
}
/// O processo `group` morreu: se era o dono do modo de audio, volta ao modo normal (atomos so: chamada com a trava do escalonador presa).
/// A thread de audio do kernel destrava o core 3 e religa o tick sozinha quando `low_latency()` vira falso.
pub fn owner_gone(group: u64) {
    if group != 0 && AUDIO_OWNER.load(Relaxed) == group {
        AUDIO_OWNER.store(0, Relaxed);
        set_latency(0);
        super::audio_soak::stop();
        super::audio_soak::set_continuous(false);
        super::audio_soak::set_align(false);
        super::audio_soak::set_malha(false);
    }
}
pub fn st_set(i: usize, v: u32) {
    START_INFO[i].store(v, Relaxed);
}
/// Registra `v` em `i` so se o bit `bit` de ST_FLAGS ainda nao estava ligado (primeira vez).
pub fn st_once(bit: u32, i: usize, v: u32) {
    if START_INFO[ST_FLAGS].fetch_or(bit, Relaxed) & bit == 0 {
        START_INFO[i].store(v, Relaxed);
    }
}
pub static RESTART_REQ: AtomicU32 = AtomicU32::new(0);
/// Experimento: o reinicio leve tambem reprograma o anel de eventos 1 (posicao 0, ciclo 1). Op 9 com arg 2.
/// Experimento B: depois do SET_INTERFACE, toca a campainha de cada endpoint com o anel vazio (Stopped -> Running, como apos o Configure Endpoint do 1o inicio).
pub static KICK_EP: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub static RESET_EV: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub static RESTART_OK: AtomicU32 = AtomicU32::new(0);
pub static RESTART_FAIL: AtomicU32 = AtomicU32::new(0);
/// Duracao (ms) do ultimo reinicio.
/// Etapa do reinicio em curso: 1 desfazendo, 2 reset da porta, 3 enumerando/setup, 4 pronto, 0 nenhum (aparece no `rig inicios` se travar).
pub static RESTART_STEP: AtomicU32 = AtomicU32::new(0);
/// Quanto a poll_thread esperou (us) desde o pedido ate pegar a trava do audio no ultimo reinicio.
pub static RESTART_WAIT_US: AtomicU32 = AtomicU32::new(0);
pub static RESTART_MS: AtomicU32 = AtomicU32::new(0);
pub static MFINDEX_ADDR: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

pub fn mfindex() -> u32 {
    let a = MFINDEX_ADDR.load(Relaxed);
    if a == 0 {
        0
    } else {
        unsafe { core::ptr::read_volatile(a as *const u32) & 0x3FFF }
    }
}
/// Instante (contador arquitetural) do ultimo pacote de captura tratado: a medida dentro da thread de audio o le (`audio_soak`).
pub static CAP_LAST_PUSH: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Controlador e porta onde a interface de audio esta ("xhci0@0x1f00200000 porta 2"), para o `audio info` e o `rig portas`.
pub static PLACE: crate::sync::SpinLock<String> = crate::sync::SpinLock::new(String::new());

/// Coloca quadros estereo (L, R, L, R...) na fila. Devolve quantos QUADROS coube.
pub fn pcm_write(src: &[i32]) -> usize {
    #[cfg(feature = "exp_ablacao")]
    if EXP_SPSC.load(Relaxed) != 0 {
        let n = EXP_Q.write(src);
        PCM_IN_TOT.fetch_add((n / 2) as u64, Relaxed);
        return n / 2;
    }
    pcm_lock(0, |p| {
        let cap = PCM_FRAMES * 2;
        if p.buf.is_empty() {
            p.buf = alloc::vec![0; cap];
        }
        let n = (src.len() / 2 * 2).min(cap - p.fill);
        for &v in &src[..n] {
            p.buf[p.w] = v;
            p.w = (p.w + 1) % cap;
        }
        p.fill += n;
        PCM_IN_TOT.fetch_add((n / 2) as u64, Relaxed);
        n / 2
    })
}

/// EXPERIMENTAL (feature `exp_ablacao`; plano de bloqueios, fase 2): interruptores em tempo de execucao, zerados no boot. Reverter = nao compilar a feature.
#[cfg(feature = "exp_ablacao")]
pub static EXP_Q_OFF: AtomicU32 = AtomicU32::new(0); // 1 = `q_probe` nao faz nada
#[cfg(feature = "exp_ablacao")]
pub static EXP_SPSC: AtomicU32 = AtomicU32::new(0); // 1 = a fila PCM e a SPSC sem trava (no lugar da com SpinLock)
#[cfg(feature = "exp_ablacao")]
static EXP_Q: super::pcm_spsc::Spsc = super::pcm_spsc::Spsc::new();
#[cfg(feature = "exp_ablacao")]
pub static EXP_SELFTEST: AtomicU32 = AtomicU32::new(u32::MAX); // u32::MAX = nao rodou; senao, quantas amostras erradas

/// `mascara`: bit 0 = desliga `q_probe`; bit 1 = fila PCM SPSC. Esvazia as DUAS filas (so chamar com o fluxo parado).
#[cfg(feature = "exp_ablacao")]
pub fn exp_set(mascara: u32) {
    EXP_Q_OFF.store(mascara & 1, Relaxed);
    EXP_Q.reset();
    PCM.lock(|p| {
        p.r = 0;
        p.w = 0;
        p.fill = 0;
    });
    EXP_SPSC.store((mascara >> 1) & 1, Relaxed);
}

/// Autoteste (QEMU, uma thread so): rampa pela fila SPSC e volta; conta amostras erradas, incluindo a volta do indice na capacidade.
#[cfg(feature = "exp_ablacao")]
pub fn exp_selftest() {
    let antes = EXP_SPSC.load(Relaxed);
    EXP_Q.reset();
    EXP_SPSC.store(1, Relaxed);
    let mut erros = 0u32;
    let mut proximo = 0i32;
    let mut esperado = 0i32;
    for volta in 0..400usize {
        let n = 2 * (1 + volta % 97);
        let src: Vec<i32> = (0..n).map(|k| proximo + k as i32).collect();
        let aceitas = pcm_write(&src) * 2;
        proximo += aceitas as i32;
        let mut dst = alloc::vec![0i32; 2 * (1 + (volta * 7) % 89)];
        pcm_take(&mut dst);
        let reais = (dst.len()).min((proximo - esperado) as usize);
        for d in &dst[..reais] {
            if *d != esperado {
                erros += 1;
            }
            esperado += 1;
        }
    }
    EXP_SPSC.store(antes, Relaxed);
    EXP_Q.reset();
    EXP_SELFTEST.store(erros, Relaxed);
}

#[cfg(feature = "exp_ablacao")]
pub fn exp_text() -> String {
    let st = EXP_SELFTEST.load(Relaxed);
    format!("  exp_ablacao (EXPERIMENTAL): q_probe_off {} pcm_spsc {} selftest {}\n", EXP_Q_OFF.load(Relaxed), EXP_SPSC.load(Relaxed), if st == u32::MAX { String::from("nao rodou") } else { format!("{st} erros") })
}

/// Quadros postos na fila PCM / tirados dela / silencio inventado por falta de dados, desde o boot (integridade e traco do P2).
pub static PCM_IN_TOT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static PCM_OUT_TOT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static PCM_SIL_TOT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Quadros da captura que o leitor do app PERDEU porque ficou para tras (o `cap_read` pula para os mais novos).
pub static CAP_PULO: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Tira `dst.len()` amostras (pares L/R) da fila; o que faltar vira silencio.
pub fn pcm_take(dst: &mut [i32]) {
    #[cfg(feature = "exp_ablacao")]
    if EXP_SPSC.load(Relaxed) != 0 {
        let n = EXP_Q.take(dst);
        PLAYED.fetch_add((n / 2) as u32, Relaxed);
        SILENT.fetch_add(((dst.len() - n) / 2) as u32, Relaxed);
        PCM_OUT_TOT.fetch_add((n / 2) as u64, Relaxed);
        PCM_SIL_TOT.fetch_add(((dst.len() - n) / 2) as u64, Relaxed);
        return;
    }
    pcm_lock(1, |p| {
        let cap = PCM_FRAMES * 2;
        let n = dst.len().min(p.fill);
        for d in dst[..n].iter_mut() {
            *d = p.buf[p.r];
            p.r = (p.r + 1) % cap;
        }
        p.fill -= n;
        for d in dst[n..].iter_mut() {
            *d = 0;
        }
        if n > 0 {
            partida_marca(6, (n / 2) as u32); // so um load quando o marco ja foi tomado
        }
        PLAYED.fetch_add((n / 2) as u32, Relaxed);
        SILENT.fetch_add(((dst.len() - n) / 2) as u32, Relaxed);
        PCM_OUT_TOT.fetch_add((n / 2) as u64, Relaxed);
        PCM_SIL_TOT.fetch_add(((dst.len() - n) / 2) as u64, Relaxed);
    })
}

/// Quadros esperando na fila.
pub fn pcm_frames() -> usize {
    #[cfg(feature = "exp_ablacao")]
    if EXP_SPSC.load(Relaxed) != 0 {
        return EXP_Q.fill() / 2;
    }
    pcm_lock(2, |p| p.fill / 2)
}

/// Quadros que ainda cabem na fila.
pub fn pcm_free() -> usize {
    #[cfg(feature = "exp_ablacao")]
    if EXP_SPSC.load(Relaxed) != 0 {
        return PCM_FRAMES - EXP_Q.fill() / 2;
    }
    PCM.lock(|p| PCM_FRAMES - p.fill / 2)
}

/// Texto de estado (syscall `audio_info`).
pub fn status() -> String {
    if ACTIVE.load(Relaxed) == 0 {
        return String::from("audio: nenhuma interface de saida ativa (ligue a Quantum e veja 'lsusb')\n");
    }
    let fb = FB_VALUE.load(Relaxed);
    let mut s = format!(
        "audio: saida ativa a {} Hz, {}\n  quadros tocados {}, de silencio {} (fila vazia)\n  fila: {} quadros livres\n  feedback: {} leituras, ultimo {}.{:03} amostras/microquadro ({} Hz)\n  eventos {}, erros {} (ultimo codigo {}), underruns {}, adiantamento {} pacotes\n  thread USB: maior intervalo entre voltas {} us, voltas acima de 20 ms: {}, acima de 5 ms: {}\n",
        RATE.load(Relaxed),
        if low_latency() { format!("BAIXA LATENCIA{} (adiantamento {} us)", if late() { " TARDIA" } else { "" }, lead_packets() * 125) } else { String::from("modo normal (58 ms)") },
        PLAYED.load(Relaxed),
        SILENT.load(Relaxed),
        pcm_free(),
        FB_EVENTS.load(Relaxed),
        fb >> 16,
        ((fb & 0xFFFF) as u64 * 1000 >> 16),
        (fb as u64 * 8000) >> 16,
        EVENTS.load(Relaxed),
        ERRORS.load(Relaxed),
        LAST_CC.load(Relaxed),
        UNDERRUN.load(Relaxed),
        LEAD.load(Relaxed),
        MAX_GAP_US.load(Relaxed),
        BIG_GAPS.load(Relaxed),
        GAPS_5MS.load(Relaxed),
    );
    s.push_str(&format!("  taxas aceitas pelo clock: {}\n", rates_text()));
    let ne = GAP_EVENT_N.load(Relaxed) as usize;
    if ne > 0 {
        s.push_str("  gaps>5ms (ms_desde_boot:gap_us):");
        for k in ne.saturating_sub(16)..ne {
            let e = GAP_EVENTS[k % 16].load(Relaxed);
            s.push_str(&format!(" {}:{}", e >> 32, e & 0xFFFF_FFFF));
        }
        s.push('\n');
    }
    let place = PLACE.lock(|p| p.clone());
    if !place.is_empty() {
        s.push_str(&format!("  controlador: {place}
"));
    }
    let md = LATE_MIN_DEPTH.load(Relaxed);
    if md != u32::MAX {
        s.push_str(&format!("  tardio (ultima vez): fila minima {md} pacotes, pulos da janela {}
", LATE_JUMPS.load(Relaxed)));
    }
    s.push_str(&capture_status());
    s
}

// ---------------------------------------------------------------------------------------------
// Captura (entrada): interface de streaming UAC2 com endpoint isocrono IN de dados.
// ---------------------------------------------------------------------------------------------

/// Uma interface de streaming UAC2 de ENTRADA (aparelho -> host).
#[derive(Clone, Copy, Debug)]
pub struct Capture {
    pub iface: u8,
    pub alt: u8,
    pub channels: u8,
    pub subslot: u8,
    pub in_ep: u8,
    pub in_mps: u32,
    pub in_ival: u8,
    pub fmt_ok: bool,
}

/// Procura a alternativa de captura: isocrona IN de dados (ou com feedback implicito), PCM de 4 B.
pub fn find_capture(cfg: &[u8]) -> Option<Capture> {
    let mut cur: Option<Capture> = None;
    let mut good: Option<Capture> = None;
    let mut sub = 0u8;
    let mut i = 0;
    let ok = |c: &Capture| c.in_ep != 0 && c.subslot == 4 && c.channels > 0 && c.fmt_ok && c.in_ival == 1;
    while i + 1 < cfg.len() {
        let len = cfg[i] as usize;
        if len < 2 || i + len > cfg.len() {
            break;
        }
        let d = &cfg[i..i + len];
        match d[1] {
            4 if len >= 9 => {
                if let Some(c) = cur.take() {
                    if ok(&c) && good.is_none() {
                        good = Some(c);
                    }
                }
                sub = if d[5] == 1 { d[6] } else { 0 };
                if sub == 2 && d[7] == 0x20 && d[3] != 0 {
                    cur = Some(Capture { iface: d[2], alt: d[3], channels: 0, subslot: 0, in_ep: 0, in_mps: 0, in_ival: 0, fmt_ok: false });
                }
            }
            0x24 if sub == 2 && len >= 6 => {
                if let Some(c) = cur.as_mut() {
                    match d[2] {
                        1 if len >= 11 => {
                            c.channels = d[10];
                            c.fmt_ok = d[5] == 1 && u32le(d, 6) & 1 == 1;
                        }
                        2 => c.subslot = d[4],
                        _ => {}
                    }
                }
            }
            5 if sub == 2 && len >= 7 => {
                if let Some(c) = cur.as_mut() {
                    let (addr, attr) = (d[2], d[3]);
                    // IN isocrono que nao seja endpoint de feedback explicito (usage 1).
                    if attr & 3 == 1 && addr & 0x80 != 0 && (attr >> 4) & 3 != 1 && c.in_ep == 0 {
                        (c.in_ep, c.in_mps, c.in_ival) = ((addr), (u16le(d, 4) & 0x7FF) as u32, d[6]);
                    }
                }
            }
            _ => {}
        }
        i += len;
    }
    if let Some(c) = cur.take() {
        if ok(&c) && good.is_none() {
            good = Some(c);
        }
    }
    good
}

/// Contadores por pacote (Core fase 1, docs/CORE_CONTADORES_PROPOSTA.md; ok do usuario 2026-12-05 12:27). Acumulados desde o boot,
/// nunca zerados (quem le faz o delta): so incrementos atomicos nos pontos em que o evento ja e tratado, sem tocar anel, buffer ou
/// agendamento. IN: concluidos com sucesso/curto, com erro, missed service (cc 23), overrun (cc 15) e ESPERADOS (microquadros
/// decorridos pelo MFINDEX entre eventos IN, com volta de 14 bits; o 1o evento depois de (re)iniciar a captura so marca a referencia).
/// OUT: submetidos (TDs postos no anel), concluidos (avanco do `done`), com erro, missed service e underrun (cc 14).
pub static PK_IN_OK: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static PK_IN_ERR: AtomicU32 = AtomicU32::new(0);
pub static PK_IN_MISS: AtomicU32 = AtomicU32::new(0);
pub static PK_IN_OVR: AtomicU32 = AtomicU32::new(0);
pub static PK_IN_ESP: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static PK_IN_MF: AtomicU32 = AtomicU32::new(u32::MAX);
pub static PK_OUT_SUB: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static PK_OUT_DONE: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static PK_OUT_ERR: AtomicU32 = AtomicU32::new(0);
pub static PK_OUT_MISS: AtomicU32 = AtomicU32::new(0);
pub static PK_OUT_UND: AtomicU32 = AtomicU32::new(0);
/// Evento IN concluido: conta pelo codigo e soma os microquadros decorridos desde o evento IN anterior.
pub fn pk_in(cc: u32) {
    match cc {
        1 | 13 => PK_IN_OK.fetch_add(1, Relaxed),
        _ => {
            PK_IN_ERR.fetch_add(1, Relaxed);
            if cc == 23 {
                PK_IN_MISS.fetch_add(1, Relaxed);
            } else if cc == 15 {
                PK_IN_OVR.fetch_add(1, Relaxed);
            }
            0
        }
    };
    let mf = mfindex();
    let ant = PK_IN_MF.swap(mf, Relaxed);
    if ant != u32::MAX {
        PK_IN_ESP.fetch_add((mf.wrapping_sub(ant) & 0x3FFF) as u64, Relaxed);
    }
}
/// Evento OUT: conta erros pelo codigo; `feitos` = quanto o `done` avancou neste evento.
pub fn pk_out(cc: u32, feitos: u64) {
    PK_OUT_DONE.fetch_add(feitos, Relaxed);
    if !matches!(cc, 1 | 13) {
        PK_OUT_ERR.fetch_add(1, Relaxed);
        if cc == 23 {
            PK_OUT_MISS.fetch_add(1, Relaxed);
        } else if cc == 14 {
            PK_OUT_UND.fetch_add(1, Relaxed);
        }
    }
}
/// Captura (re)iniciada: o proximo evento IN so marca a referencia do MFINDEX (sem contar a pausa como pacotes faltando).
pub fn pk_reinicio() {
    PK_IN_MF.store(u32::MAX, Relaxed);
}
/// Texto acumulado (nao zera; o rig faz o delta antes/depois do passo): syscall audio_soak_text op 22.
pub fn pkt_text() -> String {
    format!(
        "IN ok {} erro {} missed {} overrun {} esperados {} | OUT submetidos {} concluidos {} erro {} missed {} underrun {} | mf {}",
        PK_IN_OK.load(Relaxed), PK_IN_ERR.load(Relaxed), PK_IN_MISS.load(Relaxed), PK_IN_OVR.load(Relaxed), PK_IN_ESP.load(Relaxed),
        PK_OUT_SUB.load(Relaxed), PK_OUT_DONE.load(Relaxed), PK_OUT_ERR.load(Relaxed), PK_OUT_MISS.load(Relaxed), PK_OUT_UND.load(Relaxed),
        mfindex()
    )
}

/// Estatisticas da captura.
pub static CAP_PACKETS: AtomicU32 = AtomicU32::new(0);
pub static CAP_LAST_LEN: AtomicU32 = AtomicU32::new(0);
pub static CAP_ACTIVE: AtomicU32 = AtomicU32::new(0);
/// Diagnostico por taxa (docs/BACKLOG_CANAIS.md 6): tamanho dos pacotes IN (B), pacotes IN vazios, quadros por pacote OUT, GET_CUR e
/// CS_CLOCK_VALID lidos ao abrir o fluxo. `diag_text` le e zera as faixas.
pub static CAP_LEN_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
pub static CAP_LEN_MAX: AtomicU32 = AtomicU32::new(0);
pub static CAP_ZERO: AtomicU32 = AtomicU32::new(0);
pub static OUT_N_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
pub static OUT_N_MAX: AtomicU32 = AtomicU32::new(0);
pub static CLOCK_GOT: AtomicU32 = AtomicU32::new(0);
pub static CLOCK_VALID: AtomicU32 = AtomicU32::new(0xFE);
pub static CAP_CH: AtomicU32 = AtomicU32::new(0); /// pico por canal SO para a DIAG (o `audio info` zera o PEAK_IN a cada leitura)
pub static PEAK_DG: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];
/// Histogramas para a DIAG (docs/DSP_BLOCO_VARIAVEL.md, P1): quadros por pacote IN recebido e por pacote OUT enfileirado (indice = quadros,
/// 31 = 31 ou mais), e o feedback (16.16) min/max/soma/leituras. Zerados a cada DIAG.
pub static CAP_HIST: [AtomicU32; 32] = [const { AtomicU32::new(0) }; 32];
pub static OUT_HIST: [AtomicU32; 32] = [const { AtomicU32::new(0) }; 32];
pub static FB_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
pub static FB_MAX: AtomicU32 = AtomicU32::new(0);
pub static FB_SUM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static FB_N: AtomicU32 = AtomicU32::new(0);
pub fn fb_stat(v: u32) {
    FB_MIN.fetch_min(v, Relaxed);
    FB_MAX.fetch_max(v, Relaxed);
    FB_SUM.fetch_add(v as u64, Relaxed);
    FB_N.fetch_add(1, Relaxed);
}
/// "q:contagem" dos indices nao vazios (e zera).
fn hist_text(h: &[AtomicU32; 32]) -> String {
    let mut s = String::new();
    for (q, c) in h.iter().enumerate() {
        let n = c.swap(0, Relaxed);
        if n > 0 {
            s.push_str(&format!("{}{q}:{n}", if s.is_empty() { "" } else { " " }));
        }
    }
    if s.is_empty() { String::from("N/A") } else { s }
}
fn fb_txt(v: u64) -> String {
    format!("{}.{:03}", v >> 16, ((v & 0xFFFF) * 1000) >> 16)
}
/// Taxa pedida em tempo de execucao (syscall audio_soak_ctl op 17; 0 = padrao 48 kHz). Vale no proximo `setup_audio`, ou seja, depois de
/// um reinicio COMPLETO do fluxo (op 9 arg 1: reset da porta + enumeracao). Um boot novo sempre volta a 0 (48 kHz).
pub static WANT_RATE: AtomicU32 = AtomicU32::new(0);

/// Uma linha de diagnostico do fluxo (le e zera faixas e picos): pacotes IN (tamanho min/max em B e em quadros de `ch_in` canais),
/// vazios, quadros por pacote OUT, feedback, erros/ultimo codigo, underruns, clock e pico por canal.
pub fn diag_text() -> String {
    let ch_in = CAP_CH.load(Relaxed);
    let (lmin, lmax) = (CAP_LEN_MIN.swap(u32::MAX, Relaxed), CAP_LEN_MAX.swap(0, Relaxed));
    let (omin, omax) = (OUT_N_MIN.swap(u32::MAX, Relaxed), OUT_N_MAX.swap(0, Relaxed));
    let fb = FB_VALUE.load(Relaxed);
    let q = |b: u32| if b == u32::MAX { String::from("N/A") } else { format!("{b} B = {} quadros", b / (4 * ch_in.max(1))) };
    let mut s = format!(
        "taxa {} Hz (GET_CUR {}, clock valido {}); IN: {} pacotes, tamanho min {} max {}, vazios {}; OUT: quadros por pacote min {} max {}; feedback {} leituras, ultimo {}.{:03} amostras/microquadro; tocados {} silencio {}; erros {} (ultimo codigo {}), underruns {}; pico por canal:",
        RATE.load(Relaxed),
        CLOCK_GOT.load(Relaxed),
        match CLOCK_VALID.load(Relaxed) { 0 => "NAO", 1 => "sim", 0xFE => "N/A", _ => "sem resposta" },
        CAP_PACKETS.load(Relaxed),
        q(lmin),
        q(lmax),
        CAP_ZERO.swap(0, Relaxed),
        if omin == u32::MAX { String::from("N/A") } else { format!("{omin}") },
        if omax == 0 { String::from("N/A") } else { format!("{omax}") },
        FB_EVENTS.load(Relaxed),
        fb >> 16,
        ((fb & 0xFFFF) as u64 * 1000 >> 16),
        PLAYED.load(Relaxed),
        SILENT.load(Relaxed),
        ERRORS.load(Relaxed),
        LAST_CC.load(Relaxed),
        UNDERRUN.load(Relaxed),
    );
    // pico desde a ultima DIAG (inclui os cliques do intervalo), em amostra de 24 bits e em % do fundo de escala com 1 casa
    for (c, p) in PEAK_DG.iter().take(6).enumerate() {
        let v = p.swap(0, Relaxed) as u64;
        s.push_str(&format!(" c{}={} ({}.{}%)", c + 1, v, v * 100 / 8_388_607, (v * 1000 / 8_388_607) % 10));
    }
    // distribuicao de quadros por pacote, feedback e o modo tardio (desde a DIAG anterior)
    s.push_str(&format!("; hist IN quadros:pacotes {}; hist OUT quadros:pacotes {}", hist_text(&CAP_HIST), hist_text(&OUT_HIST)));
    let (fmin, fmax, fsum, fnn) = (FB_MIN.swap(u32::MAX, Relaxed), FB_MAX.swap(0, Relaxed), FB_SUM.swap(0, Relaxed), FB_N.swap(0, Relaxed));
    if fnn == 0 {
        s.push_str("; feedback N/A");
    } else {
        s.push_str(&format!("; feedback min {} media {} max {} ({fnn} leituras)", fb_txt(fmin as u64), fb_txt(fsum / fnn as u64), fb_txt(fmax as u64)));
    }
    // valores da ULTIMA rodada no modo tardio (zerados quando o tardio e ligado; o programa ja pode ter voltado ao modo normal)
    let md = LATE_MIN_DEPTH.load(Relaxed);
    s.push_str(&format!(
        "; ultima rodada tardia: fila minima {} pacotes, pulos da janela {} (modo agora: {})",
        if md == u32::MAX { String::from("N/A") } else { format!("{md}") },
        LATE_JUMPS.load(Relaxed),
        if late() { "tardio" } else if low_latency() { "atual" } else { "normal" }
    ));
    s.push_str("; ");
    s.push_str(&jlog_text());
    s
}
/// Pico (valor absoluto de 24 bits) por canal desde o ultimo `audio info`.
pub static PEAK_IN: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];

/// Linha de texto da entrada (le e zera os picos).
pub fn capture_status() -> String {
    if CAP_ACTIVE.load(Relaxed) == 0 {
        return String::from("  entrada: desligada\n");
    }
    let mut s = format!("  entrada: {} pacotes (ultimo {} B), pico por canal:", CAP_PACKETS.load(Relaxed), CAP_LAST_LEN.load(Relaxed));
    for (c, p) in PEAK_IN.iter().take(6).enumerate() {
        let v = p.swap(0, Relaxed) as u64;
        s.push_str(&format!(" c{}={}%", c + 1, v * 100 / 8_388_607));
    }
    s.push('\n');
    s
}

// ---------------------------------------------------------------------------------------------
// Amostras da captura para os programas (osciloscópio, analisador de espectro, afinador).
// ---------------------------------------------------------------------------------------------

use core::sync::atomic::AtomicI32;

/// Quadros (L, R) guardados: ~340 ms a 48 kHz. Quem lê devagar perde as amostras mais antigas.
pub const CAP_FRAMES: usize = 16384;
static CAP_RING: [AtomicI32; CAP_FRAMES * 2] = [const { AtomicI32::new(0) }; CAP_FRAMES * 2];
/// Quadros escritos / lidos desde o boot (módulo 2^32). Um escritor (a interrupção do xHCI) e um leitor.
static CAP_WR: AtomicU32 = AtomicU32::new(0);
static CAP_RD: AtomicU32 = AtomicU32::new(0);

/// A interrupção da captura entrega um quadro (valores de 24 bits com sinal; `r` = `l` se mono).
pub fn cap_push(l: i32, r: i32) {
    let w = CAP_WR.load(Relaxed);
    let i = (w as usize % CAP_FRAMES) * 2;
    CAP_RING[i].store(l, Relaxed);
    CAP_RING[i + 1].store(r, Relaxed);
    CAP_WR.store(w.wrapping_add(1), Release);
}

// ---------------------------------------------------------------------------------------------
// DISPARO 3->2 no REGIME (bloqueio12, bracos HW/HL; PRIMEIRA implementacao experimental, polling mantido como controle nos outros bracos).
// `ESP_MODO`: 0 = o rig gira lendo (hoje); 1 = WFE + SEV (a thread USB publica o lote -> `dsb ish` -> `sev`; o rig dorme em WFE no nucleo 2);
// 2 = LDAXR + WFE sem SEV (a escrita da thread em CAP_WR limpa o monitor exclusivo do nucleo 2 e gera o evento). Regras: (a) publicar antes de sinalizar
// (CAP_WR Release + dsb ish antes do sev); (b) o evento NUNCA substitui o contador: a espera sempre confere CAP_WR != CAP_RD (evento perdido ou espurio nao
// muda a corretude); (c) rede de seguranca: o evento do TIMER GENERICO (CNTKCTL_EL1.EVNTEN, 1 evento a cada ~4,7 us a 54 MHz) acorda o WFE mesmo sem SEV e a
// espera ainda tem prazo (50 us) em ticks do contador: nunca dorme indefinidamente. O nucleo 3 (thread USB) NAO usa WFE: continua em espera ativa sobre o
// anel de eventos do xHCI. WFE em EL0 e interceptado (SCTLR_EL1.nTWE = 0 no boot.s): so aqui, no kernel (EL1); o rig espera por syscall.
// ---------------------------------------------------------------------------------------------
pub static ESP_MODO: AtomicU32 = AtomicU32::new(0);
static ESP_SEM_EVT: AtomicU32 = AtomicU32::new(0);
/// Variante do laco de espera (bloqueio16, H-WFE-07; `sync` bits 8-9): 0 = A (atual: histograma `ESP_W` com atomica LL/SC a CADA volta);
/// 1 = B (laco enxuto: so CAP_WR/CAP_RD/prazo/WFE, sem contagem; duracao medida por fora); 2 = C (B + contador de WFEs em REGISTRADOR, 1 `str` ao sair).
static ESP_VAR: AtomicU32 = AtomicU32::new(0);
/// Soma, em ticks do contador, do tempo dentro de `esp_espera` (todas as chamadas; medido na entrada e na saida, fora do laco).
static ESP_T_ESP: AtomicU64 = AtomicU64::new(0);
static ESP_T_PUSH: AtomicU64 = AtomicU64::new(0);
/// Despertar (us entre o instante em que a thread USB comecou a publicar o lote e o instante em que a espera viu o dado): 8 faixas
/// (<1, <2, <5, <10, <20, <50, <100, >=100 us); mais: chamadas, acordadas com dado, saidas por prazo, WFEs executados, maior (ns), soma (ns).
static ESP_H: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];
static ESP_N: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
/// Intervalo entre duas acordadas consecutivas do WFE dentro de uma chamada (mesmas 8 faixas), para H-EVSTREAM-HW (o timer acorda ou so o SEV?).
static ESP_W: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];
/// Ultimo carimbo de publicacao ja contado pela leitura (so a 1a leitura com dado depois de cada publicacao entra no histograma).
static ESP_ULT: AtomicU64 = AtomicU64::new(0);
/// Mascara dos nucleos em que o evento do timer foi ligado por `esp_espera`.
static ESP_EVT: AtomicU32 = AtomicU32::new(0);
static ESP_MAX_NS: AtomicU64 = AtomicU64::new(0);
static ESP_SOMA_NS: AtomicU64 = AtomicU64::new(0);

/// Liga/desliga o modo e o evento do timer GENERICO no nucleo de quem chama (registrador por nucleo; o boot nao o liga). Zera as estatisticas.
pub fn esp_liga(arg: u32) {
    // bit 8 do argumento = SEM o evento periodico do timer (so o SEV/monitor acorda o WFE; a volta do tick de 10 ms do nucleo ainda o acorda)
    ESP_SEM_EVT.store((arg >> 8) & 1, Relaxed);
    let modo = arg & 0xFF;
    ESP_VAR.store((arg >> 9) & 3, Relaxed);
    ESP_T_ESP.store(0, Relaxed);
    ESP_MODO.store(modo.min(3), Release);
    ESP_ULT.store(0, Relaxed);
    ESP_EVT.store(0, Relaxed);
    for h in ESP_W.iter() {
        h.store(0, Relaxed);
    }
    for h in ESP_H.iter() {
        h.store(0, Relaxed);
    }
    for n in ESP_N.iter() {
        n.store(0, Relaxed);
    }
    ESP_MAX_NS.store(0, Relaxed);
    ESP_SOMA_NS.store(0, Relaxed);
    // o evento do timer e ligado POR NUCLEO, no nucleo que de fato espera (o 1o `esp_espera`): esta funcao pode rodar antes de o rig migrar para o nucleo 2
    // (H-EVSTREAM-HW: ligado no nucleo errado). Aqui so se desliga no nucleo de quem chama.
    if modo == 0 || modo == 3 {
        evento_timer(false);
    }
}

/// Evento periodico do timer generico no nucleo de quem chama (rede de seguranca do WFE: nunca dorme mais que ~4,7 us sem acordar).
pub fn evento_timer(liga: bool) {
    unsafe {
        let mut k: u64;
        core::arch::asm!("mrs {k}, cntkctl_el1", k = out(reg) k, options(nomem, nostack));
        if liga {
            k = (k & !0xFC) | (7 << 4) | 4; // EVNTI = 7 (bit 7 do contador: meia-volta de 128 ticks ~ 2,4 us; periodo 4,7 us a 54 MHz), EVNTDIR = 0, EVNTEN = 1
        } else {
            k &= !4u64;
        }
        core::arch::asm!("msr cntkctl_el1, {k}", "isb", k = in(reg) k, options(nomem, nostack));
    }
}

/// Publicado pela thread USB (nucleo 3) depois do lote: sinaliza so no modo 1 (no 2 a propria escrita em CAP_WR acorda).
#[inline]
pub fn esp_pub_inicio() {
    if ESP_MODO.load(Relaxed) != 0 {
        ESP_T_PUSH.store(crate::arch::timer::counter(), Release);
    }
}
#[inline]
pub fn esp_pub_fim() {
    if ESP_MODO.load(Relaxed) == 1 {
        unsafe { core::arch::asm!("dsb ish", "sev", options(nomem, nostack)) };
    }
}

#[inline]
fn faixa_us(us: u64) -> usize {
    match us { 0 => 0, 1 => 1, 2..=4 => 2, 5..=9 => 3, 10..=19 => 4, 20..=49 => 5, 50..=99 => 6, _ => 7 }
}

/// Espera (no nucleo de quem chama, o rig em rt = 2) por dado novo na captura, no maximo ~50 us. Devolve 1 = ha dado, 0 = prazo.
pub fn esp_espera() -> u64 {
    let modo = ESP_MODO.load(Relaxed);
    if modo != 1 && modo != 2 {
        return 0;
    }
    let f = crate::arch::timer::frequency().max(1);
    // evento periodico do timer no nucleo que de fato espera (so uma vez por nucleo; o disparo e por NUCLEO)
    let me = crate::arch::core_id() as u32;
    if ESP_SEM_EVT.load(Relaxed) == 0 && ESP_EVT.load(Relaxed) & (1 << me) == 0 {
        evento_timer(true);
        ESP_EVT.fetch_or(1 << me, Relaxed);
    }
    let t0 = crate::arch::timer::counter();
    let prazo = f / 20_000;
    ESP_N[0].fetch_add(1, Relaxed);
    let var = ESP_VAR.load(Relaxed);
    if var != 0 && modo == 1 {
        return esp_espera_enxuta(var == 2, t0, prazo);
    }
    let mut wfes = 0u64;
    let mut prev = t0;
    let achou;
    loop {
        let wr: u32;
        if modo == 2 {
            // LDAXR: arma o monitor exclusivo no endereco de CAP_WR; uma escrita dali o limpa e gera o evento que acorda o WFE
            unsafe { core::arch::asm!("ldaxr {w:w}, [{p}]", w = out(reg) wr, p = in(reg) CAP_WR.as_ptr(), options(nostack)) };
        } else {
            wr = CAP_WR.load(Acquire);
        }
        if wr != CAP_RD.load(Relaxed) {
            achou = true;
            break;
        }
        if crate::arch::timer::counter().wrapping_sub(t0) > prazo {
            achou = false;
            break;
        }
        unsafe { core::arch::asm!("wfe", options(nomem, nostack)) };
        wfes += 1;
        let agora = crate::arch::timer::counter();
        ESP_W[faixa_us(agora.wrapping_sub(prev) * 1_000_000 / f)].fetch_add(1, Relaxed);
        prev = agora;
    }
    ESP_N[3].fetch_add(wfes, Relaxed);
    ESP_T_ESP.fetch_add(crate::arch::timer::counter().wrapping_sub(t0), Relaxed);
    if achou {
        ESP_N[1].fetch_add(1, Relaxed);
        1
    } else {
        ESP_N[2].fetch_add(1, Relaxed);
        0
    }
}

/// Variantes B (`conta` = false) e C (`conta` = true) do laco de espera WFE+SEV (so modo 1): ENTRE dois `wfe` ficam so a carga-acquire de CAP_WR, a carga de
/// CAP_RD e a verificacao do prazo (2 leituras do contador); NENHUMA atomica/LL-SC, nenhum histograma, nenhuma divisao. C acrescenta um `add` em REGISTRADOR
/// (o contador de WFEs), publicado por UM `fetch_add` DEPOIS do laco. Isolada (`inline(never)`) para o assembly poder ser conferido (docs/WFE_EFETIVO_E_ARQUITETURA_MINIMA.md §4).
#[inline(never)]
fn esp_espera_enxuta(conta: bool, t0: u64, prazo: u64) -> u64 {
    let mut wfes = 0u64;
    let achou;
    loop {
        let wr = CAP_WR.load(Acquire);
        if wr != CAP_RD.load(Relaxed) {
            achou = true;
            break;
        }
        if crate::arch::timer::counter().wrapping_sub(t0) > prazo {
            achou = false;
            break;
        }
        unsafe { core::arch::asm!("wfe", options(nomem, nostack)) };
        if conta {
            wfes += 1;
        }
    }
    if conta {
        ESP_N[3].fetch_add(wfes, Relaxed);
    }
    ESP_T_ESP.fetch_add(crate::arch::timer::counter().wrapping_sub(t0), Relaxed);
    if achou {
        ESP_N[1].fetch_add(1, Relaxed);
        1
    } else {
        ESP_N[2].fetch_add(1, Relaxed);
        0
    }
}

/// Chamada pela syscall de leitura da captura quando a leitura trouxe dado (TODOS os bracos, polling ou WFE): a 1a leitura com dado depois de cada
/// publicacao entra no histograma do despertar (do inicio da publicacao do lote pela thread USB ate o rig ter o dado na mao).
#[inline]
pub fn esp_leitura() {
    if ESP_MODO.load(Relaxed) == 0 {
        return;
    }
    let ts = ESP_T_PUSH.load(Acquire);
    if ts == ESP_ULT.load(Relaxed) {
        return;
    }
    ESP_ULT.store(ts, Relaxed);
    let f = crate::arch::timer::frequency().max(1);
    let d = crate::arch::timer::counter().wrapping_sub(ts);
    if d < f / 100 {
        let ns = d * 1_000_000_000 / f;
        ESP_H[faixa_us(ns / 1000)].fetch_add(1, Relaxed);
        ESP_SOMA_NS.fetch_add(ns, Relaxed);
        ESP_MAX_NS.fetch_max(ns, Relaxed);
        ESP_N[4].fetch_add(1, Relaxed);
    }
}

pub fn esp_text() -> String {
    let n = |i: usize| ESP_N[i].load(Relaxed);
    let h: alloc::vec::Vec<u32> = ESP_H.iter().map(|x| x.load(Relaxed)).collect();
    let w: alloc::vec::Vec<u32> = ESP_W.iter().map(|x| x.load(Relaxed)).collect();
    let m = n(4).max(1);
    let k: u64;
    unsafe { core::arch::asm!("mrs {k}, cntkctl_el1", k = out(reg) k, options(nomem, nostack)) };
    format!(
        "modo={} ({}) variante={} (0=A atual,1=B enxuta sem contagem,2=C contador em registrador) tempo_em_espera_us={} chamadas_espera={} com_dado={} por_prazo={} wfes={} | 1a leitura com dado por lote: medidas={} despertar_us(<1,<2,<5,<10,<20,<50,<100,>=100)={:?} media_ns={} max_ns={} | intervalo entre acordadas do WFE (us, mesmas faixas)={:?} | cntkctl_el1 no nucleo {} = {:#x} (EVNTEN bit 2 = {}); nucleos com o evento ligado pela espera = {:#x}",
        ESP_MODO.load(Relaxed),
        match ESP_MODO.load(Relaxed) { 1 => "WFE+SEV", 2 => "LDAXR+WFE sem SEV", 3 => "polling, so medida", _ => "desligado" },
        ESP_VAR.load(Relaxed),
        ESP_T_ESP.load(Relaxed) * 1_000_000 / crate::arch::timer::frequency().max(1),
        n(0), n(1), n(2), n(3), n(4), h, ESP_SOMA_NS.load(Relaxed) / m, ESP_MAX_NS.load(Relaxed), w,
        crate::arch::core_id(), k, (k >> 2) & 1, ESP_EVT.load(Relaxed)
    )
}

/// Posicoes absolutas (quadros, modulo 2^32) do escritor e do leitor do app no anel da captura.
pub fn cap_wr_pos() -> u32 {
    CAP_WR.load(Relaxed)
}
pub fn cap_rd_pos() -> u32 {
    CAP_RD.load(Relaxed)
}

/// A captura está ligada (há uma entrada de áudio USB em funcionamento)?
pub fn cap_active() -> bool {
    CAP_ACTIVE.load(Relaxed) != 0
}

/// Terceiro cursor, so da PASSAGEM INLINE (cadeia vazia na thread de audio, modo 2 do motor de medida): copia para a saida apenas o
/// que o detector (cursor S) ja examinou, para a porta abrir antes de o clique passar.
static CAP_RD_P: AtomicU32 = AtomicU32::new(0);

/// Posicao absoluta (quadros) dos cursores do detector e da passagem.
pub fn cap_pos_s() -> u32 {
    CAP_RD_S.load(Relaxed)
}

pub fn cap_pos_p() -> u32 {
    CAP_RD_P.load(Relaxed)
}

pub fn cap_sync_p() {
    CAP_RD_P.store(CAP_RD_S.load(Relaxed), Relaxed);
}

/// Le pelo cursor da passagem inline, no maximo ate o cursor do detector.
pub fn cap_read_p(dst: &mut [i32]) -> usize {
    let w = CAP_RD_S.load(Relaxed);
    let mut r = CAP_RD_P.load(Relaxed);
    let mut avail = w.wrapping_sub(r) as usize;
    if avail > CAP_FRAMES {
        r = w.wrapping_sub(CAP_FRAMES as u32);
        avail = CAP_FRAMES;
    }
    let n = avail.min(dst.len() / 2);
    for k in 0..n {
        let i = (r.wrapping_add(k as u32) as usize % CAP_FRAMES) * 2;
        dst[2 * k] = CAP_RING[i].load(Relaxed);
        dst[2 * k + 1] = CAP_RING[i + 1].load(Relaxed);
    }
    CAP_RD_P.store(r.wrapping_add(n as u32), Relaxed);
    n
}

/// Segundo cursor de leitura do anel, so do motor de medida (modo MALHA: o motor le a captura sem consumi-la, e o rig, leitor
/// normal pelo `cap_read`, processa as mesmas amostras pela cadeia).
static CAP_RD_S: AtomicU32 = AtomicU32::new(0);

/// Alinha o cursor do motor de medida ao fim do anel (chamado ao ligar o modo MALHA).
pub fn cap_sync_s() {
    CAP_RD_S.store(CAP_WR.load(Acquire), Relaxed);
}

/// Como `cap_read`, mas pelo cursor do motor de medida (nao consome o que o rig ainda vai ler).
pub fn cap_read_s(dst: &mut [i32]) -> usize {
    let w = CAP_WR.load(Acquire);
    let mut r = CAP_RD_S.load(Relaxed);
    let mut avail = w.wrapping_sub(r) as usize;
    if avail > CAP_FRAMES {
        r = w.wrapping_sub(CAP_FRAMES as u32);
        avail = CAP_FRAMES;
    }
    let n = avail.min(dst.len() / 2);
    for k in 0..n {
        let i = (r.wrapping_add(k as u32) as usize % CAP_FRAMES) * 2;
        dst[2 * k] = CAP_RING[i].load(Relaxed);
        dst[2 * k + 1] = CAP_RING[i + 1].load(Relaxed);
    }
    CAP_RD_S.store(r.wrapping_add(n as u32), Relaxed);
    n
}

/// Tira quadros do anel para `dst` (L, R intercalados). Retorna quantos quadros copiou.
pub fn cap_read(dst: &mut [i32]) -> usize {
    let w = CAP_WR.load(Acquire);
    let mut r = CAP_RD.load(Relaxed);
    let mut avail = w.wrapping_sub(r) as usize;
    if avail > CAP_FRAMES {
        // O leitor ficou para trás: pula para as amostras mais novas.
        CAP_PULO.fetch_add((avail - CAP_FRAMES) as u64, Relaxed);
        r = w.wrapping_sub(CAP_FRAMES as u32);
        avail = CAP_FRAMES;
    }
    let n = avail.min(dst.len() / 2);
    for k in 0..n {
        let i = (r.wrapping_add(k as u32) as usize % CAP_FRAMES) * 2;
        dst[2 * k] = CAP_RING[i].load(Relaxed);
        dst[2 * k + 1] = CAP_RING[i + 1].load(Relaxed);
    }
    CAP_RD.store(r.wrapping_add(n as u32), Relaxed);
    n
}

// ---------------------------------------------------------------------------------------------
// PING entre nucleos (`rig ping`, bloqueio12): custo e jitter de ACORDAR a thread USB (nucleo 3) a partir do nucleo 2 e de ser respondido, para decidir com
// dado entre os 3 jeitos de disparar/esperar: volta (1: a resposta sai na proxima volta REAL da thread, o polling de hoje), espera ativa por flag (2) e flag +
// SEV/WFE (3). Roda FORA das rodadas do rig (comando proprio, fluxo sem medida); so a thread de audio fixada responde. IPI nao esta medido (exigiria SGI do GIC
// e tratador, e mexeria no que o escalonador usa).
// ---------------------------------------------------------------------------------------------
pub static PING_MODO: AtomicU32 = AtomicU32::new(0);
static PING_REQ: AtomicU64 = AtomicU64::new(0);
static PING_ACK: AtomicU64 = AtomicU64::new(0);
const PING_MAX: usize = 4096;
static PING_AMOSTRA: [AtomicU32; PING_MAX] = [const { AtomicU32::new(0) }; PING_MAX];
/// Por modo (1..3): n, min, p50, p99, p999, max, media, em ns; 0 = nao rodou; `PING_RES[m][0] == u64::MAX` = sem resposta.
static PING_RES: [[AtomicU64; 7]; 5] = [const { [const { AtomicU64::new(0) }; 7] }; 5];

/// Espera 1 passo. WFE so nos primeiros ~100 us desde `desde` (cntpct): depois disso gira (spin), para que nenhum lado fique dormindo
/// sem fim se um SEV se perder (o SEV nao tem limite de tempo; a rodada nao pode travar por isso).
#[inline]
fn ping_espera(modo: u32, desde: u64) {
    // WFE tem rede de seguranca (evento do timer generico a cada ~4,7 us, ligado em `evento_timer`); modos 3 (SEV) e 4 (LDAXR sem SEV)
    if modo >= 3 && crate::arch::timer::counter().wrapping_sub(desde) < crate::arch::timer::frequency() / 10_000 {
        unsafe { core::arch::asm!("wfe", options(nomem, nostack)) };
    } else {
        core::hint::spin_loop();
    }
}
/// Modo 4: arma o monitor exclusivo no endereco ANTES de conferir o valor (a escrita do outro nucleo o limpa e acorda o WFE sem SEV).
#[inline]
fn ping_arma(modo: u32, p: &AtomicU64) {
    if modo == 4 {
        let _v: u64;
        unsafe { core::arch::asm!("ldaxr {v}, [{p}]", v = out(reg) _v, p = in(reg) p.as_ptr(), options(nostack)) };
    }
}
#[inline]
fn ping_avisa(modo: u32) {
    if modo == 3 {
        unsafe { core::arch::asm!("dsb ish", "sev", options(nomem, nostack)) };
    }
}

/// Chamada pela thread de audio fixada depois de cada volta: responde ao ping.
#[inline]
pub fn ping_resp() {
    let m = PING_MODO.load(Relaxed);
    if m == 0 {
        return;
    }
    let mut last = PING_ACK.load(Relaxed);
    let mut desde = crate::arch::timer::counter();
    if m == 1 {
        let r = PING_REQ.load(Acquire);
        if r != last {
            PING_ACK.store(r, Release);
        }
        return;
    }
    // modos 2, 3 e 4: a thread se dedica ao ping ate o chamador terminar (curto: o chamador roda no maximo ~PING_MAX pings; nao e a partida de uma rodada)
    if m >= 3 {
        evento_timer(true);
    }
    while PING_MODO.load(Relaxed) == m {
        ping_arma(m, &PING_REQ);
        let r = PING_REQ.load(Acquire);
        if r != last {
            PING_ACK.store(r, Release);
            ping_avisa(m);
            last = r;
            desde = crate::arch::timer::counter();
        } else {
            ping_espera(m, desde);
        }
    }
    if m >= 3 {
        evento_timer(false);
    }
}

/// Roda `n` pings no modo `modo` (1..3) no nucleo de quem chama (o rig em rt = nucleo 2). Devolve 0 se ok, 1 se a thread nao respondeu.
pub fn ping_roda(modo: u32, n: u32) -> u64 {
    let modo = modo.clamp(1, 4);
    let n = (n as usize).clamp(1, PING_MAX);
    let f = crate::arch::timer::frequency().max(1);
    // so com a thread fixada e em baixa latencia (e a unica que responde)
    if !low_latency() || ACTIVE.load(Relaxed) == 0 {
        PING_RES[modo as usize][0].store(u64::MAX, Relaxed);
        return 1;
    }
    PING_ACK.store(0, Relaxed);
    PING_REQ.store(0, Relaxed);
    // aperto de mao com limite (so detecta que a thread nao responde): 1 ping em modo volta (1) antes de dedicar a thread
    PING_MODO.store(1, Release);
    PING_REQ.store(u64::MAX / 2, Release);
    let t0 = crate::arch::timer::counter();
    while PING_ACK.load(Acquire) != u64::MAX / 2 {
        if crate::arch::timer::counter().wrapping_sub(t0) > f / 5 {
            PING_MODO.store(0, Release);
            PING_RES[modo as usize][0].store(u64::MAX, Relaxed);
            return 1;
        }
        core::hint::spin_loop();
    }
    PING_ACK.store(0, Relaxed);
    PING_REQ.store(0, Relaxed);
    if modo >= 3 {
        evento_timer(true); // nucleo de quem chama (2); a thread USB liga o dela ao entrar no laco dedicado
    }
    PING_MODO.store(modo, Release);
    if modo != 1 {
        // da a vez a thread entrar no laco dedicado
        let t1 = crate::arch::timer::counter();
        while crate::arch::timer::counter().wrapping_sub(t1) < f / 2000 {
            core::hint::spin_loop();
        }
    }
    let mut ok = true;
    for i in 1..=n {
        let a = crate::arch::timer::counter();
        PING_REQ.store(i as u64, Release);
        ping_avisa(modo);
        loop {
            ping_arma(modo, &PING_ACK);
            if PING_ACK.load(Acquire) == i as u64 {
                break;
            }
            if crate::arch::timer::counter().wrapping_sub(a) > f / 5 {
                ok = false;
                break;
            }
            ping_espera(modo, a);
        }
        let b = crate::arch::timer::counter();
        PING_AMOSTRA[i - 1].store(b.wrapping_sub(a) as u32, Relaxed);
        if !ok {
            break;
        }
    }
    PING_MODO.store(0, Release);
    if modo >= 3 {
        evento_timer(false);
    }
    ping_avisa(3); // acorda a thread se ela dorme em WFE
    ping_avisa(3);
    let skip = if n > 64 { 16 } else { 0 }; // os primeiros pings pagam a entrada da thread no laco dedicado
    let mut v: alloc::vec::Vec<u32> = (skip..n).map(|i| PING_AMOSTRA[i].load(Relaxed)).collect();
    v.sort_unstable();
    let ns = |x: u64| x * 1_000_000_000 / f;
    let pct = |p: u64| v[(((v.len() as u64 * p + 999) / 1000).max(1) as usize - 1).min(v.len() - 1)] as u64;
    let soma: u64 = v.iter().map(|&x| x as u64).sum();
    let r = &PING_RES[modo as usize];
    r[0].store(v.len() as u64, Relaxed);
    r[1].store(ns(v[0] as u64), Relaxed);
    r[2].store(ns(pct(500)), Relaxed);
    r[3].store(ns(pct(990)), Relaxed);
    r[4].store(ns(pct(999)), Relaxed);
    r[5].store(ns(*v.last().unwrap() as u64), Relaxed);
    r[6].store(ns(soma / v.len() as u64), Relaxed);
    if ok { 0 } else { 1 }
}

pub fn ping_text() -> String {
    let mut s = String::new();
    for (m, nome) in [(1usize, "volta_real"), (2, "flag_espera_ativa"), (3, "flag_sev_wfe"), (4, "flag_ldaxr_wfe")] {
        let r = &PING_RES[m];
        let n = r[0].load(Relaxed);
        if n == 0 {
            s.push_str(&format!("{nome}=nao_rodou "));
        } else if n == u64::MAX {
            s.push_str(&format!("{nome}=sem_resposta "));
        } else {
            s.push_str(&format!("{nome}=n{n},min{},p50{},p99{},p999{},max{},media{} ", r[1].load(Relaxed), r[2].load(Relaxed), r[3].load(Relaxed), r[4].load(Relaxed), r[5].load(Relaxed), r[6].load(Relaxed)));
        }
    }
    s
}
