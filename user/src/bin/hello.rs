//! Programa simples: se apresenta algumas vezes, dormindo entre as linhas.
#![no_std]
#![no_main]

use ulib::{println, sleep, getpid, uptime_ms};

ulib::entry!(main);

fn main() {
    let pid = getpid();
    for i in 1..=5 {
        println!("[hello pid {pid}] ola numero {i} (t={} ms)", uptime_ms());
        sleep(700);
    }
    println!("[hello pid {pid}] tchau!");
}
