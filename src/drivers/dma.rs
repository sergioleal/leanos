//! Memória para DMA: estruturas que dispositivos (ex.: controladora USB) leem
//! e escrevem diretamente na RAM, sem passar pela CPU.
//!
//! Problema: a CPU tem cache, o dispositivo não enxerga o cache. Solução simples:
//! um bloco de 2 MiB mapeado na MMU como "Normal sem cache" (veja main.rs),
//! assim CPU e dispositivo sempre veem a mesma coisa. Alocação "bump": só
//! cresce, nunca libera (suficiente para drivers que alocam uma vez no início).

use crate::sync::SpinLock;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};

pub const POOL_SIZE: usize = 2 << 20;

#[repr(C, align(0x200000))]
struct Pool([u8; POOL_SIZE]);
static mut POOL: Pool = Pool([0; POOL_SIZE]);

static NEXT: SpinLock<usize> = SpinLock::new(0);

/// Dono das proximas alocacoes (0 = ninguem): o driver USB poe aqui o "slot" do dispositivo que esta enumerando, e `free_owner` devolve TUDO
/// o que ele alocou quando o dispositivo e removido (sem isso o reinicio repetido do fluxo de audio esgotava o pool: 2 MiB, bump sem liberar).
static OWNER: AtomicU64 = AtomicU64::new(0);
/// Blocos alocados com dono, e blocos liberados esperando reuso (mesmo tamanho e alinhamento compativel).
static REG: SpinLock<Vec<(u64, usize, usize)>> = SpinLock::new(Vec::new());
/// Blocos liberados: `PENDING` = os da liberacao MAIS RECENTE (ainda NAO reutilizaveis), `FREE` = os de liberacoes anteriores (prontos para reuso).
/// Reuso adiado de UMA geracao: o re-setup logo depois da remocao recebe enderecos DIFERENTES dos que o controlador acabou de usar (o xHC pode
/// ignorar um ERSTBA igual ao anterior e continuar o anel de eventos do ponto antigo, e nao deve escrever em memoria ja reaproveitada).
static FREE: SpinLock<Vec<(usize, usize)>> = SpinLock::new(Vec::new());
static PENDING: SpinLock<Vec<(usize, usize)>> = SpinLock::new(Vec::new());
/// Maior uso do pool (bump) e bytes hoje na lista de reuso, para o diagnostico (`audio_soak` op 10).
pub fn stats() -> (usize, usize, usize) {
    let used = NEXT.lock(|n| *n);
    let reuse = FREE.lock(|f| f.iter().map(|b| b.1).sum::<usize>()) + PENDING.lock(|f| f.iter().map(|b| b.1).sum::<usize>());
    (used, POOL_SIZE, reuse)
}

pub fn owner() -> u64 {
    OWNER.load(Ordering::Relaxed)
}
pub fn set_owner(o: u64) {
    OWNER.store(o, Ordering::Relaxed);
}

/// Devolve ao pool tudo o que `owner` alocou (o dispositivo foi removido e o controlador nao usa mais esses blocos).
pub fn free_owner(owner: u64) -> usize {
    let blocks: Vec<(usize, usize)> = REG.lock(|r| {
        let mine: Vec<(usize, usize)> = r.iter().filter(|b| b.0 == owner).map(|b| (b.1, b.2)).collect();
        r.retain(|b| b.0 != owner);
        mine
    });
    let n = blocks.iter().map(|b| b.1).sum();
    // a liberacao anterior passa a ser reutilizavel; esta fica pendente ate a proxima
    let old: Vec<(usize, usize)> = PENDING.lock(|p| core::mem::take(p));
    FREE.lock(|f| f.extend(old));
    PENDING.lock(|p| p.extend(blocks));
    n
}

/// (endereço físico, tamanho) do pool, para a MMU mapear sem cache.
pub fn region() -> (usize, usize) {
    (&raw const POOL as usize, POOL_SIZE)
}

/// Aloca `size` bytes zerados, alinhados a `align` (potência de 2).
/// Retorna o endereço físico (= virtual, com mapeamento identidade).
pub fn alloc(size: usize, align: usize) -> usize {
    let base = &raw mut POOL as usize;
    let owner = OWNER.load(Ordering::Relaxed);
    // reaproveita um bloco liberado do MESMO tamanho (e com o alinhamento pedido)
    let reused = FREE.lock(|f| f.iter().position(|b| b.1 == size && b.0 % align == 0).map(|i| f.swap_remove(i).0));
    if let Some(addr) = reused {
        unsafe { core::ptr::write_bytes(addr as *mut u8, 0, size) };
        if owner != 0 {
            REG.lock(|r| r.push((owner, addr, size)));
        }
        return addr;
    }
    let off = NEXT.lock(|next| {
        let off = (*next + align - 1) & !(align - 1);
        assert!(off + size <= POOL_SIZE, "pool de DMA esgotado");
        *next = off + size;
        off
    });
    unsafe { core::ptr::write_bytes((base + off) as *mut u8, 0, size) };
    if owner != 0 {
        REG.lock(|r| r.push((owner, base + off, size)));
    }
    base + off
}
