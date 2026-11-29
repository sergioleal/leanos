//! Teclado USB no "boot protocol": relatórios de 8 bytes
//! [modificadores, reservado, tecla1..tecla6], cada tecla um "usage code" HID.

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

/// Compara o relatório atual com o anterior; cada tecla NOVA vira um caractere.
pub fn decode_report(now: &[u8], before: &[u8; 8], out: &mut dyn FnMut(u8)) {
    if now.len() < 8 {
        return;
    }
    let shift = now[0] & 0x22 != 0; // shift esquerdo (bit 1) ou direito (bit 5)
    let ctrl = now[0] & 0x11 != 0; // ctrl esquerdo (bit 0) ou direito (bit 4)
    for &usage in &now[2..8] {
        if usage == 0 || before[2..8].contains(&usage) {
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
            // Ctrl+letra = código de controle (Ctrl+C = 3, Ctrl+L = 12...).
            0x04..=0x1D if ctrl => Some(usage - 0x04 + 1),
            _ => hid_to_ascii(usage, shift),
        };
        if let Some(c) = c {
            out(c);
        }
    }
}

/// Tabela de layout americano (US). O ABNT2 (ç, acentos) fica para depois.
fn hid_to_ascii(usage: u8, shift: bool) -> Option<u8> {
    const NORMAL: &[u8; 57] = b"\0\0\0\0abcdefghijklmnopqrstuvwxyz1234567890\n\x1b\x08\t -=[]\\#;'`,./";
    const SHIFTED: &[u8; 57] = b"\0\0\0\0ABCDEFGHIJKLMNOPQRSTUVWXYZ!@#$%^&*()\n\x1b\x08\t _+{}|~:\"~<>?";
    let table = if shift { SHIFTED } else { NORMAL };
    let c = *table.get(usage as usize)?;
    (c != 0).then_some(c)
}
