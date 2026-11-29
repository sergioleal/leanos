//! Constantes específicas de cada placa. Escolhida pela feature do Cargo:
//!   (nenhuma)    Raspberry Pi 500 (BCM2712)
//!   board_qemu   QEMU -M raspi4b (BCM2711): mesmo "jeitão" de Pi, para fases 1-6
//!   board_virt   QEMU -M virt: placa genérica com PCIe + USB xHCI, para a fase 7+

use crate::drivers::framebuffer::Framebuffer;

/// Liga um core via PSCI CPU_ON: pede ao firmware (em EL3) ou ao QEMU com `smc`.
#[allow(dead_code)]
fn psci_cpu_on(mpidr: u64, entry: usize) -> bool {
    const PSCI_CPU_ON_64: u64 = 0xC400_0003;
    let ret: u64;
    unsafe {
        core::arch::asm!("smc #0",
            inlateout("x0") PSCI_CPU_ON_64 => ret,
            in("x1") mpidr, in("x2") entry as u64, in("x3") 0u64);
    }
    ret == 0
}

/// PSCI SYSTEM_RESET / SYSTEM_OFF: pede ao firmware para reiniciar/desligar.
#[allow(dead_code)]
fn psci_system(func: u32) -> ! {
    unsafe { core::arch::asm!("smc #0", in("x0") func as u64) };
    crate::arch::halt() // se o firmware não atender, ao menos para aqui
}
#[allow(dead_code)]
const PSCI_SYSTEM_OFF: u32 = 0x8400_0008;
#[allow(dead_code)]
const PSCI_SYSTEM_RESET: u32 = 0x8400_0009;

#[cfg(not(any(feature = "board_qemu", feature = "board_virt")))]
mod imp {
    use super::*;

    pub fn reboot() -> ! {
        psci_system(PSCI_SYSTEM_RESET)
    }
    pub fn poweroff() -> ! {
        psci_system(PSCI_SYSTEM_OFF)
    }
    pub const NAME: &str = "Raspberry Pi 500 (BCM2712)";

    /// Mailbox do VideoCore. bcm2712.dtsi: mailbox@7c013880, com o
    /// barramento 0x7c000000 mapeado em 0x10_7c000000 para a CPU.
    pub const MAILBOX_BASE: usize = 0x10_7C01_3880;

    /// GIC-400. bcm2712.dtsi: interrupt-controller@7fff9000.
    pub const GICD_BASE: usize = 0x10_7FFF_9000;
    pub const GICC_BASE: usize = 0x10_7FFF_A000;

    /// UART0 do RP1 (GPIO14/15) = 0x1F_0003_0000, mas só existe se o
    /// config.txt tiver `pciex4_reset=0` e `enable_rp1_uart=1`. Sem isso,
    /// acessar esse endereço gera exceção. Desligada por padrão.
    pub const UART_BASE: Option<usize> = None;

    pub const FB_WIDTH: u32 = 1920;
    pub const FB_HEIGHT: u32 = 1080;

    /// Faixas de periféricos (mapeadas como Device na MMU), em blocos de 1 GiB:
    /// SoC (mailbox, GIC, SD...) e RP1 (USB, Ethernet, GPIO) via PCIe.
    pub const MMIO_RANGES: &[(usize, usize)] =
        &[(0x10_0000_0000, 0x1_0000_0000), (0x1F_0000_0000, 0x1_0000_0000)];

    /// Usado só se o firmware não passar device tree (não deveria acontecer).
    pub const FALLBACK_RAM: &[(usize, usize)] = &[(0, 0x3F80_0000)];

    /// Controladora do slot de cartão SD. bcm2712.dtsi: mmc@1000fff000
    /// ("brcm,bcm2712-sdhci"). Confirmado no Pi 500 real.
    pub const SDHCI_BASES: &[usize] = &[0x10_00FF_F000];

    /// Sem PCIe para enumerar: o RP1 já vem configurado pelo firmware.
    pub const PCIE_ECAM: Option<usize> = None;
    pub const PCIE_MMIO: (usize, usize) = (0, 0);
    /// Controladoras USB do RP1 (DWC3 = xHCI). O kernel reseta o PCIe e o RP1
    /// (drivers/pcie_brcm.rs) e mapeia os periféricos do RP1 em 0x1F_0000_0000:
    /// usb0 em +0x20_0000, usb1 em +0x30_0000.
    pub const XHCI_FIXED: &[usize] = &[0x1F_0020_0000, 0x1F_0030_0000];
    pub const XHCI_DWC3: bool = true;
    /// O RP1 enxerga a RAM pela janela de entrada do PCIe, que o próprio kernel
    /// configura em 0x10_0000_0000 (pcie_brcm::DMA_BUS_BASE).
    pub const DMA_OFFSETS: &[u64] = &[0x10_0000_0000];

    pub fn start_core(core: usize, entry: usize) -> bool {
        psci_cpu_on((core as u64) << 8, entry) // A76: número do core em Aff1
    }

    pub fn framebuffer(depth: u32) -> Option<Framebuffer> {
        Framebuffer::new(FB_WIDTH, FB_HEIGHT, depth)
    }

    /// Segundo monitor (display 1 do firmware, tag "set display num").
    pub fn framebuffer2(depth: u32) -> Option<Framebuffer> {
        Framebuffer::new_on(Some(1), FB_WIDTH, FB_HEIGHT, depth)
    }
}

#[cfg(feature = "board_qemu")]
mod imp {
    use super::*;

    /// Sem PSCI no QEMU raspi4b: usa o watchdog do BCM2711 (PM_WDOG/PM_RSTC).
    pub fn reboot() -> ! {
        const PM_RSTC: usize = 0xFE10_001C;
        const PM_WDOG: usize = 0xFE10_0024;
        const PASSWORD: u32 = 0x5A00_0000;
        unsafe {
            core::ptr::write_volatile(PM_WDOG as *mut u32, PASSWORD | 10);
            let rstc = core::ptr::read_volatile(PM_RSTC as *const u32);
            core::ptr::write_volatile(PM_RSTC as *mut u32, PASSWORD | (rstc & !0x30) | 0x20);
        }
        crate::arch::halt()
    }
    pub fn poweroff() -> ! {
        crate::arch::irq_disable();
        crate::arch::halt()
    }
    pub const NAME: &str = "QEMU raspi4b (BCM2711)";
    pub const MAILBOX_BASE: usize = 0xFE00_B880;
    pub const GICD_BASE: usize = 0xFF84_1000;
    pub const GICC_BASE: usize = 0xFF84_2000;
    /// PL011 do BCM2711: o QEMU mostra no terminal com `-serial stdio`.
    pub const UART_BASE: Option<usize> = Some(0xFE20_1000);
    pub const FB_WIDTH: u32 = 1280;
    pub const FB_HEIGHT: u32 = 720;
    /// Periféricos do BCM2711 em "low peripheral mode": 0xFC00_0000-0xFFFF_FFFF.
    pub const MMIO_RANGES: &[(usize, usize)] = &[(0xFC00_0000, 0x0400_0000)];
    pub const FALLBACK_RAM: &[(usize, usize)] = &[(0, 0x3C00_0000)];

    /// BCM2711 tem duas controladoras SD: EMMC2 (0xFE34_0000, a do slot no
    /// Pi 4 real) e a Arasan antiga (0xFE30_0000). Tenta as duas.
    pub const SDHCI_BASES: &[usize] = &[0xFE34_0000, 0xFE30_0000];

    /// O QEMU raspi4b não emula PCIe nem xHCI.
    pub const PCIE_ECAM: Option<usize> = None;
    pub const PCIE_MMIO: (usize, usize) = (0, 0);
    pub const XHCI_FIXED: &[usize] = &[];
    pub const XHCI_DWC3: bool = false;
    pub const DMA_OFFSETS: &[u64] = &[0];

    /// Spin table: os cores 1-3 ficam num loop lendo o endereço 0xD8 + 8*core;
    /// quando deixa de ser zero, pulam para lá. `sev` os acorda do `wfe`.
    pub fn start_core(core: usize, entry: usize) -> bool {
        let slot = 0xD8 + 8 * core;
        unsafe { core::ptr::write_volatile(slot as *mut u64, entry as u64) };
        // O core secundário ainda está sem cache: o valor precisa estar na RAM.
        crate::arch::mmu::dcache_clean_invalidate(slot, 8);
        unsafe { core::arch::asm!("sev") };
        true
    }

    pub fn framebuffer(depth: u32) -> Option<Framebuffer> {
        Framebuffer::new(FB_WIDTH, FB_HEIGHT, depth)
    }

    /// O QEMU raspi4b entrega so um framebuffer.
    pub fn framebuffer2(_depth: u32) -> Option<Framebuffer> {
        None
    }
}

#[cfg(feature = "board_virt")]
mod imp {
    use super::*;

    pub fn reboot() -> ! {
        psci_system(PSCI_SYSTEM_RESET)
    }
    pub fn poweroff() -> ! {
        psci_system(PSCI_SYSTEM_OFF)
    }
    pub const NAME: &str = "QEMU virt (PCIe + USB xHCI)";
    /// Não existe VideoCore aqui (a tela vem do ramfb).
    #[allow(dead_code)]
    pub const MAILBOX_BASE: usize = 0;
    pub const GICD_BASE: usize = 0x0800_0000;
    pub const GICC_BASE: usize = 0x0801_0000;
    pub const UART_BASE: Option<usize> = Some(0x0900_0000);
    pub const FB_WIDTH: u32 = 1280;
    pub const FB_HEIGHT: u32 = 720;
    /// GIC, UART, fw_cfg, janela PCIe e ECAM: tudo entre 0x0800_0000 e 0x4000_0000
    /// (com `highmem=off` no QEMU, que põe o PCIe abaixo de 4 GiB).
    pub const MMIO_RANGES: &[(usize, usize)] = &[(0x0800_0000, 0x3800_0000)];
    pub const FALLBACK_RAM: &[(usize, usize)] = &[(0x4000_0000, 0x4000_0000)];
    pub const SDHCI_BASES: &[usize] = &[];

    /// PCIe "ECAM": o espaço de configuração de cada dispositivo é memória.
    pub const PCIE_ECAM: Option<usize> = Some(0x3F00_0000);
    /// Janela onde os registradores (BARs) dos dispositivos PCIe são colocados.
    pub const PCIE_MMIO: (usize, usize) = (0x1000_0000, 0x2EFF_0000);
    pub const XHCI_FIXED: &[usize] = &[];
    pub const XHCI_DWC3: bool = false;
    pub const DMA_OFFSETS: &[u64] = &[0];

    pub fn start_core(core: usize, entry: usize) -> bool {
        psci_cpu_on(core as u64, entry) // A72 do QEMU: número do core em Aff0
    }

    pub fn framebuffer(_depth: u32) -> Option<Framebuffer> {
        crate::drivers::ramfb::init(FB_WIDTH, FB_HEIGHT)
    }

    pub fn framebuffer2(_depth: u32) -> Option<Framebuffer> {
        None
    }
}

pub use imp::*;
