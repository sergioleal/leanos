//! Gerência de memória: mapa da RAM, alocador de páginas físicas e heap.

pub mod frame;
pub mod heap;
pub mod memmap;
pub mod vm;

pub const PAGE_SIZE: usize = 4096;

pub const fn align_up(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

pub const fn align_down(x: usize, a: usize) -> usize {
    x & !(a - 1)
}

/// Início da imagem do kernel na memória (KERNEL_BASE no linker.ld).
pub fn kernel_start() -> usize {
    unsafe extern "C" {
        static __kernel_start: u8;
    }
    &raw const __kernel_start as usize
}

/// Fim da imagem do kernel na memória (inclui BSS e pilha), vindo do linker.ld.
pub fn kernel_end() -> usize {
    unsafe extern "C" {
        static __kernel_end: u8;
    }
    &raw const __kernel_end as usize
}
