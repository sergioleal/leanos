//! USB: encontra as controladoras xHCI da placa (por PCIe ou endereço fixo),
//! configura os dispositivos e mantém uma thread que lê os teclados.

use super::{pci, xhci::Xhci};
use crate::sync::SpinLock;
use crate::{board, input, task};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

static CONTROLLERS: SpinLock<Vec<Xhci>> = SpinLock::new(Vec::new());

/// Inicializa tudo e devolve mensagens para mostrar no boot.
pub fn init() -> Vec<String> {
    let mut log = Vec::new();
    let mut bases: Vec<usize> = board::XHCI_FIXED.to_vec();
    for d in pci::scan() {
        if d.class == pci::CLASS_XHCI {
            match pci::enable_bar0(&d) {
                Some(bar) => {
                    log.push(format!("PCIe {:02x}:{:02x}.{} xHCI {:04x}:{:04x}", d.bus, d.dev, d.func, d.vendor, d.device));
                    bases.push(bar);
                }
                None => log.push(format!("PCIe {:02x}:{:02x}.{}: sem BAR utilizavel", d.bus, d.dev, d.func)),
            }
        }
    }
    if bases.is_empty() {
        log.push(String::from("nenhuma controladora nesta placa"));
        return log;
    }
    for base in bases {
        match Xhci::new(base) {
            Ok(mut x) => {
                x.probe_ports();
                log.append(&mut x.log);
                CONTROLLERS.lock(|c| c.push(x));
            }
            Err(e) => log.push(format!("xHCI em {base:#x}: {e}")),
        }
    }
    log
}

pub fn keyboard_count() -> usize {
    CONTROLLERS.lock(|c| c.iter().map(|x| x.keyboards.len()).sum())
}

/// Thread de kernel: olha os teclados a cada 5 ms e põe as teclas na fila.
pub extern "C" fn poll_thread(_: usize) {
    loop {
        CONTROLLERS.lock(|c| {
            for x in c.iter_mut() {
                x.poll(&mut |ch| input::push(ch));
            }
        });
        task::ksleep(5);
    }
}
