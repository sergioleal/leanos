//! Driver do GIC-400 (GICv2): o controlador que junta as interrupções de
//! todos os periféricos e entrega para os cores.
//!
//! Duas partes:
//! - Distribuidor (GICD): global; liga/desliga cada interrupção, prioridade, destino.
//! - Interface de CPU (GICC): uma por core; "qual interrupção chegou?" (IAR)
//!   e "terminei de tratar" (EOIR).
//!
//! Números (INTID): 0-15 SGI (entre cores), 16-31 PPI (privadas do core,
//! ex. timer = 30), 32+ SPI (periféricos).

use crate::board::{GICC_BASE, GICD_BASE};
use core::ptr::{read_volatile, write_volatile};

const GICD_CTLR: usize = 0x000;
const GICD_TYPER: usize = 0x004;
const GICD_IGROUPR: usize = 0x080;
const GICD_ISENABLER: usize = 0x100;
const GICD_ICENABLER: usize = 0x180;
const GICD_IPRIORITYR: usize = 0x400;
const GICD_ITARGETSR: usize = 0x800;

const GICC_CTLR: usize = 0x000;
const GICC_PMR: usize = 0x004;
const GICC_IAR: usize = 0x00C;
const GICC_EOIR: usize = 0x010;

pub const SPURIOUS: u32 = 1023;

fn d(off: usize) -> *mut u32 {
    (GICD_BASE + off) as *mut u32
}
fn c(off: usize) -> *mut u32 {
    (GICC_BASE + off) as *mut u32
}

/// Inicializa o distribuidor (uma vez) e a interface do core atual.
pub fn init() {
    unsafe {
        let lines = ((read_volatile(d(GICD_TYPER)) & 0x1F) + 1) * 32;
        write_volatile(d(GICD_CTLR), 0);
        for i in (32..lines).step_by(32) {
            write_volatile(d(GICD_ICENABLER + (i as usize / 32) * 4), 0xFFFF_FFFF);
        }
        write_volatile(d(GICD_CTLR), 1);
    }
    init_cpu();
}

/// Parte por core (também chamada pelos cores secundários na fase 5).
pub fn init_cpu() {
    unsafe {
        // Grupos do GIC: no Pi real o firmware (TF-A) já colocou tudo no
        // grupo 1 e nós rodamos no mundo NÃO-seguro, onde IGROUPR é
        // somente-leitura (a escrita é ignorada). No QEMU sem firmware,
        // o GIC nos vê como mundo SEGURO: aí o grupo 0 vira IRQ normal,
        // enquanto o grupo 1 nunca seria entregue (IAR devolveria 1022).
        write_volatile(d(GICD_IGROUPR), 0);
        write_volatile(c(GICC_PMR), 0xFF); // aceita qualquer prioridade
        write_volatile(c(GICC_CTLR), 1);
    }
}

pub fn enable(intid: u32) {
    let i = intid as usize;
    unsafe {
        // Prioridade (byte por interrupção): 0xA0 = média.
        let prio = (d(GICD_IPRIORITYR + (i & !3))) as *mut u32;
        let shift = (i & 3) * 8;
        let v = read_volatile(prio) & !(0xFF << shift);
        write_volatile(prio, v | (0xA0 << shift));
        if intid >= 32 {
            // SPI: entrega para o core 0.
            let tgt = d(GICD_ITARGETSR + (i & !3));
            let v = read_volatile(tgt) & !(0xFF << shift);
            write_volatile(tgt, v | (1 << shift));
            // Grupo 0 (veja o comentário em init_cpu).
            let grp = d(GICD_IGROUPR + (i / 32) * 4);
            write_volatile(grp, read_volatile(grp) & !(1 << (i % 32)));
        }
        write_volatile(d(GICD_ISENABLER + (i / 32) * 4), 1 << (i % 32));
    }
}

/// Lê qual interrupção chegou. Retorna o valor bruto do IAR (passe para `end`).
pub fn acknowledge() -> u32 {
    unsafe { read_volatile(c(GICC_IAR)) }
}

pub fn end(iar: u32) {
    unsafe { write_volatile(c(GICC_EOIR), iar) }
}
