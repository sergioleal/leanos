//! Captura de tela: guarda uma cópia da tela ("snapshot"), mostra-a de novo e a
//! grava no cartão SD como um BMP de 24 bits (que o Windows abre direto).
//!
//! Como funciona o app de screenshot:
//!   - o menu inicial guarda a tela do aplicativo que acabou de fechar, antes de
//!     desenhar o menu (`snapshot`);
//!   - o app mostra essa cópia (`restore`) e, ao apertar "Capturar", grava a CÓPIA
//!     (não a tela ao vivo: o texto de status do app não entra no arquivo);
//!   - a gravação é feita em etapas (`begin`, `step`..., `finish`) para não prender
//!     as interrupções por segundos: cada etapa grava até 64 KiB.
//! O arquivo é "scrnnnnn.bmp" em /dados/capturas (exFAT) quando o /dados existe; senão, na raiz da FAT de boot.

use crate::sync::SpinLock;
use crate::{console, fs};
use alloc::string::String;
use alloc::vec::Vec;

struct Stash {
    w: u32,
    h: u32,
    /// Pixels BGR de 24 bits, linhas de cima para baixo, sem preenchimento.
    data: Vec<u8>,
}

static STASH: SpinLock<Option<Stash>> = SpinLock::new(None);
static LAST_ERROR: SpinLock<String> = SpinLock::new(String::new());

fn set_error(msg: &str) {
    LAST_ERROR.lock(|e| {
        e.clear();
        e.push_str(msg);
    });
}

pub fn last_error() -> String {
    LAST_ERROR.lock(|e| e.clone())
}

/// Guarda uma cópia da tela atual. Retorna false se não há tela.
pub fn snapshot() -> bool {
    let copy = console::with_framebuffer(|fb| {
        let (w, h) = (fb.width, fb.height);
        let w3 = w as usize * 3;
        let mut data = alloc::vec![0u8; w3 * h as usize];
        for y in 0..h {
            fb.read_row_bgr(y, &mut data[y as usize * w3..(y as usize + 1) * w3]);
        }
        Stash { w, h, data }
    });
    match copy {
        Some(s) => {
            STASH.lock(|st| *st = Some(s));
            true
        }
        None => false,
    }
}

/// Desenha de volta a cópia guardada.
pub fn restore() -> bool {
    STASH.lock(|st| {
        let Some(s) = st else { return false };
        console::with_framebuffer(|fb| {
            let w3 = s.w as usize * 3;
            for y in 0..s.h.min(fb.height) {
                fb.write_row_bgr(y, &s.data[y as usize * w3..(y as usize + 1) * w3]);
            }
        })
        .is_some()
    })
}

/// (largura, altura) da cópia guardada.
pub fn size() -> Option<(u32, u32)> {
    STASH.lock(|st| st.as_ref().map(|s| (s.w, s.h)))
}

fn stride(w: u32) -> usize {
    (w as usize * 3 + 3) & !3 // cada linha do BMP é múltipla de 4 bytes
}

fn bmp_size(w: u32, h: u32) -> usize {
    54 + stride(w) * h as usize
}

/// Cabeçalho do BMP: arquivo (14 bytes) + informações (40 bytes). Altura negativa
/// = linhas de cima para baixo, a mesma ordem da cópia.
fn bmp_header(w: u32, h: u32) -> [u8; 54] {
    let mut hd = [0u8; 54];
    let total = bmp_size(w, h) as u32;
    hd[0] = b'B';
    hd[1] = b'M';
    hd[2..6].copy_from_slice(&total.to_le_bytes());
    hd[10..14].copy_from_slice(&54u32.to_le_bytes()); // onde começam os pixels
    hd[14..18].copy_from_slice(&40u32.to_le_bytes()); // tamanho do cabeçalho de informações
    hd[18..22].copy_from_slice(&(w as i32).to_le_bytes());
    hd[22..26].copy_from_slice(&(-(h as i32)).to_le_bytes());
    hd[26..28].copy_from_slice(&1u16.to_le_bytes()); // planos
    hd[28..30].copy_from_slice(&24u16.to_le_bytes()); // bits por pixel
    hd[34..38].copy_from_slice(&((stride(w) * h as usize) as u32).to_le_bytes());
    hd[38..42].copy_from_slice(&2835u32.to_le_bytes()); // 72 dpi
    hd[42..46].copy_from_slice(&2835u32.to_le_bytes());
    hd
}

/// Entrega os bytes do arquivo BMP nas posições [offset, offset + buf.len()).
fn bmp_fill(offset: usize, buf: &mut [u8]) {
    STASH.lock(|st| {
        let Some(s) = st else {
            buf.fill(0);
            return;
        };
        let header = bmp_header(s.w, s.h);
        let (stride, w3) = (stride(s.w), s.w as usize * 3);
        let (mut pos, end) = (offset, offset + buf.len());
        while pos < end {
            let dst_from = pos - offset;
            if pos < 54 {
                let n = (54 - pos).min(end - pos);
                buf[dst_from..dst_from + n].copy_from_slice(&header[pos..pos + n]);
                pos += n;
                continue;
            }
            let p = pos - 54;
            let (row, col) = (p / stride, p % stride);
            let n = (stride - col).min(end - pos);
            let dst = &mut buf[dst_from..dst_from + n];
            if row >= s.h as usize {
                dst.fill(0);
            } else {
                let src = &s.data[row * w3..(row + 1) * w3];
                let avail = w3.saturating_sub(col).min(n);
                dst[..avail].copy_from_slice(&src[col..col + avail]);
                dst[avail..].fill(0); // preenchimento até múltiplo de 4
            }
            pos += n;
        }
    });
}

/// Etapa 1 da gravação: reserva o arquivo no cartão. Retorna o tamanho em bytes.
pub fn begin() -> Result<usize, &'static str> {
    let (w, h) = size().ok_or("nao ha tela guardada")?;
    let total = bmp_size(w, h);
    let owner = crate::task::current_id();
    // Prefere o /dados (exFAT, o resto do cartão): /dados/capturas/scrNNNNN.bmp. Sem ele (ou cheio), a raiz da FAT.
    match fs::create_begin_in(owner, "/dados/capturas", "scr", "bmp", total) {
        Ok(_) => return Ok(total),
        Err(e) if fs::dados_montado() => crate::println!("screenshot: /dados/capturas indisponivel ({e}); gravando na raiz da FAT"),
        Err(_) => {}
    }
    fs::create_begin(owner, "scr", "bmp", total).map_err(|e| {
        set_error(e);
        e
    })?;
    Ok(total)
}

/// Etapa 2 (repetir): grava mais um pedaço. Retorna (bytes gravados, total).
pub fn step() -> Result<(usize, usize), &'static str> {
    fs::create_step(crate::task::current_id(), &mut |offset, buf| bmp_fill(offset, buf)).map_err(|e| {
        set_error(e);
        e
    })
}

/// Etapa 3: conclui. Retorna o número do arquivo (scr00007.bmp -> 7).
pub fn finish() -> Result<u32, &'static str> {
    fs::create_finish(crate::task::current_id()).map_err(|e| {
        set_error(e);
        e
    })
}
