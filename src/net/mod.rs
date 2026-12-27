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
#[cfg(not(any(feature = "board_virt", feature = "board_qemu")))]
mod rp1_gem;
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
        s.nic.open();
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
    NIC.lock(|s| s.as_ref().map(|s| format!("placa={}\nmac={}\n{}", s.nic.name(), fmt_mac(&s.nic.mac()), s.nic.status())))
}

/// Próximo quadro recebido: `Some(Some(n))`, `Some(None)` se não há, `None` se `pid` não é o dono.
pub fn recv(pid: u64, buf: &mut [u8]) -> Option<Option<usize>> {
    NIC.lock(|s| {
        let s = s.as_mut().filter(|s| s.owner == pid)?;
        Some(s.nic.recv(buf))
    })
}

/// `net_wait(prazo_us)` (docs/UPDATE_VAZAO.md, 12): espera ate chegar quadro ou vencer o prazo (<= 1 ms), dormindo em WFE em vez de
/// girar. Devolve 1 = ha quadro, 0 = prazo, `u64::MAX` = `pid` nao e o dono da placa. NAO recebe nem muda o anel: a leitura do quadro
/// continua no `recv`. Solta a trava da placa entre as conferencias. O evento periodico do timer (~4,7 us, igual ao `esp_espera` do audio)
/// e a rede de seguranca: o WFE nunca dorme sem acordar; a verdade e sempre o descritor + o contador.
pub fn rx_espera(pid: u64, prazo_us: u64) -> u64 {
    let f = crate::arch::timer::frequency().max(1);
    let prazo = prazo_us.min(1000) * f / 1_000_000;
    let t0 = crate::arch::timer::counter();
    loop {
        match NIC.lock(|s| s.as_ref().filter(|s| s.owner == pid).map(|s| s.nic.rx_pronto())) {
            None => return u64::MAX,
            Some(true) => return 1,
            Some(false) => {}
        }
        if crate::arch::timer::counter().wrapping_sub(t0) >= prazo {
            return 0;
        }
        // garante o evento do timer no nucleo ONDE a thread esta agora (pode ter migrado); so liga, nunca desliga (so afeta quem usa WFE)
        unsafe {
            let mut k: u64;
            core::arch::asm!("mrs {k}, cntkctl_el1", k = out(reg) k, options(nomem, nostack));
            if k & 4 == 0 {
                k = (k & !0xFC) | (7 << 4) | 4;
                core::arch::asm!("msr cntkctl_el1, {k}", "isb", k = in(reg) k, options(nomem, nostack));
            }
            core::arch::asm!("wfe", options(nomem, nostack));
        }
    }
}

pub fn send(pid: u64, frame: &[u8]) -> bool {
    NIC.lock(|s| s.as_mut().filter(|s| s.owner == pid).is_some_and(|s| s.nic.send(frame)))
}

// ------------------------------------------------------------------ depuração do RP1

/// Janela de periféricos do RP1 que a depuração pode ler/escrever (16 MiB).
#[cfg(not(any(feature = "board_virt", feature = "board_qemu")))]
const RP1_WINDOW: core::ops::Range<usize> = 0x1F_0000_0000..0x1F_0100_0000;

/// Lê um registrador de 32 bits do RP1 (endereço da CPU, alinhado). Só para diagnóstico.
pub fn rp1_read(addr: usize) -> Option<u32> {
    #[cfg(not(any(feature = "board_virt", feature = "board_qemu")))]
    if RP1_WINDOW.contains(&addr) && addr % 4 == 0 {
        return Some(unsafe { core::ptr::read_volatile(addr as *const u32) });
    }
    let _ = addr;
    None
}

/// Escreve um registrador de 32 bits do RP1. Só para diagnóstico: um valor errado pode derrubar o USB.
pub fn rp1_write(addr: usize, value: u32) -> bool {
    #[cfg(not(any(feature = "board_virt", feature = "board_qemu")))]
    if RP1_WINDOW.contains(&addr) && addr % 4 == 0 {
        unsafe { core::ptr::write_volatile(addr as *mut u32, value) };
        return true;
    }
    let _ = (addr, value);
    false
}
