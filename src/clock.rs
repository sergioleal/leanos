//! Relógio de parede por software: segundos desde 1970-01-01 (UTC) = uma base + o uptime.
//!
//! O Pi 500 tem RTC com pilha, mas ainda não o usamos. Por isso a hora vale só aproximadamente:
//! começa na hora em que o kernel foi COMPILADO, avança com o uptime, o usuário a acerta com o comando
//! `date` do shell e ela é guardada em /state/clock.bin ao reiniciar/desligar (e relida no boot, sem
//! nunca voltar atrás). Serve para as datas dos arquivos (FAT) e para o `date`.

use crate::arch::timer;
use core::sync::atomic::{AtomicU64, Ordering};

/// Segundos unix que o relógio marcava com 0 s de uptime.
static BASE: AtomicU64 = AtomicU64::new(0);

fn uptime_secs() -> u64 {
    timer::uptime_us() / 1_000_000
}

/// Segundos unix agora.
pub fn now() -> u64 {
    BASE.load(Ordering::Relaxed) + uptime_secs()
}

/// Acerta o relógio.
pub fn set(unix: u64) {
    BASE.store(unix.saturating_sub(uptime_secs()), Ordering::Relaxed);
}

/// Boot: começa na hora da compilação e, se houver uma hora guardada mais nova, usa ela.
pub fn init() {
    let build = option_env!("LEANOS_BUILD_TIME").and_then(|s| s.parse::<u64>().ok()).unwrap_or(1_700_000_000);
    set(build);
    if let Some(saved) = crate::state::get("clock").filter(|d| d.len() == 8) {
        let t = u64::from_le_bytes(saved[..8].try_into().unwrap());
        if t > now() {
            set(t);
        }
    }
}

/// Põe a hora atual no estado "clock" (o `state::persist` grava em /state/clock.bin).
pub fn save() {
    crate::state::put("clock", &now().to_le_bytes());
}

/// (ano, mês, dia, hora, minuto, segundo) de um instante unix (algoritmo de Howard Hinnant).
pub fn civil(unix: u64) -> (u32, u32, u32, u32, u32, u32) {
    let days = (unix / 86_400) as i64;
    let rem = (unix % 86_400) as u32;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + if m <= 2 { 1 } else { 0 }) as u32;
    (y, m, d, rem / 3600, rem / 60 % 60, rem % 60)
}

/// Data e hora no formato do FAT: (data, hora). O FAT guarda de 1980 a 2107, em passos de 2 s.
pub fn fat_now() -> (u16, u16) {
    let (y, m, d, hh, mm, ss) = civil(now());
    let y = y.clamp(1980, 2107);
    (((y - 1980) << 9 | m << 5 | d) as u16, (hh << 11 | mm << 5 | ss / 2) as u16)
}
