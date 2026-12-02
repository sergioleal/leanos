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
/// Histograma de latencias: 320 baldes de 25 us (0 a 8 ms; acima disso cai no ultimo).
pub const BUCKET_US: u64 = 25;
pub const BUCKETS: usize = 320;
const THRESHOLD: i32 = 60_000;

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
    if n == 0 {
        return 0;
    }
    let target = ((n as u64 * per_mille as u64 + 999) / 1000).max(1);
    let mut acc = 0u64;
    for (i, b) in h.iter().enumerate() {
        acc += b.load(Relaxed) as u64;
        if acc >= target {
            return i as u64 * BUCKET_US + BUCKET_US / 2;
        }
    }
    BUCKETS as u64 * BUCKET_US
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
            let s = format!(
                "n={n} perdidos={lost} min={} p50={} p99={} max={} erros={} underruns={} gap_max={gap} gaps5={gaps5}",
                if n == 0 { 0 } else { mn },
                percentile(h, n, 500),
                percentile(h, n, 990),
                mx,
                e.saturating_sub(e0),
                u.saturating_sub(u0),
            );
            if win {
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
            let (p999, exato) = if rank <= TOPN { (top[rank - 1].0 as u64, true) } else { (percentile(&H_ALL, n, 999), false) };
            let minute = |meta: u64| (meta & 0xFFFF_FFFF) / 60_000 + 1;
            let mut out = format!(
                "n={n} p999={p999} p999_exato={} max={} max_seq={} max_minuto={} acima_3ms={}\n",
                exato as u32,
                top[0].0,
                top[0].1 >> 32,
                minute(top[0].1),
                BIG_N.load(Relaxed)
            );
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

/// Estado do motor, mantido na thread de audio (pilha dela: nada compartilhado fora dos atomicos acima).
pub struct SoakEngine {
    phase: u8,
    next: u64,
    t0: u64,
    cur: usize,
    submitted: bool,
}

impl SoakEngine {
    pub const fn new() -> Self {
        SoakEngine { phase: 0, next: 0, t0: 0, cur: 0, submitted: false }
    }

    /// Uma volta do motor. Sem alocar, sem travar, sem formatar.
    pub fn tick(&mut self) {
        if ON.load(Relaxed) == 0 {
            self.phase = 0;
            return;
        }
        let f = timer::frequency().max(1);
        let now = timer::counter();
        if self.phase == 0 {
            if now < self.next {
                return;
            }
            let mut rd = [0i32; 256];
            while ua::cap_read(&mut rd) > 0 {} // drena a captura antes do clique (como o audio lat)
            let click = [6_000_000i32; 96];
            let seq = SEQ.load(Relaxed);
            self.cur = seq as usize % REC;
            let r = &RECS[self.cur];
            self.t0 = timer::counter();
            r.seq.store(seq, Relaxed);
            r.res.store(0, Relaxed);
            r.tw.store(self.t0, Relaxed);
            r.ts.store(0, Relaxed);
            r.tc.store(0, Relaxed);
            r.td.store(0, Relaxed);
            SEQ.store(seq + 1, Relaxed);
            self.next = self.t0 + INTERVAL_US.load(Relaxed) as u64 * f / 1_000_000;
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
        let mut rd = [0i32; 256];
        let n = ua::cap_read(&mut rd);
        for i in 0..n {
            if rd[2 * i].abs() > THRESHOLD {
                let td = timer::counter();
                r.tc.store(ua::CAP_LAST_PUSH.load(Relaxed), Relaxed);
                r.td.store(td, Relaxed);
                let us = (td - self.t0) * 1_000_000 / f;
                self.finish(true, us as u32);
                return;
            }
        }
        if now - self.t0 > f / 2 {
            self.finish(false, 0);
        }
    }

    fn finish(&mut self, ok: bool, us: u32) {
        RECS[self.cur].res.store(if ok { 1 } else { 2 }, Relaxed);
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
