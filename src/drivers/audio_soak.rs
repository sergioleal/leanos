//! Medida do round trip DENTRO da thread de audio (core 3 exclusivo), sem laco de medida separado (docs/AUDIO.md §16).
//!
//! A thread de audio, fixada no core 3 e em laco ocupado, chama `SoakEngine::tick` a cada volta: de tempos em tempos escreve um
//! clique na fila de PCM e vigia a captura ate o primeiro quadro acima do limiar. Tudo no caminho critico usa so memoria
//! PRE-ALOCADA e atomicos (sem alocacao, sem trava, sem formatar texto, sem escrever em console/arquivo). O texto dos
//! resultados e montado FORA do core 3, no contexto da syscall (`text`), por quem le.
//!
//! Instrumentacao (mesma do `audio lat`): clique de 48 quadros de 6_000_000 (~ -3 dBFS) escrito por `pcm_write`; a captura e
//! drenada antes de cada clique; limiar de deteccao 60_000 (de 8388607) no canal 0; tempo de ida e volta = da escrita ate o
//! primeiro quadro acima do limiar. Diferencas declaradas: o relogio e o contador arquitetural (CNTPCT_EL0, `timer::counter`)
//! em vez de `ticks()`; a deteccao roda na propria thread de audio (nao no laco de um programa de usuario) e por isso nao
//! paga a travessia de syscall nem o escalonamento; o intervalo entre cliques e de 200 ms como no `audio lat`.
//! Por clique (ring de `REC` cliques): numero sequencial, `t_escrita`, `t_saida_submetida` (a fila de PCM esvaziou, ou seja
//! o clique foi movido para pacotes do xHCI), `t_captura` (instante do ultimo pacote de captura tratado quando o limiar foi
//! visto: aproxima a chegada do pacote) e `t_deteccao`, em ticks do contador. Resultado: 1 ok, 2 perdido.

use super::usb_audio as ua;
use crate::arch::timer;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

/// Cliques guardados (so os mais recentes), para rastreabilidade.
pub const REC: usize = 1024;
/// Histograma de latencias com bins de 1 us (as latencias sao inteiros em us: cada bin e uma contagem EXATA; 0 a 8191 us, acima
/// disso cai no ultimo). Os percentis saem exatos do mesmo conjunto (o p99 nao pode passar do p99,9 nem do maximo).
pub const BUCKET_US: u64 = 1;
pub const BUCKETS: usize = 8192;
/// Limiar de deteccao (de 8388607; 60 000 = -43 dBFS, como o `audio lat`); o `rig soak` o baixa se o sinal estiver fraco (op 6).
static THR: AtomicU32 = AtomicU32::new(60_000);
/// Alinhar a escrita do clique ao INICIO de um microquadro (espera o MFINDEX mudar): remove o jitter de ate 125 us da fase da escrita.
static ALIGN: AtomicU32 = AtomicU32::new(0);
/// Faixa do valor de feedback (16.16 amostras por microquadro) vista na janela e no total: mostra se o laco de feedback ainda converge.
static WIN_FBMIN: AtomicU32 = AtomicU32::new(u32::MAX);
static WIN_FBMAX: AtomicU32 = AtomicU32::new(0);
static ALL_FBMIN: AtomicU32 = AtomicU32::new(u32::MAX);
static ALL_FBMAX: AtomicU32 = AtomicU32::new(0);

pub fn set_align(on: bool) {
    ALIGN.store(on as u32, Relaxed);
}
/// Modo CONTINUO (op 8): sem clique. A saida e um ruido binario pseudoaleatorio (PRBS, sequencia conhecida) escrito a cada quadro de
/// captura recebido (como um rig com DSP por pacote: le o que chegou, escreve o que sai) e a latencia sai da CORRELACAO
/// captura x saida em janelas de 100 ms (atraso em quadros, com interpolacao parabolica do pico: sub-amostra). Sem alinhamento artificial.
static CONT: AtomicU32 = AtomicU32::new(0);
/// Quantas das primeiras medidas depois de ligar ficam FORA das estatisticas (aquecimento) e as suas latencias.
static WARMUP: AtomicU32 = AtomicU32::new(3);
static WARM_US: [AtomicU32; 8] = [Z32; 8];
pub fn set_warmup(n: u32) {
    WARMUP.store(n.min(8), Relaxed);
}
pub fn set_continuous(on: bool) {
    CONT.store(on as u32, Relaxed);
}
/// Atrasos testados pela correlacao do modo continuo: `LAGS` quadros a partir de `off` (1,5 ms; ver `tick_cont`), isto e, de 1,5 ms ate
/// 1,5 ms + LAGS/taxa (48 kHz: ate 17,5 ms; 96 kHz: ate 9,5 ms; 192 kHz: ate 5,5 ms). Antes: 256 quadros desde 0 (5,3/2,7/1,3 ms), curto demais
/// para o modo conforme (lead + ~1,6 ms) a 96/192 kHz (colheita #0237 do R2b). Custo: LAGS multiplicacoes por quadro recebido (so no modo continuo).
const LAGS: usize = 768;
const SGN: usize = 2048; // anel da saida conhecida (potencia de 2 > off + LAGS)
const CONT_AMP: i32 = 4_000_000;

/// Estado do modo continuo: so a thread de audio mexe (escritor unico), por isso fica fora do `SoakEngine` (que mora na pilha).
struct ContState {
    acc: [i64; LAGS],
    sg: [i8; SGN],
    off: usize,
    rng: u32,
    idx: u64,
    win_n: u32,
    peak: i32,
    active: bool,
}
struct ContCell(core::cell::UnsafeCell<ContState>);
unsafe impl Sync for ContCell {}
static CONT_ST: ContCell = ContCell(core::cell::UnsafeCell::new(ContState { acc: [0; LAGS], sg: [0; SGN], off: 12, rng: 0x1234_5678, idx: 0, win_n: 0, peak: 0, active: false }));
/// Niveis (contagens de 24 bits no canal 0): pico do clique que VOLTOU (min/max), pico mais alto visto num clique PERDIDO e pico do
/// ruido de fundo (captura entre cliques, sem clique). Janela e total; a margem sobre o limiar sai daqui.
static WIN_PKMIN: AtomicU32 = AtomicU32::new(u32::MAX);
static WIN_PKMAX: AtomicU32 = AtomicU32::new(0);
static WIN_NOISE: AtomicU32 = AtomicU32::new(0);
static WIN_LOSTPK: AtomicU32 = AtomicU32::new(0);
static ALL_PKMIN: AtomicU32 = AtomicU32::new(u32::MAX);
static ALL_PKMAX: AtomicU32 = AtomicU32::new(0);
static ALL_NOISE: AtomicU32 = AtomicU32::new(0);
static ALL_LOSTPK: AtomicU32 = AtomicU32::new(0);

pub fn set_threshold(v: u32) {
    THR.store(v.clamp(50, 8_388_607), Relaxed);
}

pub struct Rec {
    seq: AtomicU32,
    res: AtomicU32,
    tw: AtomicU64,
    ts: AtomicU64,
    tc: AtomicU64,
    td: AtomicU64,
}

const REC0: Rec = Rec { seq: AtomicU32::new(0), res: AtomicU32::new(0), tw: AtomicU64::new(0), ts: AtomicU64::new(0), tc: AtomicU64::new(0), td: AtomicU64::new(0) };
const Z32: AtomicU32 = AtomicU32::new(0);
const Z64: AtomicU64 = AtomicU64::new(0);
static RECS: [Rec; REC] = [REC0; REC];
static H_WIN: [AtomicU32; BUCKETS] = [Z32; BUCKETS];
static H_ALL: [AtomicU32; BUCKETS] = [Z32; BUCKETS];

/// Modo MALHA (op 12): o rig (processo de usuario) le a captura, passa pela cadeia e escreve a saida; o motor le a MESMA captura por
/// um segundo cursor (sem consumir) e mede, por clique, T1 = ida e volta direta (escrita -> 1o retorno) e T2 = do 1o retorno ao 2o
/// (o clique que voltou pela cadeia do rig). A cadeia so deixa sair o clique (porta no rig), senao a malha fisica realimentaria.
static MALHA: AtomicU32 = AtomicU32::new(0);
pub const PAIRN: usize = 2048;
static PAIR1: [AtomicU32; PAIRN] = [Z32; PAIRN];
static PAIR2: [AtomicU32; PAIRN] = [Z32; PAIRN];
/// Instante absoluto (us do contador) do 1o retorno de cada clique: o rig casa com os instantes dele (decomposicao do acrescimo).
static PAIR_T: [AtomicU64; PAIRN] = [Z64; PAIRN];
static PAIR_N: AtomicU32 = AtomicU32::new(0);

// LOG POR CLIQUE (SO MEDIDA, #0311; H-PAREAMENTO-TRAVA): para os primeiros LGN cliques de cada rodada guarda, sem formatar e sem alterar o
// caminho do audio, o que o motor viu: o instante de cada marca e do consumo dela, o que o dreno anterior ao clique descartou da captura
// (frames e pico), o pico descartado enquanto ocioso (sem marca), os quadros acima do limiar ANTES de t0, o instante e o valor da deteccao,
// do 2o retorno e do fim e o motivo do fim. Instantes em us do contador (como PAIR_T). Texto: anexo do `text(3)` (cliques.csv).
const LGN: usize = 48;
static LG_M: [AtomicU64; LGN] = [Z64; LGN];
static LG_NOW: [AtomicU64; LGN] = [Z64; LGN];
static LG_DET: [AtomicU64; LGN] = [Z64; LGN];
static LG_DET2: [AtomicU64; LGN] = [Z64; LGN];
static LG_END: [AtomicU64; LGN] = [Z64; LGN];
static LG_IDT: [AtomicU64; LGN] = [Z64; LGN];
static LG_DRN: [AtomicU32; LGN] = [Z32; LGN];
static LG_DRPK: [AtomicU32; LGN] = [Z32; LGN];
static LG_IDK: [AtomicU32; LGN] = [Z32; LGN];
static LG_IDC: [AtomicU32; LGN] = [Z32; LGN];
static LG_PRE: [AtomicU32; LGN] = [Z32; LGN];
static LG_FRM: [AtomicU32; LGN] = [Z32; LGN];
static LG_DETV: [AtomicU32; LGN] = [Z32; LGN];
static LG_WHY: [AtomicU32; LGN] = [Z32; LGN];
static LG_MN: [AtomicU32; LGN] = [Z32; LGN];
static LG_CP: [AtomicU32; LGN] = [Z32; LGN];
/// Marcas guardadas pelo rig (`mark`): instante da chamada, t0 pedido e se havia outra marca ainda nao consumida (foi sobrescrita).
static MK_N: AtomicU32 = AtomicU32::new(0);
static MK_DISC: AtomicU32 = AtomicU32::new(0);
static MK_CALL: [AtomicU64; LGN] = [Z64; LGN];
static MK_T0S: [AtomicU64; LGN] = [Z64; LGN];
static MK_OVR: [AtomicU32; LGN] = [Z32; LGN];
/// Pico (>limiar) descartado pelo dreno OCIOSO (sem marca): maior valor, instante do ultimo e quantas voltas; zerado a cada clique.
static IDL_PK: AtomicU32 = AtomicU32::new(0);
static IDL_T: AtomicU64 = AtomicU64::new(0);
static IDL_C: AtomicU32 = AtomicU32::new(0);
fn us_c(c: u64) -> u64 {
    c * 1_000_000 / timer::frequency().max(1)
}

/// Instante (contador) em que o rig terminou de escrever o clique na saida; o motor o consome (0 = nenhum).
static MARK_T0: AtomicU64 = AtomicU64::new(0);

/// O rig avisa que acabou de escrever o inicio do clique na fila de saida (so no modo MALHA).
/// `off` = quadros entre o inicio do bloco escrito e o 1o quadro do clique (fase aleatoria dentro do bloco do rig): t0 = agora + off/48 kHz.
pub fn mark(off: u32) {
    if MALHA.load(Relaxed) != 0 {
        let add = off.min(4096) as u64 * timer::frequency().max(1) / taxa();
        let c = timer::counter();
        let t0 = (c + add).max(1);
        let n = MK_N.fetch_add(1, Relaxed) as usize;
        if n < LGN {
            MK_CALL[n].store(us_c(c), Relaxed);
            MK_T0S[n].store(us_c(t0), Relaxed);
            MK_OVR[n].store((MARK_T0.load(Relaxed) != 0) as u32, Relaxed);
        }
        MARK_T0.store(t0, Relaxed);
    }
}

pub fn set_malha(on: bool) {
    set_malha_modo(on as u32);
}

/// Modo da malha: 0 desligada; 1 = cadeia do rig (processo de usuario); 2 = PASSAGEM INLINE: a propria thread de audio copia a captura
/// para a saida pacote a pacote (cadeia vazia, bloco = o que chegou, sem app, sem PRIME, sem syscall), com a porta aberta so para o clique.
pub fn set_malha_modo(m: u32) {
    if m != 0 {
        ua::cap_sync_s();
        ua::cap_sync_p();
        PAIR_N.store(0, Relaxed);
        MARK_T0.store(0, Relaxed);
        MK_N.store(0, Relaxed);
        MK_DISC.store(0, Relaxed);
        IDL_PK.store(0, Relaxed);
        IDL_C.store(0, Relaxed);
    }
    MALHA.store(m, Relaxed);
}

/// Taxa do fluxo (Hz) para converter quadros em tempo.
fn taxa() -> u64 {
    match ua::RATE.load(Relaxed) {
        0 => 48_000,
        r => r as u64,
    }
}

/// Leitura da captura do motor: pelo cursor proprio no modo MALHA, senao consome como sempre.
fn crd(dst: &mut [i32]) -> usize {
    if MALHA.load(Relaxed) != 0 {
        ua::cap_read_s(dst)
    } else {
        ua::cap_read(dst)
    }
}

/// Pares (T1, T2) em us dos cliques medidos (T2 = 0: o clique nao voltou pela cadeia), "l1,l2;" por clique.
pub fn pairs_text() -> alloc::string::String {
    use alloc::format;
    let n = PAIR_N.load(Relaxed) as usize;
    let mut out = alloc::string::String::new();
    for k in n.saturating_sub(PAIRN)..n {
        out.push_str(&format!("{},{},{};", PAIR1[k % PAIRN].load(Relaxed), PAIR2[k % PAIRN].load(Relaxed), PAIR_T[k % PAIRN].load(Relaxed)));
    }
    out
}

pub static ON: AtomicU32 = AtomicU32::new(0);
static INTERVAL_US: AtomicU32 = AtomicU32::new(200_000);
static SEQ: AtomicU32 = AtomicU32::new(0);
static WIN_N: AtomicU32 = AtomicU32::new(0);
static WIN_LOST: AtomicU32 = AtomicU32::new(0);
static WIN_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
static WIN_MAX: AtomicU32 = AtomicU32::new(0);
static ALL_N: AtomicU32 = AtomicU32::new(0);
static ALL_LOST: AtomicU32 = AtomicU32::new(0);
static ALL_MIN: AtomicU32 = AtomicU32::new(u32::MAX);
static ALL_MAX: AtomicU32 = AtomicU32::new(0);
/// Erros/underruns no inicio da janela e de tudo (para as diferencas).
static WIN_E0: AtomicU32 = AtomicU32::new(0);
static WIN_U0: AtomicU32 = AtomicU32::new(0);
static ALL_E0: AtomicU32 = AtomicU32::new(0);
static ALL_U0: AtomicU32 = AtomicU32::new(0);
/// Maior intervalo entre voltas de `feed()` em tudo (a janela usa o `MAX_GAP_US` do `usb_audio`, zerado a cada leitura).
static ALL_GAP_MAX: AtomicU32 = AtomicU32::new(0);
static ALL_GAPS5: AtomicU32 = AtomicU32::new(0);
/// Os `TOPN` MAIORES latencias do teste inteiro (exatas, em us) com o clique (seq) e o instante (ms desde `start`): daqui saem o
/// P99,9 exato (para ate 32 000 cliques) e a latencia maxima GLOBAL com o minuto em que ocorreu. Escritor unico (a thread de audio).
const TOPN: usize = 32;
static TOP_LAT: [AtomicU32; TOPN] = [Z32; TOPN];
static TOP_META: [AtomicU64; TOPN] = [Z64; TOPN];
/// Os ultimos 16 cliques acima de 3 ms: latencia, (seq << 32 | ms desde `start`) e o maior gap da thread de audio naquele momento.
const BIGN: usize = 16;
static BIG_LAT: [AtomicU32; BIGN] = [Z32; BIGN];
static BIG_META: [AtomicU64; BIGN] = [Z64; BIGN];
static BIG_GAP: [AtomicU32; BIGN] = [Z32; BIGN];
static BIG_N: AtomicU32 = AtomicU32::new(0);
static START_US: AtomicU64 = AtomicU64::new(0);

/// Liga (intervalo em ms) a medida e zera tudo.
pub fn start(interval_ms: u32) {
    for h in H_WIN.iter().chain(H_ALL.iter()) {
        h.store(0, Relaxed);
    }
    for v in [&SEQ, &WIN_N, &WIN_LOST, &ALL_N, &ALL_LOST, &ALL_GAP_MAX, &ALL_GAPS5, &WIN_MAX, &ALL_MAX] {
        v.store(0, Relaxed);
    }
    for k in 0..TOPN {
        TOP_LAT[k].store(0, Relaxed);
        TOP_META[k].store(0, Relaxed);
    }
    for k in 0..BIGN {
        BIG_LAT[k].store(0, Relaxed);
        BIG_META[k].store(0, Relaxed);
        BIG_GAP[k].store(0, Relaxed);
    }
    BIG_N.store(0, Relaxed);
    START_US.store(timer::uptime_us(), Relaxed);
    for w in WARM_US.iter() {
        w.store(0, Relaxed);
    }
    for v in [&WIN_PKMAX, &WIN_NOISE, &WIN_LOSTPK, &ALL_PKMAX, &ALL_NOISE, &ALL_LOSTPK, &WIN_FBMAX, &ALL_FBMAX] {
        v.store(0, Relaxed);
    }
    WIN_FBMIN.store(u32::MAX, Relaxed);
    ALL_FBMIN.store(u32::MAX, Relaxed);
    WIN_PKMIN.store(u32::MAX, Relaxed);
    ALL_PKMIN.store(u32::MAX, Relaxed);
    WIN_MIN.store(u32::MAX, Relaxed);
    ALL_MIN.store(u32::MAX, Relaxed);
    let (e, u) = (ua::ERRORS.load(Relaxed), ua::UNDERRUN.load(Relaxed));
    WIN_E0.store(e, Relaxed);
    ALL_E0.store(e, Relaxed);
    WIN_U0.store(u, Relaxed);
    ALL_U0.store(u, Relaxed);
    ua::MAX_GAP_US.store(0, Relaxed);
    ua::GAPS_5MS.store(0, Relaxed);
    INTERVAL_US.store(interval_ms.clamp(50, 5000) * 1000, Relaxed);
    ON.store(1, Relaxed);
}

pub fn stop() {
    ON.store(0, Relaxed);
}

fn bucket(us: u64) -> usize {
    ((us / BUCKET_US) as usize).min(BUCKETS - 1)
}

fn percentile(h: &[AtomicU32; BUCKETS], n: u32, per_mille: u32) -> u64 {
    ua::hist_percentile(BUCKETS, |i| h[i].load(Relaxed), n, per_mille) as u64 * BUCKET_US
}

/// Texto de resultados (montado fora do core 3, no contexto da syscall). `op`: 0 = janela desde a ultima leitura (e zera a
/// janela e o maior gap); 1 = tudo desde `start`; 2 = rastreio dos ultimos cliques.
pub fn text(op: u32) -> alloc::string::String {
    use alloc::format;
    match op {
        0 | 1 => {
            let win = op == 0;
            let (h, n, lost, mn, mx) = if win {
                (&H_WIN, WIN_N.load(Relaxed), WIN_LOST.load(Relaxed), WIN_MIN.load(Relaxed), WIN_MAX.load(Relaxed))
            } else {
                (&H_ALL, ALL_N.load(Relaxed), ALL_LOST.load(Relaxed), ALL_MIN.load(Relaxed), ALL_MAX.load(Relaxed))
            };
            let (e0, u0) = if win { (WIN_E0.load(Relaxed), WIN_U0.load(Relaxed)) } else { (ALL_E0.load(Relaxed), ALL_U0.load(Relaxed)) };
            let (e, u) = (ua::ERRORS.load(Relaxed), ua::UNDERRUN.load(Relaxed));
            let (gap, gaps5) = if win {
                (ua::MAX_GAP_US.load(Relaxed), ua::GAPS_5MS.load(Relaxed))
            } else {
                (ALL_GAP_MAX.load(Relaxed), ALL_GAPS5.load(Relaxed))
            };
            let (pkmin, pkmax, noise, lostpk) = if win {
                (WIN_PKMIN.load(Relaxed), WIN_PKMAX.load(Relaxed), WIN_NOISE.load(Relaxed), WIN_LOSTPK.load(Relaxed))
            } else {
                (ALL_PKMIN.load(Relaxed), ALL_PKMAX.load(Relaxed), ALL_NOISE.load(Relaxed), ALL_LOSTPK.load(Relaxed))
            };
            let (fbmin, fbmax) = if win { (WIN_FBMIN.load(Relaxed), WIN_FBMAX.load(Relaxed)) } else { (ALL_FBMIN.load(Relaxed), ALL_FBMAX.load(Relaxed)) };
            let s = format!(
                "n={n} perdidos={lost} min={} p50={} p99={} max={} erros={} underruns={} gap_max={gap} gaps5={gaps5} pk_min={} pk_max={pkmax} ruido={noise} perdido_pico={lostpk} limiar={} fb_min={} fb_max={}",
                if n == 0 { 0 } else { mn },
                percentile(h, n, 500).min(mx as u64),
                percentile(h, n, 990).min(mx as u64),
                mx,
                e.saturating_sub(e0),
                u.saturating_sub(u0),
                if pkmin == u32::MAX { 0 } else { pkmin },
                THR.load(Relaxed),
                if fbmin == u32::MAX { 0 } else { fbmin },
                fbmax,
            );
            if win {
                for v in [&WIN_PKMAX, &WIN_NOISE, &WIN_LOSTPK, &WIN_FBMAX] {
                    v.store(0, Relaxed);
                }
                WIN_FBMIN.store(u32::MAX, Relaxed);
                WIN_PKMIN.store(u32::MAX, Relaxed);
                // acumula o gap da janela no total e zera a janela
                ALL_GAP_MAX.fetch_max(ua::MAX_GAP_US.load(Relaxed), Relaxed);
                ALL_GAPS5.fetch_add(ua::GAPS_5MS.load(Relaxed), Relaxed);
                ua::MAX_GAP_US.store(0, Relaxed);
                ua::GAPS_5MS.store(0, Relaxed);
                for b in H_WIN.iter() {
                    b.store(0, Relaxed);
                }
                WIN_N.store(0, Relaxed);
                WIN_LOST.store(0, Relaxed);
                WIN_MIN.store(u32::MAX, Relaxed);
                WIN_MAX.store(0, Relaxed);
                WIN_E0.store(e, Relaxed);
                WIN_U0.store(u, Relaxed);
            }
            s
        }
        3 => {
            // extremos GLOBAIS: P99,9 exato (pelo top-N) e a maior latencia com o minuto; cliques acima de 3 ms
            let n = ALL_N.load(Relaxed);
            let mut top: [(u32, u64); TOPN] = [(0, 0); TOPN];
            for k in 0..TOPN {
                top[k] = (TOP_LAT[k].load(Relaxed), TOP_META[k].load(Relaxed));
            }
            top.sort_unstable_by(|a, b| b.0.cmp(&a.0));
            let rank = ((n as u64 * 1 + 999) / 1000).max(1) as usize; // posicao (1 = maior) do P99,9: ceil(n * 0,001)
            let (p999, exato) = if rank <= TOPN { (top[rank - 1].0 as u64, true) } else { (percentile(&H_ALL, n, 999).min(top[0].0 as u64), false) };
            let minute = |meta: u64| (meta & 0xFFFF_FFFF) / 60_000 + 1;
            let mut out = format!(
                "n={n} p999={p999} p999_exato={} max={} max_seq={} max_minuto={} acima_3ms={}\n",
                exato as u32,
                top[0].0,
                top[0].1 >> 32,
                minute(top[0].1),
                BIG_N.load(Relaxed)
            );
            out.push_str(&format!("aquecimento descartado (us, 0 = perdido): {}
", (0..WARMUP.load(Relaxed).min(8) as usize).map(|k| alloc::format!("{}", WARM_US[k].load(Relaxed))).collect::<alloc::vec::Vec<_>>().join(" ")));
            for t in top.iter().take(5) {
                out.push_str(&format!("top lat={} seq={} minuto={}\n", t.0, t.1 >> 32, minute(t.1)));
            }
            let nb = BIG_N.load(Relaxed) as usize;
            for k in nb.saturating_sub(BIGN)..nb {
                let i = k % BIGN;
                out.push_str(&format!(
                    "grande lat={} seq={} minuto={} gap_us={}\n",
                    BIG_LAT[i].load(Relaxed),
                    BIG_META[i].load(Relaxed) >> 32,
                    minute(BIG_META[i].load(Relaxed)),
                    BIG_GAP[i].load(Relaxed)
                ));
            }
            out.push_str(&log_clique_text());
            out
        }
        3 => {
            // CSV por clique (bloqueio13): seq, resultado, tw (us desde o boot), escrita->saida_submetida, escrita->captura, escrita->deteccao (us)
            let f = timer::frequency().max(1);
            let us = |a: u64, b: u64| (b.saturating_sub(a)) * 1_000_000 / f;
            let total = SEQ.load(Relaxed) as usize;
            let mut out = alloc::string::String::from("seq,res,tw_us,tw_ts_us,tw_tc_us,tw_td_us\n");
            for k in total.saturating_sub(400)..total {
                let r = &RECS[k % REC];
                if r.seq.load(Relaxed) as usize != k {
                    continue;
                }
                let (tw, ts, tc, td) = (r.tw.load(Relaxed), r.ts.load(Relaxed), r.tc.load(Relaxed), r.td.load(Relaxed));
                out.push_str(&format!("{k},{},{},{},{},{}\n", r.res.load(Relaxed), tw * 1_000_000 / f, us(tw, ts), us(tw, tc), us(tw, td)));
            }
            out
        }
        _ => {
            let f = timer::frequency().max(1);
            let us = |a: u64, b: u64| (b.saturating_sub(a)) * 1_000_000 / f;
            let total = SEQ.load(Relaxed) as usize;
            let mut out = alloc::string::String::new();
            for k in total.saturating_sub(8)..total {
                let r = &RECS[k % REC];
                if r.seq.load(Relaxed) as usize != k {
                    continue;
                }
                let (tw, ts, tc, td) = (r.tw.load(Relaxed), r.ts.load(Relaxed), r.tc.load(Relaxed), r.td.load(Relaxed));
                out.push_str(&format!(
                    "#{k} {}: escrita->saida_submetida {} us, ->captura {} us, ->deteccao {} us{}",
                    if r.res.load(Relaxed) == 1 { "ok" } else { "PERDIDO" },
                    us(tw, ts),
                    us(tw, tc),
                    us(tw, td),
                    "\n"
                ));
            }
            out
        }
    }
}

/// Texto do log por clique (anexo do cliques.csv): `mk` = marcas do rig, `clq` = um registro por clique do motor (tempos em us do contador;
/// `consumo_menos_marca` = consumo - marca (negativo: a marca esta no futuro); `det_dt` = deteccao - marca; `why`: 1 = 2o retorno + 3 ms, 2 = 80 ms sem 2o retorno, 3 = sem deteccao em 500 ms).
fn log_clique_text() -> alloc::string::String {
    use alloc::format;
    let mut out = alloc::string::String::new();
    let nm = (MK_N.load(Relaxed) as usize).min(LGN);
    out.push_str(&format!("mk_total={} descartadas_marca_velha={} registradas={}\n", MK_N.load(Relaxed), MK_DISC.load(Relaxed), nm));
    out.push_str("mk,i,chamada_us,t0_us,sobrescreveu_pendente\n");
    for i in 0..nm {
        out.push_str(&format!("mk,{i},{},{},{}\n", MK_CALL[i].load(Relaxed), MK_T0S[i].load(Relaxed), MK_OVR[i].load(Relaxed)));
    }
    let nc = (SEQ.load(Relaxed) as usize).min(LGN);
    out.push_str("clq,k,marca_us,consumo_us,consumo_menos_marca_us,dreno_quadros,dreno_pico,ocioso_pico,ocioso_t_us,ocioso_voltas,pre_t0,quadros_ate_det,det_us,det_dt_us,det_valor,det2_us,lat2_us,fim_us,why,marcas_ate_aqui,cap_pos\n");
    for k in 0..nc {
        let (m, now, d, d2) = (LG_M[k].load(Relaxed), LG_NOW[k].load(Relaxed), LG_DET[k].load(Relaxed), LG_DET2[k].load(Relaxed));
        out.push_str(&format!(
            "clq,{k},{m},{now},{},{},{},{},{},{},{},{},{d},{},{},{d2},{},{},{},{},{}\n",
            now as i64 - m as i64,
            LG_DRN[k].load(Relaxed),
            LG_DRPK[k].load(Relaxed),
            LG_IDK[k].load(Relaxed),
            LG_IDT[k].load(Relaxed),
            LG_IDC[k].load(Relaxed),
            LG_PRE[k].load(Relaxed),
            LG_FRM[k].load(Relaxed),
            if d != 0 { d.saturating_sub(m) } else { 0 },
            LG_DETV[k].load(Relaxed),
            if d2 != 0 && d != 0 { d2.saturating_sub(d) } else { 0 },
            LG_END[k].load(Relaxed),
            LG_WHY[k].load(Relaxed),
            LG_MN[k].load(Relaxed),
            LG_CP[k].load(Relaxed)
        ));
    }
    out
}

/// Estado do motor, mantido na thread de audio (pilha dela: nada compartilhado fora dos atomicos acima).
pub struct SoakEngine {
    phase: u8,
    next: u64,
    t0: u64,
    cur: usize,
    submitted: bool,
    /// Maior |canal 0| visto desde a escrita do clique (a janela inteira de espera, mesmo sem deteccao).
    peak: i32,
    /// Ruido de fundo: maior |canal 0| lido entre cliques (a partir de 20 ms depois do fim do clique anterior).
    noise_acc: i32,
    noise_last: i32,
    quiet_from: u64,
    /// Detectado: instante da deteccao e latencia; o motor segue lendo por 3 ms para achar o PICO do clique.
    det: bool,
    det_at: u64,
    lat_us: u32,
    last_mf: u32,
    /// Modo MALHA: 2o retorno (o clique pela cadeia do rig).
    det2: bool,
    det2_at: u64,
    /// Passagem inline: quadros do clique que faltam escrever.
    click_left: u32,
    /// Passagem inline: posicao absoluta (quadros da captura) do 1o retorno; a porta deixa passar so o clique a partir dela.
    det_pos: u32,
    lat2: u32,
    quiet_run: u32,
    armed2: bool,
    /// Log por clique: indice do registro (seq) e contadores do clique em curso.
    lg_i: usize,
    lg_pre: u32,
    lg_frm: u32,
}

impl SoakEngine {
    pub const fn new() -> Self {
        SoakEngine { phase: 0, next: 0, t0: 0, cur: 0, submitted: false, peak: 0, noise_acc: 0, noise_last: 0, quiet_from: 0, det: false, det_at: 0, lat_us: 0, last_mf: u32::MAX, det2: false, det2_at: 0, lat2: 0, quiet_run: 0, armed2: false, click_left: 0, det_pos: 0, lg_i: LGN, lg_pre: 0, lg_frm: 0 }
    }

    /// Uma volta do motor. Sem alocar, sem travar, sem formatar.
    pub fn tick(&mut self) {
        self.tick_med();
        if MALHA.load(Relaxed) == 2 && ON.load(Relaxed) != 0 {
            self.passagem();
        }
    }

    /// Passagem inline (modo 2): copia o que o detector ja leu para a saida, um pacote por vez. Porta: so passa o 1o retorno do clique
    /// (ate 3 ms depois de detectado), o resto sai em silencio (sem realimentar a malha fisica). O clique de medida e escrito AQUI, no
    /// lugar das amostras (nao somado a fila, que cresceria a cada clique), e a marca t0 e o instante em que ele entra na fila.
    fn passagem(&mut self) {
        let f = timer::frequency().max(1);
        let mut rd = [0i32; 256];
        loop {
            let n = ua::cap_read_p(&mut rd);
            if n == 0 {
                return;
            }
            let now = timer::counter();
            // clique curto (0,25 ms) para o 2o retorno nao se sobrepor ao 1o: o round trip direto e ~0,5..1,6 ms
            let clen = (12 * taxa() / 48_000) as u32;
            if self.phase == 0 && self.click_left == 0 && now >= self.next {
                self.click_left = clen;
            }
            let base = ua::cap_pos_p().wrapping_sub(n as u32);
            let porta_ok = self.phase == 1 && self.det && !self.det2;
            let mut out = [0i32; 256];
            let mut marca: Option<usize> = None;
            for i in 0..n {
                let pos = base.wrapping_add(i as u32);
                let porta = porta_ok && pos.wrapping_sub(self.det_pos) < clen + 6;
                let v = if self.click_left > 0 {
                    if self.click_left == clen {
                        marca = Some(i);
                    }
                    self.click_left -= 1;
                    6_000_000
                } else if porta {
                    rd[2 * i]
                } else {
                    0
                };
                out[2 * i] = v;
                out[2 * i + 1] = v;
            }
            let antes = ua::pcm_frames() as u64;
            ua::pcm_write(&out[..2 * n]);
            if let Some(o) = marca {
                MARK_T0.store((timer::counter() + (antes + o as u64) * f / taxa()).max(1), Relaxed);
            }
        }
    }

    fn tick_med(&mut self) {
        if ON.load(Relaxed) == 0 {
            self.phase = 0;
            unsafe { (*CONT_ST.0.get()).active = false };
            // sentinela: ao ligar de novo o primeiro MFINDEX lido NAO conta como "mudou" (senao o clique #0 saia sem alinhar)
            self.last_mf = u32::MAX;
            return;
        }
        let f = timer::frequency().max(1);
        let now = timer::counter();
        // faixa do feedback (cada volta; leitura de atomico)
        let fb = ua::FB_VALUE.load(Relaxed);
        if fb != 0 {
            WIN_FBMIN.fetch_min(fb, Relaxed);
            WIN_FBMAX.fetch_max(fb, Relaxed);
            ALL_FBMIN.fetch_min(fb, Relaxed);
            ALL_FBMAX.fetch_max(fb, Relaxed);
        }
        if CONT.load(Relaxed) != 0 {
            self.tick_cont();
            return;
        }
        if self.phase == 0 {
            // MALHA: quem escreve o clique e o rig (na fila de saida dele, como o audio real); aqui so se espera a MARCA
            let marca = MALHA.load(Relaxed) != 0;
            let mut m = 0u64;
            if marca {
                m = MARK_T0.swap(0, Relaxed);
                if m == 0 {
                    let mut rd = [0i32; 256];
                    let thr = THR.load(Relaxed) as i32;
                    loop {
                        let n = crd(&mut rd);
                        if n == 0 {
                            break;
                        }
                        // so medida: pico acima do limiar descartado aqui (um retorno de clique comido pelo dreno ocioso)
                        let mx = (0..n).map(|i| rd[2 * i].abs()).max().unwrap_or(0);
                        if mx > thr {
                            IDL_C.fetch_add(1, Relaxed);
                            if mx as u32 > IDL_PK.load(Relaxed) {
                                IDL_PK.store(mx as u32, Relaxed);
                            }
                            IDL_T.store(us_c(timer::counter()), Relaxed);
                        }
                    }
                    return;
                }
                if now > m && now - m > f / 20 {
                    MK_DISC.fetch_add(1, Relaxed);
                    return; // marca velha (o motor estava ocupado): descarta
                }
            }
            // sem MFINDEX (QEMU/aparelho falso) o alinhamento nao se aplica
            let align = ALIGN.load(Relaxed) != 0 && ua::MFINDEX_ADDR.load(Relaxed) != 0;
            let mf = if align { ua::mfindex() } else { 0 };
            let boundary = self.last_mf != u32::MAX && mf != self.last_mf;
            self.last_mf = mf;
            if !marca && now < self.next {
                // entre cliques: le a captura SEM clique para medir o ruido de fundo (so depois de 20 ms de silencio)
                let mut rd = [0i32; 256];
                let n = crd(&mut rd);
                if now >= self.quiet_from {
                    for i in 0..n {
                        self.noise_acc = self.noise_acc.max(rd[2 * i].abs());
                    }
                }
                return;
            }
            // alinhado: so escreve logo depois de o MFINDEX mudar (inicio de um microquadro)
            // espera ate 10 ms por um microquadro novo; se o MFINDEX nao andar, escreve assim mesmo (nao trava a medida)
            if !marca && align && !boundary && now < self.next + f / 100 {
                return;
            }
            let mut rd = [0i32; 256];
            let (mut drn, mut drpk) = (0u32, 0i32);
            loop {
                // drena a captura antes do clique (como o audio lat); so medida: conta quadros e pico descartados
                let n = crd(&mut rd);
                if n == 0 {
                    break;
                }
                drn += n as u32;
                for i in 0..n {
                    drpk = drpk.max(rd[2 * i].abs());
                }
            }
            self.noise_last = self.noise_acc;
            self.noise_acc = 0;
            let click = [6_000_000i32; 96];
            let seq = SEQ.load(Relaxed);
            self.cur = seq as usize % REC;
            let r = &RECS[self.cur];
            self.t0 = if marca { m } else { timer::counter() };
            r.seq.store(seq, Relaxed);
            r.res.store(0, Relaxed);
            r.tw.store(self.t0, Relaxed);
            r.ts.store(0, Relaxed);
            r.tc.store(0, Relaxed);
            r.td.store(0, Relaxed);
            SEQ.store(seq + 1, Relaxed);
            self.next = self.t0 + INTERVAL_US.load(Relaxed) as u64 * f / 1_000_000;
            self.peak = 0;
            self.det = false;
            self.det2 = false;
            self.lat2 = 0;
            self.quiet_run = 0;
            self.armed2 = false;
            self.lg_i = seq as usize;
            self.lg_pre = 0;
            self.lg_frm = 0;
            if self.lg_i < LGN {
                let i = self.lg_i;
                LG_M[i].store(if marca { us_c(m) } else { 0 }, Relaxed);
                LG_NOW[i].store(us_c(now), Relaxed);
                LG_DRN[i].store(drn, Relaxed);
                LG_DRPK[i].store(drpk as u32, Relaxed);
                LG_IDK[i].store(IDL_PK.load(Relaxed), Relaxed);
                LG_IDT[i].store(IDL_T.load(Relaxed), Relaxed);
                LG_IDC[i].store(IDL_C.load(Relaxed), Relaxed);
                for a in [&LG_PRE, &LG_FRM, &LG_DETV, &LG_WHY] {
                    a[i].store(0, Relaxed);
                }
                for a in [&LG_DET, &LG_DET2, &LG_END] {
                    a[i].store(0, Relaxed);
                }
                LG_MN[i].store(MK_N.load(Relaxed), Relaxed);
                LG_CP[i].store(ua::cap_pos_s(), Relaxed);
            }
            IDL_PK.store(0, Relaxed);
            IDL_C.store(0, Relaxed);
            IDL_T.store(0, Relaxed);
            if marca {
                r.ts.store(m, Relaxed);
                self.submitted = true;
                self.phase = 1;
                return;
            }
            if ua::pcm_write(&click) < 48 {
                self.finish(false, 0);
                return;
            }
            self.submitted = false;
            self.phase = 1;
            return;
        }
        let r = &RECS[self.cur];
        if !self.submitted && ua::pcm_frames() == 0 {
            r.ts.store(timer::counter(), Relaxed);
            self.submitted = true;
        }
        let thr = THR.load(Relaxed) as i32;
        let mut rd = [0i32; 256];
        let pos0 = ua::cap_pos_s();
        let n = crd(&mut rd);
        let malha = MALHA.load(Relaxed) != 0;
        for i in 0..n {
            let v = rd[2 * i].abs();
            // o pico e do 1o clique (3 ms depois da deteccao); o 2o retorno, no modo MALHA, nao entra nele
            if !self.det || !malha || now.saturating_sub(self.det_at) <= f * 3 / 1000 {
                self.peak = self.peak.max(v);
            }
            if !self.det {
                self.lg_frm += 1;
                // a marca t0 pode estar no futuro (o clique ainda na fila); acima do limiar antes dela nao e o clique
                if v > thr && timer::counter() < self.t0 {
                    self.lg_pre += 1;
                }
                if v > thr && timer::counter() >= self.t0 {
                    let td = timer::counter();
                    if self.lg_i < LGN {
                        LG_DET[self.lg_i].store(us_c(td), Relaxed);
                        LG_DETV[self.lg_i].store(v as u32, Relaxed);
                    }
                    r.tc.store(ua::CAP_LAST_PUSH.load(Relaxed), Relaxed);
                    r.td.store(td, Relaxed);
                    self.det = true;
                    self.det_at = td;
                    self.det_pos = pos0.wrapping_add(i as u32);
                    self.lat_us = ((td - self.t0) * 1_000_000 / f) as u32;
                }
            } else if malha && !self.det2 {
                // 2o retorno: primeiro quadro acima do limiar depois de >= 0,5 ms (24 quadros) de silencio que se seguiu ao 1o clique
                if v > thr {
                    if self.armed2 {
                        let td = timer::counter();
                        self.det2 = true;
                        self.det2_at = td;
                        if self.lg_i < LGN {
                            LG_DET2[self.lg_i].store(us_c(td), Relaxed);
                        }
                        self.lat2 = ((td - self.det_at) * 1_000_000 / f).max(1) as u32;
                    } else {
                        self.quiet_run = 0;
                    }
                } else {
                    self.quiet_run += 1;
                    if self.quiet_run as u64 >= if MALHA.load(Relaxed) == 2 { 12 } else { 24 } * taxa() / 48_000 {
                        self.armed2 = true;
                    }
                }
            }
        }
        // MALHA: espera o 2o retorno (ate 80 ms) e mais 3 ms; senao o clique nao voltou pela cadeia (T2 = 0)
        if malha {
            if self.det && ((self.det2 && now.saturating_sub(self.det2_at) > f * 3 / 1000) || now.saturating_sub(self.det_at) > f * 80 / 1000) {
                self.finish(true, self.lat_us);
                return;
            }
        } else if self.det && now - self.det_at > f * 3 / 1000 {
            // detectado: continua 3 ms so para medir o pico do clique (o clique tem 1 ms); a latencia ja esta fixada
            self.finish(true, self.lat_us);
            return;
        }
        if !self.det && now.saturating_sub(self.t0) > f / 2 {
            self.finish(false, 0);
        }
    }

    /// Uma volta do modo continuo: consome os quadros de captura que chegaram, correlaciona cada um com a saida anterior (ate 255 quadros
    /// atras) e gera um quadro de saida por quadro consumido. A cada 100 ms fecha uma janela e registra a latencia dela (como se fosse um clique).
    fn tick_cont(&mut self) {
        let c = unsafe { &mut *CONT_ST.0.get() };
        let mut rd = [0i32; 256];
        if !c.active {
            while ua::cap_read(&mut rd) > 0 {}
            c.acc = [0; LAGS];
            c.sg = [0; SGN];
            c.off = (ua::RATE.load(Relaxed).max(8000) as usize * 3 / 2000).max(1);
            c.idx = 0;
            c.win_n = 0;
            c.peak = 0;
            c.active = true;
            return;
        }
        let n = ua::cap_read(&mut rd);
        if n == 0 {
            return;
        }
        let mut out = [0i32; 256];
        for k in 0..n {
            let cv = rd[2 * k] as i64;
            c.peak = c.peak.max(rd[2 * k].abs());
            let o = c.idx;
            for i in 0..LAGS {
                let s = c.sg[(o.wrapping_sub((c.off + i) as u64) & (SGN as u64 - 1)) as usize] as i64;
                c.acc[i] += s * cv;
            }
            // proximo quadro de saida: xorshift32, 1 bit
            let mut x = c.rng;
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            c.rng = x;
            let s: i8 = if x & 0x8000_0000 != 0 { 1 } else { -1 };
            c.sg[(o & (SGN as u64 - 1)) as usize] = s;
            out[2 * k] = s as i32 * CONT_AMP;
            out[2 * k + 1] = s as i32 * CONT_AMP;
            c.idx += 1;
            c.win_n += 1;
        }
        ua::pcm_write(&out[..2 * n]);
        let rate = ua::RATE.load(Relaxed).max(8000);
        if c.win_n >= rate / 10 {
            // pico da correlacao e confianca (pico contra a media do |resto|)
            let (mut p, mut y0) = (0usize, i64::MIN);
            for i in 0..LAGS {
                if c.acc[i] > y0 {
                    y0 = c.acc[i];
                    p = i;
                }
            }
            let mut sum = 0i64;
            for i in 0..LAGS {
                if i + 8 < p || i > p + 8 {
                    sum += c.acc[i].abs();
                }
            }
            let mean = sum / (LAGS as i64 - 18).max(1);
            let ok = y0 > 8 * mean.max(1) && p >= 1 && p + 1 < LAGS;
            let seq = SEQ.load(Relaxed);
            self.cur = seq as usize % REC;
            RECS[self.cur].seq.store(seq, Relaxed);
            SEQ.store(seq + 1, Relaxed);
            self.peak = c.peak;
            self.noise_last = 0;
            if ok {
                let (ym, yp) = (c.acc[p - 1], c.acc[p + 1]);
                let den = ym - 2 * y0 + yp; // < 0 num pico
                // interpolacao parabolica: deslocamento do pico em milesimos de quadro = 500 * (yp - ym) / (-den)
                let pos = (c.off + p) as i64 * 1000 + (500 * (yp - ym) / (-den).max(1)).clamp(-500, 500);
                let us = (pos * 1000 / rate as i64).max(0) as u32;
                self.finish(true, us);
            } else {
                self.finish(false, 0);
            }
            c.acc = [0; LAGS];
            c.win_n = 0;
            c.peak = 0;
        }
    }

    fn finish(&mut self, ok: bool, us: u32) {
        if self.lg_i < LGN {
            let i = self.lg_i;
            LG_END[i].store(us_c(timer::counter()), Relaxed);
            LG_WHY[i].store(if !self.det { 3 } else if self.det2 { 1 } else { 2 }, Relaxed);
            LG_PRE[i].store(self.lg_pre, Relaxed);
            LG_FRM[i].store(self.lg_frm, Relaxed);
        }
        RECS[self.cur].res.store(if ok { 1 } else { 2 }, Relaxed);
        // AQUECIMENTO: as primeiras medidas depois de ligar (clique #0 do minuto 1: 1713 e 1629 us contra 1635 e 1510 no resto) NAO entram
        // nas estatisticas; ficam em WARM_US para serem mostradas
        let seq0 = SEQ.load(Relaxed).wrapping_sub(1);
        if (seq0 as usize) < WARMUP.load(Relaxed) as usize && (seq0 as usize) < WARM_US.len() {
            WARM_US[seq0 as usize].store(if ok { us } else { 0 }, Relaxed);
            self.quiet_from = timer::counter() + timer::frequency().max(1) / 50;
            self.phase = 0;
            return;
        }
        self.quiet_from = timer::counter() + timer::frequency().max(1) / 50; // o ruido so conta 20 ms depois
        if MALHA.load(Relaxed) != 0 {
            let i = PAIR_N.fetch_add(1, Relaxed) as usize % PAIRN;
            PAIR1[i].store(if ok { us } else { 0 }, Relaxed);
            PAIR2[i].store(self.lat2, Relaxed);
            PAIR_T[i].store(self.det_at * 1_000_000 / timer::frequency().max(1), Relaxed);
        }
        let (pk, nz) = (self.peak as u32, self.noise_last as u32);
        WIN_NOISE.fetch_max(nz, Relaxed);
        ALL_NOISE.fetch_max(nz, Relaxed);
        if ok {
            WIN_PKMIN.fetch_min(pk, Relaxed);
            ALL_PKMIN.fetch_min(pk, Relaxed);
            WIN_PKMAX.fetch_max(pk, Relaxed);
            ALL_PKMAX.fetch_max(pk, Relaxed);
        } else {
            WIN_LOSTPK.fetch_max(pk, Relaxed);
            ALL_LOSTPK.fetch_max(pk, Relaxed);
        }
        if ok {
            H_WIN[bucket(us as u64)].fetch_add(1, Relaxed);
            H_ALL[bucket(us as u64)].fetch_add(1, Relaxed);
            WIN_N.fetch_add(1, Relaxed);
            ALL_N.fetch_add(1, Relaxed);
            WIN_MIN.fetch_min(us, Relaxed);
            ALL_MIN.fetch_min(us, Relaxed);
            WIN_MAX.fetch_max(us, Relaxed);
            ALL_MAX.fetch_max(us, Relaxed);
            // top-N das maiores latencias (substitui a menor delas se esta for maior): sem alocar, sem travar
            let t_ms = (timer::uptime_us().saturating_sub(START_US.load(Relaxed)) / 1000) as u32;
            let seq = SEQ.load(Relaxed).wrapping_sub(1);
            let (mut mi, mut mv) = (0usize, u32::MAX);
            for k in 0..TOPN {
                let v = TOP_LAT[k].load(Relaxed);
                if v < mv {
                    mv = v;
                    mi = k;
                }
            }
            if us > mv {
                TOP_LAT[mi].store(us, Relaxed);
                TOP_META[mi].store(((seq as u64) << 32) | t_ms as u64, Relaxed);
            }
            if us > 3000 {
                let k = BIG_N.fetch_add(1, Relaxed) as usize % BIGN;
                BIG_LAT[k].store(us, Relaxed);
                BIG_META[k].store(((seq as u64) << 32) | t_ms as u64, Relaxed);
                BIG_GAP[k].store(ua::MAX_GAP_US.load(Relaxed), Relaxed);
            }
        } else {
            WIN_LOST.fetch_add(1, Relaxed);
            ALL_LOST.fetch_add(1, Relaxed);
        }
        self.phase = 0;
    }
}
