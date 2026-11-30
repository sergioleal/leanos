//! ulib::layout: o layout das teclas do D6 que o estúdio exportou, embutido na imagem.
//!
//! O `user/build.rs` lê `LEANOS_DECK_DIR/LAYOUT.TXT` (e os ícones) e gera `PAGES` aqui dentro, de
//! modo que o menu (`home`) não precisa ler nada do cartão. Sem layout, `HAS_LAYOUT` é false e o
//! `home` cai no menu de `registry.rs`.

/// O que uma tecla faz no menu.
#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    /// Abre o programa (caminho em /bin, minúsculas).
    App(&'static str),
    /// Troca de página: nome da página, "prox", "ant" ou o número dela.
    Page(&'static str),
    Reboot,
    Off,
    /// Item ainda sem programa: o menu só avisa.
    Planned,
}

/// Uma tecla do menu (`pos`: 0 = canto superior esquerdo).
#[derive(Clone, Copy)]
pub struct Slot {
    pub pos: usize,
    pub label: &'static str,
    pub action: Action,
    /// JPEG 100x100 já girado 180 graus.
    pub icon: &'static [u8],
}

pub struct Page {
    pub name: &'static str,
    pub slots: &'static [Slot],
}

include!(concat!(env!("OUT_DIR"), "/deck_layout.rs"));
