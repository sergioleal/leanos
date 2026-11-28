//! Programa "mal-educado": fica num loop sem nunca chamar sleep/yield.
//! Mesmo assim os outros programas continuam rodando, porque o timer
//! interrompe e o escalonador troca de processo (preempção). Com vários
//! cores, várias cópias dele rodam ao mesmo tempo em cores diferentes.
#![no_std]
#![no_main]

use ulib::{cpu, getpid, println, uptime_ms};

ulib::entry!(main);

fn main() {
    let pid = getpid();
    let start = uptime_ms();
    let mut voltas: u64 = 0;
    let mut proximo = start + 1000;
    println!("[spin pid {pid}] vou ocupar a CPU por 4 segundos sem pausa (core {})", cpu());
    loop {
        voltas = core::hint::black_box(voltas + 1);
        if voltas % 256 != 0 {
            continue; // só consulta o relógio de vez em quando
        }
        let agora = uptime_ms();
        if agora >= proximo {
            println!("[spin pid {pid}] {} milhoes de voltas, agora no core {}", voltas / 1_000_000, cpu());
            proximo += 1000;
        }
        if agora - start >= 4000 {
            break;
        }
    }
    println!("[spin pid {pid}] terminei");
}
