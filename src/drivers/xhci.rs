//! Driver xHCI (eXtensible Host Controller Interface): o padrão de controladora
//! USB 2/3. É o mesmo hardware lógico do QEMU (qemu-xhci) e do RP1 do Pi 500.
//! Referência: "xHCI Specification 1.2" (Intel), capítulos 4 e 6.
//!
//! Ideia central: a CPU e a controladora conversam por FILAS NA MEMÓRIA ("rings")
//! de TRBs (Transfer Request Blocks, 16 bytes cada):
//!   - Command Ring: a CPU pede coisas à controladora (habilitar slot, endereçar...).
//!   - Transfer Rings: um por endpoint de cada dispositivo (dados USB).
//!   - Event Ring: a controladora avisa a CPU (comando terminou, chegaram dados...).
//! Depois de colocar TRBs numa fila, a CPU "toca a campainha" (doorbell).
//! O bit de "ciclo" em cada TRB diz quem é o dono da posição (CPU ou controladora).
//!
//! Este driver faz polling (sem interrupções) e só entende teclados HID no
//! modo "boot protocol" (o formato simples de 8 bytes que até a BIOS entende).

use super::dma;
use crate::arch::timer;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};

// Tipos de TRB
const TRB_NORMAL: u32 = 1;
const TRB_SETUP: u32 = 2;
const TRB_DATA: u32 = 3;
const TRB_STATUS: u32 = 4;
const TRB_LINK: u32 = 6;
const TRB_ENABLE_SLOT: u32 = 9;
const TRB_ADDRESS_DEVICE: u32 = 11;
const TRB_CONFIGURE_EP: u32 = 12;
const TRB_EVALUATE_CTX: u32 = 13;
const TRB_NOOP_CMD: u32 = 23;
const EV_TRANSFER: u32 = 32;
const EV_CMD_COMPLETE: u32 = 33;

// Bits de controle dos TRBs
const TRB_IOC: u32 = 1 << 5; // gerar evento ao completar
const TRB_ISP: u32 = 1 << 2; // gerar evento se vier menos dados que o pedido
const TRB_IDT: u32 = 1 << 6; // dados "imediatos" (dentro do próprio TRB)
const TRB_DIR_IN: u32 = 1 << 16;

// Códigos de conclusão
const CC_SUCCESS: u32 = 1;
const CC_SHORT_PACKET: u32 = 13;

// Registradores operacionais
const USBCMD: usize = 0x00;
const USBSTS: usize = 0x04;
const CRCR: usize = 0x18;
const DCBAAP: usize = 0x30;
const CONFIG: usize = 0x38;
const PORTSC: usize = 0x400;
const STS_HCH: u32 = 1 << 0; // controladora parada
const STS_CNR: u32 = 1 << 11; // controladora ainda não pronta
const PORT_CCS: u32 = 1 << 0; // há dispositivo conectado
const PORT_PED: u32 = 1 << 1; // porta habilitada
const PORT_PR: u32 = 1 << 4; // reset da porta
const PORT_PP: u32 = 1 << 9; // energia da porta
const PORT_PRC: u32 = 1 << 21; // reset terminou
/// Bits que se limpam escrevendo 1 (e o PED, que desabilita a porta se escrito com 1).
const PORT_KEEP_MASK: u32 = !(0x00FE_0000 | PORT_PED);

#[derive(Clone, Copy, Default)]
#[repr(C, align(16))]
struct Trb {
    param: u64,
    status: u32,
    control: u32,
}

impl Trb {
    fn kind(&self) -> u32 {
        (self.control >> 10) & 0x3F
    }
    fn cc(&self) -> u32 {
        self.status >> 24
    }
    fn slot(&self) -> u32 {
        self.control >> 24
    }
}

fn r32(a: usize) -> u32 {
    unsafe { read_volatile(a as *const u32) }
}
fn w32(a: usize, v: u32) {
    unsafe { write_volatile(a as *mut u32, v) }
}
fn w64(a: usize, v: u64) {
    w32(a, v as u32);
    w32(a + 4, (v >> 32) as u32);
}

/// Toca a campainha. A barreira garante que os TRBs já estão na memória
/// antes de a controladora ir buscá-los.
fn ring_doorbell(db: usize, slot: u32, target: u32) {
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    unsafe { core::arch::asm!("dsb sy") };
    w32(db + 4 * slot as usize, target);
}

/// Fila de produtor (a CPU escreve): command ring e transfer rings.
struct Ring {
    base: usize,
    size: usize,
    enqueue: usize,
    cycle: u32,
}

impl Ring {
    /// `dma_off`: quanto somar a um endereço físico para a controladora enxergá-lo.
    fn new(size: usize, dma_off: u64) -> Self {
        let base = dma::alloc(size * 16, 64);
        // Último TRB: "link" de volta ao início, trocando o bit de ciclo (TC).
        let link = (base + (size - 1) * 16) as *mut Trb;
        unsafe {
            write_volatile(link, Trb { param: base as u64 + dma_off, status: 0, control: (TRB_LINK << 10) | (1 << 1) })
        };
        Self { base, size, enqueue: 0, cycle: 1 }
    }

    /// Coloca um TRB na fila. O bit de ciclo é escrito por último: só então a
    /// controladora considera o TRB válido.
    fn push(&mut self, trb: Trb) {
        let p = (self.base + self.enqueue * 16) as *mut Trb;
        unsafe {
            write_volatile(&raw mut (*p).param, trb.param);
            write_volatile(&raw mut (*p).status, trb.status);
            core::arch::asm!("dmb oshst");
            write_volatile(&raw mut (*p).control, (trb.control & !1) | self.cycle);
        }
        self.enqueue += 1;
        if self.enqueue == self.size - 1 {
            // Chegou no link: entrega-o à controladora e volta ao início.
            let link = (self.base + self.enqueue * 16) as *mut Trb;
            unsafe {
                let c = read_volatile(&raw const (*link).control);
                write_volatile(&raw mut (*link).control, (c & !1) | self.cycle);
            }
            self.enqueue = 0;
            self.cycle ^= 1;
        }
    }
}

/// Fila de consumidor (a controladora escreve, a CPU lê): event ring.
struct EventRing {
    base: usize,
    size: usize,
    dequeue: usize,
    cycle: u32,
}

impl EventRing {
    fn pop(&mut self) -> Option<Trb> {
        let p = (self.base + self.dequeue * 16) as *const Trb;
        let trb = unsafe { read_volatile(p) };
        if trb.control & 1 != self.cycle {
            return None; // ainda não chegou nada novo
        }
        self.dequeue += 1;
        if self.dequeue == self.size {
            self.dequeue = 0;
            self.cycle ^= 1;
        }
        Some(trb)
    }
    fn dequeue_addr(&self) -> u64 {
        (self.base + self.dequeue * 16) as u64
    }
}

/// Um teclado configurado e pronto para mandar relatórios.
pub struct Keyboard {
    slot: u32,
    dci: u32,
    ring: Ring,
    buf: usize,
    /// Endereço do `buf` visto pela controladora.
    buf_bus: u64,
    last: [u8; 8],
}

pub struct Xhci {
    op: usize,
    rt: usize,
    db: usize,
    max_ports: u32,
    ctx_size: usize,
    dcbaa: usize,
    /// Deslocamento entre o endereço físico (visto pela CPU) e o endereço que a
    /// controladora usa para acessar a RAM. QEMU: 0. Pi 500: o RP1 enxerga a
    /// RAM através da janela de entrada do PCIe (provavelmente em 0x10_0000_0000).
    dma_off: u64,
    cmd: Ring,
    evt: EventRing,
    pub keyboards: Vec<Keyboard>,
}

impl Xhci {
    /// Endereço físico -> endereço para a controladora.
    fn bus(&self, phys: usize) -> u64 {
        phys as u64 + self.dma_off
    }

    /// Reseta e liga a controladora cujos registradores estão em `base`.
    /// Testa o caminho de DMA com um comando No-Op; se não houver resposta,
    /// devolve erro (o chamador pode tentar outro `dma_off`).
    pub fn new(base: usize, dma_off: u64) -> Result<Self, String> {
        let caplen = r32(base) & 0xFF;
        let hcs1 = r32(base + 0x04);
        let hcs2 = r32(base + 0x08);
        let hcc1 = r32(base + 0x10);
        let op = base + caplen as usize;
        let db = base + (r32(base + 0x14) & !3) as usize;
        let rt = base + (r32(base + 0x18) & !0x1F) as usize;
        let max_slots = hcs1 & 0xFF;
        let max_ports = hcs1 >> 24;
        let ctx_size = if hcc1 & (1 << 2) != 0 { 64 } else { 32 };

        let wait = |what: &'static str, cond: &dyn Fn() -> bool| -> Result<(), String> {
            let deadline = timer::uptime_us() + 500_000;
            while !cond() {
                if timer::uptime_us() > deadline {
                    return Err(String::from(what));
                }
            }
            Ok(())
        };
        // Sanidade antes de usar qualquer valor lido: um bloco desligado devolve
        // lixo (no RP1, 0xDEADDEAD), e um CAPLENGTH absurdo leva a acessos
        // desalinhados (exceção). Lição do primeiro teste no Pi 500.
        let version = r32(base) >> 16;
        if hcs1 == 0xDEAD_DEAD || r32(base) == 0xDEAD_DEAD {
            return Err(String::from("le 0xDEADDEAD: bloco USB desligado/sem clock/em reset"));
        }
        if caplen < 0x10 || caplen & 3 != 0 || !(0x0090..=0x0130).contains(&version) {
            return Err(format!("registradores invalidos (CAPLENGTH {caplen:#x}, versao {version:#x})"));
        }
        wait("controladora nao ficou pronta", &|| r32(op + USBSTS) & STS_CNR == 0)?;
        w32(op + USBCMD, r32(op + USBCMD) & !1); // para
        wait("controladora nao parou", &|| r32(op + USBSTS) & STS_HCH != 0)?;
        w32(op + USBCMD, 1 << 1); // reset
        wait("reset nao terminou", &|| r32(op + USBCMD) & 2 == 0 && r32(op + USBSTS) & STS_CNR == 0)?;

        let slots = max_slots.min(16);
        w32(op + CONFIG, slots);

        // DCBAA: tabela com o "contexto" (estado) de cada dispositivo, por slot.
        let dcbaa = dma::alloc((slots as usize + 1) * 8, 64);
        // Memória de rascunho que algumas controladoras pedem.
        let scratch = (((hcs2 >> 21) & 0x1F) << 5 | ((hcs2 >> 27) & 0x1F)) as usize;
        if scratch > 0 {
            let arr = dma::alloc(scratch * 8, 64);
            for i in 0..scratch {
                unsafe { write_volatile((arr + i * 8) as *mut u64, dma::alloc(4096, 4096) as u64 + dma_off) };
            }
            unsafe { write_volatile(dcbaa as *mut u64, arr as u64 + dma_off) };
        }
        w64(op + DCBAAP, dcbaa as u64 + dma_off);

        let cmd = Ring::new(64, dma_off);
        w64(op + CRCR, cmd.base as u64 + dma_off | 1);

        // Event ring: um segmento, descrito numa tabela (ERST) de 1 entrada.
        let evt = EventRing { base: dma::alloc(64 * 16, 64), size: 64, dequeue: 0, cycle: 1 };
        let erst = dma::alloc(16, 64);
        unsafe {
            write_volatile(erst as *mut u64, evt.base as u64 + dma_off);
            write_volatile((erst + 8) as *mut u32, evt.size as u32);
        }
        let ir0 = rt + 0x20; // interrupter 0
        w32(ir0 + 0x08, 1); // ERSTSZ
        w64(ir0 + 0x18, evt.base as u64 + dma_off); // ERDP
        w64(ir0 + 0x10, erst as u64 + dma_off); // ERSTBA

        w32(op + USBCMD, 1); // RUN
        wait("controladora nao ligou", &|| r32(op + USBSTS) & STS_HCH == 0)?;

        let mut x = Xhci { op, rt, db, max_ports, ctx_size, dcbaa, dma_off, cmd, evt, keyboards: Vec::new() };

        // Teste do caminho de DMA: a controladora precisa LER o comando da nossa
        // memória e ESCREVER a resposta no event ring.
        x.command(Trb { control: TRB_NOOP_CMD << 10, ..Default::default() })
            .map_err(|e| format!("sem resposta ao No-Op com DMA +{dma_off:#x} ({e})"))?;

        // Liga a energia das portas que estiverem desligadas e dá tempo para os
        // dispositivos se apresentarem (no hardware real isso leva centenas de ms).
        for port in 0..max_ports as usize {
            let reg = op + PORTSC + 0x10 * port;
            let sc = r32(reg);
            if sc & PORT_PP == 0 {
                w32(reg, (sc & PORT_KEEP_MASK) | PORT_PP);
            }
        }
        timer::delay_us(500_000);

        super::usb::log(format!(
            "xHCI em {base:#x}: {max_ports} portas, {max_slots} slots, contexto {ctx_size} B, DMA +{dma_off:#x} ok"
        ));
        Ok(x)
    }

    fn doorbell(&self, slot: u32, target: u32) {
        ring_doorbell(self.db, slot, target);
    }

    fn advance_erdp(&self) {
        w64(self.rt + 0x20 + 0x18, (self.evt.dequeue_addr() + self.dma_off) | (1 << 3));
    }

    /// Espera um evento de um tipo (e slot, se != 0). Eventos de outros tipos
    /// (ex.: "porta mudou") são ignorados.
    fn wait_event(&mut self, kind: u32, slot: u32) -> Result<Trb, String> {
        let deadline = timer::uptime_us() + 1_000_000;
        loop {
            if let Some(ev) = self.evt.pop() {
                self.advance_erdp();
                if ev.kind() == kind && (slot == 0 || ev.slot() == slot) {
                    return match ev.cc() {
                        CC_SUCCESS | CC_SHORT_PACKET => Ok(ev),
                        cc => Err(format!("codigo de erro {cc}")),
                    };
                }
            } else if timer::uptime_us() > deadline {
                return Err(String::from("tempo esgotado"));
            }
        }
    }

    fn command(&mut self, trb: Trb) -> Result<Trb, String> {
        self.cmd.push(trb);
        self.doorbell(0, 0);
        self.wait_event(EV_CMD_COMPLETE, 0)
    }

    /// Transferência de controle no endpoint 0 (pedidos padrão do USB).
    fn control(
        &mut self,
        slot: u32,
        ep0: &mut Ring,
        req_type: u8,
        req: u8,
        value: u16,
        index: u16,
        buf: usize,
        len: u16,
    ) -> Result<(), String> {
        let dir_in = req_type & 0x80 != 0;
        let trt = if len == 0 { 0 } else if dir_in { 3 } else { 2 };
        let setup = req_type as u64 | (req as u64) << 8 | (value as u64) << 16 | (index as u64) << 32 | (len as u64) << 48;
        ep0.push(Trb { param: setup, status: 8, control: (TRB_SETUP << 10) | TRB_IDT | (trt << 16) });
        if len > 0 {
            ep0.push(Trb {
                param: self.bus(buf),
                status: len as u32,
                control: (TRB_DATA << 10) | if dir_in { TRB_DIR_IN } else { 0 },
            });
        }
        let status_in = len == 0 || !dir_in;
        ep0.push(Trb { param: 0, status: 0, control: (TRB_STATUS << 10) | TRB_IOC | if status_in { TRB_DIR_IN } else { 0 } });
        self.doorbell(slot, 1);
        self.wait_event(EV_TRANSFER, slot).map(|_| ())
    }

    /// Procura dispositivos em todas as portas e configura os teclados.
    pub fn probe_ports(&mut self) {
        for port in 1..=self.max_ports {
            let reg = self.op + PORTSC + 0x10 * (port as usize - 1);
            let sc = r32(reg);
            if sc & PORT_CCS == 0 {
                continue;
            }
            if sc & PORT_PED == 0 {
                // Portas USB 2 precisam de reset para habilitar (as USB 3 já vêm prontas).
                w32(reg, (sc & PORT_KEEP_MASK) | PORT_PR);
                let deadline = timer::uptime_us() + 200_000;
                while r32(reg) & PORT_PRC == 0 && timer::uptime_us() < deadline {}
                w32(reg, (r32(reg) & PORT_KEEP_MASK) | PORT_PRC);
                timer::delay_us(10_000);
            }
            let sc = r32(reg);
            if sc & PORT_PED == 0 {
                super::usb::log(format!("porta {port}: dispositivo nao habilitou"));
                continue;
            }
            let speed = (sc >> 10) & 0xF;
            if let Err(e) = self.setup_device(port, speed) {
                super::usb::log(format!("porta {port}: {e}"));
            }
        }
    }

    fn setup_device(&mut self, port: u32, speed: u32) -> Result<(), String> {
        let cs = self.ctx_size;
        let speed_name = match speed {
            1 => "full-speed",
            2 => "low-speed",
            3 => "high-speed",
            4 => "SuperSpeed",
            _ => "?",
        };

        // 1) Pede um "slot" (identificador do dispositivo na controladora).
        let ev = self.command(Trb { control: TRB_ENABLE_SLOT << 10, ..Default::default() })?;
        let slot = ev.slot();

        // 2) Contextos: o de saída (a controladora mantém) e o de entrada (nós preenchemos).
        let out_ctx = dma::alloc(cs * 32, 64);
        unsafe { write_volatile((self.dcbaa + slot as usize * 8) as *mut u64, self.bus(out_ctx)) };
        let in_ctx = dma::alloc(cs * 33, 64);
        let mut ep0 = Ring::new(32, self.dma_off);
        let ep0_bus = self.bus(ep0.base);
        let mut mps0: u32 = match speed {
            3 => 64,
            4 => 512,
            _ => 8,
        };
        let w = |off: usize, v: u32| unsafe { write_volatile((in_ctx + off) as *mut u32, v) };
        w(4, 0b11); // adicionar: slot (A0) e endpoint 0 (A1)
        w(cs, (1 << 27) | (speed << 20)); // slot: 1 contexto de endpoint, velocidade
        w(cs + 4, port << 16); // porta do root hub
        w(2 * cs + 4, (3 << 1) | (4 << 3) | (mps0 << 16)); // EP0: 3 tentativas, tipo controle
        w(2 * cs + 8, ep0_bus as u32 | 1);
        w(2 * cs + 12, (ep0_bus >> 32) as u32);
        w(2 * cs + 16, 8);

        // 3) Address Device: a controladora dá um endereço USB ao dispositivo.
        let in_bus = self.bus(in_ctx);
        self.command(Trb { param: in_bus, status: 0, control: (TRB_ADDRESS_DEVICE << 10) | (slot << 24) })?;

        // 4) Descritor do dispositivo (quem é você?).
        let buf = dma::alloc(256, 64);
        let b = |i: usize| unsafe { read_volatile((buf + i) as *const u8) };
        if speed == 1 {
            // Full-speed: o pacote do EP0 pode ser 8, 16, 32 ou 64 bytes. Lê só os
            // 8 primeiros bytes do descritor (que trazem o tamanho certo) e, se
            // for diferente, avisa a controladora com Evaluate Context.
            self.control(slot, &mut ep0, 0x80, 6, 0x0100, 0, buf, 8)?;
            let real = b(7) as u32;
            if real != mps0 && matches!(real, 8 | 16 | 32 | 64) {
                mps0 = real;
                w(0, 0);
                w(4, 0b10); // só o EP0
                w(2 * cs + 4, (3 << 1) | (4 << 3) | (mps0 << 16));
                self.command(Trb { param: in_bus, status: 0, control: (TRB_EVALUATE_CTX << 10) | (slot << 24) })?;
            }
        }
        self.control(slot, &mut ep0, 0x80, 6, 0x0100, 0, buf, 18)?;
        let vid = b(8) as u16 | (b(9) as u16) << 8;
        let pid = b(10) as u16 | (b(11) as u16) << 8;

        // 5) Descritor de configuração: interfaces e endpoints.
        self.control(slot, &mut ep0, 0x80, 6, 0x0200, 0, buf, 9)?;
        let total = (b(2) as u16 | (b(3) as u16) << 8).min(255);
        self.control(slot, &mut ep0, 0x80, 6, 0x0200, 0, buf, total)?;
        let mut config_value = 1;
        let mut iface = None; // (número, é teclado boot?)
        let mut kbd_ep = None; // (endereço, tamanho máximo, intervalo, número da interface)
        let mut classes = String::new();
        let mut i = 0usize;
        while i + 1 < total as usize {
            let (len, kind) = (b(i) as usize, b(i + 1));
            if len == 0 {
                break;
            }
            match kind {
                2 => config_value = b(i + 5),
                4 => {
                    let (num, class, sub, proto) = (b(i + 2), b(i + 5), b(i + 6), b(i + 7));
                    classes.push_str(&format!(" {class:02x}/{sub:02x}/{proto:02x}"));
                    iface = Some((num, class == 3 && sub == 1 && proto == 1));
                }
                5 => {
                    let addr = b(i + 2);
                    let attr = b(i + 3);
                    if let Some((num, true)) = iface {
                        if addr & 0x80 != 0 && attr & 3 == 3 && kbd_ep.is_none() {
                            let mps = (b(i + 4) as u32 | (b(i + 5) as u32) << 8) & 0x7FF;
                            kbd_ep = Some((addr, mps, b(i + 6), num));
                        }
                    }
                }
                _ => {}
            }
            i += len;
        }
        let Some((ep_addr, mps, interval, iface_num)) = kbd_ep else {
            super::usb::log(format!(
                "porta {port}: {vid:04x}:{pid:04x} {speed_name}, classes{classes} (sem driver ainda)"
            ));
            return Ok(());
        };

        // 6) Ativa a configuração e põe o teclado no "boot protocol" (8 bytes simples).
        self.control(slot, &mut ep0, 0x00, 9, config_value as u16, 0, 0, 0)?; // SET_CONFIGURATION
        self.control(slot, &mut ep0, 0x21, 0x0B, 0, iface_num as u16, 0, 0)?; // SET_PROTOCOL(boot)
        let _ = self.control(slot, &mut ep0, 0x21, 0x0A, 0, iface_num as u16, 0, 0); // SET_IDLE(0)

        // 7) Configure Endpoint: cria a fila do endpoint de interrupção (as teclas).
        let dci = (ep_addr as u32 & 0xF) * 2 + 1; // índice do endpoint IN no contexto
        unsafe { core::ptr::write_bytes(in_ctx as *mut u8, 0, cs * 33) };
        let ring = Ring::new(32, self.dma_off);
        let ring_bus = self.bus(ring.base);
        // Intervalo em unidades de 125 µs * 2^n.
        let ivl = if speed >= 3 {
            (interval as u32).saturating_sub(1).min(15)
        } else {
            (interval.max(1) as u32 * 8).ilog2().clamp(3, 10)
        };
        let ep = (dci as usize + 1) * cs;
        w(4, 1 | (1 << dci));
        w(cs, (dci << 27) | (speed << 20));
        w(cs + 4, port << 16);
        w(ep, ivl << 16);
        w(ep + 4, (3 << 1) | (7 << 3) | (mps << 16)); // tipo 7 = interrupção IN
        w(ep + 8, ring_bus as u32 | 1);
        w(ep + 12, (ring_bus >> 32) as u32);
        w(ep + 16, mps | (mps << 16));
        self.command(Trb { param: in_bus, status: 0, control: (TRB_CONFIGURE_EP << 10) | (slot << 24) })?;

        let mut kb = Keyboard { slot, dci, ring, buf: dma::alloc(8, 64), last: [0; 8], buf_bus: 0 };
        kb.buf_bus = self.bus(kb.buf);
        kb.ring.push(Trb { param: kb.buf_bus, status: 8, control: (TRB_NORMAL << 10) | TRB_IOC | TRB_ISP });
        self.doorbell(slot, dci);
        super::usb::log(format!(
            "porta {port}: teclado USB {vid:04x}:{pid:04x} ({speed_name}, EP0 {mps0} B), slot {slot}"
        ));
        self.keyboards.push(kb);
        Ok(())
    }

    /// Processa eventos pendentes; cada tecla nova vira um caractere em `out`.
    pub fn poll(&mut self, out: &mut dyn FnMut(u8)) {
        while let Some(ev) = self.evt.pop() {
            self.advance_erdp();
            if ev.kind() != EV_TRANSFER {
                continue;
            }
            let dci = (ev.control >> 16) & 0x1F;
            let Some(idx) = self.keyboards.iter().position(|k| k.slot == ev.slot() && k.dci == dci) else {
                continue;
            };
            let db = self.db;
            let kb = &mut self.keyboards[idx];
            let mut report = [0u8; 8];
            for (i, r) in report.iter_mut().enumerate() {
                *r = unsafe { read_volatile((kb.buf + i) as *const u8) };
            }
            if matches!(ev.cc(), CC_SUCCESS | CC_SHORT_PACKET) {
                decode_report(&report, &kb.last, out);
                kb.last = report;
            }
            // Devolve o buffer à fila para o próximo relatório.
            kb.ring.push(Trb { param: kb.buf_bus, status: 8, control: (TRB_NORMAL << 10) | TRB_IOC | TRB_ISP });
            ring_doorbell(db, kb.slot, kb.dci);
        }
    }
}

/// Relatório "boot" de teclado: [modificadores, reservado, tecla1..tecla6].
/// Cada tecla é um "usage code" HID. Uma tecla é NOVA se não estava no relatório anterior.
fn decode_report(now: &[u8; 8], before: &[u8; 8], out: &mut dyn FnMut(u8)) {
    let shift = now[0] & 0x22 != 0; // shift esquerdo (bit 1) ou direito (bit 5)
    let ctrl = now[0] & 0x11 != 0; // ctrl esquerdo (bit 0) ou direito (bit 4)
    for &usage in &now[2..8] {
        if usage == 0 || before[2..8].contains(&usage) {
            continue;
        }
        let c = match usage {
            // Setas viram códigos acima de 0x7F (não existem em ASCII).
            0x52 => Some(KEY_UP),
            0x51 => Some(KEY_DOWN),
            0x50 => Some(KEY_LEFT),
            0x4F => Some(KEY_RIGHT),
            // Ctrl+letra = código de controle (Ctrl+C = 3, Ctrl+L = 12...).
            0x04..=0x1D if ctrl => Some(usage - 0x04 + 1),
            _ => hid_to_ascii(usage, shift),
        };
        if let Some(c) = c {
            out(c);
        }
    }
}

pub const KEY_UP: u8 = 0x80;
pub const KEY_DOWN: u8 = 0x81;
pub const KEY_LEFT: u8 = 0x82;
pub const KEY_RIGHT: u8 = 0x83;

/// Tabela de layout americano (US). O ABNT2 (ç, acentos) fica para depois.
fn hid_to_ascii(usage: u8, shift: bool) -> Option<u8> {
    const NORMAL: &[u8; 57] = b"\0\0\0\0abcdefghijklmnopqrstuvwxyz1234567890\n\x1b\x08\t -=[]\\#;'`,./";
    const SHIFTED: &[u8; 57] = b"\0\0\0\0ABCDEFGHIJKLMNOPQRSTUVWXYZ!@#$%^&*()\n\x1b\x08\t _+{}|~:\"~<>?";
    let table = if shift { SHIFTED } else { NORMAL };
    let c = *table.get(usage as usize)?;
    (c != 0).then_some(c)
}
