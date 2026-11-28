//! ramfb: framebuffer simples do QEMU (placa virt), configurado pelo fw_cfg.
//!
//! O fw_cfg é a "caixa de correio" do QEMU: uma lista de arquivos virtuais.
//! Escrevemos no arquivo "etc/ramfb" onde está nossa memória de vídeo e o
//! formato dos pixels; o QEMU passa a mostrar essa memória na tela.
//! Os registradores do fw_cfg são big-endian.

use super::framebuffer::Framebuffer;
use core::ptr::{read_volatile, write_volatile};

const FW_CFG: usize = 0x0902_0000;
const DATA: usize = FW_CFG;
const SELECTOR: usize = FW_CFG + 8;
const DMA: usize = FW_CFG + 16;
const FILE_DIR: u16 = 0x19;
const DMA_CTL_ERROR: u32 = 0x01;
const DMA_CTL_SELECT: u32 = 0x08;
const DMA_CTL_WRITE: u32 = 0x10;
/// DRM_FORMAT_XRGB8888 ('X','R','2','4'): pixel u32 = 0x00RRGGBB.
const FOURCC_XRGB8888: u32 = 0x3432_5258;

const MAX_W: usize = 1280;
const MAX_H: usize = 720;

/// Memória de vídeo: fica no BSS do kernel (já reservado, já mapeado).
#[repr(C, align(4096))]
struct VideoMem([u8; MAX_W * MAX_H * 4]);
static mut VIDEO: VideoMem = VideoMem([0; MAX_W * MAX_H * 4]);

#[repr(C, align(16))]
struct DmaAccess {
    control: u32,
    length: u32,
    address: u64,
}

#[repr(C, packed)]
struct RamfbCfg {
    addr: u64,
    fourcc: u32,
    flags: u32,
    width: u32,
    height: u32,
    stride: u32,
}

fn read_bytes(buf: &mut [u8]) {
    for b in buf {
        *b = unsafe { read_volatile(DATA as *const u8) };
    }
}

/// Procura o número ("selector") de um arquivo do fw_cfg pelo nome.
fn find_file(name: &[u8]) -> Option<u16> {
    unsafe { write_volatile(SELECTOR as *mut u16, FILE_DIR.to_be()) };
    let mut n = [0u8; 4];
    read_bytes(&mut n);
    for _ in 0..u32::from_be_bytes(n) {
        let mut e = [0u8; 64]; // size(4) select(2) reservado(2) nome(56)
        read_bytes(&mut e);
        let fname = &e[8..];
        let len = fname.iter().position(|&c| c == 0).unwrap_or(56);
        if &fname[..len] == name {
            return Some(u16::from_be_bytes([e[4], e[5]]));
        }
    }
    None
}

pub fn init(width: u32, height: u32) -> Option<Framebuffer> {
    let (w, h) = (width.min(MAX_W as u32), height.min(MAX_H as u32));
    let selector = find_file(b"etc/ramfb")?;
    let base = &raw mut VIDEO as usize;
    let cfg = RamfbCfg {
        addr: (base as u64).to_be(),
        fourcc: FOURCC_XRGB8888.to_be(),
        flags: 0,
        width: w.to_be(),
        height: h.to_be(),
        stride: (w * 4).to_be(),
    };
    let dma = DmaAccess {
        control: (((selector as u32) << 16) | DMA_CTL_SELECT | DMA_CTL_WRITE).to_be(),
        length: (core::mem::size_of::<RamfbCfg>() as u32).to_be(),
        address: (&raw const cfg as u64).to_be(),
    };
    // Barreira: garante que `cfg` e `dma` já estão na memória antes de o QEMU
    // lê-los. Sem isso o compilador pode adiar essas escritas (lição aprendida:
    // só funcionava com um println! no meio, que servia de barreira sem querer).
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    unsafe { core::arch::asm!("dsb sy") };
    // Escrever o endereço da requisição no registrador de DMA dispara a operação.
    unsafe { write_volatile(DMA as *mut u64, (&raw const dma as u64).to_be()) };
    loop {
        let ctl = u32::from_be(unsafe { read_volatile(&raw const dma.control) });
        if ctl & DMA_CTL_ERROR != 0 {
            return None;
        }
        if ctl == 0 {
            break;
        }
    }
    Some(Framebuffer::from_raw(base, w, h, w * 4, 32, false))
}
