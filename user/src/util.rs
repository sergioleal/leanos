//! ulib::util: pequenos utilitários que vários programas precisavam.

use core::arch::asm;

/// Compara o começo do texto ignorando maiúsculas ASCII (acentos comparam byte a byte).
pub fn starts_with_ci(s: &str, prefix: &str) -> bool {
    s.len() >= prefix.len() && s.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
}

/// Escreve `n` em decimal no fim de `buf` e devolve o texto.
pub fn fmt_u32(buf: &mut [u8; 24], mut n: u32) -> &str {
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("")
}

/// Espera NÃO bloqueante: `None` = o processo ainda roda; `Some(codigo)` = terminou (ou não existe: 0).
pub fn try_wait(pid: u64) -> Option<i64> {
    match crate::syscall(crate::sys::WAIT, pid, 0) {
        r if r == u64::MAX - 1 => None,
        u64::MAX => Some(0),
        code => Some(code as i64),
    }
}

/// Contador de tempo de alta resolução (ticks do timer do ARM, EL0 pode ler).
pub fn ticks() -> u64 {
    let t: u64;
    unsafe { asm!("isb", "mrs {}, cntpct_el0", out(reg) t, options(nomem, nostack)) };
    t
}

/// Frequência de `ticks()` em Hz.
pub fn tick_freq() -> u64 {
    let f: u64;
    unsafe { asm!("mrs {}, cntfrq_el0", out(reg) f, options(nomem, nostack)) };
    f
}
