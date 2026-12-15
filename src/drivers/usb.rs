//! USB: encontra as controladoras xHCI da placa (por PCIe ou endereço fixo),
//! configura os dispositivos e mantém uma thread que lê os teclados.

use super::{pci, xhci::Xhci};
use crate::sync::SpinLock;
use crate::{board, input, task};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::read_volatile;

static CONTROLLERS: SpinLock<Vec<Xhci>> = SpinLock::new(Vec::new());

/// Evento ou diagnostico NORMAL: so no log do kernel (`dmesg`, e o arquivo dmesg*.txt que os roteiros gravam), fora da tela.
pub fn log(msg: String) {
    crate::console::log_only(format_args!("USB        : {msg}\n"));
}

/// ERRO/aviso que exige acao: uma linha na TELA (e no log).
pub fn aviso(msg: String) {
    crate::println!("USB        : {msg}");
}

/// Como `aviso`, com o instante do kernel em ms.
pub fn aviso_t(msg: String) {
    crate::println!("USB        : [{} ms] {msg}", crate::arch::timer::uptime_us() / 1000);
}

/// Como `log`, com o instante do kernel em ms (`[1234 ms]`): eventos de porta/enumeracao, para `rig portas` ordenar e medir
/// o tempo relativo a partir do `dmesg`.
pub fn log_t(msg: String) {
    crate::console::log_only(format_args!("USB        : [{} ms] {msg}\n", crate::arch::timer::uptime_us() / 1000));
}

/// Politica de ISOLAMENTO (docs/AUDIO.md §14): indice do controlador xHCI reservado ao audio (`audio_xhci=N` em `/rig.cfg`);
/// nele so se configura aparelho de AUDIO (os demais ficam enderecados, sem driver). -1 = sem reserva.
pub static ISOLATE_XHCI: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1);


/// A controladora USB do RP1 (Pi 5/500) é uma Synopsys DWC3. Além dos
/// registradores xHCI padrão, ela tem registradores "globais" próprios a
/// partir de 0xC100; o GSNPSID identifica o bloco. Só lemos, para diagnóstico.
/// Retorna false se o bloco não responde.
fn dwc3_check(base: usize) -> bool {
    const GCTL: usize = 0xC110;
    const GSNPSID: usize = 0xC120; // identificação: 0x5533xxxx = DWC3 ("U3")
    let r = |off: usize| unsafe { read_volatile((base + off) as *const u32) };
    let id = r(GSNPSID);
    if id >> 16 != 0x5533 {
        aviso(format!("DWC3 em {base:#x}: nao responde (id {id:#010x})"));
        return false;
    }
    log(format!("DWC3 em {base:#x}: id {id:#010x}, GCTL {:#x}", r(GCTL)));
    true
}

/// Pi 5/500: reseta e configura o PCIe e o RP1 antes de usar o USB dele.
#[cfg(not(any(feature = "board_qemu", feature = "board_virt")))]
fn bring_up_southbridge() -> bool {
    match super::pcie_brcm::init_rp1() {
        Ok(msg) => {
            log(msg);
            super::pcie_brcm::enable_usb_vbus();
            log(String::from("VBUS das portas USB externas ligado (GPIO42/43 do RP1 = vbus1)"));
            true
        }
        Err(e) => {
            aviso(format!("PCIe do RP1 falhou: {e}"));
            false
        }
    }
}

#[cfg(any(feature = "board_qemu", feature = "board_virt"))]
fn bring_up_southbridge() -> bool {
    true
}

/// Inicializa as controladoras e os dispositivos (mensagens vão direto para a tela).
pub fn init() {
    if !board::XHCI_FIXED.is_empty() && !bring_up_southbridge() {
        return;
    }
    let mut bases: Vec<usize> = board::XHCI_FIXED.to_vec();
    for d in pci::scan() {
        if d.class == pci::CLASS_XHCI {
            match pci::enable_bar0(&d) {
                Some(bar) => {
                    log(format!("PCIe {:02x}:{:02x}.{} xHCI {:04x}:{:04x}", d.bus, d.dev, d.func, d.vendor, d.device));
                    bases.push(bar);
                }
                None => log(format!("PCIe {:02x}:{:02x}.{}: sem BAR utilizavel", d.bus, d.dev, d.func)),
            }
        }
    }
    if bases.is_empty() {
        log(String::from("nenhuma controladora nesta placa"));
        return;
    }
    // /rig.cfg (raiz do cartao): `audio_xhci=N` reserva o controlador N ao audio
    if let Ok(d) = crate::fs::read_file("/rig.cfg") {
        let text = alloc::string::String::from_utf8_lossy(&d).into_owned();
        if let Some(n) = text.lines().map(str::trim).filter(|l| !l.starts_with('#')).find_map(|l| l.strip_prefix("audio_xhci=")).and_then(|v| v.trim().parse::<i32>().ok()) {
            ISOLATE_XHCI.store(n, core::sync::atomic::Ordering::Relaxed);
            log(format!("isolamento: o controlador xhci{n} fica reservado ao audio (/rig.cfg)"));
        }
    }
    for base in bases {
        if board::XHCI_DWC3 && !dwc3_check(base) {
            continue;
        }
        // Tenta cada deslocamento de DMA possível até a controladora responder.
        for &off in board::DMA_OFFSETS {
            match Xhci::new(base, off) {
                Ok(mut x) => {
                    x.tag = format!("xhci{}@{base:#x}", CONTROLLERS.lock(|c| c.len()));
                    x.scan_ports();
                    // Estado bruto de cada porta: mostra o que o hardware enxerga,
                    // mesmo quando nenhum dispositivo foi encontrado.
                    log(format!("portas (PORTSC):{}", x.port_summary()));
                    CONTROLLERS.lock(|c| c.push(x));
                    break;
                }
                Err(e) => log(format!("xHCI em {base:#x}: {e}")),
            }
        }
    }
}

pub fn keyboard_count() -> usize {
    CONTROLLERS.lock(|c| c.iter().map(|x| x.keyboard_count()).sum())
}

/// Lista dos dispositivos USB (para o comando `lsusb`).
pub fn device_list() -> String {
    CONTROLLERS.lock(|c| {
        let mut s = String::new();
        for (i, x) in c.iter().enumerate() {
            for d in &x.devices {
                s.push_str(&format!("usb{i} {}{}\n", d.description, if d.description.contains("D6") { format!(" [relatorios HID: {}, erros de escrita: {}]", d.reports, super::deck_d6::write_errors()) } else { String::new() }));
                for l in &d.audio_info {
                    s.push_str(l);
                    s.push('\n');
                }
            }
            // estado atual de cada porta fisica deste controlador (para `rig portas`)
            s.push_str(&format!("usb{i} {} portas: {}\n", x.tag, x.port_table()));
        }
        if s.is_empty() {
            s.push_str("nenhum dispositivo USB\n");
        }
        s
    })
}

/// A thread USB precisa rodar? Sim se há controladora (ela varre as portas atrás de
/// dispositivos novos) ou o D6.
pub fn has_input_devices() -> bool {
    !CONTROLLERS.lock(|c| c.is_empty()) || super::deck_d6::present()
}

/// Thread de kernel: olha os teclados a cada 5 ms e põe as teclas na fila.
pub extern "C" fn poll_thread(_: usize) {
    task::spawn_kernel("audio", audio_thread, 0);
    loop {
        let restart_kind = super::usb_audio::RESTART_REQ.swap(0, core::sync::atomic::Ordering::Relaxed); // 1 = reset da porta, 2 = reinicio leve
        let restart = restart_kind != 0;
        let t_req = crate::arch::timer::uptime_us();
        if restart {
            super::xhci::audio_hold(true); // a thread de audio solta a trava AUDIO enquanto reiniciamos
        }
        CONTROLLERS.lock(|c| {
            for x in c.iter_mut() {
                // pedido do `rig soak_inicios`: reinicia o fluxo de audio (reset real da porta + enumeracao de novo)
                if restart && x.has_audio_stream() {
                    let t0 = crate::arch::timer::uptime_us();
                    super::usb_audio::RESTART_WAIT_US.store((t0 - t_req) as u32, core::sync::atomic::Ordering::Relaxed);
                    match if restart_kind == 1 { x.restart_audio() } else { x.restart_audio_light() } {
                        Ok(()) => {
                            super::usb_audio::RESTART_OK.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                        }
                        Err(e) => {
                            super::usb_audio::RESTART_FAIL.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                            aviso_t(format!("audio: reinicio do fluxo FALHOU: {e}"));
                        }
                    }
                    super::usb_audio::RESTART_MS.store(((crate::arch::timer::uptime_us() - t0) / 1000) as u32, core::sync::atomic::Ordering::Relaxed);
                }
                x.poll(&mut |ch| input::push(ch));
                // Dispositivos conectados ou removidos depois do boot.
                x.scan_tick(crate::arch::timer::uptime_us());
                // Imagens e comandos do D6: poucos pacotes por vez, para não
                // segurar a trava (e as interrupções) por muito tempo.
                x.deck_flush(8);
            }
        });
        if restart {
            super::xhci::audio_hold(false);
        }
        #[cfg(feature = "demo_deck")]
        super::deck_d6::demo_flush();
        super::deck_d6::keepalive_tick(crate::arch::timer::uptime_us());
        // Repetição automática das teclas seguradas (o teclado só avisa quando aperta/solta).
        super::usb_hid::repeat_tick(crate::arch::timer::uptime_us(), &mut |ch| input::push(ch));
        task::ksleep(5);
    }
}

/// Thread de audio: serve o anel de eventos do audio e alimenta a saida. No modo normal acorda a cada
/// ~10 ms; no modo de baixa latencia (`usb_audio::set_latency`) roda sem dormir num core reservado
/// (cores 2 e 3 so rodam threads "rt"), cedendo a vez a cada volta ociosa.
pub extern "C" fn audio_thread(_: usize) {
    let mut pinned = false;
    super::usb_audio::THREAD_T0.store(crate::arch::timer::counter().max(1), core::sync::atomic::Ordering::Relaxed);
    // medida do round trip dentro desta thread (docs/AUDIO.md §16); so age quando `audio_soak::start` a liga
    let mut soak = super::audio_soak::SoakEngine::new();
    #[cfg(feature = "rigk_fake")]
    let mut fake = crate::rigk::Fake::new();
    loop {
        // sincronia 2->3 (bracos H/H2): o pedido de `set_latency` e aplicado AQUI, entre duas voltas, de uma vez
        super::usb_audio::sync_aplica();
        // So gira se ha um fluxo de audio ativo: sem Quantum nao ha o que servir e o core fica livre.
        let low = super::usb_audio::low_latency() && super::usb_audio::ACTIVE.load(core::sync::atomic::Ordering::Relaxed) != 0;
        if low != pinned {
            // Baixa latencia: a thread e FIXADA no core 3, exclusivo dela (nada mais e escalonado la), e gira em laco ocupado SEM
            // entrar no escalonador (sem kyield: o laco antigo martelava a trava global do escalonador). docs/AUDIO.md §15.
            if low {
                {
                    // marco 1: a thread viu `low`; marco 9: o ultimo sono do modo normal (para medir quanto o ksleep atrasou a partida)
                    let sono = super::usb_audio::SONO_T.load(core::sync::atomic::Ordering::Relaxed);
                    super::usb_audio::partida_marca(9, 0);
                    if sono != 0 {
                        super::usb_audio::PARTIDA_T[9].store(sono, core::sync::atomic::Ordering::Relaxed);
                    }
                    let agora = crate::arch::timer::counter();
                    let f = crate::arch::timer::frequency().max(1);
                    super::usb_audio::partida_marca(1, (agora.saturating_sub(sono) as u128 * 1_000_000 / f as u128) as u32);
                }
                task::kpin_audio(true);
                super::usb_audio::partida_marca(2, 0);
                // ja no core 3 (a thread so e escalonada la): sem tick, o core nao entra mais no tratador de IRQ nem espera a trava do escalonador
                if crate::arch::core_id() == 3 && !super::usb_audio::keep_tick() {
                    crate::arch::timer::tick_off();
                }
            } else {
                if crate::arch::core_id() == 3 {
                    crate::arch::timer::tick_on(); // antes de soltar o core: ele volta a escalonar normalmente
                }
                task::kpin_audio(false);
            }
            pinned = low;
        }
        if low {
            super::usb_audio::partida_marca(3, 0);
        }
        let did = super::xhci::audio_service();
        #[cfg(feature = "rigk_fake")]
        fake.tick();
        if low {
            super::usb_audio::partida_marca(8, did as u32);
            if pinned {
                super::usb_audio::sync_pronto_out();
            }
            super::usb_audio::ping_resp();
            soak.tick();
            if !did {
                core::hint::spin_loop();
            }
        } else {
            super::usb_audio::SONO_T.store(crate::arch::timer::counter(), core::sync::atomic::Ordering::Relaxed);
            task::ksleep(5);
        }
    }
}
