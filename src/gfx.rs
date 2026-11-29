//! Modo gráfico da tela principal: um programa (o "dono") assume o framebuffer; o console
//! para de desenhar (texto e barra de status) até ele sair ou morrer. A biblioteca gráfica
//! (/LIB/GFX, veja `shlib.rs`) desenha num buffer próprio e manda as linhas pela syscall `gfx`.

use crate::console;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static OWNER: AtomicU64 = AtomicU64::new(0);

/// O console deve ficar quieto? (só átomos: pode ser chamado de qualquer contexto)
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Entra no modo gráfico como `pid`. Retorna (largura, altura) da tela.
pub fn enter(pid: u64) -> Option<(u32, u32)> {
    let size = console::with_framebuffer(|fb| (fb.width, fb.height))?;
    OWNER.store(pid, Ordering::Relaxed);
    ACTIVE.store(true, Ordering::Relaxed);
    Some(size)
}

pub fn leave(pid: u64) {
    if OWNER.load(Ordering::Relaxed) == pid {
        ACTIVE.store(false, Ordering::Relaxed);
    }
}

/// O dono morreu (sem sair do modo gráfico): devolve a tela ao console. Só átomos, porque é
/// chamado com a trava do escalonador presa.
pub fn owner_gone(pid: u64) {
    leave(pid);
}

pub fn is_owner(pid: u64) -> bool {
    active() && OWNER.load(Ordering::Relaxed) == pid
}

/// Desenha linhas de pixels 0x00RRGGBB (um `u32` por pixel) a partir da linha `y`.
pub fn blit(y0: u32, width: usize, pixels: &[u32]) {
    console::with_framebuffer(|fb| {
        for (i, row) in pixels.chunks_exact(width).enumerate() {
            let y = y0 + i as u32;
            if y >= fb.height {
                break;
            }
            fb.write_span_rgb32(0, y, row);
        }
    });
}

/// Desenha o retângulo (x, y, w, h) de uma imagem de `stride` pixels por linha (`px` começa no
/// canto superior esquerdo do retângulo e vai até o fim da última linha dele).
pub fn blit_rect(x: u32, y: u32, w: usize, h: usize, stride: usize, px: &[u32]) {
    console::with_framebuffer(|fb| {
        for row in 0..h {
            if y + row as u32 >= fb.height {
                break;
            }
            let start = row * stride;
            fb.write_span_rgb32(x, y + row as u32, &px[start..start + w]);
        }
    });
}

pub fn fill(x: u32, y: u32, w: u32, h: u32, rgb: u32) {
    console::with_framebuffer(|fb| {
        let (r, g, b) = ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
        fb.fill_rect(x, y, w, h, fb.color(r, g, b));
    });
}
