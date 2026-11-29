//! Código que só depende da CPU (AArch64), não da placa.

pub mod exception;
pub mod mmu;
pub mod timer;

use core::arch::{asm, global_asm};

global_asm!(include_str!("boot.s"));
global_asm!(include_str!("vectors.s"));
global_asm!(include_str!("fp.s"));

pub fn current_el() -> u64 {
    let el: u64;
    unsafe { asm!("mrs {}, CurrentEL", out(reg) el) };
    (el >> 2) & 3
}

pub const MAX_CORES: usize = 4;

/// Número do core atual (0-3). Veja CORE_ID no boot.s.
#[inline]
pub fn core_id() -> usize {
    let mpidr: u64;
    unsafe { asm!("mrs {}, mpidr_el1", out(reg) mpidr, options(nomem, nostack)) };
    if mpidr & (1 << 24) != 0 { ((mpidr >> 8) & 0xFF) as usize } else { (mpidr & 0xFF) as usize }
}

pub fn cpu_name() -> &'static str {
    let midr: u64;
    unsafe { asm!("mrs {}, midr_el1", out(reg) midr) };
    match (midr >> 4) & 0xFFF {
        0xD0B => "ARM Cortex-A76",
        0xD08 => "ARM Cortex-A72",
        0xD03 => "ARM Cortex-A53",
        _ => "desconhecida",
    }
}

/// Liga as interrupções IRQ neste core (limpa o bit I do DAIF).
pub fn irq_enable() {
    unsafe { asm!("msr daifclr, #2", options(nomem, nostack)) };
}

/// Desliga as IRQs e retorna se estavam ligadas antes.
pub fn irq_disable() -> bool {
    let daif: u64;
    unsafe {
        asm!("mrs {}, daif", "msr daifset, #2", out(reg) daif, options(nomem, nostack));
    }
    daif & (1 << 7) == 0
}

pub fn irq_restore(was_enabled: bool) {
    if was_enabled {
        irq_enable();
    }
}

/// Dorme até a próxima interrupção.
pub fn wait_for_interrupt() {
    unsafe { asm!("wfi", options(nomem, nostack)) };
}

pub fn halt() -> ! {
    loop {
        unsafe { asm!("wfe", options(nomem, nostack)) };
    }
}
