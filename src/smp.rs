//! Multicore: acorda os cores 1-3 e coloca cada um no escalonador.

use crate::arch::{self, mmu, timer, MAX_CORES};
use crate::drivers::gic;
use crate::mm::{frame, PAGE_SIZE};
use crate::{board, task};
use core::sync::atomic::{AtomicUsize, Ordering};

const STACK_PAGES: usize = 4;

/// Topo da pilha de boot de cada core. Lida pelo boot.s (secondary_start)
/// com a MMU ainda desligada.
#[unsafe(no_mangle)]
static mut SECONDARY_STACKS: [usize; MAX_CORES] = [0; MAX_CORES];

static ONLINE: AtomicUsize = AtomicUsize::new(1);

pub fn online() -> usize {
    ONLINE.load(Ordering::Acquire)
}

/// Acorda os outros cores e espera (até 200 ms) eles se apresentarem.
pub fn start_secondaries() -> usize {
    unsafe extern "C" {
        fn secondary_start();
    }
    let entry = secondary_start as *const () as usize;
    let mut asked = 0;
    for core in 1..MAX_CORES {
        let Some(stack) = frame::alloc_contiguous(STACK_PAGES) else { break };
        unsafe {
            let slot = (&raw mut SECONDARY_STACKS).cast::<usize>().add(core);
            slot.write_volatile(stack + STACK_PAGES * PAGE_SIZE);
            mmu::dcache_clean_invalidate(slot as usize, 8);
        }
        if board::start_core(core, entry) {
            asked += 1;
        }
    }
    let deadline = timer::uptime_us() + 200_000;
    while online() < 1 + asked && timer::uptime_us() < deadline {
        core::hint::spin_loop();
    }
    online()
}

/// Primeiro código Rust de um core secundário (chamado pelo boot.s).
#[unsafe(no_mangle)]
extern "C" fn secondary_main(core: usize) -> ! {
    // Mesmas tabelas de página do core 0: a partir daqui atômicos funcionam.
    mmu::enable();
    arch::exception::init();
    task::init_core(core);
    gic::init_cpu();
    gic::enable(timer::IRQ_ID); // PPIs são "por core": cada um habilita a sua
    timer::init();
    ONLINE.fetch_add(1, Ordering::AcqRel);
    arch::irq_enable();
    // Thread idle deste core.
    loop {
        arch::wait_for_interrupt();
    }
}
