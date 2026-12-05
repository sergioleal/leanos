//! Terminal de texto sobre o framebuffer + macros print!/println!.

use crate::board;
use crate::drivers::framebuffer::Framebuffer;
use crate::drivers::uart;
use crate::sync::SpinLock;
use core::fmt::{self, Write};
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use alloc::vec::Vec;
use font8x8::legacy::{BASIC_LEGACY, BLOCK_LEGACY, LATIN_LEGACY};

/// Glifo 8x8 de um caractere: ASCII, Latin-1 (acentos do português: é, ã, ç...) e
/// blocos (U+2580..U+259F, como o bloco cheio █ usado nos dígitos grandes da
/// calculadora). O que a fonte não tem vira '?'.
fn glyph_for(ch: char) -> [u8; 8] {
    match ch {
        ' '..='~' => BASIC_LEGACY[ch as usize],
        '\u{A0}'..='\u{FF}' => LATIN_LEGACY[ch as usize - 0xA0],
        '\u{2580}'..='\u{259F}' => BLOCK_LEGACY[ch as usize - 0x2580],
        _ => BASIC_LEGACY[b'?' as usize],
    }
}

/// Tamanho do log do kernel (anel): guarda as mensagens do boot e dos drivers
/// para o comando `dmesg`, já que um aplicativo pode ocupar a tela inteira.
/// 64 KiB (era 16): com a tela minima (regra do usuario 2026-12-05 15:05) os descritores USB e o audio-diag vao SO para ca.
const LOG_SIZE: usize = 64 * 1024;

/// Cada glifo 8x8 é desenhado ampliado neste fator (8x8 fica minúsculo em 1080p).
const SCALE: u32 = 2;
const CELL_W: u32 = 8 * SCALE;
/// Altura da linha: o glifo + 2 pixels de respiro.
const CELL_H: u32 = 8 * SCALE + 2;

pub struct Console {
    fb: Option<Framebuffer>,
    col: u32,
    row: u32,
    cols: u32,
    rows: u32,
    fg: u32,
    bg: u32,
    /// Vídeo reverso ligado (SO liga, SI desliga): troca texto e fundo.
    reverse: bool,
    /// O que está sendo impresso agora vem do kernel (vai para o log) ou de um
    /// programa (não vai)?
    record: bool,
    /// So log: grava na UART e no anel do dmesg, sem desenhar na tela (`log_only`).
    nofb: bool,
    log: [u8; LOG_SIZE],
    /// Total de bytes já gravados no log (anel: o mais antigo é sobrescrito).
    log_total: usize,
}

static CONSOLE: SpinLock<Console> = SpinLock::new(Console {
    fb: None,
    col: 0,
    row: 0,
    cols: 0,
    rows: 0,
    fg: 0,
    bg: 0,
    reverse: false,
    record: false,
    nofb: false,
    log: [0; LOG_SIZE],
    log_total: 0,
});

/// Últimas `lines` linhas do log do kernel (mensagens do boot e dos drivers).
pub fn log_tail(lines: usize) -> Vec<u8> {
    CONSOLE.lock(|c| {
        let n = c.log_total.min(LOG_SIZE);
        let start = if c.log_total > LOG_SIZE { c.log_total % LOG_SIZE } else { 0 };
        let linear: Vec<u8> = (0..n).map(|i| c.log[(start + i) % LOG_SIZE]).collect();
        // Anda para trás contando quebras de linha (ignorando a do fim).
        let mut seen = 0;
        let mut from = 0;
        for i in (0..linear.len().saturating_sub(1)).rev() {
            if linear[i] == b'\n' {
                seen += 1;
                if seen == lines {
                    from = i + 1;
                    break;
                }
            }
        }
        linear[from..].to_vec()
    })
}

/// Tenta obter um framebuffer. Retorna (largura, altura, bits por pixel).
pub fn init() -> Option<(u32, u32, u32)> {
    // A feature `fb16` pede 16 bpp de propósito (para testar esse caminho no QEMU).
    let depth = if cfg!(feature = "fb16") { 16 } else { 32 };
    let fb: Framebuffer = board::framebuffer(depth)?;
    let size = (fb.width, fb.height, fb.depth);
    CONSOLE.lock(|c| {
        c.cols = fb.width / CELL_W;
        c.rows = fb.height / CELL_H;
        c.row = STATUS_ROWS; // a linha 0 é a barra de status
        c.fg = fb.color(0xE0, 0xE0, 0xE0);
        c.bg = fb.color(0x10, 0x18, 0x28);
        fb.fill_rect(0, 0, fb.width, fb.height, c.bg);
        c.fb = Some(fb);
    });
    Some(size)
}

/// Segundo monitor: area livre para programas (o console nao escreve nele).
static SCREEN2: SpinLock<Option<Framebuffer>> = SpinLock::new(None);

/// Tenta obter o framebuffer do segundo monitor. Retorna (largura, altura, bpp).
/// Chamar DEPOIS de `init` (o display 0 ja foi alocado) e antes de ligar a MMU.
pub fn init_second() -> Option<(u32, u32, u32)> {
    let depth = if cfg!(feature = "fb16") { 16 } else { 32 };
    let fb = board::framebuffer2(depth)?;
    // O firmware pode devolver o mesmo buffer do display 0: nesse caso nao ha segunda tela.
    if CONSOLE.lock(|c| c.fb.as_ref().is_some_and(|f| f.region().0 == fb.region().0)) {
        return None;
    }
    let size = (fb.width, fb.height, fb.depth);
    let bg = fb.color(0x10, 0x18, 0x28);
    fb.fill_rect(0, 0, fb.width, fb.height, bg);
    draw_text(&fb, 16, 16, 3, "LeanOS - tela 2 (livre para programas)", fb.color(0x7C, 0xD9, 0x92), bg);
    SCREEN2.lock(|s| *s = Some(fb));
    Some(size)
}

/// Faixa de memoria do segundo framebuffer (a MMU a mapeia sem cache).
pub fn framebuffer2_region() -> Option<(usize, usize)> {
    SCREEN2.lock(|f| f.as_ref().map(|fb| fb.region()))
}

/// Executa `f` com o framebuffer do segundo monitor, se houver.
pub fn with_framebuffer2<R>(f: impl FnOnce(&Framebuffer) -> R) -> Option<R> {
    SCREEN2.lock(|s| s.as_ref().map(f))
}

/// Desenha `text` (fonte 8x8 ampliada `scale` vezes) em (x, y), em pixels.
pub fn draw_text(fb: &Framebuffer, x: u32, y: u32, scale: u32, text: &str, fg: u32, bg: u32) {
    let scale = scale.clamp(1, 16);
    for (i, ch) in text.chars().enumerate() {
        let (x0, y0) = (x + i as u32 * 8 * scale, y);
        if x0 >= fb.width {
            break;
        }
        for (gy, bits) in glyph_for(ch).iter().enumerate() {
            for gx in 0..8u32 {
                let color = if bits & (1 << gx) != 0 { fg } else { bg };
                fb.fill_rect(x0 + gx * scale, y0 + gy as u32 * scale, scale, scale, color);
            }
        }
    }
}

/// Executa `f` com o framebuffer (trava o console enquanto isso), se houver tela.
pub fn with_framebuffer<R>(f: impl FnOnce(&Framebuffer) -> R) -> Option<R> {
    CONSOLE.lock(|c| c.fb.as_ref().map(f))
}

/// Faixa de memória física do framebuffer (início, tamanho), se houver.
/// A MMU precisa saber disso para mapeá-la sem cache.
pub fn framebuffer_region() -> Option<(usize, usize)> {
    CONSOLE.lock(|c| c.fb.as_ref().map(|fb| fb.region()))
}

/// Muda a cor do texto (r, g, b).
pub fn set_fg(r: u8, g: u8, b: u8) {
    CONSOLE.lock(|c| {
        if let Some(fb) = &c.fb {
            c.fg = fb.color(r, g, b);
        }
    });
}

/// Linhas fixas no topo que não rolam (barra de status).
const STATUS_ROWS: u32 = 1;

/// Escreve `text` na barra de status do topo (não mexe no cursor nem rola).
pub fn status(text: &str) {
    if crate::gfx::active() {
        return; // um programa ocupa a tela inteira (modo grafico)
    }
    CONSOLE.lock(|c| {
        let Some(fb) = &c.fb else { return };
        let (fg, bg) = (fb.color(0x10, 0x18, 0x28), fb.color(0x7C, 0xD9, 0x92));
        let mut chars = text.chars();
        for col in 0..c.cols {
            let ch = chars.next().unwrap_or(' ');
            c.draw_glyph_at(glyph_for(ch), col, 0, fg, bg);
        }
        // Faixa de 2 px abaixo do texto, na cor da barra.
        fb.fill_rect(0, 8 * SCALE, fb.width, CELL_H - 8 * SCALE, bg);
    });
}

impl Console {
    fn newline(&mut self) {
        self.col = 0;
        self.row += 1;
        if self.row >= self.rows {
            if let Some(fb) = &self.fb {
                fb.scroll_up(STATUS_ROWS * CELL_H, CELL_H, self.bg);
            }
            self.row = self.rows - 1;
        }
    }

    fn draw_glyph(&self, ch: char) {
        let (fg, bg) = if self.reverse { (self.bg, self.fg) } else { (self.fg, self.bg) };
        self.draw_glyph_at(glyph_for(ch), self.col, self.row, fg, bg);
    }

    fn draw_glyph_at(&self, glyph: [u8; 8], col: u32, row: u32, fg: u32, bg: u32) {
        let Some(fb) = &self.fb else { return };
        let (x0, y0) = (col * CELL_W, row * CELL_H);
        for (gy, bits) in glyph.iter().enumerate() {
            for gx in 0..8 {
                // Nesta fonte, o bit 0 é o pixel mais à esquerda.
                let color = if bits & (1 << gx) != 0 { fg } else { bg };
                fb.fill_rect(x0 + gx * SCALE, y0 + gy as u32 * SCALE, SCALE, SCALE, color);
            }
        }
    }

    fn put_char(&mut self, ch: char) {
        match ch {
            '\n' => self.newline(),
            '\r' => self.col = 0,
            // Cursor para a esquerda / direita SEM apagar (edição de linha do shell).
            '\u{10}' => self.col = self.col.saturating_sub(1),
            '\u{11}' => self.col = (self.col + 1).min(self.cols.saturating_sub(1)),
            '\u{e}' => self.reverse = true,
            '\u{f}' => self.reverse = false,
            '\u{b}' => {
                // Cursor para o canto superior esquerdo SEM apagar: o programa redesenha
                // a tela por cima (sem o "piscar" de limpar tudo).
                self.col = 0;
                self.row = STATUS_ROWS;
            }
            '\u{c}' => {
                // Form feed: limpa a tela (menos a barra de status) e volta ao topo.
                if let Some(fb) = &self.fb {
                    let top = STATUS_ROWS * CELL_H;
                    fb.fill_rect(0, top, fb.width, fb.height - top, self.bg);
                }
                self.col = 0;
                self.row = STATUS_ROWS;
            }
            '\u{8}' => {
                // Backspace: volta uma coluna e apaga.
                if self.col > 0 {
                    self.col -= 1;
                    self.draw_glyph(' ');
                }
            }
            _ => {
                if self.col >= self.cols {
                    self.newline();
                }
                self.draw_glyph(ch);
                self.col += 1;
            }
        }
    }
}

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        uart::write_str(s);
        if self.record {
            for b in s.bytes() {
                // Só texto: os controles (\r, \x0b, \x0c, \x08...) ficam de fora.
                if b == b'\n' || b >= 0x20 {
                    self.log[self.log_total % LOG_SIZE] = b;
                    self.log_total += 1;
                }
            }
        }
        if self.fb.is_some() && !crate::gfx::active() && !self.nofb {
            for ch in s.chars() {
                self.put_char(ch);
            }
        }
        Ok(())
    }
}

/// Usado em panics/exceções fatais: garante que dá para imprimir mesmo se o
/// erro aconteceu no meio de um print (com a trava do console presa).
pub fn force_unlock() {
    CONSOLE.force_unlock();
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    CONSOLE.lock(|c| {
        c.record = true;
        let _ = c.write_fmt(args);
    });
}

/// Modo silencioso dos testes (docs/TESTES.md): enquanto ligado, o que os OUTROS processos escrevem na tela e
/// descartado (so o dono, o shell do runner, imprime as linhas "n/N descricao"). 0 = desligado; senao o grupo dono.
/// Morre junto com o dono (`owner_gone`), para a tela nunca ficar muda.
static QUIET_GROUP: AtomicU64 = AtomicU64::new(0);

pub fn set_quiet(group: u64) {
    QUIET_GROUP.store(group, Ordering::Relaxed);
}

/// Contador de passos do plano de testes na tela (shell fixa; filhos avancam por `print_step`).
static STEP_I: AtomicU32 = AtomicU32::new(0);
static STEP_N: AtomicU32 = AtomicU32::new(0);

/// Uptime (ms) do ultimo avanco de passo: a barra de status mostra ha quanto tempo o plano nao progride (pedido do usuario
/// 2026-12-05 18:25: "cada linha deveria ter um time stamp pra saber quanto tempo esta parado"; sem rolar a tela).
static STEP_T: AtomicU64 = AtomicU64::new(0);

fn agora_ms() -> u64 {
    crate::arch::timer::uptime_us() / 1000
}

/// Uptime em hh:mm:ss (o Pi nao tem hora de parede confiavel): prefixo das linhas de progresso.
pub struct Hms(pub u64);
impl fmt::Display for Hms {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = self.0 / 1000;
        write!(f, "{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
}

pub fn set_steps(i: u32, n: u32) {
    STEP_I.store(i, Ordering::Relaxed);
    STEP_N.store(n, Ordering::Relaxed);
    STEP_T.store(agora_ms(), Ordering::Relaxed);
}

/// Para a barra de status: (passo, total, segundos sem avancar), so com um plano de testes na tela.
pub fn step_status() -> Option<(u32, u32, u64)> {
    let (i, n) = steps();
    (n > 0).then(|| (i, n, agora_ms().saturating_sub(STEP_T.load(Ordering::Relaxed)) / 1000))
}

pub fn steps() -> (u32, u32) {
    (STEP_I.load(Ordering::Relaxed), STEP_N.load(Ordering::Relaxed))
}

/// Linha de progresso de um filho: avanca o contador e mostra `n/N texto` (sem plano, so o texto).
pub fn print_step(text: &str) {
    let (n, total) = (STEP_I.load(Ordering::Relaxed), STEP_N.load(Ordering::Relaxed));
    let t = agora_ms();
    STEP_T.store(t, Ordering::Relaxed);
    if total == 0 {
        print_user(format_args!("{} {text}\n", Hms(t)));
        return;
    }
    STEP_I.store(n + 1, Ordering::Relaxed);
    print_user(format_args!("{} {}/{} {text}\n", Hms(t), n + 1, total));
}

/// A escrita deste grupo deve ser descartada?
pub fn quiet_drops(group: u64) -> bool {
    let q = QUIET_GROUP.load(Ordering::Relaxed);
    q != 0 && q != group
}

/// O dono saiu: volta a imprimir normalmente. So atomos (chamado com a trava do escalonador presa).
pub fn owner_gone(group: u64) {
    let _ = QUIET_GROUP.compare_exchange(group, 0, Ordering::Relaxed, Ordering::Relaxed);
}

/// Mensagem do kernel SO para o log (UART + anel do `dmesg`), sem aparecer na tela: descritores, diagnosticos e eventos
/// normais (tela minima, regra do usuario 2026-12-05 15:05). O que exige acao continua no `println`.
pub fn log_only(args: fmt::Arguments) {
    CONSOLE.lock(|c| {
        c.record = true;
        c.nofb = true;
        let _ = c.write_fmt(args);
        c.nofb = false;
    });
}

/// Impressão de um programa de usuário: igual à do kernel, mas não entra no log.
pub fn print_user(args: fmt::Arguments) {
    CONSOLE.lock(|c| {
        c.record = false;
        let _ = c.write_fmt(args);
    });
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::console::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}
