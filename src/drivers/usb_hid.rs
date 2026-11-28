//! Teclado USB no "boot protocol": relatórios de 8 bytes
//! [modificadores, reservado, tecla1..tecla6], cada tecla um "usage code" HID.

pub const KEY_UP: u8 = 0x80;
pub const KEY_DOWN: u8 = 0x81;
pub const KEY_LEFT: u8 = 0x82;
pub const KEY_RIGHT: u8 = 0x83;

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
