//! ulib::gfx: cliente da biblioteca gráfica compartilhada (/LIB/GFX).
//!
//! A biblioteca de verdade (código de desenho, fonte, back buffer) fica em `user/lib/gfx.rs`, é
//! carregada pelo kernel UMA vez e compartilhada entre os programas (veja `src/shlib.rs`). Ela só
//! existe no kernel e no cartão se algum app escolhido declarar `//@ usa: gfx`. Os apps não
//! carregam o código: só este cliente fino, que pede a biblioteca ao kernel e chama a tabela de
//! funções dela.
//!
//! ```ignore
//! //@ usa: gfx            <- no começo do arquivo do app (é o que leva /LIB/GFX ao cartão)
//! let mut g = ulib::gfx::Gfx::open().expect("modo grafico");
//! g.clear(0x101828);
//! g.fill_circle(g.width as i32 / 2, g.height as i32 / 2, 80, 0xFFA040);
//! g.text(20, 20, 3, "ola", 0xFFFFFF, ulib::gfx::TRANSPARENT);
//! g.present();            // manda o quadro para a tela
//! // ao sair (Drop) o console volta a desenhar
//! ```
//!
//! Cores são 0xRRGGBB. Em `text`/`bmp`, `TRANSPARENT` no fundo não pinta o fundo.

use crate::{sys, syscall6, ERR};

/// Versão da tabela de funções (a biblioteca e o cliente precisam concordar).
pub const API_VERSION: u32 = 2;
/// Cor de fundo "transparente" para `text`.
pub const TRANSPARENT: u32 = 1 << 24;

/// Tabela de funções exportada pela biblioteca (`extern "C"`, layout fixo).
#[repr(C)]
pub struct GfxApi {
    pub version: u32,
    pub size: u32,
    /// Entra no modo gráfico. Retorna largura | altura << 32 (0 se não foi possível).
    pub open: extern "C" fn() -> u64,
    pub close: extern "C" fn(),
    pub clear: extern "C" fn(u32),
    pub pixel: extern "C" fn(i32, i32, u32),
    pub fill_rect: extern "C" fn(i32, i32, i32, i32, u32),
    pub rect: extern "C" fn(i32, i32, i32, i32, u32),
    pub line: extern "C" fn(i32, i32, i32, i32, u32),
    /// cx, cy, raio, cor, preenchido (0/1)
    pub circle: extern "C" fn(i32, i32, i32, u32, u32),
    /// x, y, escala, texto (ptr, len, UTF-8), cor, fundo
    pub text: extern "C" fn(i32, i32, u32, *const u8, usize, u32, u32),
    /// x, y, largura, altura, pixels 0xRRGGBB (bit 24 ligado = transparente)
    pub blit: extern "C" fn(i32, i32, i32, i32, *const u32),
    /// x, y, arquivo BMP (24/32 bits sem compressão) na memória. Retorna 1 se desenhou.
    pub bmp: extern "C" fn(i32, i32, *const u8, usize) -> u32,
    pub present: extern "C" fn(),
    /// (v2) Ponteiro do back buffer (pixels 0x00RRGGBB, `largura` pixels por linha): o app pode escrever
    /// direto nele (efeitos por software) e depois avisar com `mark`.
    pub buffer: extern "C" fn() -> *mut u32,
    /// (v2) Avisa que o retângulo x, y, largura, altura do back buffer mudou (vai no próximo `present`).
    pub mark: extern "C" fn(i32, i32, i32, i32),
}

// ---- syscalls do kernel (usadas pela biblioteca) ---------------------------------------------

#[doc(hidden)]
pub fn sys_enter() -> Option<(u32, u32)> {
    let r = syscall6(sys::GFX, 0, 0, 0, 0, 0, 0);
    (r != ERR).then_some(((r & 0xFFFF) as u32, ((r >> 16) & 0xFFFF) as u32))
}

#[doc(hidden)]
pub fn sys_leave() {
    syscall6(sys::GFX, 1, 0, 0, 0, 0, 0);
}

/// Desenha `pixels` (0x00RRGGBB, linhas de `width`) a partir da linha `y`.
#[doc(hidden)]
pub fn sys_blit(y: u32, width: u32, pixels: &[u32]) -> bool {
    syscall6(sys::GFX, 2, y as u64 | (width as u64) << 16, pixels.as_ptr() as u64, pixels.len() as u64, 0, 0) != ERR
}

/// Desenha o retângulo (x, y, w, h) de uma imagem de `stride` pixels por linha. `pixels` começa no
/// canto superior esquerdo do retângulo e vai até o fim da última linha dele.
#[doc(hidden)]
pub fn sys_blit_rect(x: u32, y: u32, w: u32, h: u32, stride: u32, pixels: &[u32]) -> bool {
    let packed = x as u64 | (y as u64) << 16 | (w as u64) << 32 | (h as u64) << 48;
    syscall6(sys::GFX, 4, packed, pixels.as_ptr() as u64, stride as u64, pixels.len() as u64, 0) != ERR
}

// ---- cliente --------------------------------------------------------------------------------

/// Modo gráfico aberto. Ao sair de escopo (Drop), o console volta a desenhar.
pub struct Gfx {
    api: &'static GfxApi,
    /// Tamanho da área de desenho em pixels.
    pub width: u32,
    pub height: u32,
}

/// Tamanho da tela da última abertura bem-sucedida (para o autoteste dos apps; 0 = nunca abriu).
static OPENED_SIZE: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// `(largura, altura)` da última `Gfx::open` que deu certo neste processo.
pub fn opened_size() -> Option<(u32, u32)> {
    let v = OPENED_SIZE.load(core::sync::atomic::Ordering::Relaxed);
    (v != 0).then_some((v as u32, (v >> 32) as u32))
}

impl Gfx {
    /// Carrega a biblioteca (se ainda não estiver) e entra no modo gráfico.
    pub fn open() -> Result<Gfx, &'static str> {
        let name = "gfx";
        let entry = syscall6(sys::LIB, 0, name.as_ptr() as u64, name.len() as u64, 0, 0, 0);
        if entry == ERR {
            return Err("biblioteca /LIB/GFX indisponivel (o app precisa declarar '//@ usa: gfx')");
        }
        let get: extern "C" fn() -> *const GfxApi = unsafe { core::mem::transmute(entry as usize) };
        let api = unsafe { &*get() };
        if api.version != API_VERSION || api.size as usize != core::mem::size_of::<GfxApi>() {
            return Err("versao da biblioteca gfx incompativel com este programa");
        }
        let r = (api.open)();
        if r == 0 {
            return Err("modo grafico indisponivel (sem tela)");
        }
        OPENED_SIZE.store(r, core::sync::atomic::Ordering::Relaxed);
        Ok(Gfx { api, width: r as u32, height: (r >> 32) as u32 })
    }

    pub fn clear(&mut self, rgb: u32) {
        (self.api.clear)(rgb)
    }
    pub fn pixel(&mut self, x: i32, y: i32, rgb: u32) {
        (self.api.pixel)(x, y, rgb)
    }
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        (self.api.fill_rect)(x, y, w, h, rgb)
    }
    /// Contorno de retângulo (1 pixel).
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        (self.api.rect)(x, y, w, h, rgb)
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rgb: u32) {
        (self.api.line)(x0, y0, x1, y1, rgb)
    }
    pub fn circle(&mut self, cx: i32, cy: i32, r: i32, rgb: u32) {
        (self.api.circle)(cx, cy, r, rgb, 0)
    }
    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, rgb: u32) {
        (self.api.circle)(cx, cy, r, rgb, 1)
    }
    /// Texto (fonte 8x8 ampliada `scale` vezes; acentos do português funcionam).
    pub fn text(&mut self, x: i32, y: i32, scale: u32, text: &str, fg: u32, bg: u32) {
        (self.api.text)(x, y, scale, text.as_ptr(), text.len(), fg, bg)
    }
    /// Largura em pixels de `text` na `scale` dada.
    pub fn text_width(text: &str, scale: u32) -> i32 {
        (text.chars().count() as u32 * 8 * scale) as i32
    }
    /// Copia uma imagem de pixels 0xRRGGBB (bit 24 ligado = transparente).
    pub fn blit(&mut self, x: i32, y: i32, w: i32, h: i32, pixels: &[u32]) {
        if pixels.len() >= (w.max(0) as usize) * (h.max(0) as usize) {
            (self.api.blit)(x, y, w, h, pixels.as_ptr())
        }
    }
    /// Desenha um arquivo BMP (24 ou 32 bits, sem compressão) já carregado na memória.
    pub fn bmp(&mut self, x: i32, y: i32, data: &[u8]) -> bool {
        (self.api.bmp)(x, y, data.as_ptr(), data.len()) != 0
    }
    /// O back buffer inteiro como pixels 0x00RRGGBB, `width` por linha (`width * height` pixels). Para
    /// efeitos por software: escreva direto aqui, chame `mark_all`/`mark_rect` e depois `present`.
    pub fn buffer(&mut self) -> &mut [u32] {
        let n = (self.width * self.height) as usize;
        unsafe { core::slice::from_raw_parts_mut((self.api.buffer)(), n) }
    }
    /// Marca a tela inteira como alterada (depois de escrever em `buffer`).
    pub fn mark_all(&mut self) {
        (self.api.mark)(0, 0, self.width as i32, self.height as i32)
    }
    /// Marca só um retângulo como alterado (o `present` manda só ele).
    pub fn mark_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        (self.api.mark)(x, y, w, h)
    }
    /// Manda o quadro desenhado para a tela.
    pub fn present(&mut self) {
        (self.api.present)()
    }
}

impl Drop for Gfx {
    fn drop(&mut self) {
        (self.api.close)();
    }
}
