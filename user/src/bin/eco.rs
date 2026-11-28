//! Lê o teclado e repete na tela. Enter termina a linha; "sair" encerra.
#![no_std]
#![no_main]

use ulib::{getchar, print, println};

ulib::entry!(main);

fn main() {
    println!("[eco] digite no teclado (Enter termina a linha, 'sair' encerra):");
    let mut line = [0u8; 128];
    let mut n = 0;
    print!("> ");
    loop {
        match getchar() {
            b'\n' => {
                let text = core::str::from_utf8(&line[..n]).unwrap_or("?");
                println!();
                println!("[eco] voce digitou: \"{text}\" ({n} letras)");
                if text == "sair" {
                    println!("[eco] tchau!");
                    return;
                }
                n = 0;
                print!("> ");
            }
            0x08 => {
                if n > 0 {
                    n -= 1;
                    print!("\x08");
                }
            }
            c if c >= b' ' && n < line.len() => {
                line[n] = c;
                n += 1;
                print!("{}", c as char);
            }
            _ => {}
        }
    }
}
