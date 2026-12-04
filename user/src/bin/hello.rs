//! Programa simples: se apresenta algumas vezes, dormindo entre as linhas.
#![no_std]
#![no_main]

use ulib::{println, sleep, getpid, uptime_ms};

ulib::entry!(main);

fn main() {
    let pid = getpid();
    // `hello passo texto...`: publica UM passo do plano de testes (ulib::passo) e sai; serve para testar o mudo no QEMU.
    if let Some(t) = ulib::args().trim().strip_prefix("passo") {
        ulib::passo(t.trim());
        println!("[hello] esta linha deve sumir no modo mudo");
        return;
    }
    for i in 1..=5 {
        println!("[hello pid {pid}] ola numero {i} (t={} ms)", uptime_ms());
        sleep(700);
    }
    println!("[hello pid {pid}] tchau!");
}
