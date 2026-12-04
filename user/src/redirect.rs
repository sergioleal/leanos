//! ulib::redirect: desvia a saída de `print!`/`println!` para um buffer (o shell usa para `>` e `>>`).
//!
//! `start` instala um buffer; enquanto ele estiver instalado, tudo que o programa imprime vai para
//! lá (e não para a tela); `stop` desinstala e devolve quantos bytes foram capturados. O que não cabe é
//! descartado. Vale só para o programa que chamou (a saída de outros programas não passa por aqui).

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Modo mudo (runner de testes): sem captura em andamento, `print!` descarta o texto em vez de mostrar na tela.
static MUTE: AtomicBool = AtomicBool::new(false);

pub fn mute(on: bool) {
    MUTE.store(on, Ordering::Relaxed);
}

pub fn muted() -> bool {
    MUTE.load(Ordering::Relaxed)
}

static PTR: AtomicUsize = AtomicUsize::new(0);
static CAP: AtomicUsize = AtomicUsize::new(0);
static LEN: AtomicUsize = AtomicUsize::new(0);

/// Passa a capturar a saída em `buf` (que precisa durar até o `stop`).
pub fn start(buf: &'static mut [u8]) {
    LEN.store(0, Ordering::Relaxed);
    CAP.store(buf.len(), Ordering::Relaxed);
    PTR.store(buf.as_mut_ptr() as usize, Ordering::Relaxed);
}

/// Para de capturar. Retorna quantos bytes foram capturados.
pub fn stop() -> usize {
    PTR.store(0, Ordering::Relaxed);
    LEN.load(Ordering::Relaxed)
}

/// Há uma captura em andamento?
pub fn active() -> bool {
    PTR.load(Ordering::Relaxed) != 0
}

/// Usado por `print!`: se há captura, guarda `bytes` e retorna true.
#[doc(hidden)]
pub fn push(bytes: &[u8]) -> bool {
    let p = PTR.load(Ordering::Relaxed);
    if p == 0 {
        return MUTE.load(Ordering::Relaxed);
    }
    let (cap, len) = (CAP.load(Ordering::Relaxed), LEN.load(Ordering::Relaxed));
    let n = bytes.len().min(cap - len);
    unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), (p + len) as *mut u8, n) };
    LEN.store(len + n, Ordering::Relaxed);
    true
}
