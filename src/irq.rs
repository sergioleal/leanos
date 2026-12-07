//! Tratamento de interrupções (IRQ): pergunta ao GIC quem chamou e despacha.

use crate::arch::exception::TrapFrame;
use crate::arch::timer;
use crate::drivers::gic;
use crate::task;

use core::sync::atomic::{AtomicU64, Ordering};

/// IRQs reconhecidas no GIC por nucleo, SO LEITURA (diagnostico do nucleo46, gestora 14:57): todas as que nao sao espurias, e as
/// espurias a parte. Nao mudam o despacho nem o escalonamento; sysinfo mostra (linhas "Ticks/nuc", "IRQs/nuc", "Espurias").
pub static IRQS_CORE: [AtomicU64; crate::arch::MAX_CORES] = [const { AtomicU64::new(0) }; crate::arch::MAX_CORES];
pub static SPURIOUS_CORE: [AtomicU64; crate::arch::MAX_CORES] = [const { AtomicU64::new(0) }; crate::arch::MAX_CORES];

/// Retorna o frame a restaurar: o tick do timer pode trocar de thread.
pub fn handle(frame: *mut TrapFrame) -> *mut TrapFrame {
    let iar = gic::acknowledge();
    let id = iar & 0x3FF;
    let core = crate::arch::core_id();
    if id == gic::SPURIOUS {
        if let Some(c) = SPURIOUS_CORE.get(core) {
            c.fetch_add(1, Ordering::Relaxed);
        }
        return frame;
    }
    if let Some(c) = IRQS_CORE.get(core) {
        c.fetch_add(1, Ordering::Relaxed);
    }
    let mut preempt = false;
    match id {
        timer::IRQ_ID => {
            timer::handle_irq();
            preempt = true;
        }
        _ => {}
    }
    gic::end(iar);
    if preempt { task::on_tick(frame) } else { frame }
}
