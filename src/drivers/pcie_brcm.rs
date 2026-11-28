//! Controlador PCIe do BCM2712 (Pi 5/500) e o chip RP1 ligado a ele.
//!
//! O RP1 é o "chip de I/O" do Pi 5/500 (USB, Ethernet, GPIO...), conectado ao
//! SoC por PCIe x4. Para usar o USB do RP1, o kernel precisa:
//!   1. resetar e configurar a ponte PCIe do SoC (o "root complex");
//!   2. resetar o RP1 (sinal PERST#) e esperar o link PCIe subir;
//!   3. dizer à ponte quais endereços passam em cada sentido:
//!        CPU 0x1F_0000_0000  -> PCIe 0           (saída: periféricos do RP1)
//!        PCIe 0x10_0000_0000 -> RAM física 0     (entrada: DMA do RP1)
//!   4. configurar os BARs do RP1 para os periféricos aparecerem em PCIe 0.
//!
//! Primeiro teste no Pi 500: com `pciex4_reset=0` (RP1 deixado pelo firmware)
//! a controladora USB respondia 0xDEADDEAD. Fazer o reset completo é o caminho
//! que funciona em outros projetos bare metal.
//!
//! Referências (fatos: endereços, valores e ordem dos passos): driver Linux
//! `drivers/pci/controller/pcie-brcmstb.c` e a biblioteca Circle
//! (`lib/bcmpciehostbridge.cpp`). Esta implementação foi escrita do zero.

use crate::arch::timer;
use alloc::format;
use alloc::string::String;
use core::ptr::{read_volatile, write_volatile};

/// Registradores da ponte PCIe que fala com o RP1 ("pcie2" no device tree).
const BRIDGE: usize = 0x10_0012_0000;
/// Controlador de reset do BCM2712 (bancos de 32 linhas, 0x18 bytes cada).
const RESET_CTRL: usize = 0x10_0150_4318;
/// Calibração de resistores (rescal) do PHY de SATA/PCIe.
const RESCAL: usize = 0x10_0011_9500;
const BRIDGE_RESET_LINE: u32 = 44;

// Registradores da ponte (deslocamentos a partir de BRIDGE)
const RC_VENDOR_REG1: usize = 0x0188;
const RC_ID_VAL3: usize = 0x043C;
const RC_LINK_CAPABILITY: usize = 0x04DC;
const RC_TL_VDM_CTL1: usize = 0x0A0C;
const RC_TL_VDM_CTL0: usize = 0x0A20;
const RC_MDIO_ADDR: usize = 0x1100;
const RC_MDIO_WR_DATA: usize = 0x1104;
const RC_PHY_CTL_15: usize = 0x184C;
const MISC_CTRL: usize = 0x4008;
const MEM_WIN0_LO: usize = 0x400C;
const MEM_WIN0_HI: usize = 0x4010;
const RC_BAR1_LO: usize = 0x402C;
const RC_BAR2_LO: usize = 0x4034;
const RC_BAR2_HI: usize = 0x4038;
const RC_BAR3_LO: usize = 0x403C;
const RC_CONFIG_RETRY_TIMEOUT: usize = 0x405C;
const PCIE_CTRL: usize = 0x4064;
const PCIE_STATUS: usize = 0x4068;
const REVISION: usize = 0x406C;
const MEM_WIN0_BASE_LIMIT: usize = 0x4070;
const MEM_WIN0_BASE_HI: usize = 0x4080;
const MEM_WIN0_LIMIT_HI: usize = 0x4084;
const MISC_CTRL_1: usize = 0x40A0;
const UBUS_CTRL: usize = 0x40A4;
const UBUS_TIMEOUT: usize = 0x40A8;
const UBUS_BAR2_REMAP: usize = 0x40B4;
const VDM_QOS_MAP_HI: usize = 0x4164;
const VDM_QOS_MAP_LO: usize = 0x4168;
const AXI_INTF_CTRL: usize = 0x416C;
const AXI_READ_ERROR_DATA: usize = 0x4170;
const HARD_DEBUG: usize = 0x4304;
/// Espaço de configuração de dispositivos atrás da ponte: escreve-se o
/// índice (barramento/dispositivo/função) e acessa-se a janela de dados.
const EXT_CFG_DATA: usize = 0x8000;
const EXT_CFG_INDEX: usize = 0x9000;
/// Capacidade "PCI Express" do próprio root complex.
const PCIE_CAP: usize = 0x00AC;

/// Janela de entrada (DMA): a RAM física aparece para o RP1 neste endereço.
pub const DMA_BUS_BASE: u64 = 0x10_0000_0000;
const DMA_WINDOW_SIZE: u64 = 64 << 30; // 64 GiB (precisa ser potência de 2)
/// Janela de saída: periféricos do RP1, vistos pela CPU.
const OUT_CPU_BASE: u64 = 0x1F_0000_0000;
const OUT_SIZE: u64 = 0xFFFF_FFFC;

const RP1_VENDOR: u16 = 0x1DE4;

fn r(off: usize) -> u32 {
    unsafe { read_volatile((BRIDGE + off) as *const u32) }
}
fn w(off: usize, v: u32) {
    unsafe { write_volatile((BRIDGE + off) as *mut u32, v) }
}
/// Lê-modifica-escreve: zera os bits de `clear`, liga os de `set`.
fn rmw(off: usize, clear: u32, set: u32) {
    w(off, (r(off) & !clear) | set);
}
fn w8(addr: usize, v: u8) {
    unsafe { write_volatile(addr as *mut u8, v) }
}
fn w16(addr: usize, v: u16) {
    unsafe { write_volatile(addr as *mut u16, v) }
}
fn r32(addr: usize) -> u32 {
    unsafe { read_volatile(addr as *const u32) }
}
fn w32(addr: usize, v: u32) {
    unsafe { write_volatile(addr as *mut u32, v) }
}

fn reset_line(line: u32, assert: bool) {
    let bank = RESET_CTRL + (line as usize / 32) * 0x18;
    let reg = if assert { bank } else { bank + 4 }; // SET / CLEAR
    w32(reg, 1 << (line % 32));
    timer::delay_us(200);
}

/// Calibração dos resistores do PHY (precisa rodar antes do PCIe).
fn rescal() -> Result<(), &'static str> {
    w32(RESCAL, r32(RESCAL) | 1);
    let deadline = timer::uptime_us() + 10_000;
    while r32(RESCAL + 8) & 1 == 0 {
        if timer::uptime_us() > deadline {
            return Err("rescal nao terminou");
        }
    }
    w32(RESCAL, r32(RESCAL) & !1);
    Ok(())
}

/// Escreve num registrador do PHY via MDIO (barramento serial interno).
fn mdio_write(reg: u32, data: u16) {
    w(RC_MDIO_ADDR, reg); // porta 0, comando 0 = escrita
    let _ = r(RC_MDIO_ADDR);
    w(RC_MDIO_WR_DATA, 0x8000_0000 | data as u32);
    for _ in 0..10 {
        if r(RC_MDIO_WR_DATA) & 0x8000_0000 == 0 {
            return;
        }
        timer::delay_us(10);
    }
}

/// Ajusta o PLL do PCIe para o cristal de 54 MHz do Pi 5/500.
fn pll_54mhz() {
    mdio_write(0x1F, 0x1600);
    for (reg, data) in [(0x16, 0x50B9), (0x17, 0xBDA1), (0x18, 0x0094), (0x19, 0x97B4), (0x1B, 0x5030), (0x1C, 0x5030), (0x1E, 0x0007)] {
        mdio_write(reg, data);
    }
    timer::delay_us(200);
}

fn link_up() -> bool {
    let s = r(PCIE_STATUS);
    s & (1 << 4) != 0 && s & (1 << 5) != 0 // PHY link up + data link ativo
}

/// Endereço da janela de configuração de um dispositivo no barramento 1.
fn device_cfg(bus: u32, dev: u32, func: u32) -> usize {
    w(EXT_CFG_INDEX, (bus << 20) | (dev << 15) | (func << 12));
    BRIDGE + EXT_CFG_DATA
}

/// Liga a energia (VBUS) das portas USB de trás.
///
/// No Pi 5/500 o pino GPIO42 do RP1 ("USB_VBUS_EN") liga a chave de energia
/// das portas, e o GPIO43 ("USB_OC_N") avisa sobrecorrente. Na função "vbus1"
/// (posição 2 do multiplexador) os dois ficam ligados direto à controladora
/// USB, que então aciona a energia quando o bit PP (port power) da porta é 1.
/// Depois que o kernel reseta o RP1, esses pinos voltam ao padrão (desligados).
/// Fonte dos fatos: pinctrl-rp1.c e bcm2712-rpi-5-b.dts (Linux).
pub fn enable_usb_vbus() {
    const IO_BANK2: usize = 0x1F_000D_8000; // GPIO 34-53: STATUS/CTRL, 8 bytes por pino
    const PADS_BANK2: usize = 0x1F_000F_8004; // pads, 4 bytes por pino
    const FUNC_VBUS1: u32 = 2;
    const PAD_IN_ENABLE: u32 = 1 << 6;
    const PAD_OUT_DISABLE: u32 = 1 << 7;
    for (gpio, is_output) in [(42usize, true), (43usize, false)] {
        let j = gpio - 34;
        let ctrl = IO_BANK2 + 8 * j + 4;
        let pad = PADS_BANK2 + 4 * j;
        let p = r32(pad);
        let p = if is_output { p & !PAD_OUT_DISABLE } else { (p | PAD_IN_ENABLE) & !PAD_OUT_DISABLE };
        w32(pad, p);
        w32(ctrl, (r32(ctrl) & !0x1F) | FUNC_VBUS1);
    }
}

/// Reseta e configura o PCIe e o RP1. Retorna uma descrição para o log.
pub fn init_rp1() -> Result<String, String> {
    rescal()?;

    // Reset da ponte e garantia de que o RP1 fica em reset (PERST# ativo).
    reset_line(BRIDGE_RESET_LINE, true);
    reset_line(BRIDGE_RESET_LINE, false);
    rmw(PCIE_CTRL, 1 << 2, 0); // PERSTB = 0: RP1 em reset

    rmw(HARD_DEBUG, 1 << 27, 0); // liga o SerDes (sai do modo IDDQ)
    let _ = r(HARD_DEBUG);
    timer::delay_us(200);
    let rev = r(REVISION) & 0xFFFF;

    pll_54mhz();
    rmw(RC_PHY_CTL_15, 0xFF, 0x12); // período do clock de PM: 18,52 ns

    // Habilita acesso, burst de 256 bytes, modo RCB/MPS, leitura de config sem erro.
    rmw(MISC_CTRL, 3 << 20, (1 << 12) | (1 << 13) | (1 << 20) | (1 << 10));

    // QoS: o BCM2712 tem um erro na busca de encaminhamento; desliga.
    rmw(AXI_INTF_CTRL, 1 << 7, 0);
    rmw(MISC_CTRL_1, 1 << 5, 0);
    rmw(MISC_CTRL_1, 0, 1 << 5);
    w(VDM_QOS_MAP_LO, 0xBBAA_9888);
    w(VDM_QOS_MAP_HI, 0xBBAA_9888);
    w(RC_TL_VDM_CTL1, 0);
    rmw(RC_TL_VDM_CTL0, 0, 0x7_0000);

    // Janela de ENTRADA: PCIe 0x10_0000_0000 (64 GiB) -> RAM física 0.
    let size_code = DMA_WINDOW_SIZE.ilog2() - 15; // codificação do campo SIZE
    w(RC_BAR2_LO, (DMA_BUS_BASE as u32) | size_code);
    w(RC_BAR2_HI, (DMA_BUS_BASE >> 32) as u32);
    rmw(UBUS_BAR2_REMAP, 0, 1);
    rmw(MISC_CTRL, 0x1F << 27, size_code << 27); // tamanho da região "SCB0"

    // Leituras com erro devolvem 0xFFFFFFFF (em vez de exceção) e timeouts longos.
    rmw(UBUS_CTRL, 0, (1 << 13) | (1 << 19));
    w(AXI_READ_ERROR_DATA, 0xFFFF_FFFF);
    w(UBUS_TIMEOUT, 0x0B2D_0000);
    w(RC_CONFIG_RETRY_TIMEOUT, 0x0ABA_0000);

    rmw(RC_BAR1_LO, 0x1F, 0); // desliga as outras janelas de entrada
    rmw(RC_BAR3_LO, 0x1F, 0);
    rmw(RC_LINK_CAPABILITY, 3 << 10, 3 << 10); // anuncia ASPM L0s/L1

    // PCIe geração 2 (5 GT/s).
    rmw(PCIE_CAP + 0x0C, 0xF, 2);
    unsafe {
        let lnkctl2 = (BRIDGE + PCIE_CAP + 0x30) as *mut u16;
        write_volatile(lnkctl2, (read_volatile(lnkctl2) & !0xF) | 2);
    }

    rmw(RC_ID_VAL3, 0xFF_FFFF, 0x06_0400); // a ponte se apresenta como "ponte PCI-PCI"

    // Janela de SAÍDA: CPU 0x1F_0000_0000 -> PCIe 0.
    let base_mb = OUT_CPU_BASE >> 20;
    let limit_mb = (OUT_CPU_BASE + OUT_SIZE - 1) >> 20;
    w(MEM_WIN0_LO, 0);
    w(MEM_WIN0_HI, 0);
    rmw(MEM_WIN0_BASE_LIMIT, 0xFFF0_FFF0, (((base_mb & 0xFFF) as u32) << 4) | (((limit_mb & 0xFFF) as u32) << 20));
    rmw(MEM_WIN0_BASE_HI, 0xFF, (base_mb >> 12) as u32);
    rmw(MEM_WIN0_LIMIT_HI, 0xFF, (limit_mb >> 12) as u32);

    rmw(RC_VENDOR_REG1, 3 << 2, 0); // little-endian

    // Solta o reset do RP1 e espera o link subir.
    rmw(PCIE_CTRL, 0, 1 << 2);
    timer::delay_us(100_000);
    let deadline = timer::uptime_us() + 1_000_000;
    while !link_up() {
        if timer::uptime_us() > deadline {
            return Err(format!("link PCIe nao subiu (status {:#x}, rev {rev:#x})", r(PCIE_STATUS)));
        }
        timer::delay_us(1000);
    }
    rmw(HARD_DEBUG, (1 << 1) | (1 << 21), 0); // sem gating de clock via CLKREQ#

    // Ponte (barramento 0): encaminha o barramento 1 e habilita memória + bus master.
    let rc = BRIDGE;
    w8(rc + 0x0C, 16); // tamanho da linha de cache (em palavras)
    w8(rc + 0x19, 1); // barramento secundário
    w8(rc + 0x1A, 1); // barramento subordinado
    w16(rc + 0x20, 0); // janela de memória
    w16(rc + 0x22, 0);
    w8(rc + 0x3E, 1); // controle da ponte: paridade
    w8(rc + PCIE_CAP + 0x1C, 0x10); // root control: CRS visível
    w16(rc + 0x04, 0x0146); // memória | bus master | paridade | SERR

    // RP1 (barramento 1, dispositivo 0).
    let cfg = device_cfg(1, 0, 0);
    let id = r32(cfg);
    if id as u16 != RP1_VENDOR {
        return Err(format!("RP1 nao encontrado no PCIe (id {id:#010x})"));
    }
    w8(cfg + 0x0C, 16);
    w32(cfg + 0x10, 0x4); // BAR0/1 (64 bits) = 0: periféricos do RP1 em PCIe 0
    w32(cfg + 0x14, 0);
    w32(cfg + 0x18, 0x40_0000); // BAR2/3 = 0x40_0000: SRAM do RP1
    w32(cfg + 0x1C, 0);
    w16(cfg + 0x04, 0x0146);

    Ok(format!(
        "PCIe do RP1: ponte rev {rev:#x}, link ok, RP1 {:04x}:{:04x}, DMA em +{DMA_BUS_BASE:#x}",
        id as u16,
        id >> 16
    ))
}
