//! Tratamento de exceções: decide o que fazer com cada tipo e, se for um
//! erro, mostra uma tela explicando o que aconteceu.

use crate::console;
use crate::println;
use core::arch::asm;

/// Estado da CPU salvo pelo vectors.s. A ordem precisa bater com o assembly.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TrapFrame {
    pub x: [u64; 31],
    pub sp_el0: u64,
    pub elr: u64,
    pub spsr: u64,
    pub esr: u64,
    pub far: u64,
}

const KIND_NAMES: [&str; 16] = [
    "Sync (EL1, SP0)", "IRQ (EL1, SP0)", "FIQ (EL1, SP0)", "SError (EL1, SP0)",
    "Sync (EL1)", "IRQ (EL1)", "FIQ (EL1)", "SError (EL1)",
    "Sync (EL0)", "IRQ (EL0)", "FIQ (EL0)", "SError (EL0)",
    "Sync (EL0 32-bit)", "IRQ (EL0 32-bit)", "FIQ (EL0 32-bit)", "SError (EL0 32-bit)",
];

pub fn init() {
    unsafe extern "C" {
        static exception_vectors: u8;
    }
    let addr = &raw const exception_vectors as u64;
    unsafe { asm!("msr vbar_el1, {}", "isb", in(reg) addr) };
}

pub const FRAME_SIZE: usize = core::mem::size_of::<TrapFrame>();
const _: () = assert!(FRAME_SIZE == 36 * 8);

/// SPSR para entrar numa thread de kernel (EL1h, interrupções ligadas).
pub const SPSR_EL1H: u64 = 0b0101;
/// SPSR para entrar num programa de usuário (EL0t, interrupções ligadas).
pub const SPSR_EL0T: u64 = 0b0000;

pub const EC_SVC64: u64 = 0x15;

impl TrapFrame {
    pub fn ec(&self) -> u64 {
        (self.esr >> 26) & 0x3F
    }
    pub fn from_user(&self) -> bool {
        self.spsr & 0xF == 0
    }
}

/// Ponto de entrada chamado pelo vectors.s. Retorna o frame a restaurar.
#[unsafe(no_mangle)]
extern "C" fn exception_handler(frame: *mut TrapFrame, kind: u64) -> *mut TrapFrame {
    let f = unsafe { &mut *frame };
    match kind {
        // IRQ vinda do kernel (EL1) ou de um programa de usuário (EL0).
        5 | 9 => crate::irq::handle(frame),
        // Sync vinda do EL0: syscall (svc) ou erro do programa.
        8 => crate::syscall::handle_el0_sync(frame),
        // Threads de kernel também usam `svc` para dormir/ceder/sair.
        4 if f.ec() == EC_SVC64 => crate::syscall::dispatch(frame),
        _ => fatal(f, kind),
    }
}

/// Descreve o motivo de uma exceção em uma linha (para matar processos).
pub fn describe(frame: &TrapFrame) -> (&'static str, &'static str) {
    let ec = frame.ec();
    let detail = if matches!(ec, 0x20 | 0x21 | 0x24 | 0x25) { fault_name(frame.esr & 0x3F) } else { "" };
    (ec_name(ec), detail)
}

/// Mostra a "tela azul" do RustOS e trava.
pub fn fatal(frame: &TrapFrame, kind: u64) -> ! {
    console::force_unlock();
    console::set_fg(0xFF, 0x60, 0x60);
    println!();
    println!("*** EXCECAO NAO TRATADA: {} ***", KIND_NAMES[(kind & 15) as usize]);
    console::set_fg(0xE0, 0xE0, 0xE0);
    let ec = (frame.esr >> 26) & 0x3F;
    let iss = frame.esr & 0x1FF_FFFF;
    println!("Motivo : {} (EC={:#04x}, ISS={:#x})", ec_name(ec), ec, iss);
    if matches!(ec, 0x20 | 0x21 | 0x24 | 0x25) {
        let what = if ec >= 0x24 && iss & (1 << 6) != 0 { "escrita" } else { "leitura" };
        println!("Detalhe: {} durante {} em {:#x}", fault_name(iss & 0x3F), what, frame.far);
    }
    println!("ELR    : {:#018x}  (instrucao que falhou)", frame.elr);
    println!("SPSR   : {:#018x}  SP_EL0: {:#x}", frame.spsr, frame.sp_el0);
    // 3 colunas x 11 linhas cabe até em telas de 80 colunas.
    for row in 0..11 {
        for col in 0..3 {
            let i = row + col * 11;
            if i < 31 {
                crate::print!("x{:<2} {:016x}   ", i, frame.x[i]);
            }
        }
        println!();
    }
    crate::arch::halt();
}

fn ec_name(ec: u64) -> &'static str {
    match ec {
        0x00 => "instrucao desconhecida/invalida",
        0x01 => "WFI/WFE interceptado",
        0x07 => "uso de FP/SIMD bloqueado",
        0x0E => "estado de execucao ilegal",
        0x15 => "syscall (SVC)",
        0x18 => "acesso a registrador de sistema bloqueado",
        0x20 => "falha ao buscar instrucao (EL0)",
        0x21 => "falha ao buscar instrucao (EL1)",
        0x22 => "PC desalinhado",
        0x24 => "falha de acesso a dados (EL0)",
        0x25 => "falha de acesso a dados (EL1)",
        0x26 => "pilha (SP) desalinhada",
        0x2F => "SError (erro assincrono do barramento)",
        0x3C => "breakpoint (BRK)",
        _ => "outro",
    }
}

fn fault_name(fsc: u64) -> &'static str {
    match fsc {
        0x00..=0x03 => "endereco fora do espaco fisico",
        0x04..=0x07 => "pagina nao mapeada (translation fault)",
        0x08..=0x0B => "access flag",
        0x0C..=0x0F => "sem permissao",
        0x10 => "erro externo do barramento",
        0x21 => "acesso desalinhado",
        _ => "outro",
    }
}
