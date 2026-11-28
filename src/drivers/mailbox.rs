//! Interface de propriedades do mailbox: como a CPU pede coisas ao firmware
//! do VideoCore (framebuffer, clocks, temperatura, número de série...).
//!
//! Protocolo: monta-se um buffer de u32 alinhado em 16 bytes com uma lista
//! de "tags", escreve-se (endereço | canal) no registrador WRITE e espera-se
//! a mesma palavra voltar no registrador READ. O firmware sobrescreve o
//! buffer com as respostas.
//! Referência: github.com/raspberrypi/firmware/wiki/Mailbox-property-interface

use crate::board::MAILBOX_BASE;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{compiler_fence, Ordering};

const READ: usize = 0x00;
const STATUS: usize = 0x18;
const WRITE: usize = 0x20;
const FULL: u32 = 0x8000_0000;
const EMPTY: u32 = 0x4000_0000;

pub const CHANNEL_PROPERTY: u32 = 8;
pub const REQUEST: u32 = 0;
pub const RESPONSE_OK: u32 = 0x8000_0000;
pub const TAG_END: u32 = 0;

#[repr(C, align(16))]
pub struct Buffer(pub [u32; 36]);

fn reg(offset: usize) -> *mut u32 {
    (MAILBOX_BASE + offset) as *mut u32
}

/// Envia o buffer ao firmware e espera a resposta.
/// Retorna `true` se o firmware respondeu com sucesso.
pub fn call(buf: &mut Buffer, channel: u32) -> bool {
    let addr = buf.0.as_mut_ptr() as usize;
    // O firmware só enxerga os primeiros 4 GiB, e os 4 bits baixos são o canal.
    debug_assert!(addr < 0x1_0000_0000 && addr & 0xF == 0);
    let msg = (addr as u32 & !0xF) | (channel & 0xF);

    // Garante que o buffer foi escrito na memória antes de avisar o firmware.
    // Com cache ligado (fase 3+), o dado pode estar só no cache da CPU: a
    // GPU não o veria. Por isso "limpamos" (escreve na RAM) antes e
    // "invalidamos" (descarta a cópia) depois, para ler a resposta da RAM.
    compiler_fence(Ordering::SeqCst);
    let len = core::mem::size_of::<Buffer>();
    crate::arch::mmu::dcache_clean_invalidate(addr, len);

    unsafe {
        while read_volatile(reg(STATUS)) & FULL != 0 {}
        write_volatile(reg(WRITE), msg);
        loop {
            while read_volatile(reg(STATUS)) & EMPTY != 0 {}
            if read_volatile(reg(READ)) == msg {
                break;
            }
        }
        crate::arch::mmu::dcache_clean_invalidate(addr, len);
        compiler_fence(Ordering::SeqCst);
        read_volatile(&buf.0[1]) == RESPONSE_OK
    }
}
