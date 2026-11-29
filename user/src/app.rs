//! ulib::app: o esqueleto comum dos aplicativos comandados pelo D6.
//!
//! Todo app faz o mesmo: descarta toques que sobraram do menu, a cada segundo confere se
//! o D6 está ligado (e, quando liga, envia os ícones dele), trata a tecla "Menu" e, sem
//! o D6, aceita `q` como plano B para voltar. Isso mora aqui; o app só diz quais ícones
//! mostrar e o que cada tecla faz:
//!
//! ```ignore
//! const ICONS: [(usize, &[u8]); 2] = [(0, ulib::icon!("shot_capture")), (14, app::ICON_MENU)];
//! let mut deck = app::Deck::new();
//! loop {
//!     deck.tick(|| app::show_icons(&ICONS));
//!     if let Some(c) = ulib::try_getchar() { if Deck::is_quit(c) { break; } }
//!     if let Some(pos) = deck.press() { if pos == 14 { break; } }
//! }
//! deck.finish();
//! ```

use crate::{
    deck_brightness, deck_clear, deck_commit, deck_event, deck_image, deck_pending, deck_present,
    sleep, uptime_ms,
};

/// Inclui um ícone de `user/ui_assets/<nome>.jpg` (JPEG 100x100 já girado 180 graus).
#[macro_export]
macro_rules! icon {
    ($name:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui_assets/", $name, ".jpg"))
    };
}

/// Brilho padrão das teclas do D6 (%).
pub const BRIGHTNESS: u8 = 80;

/// Ícone padrão da tecla "Menu" (a posição fica a cargo de cada app).
pub const ICON_MENU: &[u8] = icon!("home");

/// Intervalo entre as conferências de presença do D6.
const CHECK_MS: u64 = 1000;

/// Apaga as teclas, envia `icons` (posição, JPEG) e confirma.
pub fn show_icons(icons: &[(usize, &[u8])]) {
    deck_brightness(BRIGHTNESS);
    deck_clear();
    for &(pos, jpeg) in icons {
        deck_image(pos, jpeg);
    }
    deck_commit();
}

/// Estado do D6 dentro de um app.
pub struct Deck {
    ready: bool,
    last_check: u64,
}

impl Deck {
    /// Começa a sessão: descarta toques que sobraram do menu ou de outro app.
    pub fn new() -> Self {
        while deck_event().is_some() {}
        Self { ready: false, last_check: 0 }
    }

    /// D6 ligado e com os ícones deste app já enviados?
    pub fn ready(&self) -> bool {
        self.ready
    }

    /// Chame a cada volta do laço principal. De segundo em segundo confere o D6; quando
    /// ele aparece, chama `send` (que deve enviar os ícones). Retorna `Some(true)` na
    /// conexão e `Some(false)` na desconexão (útil para redesenhar a tela), senão `None`.
    pub fn tick(&mut self, send: impl FnOnce()) -> Option<bool> {
        let now = uptime_ms();
        if now.saturating_sub(self.last_check) < CHECK_MS && self.last_check != 0 {
            return None;
        }
        self.last_check = now.max(1);
        let present = deck_present();
        if present && !self.ready {
            send();
            self.ready = true;
            Some(true)
        } else if !present && self.ready {
            self.ready = false;
            Some(false)
        } else {
            None
        }
    }

    /// Faz `tick` reenviar os ícones já na próxima volta (o app trocou as teclas).
    pub fn invalidate(&mut self) {
        self.ready = false;
        self.last_check = 0;
        while deck_event().is_some() {}
    }

    /// Próxima tecla APERTADA (posição 0-14). Os eventos de soltar são ignorados.
    pub fn press(&self) -> Option<usize> {
        match deck_event() {
            Some((pos, true)) => Some(pos),
            _ => None,
        }
    }

    /// Plano B: `q` volta ao menu, mas só quando não há D6 (senão o app ficaria sem saída
    /// pelo teclado e pelo D6 ao mesmo tempo; a regra do sistema é navegar pelo D6).
    pub fn is_quit(c: u8) -> bool {
        matches!(c, b'q' | b'Q') && !deck_present()
    }

    /// Fecha a sessão: apaga as teclas e espera o kernel mandar tudo ao aparelho.
    pub fn finish(self) {
        if !self.ready {
            return;
        }
        deck_clear();
        deck_commit();
        for _ in 0..100 {
            if deck_pending() == 0 {
                break;
            }
            sleep(20);
        }
    }
}
