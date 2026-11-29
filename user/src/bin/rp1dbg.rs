//! rp1dbg: ferramenta de diagnóstico do hardware do RP1 (Pi 500), para fazer a Ethernet funcionar.
//!
//! Digite comandos no teclado (hexadecimal, sem 0x): `r ENDERECO [palavras]` lê registradores de 32
//! bits; `w ENDERECO VALOR` escreve; `gem` mostra os registradores da GEM (Ethernet); `eth` abre a
//! placa de rede e mostra o diagnóstico do driver; `sair` volta ao menu. Endereços são os da CPU: o
//! RP1 começa em 1f00000000 (relógios em 1f00018000, GEM em 1f00100000, USB em 1f00200000).
//!
//! CUIDADO: ler um bloco com o relógio desligado pode travar ou derrubar o sistema (o aviso é
//! impresso antes), e escrever um valor errado pode derrubar o USB (teclado). Não está no menu: é
//! para quem arrasta o app no estúdio de propósito.
#![no_std]
#![no_main]

use ulib::app::{self, App};
use ulib::net::{sys_info, sys_open, sys_peek, sys_poke};
use ulib::text::Text;
use ulib::{print, println};

ulib::entry!(main);

struct Dbg {
    line: Text<80>,
    quit: bool,
}

fn hex(s: &str) -> Option<u64> {
    u64::from_str_radix(s.trim_start_matches("0x"), 16).ok()
}

impl Dbg {
    fn prompt(&self) {
        print!("rp1> ");
    }

    fn read(&self, addr: u64, words: u64) {
        let words = words.clamp(1, 64);
        println!("[ler {addr:010x}, {words} palavra(s)]");
        let mut a = addr & !3;
        let mut left = words;
        while left > 0 {
            let n = left.min(4);
            print!("{a:010x}:");
            for i in 0..n {
                match sys_peek(a + i * 4) {
                    Some(v) => print!(" {v:08x}"),
                    None => print!(" ????????"),
                }
            }
            println!();
            a += n * 4;
            left -= n;
        }
    }

    fn run(&mut self, cmd: &str) {
        let mut it = cmd.split_whitespace();
        match it.next() {
            Some("r") => match it.next().and_then(hex) {
                Some(a) => self.read(a, it.next().and_then(hex).unwrap_or(4)),
                None => println!("uso: r ENDERECO [palavras]"),
            },
            Some("w") => match (it.next().and_then(hex), it.next().and_then(hex)) {
                (Some(a), Some(v)) => {
                    println!("[escrever {v:08x} em {a:010x}: {}]", if sys_poke(a, v as u32) { "ok" } else { "recusado" });
                }
                _ => println!("uso: w ENDERECO VALOR"),
            },
            Some("gem") => {
                println!("[GEM: avisos: se travar aqui, o relogio da Ethernet do RP1 esta desligado]");
                self.read(0x1F_0010_00FC, 1); // MID
                self.read(0x1F_0010_0000, 16); // NCR..., ISR, IMR, MAN
                self.read(0x1F_0010_0280, 8); // DCFG1..
            }
            Some("eth") => {
                if !sys_open() {
                    println!("sem placa de rede (ou em uso por outro programa)");
                } else {
                    let mut buf = [0u8; 512];
                    let n = sys_info(&mut buf).unwrap_or(0);
                    for l in core::str::from_utf8(&buf[..n]).unwrap_or("").lines() {
                        println!("  {l}");
                    }
                }
            }
            Some("sair") => self.quit = true,
            Some(_) | None => println!("comandos: r END [n] | w END VAL | gem | eth | sair"),
        }
    }
}

impl App for Dbg {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &[]
    }
    fn text_input(&self) -> bool {
        true // todas as teclas são texto; o D6 (Menu) e o comando `sair` voltam ao menu
    }
    fn wants_exit(&self) -> bool {
        self.quit
    }
    fn on_start(&mut self) {
        app::header("rp1dbg - diagnostico do RP1", "comandos: r END [n] | w END VAL | gem | eth | sair   (enderecos em hexa)");
        self.prompt();
    }
    fn on_char(&mut self, c: u8) {
        match c {
            b'\n' | b'\r' => {
                println!();
                let cmd = Text::<80>::from_str(self.line.as_str());
                self.line.clear();
                self.run(cmd.as_str());
                if !self.quit {
                    self.prompt();
                }
            }
            0x08 | 0x7F => {
                if self.line.pop() {
                    print!("\x08 \x08");
                }
            }
            0x20..=0x7E => {
                let one = [c];
                let s = core::str::from_utf8(&one).unwrap_or("");
                self.line.push_str(s);
                print!("{s}");
            }
            _ => {}
        }
    }
}

fn main() {
    app::run(&mut Dbg { line: Text::new(), quit: false });
}
