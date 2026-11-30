//! ulib::stats: números do sistema para painéis e monitores (syscall `stats`): carga de cada núcleo,
//! temperatura, clock medido e estrangulamento (do firmware), memória e threads.
//!
//! A carga vem de contadores, não de porcentagens prontas: `idle` é o tempo (em ticks do kernel) que
//! cada núcleo passou ocioso desde o boot. Leia duas vezes e compare:
//!
//! ```ignore
//! let a = ulib::stats::read().unwrap();  /* ...espera... */  let b = ulib::stats::read().unwrap();
//! let dms = b.uptime_ms - a.uptime_ms;
//! let ocioso_ms = (b.idle[0] - a.idle[0]) * 1000 / b.tick_hz;
//! let ocupado_pct = 100 - ocioso_ms * 100 / dms;   // do núcleo 0
//! ```

use crate::{sys, syscall6, ERR};

/// Uma leitura dos números do sistema.
#[derive(Clone, Copy, Default)]
pub struct Stats {
    pub uptime_ms: u64,
    /// Ticks ociosos de cada núcleo desde o boot (só os `cores` primeiros valem).
    pub idle: [u64; 4],
    pub cores: u32,
    /// Temperatura do SoC em milésimos de grau Celsius (None sem sensor, como no QEMU).
    pub temp_millic: Option<u32>,
    /// Clock do ARM medido pelo firmware, em Hz.
    pub clock_hz: Option<u32>,
    /// Flags de estrangulamento do firmware (bit 0 subtensão agora, 1 freq. limitada, 2 estrangulado,
    /// 3 limite térmico; bits 16-19 = o mesmo "já ocorreu desde o boot").
    pub throttled: Option<u32>,
    pub ram_free_kib: u64,
    pub ram_total_kib: u64,
    pub heap_used_kib: u64,
    pub heap_free_kib: u64,
    pub threads: u32,
    /// Ticks do kernel por segundo (para converter `idle`).
    pub tick_hz: u64,
}

/// Lê os números do sistema. (As leituras do firmware são guardadas por ~0,5 s no kernel.)
pub fn read() -> Option<Stats> {
    let mut raw = [0u64; 16];
    let n = syscall6(sys::STATS, raw.as_mut_ptr() as u64, core::mem::size_of_val(&raw) as u64, 0, 0, 0, 0);
    if n == ERR || (n as usize) < core::mem::size_of_val(&raw) {
        return None;
    }
    let opt = |v: u64| (v != u64::MAX).then_some(v as u32);
    Some(Stats {
        uptime_ms: raw[0],
        idle: [raw[1], raw[2], raw[3], raw[4]],
        cores: raw[5] as u32,
        temp_millic: opt(raw[6]),
        clock_hz: opt(raw[7]),
        throttled: opt(raw[8]),
        ram_free_kib: raw[9],
        ram_total_kib: raw[10],
        heap_used_kib: raw[11],
        heap_free_kib: raw[12],
        threads: raw[13] as u32,
        tick_hz: raw[14].max(1),
    })
}
