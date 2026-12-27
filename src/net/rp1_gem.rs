//! Ethernet do RP1 (Pi 500): MAC Cadence GEM_GXL, PHY Broadcom BCM54213PE em RGMII.
//!
//! **Estado: 1ª etapa, nunca rodou no aparelho.** Foi escrito a partir do driver `macb` do Linux e do
//! device tree do Pi 5 (`ethernet@100000` do RP1: `raspberrypi,rp1-gem`, PHY no endereço MDIO 1,
//! `rgmii-id`). O que NÃO se sabe sem testar no Pi (o kernel reseta o RP1 no boot, então nada foi
//! configurado pelo firmware): se o relógio da Ethernet do RP1 já está ligado, se o PHY está fora de
//! reset e quais atrasos RGMII ele usa. Por isso:
//!
//!   * o boot NÃO toca no hardware: só uma abertura da placa (o app de rede) o inicializa;
//!   * `status()` (mostrado pelo `netdemo`) conta o que aconteceu: MID da GEM, PHY achado, BMSR,
//!     contadores e registradores. A tela é o único "serial" do Pi 500;
//!   * o app `rp1dbg` lê/escreve registradores do RP1 para investigar (relógios, GPIO de reset).
//!
//! Só gigabit: o RP1 troca o relógio do RGMII por velocidade (125/25/2,5 MHz) pelo controlador de
//! relógios dele, que ainda não é configurado aqui. O PHY anuncia só 1000BASE-T full duplex.
//!
//! Descritores de 64 bits (o RP1 enxerga a RAM pela janela de entrada do PCIe em 0x10_0000_0000):
//! `[addr_lo, ctrl, addr_hi, 0]`. Sem interrupções: tudo por polling.

use super::nic::Nic;
use crate::arch::timer;
use crate::board::DMA_OFFSETS;
use crate::drivers::{dma, mailbox};
use alloc::format;
use alloc::string::String;
use core::ptr::{read_volatile, write_volatile};

/// Base da GEM vista pela CPU: RP1 0x4010_0000 -> janela 0x1F_0000_0000 + 0x10_0000.
const GEM_BASE: usize = 0x1F_0010_0000;

// Registradores (macb.h do Linux).
const NCR: usize = 0x000;
const NCFGR: usize = 0x004;
const NSR: usize = 0x008;
const USRIO: usize = 0x00C;
const DMACFG: usize = 0x010;
const TSR: usize = 0x014;
const RBQP: usize = 0x018;
const TBQP: usize = 0x01C;
const RSR: usize = 0x020;
const ISR: usize = 0x024;
const IDR: usize = 0x02C;
const MAN: usize = 0x034;
const HRB: usize = 0x080;
const HRT: usize = 0x084;
const SA1B: usize = 0x088;
const SA1T: usize = 0x08C;
const MID: usize = 0x0FC;
const DCFG1: usize = 0x280;
const DCFG6: usize = 0x294;
const TBQPH: usize = 0x4C8;
const RBQPH: usize = 0x4D4;

// NCR
const NCR_RE: u32 = 1 << 2;
const NCR_TE: u32 = 1 << 3;
const NCR_MPE: u32 = 1 << 4;
const NCR_CLRSTAT: u32 = 1 << 5;
const NCR_TSTART: u32 = 1 << 9;
// NCFGR
const NCFGR_FD: u32 = 1 << 1;
const NCFGR_GBE: u32 = 1 << 10;
const NCFGR_DRFCS: u32 = 1 << 17; // descarta o FCS dos quadros recebidos
// NSR
const NSR_IDLE: u32 = 1 << 2; // gerenciamento (MDIO) ocioso
// DMACFG
const DMACFG_TXPBMS: u32 = 1 << 10;
const DMACFG_ADDR64: u32 = 1 << 30;

/// Anel de RX: 16 buffers transbordava no #0376 (RSR 0x7 = overrun; docs/UPDATE_VAZAO.md 15, H1). 64 se o pool de DMA (2 MiB, compartilhado
/// com o USB) tiver >= 160 KiB livres na abertura, senao os 16 de antes (nunca esgota o pool).
const RX_BUFS_MIN: usize = 16;
const RX_BUFS_MAX: usize = 64;
const TX_BUFS: usize = 8;
const BUF: usize = 2048;
const DESC: usize = 16; // descritor de 64 bits

const PHY_ADDR: u32 = 1; // Pi 5/500: BCM54213PE em MDIO 1

#[derive(Clone, Copy, PartialEq)]
enum State {
    /// Nada foi feito no hardware.
    Idle,
    /// Hardware pronto, esperando o link do PHY.
    Linking,
    Up,
    Failed,
}

pub struct Rp1Gem {
    mac: [u8; 6],
    state: State,
    msg: String,
    phy: Option<u32>,
    phy_id: u32,
    bmsr: u16,
    gbsr: u16,
    mid: u32,
    rx_ring: usize,
    rx_bufs: usize,
    tx_ring: usize,
    tx_bufs: usize,
    rx_idx: usize,
    rx_n: usize,
    tx_idx: usize,
    since_us: u64,
    last_poll_us: u64,
    rx_frames: u32,
    tx_frames: u32,
    tx_full: u32,
    /// Diagnóstico do reset do PHY (GPIO 32 do RP1) e das leituras cruas do MDIO.
    gpio_note: String,
    mdio_note: String,
}

/// Sempre existe no Pi 500 (não toca no hardware). O MAC vem do firmware (mailbox).
pub fn probe() -> Option<Rp1Gem> {
    let mac = mailbox::board_mac().unwrap_or([0x02, 0x4C, 0x65, 0x61, 0x6E, 0x01]);
    Some(Rp1Gem {
        mac,
        state: State::Idle,
        msg: String::from("nao iniciada"),
        phy: None,
        phy_id: 0,
        bmsr: 0,
        gbsr: 0,
        mid: 0,
        rx_ring: 0,
        rx_bufs: 0,
        tx_ring: 0,
        tx_bufs: 0,
        rx_idx: 0,
        rx_n: RX_BUFS_MIN,
        tx_idx: 0,
        since_us: 0,
        last_poll_us: 0,
        rx_frames: 0,
        tx_frames: 0,
        tx_full: 0,
        gpio_note: String::new(),
        mdio_note: String::new(),
    })
}

fn r(off: usize) -> u32 {
    unsafe { read_volatile((GEM_BASE + off) as *const u32) }
}
fn w(off: usize, v: u32) {
    unsafe { write_volatile((GEM_BASE + off) as *mut u32, v) }
}
fn dsb() {
    unsafe { core::arch::asm!("dsb sy") };
}
fn rd(addr: usize) -> u32 {
    unsafe { read_volatile(addr as *const u32) }
}
fn wr(addr: usize, v: u32) {
    unsafe { write_volatile(addr as *mut u32, v) }
}

fn bus(phys: usize) -> u64 {
    phys as u64 + DMA_OFFSETS[0]
}

impl Rp1Gem {
    /// Lê um registrador do PHY por MDIO. `None` se o gerenciamento não ficou ocioso.
    fn mdio_read(&self, phy: u32, reg: u32) -> Option<u16> {
        let frame = (1 << 30) | (2 << 28) | (phy << 23) | (reg << 18) | (2 << 16);
        w(MAN, frame);
        self.mdio_wait()?;
        Some(r(MAN) as u16)
    }

    fn mdio_write(&self, phy: u32, reg: u32, v: u16) -> Option<()> {
        let frame = (1 << 30) | (1 << 28) | (phy << 23) | (reg << 18) | (2 << 16) | v as u32;
        w(MAN, frame);
        self.mdio_wait()
    }

    fn mdio_wait(&self) -> Option<()> {
        let end = timer::uptime_us() + 2000;
        while r(NSR) & NSR_IDLE == 0 {
            if timer::uptime_us() > end {
                return None;
            }
        }
        Some(())
    }

    fn fail(&mut self, why: String) {
        crate::println!("[rp1-eth] FALHOU: {why}");
        self.msg = why;
        self.state = State::Failed;
    }

    /// Procura o PHY (endereço 1 primeiro). `Err(())` = o MDIO não ficou ocioso. Guarda as leituras cruas
    /// do registrador 2 (ID) dos endereços 1 e 0 para o diagnóstico.
    fn scan_phy(&mut self) -> Result<Option<u32>, ()> {
        self.mdio_note.clear();
        for addr in [PHY_ADDR].into_iter().chain((0..32).filter(|&a| a != PHY_ADDR)) {
            match self.mdio_read(addr, 2) {
                Some(id) if id != 0 && id != 0xFFFF => {
                    self.phy_id = (id as u32) << 16 | self.mdio_read(addr, 3).unwrap_or(0) as u32;
                    return Ok(Some(addr));
                }
                None => return Err(()),
                Some(raw) => {
                    if addr <= PHY_ADDR {
                        self.mdio_note.push_str(&format!("[{addr}]={raw:#06x} "));
                    }
                }
            }
        }
        Ok(None)
    }

    /// Pulsa ETH_RST_N, o reset do PHY: GPIO 32 do RP1 (banco 1, pino 4). Usa os "overrides" do controle do
    /// pino (OUTOVER bits 13:12: 2 = nível baixo, 3 = nível alto; OEOVER bits 15:14: 3 = saída forçada), então
    /// vale qualquer função selecionada. Endereços: io_bank1 em 0x400D4000 e pads em 0x400F4000 do RP1
    /// (o mesmo desenho do GPIO 42 em `pcie_brcm::enable_usb_vbus`).
    fn release_phy_reset(&mut self) {
        const IO_BANK1: usize = 0x1F_000D_4000;
        const PADS_BANK1: usize = 0x1F_000F_4000;
        const J: usize = 32 - 28;
        let ctrl = IO_BANK1 + 8 * J + 4;
        let pad = PADS_BANK1 + 4 + 4 * J;
        let (c0, p0) = (rd(ctrl), rd(pad));
        wr(pad, p0 & !(1 << 7)); // pad com a saída habilitada
        let base = c0 & !(0xF << 12);
        wr(ctrl, base | (3 << 14) | (2 << 12)); // saída forçada, nível baixo = reset
        timer::delay_us(10_000);
        wr(ctrl, base | (3 << 14) | (3 << 12)); // nível alto = o PHY sai do reset
        timer::delay_us(150_000); // o PHY precisa de um tempo para responder no MDIO
        self.gpio_note = format!("antes ctrl {c0:#x} pad {p0:#x}; depois ctrl {:#x} status {:#x} pad {:#x}", rd(ctrl), rd(ctrl - 4), rd(pad));
        crate::println!("[rp1-eth] GPIO 32: {}", self.gpio_note);
    }

    /// Liga o hardware: reset da GEM, filas, MDIO, PHY. Termina com o PHY negociando (`Linking`).
    fn begin(&mut self) {
        crate::println!("[rp1-eth] lendo a GEM em {GEM_BASE:#x} (se o sistema travar aqui, o relogio da Ethernet do RP1 esta desligado)");
        self.mid = r(MID);
        crate::println!("[rp1-eth] MID = {:#x}", self.mid);
        if self.mid == 0 || self.mid == 0xFFFF_FFFF || self.mid == 0xDEAD_DEAD {
            return self.fail(format!("a GEM nao responde (MID={:#x}): relogio/reset do RP1", self.mid));
        }

        // Para tudo e limpa o estado.
        w(NCR, 0);
        w(IDR, 0xFFFF_FFFF);
        w(NCR, NCR_CLRSTAT);
        let _ = r(ISR);
        w(TSR, 0xFFFF_FFFF);
        w(RSR, 0xFFFF_FFFF);
        w(HRB, 0);
        w(HRT, 0);

        let dcfg1 = r(DCFG1);
        let dcfg6 = r(DCFG6);
        let dbw = match (dcfg1 >> 25) & 7 {
            4 => 2, // 128 bits
            2 => 1, // 64 bits
            _ => 0, // 32 bits
        };
        if dcfg6 & (1 << 23) == 0 {
            return self.fail(format!("a GEM nao tem enderecos de 64 bits (DCFG6={dcfg6:#x})"));
        }
        // Divisor do MDC: o RP1 usa pclk de ~200 MHz -> /96 (campo 5). Mais lento é sempre seguro.
        let clk_div = 7u32; // /224
        w(NCFGR, (dbw << 21) | (clk_div << 18) | NCFGR_DRFCS);
        w(USRIO, r(USRIO) | 1); // RGMII
        w(SA1B, u32::from_le_bytes([self.mac[0], self.mac[1], self.mac[2], self.mac[3]]));
        w(SA1T, u16::from_le_bytes([self.mac[4], self.mac[5]]) as u32);
        // DMA: buffers de 1536 bytes, rajada de 16, memória de pacotes completa, endereços de 64 bits.
        w(DMACFG, (24 << 16) | (3 << 8) | DMACFG_TXPBMS | DMACFG_ADDR64 | 16);

        // Filas de descritores e buffers (memória sem cache do pool de DMA).
        let (usado, total, _) = dma::stats();
        self.rx_n = if total.saturating_sub(usado) >= 160 * 1024 { RX_BUFS_MAX } else { RX_BUFS_MIN };
        let rx_n = self.rx_n;
        self.rx_ring = dma::alloc(rx_n * DESC, 64);
        self.tx_ring = dma::alloc(TX_BUFS * DESC, 64);
        self.rx_bufs = dma::alloc(rx_n * BUF, 4096);
        self.tx_bufs = dma::alloc(TX_BUFS * BUF, 4096);
        for i in 0..rx_n {
            let b = bus(self.rx_bufs + i * BUF);
            let d = self.rx_ring + i * DESC;
            wr(d, (b as u32 & !3) | if i == rx_n - 1 { 2 } else { 0 }); // bit 1 = WRAP; bit 0 = USED (0: da GEM)
            wr(d + 4, 0);
            wr(d + 8, (b >> 32) as u32);
            wr(d + 12, 0);
        }
        for i in 0..TX_BUFS {
            let b = bus(self.tx_bufs + i * BUF);
            let d = self.tx_ring + i * DESC;
            wr(d, b as u32);
            wr(d + 4, (1 << 31) | if i == TX_BUFS - 1 { 1 << 30 } else { 0 }); // USED (do software) + WRAP
            wr(d + 8, (b >> 32) as u32);
            wr(d + 12, 0);
        }
        dsb();
        self.rx_idx = 0;
        self.tx_idx = 0;
        let (rb, tb) = (bus(self.rx_ring), bus(self.tx_ring));
        w(RBQPH, (rb >> 32) as u32);
        w(RBQP, rb as u32);
        w(TBQPH, (tb >> 32) as u32);
        w(TBQP, tb as u32);

        // MDIO + PHY. O kernel reseta o RP1 no boot, e a linha de reset do PHY (ETH_RST_N, GPIO 32 do RP1)
        // volta ao padrão: se o PHY não responder, solta o reset e procura de novo.
        w(NCR, NCR_MPE);
        let mut found = match self.scan_phy() {
            Ok(f) => f,
            Err(()) => return self.fail(String::from("MDIO nao ficou ocioso (relogio da GEM/MDC?)")),
        };
        if found.is_none() {
            crate::println!("[rp1-eth] nenhum PHY respondeu; soltando o reset do PHY (GPIO 32 do RP1)...");
            self.release_phy_reset();
            found = match self.scan_phy() {
                Ok(f) => f,
                Err(()) => return self.fail(String::from("MDIO nao ficou ocioso depois do reset do PHY")),
            };
        }
        let Some(phy) = found else {
            return self.fail(String::from("nenhum PHY respondeu no MDIO nem depois de soltar o reset (GPIO 32): veja eth.gpio32 e eth.mdio"));
        };
        self.phy = Some(phy);
        crate::println!("[rp1-eth] PHY {phy} id {:#x}", self.phy_id);

        // Autonegociação só gigabit full duplex (veja o comentário do módulo).
        let _ = self.mdio_write(phy, 0, 0x8000); // reset do PHY
        timer::delay_us(10_000);
        let _ = self.mdio_write(phy, 4, 0x0001); // ANAR: sem 10/100
        let _ = self.mdio_write(phy, 9, 0x0200); // GBCR: 1000BASE-T full duplex
        let _ = self.mdio_write(phy, 0, 0x1200); // autoneg ligada + reinicia
        self.since_us = timer::uptime_us();
        self.state = State::Linking;
        self.msg = String::from("aguardando o link (autonegociacao)");
    }

    /// Acompanha o link; quando sobe, configura a velocidade e liga o recebimento/envio.
    fn poll_link(&mut self) {
        if self.state != State::Linking {
            return;
        }
        let now = timer::uptime_us();
        if now.saturating_sub(self.last_poll_us) < 100_000 {
            return;
        }
        self.last_poll_us = now;
        let Some(phy) = self.phy else { return };
        let _ = self.mdio_read(phy, 1); // BMSR é "travado": a primeira leitura mostra o estado antigo
        self.bmsr = self.mdio_read(phy, 1).unwrap_or(0);
        self.gbsr = self.mdio_read(phy, 10).unwrap_or(0);
        let up = self.bmsr & (1 << 2) != 0 && self.bmsr & (1 << 5) != 0;
        if up {
            if self.gbsr & (1 << 11) == 0 {
                return self.fail(format!("link sem gigabit (GBSR={:#x}): o relogio do RGMII so esta tratado para 1000 Mb/s", self.gbsr));
            }
            let cfg = r(NCFGR) | NCFGR_GBE | NCFGR_FD;
            w(NCFGR, cfg);
            w(NCR, r(NCR) | NCR_RE | NCR_TE);
            self.state = State::Up;
            self.msg = String::from("link 1000 Mb/s full duplex");
            crate::println!("[rp1-eth] link 1000 full (BMSR={:#x} GBSR={:#x})", self.bmsr, self.gbsr);
        } else if now.saturating_sub(self.since_us) > 8_000_000 {
            self.msg = format!("sem link ha {} s (cabo? BMSR={:#x})", (now - self.since_us) / 1_000_000, self.bmsr);
            self.since_us = now - 6_000_000; // segue tentando, mas a mensagem atualiza
        }
    }
}

impl Nic for Rp1Gem {
    fn name(&self) -> &'static str {
        "gem-rp1"
    }

    fn mac(&self) -> [u8; 6] {
        self.mac
    }

    fn open(&mut self) {
        if self.state == State::Idle {
            self.begin();
        }
    }

    fn status(&self) -> String {
        let state = match self.state {
            State::Idle => "parada",
            State::Linking => "negociando",
            State::Up => "ligada",
            State::Failed => "FALHOU",
        };
        let mut s = format!("eth={state}: {}\n", self.msg);
        if self.state != State::Idle {
            s.push_str(&format!("eth.gem=MID {:#x} PHY {:?} id {:#x} BMSR {:#x} GBSR {:#x}\n", self.mid, self.phy, self.phy_id, self.bmsr, self.gbsr));
        }
        if !self.gpio_note.is_empty() {
            s.push_str(&format!("eth.gpio32={}
", self.gpio_note));
        }
        if !self.mdio_note.is_empty() {
            s.push_str(&format!("eth.mdio={}(ID lido do PHY)
", self.mdio_note));
        }
        if self.state == State::Up || self.state == State::Linking {
            s.push_str(&format!(
                "eth.trafego=rx {} tx {} (fila cheia {}) anel RX {} TSR {:#x} RSR {:#x} NSR {:#x}\n",
                self.rx_frames,
                self.tx_frames,
                self.tx_full,
                self.rx_n,
                r(TSR),
                r(RSR),
                r(NSR)
            ));
        }
        s
    }

    fn recv(&mut self, buf: &mut [u8]) -> Option<usize> {
        self.poll_link();
        if self.state != State::Up {
            return None;
        }
        let d = self.rx_ring + self.rx_idx * DESC;
        let w0 = rd(d);
        if w0 & 1 == 0 {
            return None; // ainda é da GEM
        }
        dsb();
        let ctrl = rd(d + 4);
        let len = (ctrl & 0x1FFF) as usize;
        let ok = ctrl & (1 << 14) != 0 && ctrl & (1 << 15) != 0; // SOF e EOF: quadro inteiro neste buffer
        let n = len.min(buf.len()).min(BUF);
        if ok && n > 0 {
            unsafe { core::ptr::copy_nonoverlapping((self.rx_bufs + self.rx_idx * BUF) as *const u8, buf.as_mut_ptr(), n) };
        }
        // Devolve o descritor à GEM (mantém o WRAP).
        wr(d + 4, 0);
        dsb();
        wr(d, w0 & !1);
        dsb();
        self.rx_idx = (self.rx_idx + 1) % self.rx_n;
        if ok && n > 0 {
            self.rx_frames += 1;
            Some(n)
        } else {
            None
        }
    }

    fn send(&mut self, frame: &[u8]) -> bool {
        self.poll_link();
        if self.state != State::Up || frame.len() > BUF {
            return false;
        }
        let d = self.tx_ring + self.tx_idx * DESC;
        let ctrl = rd(d + 4);
        if ctrl & (1 << 31) == 0 {
            self.tx_full += 1;
            return false; // a GEM ainda não terminou este descritor
        }
        unsafe { core::ptr::copy_nonoverlapping(frame.as_ptr(), (self.tx_bufs + self.tx_idx * BUF) as *mut u8, frame.len()) };
        let wrap = if self.tx_idx == TX_BUFS - 1 { 1 << 30 } else { 0 };
        dsb();
        wr(d + 4, frame.len() as u32 | (1 << 15) | wrap); // LAST, sem USED: agora é da GEM
        dsb();
        w(NCR, r(NCR) | NCR_TSTART);
        self.tx_idx = (self.tx_idx + 1) % TX_BUFS;
        self.tx_frames += 1;
        true
    }
}
