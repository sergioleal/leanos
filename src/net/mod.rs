//! Placa de rede crua (quadros Ethernet) para a biblioteca compartilhada /LIB/NET.
//!
//! A pilha TCP/IP não mora no kernel: ela é a biblioteca `user/lib/net.rs` (smoltcp), que o app
//! pede com `//@ usa: net` e só vai ao cartão se algum app escolhido a declara. O kernel só é dono
//! do hardware: um processo por vez "abre" a placa (exclusivo; a posse acaba quando ele fecha ou
//! morre) e troca quadros com ela pela syscall `nic`.
//!
//! Drivers: virtio-net (QEMU `-M virt`). A Ethernet do RP1 (Pi 500) e adaptadores USB entram
//! implementando `nic::Nic`.

pub mod nic;
#[cfg(feature = "board_virt")]
mod virtio;

use crate::sync::SpinLock;
use crate::task;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use nic::Nic;

struct Slot {
    nic: Box<dyn Nic>,
    /// Processo que abriu a placa (0 = livre).
    owner: u64,
}

static NIC: SpinLock<Option<Slot>> = SpinLock::new(None);

/// Procura a placa de rede. Retorna a linha de status do boot.
pub fn init() -> String {
    match nic::probe() {
        Some(n) => {
            let (name, m) = (n.name(), n.mac());
            NIC.lock(|s| *s = Some(Slot { nic: n, owner: 0 }));
            format!("{name}, MAC {}", fmt_mac(&m))
        }
        None => String::from("nenhuma placa de rede"),
    }
}

fn fmt_mac(m: &[u8; 6]) -> String {
    format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", m[0], m[1], m[2], m[3], m[4], m[5])
}

/// O dono ainda existe? (Consulta o escalonador: nunca chame com a trava da placa presa.)
fn alive(pid: u64) -> bool {
    pid != 0 && matches!(task::wait_status(pid), task::WaitStatus::Running)
}

/// Abre a placa para `pid`. Falha se não há placa ou outro processo vivo já a abriu.
pub fn open(pid: u64) -> bool {
    let owner = NIC.lock(|s| s.as_ref().map(|s| s.owner));
    let Some(owner) = owner else { return false };
    if owner != pid && alive(owner) {
        return false;
    }
    NIC.lock(|s| {
        let Some(s) = s else { return false };
        s.owner = pid;
        // Quadros que chegaram antes de alguém abrir não interessam.
        let mut junk = [0u8; 2048];
        while s.nic.recv(&mut junk).is_some() {}
        true
    })
}

pub fn close(pid: u64) {
    NIC.lock(|s| {
        if let Some(s) = s {
            if s.owner == pid {
                s.owner = 0;
            }
        }
    });
}

/// "placa=<nome>\nmac=aa:bb:...\n"
pub fn info() -> Option<String> {
    NIC.lock(|s| s.as_ref().map(|s| format!("placa={}\nmac={}\n", s.nic.name(), fmt_mac(&s.nic.mac()))))
}

/// Próximo quadro recebido: `Some(Some(n))`, `Some(None)` se não há, `None` se `pid` não é o dono.
pub fn recv(pid: u64, buf: &mut [u8]) -> Option<Option<usize>> {
    NIC.lock(|s| {
        let s = s.as_mut().filter(|s| s.owner == pid)?;
        Some(s.nic.recv(buf))
    })
}

pub fn send(pid: u64, frame: &[u8]) -> bool {
    NIC.lock(|s| s.as_mut().filter(|s| s.owner == pid).is_some_and(|s| s.nic.send(frame)))
}
