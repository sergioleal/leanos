//! PCI Express, o mínimo: varrer o barramento 0 pelo "ECAM" (o espaço de
//! configuração de cada dispositivo aparece como memória), achar dispositivos
//! pela classe e dar a eles um endereço para os registradores (BAR).
//!
//! Sem firmware (QEMU virt), ninguém configurou os BARs: o kernel escolhe os
//! endereços dentro da janela PCIE_MMIO da placa. No Pi 500 não usamos isto:
//! o firmware já configura o RP1.

use crate::board;
use crate::sync::SpinLock;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};

#[derive(Clone, Copy, Debug)]
pub struct PciDevice {
    pub bus: u8,
    pub dev: u8,
    pub func: u8,
    pub vendor: u16,
    pub device: u16,
    /// classe << 16 | subclasse << 8 | interface. Ex.: 0x0C0330 = USB xHCI.
    pub class: u32,
}

pub const CLASS_XHCI: u32 = 0x0C_03_30;

/// Próximo endereço livre na janela de MMIO do PCIe.
static NEXT_MMIO: SpinLock<usize> = SpinLock::new(0);

fn cfg(d: &PciDevice, off: usize) -> *mut u32 {
    let ecam = board::PCIE_ECAM.expect("placa sem PCIe");
    (ecam + ((d.bus as usize) << 20 | (d.dev as usize) << 15 | (d.func as usize) << 12 | off)) as *mut u32
}

fn read(d: &PciDevice, off: usize) -> u32 {
    unsafe { read_volatile(cfg(d, off)) }
}

fn write(d: &PciDevice, off: usize, v: u32) {
    unsafe { write_volatile(cfg(d, off), v) }
}

/// Lista os dispositivos do barramento 0.
pub fn scan() -> Vec<PciDevice> {
    let mut found = Vec::new();
    if board::PCIE_ECAM.is_none() {
        return found;
    }
    for dev in 0..32u8 {
        for func in 0..8u8 {
            let mut d = PciDevice { bus: 0, dev, func, vendor: 0, device: 0, class: 0 };
            let id = read(&d, 0x00);
            if id & 0xFFFF == 0xFFFF {
                if func == 0 {
                    break; // dispositivo não existe
                }
                continue;
            }
            d.vendor = id as u16;
            d.device = (id >> 16) as u16;
            d.class = read(&d, 0x08) >> 8;
            found.push(d);
            let header_type = (read(&d, 0x0C) >> 16) & 0xFF;
            if func == 0 && header_type & 0x80 == 0 {
                break; // não é multifunção
            }
        }
    }
    found
}

/// Dá um endereço ao BAR0 (memória, 32 ou 64 bits), liga o acesso à memória e
/// o "bus master" (permissão para o dispositivo fazer DMA). Retorna o endereço.
pub fn enable_bar0(d: &PciDevice) -> Option<usize> {
    let (win_base, win_size) = board::PCIE_MMIO;
    let bar = read(d, 0x10);
    if bar & 1 != 0 {
        return None; // BAR de I/O, não suportado
    }
    let is64 = (bar >> 1) & 3 == 2;
    // Descobre o tamanho: escreve tudo 1 e vê quais bits "grudam".
    write(d, 0x10, 0xFFFF_FFFF);
    let mask = read(d, 0x10) & !0xF;
    let size = (!mask).wrapping_add(1) as usize;
    if size == 0 {
        return None;
    }
    let addr = NEXT_MMIO.lock(|next| {
        let base = if *next == 0 { win_base } else { *next };
        let a = (base + size - 1) & !(size - 1);
        *next = a + size;
        a
    });
    if addr + size > win_base + win_size {
        return None;
    }
    write(d, 0x10, addr as u32 | (bar & 0xF));
    if is64 {
        write(d, 0x14, (addr >> 32) as u32);
    }
    let cmd = read(d, 0x04);
    write(d, 0x04, cmd | 0x0006); // memória + bus master
    Some(addr)
}
