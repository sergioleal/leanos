//! Experimentos de TRANSPORTE (docs/transport/RELATORIO_JANELA_IN_OUT.md, R1b): SENTINELA DO IN.
//! Pergunta: em que fase do microquadro o xHC escreve os dados do IN na RAM, e quanto antes do evento de conclusao isso acontece?
//! Metodo (SO LEITURA, sem tocar em buffer entregue ao xHC): antes de entregar um TD de captura ao xHC (em `CapStream::queue`), o
//! buffer recebe um padrao impossivel (as amostras reais tem o byte baixo = 0, ver `on_cap`: `>> 8`); a thread de audio, em laco
//! ocupado, le o 1o word e o word do 4o quadro do proximo pacote esperado. O primeiro instante em que o word deixa de ser o padrao e o
//! instante em que o dado apareceu (resolucao = periodo do laco, ~1-2 us); o instante do evento e o do `on_cap`.
//! DESLIGADO por padrao (`ON` falso: um load atomico por ponto). Nada muda no caminho do audio: so leituras (e o padrao escrito ANTES
//! de entregar o TD de captura, quando o buffer ainda e nosso).
use crate::arch::timer;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};

/// Padrao de enchimento: nenhum dado real o tem (byte baixo 0x5A != 0).
pub const SENT: u32 = 0x5A5A_5A5A;
/// Registros de 32 bytes (4 palavras de 64 bits): ~2 s a 8000 pacotes/s.
pub const CAP: usize = 16384;

static ON: AtomicBool = AtomicBool::new(false);
static BUF: AtomicUsize = AtomicUsize::new(0);
static N: AtomicUsize = AtomicUsize::new(0);
static LAST_MF: AtomicU32 = AtomicU32::new(u32::MAX);
static EDGE_T: AtomicU64 = AtomicU64::new(0);
/// Proximo pacote esperado (indice no anel de captura); `usize::MAX` = ainda desconhecido (depois de ligar).
static NEXT: AtomicUsize = AtomicUsize::new(usize::MAX);
/// Fase (ticks desde a ultima mudanca de MFINDEX vista) + 1 do 1o word / do word do 4o quadro; 0 = ainda nao visto.
static T_FIRST: AtomicU64 = AtomicU64::new(0);
static T_MID: AtomicU64 = AtomicU64::new(0);
static MF_FIRST: AtomicU32 = AtomicU32::new(0);
static MF_MID: AtomicU32 = AtomicU32::new(0);
/// Slots (de ate 256) que receberam o padrao antes de ir ao xHC.
static ARMED: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

#[inline]
pub fn on() -> bool {
    ON.load(Relaxed)
}

/// Liga (zera tudo e aloca o anel de registros uma vez) ou desliga.
pub fn set(on: bool) {
    ON.store(false, Relaxed);
    if on {
        if BUF.load(Relaxed) == 0 {
            let v: alloc::vec::Vec<AtomicU64> = (0..CAP * 4).map(|_| AtomicU64::new(0)).collect();
            BUF.store(alloc::boxed::Box::leak(v.into_boxed_slice()).as_ptr() as usize, Relaxed);
        }
        N.store(0, Relaxed);
        NEXT.store(usize::MAX, Relaxed);
        LAST_MF.store(u32::MAX, Relaxed);
        T_FIRST.store(0, Relaxed);
        T_MID.store(0, Relaxed);
        for a in ARMED.iter() {
            a.store(0, Relaxed);
        }
        ON.store(true, Relaxed);
    }
}

/// Offset (bytes) do word medio: ultimo canal do 4o quadro do pacote (todo pacote tem >= 5 quadros em 48/96/192 kHz).
pub fn mid_off(channels: usize) -> usize {
    (3 * channels + channels.saturating_sub(1)) * 4
}

/// Antes de entregar o TD de captura: padrao no 1o word e no word medio (o buffer ainda e nosso).
pub fn arm(base: usize, mid: usize, slot: usize) {
    unsafe {
        core::ptr::write_volatile(base as *mut u32, SENT);
        core::ptr::write_volatile((base + mid) as *mut u32, SENT);
    }
    ARMED[(slot >> 6) & 3].fetch_or(1 << (slot & 63), Relaxed);
}

/// Acompanha as mudancas do MFINDEX (resolucao do laco).
fn edge(mf: u32, now: u64) {
    if LAST_MF.load(Relaxed) != mf {
        LAST_MF.store(mf, Relaxed);
        EDGE_T.store(now, Relaxed);
    }
}

pub fn next_idx() -> Option<usize> {
    match NEXT.load(Relaxed) {
        usize::MAX => None,
        i => Some(i),
    }
}

/// Uma volta do laco: `w0`/`wm` = words lidos do proximo pacote esperado (`idx`).
pub fn poll(now: u64, mf: u32, idx: usize, w0: u32, wm: u32) {
    edge(mf, now);
    if ARMED[(idx >> 6) & 3].load(Relaxed) & (1 << (idx & 63)) == 0 {
        return;
    }
    let ph = now.wrapping_sub(EDGE_T.load(Relaxed)) + 1;
    if w0 != SENT && T_FIRST.load(Relaxed) == 0 {
        T_FIRST.store(ph, Relaxed);
        MF_FIRST.store(mf, Relaxed);
    }
    if wm != SENT && T_MID.load(Relaxed) == 0 {
        T_MID.store(ph, Relaxed);
        MF_MID.store(mf, Relaxed);
    }
}

/// Evento de conclusao do pacote `pos` tratado (`frames` = quadros recebidos). `ring` = tamanho ciclico do anel de captura.
pub fn event(pos: usize, now: u64, mf: u32, frames: u32, ring: usize) {
    edge(mf, now);
    let bit = 1u64 << (pos & 63);
    let armed = ARMED[(pos >> 6) & 3].fetch_and(!bit, Relaxed) & bit != 0;
    let esperado = NEXT.load(Relaxed) == pos;
    let (f, m) = (T_FIRST.swap(0, Relaxed), T_MID.swap(0, Relaxed));
    NEXT.store((pos + 1) % ring, Relaxed);
    if !armed || !esperado {
        return;
    }
    let ph_ev = now.wrapping_sub(EDGE_T.load(Relaxed));
    let d = |a: u32| (mf.wrapping_sub(a) & 0x3FFF).min(3) as u64;
    let e0 = mf as u64
        | (if f != 0 { d(MF_FIRST.load(Relaxed)) } else { 3 }) << 14
        | (if m != 0 { d(MF_MID.load(Relaxed)) } else { 3 }) << 16
        | ((f != 0) as u64) << 18
        | ((m != 0) as u64) << 19
        | (frames.min(255) as u64) << 20;
    let i = N.fetch_add(1, Relaxed);
    if i >= CAP {
        ON.store(false, Relaxed);
        return;
    }
    let p = BUF.load(Relaxed) as *const AtomicU64;
    let e = unsafe { core::slice::from_raw_parts(p.add(i * 4), 4) };
    e[0].store(now, Relaxed);
    e[1].store(e0, Relaxed);
    e[2].store(f.saturating_sub(1) | (m.saturating_sub(1)) << 32, Relaxed);
    e[3].store(ph_ev, Relaxed);
}

pub fn n() -> usize {
    N.load(Relaxed).min(CAP)
}

/// Copia os registros a partir de `de` como bytes (little-endian, 32 por registro).
pub fn copia(dst: &mut [u8], de: usize) -> usize {
    let p = BUF.load(Relaxed) as *const AtomicU64;
    if p.is_null() {
        return 0;
    }
    let total = n();
    let (mut o, mut i) = (0, de);
    while i < total && o + 32 <= dst.len() {
        for k in 0..4 {
            let v = unsafe { &*p.add(i * 4 + k) }.load(Relaxed);
            dst[o..o + 8].copy_from_slice(&v.to_le_bytes());
            o += 8;
        }
        i += 1;
    }
    o
}

pub fn texto() -> alloc::string::String {
    alloc::format!("on={} n={} cap={} freq={}", on() as u8, n(), CAP, timer::frequency())
}
