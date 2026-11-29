//! home: o menu inicial do LeanOS, o primeiro programa que roda no boot.
//!
//! O D6 mostra os aplicativos disponíveis; apertar uma tecla abre o aplicativo, que
//! passa a mostrar no D6 os comandos dele, e toda tela tem uma tecla "Menu" que volta
//! para cá. A navegação entre aplicativos é pelo D6 ou pelo teclado, sempre os dois
//! (a tecla do D6 em hexadecimal: 1-5 abrem, E reinicia, F desliga).
//!
//! Antes de desenhar o menu, ele guarda uma cópia da última tela do aplicativo que
//! acabou de fechar: é a imagem que o app de screenshot captura.
#![no_std]
#![no_main]

use ulib::app::{self, Deck};
use ulib::registry::{AppInfo, APPS, ICON_OFF, ICON_REBOOT, POS_OFF, POS_REBOOT};
use ulib::{print, println};

ulib::entry!(main);

fn send_icons() {
    ulib::deck_brightness(app::BRIGHTNESS);
    ulib::deck_clear();
    for app in &APPS {
        ulib::deck_image(app.pos, app.icon);
    }
    ulib::deck_image(POS_REBOOT, ICON_REBOOT);
    ulib::deck_image(POS_OFF, ICON_OFF);
    ulib::deck_commit();
}

fn draw(deck: bool, msg: &str) {
    print!("\x0c");
    println!();
    println!(" LeanOS - menu inicial");
    println!(" ------------------------------------------------------------");
    println!();
    println!(" Escolha um aplicativo nas teclas do D6:");
    println!();
    for app in &APPS {
        println!("   {:<22} tecla {:X} (linha {}, coluna {})", app.name, app.pos + 1, app.pos / 5 + 1, app.pos % 5 + 1);
    }
    println!();
    println!("   {:<22} tecla {:X}  (aperte duas vezes)", "Reiniciar", POS_REBOOT + 1);
    println!("   {:<22} tecla {:X}  (aperte duas vezes)", "Desligar", POS_OFF + 1);
    println!();
    println!(" Teclado (tecla do D6 em hexa): 1-6 abre, E reinicia, F desliga.");
    if deck {
        println!(" D6: conectado");
    } else {
        println!(" D6: ausente (ligue-o numa porta USB).");
    }
    let mut buf = [0u8; 512];
    let midi = ulib::midi_list(&mut buf).lines().count();
    println!(" Dispositivos MIDI: {midi}");
    println!();
    if !msg.is_empty() {
        println!(" {msg}");
    }
}

/// Abre o aplicativo e espera ele terminar.
fn launch(app: &AppInfo) -> bool {
    let Some(pid) = ulib::spawn(app.path, "") else { return false };
    ulib::wait(pid);
    true
}

fn main() {
    // Guarda a última tela do aplicativo anterior (ou do boot) antes de desenhar o menu.
    ulib::screen_snapshot();
    let mut deck = Deck::new();
    let mut msg: &str = "";
    // Reiniciar/desligar pedem confirmação: (posição, instante do primeiro toque).
    let mut confirm: Option<(usize, u64)> = None;
    draw(false, msg);
    loop {
        let now = ulib::uptime_ms();
        // Liga/desliga do D6: reenvia os ícones e redesenha.
        let mut redraw = deck.tick(send_icons).is_some();
        if let Some((_, t)) = confirm {
            if now.saturating_sub(t) > 4000 {
                confirm = None;
                msg = "";
                redraw = true;
            }
        }

        // Toda ação vira uma posição do D6; o teclado vale sempre, com ou sem o D6.
        let mut pressed_pos: Option<usize> = deck.press();
        if let Some(c) = ulib::try_getchar() {
            // Uma tecla por posição, em hexadecimal (1-9, A-F = teclas 1-15): assim
            // "15" não precisa de dois toques e o "1" não dispara antes da hora.
            pressed_pos = match (c as char).to_digit(16) {
                Some(d) if d >= 1 => Some(d as usize - 1),
                _ => pressed_pos,
            };
        }

        if let Some(pos) = pressed_pos {
            if let Some(app) = APPS.iter().find(|a| a.pos == pos) {
                confirm = None;
                if launch(app) {
                    if !app.keeps_screen {
                        ulib::screen_snapshot();
                    }
                    msg = "";
                } else {
                    msg = "Nao foi possivel abrir o aplicativo.";
                }
                // O aplicativo trocou as teclas do D6: o menu reenvia as dele.
                deck.invalidate();
                redraw = true;
            } else if pos == POS_REBOOT || pos == POS_OFF {
                if confirm.map(|(p, _)| p) == Some(pos) {
                    // O estado dos apps vai para o cartão (/STATE) e volta depois do boot.
                    ulib::state::persist_all();
                    if pos == POS_REBOOT {
                        ulib::reboot();
                    } else {
                        ulib::poweroff();
                    }
                }
                confirm = Some((pos, now));
                msg = if pos == POS_REBOOT { "Aperte Reiniciar de novo para confirmar." } else { "Aperte Desligar de novo para confirmar." };
                redraw = true;
            }
        }

        if redraw {
            draw(deck.ready(), msg);
        } else if pressed_pos.is_none() {
            ulib::sleep(10);
        }
    }
}
