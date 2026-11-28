//! Lista diretórios do cartão SD.
#![no_std]
#![no_main]

use ulib::{print, println, readdir};

ulib::entry!(main);

fn main() {
    let mut buf = [0u8; 1024];
    for dir in ["/", "/BIN"] {
        match readdir(dir, &mut buf) {
            Some(text) => {
                println!("[ls] {dir}:");
                for name in text.lines() {
                    print!("[ls]   {name}\n");
                }
            }
            None => println!("[ls] {dir}: erro"),
        }
    }
}
