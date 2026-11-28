//! cat externo: mostra um arquivo (padrão: /LEIAME.TXT). O shell também tem um cat interno.
#![no_std]
#![no_main]

use ulib::{args, print, println, read_file};

ulib::entry!(main);

fn main() {
    let path = if args().is_empty() { "/LEIAME.TXT" } else { args() };
    let mut buf = [0u8; 4096];
    match read_file(path, &mut buf) {
        Some(n) => match core::str::from_utf8(&buf[..n]) {
            Ok(text) => print!("{text}"),
            Err(_) => println!("cat: {path}: arquivo binario ({n} bytes)"),
        },
        None => {
            println!("cat: {path}: nao encontrado");
            ulib::exit(1);
        }
    }
}
