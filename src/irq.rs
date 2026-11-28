//! Tratamento de interrupções (IRQ): pergunta ao GIC quem chamou e despacha.

use crate::arch::exception::TrapFrame;
use crate::arch::timer;
use crate::drivers::gic;
use crate::task;

/// Retorna o frame a restaurar: o tick do timer pode trocar de thread.
pub fn handle(frame: *mut TrapFrame) -> *mut TrapFrame {
    let iar = gic::acknowledge();
    let id = iar & 0x3FF;
    if id == gic::SPURIOUS {
        return frame;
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
