//! home: o menu inicial do LeanOS, o primeiro programa que roda no boot.
//!
//! O D6 mostra os aplicativos disponíveis; apertar uma tecla abre o aplicativo, que
//! passa a mostrar no D6 os comandos dele, e toda tela tem uma tecla "Menu" que volta
//! para cá. A navegação entre aplicativos é pelo D6 ou pelo teclado, sempre os dois
//! (a tecla do D6 em hexadecimal: 1-9 e A-F).
//!
//! As teclas e páginas vêm do layout que o estúdio D6 exportou e que o build embutiu na imagem
//! (`ulib::layout`); sem layout, vale o menu de `ulib::registry` (um app por tecla, uma página).
//! Só aparece e só abre o que está numa tecla: o que ficou de fora não é nem gravado.
//!
//! Antes de desenhar o menu, ele guarda uma cópia da última tela do aplicativo que
//! acabou de fechar: é a imagem que o app de screenshot captura.
#![no_std]
#![no_main]

use ulib::app::{self, Deck};
use ulib::layout::{self, Action, Slot};
use ulib::registry::{APPS, ICON_OFF, ICON_REBOOT, POS_OFF, POS_REBOOT};
use ulib::util::starts_with_ci;
use ulib::{print, println};

ulib::entry!(main);

const KEYS: usize = 15;

/// Quantas páginas o menu tem (o menu padrão tem uma).
fn page_count() -> usize {
    if layout::HAS_LAYOUT { layout::PAGES.len().max(1) } else { 1 }
}

fn page_name(page: usize) -> &'static str {
    if layout::HAS_LAYOUT { layout::PAGES.get(page).map_or("Menu", |p| p.name) } else { "Menu" }
}

/// As teclas de uma página, por posição.
fn page_slots(page: usize) -> [Option<Slot>; KEYS] {
    let mut out = [None; KEYS];
    if layout::HAS_LAYOUT {
        if let Some(p) = layout::PAGES.get(page) {
            for s in p.slots.iter().filter(|s| s.pos < KEYS) {
                out[s.pos] = Some(*s);
            }
        }
        return out;
    }
    // Menu padrão: os apps do registro, mais Reiniciar e Desligar.
    for a in APPS.iter().filter(|a| a.pos < KEYS) {
        out[a.pos] = Some(Slot { pos: a.pos, label: a.name, action: Action::App(a.path), icon: a.icon });
    }
    out[POS_REBOOT] = Some(Slot { pos: POS_REBOOT, label: "Reiniciar", action: Action::Reboot, icon: ICON_REBOOT });
    out[POS_OFF] = Some(Slot { pos: POS_OFF, label: "Desligar", action: Action::Off, icon: ICON_OFF });
    out
}

/// Índice da página a que um destino ("Musica", "prox", "ant", "2") se refere.
fn resolve_page(cur: usize, target: &str) -> usize {
    let n = page_count();
    let t = target.trim();
    if starts_with_ci(t, "prox") || t.eq_ignore_ascii_case("next") {
        return (cur + 1) % n;
    }
    if starts_with_ci(t, "ant") || t.eq_ignore_ascii_case("prev") {
        return (cur + n - 1) % n;
    }
    if layout::HAS_LAYOUT {
        if let Some(i) = layout::PAGES.iter().position(|p| p.name.eq_ignore_ascii_case(t)) {
            return i;
        }
    }
    let mut num = 0usize;
    for c in t.bytes().filter(u8::is_ascii_digit) {
        num = num * 10 + (c - b'0') as usize;
    }
    if num >= 1 { (num - 1) % n } else { cur }
}

fn send_icons(page: usize) {
    ulib::deck_brightness(app::BRIGHTNESS);
    ulib::deck_clear();
    for s in page_slots(page).iter().flatten() {
        ulib::deck_image(s.pos, s.icon);
    }
    ulib::deck_commit();
}

fn draw(page: usize, deck: bool, msg: &str) {
    print!("\x0c");
    println!();
    if page_count() > 1 {
        println!(" LeanOS - menu inicial   (pagina {}/{}: {})", page + 1, page_count(), page_name(page));
    } else {
        println!(" LeanOS - menu inicial");
    }
    println!(" ------------------------------------------------------------");
    println!();
    println!(" Escolha nas teclas do D6:");
    println!();
    for s in page_slots(page).iter().flatten() {
        let note = match s.action {
            Action::App(_) => "",
            Action::Page(_) => "  (outra pagina)",
            Action::Reboot | Action::Off => "  (aperte duas vezes)",
            Action::Planned => "  (em breve)",
        };
        println!("   {:<22} tecla {:X} (linha {}, coluna {}){note}", s.label, s.pos + 1, s.pos / 5 + 1, s.pos % 5 + 1);
    }
    println!();
    println!(" Teclado: F1-F12 e S-F1..S-F3 = teclas 1-15 do D6 (ou o hexa 1-9, A-F).");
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

/// O app de screenshot não troca a cópia da tela guardada ao fechar (senão a próxima
/// captura pegaria a tela dele mesmo): é o `keeps_screen` do registro.
fn keeps_screen(path: &str) -> bool {
    APPS.iter().any(|a| a.path.eq_ignore_ascii_case(path) && a.keeps_screen)
}

/// Abre o aplicativo e espera ele terminar.
fn launch(path: &str) -> bool {
    let Some(pid) = ulib::spawn(path, "") else { return false };
    ulib::wait(pid);
    true
}

fn main() {
    // Guarda a última tela do aplicativo anterior (ou do boot) antes de desenhar o menu.
    ulib::screen_snapshot();
    let mut deck = Deck::new();
    let mut page = 0usize;
    let mut msg: &str = "";
    // Reiniciar/desligar pedem confirmação: (posição, instante do primeiro toque).
    let mut confirm: Option<(usize, u64)> = None;
    draw(page, false, msg);
    loop {
        let now = ulib::uptime_ms();
        // Liga/desliga do D6: reenvia os ícones e redesenha.
        let mut redraw = deck.tick(|| send_icons(page)).is_some();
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
            // F1..F15 = teclas 1-15 do D6 (como nos apps).
            if let Some(pos) = app::fkey_pos(c) {
                pressed_pos = Some(pos);
            }
            // Uma tecla por posição, em hexadecimal (1-9, A-F = teclas 1-15): assim
            // "15" não precisa de dois toques e o "1" não dispara antes da hora.
            pressed_pos = match (c as char).to_digit(16) {
                Some(d) if d >= 1 => Some(d as usize - 1),
                _ => pressed_pos,
            };
        }

        if let Some(slot) = pressed_pos.and_then(|pos| page_slots(page).get(pos).copied().flatten()) {
            let pos = slot.pos;
            match slot.action {
                Action::App(path) => {
                    confirm = None;
                    if launch(path) {
                        if !keeps_screen(path) {
                            ulib::screen_snapshot();
                        }
                        msg = "";
                    } else {
                        msg = "Nao foi possivel abrir o aplicativo.";
                    }
                    // O aplicativo trocou as teclas do D6: o menu reenvia as dele.
                    deck.invalidate();
                    redraw = true;
                }
                Action::Page(target) => {
                    confirm = None;
                    msg = "";
                    page = resolve_page(page, target);
                    deck.invalidate();
                    redraw = true;
                }
                Action::Reboot | Action::Off => {
                    if confirm.map(|(p, _)| p) == Some(pos) {
                        // O estado dos apps vai para o cartão (/STATE) e volta depois do boot.
                        ulib::state::persist_all();
                        if slot.action == Action::Reboot {
                            ulib::reboot();
                        } else {
                            ulib::poweroff();
                        }
                    }
                    confirm = Some((pos, now));
                    msg = if slot.action == Action::Reboot { "Aperte Reiniciar de novo para confirmar." } else { "Aperte Desligar de novo para confirmar." };
                    redraw = true;
                }
                Action::Planned => {
                    confirm = None;
                    msg = "Ainda nao disponivel.";
                    redraw = true;
                }
            }
        }

        if redraw {
            draw(page, deck.ready(), msg);
        } else if pressed_pos.is_none() {
            ulib::sleep(10);
        }
    }
}
