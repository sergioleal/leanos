//! ulib::clock: o relógio de parede do sistema (segundos desde 1970-01-01 UTC).
//!
//! É um relógio por software: começa na hora em que o kernel foi compilado, avança com o uptime, o
//! usuário o acerta (`date` no shell) e ele é guardado em /state/clock.bin ao reiniciar/desligar.
//! Serve para as datas dos arquivos e para mostrar a hora; não é exato.

use crate::{sys, syscall6, ERR};

/// Segundos unix agora.
pub fn now() -> u64 {
    syscall6(sys::STATE, 4, 0, 0, 0, 0, 0)
}

/// Acerta o relógio.
pub fn set(unix: u64) -> bool {
    syscall6(sys::STATE, 5, unix, 0, 0, 0, 0) != ERR
}

/// (ano, mês, dia, hora, minuto, segundo) de um instante unix.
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

/// Instante unix de uma data e hora (None se for inválida; vale de 1970 em diante).
pub fn from_civil(y: u32, m: u32, d: u32, hh: u32, mi: u32, ss: u32) -> Option<u64> {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let dim = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if y < 1970 || y > 2105 || !(1..=12).contains(&m) || d < 1 || d > dim[m as usize - 1] || hh > 23 || mi > 59 || ss > 59 {
        return None;
    }
    let (yy, mm) = if m <= 2 { (y as i64 - 1, m as i64 + 9) } else { (y as i64, m as i64 - 3) };
    let era = yy.div_euclid(400);
    let yoe = yy.rem_euclid(400);
    let doy = (153 * mm + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days as u64 * 86_400 + hh as u64 * 3600 + mi as u64 * 60 + ss as u64)
}
