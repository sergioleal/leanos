//! shot: tira screenshot e grava no cartão SD (SCRnnnnn.BMP, abre direto no Windows).
//!
//! O menu inicial guarda a última tela do aplicativo anterior antes de se desenhar.
//! Este app mostra essa cópia e, ao apertar "Capturar" no D6, grava a CÓPIA no
//! cartão (as mensagens deste app não entram no arquivo).
//! D6: Capturar | Menu. (Sem o D6 ligado: Enter captura e q volta ao menu.)
#![no_std]
#![no_main]

use ulib::println;

ulib::entry!(main);

const ICON_CAPTURE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/shot_capture.jpg"));
const ICON_MENU: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/home.jpg"));

const POS_CAPTURE: usize = 0;
const POS_MENU: usize = 14;

fn send_icons() {
    ulib::deck_brightness(80);
    ulib::deck_clear();
    ulib::deck_image(POS_CAPTURE, ICON_CAPTURE);
    ulib::deck_image(POS_MENU, ICON_MENU);
    ulib::deck_commit();
}

fn main() {
    while ulib::deck_event().is_some() {} // descarta toques que sobraram do menu
    let have = ulib::screen_size();
    if have.is_some() {
        ulib::screen_restore(); // mostra o que será capturado
    }
    println!();
    match have {
        Some((w, h)) => println!(" [screenshot] tela guardada: {w}x{h}. Aperte Capturar no D6 para gravar no cartao."),
        None => println!(" [screenshot] nenhuma tela guardada (volte ao menu e tente de novo)."),
    }

    let mut deck_ready = false;
    let mut last_check = 0u64;
    loop {
        let now = ulib::uptime_ms();
        if now.saturating_sub(last_check) >= 1000 || last_check == 0 {
            last_check = now.max(1);
            let present = ulib::deck_present();
            if present && !deck_ready {
                send_icons();
                deck_ready = true;
            } else if !present {
                deck_ready = false;
            }
        }
        let mut idle = true;
        if let Some(c) = ulib::try_getchar() {
            idle = false;
            if !ulib::deck_present() {
                // Plano B sem D6: Enter captura, q volta ao menu.
                if c == b'\n' {
                    capture();
                } else if c == b'q' || c == b'Q' {
                    break;
                }
            }
        }
        if let Some((pos, pressed)) = ulib::deck_event() {
            idle = false;
            if pressed {
                match pos {
                    POS_CAPTURE => capture(),
                    POS_MENU => break,
                    _ => {}
                }
            }
        }
        if idle {
            ulib::sleep(10);
        }
    }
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
