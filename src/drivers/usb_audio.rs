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
                0x01 => out.push(format!("    controle: UAC2 versao {:x}.{:02x}", d[4], d[3])),
                0x0A => out.push(format!("    fonte de clock id {}: attr {:#04x} ({})", d[3], d[4], match d[4] & 3 {
                    0 => "externo",
                    1 => "interno fixo",
                    2 => "interno variavel",
                    _ => "interno programavel",
                })),
                0x0B => out.push(format!("    seletor de clock id {}: {} entradas", d[3], d[4])),
                0x02 => out.push(format!("    terminal de ENTRADA id {}: tipo {:#06x}, {} canais, clock {}", d[3], u16le(d, 4), d.get(8).copied().unwrap_or(0), d.get(7).copied().unwrap_or(0))),
                0x03 => out.push(format!("    terminal de SAIDA id {}: tipo {:#06x}, fonte {}, clock {}", d[3], u16le(d, 4), d.get(7).copied().unwrap_or(0), d.get(8).copied().unwrap_or(0))),
                0x06 => out.push(format!("    feature unit id {} (fonte {})", d[3], d[4])),
                t => out.push(format!("    controle: subtipo {t:#04x} ({len} B)")),
            },
            0x24 if sub == 2 && proto == 0x20 && len >= 4 => match d[2] {
                0x01 => out.push(format!(
                    "    AS_GENERAL: terminal {}, {} canais, formatos {:#x}",
                    d[3],
                    d.get(10).copied().unwrap_or(0),
                    u32le(d, 6)
                )),
                0x02 => out.push(format!("    formato tipo {}: {} B por amostra, {} bits", d[3], d.get(4).copied().unwrap_or(0), d.get(5).copied().unwrap_or(0))),
                t => out.push(format!("    streaming: subtipo {t:#04x}")),
            },
            0x24 if sub != 0 && len >= 4 => match (sub, d[2]) {
                (1, 0x01) => out.push(format!("    controle: UAC1 versao {:x}.{:02x}", d[4], d[3])),
                (2, 0x01) => out.push(format!("    AS_GENERAL UAC1: terminal {}, formato {:#06x}", d[3], u16le(d, 5))),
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
                    if c.out_ep != 0 && c.fb_ep != 0 && c.subslot == 4 && good.is_none() {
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
                    });
                }
            }
            0x24 if sub == 1 && proto == 0x20 && len >= 5 && d[2] == 0x0A && clock == 0 => clock = d[3],
            0x24 if sub == 2 && len >= 6 => {
                if let Some(c) = cur.as_mut() {
                    match d[2] {
                        1 if len >= 11 => c.channels = d[10],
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
        if c.out_ep != 0 && c.fb_ep != 0 && c.subslot == 4 && good.is_none() {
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
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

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

pub fn lead_packets() -> u32 {
    LEAD_PACKETS.load(Relaxed)
}

pub fn low_latency() -> bool {
    LOW_LAT.load(Relaxed) != 0
}

/// Liga (`lead_us` > 0: adiantamento da saida em microssegundos, de 1 a 58 ms) ou desliga (0) o modo
/// de baixa latencia.
pub fn set_latency(lead_us: u32) {
    if lead_us == 0 {
        LEAD_PACKETS.store(464, Relaxed);
        LOW_LAT.store(0, Relaxed);
    } else {
        LEAD_PACKETS.store((lead_us / 125).clamp(8, 464), Relaxed);
        LOW_LAT.store(1, Relaxed);
    }
}
pub static MAX_GAP_US: AtomicU32 = AtomicU32::new(0);
pub static BIG_GAPS: AtomicU32 = AtomicU32::new(0);

/// Coloca quadros estereo (L, R, L, R...) na fila. Devolve quantos QUADROS coube.
pub fn pcm_write(src: &[i32]) -> usize {
    PCM.lock(|p| {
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
        n / 2
    })
}

/// Tira `dst.len()` amostras (pares L/R) da fila; o que faltar vira silencio.
pub fn pcm_take(dst: &mut [i32]) {
    PCM.lock(|p| {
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
        PLAYED.fetch_add((n / 2) as u32, Relaxed);
        SILENT.fetch_add(((dst.len() - n) / 2) as u32, Relaxed);
    })
}

/// Quadros que ainda cabem na fila.
pub fn pcm_free() -> usize {
    PCM.lock(|p| PCM_FRAMES - p.fill / 2)
}

/// Texto de estado (syscall `audio_info`).
pub fn status() -> String {
    if ACTIVE.load(Relaxed) == 0 {
        return String::from("audio: nenhuma interface de saida ativa (ligue a Quantum e veja 'lsusb')\n");
    }
    let fb = FB_VALUE.load(Relaxed);
    let mut s = format!(
        "audio: saida ativa a {} Hz, {}\n  quadros tocados {}, de silencio {} (fila vazia)\n  fila: {} quadros livres\n  feedback: {} leituras, ultimo {}.{:03} amostras/microquadro ({} Hz)\n  eventos {}, erros {} (ultimo codigo {}), underruns {}, adiantamento {} pacotes\n  thread USB: maior intervalo entre voltas {} us, voltas acima de 20 ms: {}\n",
        RATE.load(Relaxed),
        if low_latency() { format!("BAIXA LATENCIA (adiantamento {} us)", lead_packets() * 125) } else { String::from("modo normal (58 ms)") },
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
    );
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
}

/// Procura a alternativa de captura: isocrona IN de dados (ou com feedback implicito), PCM de 4 B.
pub fn find_capture(cfg: &[u8]) -> Option<Capture> {
    let mut cur: Option<Capture> = None;
    let mut good: Option<Capture> = None;
    let mut sub = 0u8;
    let mut i = 0;
    let ok = |c: &Capture| c.in_ep != 0 && c.subslot == 4 && c.channels > 0;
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
                    cur = Some(Capture { iface: d[2], alt: d[3], channels: 0, subslot: 0, in_ep: 0, in_mps: 0, in_ival: 0 });
                }
            }
            0x24 if sub == 2 && len >= 6 => {
                if let Some(c) = cur.as_mut() {
                    match d[2] {
                        1 if len >= 11 => c.channels = d[10],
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

/// Estatisticas da captura.
pub static CAP_PACKETS: AtomicU32 = AtomicU32::new(0);
pub static CAP_LAST_LEN: AtomicU32 = AtomicU32::new(0);
pub static CAP_ACTIVE: AtomicU32 = AtomicU32::new(0);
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

use core::sync::atomic::{AtomicI32, Ordering::{Acquire, Release}};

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

/// A captura está ligada (há uma entrada de áudio USB em funcionamento)?
pub fn cap_active() -> bool {
    CAP_ACTIVE.load(Relaxed) != 0
}

/// Tira quadros do anel para `dst` (L, R intercalados). Retorna quantos quadros copiou.
pub fn cap_read(dst: &mut [i32]) -> usize {
    let w = CAP_WR.load(Acquire);
    let mut r = CAP_RD.load(Relaxed);
    let mut avail = w.wrapping_sub(r) as usize;
    if avail > CAP_FRAMES {
        // O leitor ficou para trás: pula para as amostras mais novas.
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
