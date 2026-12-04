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
use crate::sync::SpinLock;
use core::sync::atomic::{compiler_fence, Ordering};

/// Serializa o acesso ao mailbox (varios cores podem consultar o firmware).
static MAILBOX_LOCK: SpinLock<()> = SpinLock::new(());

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
pub struct Buffer(pub [u32; 64]);

fn reg(offset: usize) -> *mut u32 {
    (MAILBOX_BASE + offset) as *mut u32
}

/// Id do clock do ARM nas tags de clock do firmware.
pub const CLOCK_ARM: u32 = 3;
const TAG_GET_CLOCK_RATE: u32 = 0x0003_0002;
const TAG_GET_MAX_CLOCK_RATE: u32 = 0x0003_0004;
const TAG_SET_CLOCK_RATE: u32 = 0x0003_8002;

/// Uma tag de clock (get/get-max/set). `rate` so vale para a tag de set.
/// Retorna a frequencia em Hz que o firmware devolveu.
fn clock_tag(tag: u32, id: u32, rate: u32) -> Option<u32> {
    let mut b = Buffer([0; 64]);
    let m = &mut b.0;
    let set = tag == TAG_SET_CLOCK_RATE;
    m[1] = REQUEST;
    m[2] = tag;
    m[3] = if set { 12 } else { 8 }; // tamanho do buffer de valores
    m[4] = 0;
    m[5] = id;
    m[6] = if set { rate } else { 0 };
    let end = if set { 8 } else { 7 };
    if set {
        m[7] = 0; // skip_setting_turbo = 0
    }
    m[end] = TAG_END;
    m[0] = ((end + 1) * 4) as u32;
    if !call(&mut b, CHANNEL_PROPERTY) || b.0[4] & 0x8000_0000 == 0 {
        return None;
    }
    Some(b.0[6])
}

const TAG_SET_REBOOT_FLAGS: u32 = 0x0003_8064;

/// Liga o flag `tryboot` (`flags` = 1) para o PROXIMO reinicio: o firmware do Pi 5/500 le `tryboot.txt` no lugar do
/// `config.txt` (docs/UPDATE.md, A/B). O flag vale uma vez so e some num corte de energia. Retorna se o firmware aceitou.
pub fn set_reboot_flags(flags: u32) -> bool {
    let mut b = Buffer([0; 64]);
    let m = &mut b.0;
    m[0] = 8 * 4;
    m[1] = REQUEST;
    m[2] = TAG_SET_REBOOT_FLAGS;
    m[3] = 4;
    m[4] = 0;
    m[5] = flags;
    m[6] = TAG_END;
    call(&mut b, CHANNEL_PROPERTY) && b.0[4] & 0x8000_0000 != 0
}

const TAG_GET_BOARD_MAC: u32 = 0x0001_0003;

/// Endereço MAC (Ethernet) da placa, como o firmware o conhece (o mesmo do Linux).
pub fn board_mac() -> Option<[u8; 6]> {
    let mut b = Buffer([0; 64]);
    let m = &mut b.0;
    m[0] = 8 * 4;
    m[1] = REQUEST;
    m[2] = TAG_GET_BOARD_MAC;
    m[3] = 6; // tamanho do buffer de valores
    m[4] = 0;
    m[7] = TAG_END;
    if !call(&mut b, CHANNEL_PROPERTY) || b.0[4] & 0x8000_0000 == 0 {
        return None;
    }
    let (lo, hi) = (b.0[5].to_le_bytes(), b.0[6].to_le_bytes());
    let mac = [lo[0], lo[1], lo[2], lo[3], hi[0], hi[1]];
    (mac != [0; 6] && mac[0] & 1 == 0).then_some(mac)
}

/// Frequencia atual e maxima do clock do ARM, em Hz.
pub fn arm_clock() -> Option<(u32, u32)> {
    Some((clock_tag(TAG_GET_CLOCK_RATE, CLOCK_ARM, 0)?, clock_tag(TAG_GET_MAX_CLOCK_RATE, CLOCK_ARM, 0)?))
}

/// Pede ao firmware a frequencia `hz` para o clock do ARM; retorna a que ficou valendo.
pub fn set_arm_clock(hz: u32) -> Option<u32> {
    clock_tag(TAG_SET_CLOCK_RATE, CLOCK_ARM, hz)
}

const TAG_GET_TEMPERATURE: u32 = 0x0003_0006;
const TAG_GET_THROTTLED: u32 = 0x0003_0046;
const TAG_GET_CLOCK_MEASURED: u32 = 0x0003_0047;

/// Temperatura do SoC em milésimos de grau Celsius (None se o firmware nao responder).
pub fn temperature_millic() -> Option<u32> {
    clock_tag(TAG_GET_TEMPERATURE, 0, 0)
}

/// Frequencia do ARM realmente medida pelo firmware, em Hz.
pub fn arm_clock_measured() -> Option<u32> {
    clock_tag(TAG_GET_CLOCK_MEASURED, CLOCK_ARM, 0)
}

/// Flags de estrangulamento (como `vcgencmd get_throttled`): bit 0 subtensao agora, bit 1 freq
/// limitada agora, bit 2 estrangulado agora, bit 3 limite termico agora; bits 16-19 = o mesmo
/// "ja ocorreu desde o boot".
pub fn throttled() -> Option<u32> {
    let mut b = Buffer([0; 64]);
    let m = &mut b.0;
    m[0] = 7 * 4;
    m[1] = REQUEST;
    m[2] = TAG_GET_THROTTLED;
    m[3] = 4; // tamanho do buffer de valores
    m[4] = 0;
    m[5] = 0;
    m[6] = TAG_END;
    if !call(&mut b, CHANNEL_PROPERTY) || b.0[4] & 0x8000_0000 == 0 {
        return None;
    }
    Some(b.0[5])
}

/// Envia o buffer ao firmware e espera a resposta.
/// Retorna `true` se o firmware respondeu com sucesso.
pub fn call(buf: &mut Buffer, channel: u32) -> bool {
    // Sem VideoCore (QEMU virt): a base é 0 e o loop abaixo esperaria para sempre por uma resposta.
    if MAILBOX_BASE == 0 {
        return false;
    }
    MAILBOX_LOCK.lock(|_| call_locked(buf, channel))
}

fn call_locked(buf: &mut Buffer, channel: u32) -> bool {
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
