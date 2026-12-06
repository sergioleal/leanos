//! Modulo do plugin de exemplo `irbuf`: so o ponto de entrada, o alocador do host e o tratador de panico.
#![no_std]
#![no_main]

use plg_irbuf::IrBufPlugin;

#[global_allocator]
static ALLOC: lops::HostAlloc = lops::HostAlloc;

/// Panico num plugin: derruba o processo de audio (excecao), nunca o kernel.
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { core::arch::asm!("udf #0", options(noreturn)) }
}

lops::export_plugin!(IrBufPlugin);
