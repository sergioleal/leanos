//! ulib::thread: threads no MESMO processo (mesma memória), uma por núcleo se houver.
//!
//! O kernel escalona as threads em qualquer um dos 4 núcleos; elas compartilham as variáveis globais do
//! programa (use átomos para combinar entre elas) e cada uma tem a sua pilha, que o programa reserva
//! (um `static` grande). O programa todo termina quando a thread principal termina ou chama `exit`.
//!
//! ```ignore
//! static STACK: Stack<65536> = Stack::new();
//! ulib::thread::spawn(&STACK, trabalho, indice).expect("thread");
//! fn trabalho(i: usize) { /* roda em outro núcleo, termina quando retorna */ }
//! ```

use crate::{sys, syscall6, ERR};
use core::cell::UnsafeCell;

/// Uma pilha para uma thread (`N` bytes, alinhada a 16). Declare como `static` (ela vai para o .bss).
#[repr(align(16))]
pub struct Stack<const N: usize>(UnsafeCell<[u8; N]>);

// A pilha só é usada pela thread que a recebeu.
unsafe impl<const N: usize> Sync for Stack<N> {}

impl<const N: usize> Stack<N> {
    pub const fn new() -> Self {
        Stack(UnsafeCell::new([0; N]))
    }
}

/// O que a thread nova precisa: a função, o argumento e a pilha. Fica no topo da própria pilha.
struct Job {
    f: fn(usize),
    arg: usize,
}

/// Ponto de entrada de toda thread: roda o trabalho e encerra só esta thread.
extern "C" fn thread_entry(job: usize) -> ! {
    let j = unsafe { &*(job as *const Job) };
    (j.f)(j.arg);
    exit_thread()
}

/// Cria uma thread que executa `f(arg)`. Retorna o id dela (ou `None`: sem memória, ou já são 8 no processo).
/// A mesma `Stack` não pode ser reusada enquanto a thread está viva.
pub fn spawn<const N: usize>(stack: &'static Stack<N>, f: fn(usize), arg: usize) -> Option<u64> {
    let base = stack.0.get() as usize;
    let top = (base + N) & !15;
    // O Job vai no topo da pilha; a pilha da thread começa logo abaixo dele.
    let job_at = (top - core::mem::size_of::<Job>()) & !15;
    unsafe { (job_at as *mut Job).write(Job { f, arg }) };
    let r = syscall6(sys::THREAD_SPAWN, thread_entry as *const () as usize as u64, job_at as u64, job_at as u64, 0, 0, 0);
    (r != ERR).then_some(r)
}

/// Termina só a thread atual.
pub fn exit_thread() -> ! {
    syscall6(sys::THREAD_EXIT, 0, 0, 0, 0, 0, 0);
    loop {}
}
