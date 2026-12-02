//! ulib::app: o framework comum dos aplicativos comandados pelo D6.
//!
//! O app implementa o trait [`App`] (ícones, o que fazer com teclas e a cada volta) e chama
//! [`run`]; o framework cuida do resto: descartar toques que sobraram do menu, conferir o D6
//! a cada segundo (enviando os ícones quando liga), a tecla Menu (padrão: posição 14), o
//! a tecla `q` do teclado (volta ao menu), o sleep quando ocioso e o fechamento das teclas ao sair.
//!
//! ```ignore
//! struct Meu;
//! impl ulib::app::App for Meu {
//!     fn icons(&self) -> &[(usize, &'static [u8])] { &[(0, ulib::icon!("meu_icone"))] }
//!     fn on_press(&mut self, pos: usize) { /* tecla do D6 apertada */ }
//! }
//! fn main() { ulib::app::run(&mut Meu); }
//! ```
//!
//! Os pedaços ([`Deck`], [`show_icons`]) também podem ser usados soltos, por apps com laço
//! próprio (como o `home`).

use crate::state::{self, StateReader, StateWriter};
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

/// Tecla F do teclado -> posição da tecla do D6 com o mesmo número: F1..F12 = teclas 1-12
/// (posições 0-11); F13..F15, ou Shift+F1..F3, = teclas 13-15 (posições 12-14). Assim todo app
/// funciona igual com o D6 e só com o teclado: o framework entrega as duas coisas em `on_press`.
/// (O teclado manda F1 = 0x90 ... F15 = 0x9E.)
pub fn fkey_pos(c: u8) -> Option<usize> {
    (0x90..=0x9E).contains(&c).then(|| (c - 0x90) as usize)
}

/// Rótulo da tecla do D6 / F-tecla em texto: "F1".."F12" e "S-F1".."S-F3" (as teclas 13-15).
pub fn fkey_name(pos: usize) -> &'static str {
    const NAMES: [&str; 15] = [
        "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "S-F1", "S-F2", "S-F3",
    ];
    NAMES.get(pos).copied().unwrap_or("?")
}

/// Tecla padrão do Menu (canto inferior direito do D6, 0 = canto superior esquerdo).
pub const MENU_POS: usize = 14;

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

    /// No teclado, `q` volta ao menu (vale com ou sem D6).
    pub fn is_quit(c: u8) -> bool {
        matches!(c, b'q' | b'Q')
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

/// Aplicativo comandado pelo D6. Só `icons` é obrigatório.
pub trait App {
    /// Ícones deste app (posição, JPEG), sem o do Menu.
    fn icons(&self) -> &[(usize, &'static [u8])];
    /// Tecla que volta ao menu. O padrão é [`MENU_POS`]; mude só se o layout exigir.
    fn menu_pos(&self) -> usize {
        MENU_POS
    }
    /// Ícone do Menu (`None` se o app já inclui o dele em `icons`).
    fn menu_icon(&self) -> Option<&'static [u8]> {
        Some(ICON_MENU)
    }
    /// Pausa (ms) quando nada aconteceu numa volta.
    fn idle_ms(&self) -> u64 {
        10
    }
    /// Chamado uma vez, antes do laço (desenhe a tela inicial).
    fn on_start(&mut self) {}
    /// O D6 foi ligado (`true`) ou desligado (`false`).
    fn on_deck(&mut self, _connected: bool) {}
    /// Tecla do teclado (o `q` e as F-teclas, que o framework converte em `on_press`, não chegam aqui).
    fn on_char(&mut self, _c: u8) {}
    /// Tecla do D6 apertada, ou a F-tecla de mesmo número (a do Menu já foi tratada pelo framework).
    fn on_press(&mut self, _pos: usize) {}
    /// Trabalho periódico, a cada volta. Retorne `true` se fez algo (então não dorme).
    fn on_tick(&mut self) -> bool {
        false
    }
    /// O app está lendo texto digitado (um nome, por exemplo)? Então o `q` NÃO volta ao menu.
    fn text_input(&self) -> bool {
        false
    }
    /// O app pediu para sair (por exemplo, a tecla F10).
    fn wants_exit(&self) -> bool {
        false
    }
    /// Versão do formato do estado (veja `ulib::state`). 0 = este app não guarda estado.
    fn state_version(&self) -> u32 {
        0
    }
    /// Grava o estado (cursor, textos, listas...). Chamado ao sair, para a próxima abertura.
    fn save_state(&self, _w: &mut StateWriter) {}
    /// Restaura o estado gravado. Chamado antes de `on_start`, só se houver um estado válido
    /// desta versão; leia na mesma ordem de `save_state` e valide o que ler.
    fn load_state(&mut self, _r: &mut StateReader) {}
    /// Chamado ao sair, antes de apagar as teclas. Não apague a tela: o screenshot usa.
    fn on_exit(&mut self) {}
}

fn send_app_icons(app: &impl App) {
    deck_brightness(BRIGHTNESS);
    deck_clear();
    for &(pos, jpeg) in app.icons() {
        deck_image(pos, jpeg);
    }
    if let Some(jpeg) = app.menu_icon() {
        deck_image(app.menu_pos(), jpeg);
    }
    deck_commit();
}

// ---------------------------------------------------------------------------------------------------------------
// Autoteste: `<app> teste <arquivo> [gfx]` roda o app sem ninguém por ~4 s, mede e grava o resultado no arquivo
// (linhas `OK nome`, `FALHA nome: motivo`, `INFO nome: valor`, o formato de docs/TESTES.md) e sai com o número de
// falhas. Os apps podem acrescentar as suas verificações com `selftest_check` / `selftest_info`. Não lê nem grava
// o estado do app (não atrapalha o uso normal).
// ---------------------------------------------------------------------------------------------------------------

struct TestLog {
    len: usize,
    fails: u32,
    buf: [u8; 2048],
}
struct TestCell(core::cell::UnsafeCell<TestLog>);
// Só a thread principal do app escreve (as verificações são feitas em on_tick/on_exit).
unsafe impl Sync for TestCell {}
static TEST: TestCell = TestCell(core::cell::UnsafeCell::new(TestLog { len: 0, fails: 0, buf: [0; 2048] }));
static TESTING: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// O app está rodando em modo de autoteste?
pub fn selftest_active() -> bool {
    TESTING.load(core::sync::atomic::Ordering::Relaxed)
}

fn test_push(line: core::fmt::Arguments) {
    use core::fmt::Write;
    struct W<'a>(&'a mut TestLog);
    impl Write for W<'_> {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let n = s.len().min(self.0.buf.len() - self.0.len);
            self.0.buf[self.0.len..self.0.len + n].copy_from_slice(&s.as_bytes()[..n]);
            self.0.len += n;
            Ok(())
        }
    }
    let log = unsafe { &mut *TEST.0.get() };
    let _ = W(log).write_fmt(line);
    let _ = W(log).write_str("
");
}

/// Uma verificação do app: `OK nome` ou `FALHA nome: detalhe` (a falha muda o código de saída).
pub fn selftest_check(name: &str, ok: bool, detail: core::fmt::Arguments) {
    if ok {
        test_push(format_args!("OK {name}"));
    } else {
        unsafe { (*TEST.0.get()).fails += 1 };
        test_push(format_args!("FALHA {name}: {detail}"));
    }
}

/// Uma medida do app: `INFO nome: valor`.
pub fn selftest_info(name: &str, value: core::fmt::Arguments) {
    test_push(format_args!("INFO {name}: {value}"));
}

/// Nome do arquivo de resultado do autoteste (2º argumento), se o app foi chamado com `teste`.
pub fn selftest_file() -> Option<&'static str> {
    let mut it = crate::args().split_whitespace();
    (it.next() == Some("teste")).then(|| it.next()).flatten()
}

/// Duração padrão do autoteste (ms); `ms=N` na linha de comando troca.
const SELFTEST_MS: u64 = 4000;

#[path = "gfxsuite.rs"]
mod gfxsuite;
#[path = "memsuite.rs"]
mod memsuite;

/// Roda o app até apertarem Menu no D6 (ou `q` no teclado).
pub fn run(app: &mut impl App) {
    // `<app> suite <pasta>`: roteiro de testes da sessão gfx (veja gfxsuite.rs); não abre o app.
    let mut words = crate::args().split_whitespace();
    match words.next() {
        Some("suite") => {
            if let Some(dir) = words.next() {
                gfxsuite::run(dir);
            }
        }
        Some("memsuite") => {
            if let Some(dir) = words.next() {
                memsuite::run(dir);
            }
        }
        _ => {}
    }
    let test_file = selftest_file();
    let want_gfx = crate::args().split_whitespace().any(|w| w == "gfx");
    let test_ms = crate::args()
        .split_whitespace()
        .find_map(|w| w.strip_prefix("ms="))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(SELFTEST_MS);
    if test_file.is_some() {
        TESTING.store(true, core::sync::atomic::Ordering::Relaxed);
    }
    let mut deck = Deck::new();
    let version = if test_file.is_some() { 0 } else { app.state_version() };
    let t_start = uptime_ms();
    let mut busy_ticks: u32 = 0;
    if version != 0 {
        state::load(version, |r| app.load_state(r));
    }
    app.on_start();
    loop {
        if let Some(connected) = deck.tick(|| send_app_icons(&*app)) {
            app.on_deck(connected);
        }
        let mut busy = false;
        if let Some(c) = crate::try_getchar() {
            busy = true;
            if let Some(pos) = fkey_pos(c) {
                // F-tecla = tecla do D6 de mesmo número (mesmo tratamento do D6, abaixo).
                if pos == app.menu_pos() {
                    break;
                }
                app.on_press(pos);
            } else if Deck::is_quit(c) && !app.text_input() {
                break;
            } else {
                app.on_char(c);
            }
        }
        if let Some(pos) = deck.press() {
            busy = true;
            if pos == app.menu_pos() {
                break;
            }
            app.on_press(pos);
        }
        let tick_busy = app.on_tick();
        busy |= tick_busy;
        if test_file.is_some() {
            busy_ticks += tick_busy as u32;
            if uptime_ms().saturating_sub(t_start) >= test_ms {
                break;
            }
        }
        if app.wants_exit() {
            break;
        }
        if !busy {
            sleep(app.idle_ms());
        }
    }
    app.on_exit();
    if version != 0 {
        state::save(version, |w| app.save_state(w));
    }
    deck.finish();
    if let Some(path) = test_file {
        finish_selftest(path, want_gfx, uptime_ms().saturating_sub(t_start), busy_ticks);
    }
}

/// Fecha o autoteste: confere o que é comum a todos os apps, grava o arquivo e sai com o número de falhas.
fn finish_selftest(path: &str, want_gfx: bool, ms: u64, busy_ticks: u32) -> ! {
    selftest_check("rodou", busy_ticks > 0, format_args!("nenhuma volta ocupada em {ms} ms (app travado?)"));
    selftest_info("voltas", format_args!("{} em {} ms ({} por segundo)", busy_ticks, ms, busy_ticks as u64 * 1000 / ms.max(1)));
    match crate::gfx::opened_size() {
        Some((w, h)) => {
            selftest_info("tela", format_args!("{w}x{h}"));
            selftest_check("tela_plausivel", w >= 640 && h >= 480, format_args!("{w}x{h} e pequena demais"));
        }
        None => {
            if want_gfx {
                selftest_check("modo_grafico", false, format_args!("o app nao entrou em modo grafico"));
            }
        }
    }
    if let Some(s) = crate::stats::read() {
        selftest_info("ram_livre", format_args!("{} KiB de {} KiB (threads {})", s.ram_free_kib, s.ram_total_kib, s.threads));
    }
    let log = unsafe { &*TEST.0.get() };
    crate::fs::write(path, &log.buf[..log.len]);
    if let Ok(t) = core::str::from_utf8(&log.buf[..log.len]) {
        crate::print!("{t}"); // também na tela/UART (útil quando o cartão não deixa gravar)
    }
    crate::exit(log.fails as i64)
}

/// Rótulo da tecla do D6 em hexadecimal (1-9, A-F para as posições 0-14): um caractere só,
/// como o teclado do plano B. Use nos textos de ajuda: `println!("Menu: tecla {}", key_label(MENU_POS))`.
pub fn key_label(pos: usize) -> char {
    char::from_digit(pos as u32 + 1, 16).map(|c| c.to_ascii_uppercase()).unwrap_or('?')
}

/// Limpa a tela e escreve o cabeçalho padrão: `titulo` e, se houver, a dica de teclas.
/// (O app de screenshot não usa: ele precisa da tela guardada, não de uma limpa.)
pub fn header(title: &str, hint: &str) {
    crate::print!("");
    crate::println!();
    crate::println!(" {title}");
    crate::println!(" ------------------------------------------------------------");
    if !hint.is_empty() {
        crate::println!(" {hint}");
        crate::println!();
    }
}
