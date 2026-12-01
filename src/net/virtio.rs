//! virtio-net sobre virtio-mmio (versão 2, "moderno"): a placa de rede do QEMU `-M virt`
//! (`-device virtio-net-device`, com `-global virtio-mmio.force-legacy=false`). Sem interrupções:
//! a pilha consulta a fila de recebimento por polling.
//!
//! Duas filas (0 = receber, 1 = enviar), de 16 descritores. Os buffers e as filas ficam no pool
//! de DMA do kernel (memória sem cache), então CPU e dispositivo enxergam a mesma coisa.

use super::nic::Nic;
use crate::drivers::dma;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};

const MMIO_BASE: usize = 0x0A00_0000;
const MMIO_STRIDE: usize = 0x200;
const SLOTS: usize = 32;

const MAGIC: usize = 0x000;
const VERSION: usize = 0x004;
const DEVICE_ID: usize = 0x008;
const DEVICE_FEATURES: usize = 0x010;
const DEVICE_FEATURES_SEL: usize = 0x014;
const DRIVER_FEATURES: usize = 0x020;
const DRIVER_FEATURES_SEL: usize = 0x024;
const QUEUE_SEL: usize = 0x030;
const QUEUE_NUM_MAX: usize = 0x034;
const QUEUE_NUM: usize = 0x038;
const QUEUE_READY: usize = 0x044;
const QUEUE_NOTIFY: usize = 0x050;
const STATUS: usize = 0x070;
const QUEUE_DESC_LOW: usize = 0x080;
const QUEUE_DRIVER_LOW: usize = 0x090;
const QUEUE_DEVICE_LOW: usize = 0x0A0;
const CONFIG: usize = 0x100;

const ST_ACK: u32 = 1;
const ST_DRIVER: u32 = 2;
const ST_DRIVER_OK: u32 = 4;
const ST_FEATURES_OK: u32 = 8;

const F_MAC: u32 = 1 << 5; // palavra 0 das features
const F_VERSION_1: u32 = 1; // palavra 1 (bit 32)

const QN: usize = 16; // descritores por fila
const BUF: usize = 2048; // buffer por descritor
const HDR: usize = 12; // virtio_net_hdr (com num_buffers, pois usamos VERSION_1)

#[repr(C)]
#[derive(Clone, Copy)]
struct Desc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

struct Queue {
    desc: usize,
    avail: usize,
    used: usize,
    bufs: usize,
    avail_idx: u16,
    last_used: u16,
}

impl Queue {
    fn new() -> Self {
        Queue {
            desc: dma::alloc(QN * 16, 4096),
            avail: dma::alloc(6 + 2 * QN, 4096),
            used: dma::alloc(6 + 8 * QN, 4096),
            bufs: dma::alloc(QN * BUF, 4096),
            avail_idx: 0,
            last_used: 0,
        }
    }
    fn set_desc(&self, i: usize, d: Desc) {
        unsafe { write_volatile((self.desc + i * 16) as *mut Desc, d) };
    }
    fn buf(&self, i: usize) -> usize {
        self.bufs + i * BUF
    }
    /// Põe o descritor `i` na fila disponível.
    fn push_avail(&mut self, i: u16) {
        unsafe {
            write_volatile((self.avail + 4 + 2 * (self.avail_idx as usize % QN)) as *mut u16, i);
            dsb();
            self.avail_idx = self.avail_idx.wrapping_add(1);
            write_volatile((self.avail + 2) as *mut u16, self.avail_idx);
            dsb();
        }
    }
    /// Próximo item devolvido pelo dispositivo: (descritor, bytes escritos).
    fn pop_used(&mut self) -> Option<(usize, usize)> {
        let idx = unsafe { read_volatile((self.used + 2) as *const u16) };
        if idx == self.last_used {
            return None;
        }
        dsb();
        let slot = self.used + 4 + 8 * (self.last_used as usize % QN);
        let (id, len) = unsafe { (read_volatile(slot as *const u32), read_volatile((slot + 4) as *const u32)) };
        self.last_used = self.last_used.wrapping_add(1);
        Some((id as usize % QN, len as usize))
    }
}

fn dsb() {
    unsafe { core::arch::asm!("dsb sy") };
}

pub struct VirtioNet {
    base: usize,
    rx: Queue,
    tx: Queue,
    tx_free: Vec<u16>,
    mac: [u8; 6],
}

fn reg_r(base: usize, off: usize) -> u32 {
    unsafe { read_volatile((base + off) as *const u32) }
}
fn reg_w(base: usize, off: usize, v: u32) {
    unsafe { write_volatile((base + off) as *mut u32, v) };
}

/// Procura um virtio-net (virtio-mmio versão 2) e o inicializa.
pub fn probe() -> Option<VirtioNet> {
    for slot in 0..SLOTS {
        let base = MMIO_BASE + slot * MMIO_STRIDE;
        if reg_r(base, MAGIC) != 0x7472_6976 || reg_r(base, DEVICE_ID) != 1 {
            continue;
        }
        if reg_r(base, VERSION) != 2 {
            crate::println!("Rede      : virtio-net legado em {base:#x}; use -global virtio-mmio.force-legacy=false");
            continue;
        }
        return init(base);
    }
    None
}

fn init(base: usize) -> Option<VirtioNet> {
    reg_w(base, STATUS, 0); // reset
    reg_w(base, STATUS, ST_ACK);
    reg_w(base, STATUS, ST_ACK | ST_DRIVER);
    reg_w(base, DEVICE_FEATURES_SEL, 0);
    let low = reg_r(base, DEVICE_FEATURES);
    reg_w(base, DEVICE_FEATURES_SEL, 1);
    let high = reg_r(base, DEVICE_FEATURES);
    if high & F_VERSION_1 == 0 {
        return None; // dispositivo sem virtio 1.0
    }
    reg_w(base, DRIVER_FEATURES_SEL, 0);
    reg_w(base, DRIVER_FEATURES, low & F_MAC);
    reg_w(base, DRIVER_FEATURES_SEL, 1);
    reg_w(base, DRIVER_FEATURES, F_VERSION_1);
    reg_w(base, STATUS, ST_ACK | ST_DRIVER | ST_FEATURES_OK);
    if reg_r(base, STATUS) & ST_FEATURES_OK == 0 {
        return None;
    }

    let mut rx = Queue::new();
    let tx = Queue::new();
    for (sel, q) in [(0u32, &rx), (1u32, &tx)] {
        reg_w(base, QUEUE_SEL, sel);
        if (reg_r(base, QUEUE_NUM_MAX) as usize) < QN {
            return None;
        }
        reg_w(base, QUEUE_NUM, QN as u32);
        reg_w(base, QUEUE_DESC_LOW, q.desc as u32);
        reg_w(base, QUEUE_DESC_LOW + 4, (q.desc as u64 >> 32) as u32);
        reg_w(base, QUEUE_DRIVER_LOW, q.avail as u32);
        reg_w(base, QUEUE_DRIVER_LOW + 4, (q.avail as u64 >> 32) as u32);
        reg_w(base, QUEUE_DEVICE_LOW, q.used as u32);
        reg_w(base, QUEUE_DEVICE_LOW + 4, (q.used as u64 >> 32) as u32);
        reg_w(base, QUEUE_READY, 1);
    }
    // Fila de recebimento: todos os buffers entregues ao dispositivo.
    for i in 0..QN {
        rx.set_desc(i, Desc { addr: rx.buf(i) as u64, len: BUF as u32, flags: 2, next: 0 }); // 2 = escrita do dispositivo
        rx.push_avail(i as u16);
    }
    reg_w(base, STATUS, ST_ACK | ST_DRIVER | ST_FEATURES_OK | ST_DRIVER_OK);
    reg_w(base, QUEUE_NOTIFY, 0);

    let mut mac = [0x02, 0x00, 0x00, 0x00, 0x00, 0x01];
    if low & F_MAC != 0 {
        for (i, b) in mac.iter_mut().enumerate() {
            *b = unsafe { read_volatile((base + CONFIG + i) as *const u8) };
        }
    }
    Some(VirtioNet { base, rx, tx, tx_free: (0..QN as u16).collect(), mac })
}

impl Nic for VirtioNet {
    fn name(&self) -> &'static str {
        "virtio-net"
    }
    fn mac(&self) -> [u8; 6] {
        self.mac
    }

    fn status(&self) -> alloc::string::String {
        alloc::format!("virtio.filas=rx usados {} tx livres {}
", self.rx.last_used, self.tx_free.len())
    }

    fn recv(&mut self, buf: &mut [u8]) -> Option<usize> {
        let (id, len) = self.rx.pop_used()?;
        let n = len.saturating_sub(HDR).min(buf.len()).min(BUF - HDR);
        let src = self.rx.buf(id) + HDR;
        unsafe { core::ptr::copy_nonoverlapping(src as *const u8, buf.as_mut_ptr(), n) };
        // Devolve o buffer ao dispositivo.
        self.rx.push_avail(id as u16);
        reg_w(self.base, QUEUE_NOTIFY, 0);
        Some(n)
    }

    fn send(&mut self, frame: &[u8]) -> bool {
        while let Some((id, _)) = self.tx.pop_used() {
            self.tx_free.push(id as u16); // o dispositivo terminou de enviar
        }
        let Some(id) = self.tx_free.pop() else { return false };
        if frame.len() + HDR > BUF {
            self.tx_free.push(id);
            return false;
        }
        let dst = self.tx.buf(id as usize);
        unsafe {
            core::ptr::write_bytes(dst as *mut u8, 0, HDR);
            core::ptr::copy_nonoverlapping(frame.as_ptr(), (dst + HDR) as *mut u8, frame.len());
        }
        self.tx.set_desc(id as usize, Desc { addr: dst as u64, len: (HDR + frame.len()) as u32, flags: 0, next: 0 });
        self.tx.push_avail(id);
        reg_w(self.base, QUEUE_NOTIFY, 1);
        true
    }
}
