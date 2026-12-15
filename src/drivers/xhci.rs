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
//! Enumeração: cada dispositivo encontrado (direto numa porta ou atrás de um
//! hub) ganha um slot, é endereçado, tem seus descritores lidos e recebe um
//! "driver de classe" conforme as interfaces que anuncia:
//!   hub (classe 9), teclado HID boot (3/1/1), MIDI (classe 1, subclasse 3).
//! Tudo por polling (sem interrupções). Dispositivos precisam estar ligados
//! no boot (ainda não há "hotplug").

use super::{deck_d6, dma, usb_audio, usb_hid, usb_midi};
use crate::arch::timer;
use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};

// Tipos de TRB
const TRB_NORMAL: u32 = 1;
const TRB_ISOCH: u32 = 5;
const TRB_SIA: u32 = 1 << 31; // isocrono: comecar assim que possivel (e encadear no TD anterior)
const TRB_SETUP: u32 = 2;
const TRB_DATA: u32 = 3;
const TRB_STATUS: u32 = 4;
const TRB_LINK: u32 = 6;
const TRB_ENABLE_SLOT: u32 = 9;
const TRB_ADDRESS_DEVICE: u32 = 11;
const TRB_CONFIGURE_EP: u32 = 12;
const TRB_EVALUATE_CTX: u32 = 13;
const TRB_DISABLE_SLOT: u32 = 10;
const TRB_NOOP_CMD: u32 = 23;
const TRB_STOP_ENDPOINT: u32 = 15;
const TRB_SET_TR_DEQUEUE: u32 = 16;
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
const PORT_OCA: u32 = 1 << 3; // sobrecorrente ativa (a chave de energia da porta cortou)
const PORT_PP: u32 = 1 << 9; // energia da porta
const PORT_PRC: u32 = 1 << 21; // reset terminou
/// Bits que se limpam escrevendo 1 (e o PED, que desabilita a porta se escrito com 1).
const PORT_KEEP_MASK: u32 = !(0x00FE_0000 | PORT_PED);
/// Bits de "mudou": conexão (CSC), habilitação (PEC), reset (PRC). Escrever 1 limpa.
const PORT_CHANGE_BITS: u32 = (1 << 17) | (1 << 18) | PORT_PRC;

// Velocidades (como aparecem no PORTSC e no contexto do slot)
const SPEED_FULL: u32 = 1;
const SPEED_LOW: u32 = 2;
const SPEED_HIGH: u32 = 3;
const SPEED_SUPER: u32 = 4;

// Tipos de endpoint no contexto
const EP_INTERRUPT_OUT: u32 = 3;
const EP_ISOCH_OUT: u32 = 1;
const EP_ISOCH_IN: u32 = 5;
const EP_BULK_IN: u32 = 6;
const EP_INTERRUPT_IN: u32 = 7;

/// Profundidade máxima de hubs em cascata (o USB permite 5).
const MAX_HUB_DEPTH: u32 = 5;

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

fn speed_name(speed: u32) -> &'static str {
    match speed {
        SPEED_FULL => "full-speed",
        SPEED_LOW => "low-speed",
        SPEED_HIGH => "high-speed",
        SPEED_SUPER => "SuperSpeed",
        _ => "?",
    }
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

    /// Zera a fila e volta ao inicio (so com o endpoint PARADO no xHC): todos os TRBs viram "invalidos" e o ciclo recomeca em 1.
    fn reset(&mut self, dma_off: u64) {
        unsafe { core::ptr::write_bytes(self.base as *mut u8, 0, self.size * 16) };
        let link = (self.base + (self.size - 1) * 16) as *mut Trb;
        unsafe { write_volatile(link, Trb { param: self.base as u64 + dma_off, status: 0, control: (TRB_LINK << 10) | (1 << 1) }) };
        self.enqueue = 0;
        self.cycle = 1;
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

/// O que um dispositivo é, para o kernel.
enum Class {
    Keyboard { last: [u8; 8] },
    Midi { index: u8 },
    /// FIFINE AmpliGame D6 (veja deck_d6.rs): recebe teclas, aceita imagens.
    Deck,
}

/// Como escrever num dispositivo (ex.: o D6): pelo endpoint interrupt OUT do HID
/// ou, se ele não tiver, por SET_REPORT no endpoint 0 (o que o hidapi faz).
struct DeckTx {
    /// Índice (DCI) do endpoint OUT; 0 = usar SET_REPORT no controle.
    dci: u32,
    ring: Option<Ring>,
    ep0: Option<Ring>,
    iface: u8,
    buf: usize,
    buf_bus: u64,
}

/// Uma interface HID do aparelho, vista no descritor de configuração.
struct HidIface {
    num: u8,
    report_len: u16,
    /// (endereço, tamanho máximo, intervalo) dos endpoints interrupt.
    in_ep: Option<(u8, u32, u8)>,
    out_ep: Option<(u8, u32, u8)>,
}

/// Endpoint que o kernel lê continuamente (teclas, eventos MIDI...).
struct InputEndpoint {
    dci: u32,
    ring: Ring,
    buf: usize,
    buf_bus: u64,
    len: u32,
}

/// Onde o dispositivo está na árvore USB.
#[derive(Clone, Copy)]
struct Location {
    root_port: u32,
    /// "Route string": a porta usada em cada hub do caminho, 4 bits por nível.
    route: u32,
    /// Quantos hubs há entre a porta raiz e o dispositivo.
    depth: u32,
    speed: u32,
    /// Transaction Translator: (slot do hub USB 2.0, porta nele), exigido
    /// pelo xHCI para dispositivos full/low-speed atrás de hub high-speed.
    tt: Option<(u32, u32)>,
}

const AUDIO_OUT_RING: usize = 512; // TRBs do anel de saida (511 pacotes de 125 us = 64 ms)
const AUDIO_FB_RING: usize = 128;
const FB_SLOT: usize = 16; // bytes reservados para cada leitura de feedback
const AUDIO_LEAD_MAX: u64 = 464; // pacotes adiantados (58 ms): o modo normal; `usb_audio::lead_packets` manda
/// O audio usa o interrupter 1 (anel de eventos proprio): a thread de audio le so esse anel, sem
/// disputar a trava nem os eventos do teclado/D6/MIDI do anel 0.
const AUDIO_IR: u32 = 1;
/// Modo tardio: pacotes sempre em fila (silencio) para o controlador nunca ficar sem trabalho.
const LATE_DEPTH: u64 = 32;
const AUDIO_EVT_RING: usize = 1024;

/// A saida/entrada de audio em andamento (um aparelho por vez), fora da trava dos controladores: so a
/// thread de audio e o setup/remocao mexem nela.
static AUDIO: SpinLock<Option<AudioStream>> = SpinLock::new(None);

/// Uma volta de servico do audio (anel de eventos 1 + alimentar a saida). `true` se houve evento.
/// Pedido da poll_thread para a thread de audio PARAR de pegar a trava `AUDIO` durante um reinicio: a trava e um spinlock sem fila
/// e a thread de audio (laco ocupado no nucleo 3) a toma de novo logo depois de soltar, entao a poll_thread (com interrupcoes
/// mascaradas no nucleo 0) podia ficar ~180 s sem conseguir (docs/AUDIO.md §26.1).
static AUDIO_HOLD: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub fn audio_hold(on: bool) {
    AUDIO_HOLD.store(on, core::sync::atomic::Ordering::SeqCst);
}

pub fn audio_service() -> bool {
    if AUDIO_HOLD.load(core::sync::atomic::Ordering::SeqCst) {
        usb_audio::HOLD_VOLTAS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        return false;
    }
    AUDIO.lock(|a| a.as_mut().is_some_and(|s| s.service()))
}

fn audio_detach(db: usize, slot: u32) {
    let gone = AUDIO.lock(|a| {
        if a.as_ref().is_some_and(|s| s.db == db && s.slot == slot) {
            *a = None;
            true
        } else {
            false
        }
    });
    if gone {
        usb_audio::ACTIVE.store(0, core::sync::atomic::Ordering::Relaxed);
        usb_audio::CAP_ACTIVE.store(0, core::sync::atomic::Ordering::Relaxed);
    }
}
const OUT_IOC_EVERY: u64 = 32; // evento a cada N pacotes de saida
const FB_IOC_EVERY: u64 = 8; // evento a cada N leituras de feedback
const AUDIO_CAP_RING: usize = 256; // anel da captura (255 pacotes = 32 ms)
const CAP_FILL: u64 = 240; // pacotes pre-enfileirados na captura
const CAP_IOC_EVERY: u64 = 1; // evento em TODO pacote da captura: o rig precisa de todas as amostras (sem buracos)

/// Entrada de audio isocrona (aparelho -> host): anel de pacotes IN lidos continuamente.
struct CapStream {
    dci: u32,
    ring: Ring,
    bus: u64,
    buf: usize,
    buf_bus: u64,
    slot_len: usize,
    mps: usize,
    channels: usize,
    pushed: u64,
}

impl CapStream {
    fn queue(&mut self) {
        let idx = (self.pushed % (AUDIO_CAP_RING as u64 - 1)) as usize;
        if super::transport_exp::on() {
            // R1b (docs/transport): padrao no buffer ANTES de entrega-lo ao xHC (ainda e nosso)
            super::transport_exp::arm(self.buf + idx * self.slot_len, super::transport_exp::mid_off(self.channels), idx);
        }
        self.ring.push(Trb {
            param: self.buf_bus + (idx * self.slot_len) as u64,
            status: self.mps as u32 | (AUDIO_IR << 22),
            control: (TRB_ISOCH << 10) | TRB_SIA | if self.pushed % CAP_IOC_EVERY == CAP_IOC_EVERY - 1 { TRB_IOC } else { 0 },
        });
        self.pushed += 1;
    }
}

/// Saida de audio isocrona: um pacote (TD) por microquadro (125 us), o numero de amostras de
/// cada um segue o feedback do aparelho (o clock dele e quem manda).
struct AudioStream {
    slot: u32,
    db: usize,
    out_dci: u32,
    out_ring: Ring,
    out_bus: u64,
    out_buf: usize,
    out_buf_bus: u64,
    slot_len: usize,
    mps: usize,
    channels: usize,
    pushed: u64,
    done: u64,
    fb_dci: u32,
    fb_ring: Ring,
    fb_bus: u64,
    fb_buf: usize,
    fb_buf_bus: u64,
    fb_pushed: u64,
    /// Amostras por microquadro em 16.16.
    fb: u32,
    nominal: u32,
    acc: u32,
    last_feed_us: u64,
    /// Os fluxos so comecam na primeira volta da thread USB (antes ela nao esta la para alimentar).
    started: bool,
    cap: Option<CapStream>,
    /// Anel de eventos do interrupter de audio e o endereco dos registradores dele.
    ev: EventRing,
    ir: usize,
    dma_off: u64,
    /// Pacotes adiantados na saida (vem de `usb_audio::lead_packets`).
    lead_max: u64,
    /// Quadros de cada pacote enfileirado (para o modo tardio preencher por cima).
    slot_n: [u8; AUDIO_OUT_RING],
    /// Modo tardio: pacote e posicao (em quadros) onde o proximo audio entra.
    cur_slot: u64,
    cur_off: usize,
    cur_active: bool,
    /// Para o REINICIO LEVE (`restart_audio_light`): copia do anel do endpoint 0, buffer de controle, clock, taxa e (interface, alt).
    ep0: Option<Ring>,
    cbuf: usize,
    clock_idx: u16,
    rate: u32,
    p_alt: (u8, u8),
    c_alt: Option<(u8, u8)>,
    /// Contexto de SAIDA do dispositivo (o xHC mantem) e o tamanho do contexto: para ler o estado dos endpoints (diagnostico).
    devctx: usize,
    cs: usize,
    snap_n: u32,
}

impl AudioStream {
    /// Uma volta: processa os eventos do anel de audio e mantem a saida alimentada.
    fn service(&mut self) -> bool {
        if usb_audio::CURSOR_RESET.swap(0, core::sync::atomic::Ordering::Relaxed) != 0 {
            // sincronia 2->3: a thread acabou de aplicar o pedido; o cursor do `fill_late` recomeca na guarda
            self.cur_slot = 0;
            self.cur_off = 0;
            self.cur_active = false;
        }
        self.lead_max = usb_audio::lead_packets() as u64;
        let mut did = false;
        if super::transport_exp::on() {
            self.sent_poll();
        }
        while let Some(ev) = self.ev.pop() {
            did = true;
            self.on_event(&ev);
        }
        if did {
            w64(self.ir + 0x18, (self.ev.dequeue_addr() + self.dma_off) | (1 << 3));
        }
        self.feed();
        self.snap_n = self.snap_n.wrapping_add(1);
        if self.snap_n & 1023 == 0 {
            self.publish();
        }
        did
    }

    /// R1b (docs/transport): le o 1o word e o word medio do proximo pacote de captura esperado (so leitura).
    fn sent_poll(&self) {
        use super::transport_exp as te;
        let (Some(c), Some(idx)) = (self.cap.as_ref(), te::next_idx()) else {
            // primeira volta depois de ligar: so acompanha o MFINDEX
            te::poll(timer::counter(), usb_audio::mfindex(), 0, te::SENT, te::SENT);
            return;
        };
        let now = timer::counter();
        let mf = usb_audio::mfindex();
        let base = c.buf + idx * c.slot_len;
        let w0 = unsafe { read_volatile(base as *const u32) };
        let wm = unsafe { read_volatile((base + te::mid_off(c.channels)) as *const u32) };
        te::poll(now, mf, idx, w0, wm);
    }

    /// Estado de um endpoint no contexto de saida do xHC (bits 2:0 do 1o dword do contexto do endpoint; 0xF = sem endpoint).
    fn ep_state(&self, dci: u32) -> u32 {
        if dci == 0 || self.devctx == 0 {
            return 0xF;
        }
        unsafe { read_volatile((self.devctx + dci as usize * self.cs) as *const u32) & 7 }
    }

    /// Publica o estado atual (endpoints, aneis, contadores) em `usb_audio::DIAG` (`ag_*`).
    fn publish(&self) {
        let cap_dci = self.cap.as_ref().map_or(0, |c| c.dci);
        usb_audio::dg_set(usb_audio::DG_AG_EP, self.ep_state(self.out_dci));
        usb_audio::dg_set(usb_audio::DG_AG_EP + 1, self.ep_state(self.fb_dci));
        usb_audio::dg_set(usb_audio::DG_AG_EP + 2, self.ep_state(cap_dci));
        usb_audio::dg_set(usb_audio::DG_AG_EV_POS, self.ev.dequeue as u32);
        usb_audio::dg_set(usb_audio::DG_AG_EV_CYC, self.ev.cycle);
        usb_audio::dg_set(usb_audio::DG_AG_PUSHED, self.pushed as u32);
        usb_audio::dg_set(usb_audio::DG_AG_DONE, self.done as u32);
        if self.devctx != 0 {
            usb_audio::dg_set(usb_audio::DG_AG_SLOT, unsafe { read_volatile((self.devctx + 12) as *const u32) } >> 27);
        }
    }

    fn start(&mut self) {
        for a in usb_audio::START_INFO.iter() {
            a.store(0, core::sync::atomic::Ordering::Relaxed);
        }
        usb_audio::ST_TF.store(0, core::sync::atomic::Ordering::Relaxed);
        {
            // estado do xHC e dos aneis no instante do inicio (antes das campainhas)
            let cap_dci = self.cap.as_ref().map_or(0, |c| c.dci);
            usb_audio::dg_set(usb_audio::DG_INI_EP, self.ep_state(self.out_dci));
            usb_audio::dg_set(usb_audio::DG_INI_EP + 1, self.ep_state(self.fb_dci));
            usb_audio::dg_set(usb_audio::DG_INI_EP + 2, self.ep_state(cap_dci));
            usb_audio::dg_set(usb_audio::DG_INI_EV_POS, self.ev.dequeue as u32);
            usb_audio::dg_set(usb_audio::DG_INI_EV_CYC, self.ev.cycle);
            usb_audio::dg_set(usb_audio::DG_INI_RING, self.out_ring.enqueue as u32);
            usb_audio::dg_set(usb_audio::DG_INI_RING + 1, self.out_ring.cycle);
            usb_audio::dg_set(usb_audio::DG_INI_RING + 2, self.fb_ring.enqueue as u32);
            usb_audio::dg_set(usb_audio::DG_INI_RING + 3, self.fb_ring.cycle);
            let (ce, cc) = self.cap.as_ref().map_or((0, 0), |c| (c.ring.enqueue as u32, c.ring.cycle));
            usb_audio::dg_set(usb_audio::DG_INI_RING + 4, ce);
            usb_audio::dg_set(usb_audio::DG_INI_RING + 5, cc);
        }
        usb_audio::FB_VALUE.store(0, core::sync::atomic::Ordering::Relaxed);
        usb_audio::st_set(usb_audio::ST_FB0, self.fb);
        usb_audio::st_set(usb_audio::ST_EV_POS, self.ev.dequeue as u32);
        for _ in 0..AUDIO_FB_RING - 8 {
            self.queue_fb();
        }
        ring_doorbell(self.db, self.slot, self.fb_dci);
        usb_audio::st_t(0);
        if let Some(c) = self.cap.as_mut() {
            for _ in 0..CAP_FILL {
                c.queue();
            }
            ring_doorbell(self.db, self.slot, c.dci);
            usb_audio::st_set(usb_audio::ST_MF_CAP_DB, usb_audio::mfindex());
            usb_audio::st_t(1);
            usb_audio::st_set(usb_audio::ST_CAP_PEND, c.pushed as u32);
        }
        self.started = true;
    }

    fn queue_fb(&mut self) {
        let idx = (self.fb_pushed % (AUDIO_FB_RING as u64 - 1)) as usize;
        self.fb_ring.push(Trb {
            param: self.fb_buf_bus + (idx * FB_SLOT) as u64,
            status: 4 | (AUDIO_IR << 22),
            control: (TRB_ISOCH << 10) | TRB_SIA | if self.fb_pushed % FB_IOC_EVERY == FB_IOC_EVERY - 1 { TRB_IOC } else { 0 },
        });
        self.fb_pushed += 1;
    }

    fn queue_out(&mut self) {
        self.acc += self.fb;
        let n = ((self.acc >> 16) as usize).min(self.mps / (self.channels * 4)).min(32);
        self.acc &= 0xFFFF;
        let idx = (self.pushed % (AUDIO_OUT_RING as u64 - 1)) as usize;
        let base = self.out_buf + idx * self.slot_len;
        self.slot_n[idx] = n as u8;
        usb_audio::OUT_N_MIN.fetch_min(n as u32, core::sync::atomic::Ordering::Relaxed);
        usb_audio::OUT_N_MAX.fetch_max(n as u32, core::sync::atomic::Ordering::Relaxed);
        usb_audio::OUT_HIST[n.min(31)].fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        let late = usb_audio::late();
        let mut pcm = [0i32; 64];
        if !late {
            usb_audio::pcm_take(&mut pcm[..2 * n]);
        } // no modo tardio o pacote sai como silencio e o audio e escrito depois (fill_late)
        let mut off = 0;
        for k in 0..n {
            for c in 0..self.channels {
                // Canais 0/1 = principal, 2/3 = fones: o mesmo sinal nos dois pares.
                let v = pcm[2 * k + (c & 1)];
                unsafe { write_volatile((base + off) as *mut i32, v << 8) };
                off += 4;
            }
        }
        // Com pouco adiantamento (baixa latencia) o evento tem que vir logo: com IOC a cada 32 pacotes e so 8-16
        // pacotes na fila, `done` nunca avancava e a saida travava ate o modo voltar ao normal.
        let every = if usb_audio::late() {
            1
        } else if usb_audio::low_latency() {
            2
        } else {
            OUT_IOC_EVERY
        };
        let ioc = if self.pushed % every == every - 1 { TRB_IOC } else { 0 };
        self.out_ring.push(Trb {
            param: self.out_buf_bus + (idx * self.slot_len) as u64,
            status: off as u32 | (AUDIO_IR << 22),
            control: (TRB_ISOCH << 10) | TRB_SIA | ioc,
        });
        self.pushed += 1;
        usb_audio::PK_OUT_SUB.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    }

    /// Mantem o anel de saida cheio ate `AUDIO_LEAD_MAX` pacotes adiante.
    fn feed(&mut self) {
        use core::sync::atomic::Ordering::Relaxed;
        if !self.started {
            self.start();
        }
        // Diagnostico: intervalo entre voltas da thread USB (se passar de ~58 ms, a fila esvazia).
        let now = timer::uptime_us();
        if self.last_feed_us != 0 {
            let gap = (now - self.last_feed_us) as u32;
            // a primeira volta depois de trocar o modo nao conta (a thread acabara de acordar do sono do modo normal)
            let pulado = usb_audio::GAP_SKIP.swap(0, Relaxed);
            if pulado != 0 {
                usb_audio::GAP_PULADO_US.store(gap as u32, Relaxed); // o gap que o GAP_SKIP engole (visto em `vivo_marcos_kernel`)
            }
            if pulado == 0 {
                if gap > usb_audio::MAX_GAP_US.load(Relaxed) {
                    usb_audio::MAX_GAP_US.store(gap, Relaxed);
                }
                if gap > 20_000 {
                    usb_audio::BIG_GAPS.fetch_add(1, Relaxed);
                }
                if gap > 5_000 {
                    usb_audio::GAPS_5MS.fetch_add(1, Relaxed);
                    let k = usb_audio::GAP_EVENT_N.fetch_add(1, Relaxed) as usize;
                    usb_audio::GAP_EVENTS[k % 16].store(((now / 1000) << 32) | gap as u64, Relaxed);
                }
            }
        }
        self.last_feed_us = now;
        let mut added = false;
        let late = usb_audio::late();
        let target = if late { (usb_audio::LATE_DEPTH_RT.load(Relaxed) as u64).max(self.lead_max + 2).min(LATE_DEPTH) } else { self.lead_max };
        if late {
            usb_audio::LATE_MIN_DEPTH.fetch_min((self.pushed - self.done) as u32, Relaxed);
        }
        while self.pushed - self.done < target {
            self.queue_out();
            added = true;
        }
        if late {
            if usb_audio::PARTIDA_T[4].load(Relaxed) == 0 {
                usb_audio::partida_marca(4, usb_audio::pcm_frames() as u32); // so ate o 1o marco: depois nao toca a trava da fila PCM
            }
            self.fill_late();
        }
        usb_audio::LEAD.store((self.pushed - self.done) as u32, core::sync::atomic::Ordering::Relaxed);
        if added {
            ring_doorbell(self.db, self.slot, self.out_dci);
            usb_audio::partida_marca(5, (self.pushed - self.done) as u32);
            usb_audio::st_once(1, usb_audio::ST_MF_OUT_DB, usb_audio::mfindex());
            usb_audio::st_t_once(2);
            if usb_audio::START_INFO[usb_audio::ST_OUT_Q].load(Relaxed) == 0 {
                usb_audio::st_set(usb_audio::ST_OUT_Q, (self.pushed - self.done) as u32);
            }
        }
    }

    /// Modo tardio: escreve o audio que esta esperando na fila por cima dos pacotes (silencio) que ainda nao foram
    /// enviados, a partir de `lead_max` pacotes depois do ultimo concluido. O audio nao espera atras de uma fila
    /// longa: espera so a guarda. Pacotes antes da guarda podem ja estar com o controlador e nao sao tocados.
    fn fill_late(&mut self) {
        use core::sync::atomic::Ordering::Relaxed;
        let safe = self.done + self.lead_max;
        if usb_audio::LATE_T0_US.load(Relaxed) == 0 {
            usb_audio::LATE_T0_US.store(crate::arch::timer::uptime_us().max(1), Relaxed);
        }
        let mut cur = usb_audio::LateCursor { slot: self.cur_slot, off: self.cur_off, jumps: 0, active: self.cur_active, ..Default::default() };
        let (out_buf, slot_len, channels) = (self.out_buf, self.slot_len, self.channels);
        let slot_n = &self.slot_n;
        let done0 = self.done;
        cur.fill(
            self.done,
            safe,
            self.pushed,
            &|s| slot_n[(s % (AUDIO_OUT_RING as u64 - 1)) as usize] as usize,
            &mut || if usb_audio::sync_pcm_fechada() { 0 } else { usb_audio::pcm_frames() },
            &mut |s, off, take| {
                let idx = (s % (AUDIO_OUT_RING as u64 - 1)) as usize;
                let mut pcm = [0i32; 64];
                usb_audio::pcm_take(&mut pcm[..2 * take]);
                if crate::drivers::traco::on() {
                    let rel = s.saturating_sub(done0).min(0xFFFF) as u32;
                    crate::drivers::traco::rec(3, usb_audio::mfindex(), take.min(255) as u32 | (off.min(255) as u32) << 8 | rel << 16, usb_audio::PCM_OUT_TOT.load(Relaxed), s);
                }
                let base = out_buf + idx * slot_len + off * channels * 4;
                let mut o = 0;
                for k in 0..take {
                    for c in 0..channels {
                        let v = pcm[2 * k + (c & 1)];
                        unsafe { write_volatile((base + o) as *mut i32, v << 8) };
                        o += 4;
                    }
                }
            },
        );
        {
            // sonda (so medida), a CADA volta: audio ja posto no anel a frente do ultimo pacote concluido + o que espera na fila PCM
            // (antes so se media com a fila PCM vazia: a sonda nao via a fila PCM, docs/RIG.md 13.10)
            let rate = match usb_audio::RATE.load(Relaxed) {
                0 => 48_000u64,
                r => r as u64,
            };
            let pk = cur.slot.saturating_sub(self.done);
            let anel = pk * 125 + cur.off as u64 * 1_000_000 / rate;
            let pcm = usb_audio::pcm_frames() as u64 * 1_000_000 / rate;
            usb_audio::q_probe(anel as u32, pcm as u32);
            if pcm > 0 {
                usb_audio::partida_marca(7, pcm as u32); // v = us na fila PCM na 1a volta que a ve nao vazia
            }
        }
        self.cur_slot = cur.slot;
        self.cur_off = cur.off;
        self.cur_active = cur.active;
        if cur.jumps > 0 {
            usb_audio::LATE_JUMPS.fetch_add(cur.jumps, Relaxed);
        }
        if cur.late_done > 0 {
            usb_audio::LATE_DONE.fetch_add(cur.late_done, Relaxed);
        }
        if let Some(ev) = cur.ev {
            usb_audio::late_ev(crate::arch::timer::uptime_us(), usb_audio::mfindex(), ev);
        }
    }

    /// Evento de transferencia de um dos dois endpoints de audio.
    fn on_event(&mut self, ev: &Trb) {
        use core::sync::atomic::Ordering::Relaxed;
        let dci = (ev.control >> 16) & 0x1F;
        let cc = ev.cc();
        usb_audio::EVENTS.fetch_add(1, Relaxed);
        if !matches!(cc, CC_SUCCESS | CC_SHORT_PACKET) {
            usb_audio::ERRORS.fetch_add(1, Relaxed);
            usb_audio::LAST_CC.store(cc, Relaxed);
            if cc == 14 {
                usb_audio::UNDERRUN.fetch_add(1, Relaxed);
            }
        }
        if dci == self.out_dci {
            let done0 = self.done;
            usb_audio::partida_marca(11, 0);
            usb_audio::st_once(2, usb_audio::ST_MF_OUT_EV1, usb_audio::mfindex());
            usb_audio::st_t_once(5);
            let n = AUDIO_OUT_RING as u64 - 1;
            let pos = ev.param.wrapping_sub(self.out_bus) / 16;
            if self.pushed > 0 && pos < n {
                let last = self.pushed - 1;
                let back = ((last % n) + n - pos) % n;
                if back <= last {
                    self.done = self.done.max(last - back + 1);
                }
            }
            usb_audio::pk_out(cc, self.done.saturating_sub(done0));
            if crate::drivers::traco::on() {
                crate::drivers::traco::rec(2, usb_audio::mfindex(), pos as u32, self.done, self.pushed);
            }
        } else if dci == self.fb_dci {
            let n = AUDIO_FB_RING as u64 - 1;
            let pos = ev.param.wrapping_sub(self.fb_bus) / 16;
            if pos < n && matches!(cc, CC_SUCCESS | CC_SHORT_PACKET) && (ev.status & 0xFF_FFFF) == 0 {
                let v = unsafe { read_volatile((self.fb_buf + pos as usize * FB_SLOT) as *const u32) };
                // So aceita valores perto do nominal (+-12%): o resto e lixo.
                if v > self.nominal - self.nominal / 8 && v < self.nominal + self.nominal / 8 {
                    self.fb = v;
                    usb_audio::FB_VALUE.store(v, Relaxed);
                    usb_audio::fb_stat(v);
                    if usb_audio::START_INFO[usb_audio::ST_FLAGS].load(Relaxed) & 8 == 0 {
                        usb_audio::st_once(8, usb_audio::ST_FB_FIRST, v);
                        usb_audio::st_set(usb_audio::ST_MF_FB_EV1, usb_audio::mfindex());
                        usb_audio::st_t_once(3);
                    }
                }
                usb_audio::FB_EVENTS.fetch_add(1, Relaxed);
            }
            for _ in 0..FB_IOC_EVERY {
                self.queue_fb();
            }
            ring_doorbell(self.db, self.slot, self.fb_dci);
        } else if self.cap.as_ref().is_some_and(|c| c.dci == dci) {
            self.on_cap(ev);
        }
    }

    /// Pacote de captura pronto: mede o pico de cada canal e devolve os TDs ao anel.
    fn on_cap(&mut self, ev: &Trb) {
        use core::sync::atomic::Ordering::Relaxed;
        let cc = ev.cc();
        let (db, slot) = (self.db, self.slot);
        let Some(c) = self.cap.as_mut() else { return };
        let pos = ev.param.wrapping_sub(c.bus) / 16;
        usb_audio::pk_in(cc);
        usb_audio::st_once(4, usb_audio::ST_MF_CAP_EV1, usb_audio::mfindex());
        usb_audio::st_t_once(4);
        if pos < AUDIO_CAP_RING as u64 - 1 && matches!(cc, CC_SUCCESS | CC_SHORT_PACKET) {
            let got = c.mps.saturating_sub((ev.status & 0xFF_FFFF) as usize);
            if super::transport_exp::on() {
                super::transport_exp::event(pos as usize, timer::counter(), usb_audio::mfindex(), (got / (4 * c.channels.max(1))) as u32, AUDIO_CAP_RING - 1);
            }
            if got > 0 {
                usb_audio::partida_marca(10, (got / (4 * c.channels.max(1))) as u32);
            }
            usb_audio::CAP_PACKETS.fetch_add(1, Relaxed);
            usb_audio::CAP_LAST_PUSH.store(timer::counter(), Relaxed);
            usb_audio::CAP_LAST_LEN.store(got as u32, Relaxed);
            usb_audio::CAP_LEN_MIN.fetch_min(got as u32, Relaxed);
            usb_audio::CAP_LEN_MAX.fetch_max(got as u32, Relaxed);
            usb_audio::CAP_HIST[(got / (4 * c.channels.max(1))).min(31)].fetch_add(1, Relaxed);
            if got == 0 {
                usb_audio::CAP_ZERO.fetch_add(1, Relaxed);
            }
            let base = c.buf + pos as usize * c.slot_len;
            for k in 0..(got / 4).min(c.mps / 4) {
                let v = unsafe { read_volatile((base + k * 4) as *const i32) } >> 8;
                usb_audio::PEAK_IN[k % c.channels.min(8)].fetch_max(v.unsigned_abs(), Relaxed); usb_audio::PEAK_DG[k % c.channels.min(8)].fetch_max(v.unsigned_abs(), Relaxed);
            }
            // Amostras dos dois primeiros canais para os programas (osciloscópio/espectro/afinador).
            let ch = c.channels.max(1);
            usb_audio::esp_pub_inicio(); // so com o modo de espera por WFE ligado (bloqueio12 HW/HL): carimbo do inicio da publicacao do lote
            for f in 0..(got / 4 / ch).min(c.mps / 4 / ch) {
                let at = |k: usize| unsafe { read_volatile((base + (f * ch + k) * 4) as *const i32) } >> 8;
                let l = at(0);
                usb_audio::cap_push(l, if ch > 1 { at(1) } else { l });
            }
            if got > 0 {
                usb_audio::esp_pub_fim(); // publicou (CAP_WR Release) -> dsb ish -> sev (so no modo 1)
            }
            if got > 0 && usb_audio::SYNC_MODE.load(Relaxed) != 0 {
                usb_audio::sync_pronto_in(); // sincronia 3->2: a captura valida ja esta na CAP_RING
            }
            if crate::drivers::traco::on() {
                crate::drivers::traco::rec(1, usb_audio::mfindex(), (got / 4 / ch) as u32, usb_audio::cap_wr_pos() as u64, pos);
            }
        }
        for _ in 0..CAP_IOC_EVERY {
            c.queue();
        }
        ring_doorbell(db, slot, c.dci);
    }
}

pub struct Device {
    slot: u32,
    /// Ultimo log de relatorio HID do D6 (us), para nao inundar o log.
    last_hid_log_us: u64,
    /// Relatorios HID recebidos (o `rig portas` mostra o contador ao vivo).
    pub reports: u32,
    /// Porta raiz onde ele (ou o hub dele) está ligado.
    root_port: u32,
    input: Option<InputEndpoint>,
    tx: Option<DeckTx>,
    class: Option<Class>,
    pub description: String,
    /// Estrutura de audio (UAC) decodificada do descritor de configuracao, para o `lsusb`.
    pub audio_info: Vec<String>,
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
    /// RAM através da janela de entrada do PCIe (0x10_0000_0000).
    dma_off: u64,
    cmd: Ring,
    evt: EventRing,
    /// Eventos de transferência que chegaram enquanto esperávamos outro (por
    /// exemplo, uma tecla chegando durante uma escrita no D6): o `poll` trata depois.
    pending: VecDeque<Trb>,
    /// Portas raiz cujo dispositivo já foi tratado (com sucesso ou desistindo).
    known_ports: Vec<u32>,
    /// Tentativas de enumeração por porta (índice = número da porta).
    retries: Vec<u8>,
    /// Proxima enumeracao de porta raiz usa o "esquema antigo" (Address Device com BSR=1, le os 8 bytes do descritor no endereco 0 e
    /// so entao da o endereco). Ligado nas tentativas pares de uma porta que falhou (nova tentativa da Scarlett, gestora 14:57).
    bsr_first: bool,
    last_scan_us: u64,
    /// Último estado visto de cada porta (conexão, habilitação, energia,
    /// sobrecorrente, velocidade); u32::MAX = ainda não visto.
    last_port_state: Vec<u32>,
    pub devices: Vec<Device>,
    /// Quantos interrupters (aneis de eventos) a controladora tem; o audio precisa de 2.
    max_intrs: u32,
    /// "xhci0@0x1f00200000": indice e endereco desta controladora, nos logs e no `lsusb`.
    pub tag: String,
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

        let slots = max_slots.min(32);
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
        let evt = EventRing { base: dma::alloc(1024 * 16, 64), size: 1024, dequeue: 0, cycle: 1 };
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

        let mut x = Xhci {
            op,
            rt,
            db,
            max_ports,
            ctx_size,
            dcbaa,
            dma_off,
            cmd,
            evt,
            pending: VecDeque::new(),
            known_ports: Vec::new(),
            retries: alloc::vec![0; max_ports as usize + 1],
            bsr_first: false,
            last_scan_us: 0,
            last_port_state: alloc::vec![u32::MAX; max_ports as usize + 1],
            devices: Vec::new(),
            max_intrs: (hcs1 >> 8) & 0x7FF,
            tag: String::new(),
        };

        // Teste do caminho de DMA: a controladora precisa LER o comando da nossa
        // memória e ESCREVER a resposta no event ring.
        x.command(Trb { control: TRB_NOOP_CMD << 10, ..Default::default() })
            .map_err(|e| format!("sem resposta ao No-Op com DMA +{dma_off:#x} ({e})"))?;

        // Liga a energia das portas que estiverem desligadas e dá tempo para os
        // dispositivos se apresentarem. No Pi 500 o reset da controladora
        // desliga o VBUS (ele segue o bit PP), então aparelhos alimentados pela
        // USB (ex.: Faderfox EC4) acabaram de ligar e ainda estão iniciando:
        // com 500 ms o EC4 aparecia "conectado" mas não habilitava.
        for port in 0..max_ports as usize {
            let reg = op + PORTSC + 0x10 * port;
            let sc = r32(reg);
            if sc & PORT_PP == 0 {
                w32(reg, (sc & PORT_KEEP_MASK) | PORT_PP);
            }
        }
        timer::delay_us(1_500_000);

        super::usb::log(format!(
            "xHCI em {base:#x}: {max_ports} portas, {max_slots} slots, {} interrupters, contexto {ctx_size} B, DMA +{dma_off:#x} ok, IST {} {}",
            (hcs1 >> 8) & 0x7FF,
            r32(base + 0x08) & 7,
            if r32(base + 0x08) & 8 != 0 { "quadros" } else { "microquadros" }
        ));
        // R4 (docs/transport): capacidades brutas, so leitura (1 linha por init, fora do caminho do audio).
        super::usb::log(format!(
            "xHCI caps: HCSPARAMS1={:#x} 2={:#x} 3={:#x} HCCPARAMS1={:#x} 2={:#x} PAGESIZE={:#x}",
            r32(base + 0x04),
            r32(base + 0x08),
            r32(base + 0x0C),
            r32(base + 0x10),
            r32(base + 0x1C),
            r32(op + 0x08)
        ));
        Ok(x)
    }

    fn doorbell(&self, slot: u32, target: u32) {
        ring_doorbell(self.db, slot, target);
    }

    fn advance_erdp(&self) {
        w64(self.rt + 0x20 + 0x18, (self.evt.dequeue_addr() + self.dma_off) | (1 << 3));
    }

    /// Espera um evento de um tipo (e slot / endpoint `dci`, se != 0). Eventos de
    /// transferência de OUTROS endpoints (teclas, MIDI...) vão para `pending`, para
    /// o `poll` tratar depois; os demais (ex.: "porta mudou") são ignorados.
    fn wait_event(&mut self, kind: u32, slot: u32, dci: u32) -> Result<Trb, String> {
        let deadline = timer::uptime_us() + 1_000_000;
        loop {
            if let Some(ev) = self.evt.pop() {
                self.advance_erdp();
                let ev_dci = (ev.control >> 16) & 0x1F;
                if ev.kind() == kind && (slot == 0 || ev.slot() == slot) && (dci == 0 || ev_dci == dci) {
                    return match ev.cc() {
                        CC_SUCCESS | CC_SHORT_PACKET => Ok(ev),
                        cc => Err(format!("codigo de erro {cc}")),
                    };
                }
                if ev.kind() == EV_TRANSFER && self.pending.len() < 256 {
                    self.pending.push_back(ev);
                }
                if timer::uptime_us() > deadline {
                    return Err(String::from("tempo esgotado (fluxo de eventos sem o esperado)"));
                }
            } else if timer::uptime_us() > deadline {
                return Err(String::from("tempo esgotado"));
            }
        }
    }

    fn command(&mut self, trb: Trb) -> Result<Trb, String> {
        self.cmd.push(trb);
        self.doorbell(0, 0);
        self.wait_event(EV_CMD_COMPLETE, 0, 0)
    }

    /// Transferência de controle no endpoint 0 (pedidos padrão do USB).
    #[allow(clippy::too_many_arguments)]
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
        self.wait_event(EV_TRANSFER, slot, 1).map(|_| ())
    }

    fn port_reg(&self, port: u32) -> usize {
        self.op + PORTSC + 0x10 * (port as usize - 1)
    }

    /// Resumo do PORTSC de cada porta raiz, para diagnóstico no boot.
    /// Bits úteis: 0 = conectado (CCS), 1 = habilitada, 5-8 = estado do link, 9 = energia.
    pub fn port_summary(&self) -> String {
        let mut s = String::new();
        for port in 1..=self.max_ports {
            s.push_str(&format!(" p{port}={:#x}", r32(self.port_reg(port))));
        }
        s
    }

    /// Varre as portas raiz: configura dispositivos novos (também os que aparecem
    /// depois do boot, que é o que acontece com aparelhos lentos para iniciar) e
    /// remove os que sumiram. Dispositivos atrás de hubs só são vistos no boot.
    /// Registra no log quando uma porta muda de conexão, habilitação, energia,
    /// sobrecorrente ou velocidade (a primeira leitura não conta: o boot já a mostra).
    fn note_port_change(&mut self, port: u32, sc: u32) {
        let state = sc & (PORT_CCS | PORT_PED | PORT_OCA | PORT_PP | (0xF << 10));
        let last = self.last_port_state[port as usize];
        self.last_port_state[port as usize] = state;
        if last != u32::MAX && last != state {
            super::usb::log_t(format!(
                "{} porta {port}: conectado={} habilitada={} energia={} SOBRECORRENTE={} vel={} ({}) (PORTSC {sc:#x})",
                self.tag,
                sc & 1,
                (sc >> 1) & 1,
                (sc >> 9) & 1,
                (sc >> 3) & 1,
                (sc >> 10) & 0xF,
                speed_name((sc >> 10) & 0xF)
            ));
        }
    }

    /// Estado ATUAL de cada porta raiz (le o PORTSC agora): "p1=livre p2=high-speed ...".
    pub fn port_table(&self) -> String {
        let mut v: Vec<String> = Vec::new();
        for port in 1..=self.max_ports {
            let sc = r32(self.port_reg(port));
            if sc & PORT_CCS == 0 {
                v.push(format!("p{port}=livre(PORTSC {sc:#x})"));
            } else {
                v.push(format!("p{port}={}{}(PORTSC {sc:#x})", speed_name((sc >> 10) & 0xF), if sc & PORT_PED == 0 { " nao habilitada" } else { "" }));
            }
        }
        v.join(" | ")
    }

    /// Este controlador tem o fluxo de audio?
    pub fn has_audio_stream(&self) -> bool {
        AUDIO.lock(|a| a.as_ref().is_some_and(|s| s.db == self.db))
    }

    /// REINICIA o fluxo de audio: desfaz tudo da interface (como na remocao), faz o RESET REAL da porta raiz (o aparelho reinicia seu fluxo
    /// como se tivesse sido religado) e a enumera de novo pelo mesmo caminho do boot (`handle_new_port` -> `attach` -> `setup_audio`).
    /// Usado so pelo `rig soak_inicios` (docs/AUDIO.md §25). Roda na thread USB, sob `CONTROLLERS`.
    pub fn restart_audio(&mut self) -> Result<(), String> {
        let slot = AUDIO.lock(|a| a.as_ref().filter(|s| s.db == self.db).map(|s| s.slot)).ok_or_else(|| String::from("sem fluxo de audio neste controlador"))?;
        let port = self.devices.iter().find(|d| d.slot == slot).map(|d| d.root_port).ok_or_else(|| String::from("porta do audio desconhecida"))?;
        let reg = self.port_reg(port);
        usb_audio::RESTART_STEP.store(1, core::sync::atomic::Ordering::Relaxed);
        self.detach_port(port);
        usb_audio::RESTART_STEP.store(2, core::sync::atomic::Ordering::Relaxed);
        // reset real da porta (o aparelho vê um reset de barramento)
        let sc = r32(reg);
        w32(reg, (sc & PORT_KEEP_MASK) | PORT_CHANGE_BITS);
        w32(reg, (r32(reg) & PORT_KEEP_MASK) | PORT_PR);
        let deadline = timer::uptime_us() + 500_000;
        while r32(reg) & PORT_PRC == 0 && timer::uptime_us() < deadline {}
        w32(reg, (r32(reg) & PORT_KEEP_MASK) | PORT_CHANGE_BITS);
        timer::delay_us(50_000);
        self.retries[port as usize] = 0;
        usb_audio::RESTART_STEP.store(3, core::sync::atomic::Ordering::Relaxed);
        self.handle_new_port(port);
        if self.has_audio_stream() {
            usb_audio::RESTART_STEP.store(4, core::sync::atomic::Ordering::Relaxed);
            Ok(())
        } else {
            Err(format!("o fluxo de audio nao voltou depois do reset da porta {port}"))
        }
    }

    /// REINICIO LEVE do fluxo, na MESMA enumeracao (sem resetar a porta nem derrubar o dispositivo): para os endpoints de audio no xHC,
    /// SET_INTERFACE alt 0, zera os aneis e aponta o dequeue de volta ao inicio, refaz a taxa, SET_INTERFACE alt N e deixa a thread de
    /// audio recomecar do zero (`started = false`). Nao aloca nem devolve nenhum bloco de DMA (uso do pool constante).
    pub fn restart_audio_light(&mut self) -> Result<(), String> {
        use core::sync::atomic::Ordering::Relaxed;
        let db = self.db;
        let mut s = AUDIO.lock(|a| if a.as_ref().is_some_and(|s| s.db == db) { a.take() } else { None }).ok_or_else(|| String::from("sem fluxo de audio neste controlador"))?;
        usb_audio::ACTIVE.store(0, Relaxed);
        usb_audio::RESTART_STEP.store(1, Relaxed);
        let r = self.restart_light_inner(&mut s);
        // devolve o fluxo (mesmo se falhou: o proximo pedido tenta de novo)
        let has_cap = s.cap.is_some();
        AUDIO.lock(|a| *a = Some(s));
        usb_audio::ACTIVE.store(1, Relaxed);
        usb_audio::CAP_ACTIVE.store(has_cap as u32, Relaxed);
        usb_audio::pk_reinicio();
        r?;
        usb_audio::RESTART_STEP.store(4, Relaxed);
        Ok(())
    }

    fn restart_light_inner(&mut self, s: &mut AudioStream) -> Result<(), String> {
        use core::sync::atomic::Ordering::Relaxed;
        let slot = s.slot;
        let mut ep0 = s.ep0.take().ok_or_else(|| String::from("sem copia do endpoint 0 (reinicio leve indisponivel)"))?;
        let r = (|| -> Result<(), String> {
            // 1) para os endpoints de audio no xHC (erro "ja parado" e ignorado)
            let mut dcis = alloc::vec![s.out_dci, s.fb_dci];
            if let Some(c) = s.cap.as_ref() {
                dcis.push(c.dci);
            }
            for (i, &d) in dcis.iter().enumerate() {
                usb_audio::RESTART_STEP.store(10 + i as u32, Relaxed);
                let _ = self.command(Trb { control: (TRB_STOP_ENDPOINT << 10) | (d << 16) | (slot << 24), ..Default::default() });
            }
            // 2) o aparelho volta para a alternativa 0 (sem fluxo)
            usb_audio::RESTART_STEP.store(2, Relaxed);
            let _ = self.control(slot, &mut ep0, 0x01, 0x0B, 0, s.p_alt.0 as u16, 0, 0);
            if let Some((i, _)) = s.c_alt {
                let _ = self.control(slot, &mut ep0, 0x01, 0x0B, 0, i as u16, 0, 0);
            }
            // 3) zera os aneis e aponta o dequeue para o inicio de cada um (endpoints parados)
            let off = self.dma_off;
            s.out_ring.reset(off);
            s.fb_ring.reset(off);
            if let Some(c) = s.cap.as_mut() {
                c.ring.reset(off);
            }
            let mut rings: Vec<(u32, u64)> = alloc::vec![(s.out_dci, s.out_bus), (s.fb_dci, s.fb_bus)];
            if let Some(c) = s.cap.as_ref() {
                rings.push((c.dci, c.bus));
            }
            for (i, (d, bus)) in rings.into_iter().enumerate() {
                usb_audio::RESTART_STEP.store(20 + i as u32, Relaxed);
                self.command(Trb { param: bus | 1, status: 0, control: (TRB_SET_TR_DEQUEUE << 10) | (d << 16) | (slot << 24) }).map_err(|e| format!("Set TR Dequeue (dci {d}): {e}"))?;
            }
            usb_audio::RESTART_STEP.store(3, Relaxed);
            // 4) esvazia o anel de eventos do audio (restos dos TDs interrompidos) e avisa o xHC
            for _ in 0..4096 {
                if s.ev.pop().is_none() {
                    break;
                }
            }
            if usb_audio::RESET_EV.load(Relaxed) {
                // experimento (docs/AUDIO.md 26.4): o anel de eventos 1 recomeca como no setup (posicao 0, ciclo 1, memoria zerada),
                // reprogramando ERSTSZ, ERDP e por ultimo ERSTBA (o xHC reinicia o ponteiro de escrita ao gravar o ERSTBA)
                unsafe { core::ptr::write_bytes(s.ev.base as *mut u8, 0, s.ev.size * 16) };
                s.ev.dequeue = 0;
                s.ev.cycle = 1;
                let erstba = (r32(s.ir + 0x10) as u64) | ((r32(s.ir + 0x14) as u64) << 32);
                w32(s.ir + 0x08, 1);
                w64(s.ir + 0x18, s.ev.base as u64 + s.dma_off);
                w64(s.ir + 0x10, erstba);
            } else {
                w64(s.ir + 0x18, (s.ev.dequeue_addr() + s.dma_off) | (1 << 3));
            }
            // 5) taxa de novo e alternativa de streaming
            for (i, b) in s.rate.to_le_bytes().iter().enumerate() {
                unsafe { write_volatile((s.cbuf + i) as *mut u8, *b) };
            }
            usb_audio::RESTART_STEP.store(31, Relaxed);
            let _ = self.control(slot, &mut ep0, 0x21, 0x01, 0x0100, s.clock_idx, s.cbuf, 4);
            usb_audio::RESTART_STEP.store(32, Relaxed);
            self.control(slot, &mut ep0, 0x01, 0x0B, s.p_alt.1 as u16, s.p_alt.0 as u16, 0, 0).map_err(|e| format!("SET_INTERFACE: {e}"))?;
            if let Some((i, a)) = s.c_alt {
                usb_audio::RESTART_STEP.store(33, Relaxed);
                self.control(slot, &mut ep0, 0x01, 0x0B, a as u16, i as u16, 0, 0).map_err(|e| format!("SET_INTERFACE da captura: {e}"))?;
            }
            if usb_audio::KICK_EP.load(Relaxed) {
                for &d in dcis.iter() {
                    ring_doorbell(self.db, slot, d);
                }
                timer::delay_us(2000);
            }
            Ok(())
        })();
        s.ep0 = Some(ep0);
        r?;
        // 6) estado do fluxo do zero: a thread de audio refaz tudo em `start()`
        s.pushed = 0;
        s.done = 0;
        s.fb_pushed = 0;
        s.fb = s.nominal;
        s.acc = 0;
        s.last_feed_us = 0;
        s.started = false;
        s.slot_n = [0; AUDIO_OUT_RING];
        s.cur_slot = 0;
        s.cur_off = 0;
        s.cur_active = false;
        if let Some(c) = s.cap.as_mut() {
            c.pushed = 0;
        }
        Ok(())
    }

    pub fn scan_ports(&mut self) {
        for port in 1..=self.max_ports {
            let reg = self.port_reg(port);
            let sc = r32(reg);
            self.note_port_change(port, sc);
            let known = self.known_ports.contains(&port);
            if sc & PORT_CCS == 0 {
                if known {
                    self.detach_port(port);
                }
                self.retries[port as usize] = 0;
                if sc & PORT_CHANGE_BITS != 0 {
                    w32(reg, (sc & PORT_KEEP_MASK) | PORT_CHANGE_BITS);
                }
                continue;
            }
            if !known {
                self.handle_new_port(port);
            }
        }
    }

    /// Chamada com frequência pela thread USB; só varre a cada 1 s.
    pub fn scan_tick(&mut self, now_us: u64) {
        if now_us.saturating_sub(self.last_scan_us) >= 1_000_000 {
            self.last_scan_us = now_us;
            self.scan_ports();
        }
    }

    /// Algo foi conectado numa porta raiz: reseta (se preciso) e enumera.
    fn handle_new_port(&mut self, port: u32) {
        let reg = self.port_reg(port);
        // Nova tentativa (a anterior falhou): o aparelho pode ter ficado com o endereco da tentativa anterior (a porta continua
        // habilitada e o slot foi liberado). Reseta a porta mesmo habilitada, para ele voltar ao endereco 0, e alterna o esquema
        // de enumeracao (tentativas 2, 4, 6 = esquema antigo).
        let prev = self.retries[port as usize];
        if prev > 0 && r32(reg) & PORT_CCS != 0 {
            let sc = r32(reg);
            w32(reg, (sc & PORT_KEEP_MASK) | PORT_CHANGE_BITS);
            w32(reg, (r32(reg) & PORT_KEEP_MASK) | PORT_PR);
            let deadline = timer::uptime_us() + 500_000;
            while r32(reg) & PORT_PRC == 0 && timer::uptime_us() < deadline {}
            w32(reg, (r32(reg) & PORT_KEEP_MASK) | PORT_CHANGE_BITS);
            timer::delay_us(50_000);
        }
        self.bsr_first = prev % 2 == 1;
        let esquema = if self.bsr_first { "esquema antigo" } else { "esquema novo" };
        // Portas USB 2 precisam de reset para habilitar (as USB 3 já vêm prontas).
        // Aparelhos que acabaram de ligar podem não responder ao primeiro reset:
        // tenta algumas vezes, com pausas.
        for attempt in 0..4 {
            let sc = r32(reg);
            if sc & PORT_PED != 0 || sc & PORT_CCS == 0 {
                break;
            }
            if attempt > 0 {
                timer::delay_us(300_000);
            }
            // Limpa os bits de "mudou" (conexão, habilitação, reset) e reseta.
            w32(reg, (sc & PORT_KEEP_MASK) | PORT_CHANGE_BITS);
            w32(reg, (r32(reg) & PORT_KEEP_MASK) | PORT_PR);
            let deadline = timer::uptime_us() + 500_000;
            while r32(reg) & PORT_PRC == 0 && timer::uptime_us() < deadline {}
            w32(reg, (r32(reg) & PORT_KEEP_MASK) | PORT_CHANGE_BITS);
            timer::delay_us(20_000);
        }
        let sc = r32(reg);
        let result = if sc & PORT_PED == 0 {
            Err(format!("dispositivo nao habilitou (PORTSC {sc:#010x})"))
        } else {
            let loc = Location { root_port: port, route: 0, depth: 0, speed: (sc >> 10) & 0xF, tt: None };
            self.attach(loc, &format!("{} porta {port}", self.tag))
        };
        self.bsr_first = false; // os filhos de hub enumeram no esquema normal
        // Falhou? Tenta de novo nas próximas varreduras (até 3 vezes no total).
        let tries = &mut self.retries[port as usize];
        *tries += 1;
        match result {
            Ok(()) => {
                if *tries > 1 {
                    super::usb::aviso_t(format!("{} porta {port}: enumerou na tentativa {} ({esquema})", self.tag, *tries));
                }
                self.known_ports.push(port)
            }
            Err(e) => {
                super::usb::aviso_t(format!("{} porta {port}: {e} (tentativa {}, {esquema}; PORTSC antes {sc:#010x}, depois {:#010x})", self.tag, *tries, r32(reg)));
                if *tries >= 6 {
                    self.known_ports.push(port); // desiste até desconectar e conectar de novo
                }
            }
        }
    }

    /// A porta raiz ficou vazia: esquece os dispositivos dela (e o que havia atrás de hubs).
    fn detach_port(&mut self, port: u32) {
        self.known_ports.retain(|&p| p != port);
        self.retries[port as usize] = 0;
        let slots: Vec<u32> = self.devices.iter().filter(|d| d.root_port == port).map(|d| d.slot).collect();
        for &slot in &slots {
            audio_detach(self.db, slot);
            if self.devices.iter().any(|d| d.slot == slot && matches!(d.class, Some(Class::Deck))) {
                deck_d6::mark_absent();
            }
            let _ = self.command(Trb { control: (TRB_DISABLE_SLOT << 10) | (slot << 24), ..Default::default() });
            unsafe { write_volatile((self.dcbaa + slot as usize * 8) as *mut u64, 0) };
            // o controlador nao usa mais nada deste slot: devolve ao pool os blocos de DMA dele
            let freed = dma::free_owner(((self.db as u64) << 8) | slot as u64);
            super::usb::log_t(format!("{} slot {slot}: {freed} bytes de DMA devolvidos ao pool", self.tag));
        }
        self.devices.retain(|d| d.root_port != port);
        super::usb::log_t(format!("{} porta {port}: dispositivo removido", self.tag));
    }

    /// A enumeracao falhou depois do Enable Slot: devolve o slot (Disable Slot), zera a entrada do DCBAA e os blocos de DMA dele,
    /// para a proxima tentativa comecar do zero (antes o slot ficava preso e o aparelho com o endereco da tentativa anterior).
    fn release_slot(&mut self, slot: u32, e: String) -> String {
        let r = self.command(Trb { control: (TRB_DISABLE_SLOT << 10) | (slot << 24), ..Default::default() });
        unsafe { write_volatile((self.dcbaa + slot as usize * 8) as *mut u64, 0) };
        let freed = dma::free_owner(((self.db as u64) << 8) | slot as u64);
        let ds = match r {
            Ok(_) => String::from("slot liberado"),
            Err(x) => format!("Disable Slot: {x}"),
        };
        super::usb::log_t(format!("{} slot {slot}: enumeracao falhou, {ds}, {freed} bytes de DMA devolvidos", self.tag));
        e
    }

    /// Escreve o contexto do slot (onde está o dispositivo) no contexto de entrada.
    fn write_slot_ctx(&self, in_ctx: usize, loc: &Location, entries: u32, hub_ports: Option<u32>) {
        let cs = self.ctx_size;
        let w = |off: usize, v: u32| unsafe { write_volatile((in_ctx + off) as *mut u32, v) };
        let hub_bit = if hub_ports.is_some() { 1 << 26 } else { 0 };
        w(cs, (entries << 27) | hub_bit | (loc.speed << 20) | (loc.route & 0xF_FFFF));
        w(cs + 4, (hub_ports.unwrap_or(0) << 24) | (loc.root_port << 16));
        let tt = loc.tt.map_or(0, |(slot, port)| slot | (port << 8));
        w(cs + 8, tt);
    }

    /// Enumera um dispositivo recém-habilitado em `loc` e escolhe seu driver.
    fn attach(&mut self, loc: Location, place: &str) -> Result<(), String> {
        let prev = dma::owner();
        let r = self.attach_inner(loc, place);
        dma::set_owner(prev);
        r
    }

    fn attach_inner(&mut self, loc: Location, place: &str) -> Result<(), String> {
        let cs = self.ctx_size;

        // 1) Pede um "slot" (identificador do dispositivo na controladora).
        // (diag Scarlett, gestora 12:33: o erro passa a dizer o PASSO da enumeracao que falhou)
        let ev = self.command(Trb { control: TRB_ENABLE_SLOT << 10, ..Default::default() }).map_err(|e| format!("enable slot: {e}"))?;
        let slot = ev.slot();
        dma::set_owner(((self.db as u64) << 8) | slot as u64); // tudo o que este dispositivo alocar volta ao pool na remocao (dma::free_owner)

        // 2) Contextos: o de saída (a controladora mantém) e o de entrada (nós preenchemos).
        let out_ctx = dma::alloc(cs * 32, 64);
        unsafe { write_volatile((self.dcbaa + slot as usize * 8) as *mut u64, self.bus(out_ctx)) };
        let in_ctx = dma::alloc(cs * 33, 64);
        let in_bus = self.bus(in_ctx);
        let mut ep0 = Ring::new(32, self.dma_off);
        let ep0_bus = self.bus(ep0.base);
        let mut mps0: u32 = match loc.speed {
            SPEED_HIGH => 64,
            SPEED_SUPER => 512,
            _ => 8,
        };
        let w = |off: usize, v: u32| unsafe { write_volatile((in_ctx + off) as *mut u32, v) };
        w(4, 0b11); // adicionar: slot (A0) e endpoint 0 (A1)
        self.write_slot_ctx(in_ctx, &loc, 1, None);
        w(2 * cs + 4, (3 << 1) | (4 << 3) | (mps0 << 16)); // EP0: 3 tentativas, tipo controle
        w(2 * cs + 8, ep0_bus as u32 | 1);
        w(2 * cs + 12, (ep0_bus >> 32) as u32);
        w(2 * cs + 16, 8);

        let buf = dma::alloc(512, 64);
        let b = |i: usize| unsafe { read_volatile((buf + i) as *const u8) };
        // 3a) Esquema antigo (so em porta raiz USB 2, nas novas tentativas): Address Device com BSR=1 (o aparelho fica no endereco 0,
        // sem SET_ADDRESS), le os 8 primeiros bytes do descritor, acerta o pacote do EP0 e so entao manda o endereco (BSR=0) com um
        // anel do EP0 novo (o contexto do EP0 e relido do contexto de entrada).
        if self.bsr_first && loc.speed != SPEED_SUPER {
            self.command(Trb { param: in_bus, status: 0, control: (TRB_ADDRESS_DEVICE << 10) | (1 << 9) | (slot << 24) })
                .map_err(|e| self.release_slot(slot, format!("address device BSR=1 (slot {slot}): {e}")))?;
            timer::delay_us(2_000);
            self.control(slot, &mut ep0, 0x80, 6, 0x0100, 0, buf, 8)
                .map_err(|e| self.release_slot(slot, format!("descritor 8 bytes no endereco 0 (slot {slot}): {e}")))?;
            let real = b(7) as u32;
            if matches!(real, 8 | 16 | 32 | 64) {
                mps0 = real;
            }
            ep0 = Ring::new(32, self.dma_off);
            let ep0_bus = self.bus(ep0.base);
            w(0, 0);
            w(4, 0b11);
            w(2 * cs + 4, (3 << 1) | (4 << 3) | (mps0 << 16));
            w(2 * cs + 8, ep0_bus as u32 | 1);
            w(2 * cs + 12, (ep0_bus >> 32) as u32);
        }

        // 3) Address Device: a controladora dá um endereço USB ao dispositivo.
        self.command(Trb { param: in_bus, status: 0, control: (TRB_ADDRESS_DEVICE << 10) | (slot << 24) })
            .map_err(|e| self.release_slot(slot, format!("address device (slot {slot}): {e}")))?;
        timer::delay_us(2_000); // SET_ADDRESS: o aparelho tem 2 ms de recuperacao (USB 2.0 9.2.6.3)

        // 4) Descritor do dispositivo (quem é você?).
        if loc.speed == SPEED_FULL {
            // Full-speed: o pacote do EP0 pode ser 8, 16, 32 ou 64 bytes. Lê só os
            // 8 primeiros bytes do descritor (que trazem o tamanho certo) e, se
            // for diferente, avisa a controladora com Evaluate Context.
            self.control(slot, &mut ep0, 0x80, 6, 0x0100, 0, buf, 8).map_err(|e| self.release_slot(slot, format!("descritor 8 bytes (slot {slot}): {e}")))?;
            let real = b(7) as u32;
            if real != mps0 && matches!(real, 8 | 16 | 32 | 64) {
                mps0 = real;
                w(0, 0);
                w(4, 0b10); // só o EP0
                w(2 * cs + 4, (3 << 1) | (4 << 3) | (mps0 << 16));
                self.command(Trb { param: in_bus, status: 0, control: (TRB_EVALUATE_CTX << 10) | (slot << 24) })
                    .map_err(|e| self.release_slot(slot, format!("evaluate context (slot {slot}): {e}")))?;
            }
        }
        self.control(slot, &mut ep0, 0x80, 6, 0x0100, 0, buf, 18).map_err(|e| self.release_slot(slot, format!("descritor 18 bytes (slot {slot}): {e}")))?;
        let vid = b(8) as u16 | (b(9) as u16) << 8;
        let pid = b(10) as u16 | (b(11) as u16) << 8;
        let device_class = b(4);
        let i_product = b(15);
        let name = if i_product != 0 { self.read_string(slot, &mut ep0, i_product, buf) } else { String::new() };
        let label = if name.is_empty() { format!("{vid:04x}:{pid:04x}") } else { format!("{name} ({vid:04x}:{pid:04x})") };

        // 5) Descritor de configuração: interfaces e endpoints.
        self.control(slot, &mut ep0, 0x80, 6, 0x0200, 0, buf, 9).map_err(|e| self.release_slot(slot, format!("configuracao 9 bytes (slot {slot}): {e}")))?;
        let total = (b(2) as u16 | (b(3) as u16) << 8).min(512);
        self.control(slot, &mut ep0, 0x80, 6, 0x0200, 0, buf, total).map_err(|e| self.release_slot(slot, format!("configuracao {total} bytes (slot {slot}): {e}")))?;
        let config_value = b(5);
        let cfg_bytes: Vec<u8> = (0..total as usize).map(|k| b(k)).collect();
        let mut is_hub = device_class == 9;
        let mut iface: (u8, u8, u8, u8) = (0, 0, 0, 0); // (número, classe, subclasse, protocolo)
        let mut keyboard = None; // (endpoint, tamanho máximo, intervalo, interface)
        let mut midi = None; // (endpoint, tamanho máximo)
        let mut hid_ifaces: Vec<HidIface> = Vec::new();
        let mut i = 0usize;
        while i + 1 < total as usize {
            let (len, kind) = (b(i) as usize, b(i + 1));
            if len == 0 {
                break;
            }
            match kind {
                4 => {
                    iface = (b(i + 2), b(i + 5), b(i + 6), b(i + 7));
                    if iface.1 == 9 {
                        is_hub = true;
                    }
                    if iface.1 == 3 {
                        hid_ifaces.push(HidIface { num: iface.0, report_len: 0, in_ep: None, out_ep: None });
                    }
                }
                // Descritor HID: wDescriptorLength do descritor de relatório (offsets 7-8).
                0x21 => {
                    if let Some(h) = hid_ifaces.last_mut() {
                        h.report_len = b(i + 7) as u16 | (b(i + 8) as u16) << 8;
                    }
                }
                5 => {
                    let (addr, attr) = (b(i + 2), b(i + 3) & 3);
                    let mps = (b(i + 4) as u32 | (b(i + 5) as u32) << 8) & 0x7FF;
                    let is_in = addr & 0x80 != 0;
                    if iface.1 == 3 && attr == 3 {
                        if let Some(h) = hid_ifaces.last_mut() {
                            let ep = Some((addr, mps, b(i + 6)));
                            if is_in && h.in_ep.is_none() {
                                h.in_ep = ep;
                            } else if !is_in && h.out_ep.is_none() {
                                h.out_ep = ep;
                            }
                        }
                    }
                    if (iface.1, iface.2, iface.3) == (3, 1, 1) && is_in && attr == 3 && keyboard.is_none() {
                        keyboard = Some((addr, mps, b(i + 6), iface.0));
                    }
                    if (iface.1, iface.2) == (1, 3) && is_in && attr == 2 && midi.is_none() {
                        midi = Some((addr, mps));
                    }
                }
                _ => {}
            }
            i += len;
        }

        // Isolamento (/rig.cfg `audio_xhci=N`): neste controlador so se configura aparelho de AUDIO; os outros ficam so enderecados.
        let iso = super::usb::ISOLATE_XHCI.load(core::sync::atomic::Ordering::Relaxed);
        if iso >= 0 && self.tag.starts_with(&format!("xhci{iso}@")) && !usb_audio::has_audio(cfg_bytes.as_slice()) {
            super::usb::aviso_t(format!("{place}: ISOLAMENTO: dispositivo {vid:04x}:{pid:04x} ignorado (este controlador esta reservado ao audio)"));
            return Ok(());
        }
        // 6) Ativa a configuração.
        self.control(slot, &mut ep0, 0x00, 9, config_value as u16, 0, 0, 0).map_err(|e| self.release_slot(slot, format!("SET_CONFIGURATION (slot {slot}): {e}")))?;

        let mut audio_info = if super::usb_audio::has_audio(cfg_bytes.as_slice()) { super::usb_audio::describe(&cfg_bytes) } else { Vec::new() };
        if !audio_info.is_empty() {
            // Diagnostico para aparelhos novos: aparece no dmesg e no lsusb (o que serve, o que e recusado e por que).
            match usb_audio::known_device(vid, pid) {
                Some(n) => audio_info.push(format!("audio-diag: {vid:04x}:{pid:04x} = {n}")),
                None => audio_info.push(format!("audio-diag: {vid:04x}:{pid:04x} (aparelho desconhecido; regras genericas UAC2)")),
            }
            audio_info.extend(usb_audio::diagnose(&cfg_bytes));
            for l in audio_info.iter().filter(|l| l.starts_with("audio-diag")) {
                super::usb::log(l.clone());
            }
        } else if vid == 0x1235 {
            super::usb::aviso(format!("audio-diag: {vid:04x}:{pid:04x} Focusrite SEM interface de audio no descritor (modo Easy Start/armazenamento? veja docs/SCARLETT.md)"));
        }
        let mut dev = Device { slot, last_hid_log_us: 0, reports: 0, root_port: loc.root_port, input: None, tx: None, class: None, description: String::new(), audio_info };
        if is_hub {
            dev.description = format!("{place}: hub {label} ({})", speed_name(loc.speed));
            super::usb::log(dev.description.clone());
            self.devices.push(dev);
            return self.setup_hub(slot, &mut ep0, in_ctx, buf, loc, place);
        }
        if let Some(p) = usb_audio::find_playback(&cfg_bytes) {
            let cap = usb_audio::find_capture(&cfg_bytes);
            match self.setup_audio(slot, &mut ep0, in_ctx, &loc, &p, cap.as_ref(), buf) {
                Ok(()) => super::usb::log_t(format!(
                    "audio: saida ativa ({} canais, {} bits, EP {:#04x} {} B, feedback EP {:#04x}), {} Hz; entrada: {}",
                    p.channels,
                    p.bits,
                    p.out_ep,
                    p.out_mps,
                    p.fb_ep,
                    usb_audio::RATE.load(core::sync::atomic::Ordering::Relaxed),
                    match cap {
                        Some(c) => format!("{} canais, EP {:#04x} {} B", c.channels, c.in_ep, c.in_mps),
                        None => String::from("nao achei"),
                    }
                )),
                Err(e) => super::usb::aviso(format!("audio: nao consegui ligar a saida: {e}")),
            }
            usb_audio::PLACE.lock(|pl| *pl = String::from(place));
            // guarda uma copia do estado do anel do endpoint 0 para o reinicio leve (o audio nao usa mais o ep0 daqui em diante)
            let ep0_copy = Ring { base: ep0.base, size: ep0.size, enqueue: ep0.enqueue, cycle: ep0.cycle };
            AUDIO.lock(|a| {
                if let Some(s) = a.as_mut().filter(|s| s.slot == slot && s.db == self.db) {
                    s.ep0 = Some(ep0_copy);
                }
            });
            dev.audio_info.push(format!("audio-diag: taxa em uso {} Hz; taxas aceitas pelo clock: {}", usb_audio::RATE.load(core::sync::atomic::Ordering::Relaxed), usb_audio::rates_text()));
        }
        let is_deck = vid == deck_d6::VID && pid == deck_d6::PID;
        if is_deck && hid_ifaces.iter().any(|h| h.in_ep.is_some()) {
            // O D6 pode ter várias interfaces HID; a de comandos é a que declara a
            // "usage page" 0xFFA0 (primeiros bytes do descritor de relatório: 06 A0 FF).
            let candidates: Vec<usize> = (0..hid_ifaces.len()).filter(|&k| hid_ifaces[k].in_ep.is_some()).collect();
            let mut chosen = candidates[0];
            if candidates.len() > 1 {
                for &k in &candidates {
                    let h = &hid_ifaces[k];
                    let len = h.report_len.clamp(3, 64);
                    if self.control(slot, &mut ep0, 0x81, 6, 0x2200, h.num as u16, buf, len).is_ok()
                        && (b(0), b(1), b(2)) == (0x06, 0xA0, 0xFF)
                    {
                        chosen = k;
                        break;
                    }
                }
            }
            let h = &hid_ifaces[chosen];
            let (in_ep, out_ep, iface_num) = (h.in_ep.unwrap(), h.out_ep, h.num);
            let (input, out) = self.configure_deck(slot, in_ctx, &loc, in_ep, out_ep)?;
            dev.input = Some(input);
            let tx_buf = dma::alloc(deck_d6::PACKET, 64);
            dev.tx = Some(match out {
                Some((dci, ring)) => DeckTx { dci, ring: Some(ring), ep0: None, iface: iface_num, buf: tx_buf, buf_bus: self.bus(tx_buf) },
                None => DeckTx { dci: 0, ring: None, ep0: Some(ep0), iface: iface_num, buf: tx_buf, buf_bus: self.bus(tx_buf) },
            });
            dev.class = Some(Class::Deck);
            dev.description = format!(
                "{place}: Ampligame D6 ({}), HID {} de {}: IN {:#04x} ({} B){}",
                speed_name(loc.speed),
                chosen + 1,
                hid_ifaces.len(),
                in_ep.0,
                in_ep.1,
                match out_ep {
                    Some((a, m, _)) => format!(", OUT {a:#04x} ({m} B)"),
                    None => String::from(", sem OUT: usa SET_REPORT"),
                }
            );
            deck_d6::mark_present();
        } else if let Some((ep, mps, interval, iface_num)) = keyboard {
            self.control(slot, &mut ep0, 0x21, 0x0B, 0, iface_num as u16, 0, 0)?; // SET_PROTOCOL(boot)
            let _ = self.control(slot, &mut ep0, 0x21, 0x0A, 0, iface_num as u16, 0, 0); // SET_IDLE(0)
            dev.input = Some(self.configure_input(slot, in_ctx, &loc, ep, EP_INTERRUPT_IN, mps, interval, 8)?);
            dev.class = Some(Class::Keyboard { last: [0; 8] });
            dev.description = format!("{place}: teclado {label} ({})", speed_name(loc.speed));
        } else if let Some((ep, mps)) = midi {
            let index = usb_midi::register(if name.is_empty() { label.clone() } else { name.clone() });
            dev.input = Some(self.configure_input(slot, in_ctx, &loc, ep, EP_BULK_IN, mps, 0, mps)?);
            dev.class = Some(Class::Midi { index });
            dev.description = format!("{place}: MIDI #{index} {label} ({})", speed_name(loc.speed));
        } else {
            dev.description = format!("{place}: {label} ({}) sem driver ainda", speed_name(loc.speed));
        }
        super::usb::log_t(dev.description.clone());
        for l in &dev.audio_info {
            super::usb::log(l.clone());
        }
        self.devices.push(dev);
        Ok(())
    }

    /// Liga a saida de audio UAC2: define a taxa no clock, cria os endpoints isocronos (dados e
    /// feedback), troca a interface para a alternativa de reproducao e enche o anel.
    fn setup_audio(
        &mut self,
        slot: u32,
        ep0: &mut Ring,
        in_ctx: usize,
        loc: &Location,
        p: &usb_audio::Playback,
        cap: Option<&usb_audio::Capture>,
        buf: usize,
    ) -> Result<(), String> {
        if AUDIO.lock(|a| a.is_some()) {
            return Err(String::from("ja ha uma saida de audio ativa"));
        }
        if self.max_intrs <= AUDIO_IR {
            return Err(format!("o xHCI so tem {} interrupter(s): o audio precisa de {}", self.max_intrs, AUDIO_IR + 1));
        }
        if loc.speed != SPEED_HIGH {
            return Err(format!("so high-speed por enquanto (este e {})", speed_name(loc.speed)));
        }
        // GET_RANGE do clock (CS_SAM_FREQ_CONTROL = 1, bRequest RANGE = 2): as taxas que o aparelho declara. Primeiro 2 bytes
        // (quantas faixas), depois a resposta inteira. So le: nao muda nada no aparelho.
        let idx = ((p.clock as u16) << 8) | p.ac_iface as u16;
        let ranges: Vec<(u32, u32, u32)> = if self.control(slot, ep0, 0xA1, 0x02, 0x0100, idx, buf, 2).is_ok() {
            let n = unsafe { read_volatile(buf as *const u16) } as usize;
            if n == 0 || n > 16 {
                Vec::new()
            } else {
                let len = 2 + 12 * n;
                match self.control(slot, ep0, 0xA1, 0x02, 0x0100, idx, buf, len as u16) {
                    Ok(()) => {
                        let bytes: Vec<u8> = (0..len).map(|i| unsafe { read_volatile((buf + i) as *const u8) }).collect();
                        usb_audio::parse_range(&bytes)
                    }
                    Err(_) => Vec::new(),
                }
            }
        } else {
            Vec::new()
        };
        usb_audio::RATES.lock(|r| *r = ranges.clone());
        super::usb::log(format!("audio-diag: taxas aceitas pelo clock: {}", usb_audio::rates_text()));
        // Taxa: 48 kHz por padrao. SO NO KERNEL-RIG (feature rig_kernel) o arquivo /dados/testes/rig/audio.cfg ("rate=96000")
        // escolhe outra no boot; o kernel normal sempre usa 48 kHz.
        let mut rate: u32 = 48000;
        // pedida em tempo de execucao (rig taxa, op 17) vale nos dois kernels; senao, no kernel-rig, o audio.cfg
        let rt = usb_audio::WANT_RATE.load(core::sync::atomic::Ordering::Relaxed);
        #[cfg(feature = "rig_kernel")]
        let pedida = if rt != 0 { Some(rt) } else { crate::fs::read_file("/dados/testes/rig/audio.cfg").ok().and_then(|d| usb_audio::requested_rate(&String::from_utf8_lossy(&d))) };
        #[cfg(not(feature = "rig_kernel"))]
        let pedida = if rt != 0 { Some(rt) } else { None };
        if let Some(want) = pedida {
            let per_packet = (want as usize).div_ceil(8000);
            let fits = per_packet <= p.out_mps as usize / (p.channels.max(1) as usize * 4) && per_packet <= 32 && cap.map_or(true, |c| per_packet <= c.in_mps as usize / (c.channels.max(1) as usize * 4));
            if (ranges.is_empty() || usb_audio::range_accepts(&ranges, want)) && fits {
                rate = want;
                super::usb::log(format!("audio: taxa {want} Hz pedida (rig taxa ou audio.cfg do kernel-rig) ({per_packet} amostras por pacote de 125 us)"));
            } else {
                super::usb::aviso(format!("audio: taxa {want} Hz pedida mas NAO serve (clock ou tamanho de pacote): ficando em 48000 Hz"));
            }
        }
        for (i, b) in rate.to_le_bytes().iter().enumerate() {
            unsafe { write_volatile((buf + i) as *mut u8, *b) };
        }
        // SET_CUR da frequencia na fonte de clock; GET_CUR para conferir.
        self.control(slot, ep0, 0x21, 0x01, 0x0100, idx, buf, 4).map_err(|e| format!("SET_CUR da taxa: {e}"))?;
        unsafe { core::ptr::write_bytes(buf as *mut u8, 0, 4) };
        self.control(slot, ep0, 0xA1, 0x01, 0x0100, idx, buf, 4).map_err(|e| format!("GET_CUR da taxa: {e}"))?;
        let got = unsafe { read_volatile(buf as *const u32) };
        if got != rate {
            return Err(format!("o aparelho ficou em {got} Hz (pedi {rate})"));
        }
        usb_audio::CLOCK_GOT.store(got, core::sync::atomic::Ordering::Relaxed);
        // CS_CLOCK_VALID_CONTROL (2): o clock travou na taxa? (so leitura; 0xFF = o aparelho nao respondeu)
        unsafe { core::ptr::write_bytes(buf as *mut u8, 0, 4) };
        let valido = match self.control(slot, ep0, 0xA1, 0x01, 0x0200, idx, buf, 1) {
            Ok(()) => (unsafe { read_volatile(buf as *const u8) }) as u32,
            Err(_) => 0xFF,
        };
        usb_audio::CLOCK_VALID.store(valido, core::sync::atomic::Ordering::Relaxed);
        let msg = format!("audio-diag: GET_CUR da taxa {got} Hz; clock valido (CS_CLOCK_VALID) = {}", match valido { 0 => "NAO", 1 => "sim", _ => "sem resposta" });
        if valido == 0 { super::usb::aviso(msg) } else { super::usb::log(msg) }

        // Endpoints isocronos.
        let cs = self.ctx_size;
        unsafe { core::ptr::write_bytes(in_ctx as *mut u8, 0, cs * 33) };
        let out_dci = (p.out_ep as u32 & 0xF) * 2;
        let fb_dci = (p.fb_ep as u32 & 0xF) * 2 + 1;
        let out_ring = Ring::new(AUDIO_OUT_RING, self.dma_off);
        let fb_ring = Ring::new(AUDIO_FB_RING, self.dma_off);
        let (out_bus, fb_bus) = (self.bus(out_ring.base), self.bus(fb_ring.base));
        let w = |off: usize, v: u32| unsafe { write_volatile((in_ctx + off) as *mut u32, v) };
        let ivl = |i: u8| (i as u32).saturating_sub(1).min(15);
        let mut eps = alloc::vec![
            (out_dci, EP_ISOCH_OUT, p.out_mps, p.out_ival, out_bus),
            (fb_dci, EP_ISOCH_IN, p.fb_mps, p.fb_ival, fb_bus),
        ];
        let cap_ring = cap.map(|_| Ring::new(AUDIO_CAP_RING, self.dma_off));
        let cap_dci = cap.map_or(0, |c| (c.in_ep as u32 & 0xF) * 2 + 1);
        if let (Some(c), Some(r)) = (cap, cap_ring.as_ref()) {
            eps.push((cap_dci, EP_ISOCH_IN, c.in_mps, c.in_ival, self.bus(r.base)));
        }
        let mut add = 1u32;
        for (dci, ty, mps, ival, ring_bus) in eps {
            let ep = (dci as usize + 1) * cs;
            w(ep, ivl(ival) << 16);
            w(ep + 4, (ty << 3) | (mps << 16)); // CErr = 0: isocrono nao repete
            w(ep + 8, ring_bus as u32 | 1);
            w(ep + 12, (ring_bus >> 32) as u32);
            w(ep + 16, mps | (mps << 16));
            add |= 1 << dci;
        }
        w(4, add);
        self.write_slot_ctx(in_ctx, loc, 15, None);
        self.command(Trb { param: self.bus(in_ctx), status: 0, control: (TRB_CONFIGURE_EP << 10) | (slot << 24) })
            .map_err(|e| format!("Configure Endpoint: {e}"))?;
        // Alternativa de reproducao (com os endpoints ativos).
        self.control(slot, ep0, 0x01, 0x0B, p.alt as u16, p.iface as u16, 0, 0).map_err(|e| format!("SET_INTERFACE: {e}"))?;
        if let Some(c) = cap {
            self.control(slot, ep0, 0x01, 0x0B, c.alt as u16, c.iface as u16, 0, 0).map_err(|e| format!("SET_INTERFACE da captura: {e}"))?;
        }

        let slot_len = (p.out_mps as usize + 63) & !63;
        let out_buf = dma::alloc(AUDIO_OUT_RING * slot_len, 64);
        let fb_buf = dma::alloc(AUDIO_FB_RING * FB_SLOT, 64);
        let nominal = (((rate as u64) << 16) / 8000) as u32; // u64: rate << 16 estoura u32 acima de 65535 Hz
        // Anel de eventos proprio do audio (interrupter 1): ERSTSZ, ERDP e por ultimo ERSTBA.
        let ev_base = dma::alloc(AUDIO_EVT_RING * 16, 64);
        let erst = dma::alloc(16, 64);
        unsafe {
            write_volatile(erst as *mut u64, ev_base as u64 + self.dma_off);
            write_volatile((erst + 8) as *mut u32, AUDIO_EVT_RING as u32);
        }
        usb_audio::MFINDEX_ADDR.store(self.rt, core::sync::atomic::Ordering::Relaxed); // MFINDEX = rt + 0
        let ir = self.rt + 0x20 + 0x20 * AUDIO_IR as usize;
        w32(ir + 0x08, 1);
        w64(ir + 0x18, ev_base as u64 + self.dma_off);
        w64(ir + 0x10, erst as u64 + self.dma_off);
        let mut a = AudioStream {
            slot,
            db: self.db,
            out_dci,
            out_ring,
            out_bus,
            out_buf,
            out_buf_bus: self.bus(out_buf),
            slot_len,
            mps: p.out_mps as usize,
            channels: p.channels as usize,
            pushed: 0,
            done: 0,
            fb_dci,
            fb_ring,
            fb_bus,
            fb_buf,
            fb_buf_bus: self.bus(fb_buf),
            fb_pushed: 0,
            fb: nominal,
            nominal,
            acc: 0,
            last_feed_us: 0,
            started: false,
            cap: None,
            ev: EventRing { base: ev_base, size: AUDIO_EVT_RING, dequeue: 0, cycle: 1 },
            ir,
            dma_off: self.dma_off,
            lead_max: AUDIO_LEAD_MAX,
            slot_n: [0; AUDIO_OUT_RING],
            cur_slot: 0,
            cur_off: 0,
            cur_active: false,
            ep0: None,
            cbuf: buf,
            clock_idx: idx,
            rate,
            p_alt: (p.iface, p.alt),
            c_alt: cap.map(|c| (c.iface, c.alt)),
            devctx: (unsafe { read_volatile((self.dcbaa + slot as usize * 8) as *const u64) }.wrapping_sub(self.dma_off)) as usize,
            cs,
            snap_n: 0,
        };
        if let (Some(c), Some(ring)) = (cap, cap_ring) {
            let slot_len = (c.in_mps as usize + 63) & !63;
            let buf = dma::alloc(AUDIO_CAP_RING * slot_len, 64);
            a.cap = Some(CapStream {
                dci: cap_dci,
                bus: self.bus(ring.base),
                ring,
                buf,
                buf_bus: self.bus(buf),
                slot_len,
                mps: c.in_mps as usize,
                channels: c.channels as usize,
                pushed: 0,
            });
            usb_audio::CAP_ACTIVE.store(1, core::sync::atomic::Ordering::Relaxed);
            usb_audio::pk_reinicio();
            usb_audio::CAP_CH.store(c.channels as u32, core::sync::atomic::Ordering::Relaxed);
        }
        AUDIO.lock(|x| *x = Some(a));
        usb_audio::RATE.store(rate, core::sync::atomic::Ordering::Relaxed);
        usb_audio::ACTIVE.store(1, core::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    /// Lê um descritor de texto (UTF-16) e devolve só os caracteres ASCII.
    fn read_string(&mut self, slot: u32, ep0: &mut Ring, index: u8, buf: usize) -> String {
        if self.control(slot, ep0, 0x80, 6, 0x0300 | index as u16, 0x0409, buf, 255).is_err() {
            return String::new();
        }
        let b = |i: usize| unsafe { read_volatile((buf + i) as *const u8) };
        let len = (b(0) as usize).min(255);
        let mut s = String::new();
        let mut i = 2;
        while i + 1 < len {
            let c = b(i) as u16 | (b(i + 1) as u16) << 8;
            s.push(if (0x20..0x7F).contains(&c) { c as u8 as char } else { '?' });
            i += 2;
        }
        String::from(s.trim())
    }

    /// Configure Endpoint: cria a fila de um endpoint de entrada e já deixa um
    /// pedido de leitura pendente (a controladora completa quando vierem dados).
    #[allow(clippy::too_many_arguments)]
    fn configure_input(
        &mut self,
        slot: u32,
        in_ctx: usize,
        loc: &Location,
        ep_addr: u8,
        ep_type: u32,
        mps: u32,
        interval: u8,
        buf_len: u32,
    ) -> Result<InputEndpoint, String> {
        let cs = self.ctx_size;
        let dci = (ep_addr as u32 & 0xF) * 2 + 1; // índice do endpoint IN no contexto
        unsafe { core::ptr::write_bytes(in_ctx as *mut u8, 0, cs * 33) };
        let ring = Ring::new(32, self.dma_off);
        let ring_bus = self.bus(ring.base);
        // Intervalo (só para interrupção), em unidades de 125 µs * 2^n.
        let ivl = match (ep_type, loc.speed) {
            (EP_INTERRUPT_IN, SPEED_HIGH | SPEED_SUPER) => (interval as u32).saturating_sub(1).min(15),
            (EP_INTERRUPT_IN, _) => (interval.max(1) as u32 * 8).ilog2().clamp(3, 10),
            _ => 0,
        };
        let w = |off: usize, v: u32| unsafe { write_volatile((in_ctx + off) as *mut u32, v) };
        let ep = (dci as usize + 1) * cs;
        w(4, 1 | (1 << dci));
        // Com audio ativo neste slot, o contexto do slot precisa continuar cobrindo os endpoints dele.
        let entries = if AUDIO.lock(|a| a.as_ref().is_some_and(|s| s.db == self.db && s.slot == slot)) { dci.max(15) } else { dci };
        self.write_slot_ctx(in_ctx, loc, entries, None);
        w(ep, ivl << 16);
        w(ep + 4, (3 << 1) | (ep_type << 3) | (mps << 16));
        w(ep + 8, ring_bus as u32 | 1);
        w(ep + 12, (ring_bus >> 32) as u32);
        let esit = if ep_type == EP_INTERRUPT_IN { mps } else { 0 };
        w(ep + 16, mps | (esit << 16));
        self.command(Trb { param: self.bus(in_ctx), status: 0, control: (TRB_CONFIGURE_EP << 10) | (slot << 24) })?;

        let buf_len = buf_len.max(8);
        let buf = dma::alloc(buf_len as usize, 64);
        let mut input = InputEndpoint { dci, ring, buf, buf_bus: self.bus(buf), len: buf_len };
        input.ring.push(Trb { param: input.buf_bus, status: buf_len, control: (TRB_NORMAL << 10) | TRB_IOC | TRB_ISP });
        self.doorbell(slot, dci);
        Ok(input)
    }

    /// Configure Endpoint para o D6: o endpoint IN (teclas) e, se houver, o OUT
    /// (imagens e comandos), num comando só. Deixa uma leitura pendente no IN.
    fn configure_deck(
        &mut self,
        slot: u32,
        in_ctx: usize,
        loc: &Location,
        in_ep: (u8, u32, u8),
        out_ep: Option<(u8, u32, u8)>,
    ) -> Result<(InputEndpoint, Option<(u32, Ring)>), String> {
        let cs = self.ctx_size;
        unsafe { core::ptr::write_bytes(in_ctx as *mut u8, 0, cs * 33) };
        let w = |off: usize, v: u32| unsafe { write_volatile((in_ctx + off) as *mut u32, v) };
        let ivl = |interval: u8| match loc.speed {
            SPEED_HIGH | SPEED_SUPER => (interval as u32).saturating_sub(1).min(15),
            _ => (interval.max(1) as u32 * 8).ilog2().clamp(3, 10),
        };

        let dci_in = (in_ep.0 as u32 & 0xF) * 2 + 1;
        let in_ring = Ring::new(32, self.dma_off);
        let in_bus = self.bus(in_ring.base);
        let ep = (dci_in as usize + 1) * cs;
        w(ep, ivl(in_ep.2) << 16);
        w(ep + 4, (3 << 1) | (EP_INTERRUPT_IN << 3) | (in_ep.1 << 16));
        w(ep + 8, in_bus as u32 | 1);
        w(ep + 12, (in_bus >> 32) as u32);
        w(ep + 16, in_ep.1 | (in_ep.1 << 16));
        let mut add = 1 | (1 << dci_in);
        let mut entries = dci_in;

        let mut out = None;
        if let Some((addr, mps, interval)) = out_ep {
            let dci_out = (addr as u32 & 0xF) * 2;
            let ring = Ring::new(32, self.dma_off);
            let bus = self.bus(ring.base);
            let ep = (dci_out as usize + 1) * cs;
            w(ep, ivl(interval) << 16);
            w(ep + 4, (3 << 1) | (EP_INTERRUPT_OUT << 3) | (mps << 16));
            w(ep + 8, bus as u32 | 1);
            w(ep + 12, (bus >> 32) as u32);
            w(ep + 16, mps | (mps << 16));
            add |= 1 << dci_out;
            entries = entries.max(dci_out);
            out = Some((dci_out, ring));
        }
        w(4, add);
        self.write_slot_ctx(in_ctx, loc, entries, None);
        self.command(Trb { param: self.bus(in_ctx), status: 0, control: (TRB_CONFIGURE_EP << 10) | (slot << 24) })?;

        let len = deck_d6::PACKET as u32;
        let buf = dma::alloc(len as usize, 64);
        let mut input = InputEndpoint { dci: dci_in, ring: in_ring, buf, buf_bus: self.bus(buf), len };
        input.ring.push(Trb { param: input.buf_bus, status: len, control: (TRB_NORMAL << 10) | TRB_IOC | TRB_ISP });
        self.doorbell(slot, dci_in);
        Ok((input, out))
    }

    /// Envia um relatório (até 512 bytes) ao D6: pelo endpoint OUT, ou por
    /// SET_REPORT no controle se o aparelho não tiver endpoint OUT.
    fn deck_write(&mut self, report: &[u8]) -> Result<(), String> {
        let idx = self
            .devices
            .iter()
            .position(|d| matches!(d.class, Some(Class::Deck)))
            .ok_or_else(|| String::from("sem D6 nesta controladora"))?;
        let slot = self.devices[idx].slot;
        let n = report.len().min(deck_d6::PACKET);
        let (dci, ctrl) = {
            let tx = self.devices[idx].tx.as_mut().ok_or_else(|| String::from("D6 sem canal de escrita"))?;
            for (i, &byte) in report.iter().take(n).enumerate() {
                unsafe { write_volatile((tx.buf + i) as *mut u8, byte) };
            }
            if let Some(ring) = tx.ring.as_mut() {
                ring.push(Trb { param: tx.buf_bus, status: n as u32, control: (TRB_NORMAL << 10) | TRB_IOC });
                (tx.dci, None)
            } else {
                (0, Some((tx.ep0.take(), tx.iface, tx.buf)))
            }
        };
        if let Some((ep0, iface, buf)) = ctrl {
            let mut ep0 = ep0.ok_or_else(|| String::from("endpoint 0 indisponivel"))?;
            // SET_REPORT(Output, id 0): o que o hidapi faz sem endpoint OUT.
            let r = self.control(slot, &mut ep0, 0x21, 0x09, 0x0200, iface as u16, buf, n as u16);
            self.devices[idx].tx.as_mut().unwrap().ep0 = Some(ep0);
            return r;
        }
        ring_doorbell(self.db, slot, dci);
        self.wait_event(EV_TRANSFER, slot, dci).map(|_| ())
    }

    /// Escoa até `max` pacotes da fila de envio do D6. Em caso de erro descarta a
    /// fila (o programa reenvia), para não ficar preso em timeouts repetidos.
    pub fn deck_flush(&mut self, max: usize) {
        if !self.devices.iter().any(|d| matches!(d.class, Some(Class::Deck))) {
            return;
        }
        for _ in 0..max {
            let Some(report) = deck_d6::next_tx() else { break };
            if let Err(e) = self.deck_write(&report) {
                if deck_d6::note_write_error() {
                    super::usb::aviso(format!("D6: erro ao escrever: {e}"));
                }
                deck_d6::drop_tx();
                break;
            }
        }
    }

    /// Hub USB 2.0: avisa a controladora que o slot é um hub, liga cada porta e
    /// enumera o que estiver conectado (recursivo).
    fn setup_hub(
        &mut self,
        slot: u32,
        ep0: &mut Ring,
        in_ctx: usize,
        buf: usize,
        loc: Location,
        place: &str,
    ) -> Result<(), String> {
        if loc.speed == SPEED_SUPER {
            // Um hub USB 3 aparece duas vezes: a metade SuperSpeed (aqui) e a
            // metade USB 2.0 (em outra porta raiz), que é a que usamos.
            return Ok(());
        }
        if loc.depth >= MAX_HUB_DEPTH {
            return Err(String::from("hubs demais em cascata"));
        }
        let b = |i: usize| unsafe { read_volatile((buf + i) as *const u8) };
        // Descritor de hub (classe): número de portas e tempo até a energia estabilizar.
        self.control(slot, ep0, 0xA0, 6, 0x2900, 0, buf, 8)?;
        let ports = b(2) as u32;
        let power_ms = (b(5) as u64 * 2).max(100);
        super::usb::log(format!("{place}: hub com {ports} portas, energia estavel em {power_ms} ms"));

        // Diz à controladora que este slot é um hub com `ports` portas.
        let cs = self.ctx_size;
        unsafe { core::ptr::write_bytes(in_ctx as *mut u8, 0, cs * 33) };
        unsafe { write_volatile((in_ctx + 4) as *mut u32, 1) }; // adicionar: só o slot
        self.write_slot_ctx(in_ctx, &loc, 1, Some(ports));
        self.command(Trb { param: self.bus(in_ctx), status: 0, control: (TRB_CONFIGURE_EP << 10) | (slot << 24) })?;

        // Liga todas as portas e espera a energia estabilizar.
        for p in 1..=ports {
            self.control(slot, ep0, 0x23, 3, 8, p as u16, 0, 0)?; // SET_FEATURE(PORT_POWER)
        }
        timer::delay_us(power_ms * 1000 + 100_000);

        for p in 1..=ports {
            let (status, _) = self.hub_port_status(slot, ep0, p, buf)?;
            if status & 1 == 0 {
                continue; // nada conectado
            }
            // Reset da porta, com novas tentativas (aparelho pode estar iniciando).
            let mut status = 0;
            for attempt in 0..4 {
                if attempt > 0 {
                    timer::delay_us(300_000);
                }
                self.control(slot, ep0, 0x23, 3, 4, p as u16, 0, 0)?; // SET_FEATURE(PORT_RESET)
                let deadline = timer::uptime_us() + 500_000;
                while timer::uptime_us() < deadline {
                    timer::delay_us(10_000);
                    status = self.hub_port_status(slot, ep0, p, buf)?.0;
                    if status & (1 << 4) == 0 {
                        break; // reset terminou
                    }
                }
                let _ = self.control(slot, ep0, 0x23, 1, 20, p as u16, 0, 0); // CLEAR_FEATURE(C_PORT_RESET)
                let _ = self.control(slot, ep0, 0x23, 1, 16, p as u16, 0, 0); // CLEAR_FEATURE(C_PORT_CONNECTION)
                if status & (1 << 1) != 0 || status & 1 == 0 {
                    break; // habilitou (ou foi desconectado)
                }
            }
            let child_place = format!("{place}.{p}");
            if status & (1 << 1) == 0 {
                super::usb::aviso(format!("{child_place}: porta do hub nao habilitou (status {status:#06x})"));
                continue;
            }
            timer::delay_us(20_000);
            let speed = if status & (1 << 9) != 0 {
                SPEED_LOW
            } else if status & (1 << 10) != 0 {
                SPEED_HIGH
            } else {
                SPEED_FULL
            };
            // Full/low-speed atrás de hub high-speed: o hub faz a tradução (TT).
            let tt = if matches!(speed, SPEED_FULL | SPEED_LOW) && loc.speed == SPEED_HIGH {
                Some((slot, p))
            } else {
                loc.tt
            };
            let child = Location {
                root_port: loc.root_port,
                route: loc.route | (p.min(15) << (4 * loc.depth)),
                depth: loc.depth + 1,
                speed,
                tt,
            };
            if let Err(e) = self.attach(child, &child_place) {
                super::usb::aviso(format!("{child_place}: {e}"));
            }
        }
        Ok(())
    }

    /// GET_STATUS de uma porta do hub: (wPortStatus, wPortChange).
    fn hub_port_status(&mut self, slot: u32, ep0: &mut Ring, port: u32, buf: usize) -> Result<(u16, u16), String> {
        self.control(slot, ep0, 0xA3, 0, 0, port as u16, buf, 4)?;
        let b = |i: usize| unsafe { read_volatile((buf + i) as *const u8) } as u16;
        Ok((b(0) | b(1) << 8, b(2) | b(3) << 8))
    }

    pub fn keyboard_count(&self) -> usize {
        self.devices.iter().filter(|d| matches!(d.class, Some(Class::Keyboard { .. }))).count()
    }

    /// Processa eventos pendentes: teclas vão para `key`, MIDI para a fila MIDI.
    pub fn poll(&mut self, key: &mut dyn FnMut(u8)) {
        loop {
            // Primeiro os eventos que chegaram durante uma espera (veja `pending`).
            let ev = if let Some(ev) = self.pending.pop_front() {
                ev
            } else if let Some(ev) = self.evt.pop() {
                self.advance_erdp();
                ev
            } else {
                break;
            };
            if ev.kind() != EV_TRANSFER {
                continue;
            }
            let dci = (ev.control >> 16) & 0x1F;
            let db = self.db;
            let Some(dev) = self
                .devices
                .iter_mut()
                .find(|d| d.slot == ev.slot() && d.input.as_ref().is_some_and(|i| i.dci == dci))
            else {
                continue;
            };
            let input = dev.input.as_mut().unwrap();
            let got = (input.len.saturating_sub(ev.status & 0xFF_FFFF)) as usize;
            let data: Vec<u8> = (0..got).map(|i| unsafe { read_volatile((input.buf + i) as *const u8) }).collect();
            if matches!(ev.cc(), CC_SUCCESS | CC_SHORT_PACKET) {
                match &mut dev.class {
                    Some(Class::Keyboard { last }) => {
                        usb_hid::decode_report(&data, last, key);
                        if data.len() >= 8 {
                            last.copy_from_slice(&data[..8]);
                        }
                    }
                    Some(Class::Midi { index }) => usb_midi::receive(*index, &data),
                    Some(Class::Deck) => {
                        deck_d6::parse_report(&data);
                        dev.reports = dev.reports.wrapping_add(1);
                        // registra (no maximo 5 por segundo) de qual controlador/porta chegou o relatorio HID do D6
                        let now = timer::uptime_us();
                        if now.saturating_sub(dev.last_hid_log_us) > 200_000 {
                            dev.last_hid_log_us = now;
                            super::usb::log_t(format!("{} porta {}: D6 enviou relatorio HID ({} B)", self.tag, dev.root_port, data.len()));
                        }
                    }
                    None => {}
                }
            }
            // Devolve o buffer à fila para o próximo pacote.
            input.ring.push(Trb { param: input.buf_bus, status: input.len, control: (TRB_NORMAL << 10) | TRB_IOC | TRB_ISP });
            ring_doorbell(db, dev.slot, input.dci);
        }
    }
}
