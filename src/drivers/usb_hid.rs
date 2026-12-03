//! Teclado USB no "boot protocol": relatórios de 8 bytes
//! [modificadores, reservado, tecla1..tecla6], cada tecla um "usage code" HID.
//!
//! O teclado só manda um relatório quando o estado MUDA (apertou/soltou); quem segura uma tecla não
//! recebe nada de novo. Por isso a repetição automática é nossa: depois de `REPEAT_DELAY_US` segurando,
//! a tecla se repete a cada `REPEAT_INTERVAL_US` (`repeat_tick`, chamado pela thread do USB).
//! Caps Lock é um estado nosso (sem o LED: acendê-lo exigiria um SET_REPORT ao teclado).

use crate::sync::SpinLock;
use core::sync::atomic::{AtomicBool, Ordering};

pub const KEY_UP: u8 = 0x80;
pub const KEY_DOWN: u8 = 0x81;
pub const KEY_LEFT: u8 = 0x82;
pub const KEY_RIGHT: u8 = 0x83;
pub const KEY_HOME: u8 = 0x84;
pub const KEY_END: u8 = 0x85;
pub const KEY_PGUP: u8 = 0x86;
pub const KEY_PGDN: u8 = 0x87;
pub const KEY_DEL: u8 = 0x88;
pub const KEY_INS: u8 = 0x89;
/// F1..F12 = 0x90..0x9B; F13..F15 (e Shift+F1..F3, para teclados sem F13-F15) = 0x9C..0x9E.
/// Cada F corresponde à tecla de mesmo número do D6 (veja `ulib::app::fkey_pos`).
pub const KEY_F1: u8 = 0x90;

/// Atraso até a primeira repetição e intervalo entre as seguintes (30 por segundo).
pub const REPEAT_DELAY_US: u64 = 500_000;
pub const REPEAT_INTERVAL_US: u64 = 33_000;

/// Caps Lock ligado? (inverte maiúsculas das letras; não mexe em números e símbolos).
static CAPS: AtomicBool = AtomicBool::new(false);

/// Quais caracteres se repetem ao segurar: texto, Backspace, Tab, Enter e as setas/Home/End/PgUp/PgDn/Del.
/// F1..F15, Esc e Insert NÃO repetem (cada F é uma tecla do D6: repetir abriria/fecharia telas).
fn repete(c: u8) -> bool {
    matches!(c, 0x08 | 0x09 | 0x0A | 0x20..=0x7E | 0x80..=0x88)
}

/// Estado da repetição automática: a tecla (usage HID) que está segura, o caractere que ela gera e
/// quando é a próxima repetição. `usage == 0` = nada repetindo.
#[derive(Clone, Copy)]
pub struct Repeat {
    usage: u8,
    c: u8,
    next_us: u64,
}

impl Repeat {
    pub const fn new() -> Self {
        Repeat { usage: 0, c: 0, next_us: 0 }
    }

    /// Chega um relatório: `keys` = teclas seguradas agora; `pressed` = (usage, caractere) da tecla NOVA
    /// que gerou caractere, se houve. Tecla nova assume a repetição (como num teclado normal); soltar a que
    /// repetia a cancela.
    pub fn on_report(&mut self, now_us: u64, keys: &[u8], pressed: Option<(u8, u8)>) {
        match pressed {
            Some((usage, c)) if repete(c) => *self = Repeat { usage, c, next_us: now_us + REPEAT_DELAY_US },
            Some(_) => self.usage = 0,
            None if self.usage != 0 && !keys.contains(&self.usage) => self.usage = 0,
            None => {}
        }
    }

    /// Passa o tempo: devolve o caractere a repetir agora, se for a hora.
    pub fn tick(&mut self, now_us: u64) -> Option<u8> {
        if self.usage == 0 || now_us < self.next_us {
            return None;
        }
        // Se o laço atrasou muito (ex.: tela cheia de log), não solta uma rajada para "recuperar".
        self.next_us = if now_us > self.next_us + 4 * REPEAT_INTERVAL_US {
            now_us + REPEAT_INTERVAL_US
        } else {
            self.next_us + REPEAT_INTERVAL_US
        };
        Some(self.c)
    }
}

static REPEAT: SpinLock<Repeat> = SpinLock::new(Repeat::new());

/// Chamada periodicamente (a cada poucos ms) pela thread do USB: emite as repetições devidas.
pub fn repeat_tick(now_us: u64, out: &mut dyn FnMut(u8)) {
    if let Some(c) = REPEAT.lock(|r| r.tick(now_us)) {
        out(c);
    }
}

/// Compara o relatório atual com o anterior; cada tecla NOVA vira um caractere.
pub fn decode_report(now: &[u8], before: &[u8; 8], out: &mut dyn FnMut(u8)) {
    if now.len() < 8 {
        return;
    }
    let shift = now[0] & 0x22 != 0; // shift esquerdo (bit 1) ou direito (bit 5)
    let ctrl = now[0] & 0x11 != 0; // ctrl esquerdo (bit 0) ou direito (bit 4)
    let mut pressed: Option<(u8, u8)> = None;
    for &usage in &now[2..8] {
        if usage == 0 || before[2..8].contains(&usage) {
            continue;
        }
        if usage == 0x39 {
            // Caps Lock: alterna a cada toque.
            CAPS.fetch_xor(true, Ordering::Relaxed);
            continue;
        }
        let c = match usage {
            // Setas viram códigos acima de 0x7F (não existem em ASCII).
            0x52 => Some(KEY_UP),
            0x51 => Some(KEY_DOWN),
            0x50 => Some(KEY_LEFT),
            0x4F => Some(KEY_RIGHT),
            0x4A => Some(KEY_HOME),
            0x4D => Some(KEY_END),
            0x4B => Some(KEY_PGUP),
            0x4E => Some(KEY_PGDN),
            0x4C => Some(KEY_DEL),
            0x49 => Some(KEY_INS),
            // Shift+F1..F3 = teclas 13-15 do D6 (quase nenhum teclado tem F13-F15).
            0x3A..=0x3C if shift => Some(KEY_F1 + 12 + (usage - 0x3A)),
            0x3A..=0x45 => Some(KEY_F1 + (usage - 0x3A)),  // F1..F12
            0x68..=0x6A => Some(KEY_F1 + 12 + (usage - 0x68)), // F13..F15
            // Ctrl+\ (tecla da contrabarra) = 0x1C: mata o programa em primeiro plano (veja input.rs).
            0x31 if ctrl => Some(0x1C),
            // Ctrl+letra = código de controle (Ctrl+C = 3, Ctrl+L = 12...).
            0x04..=0x1D if ctrl => Some(usage - 0x04 + 1),
            // Letras: Caps Lock inverte o efeito do Shift.
            0x04..=0x1D => hid_to_ascii(usage, shift ^ CAPS.load(Ordering::Relaxed)),
            _ => hid_to_ascii(usage, shift),
        };
        if let Some(c) = c {
            out(c);
            pressed = Some((usage, c));
        }
    }
    let agora = crate::arch::timer::uptime_us();
    REPEAT.lock(|r| r.on_report(agora, &now[2..8], pressed));
}

/// Tabela de layout americano (US). O ABNT2 (ç, acentos) fica para depois.
fn hid_to_ascii(usage: u8, shift: bool) -> Option<u8> {
    const NORMAL: &[u8; 57] = b"\0\0\0\0abcdefghijklmnopqrstuvwxyz1234567890\n\x1b\x08\t -=[]\\#;'`,./";
    const SHIFTED: &[u8; 57] = b"\0\0\0\0ABCDEFGHIJKLMNOPQRSTUVWXYZ!@#$%^&*()\n\x1b\x08\t _+{}|~:\"~<>?";
    let table = if shift { SHIFTED } else { NORMAL };
    let c = *table.get(usage as usize)?;
    (c != 0).then_some(c)
}
