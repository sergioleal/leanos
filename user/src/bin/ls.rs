//! ls externo: lista um diretório (padrão: /). O shell também tem um ls interno.
#![no_std]
#![no_main]

use ulib::{args, println, readdir};

ulib::entry!(main);

fn main() {
    let dir = if args().is_empty() { "/" } else { args() };
    let mut buf = [0u8; 2048];
    match readdir(dir, &mut buf) {
        Some(text) => {
            for name in text.lines() {
                println!("{name}");
            }
        }
        None => {
            println!("ls: {dir}: nao encontrado");
            ulib::exit(1);
        }
    }
}
