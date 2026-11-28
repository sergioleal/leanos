//! Mostra um arquivo do cartão SD.
#![no_std]
#![no_main]

use ulib::{print, println, read_file};

ulib::entry!(main);

fn main() {
    let path = "/LEIAME.TXT";
    let mut buf = [0u8; 2048];
    match read_file(path, &mut buf) {
        Some(n) => {
            println!("[cat] {path} ({n} bytes):");
            let text = core::str::from_utf8(&buf[..n]).unwrap_or("<binario>");
            for line in text.lines() {
                print!("[cat]   {line}\n");
            }
        }
        None => println!("[cat] {path}: nao encontrado"),
    }
}
