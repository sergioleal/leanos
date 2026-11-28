//! Programa que tenta ler a memória do kernel. A MMU bloqueia (a página do
//! kernel é só para EL1) e o kernel mata apenas este processo.
#![no_std]
#![no_main]

use ulib::{getpid, println, sleep};

ulib::entry!(main);

fn main() {
    sleep(1500);
    println!("[crash pid {}] vou tentar ler a memoria do kernel em 0x80000...", getpid());
    let v = unsafe { core::ptr::read_volatile(0x80000 as *const u32) };
    println!("[crash pid {}] li {v:#x} (isto NAO deveria aparecer!)", getpid());
}
