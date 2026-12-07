//! ARM Generic Timer: contador global (CNTPCT_EL0) + timer físico do EL1.
//!
//! O timer físico gera a interrupção PPI 14 (INTID 30 no GIC) quando o
//! contador regressivo CNTP_TVAL_EL0 chega a zero. Reprogramamos a cada tick.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

/// Interrupção do timer físico não-seguro do EL1 (igual em toda CPU ARMv8).
pub const IRQ_ID: u32 = 30;
pub const TICK_HZ: u64 = 100;

static TICKS: AtomicU64 = AtomicU64::new(0);
/// Ticks do timer por nucleo, SO LEITURA (diagnostico do nucleo46, gestora 14:57): contam as IRQs de tick que cada nucleo tratou; nao
/// mudam o escalonamento. Um nucleo com o tick desligado (core de audio exclusivo, `tick_off`) fica parado aqui.
pub static TICKS_CORE: [AtomicU64; super::MAX_CORES] = [const { AtomicU64::new(0) }; super::MAX_CORES];
static INTERVAL: AtomicU64 = AtomicU64::new(0);

pub fn frequency() -> u64 {
    let f: u64;
    unsafe { asm!("mrs {}, cntfrq_el0", out(reg) f) };
    f
}

pub fn counter() -> u64 {
    let c: u64;
    unsafe { asm!("isb", "mrs {}, cntpct_el0", out(reg) c) };
    c
}

/// Tempo desde o boot, em microssegundos (pelo contador, não pelos ticks).
pub fn uptime_us() -> u64 {
    let f = frequency().max(1);
    (counter() as u128 * 1_000_000 / f as u128) as u64
}

/// Programa a primeira interrupção. O GIC precisa estar com a IRQ habilitada.
pub fn init() {
    let interval = frequency() / TICK_HZ;
    INTERVAL.store(interval, Ordering::Relaxed);
    unsafe {
        asm!("msr cntp_tval_el0, {}", in(reg) interval);
        asm!("msr cntp_ctl_el0, {}", in(reg) 1u64); // ENABLE=1, IMASK=0
    }
}

/// Desliga o timer DESTE core (nenhuma IRQ de tick nele): usado pelo core de audio exclusivo, para que a thread de audio nunca
/// espere pela trava global do escalonador dentro do tratador de IRQ (docs/AUDIO.md §18). So chamar no proprio core.
pub fn tick_off() {
    unsafe { asm!("msr cntp_ctl_el0, {}", in(reg) 0u64) }; // ENABLE=0
}

/// Religa o timer deste core (o tick volta a escalonar).
pub fn tick_on() {
    unsafe {
        asm!("msr cntp_tval_el0, {}", in(reg) INTERVAL.load(Ordering::Relaxed));
        asm!("msr cntp_ctl_el0, {}", in(reg) 1u64);
    }
}

/// Chamado pelo tratador de IRQ. Cada core tem seu próprio timer (para o
/// escalonador dele), mas só o core 0 avança o relógio global.
pub fn handle_irq() {
    unsafe { asm!("msr cntp_tval_el0, {}", in(reg) INTERVAL.load(Ordering::Relaxed)) };
    if let Some(c) = TICKS_CORE.get(super::core_id()) {
        c.fetch_add(1, Ordering::Relaxed); // so este nucleo escreve no seu contador
    }
    if super::core_id() == 0 {
        // Só um escritor: load + store basta.
        let t = TICKS.load(Ordering::Relaxed) + 1;
        TICKS.store(t, Ordering::Relaxed);
    }
}

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

/// Espera ativa (para drivers que precisam de atrasos curtos).
pub fn delay_us(us: u64) {
    let target = counter() + frequency() * us / 1_000_000;
    while counter() < target {
        core::hint::spin_loop();
    }
}
