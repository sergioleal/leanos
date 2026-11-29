//! shot: tira screenshot e grava no cartão SD (SCRnnnnn.BMP, abre direto no Windows).
//!
//! O menu inicial guarda a última tela do aplicativo anterior antes de se desenhar.
//! Este app mostra essa cópia e, ao apertar "Capturar" no D6, grava a CÓPIA no
//! cartão (as mensagens deste app não entram no arquivo).
//! D6: Capturar | Menu. (Sem o D6 ligado: Enter captura e q volta ao menu.)
#![no_std]
#![no_main]

use ulib::app::{self, App};
use ulib::println;

ulib::entry!(main);

const POS_CAPTURE: usize = 0;
const ICONS: [(usize, &[u8]); 1] = [(POS_CAPTURE, ulib::icon!("shot_capture"))];

struct Shot;

impl App for Shot {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn on_start(&mut self) {
        let have = ulib::screen_size();
        if have.is_some() {
            ulib::screen_restore(); // mostra o que será capturado
        }
        println!();
        match have {
            Some((w, h)) => println!(" [screenshot] tela guardada: {w}x{h}. Aperte Capturar no D6 para gravar no cartao."),
            None => println!(" [screenshot] nenhuma tela guardada (volte ao menu e tente de novo)."),
        }
    }
    fn on_char(&mut self, c: u8) {
        // Plano B sem D6: Enter captura.
        if c == b'\n' && !ulib::deck_present() {
            capture();
        }
    }
    fn on_press(&mut self, pos: usize) {
        if pos == POS_CAPTURE {
            capture();
        }
    }
}

fn main() {
    app::run(&mut Shot);
}

fn capture() {
    println!(" [screenshot] gravando no cartao...");
    let mut last = 101;
    let result = ulib::screen_save(|pct| {
        // Mostra o progresso de 25 em 25 %.
        if pct / 25 != last / 25 {
            println!(" [screenshot]   {pct}%");
        }
        last = pct;
    });
    match result {
        Ok(n) => println!(" [screenshot] salvo: SCR{n:05}.BMP (na raiz do cartao)"),
        Err(e) => {
            let mut buf = [0u8; 128];
            let detail = ulib::screen_error(&mut buf);
            println!(" [screenshot] FALHOU: {e} ({detail})");
        }
    }
}
