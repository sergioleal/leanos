//! UART PL011, só para escrita. No QEMU aparece no terminal (-serial stdio).
//! Não inicializamos baud rate: o QEMU ignora, e no Pi o firmware já configura
//! quando `enable_rp1_uart=1`.

use crate::board::UART_BASE;
use core::ptr::{read_volatile, write_volatile};

const DR: usize = 0x00; // registrador de dados
const FR: usize = 0x18; // registrador de flags
const FR_TXFF: u32 = 1 << 5; // fila de transmissão cheia

pub fn write_byte(byte: u8) {
    let Some(base) = UART_BASE else { return };
    unsafe {
        while read_volatile((base + FR) as *const u32) & FR_TXFF != 0 {}
        write_volatile((base + DR) as *mut u32, byte as u32);
    }
}

pub fn write_str(s: &str) {
    for b in s.bytes() {
        if b == b'\n' {
            write_byte(b'\r');
        }
        write_byte(b);
    }
}
