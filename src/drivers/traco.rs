//! Traco T0-T10 do caminho de audio (etapa 5 do P2, docs/DSP_BLOCO_VARIAVEL.md): eventos com instante do contador arquitetural
//! (cntpct, o mesmo `ticks()` do rig) e MFINDEX, num anel PRE-ALOCADO que so grava enquanto esta armado e para quando enche.
//! So medida: nao muda nenhum caminho. Desarmado, cada ponto de registro custa uma leitura atomica.
//!
//! Entrada = 4 palavras de 64 bits: [instante, tipo<<56 | mf<<32 | x, a, b].
//! - 1 IN    (pacote de captura tratado = T1):  x = quadros do pacote, a = quadros empurrados desde o boot (CAP_WR, depois), b = indice do TRB
//! - 2 OUT   (conclusao de saida tratada = T10): x = indice do TRB, a = `done` depois (pacotes concluidos), b = `pushed`
//! - 3 FILL  (quadros postos num pacote ja na fila do controlador = T8): x = take | off<<8 | (s - done)<<16, a = quadros tirados da fila
//!           PCM desde o boot (depois), b = s (numero do pacote)
//! - 4 RD    (o app leu a captura = T2): x = quadros lidos, a = CAP_RD depois, b = CAP_WR no instante
//! - 5 WR    (o app escreveu na fila PCM = T7, fim): x = quadros aceitos, a = quadros postos na fila PCM desde o boot (depois), b = pedidos
//! O MFINDEX (registro do xHCI) so e lido nos eventos da thread de audio (1, 2, 3); nos do app (4, 5) fica 0.
use crate::arch::timer;
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

pub const CAP: usize = 65536;
static ON: AtomicBool = AtomicBool::new(false);
static N: AtomicUsize = AtomicUsize::new(0);
static BUF: AtomicUsize = AtomicUsize::new(0);
/// Instante em que encheu (0 = nao encheu).
static CHEIO_T: AtomicU64 = AtomicU64::new(0);

#[inline]
pub fn on() -> bool {
    ON.load(Relaxed)
}

/// Arma (zera e comeca a gravar) ou desarma. O anel e alocado uma vez so (65536 entradas de 32 bytes = 2 MiB, ~1,5 s de eventos) e reaproveitado.
pub fn armar(sim: bool) {
    ON.store(false, Relaxed);
    if sim {
        if BUF.load(Relaxed) == 0 {
            let v: alloc::vec::Vec<AtomicU64> = (0..CAP * 4).map(|_| AtomicU64::new(0)).collect();
            BUF.store(alloc::boxed::Box::leak(v.into_boxed_slice()).as_ptr() as usize, Relaxed);
        }
        N.store(0, Relaxed);
        CHEIO_T.store(0, Relaxed);
        ON.store(true, Relaxed);
    }
}

#[inline]
pub fn rec(tipo: u64, mf: u32, x: u32, a: u64, b: u64) {
    if !ON.load(Relaxed) {
        return;
    }
    let t = timer::counter();
    let i = N.fetch_add(1, Relaxed);
    if i >= CAP {
        ON.store(false, Relaxed);
        CHEIO_T.compare_exchange(0, t, Relaxed, Relaxed).ok();
        return;
    }
    let p = BUF.load(Relaxed) as *const AtomicU64;
    let e = unsafe { core::slice::from_raw_parts(p.add(i * 4), 4) };
    e[0].store(t, Relaxed);
    e[1].store(tipo << 56 | ((mf as u64 & 0x3FFF) << 32) | x as u64, Relaxed);
    e[2].store(a, Relaxed);
    e[3].store(b, Relaxed);
}

/// Entradas gravadas.
pub fn n() -> usize {
    N.load(Relaxed).min(CAP)
}

/// Copia as entradas a partir de `de` (em entradas) como bytes (little-endian) para `dst`. Devolve os bytes copiados.
pub fn copia(dst: &mut [u8], de: usize) -> usize {
    let p = BUF.load(Relaxed) as *const AtomicU64;
    if p.is_null() {
        return 0;
    }
    let total = n();
    let mut o = 0;
    let mut i = de;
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

/// Estado e contadores de posicao (para o app alinhar os indices dele aos do kernel).
pub fn texto() -> alloc::string::String {
    use crate::drivers::usb_audio as ua;
    alloc::format!(
        "on={} n={} cap={} cheio_t={} freq={} agora={} cap_wr={} cap_rd={} cap_pulo={} pcm_in={} pcm_out={} pcm_silencio={}",
        on() as u8,
        n(),
        CAP,
        CHEIO_T.load(Relaxed),
        timer::frequency(),
        timer::counter(),
        ua::cap_wr_pos(),
        ua::cap_rd_pos(),
        ua::CAP_PULO.load(Relaxed),
        ua::PCM_IN_TOT.load(Relaxed),
        ua::PCM_OUT_TOT.load(Relaxed),
        ua::PCM_SIL_TOT.load(Relaxed)
    )
}
