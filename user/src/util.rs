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

/// Diario de progresso dos testes (docs/UPDATE_VAZAO.md, 13.1): `/dados/testes/diario.log`, uma linha `HH:MM:SS texto` por
/// passo/sessao/fim, em ordem. O FAT do kernel nao tem append: le o arquivo, acrescenta e regrava (limite 56000 bytes; passou, a linha
/// e descartada). So acontece com /dados/testes montada; nunca imprime nem atrapalha o teste. O `update batimento` envia o novo em fatias.
pub fn diario(texto: &str) {
    const MAX: usize = 56000;
    static mut BUF: [u8; MAX + 400] = [0; MAX + 400];
    if crate::fs::stat("/dados/testes").is_none() {
        return;
    }
    #[allow(static_mut_refs)]
    let buf = unsafe { &mut BUF };
    let mut n = crate::read_file("/dados/testes/diario.log", &mut buf[..MAX]).unwrap_or(0);
    let s = crate::uptime_ms() / 1000;
    let mut l = [0u8; 300];
    let mut k = 0usize;
    for b in [
        b'0' + (s / 36000 % 10) as u8, b'0' + (s / 3600 % 10) as u8, b':', b'0' + (s / 600 % 6) as u8, b'0' + (s / 60 % 10) as u8, b':',
        b'0' + (s / 10 % 6) as u8, b'0' + (s % 10) as u8, b' ',
    ] {
        l[k] = b;
        k += 1;
    }
    for &b in texto.as_bytes().iter().take(280) {
        l[k] = if b < b' ' { b' ' } else { b };
        k += 1;
    }
    l[k] = b'\n';
    k += 1;
    if n + k > MAX {
        return;
    }
    buf[n..n + k].copy_from_slice(&l[..k]);
    n += k;
    crate::fs::write("/dados/testes/diario.log", &buf[..n]);
}
