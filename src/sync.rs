//! Spinlock que também desliga as interrupções enquanto está travado.
//!
//! Por que desligar IRQs: se o código principal segura a trava do console e
//! chega uma interrupção cujo tratador também quer imprimir, o tratador
//! ficaria esperando para sempre (deadlock). Com IRQs desligadas isso não ocorre.
//!
//! Antes da MMU ligada, instruções atômicas (LDAXR/STXR) não são confiáveis
//! no hardware real (a memória é tratada como "Device"). Até lá só existe um
//! core e as IRQs ficam desligadas pela própria trava, então pulamos o atômico.

use crate::arch;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

static ATOMICS_READY: AtomicBool = AtomicBool::new(false);

/// Chamado logo depois de ligar a MMU e os caches.
pub fn enable_atomics() {
    ATOMICS_READY.store(true, Ordering::Relaxed);
}

pub struct SpinLock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

// SAFETY: o acesso ao dado é serializado pela trava.
unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(data: T) -> Self {
        Self { locked: AtomicBool::new(false), data: UnsafeCell::new(data) }
    }

    pub fn lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let irq = arch::irq_disable();
        let atomics = ATOMICS_READY.load(Ordering::Relaxed);
        if atomics {
            while self
                .locked
                .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_err()
            {
                core::hint::spin_loop();
            }
        }
        // SAFETY: temos a trava (ou só existe uma thread de execução).
        let r = f(unsafe { &mut *self.data.get() });
        if atomics {
            self.locked.store(false, Ordering::Release);
        }
        arch::irq_restore(irq);
        r
    }

    /// Só para panics: libera a trava mesmo que alguém a esteja segurando.
    pub fn force_unlock(&self) {
        self.locked.store(false, Ordering::Release);
    }
}
