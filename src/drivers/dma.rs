//! Memória para DMA: estruturas que dispositivos (ex.: controladora USB) leem
//! e escrevem diretamente na RAM, sem passar pela CPU.
//!
//! Problema: a CPU tem cache, o dispositivo não enxerga o cache. Solução simples:
//! um bloco de 2 MiB mapeado na MMU como "Normal sem cache" (veja main.rs),
//! assim CPU e dispositivo sempre veem a mesma coisa. Alocação "bump": só
//! cresce, nunca libera (suficiente para drivers que alocam uma vez no início).

use crate::sync::SpinLock;

pub const POOL_SIZE: usize = 2 << 20;

#[repr(C, align(0x200000))]
struct Pool([u8; POOL_SIZE]);
static mut POOL: Pool = Pool([0; POOL_SIZE]);

static NEXT: SpinLock<usize> = SpinLock::new(0);

/// (endereço físico, tamanho) do pool, para a MMU mapear sem cache.
pub fn region() -> (usize, usize) {
    (&raw const POOL as usize, POOL_SIZE)
}

/// Aloca `size` bytes zerados, alinhados a `align` (potência de 2).
/// Retorna o endereço físico (= virtual, com mapeamento identidade).
pub fn alloc(size: usize, align: usize) -> usize {
    let base = &raw mut POOL as usize;
    let off = NEXT.lock(|next| {
        let off = (*next + align - 1) & !(align - 1);
        assert!(off + size <= POOL_SIZE, "pool de DMA esgotado");
        *next = off + size;
        off
    });
    unsafe { core::ptr::write_bytes((base + off) as *mut u8, 0, size) };
    base + off
}
