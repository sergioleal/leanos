//! Alocador de páginas físicas ("frames") de 4 KiB, com um bitmap:
//! 1 bit por página, 1 = livre, 0 = ocupada (ou inexistente).
//!
//! Cobre até 16 GiB de endereço físico (Pi 500 tem 8 GiB). O bitmap ocupa
//! 512 KiB no BSS e começa todo zerado = tudo ocupado; depois liberamos a RAM.

use super::memmap::MemoryMap;
use super::{align_down, align_up, PAGE_SIZE};
use crate::sync::SpinLock;

const MAX_PHYS: usize = 16 << 30;
const MAX_FRAMES: usize = MAX_PHYS / PAGE_SIZE;
const WORDS: usize = MAX_FRAMES / 64;

struct FrameAllocator {
    bits: [u64; WORDS],
    free: usize,
    total: usize,
    /// Onde começar a próxima busca (acelera alocações seguidas).
    hint: usize,
}

static FRAMES: SpinLock<FrameAllocator> =
    SpinLock::new(FrameAllocator { bits: [0; WORDS], free: 0, total: 0, hint: 0 });

impl FrameAllocator {
    fn set_free(&mut self, frame: usize, free: bool) {
        let (w, b) = (frame / 64, frame % 64);
        let was = self.bits[w] & (1 << b) != 0;
        if free && !was {
            self.bits[w] |= 1 << b;
            self.free += 1;
        } else if !free && was {
            self.bits[w] &= !(1 << b);
            self.free -= 1;
        }
    }

    fn is_free(&self, frame: usize) -> bool {
        self.bits[frame / 64] & (1 << (frame % 64)) != 0
    }

    fn alloc_contiguous(&mut self, count: usize) -> Option<usize> {
        let mut start = self.hint;
        let mut wrapped = false;
        loop {
            if start + count > MAX_FRAMES {
                if wrapped {
                    return None;
                }
                wrapped = true;
                start = 0;
                continue;
            }
            // Pula rapidamente palavras inteiras ocupadas.
            if count == 1 && start % 64 == 0 && self.bits[start / 64] == 0 {
                start += 64;
                continue;
            }
            match (start..start + count).find(|&f| !self.is_free(f)) {
                Some(busy) => start = busy + 1,
                None => {
                    for f in start..start + count {
                        self.set_free(f, false);
                    }
                    self.hint = start + count;
                    return Some(start * PAGE_SIZE);
                }
            }
        }
    }
}

/// Libera toda a RAM do mapa e depois marca as reservas como ocupadas.
pub fn init(map: &MemoryMap) {
    FRAMES.lock(|fa| {
        for r in map.ram.iter() {
            let start = align_up(r.start, PAGE_SIZE) / PAGE_SIZE;
            let end = (align_down(r.end, PAGE_SIZE) / PAGE_SIZE).min(MAX_FRAMES);
            for f in start..end {
                fa.set_free(f, true);
            }
        }
        fa.total = fa.free;
        for r in map.reserved.iter() {
            let start = align_down(r.start, PAGE_SIZE) / PAGE_SIZE;
            let end = (align_up(r.end, PAGE_SIZE) / PAGE_SIZE).min(MAX_FRAMES);
            for f in start..end {
                fa.set_free(f, false);
            }
        }
    });
}

/// Aloca uma página física. Retorna o endereço físico.
pub fn alloc() -> Option<usize> {
    FRAMES.lock(|fa| fa.alloc_contiguous(1))
}

/// Aloca `count` páginas físicas seguidas (para heap, DMA, framebuffers...).
pub fn alloc_contiguous(count: usize) -> Option<usize> {
    FRAMES.lock(|fa| fa.alloc_contiguous(count))
}

/// Aloca uma página e preenche com zeros.
pub fn alloc_zeroed() -> Option<usize> {
    let addr = alloc()?;
    unsafe { core::ptr::write_bytes(addr as *mut u8, 0, PAGE_SIZE) };
    Some(addr)
}

pub fn free(addr: usize) {
    FRAMES.lock(|fa| {
        let f = addr / PAGE_SIZE;
        debug_assert!(!fa.is_free(f), "double free de frame {addr:#x}");
        fa.set_free(f, true);
        fa.hint = fa.hint.min(f);
    });
}

/// (páginas livres, páginas de RAM no total)
pub fn stats() -> (usize, usize) {
    FRAMES.lock(|fa| (fa.free, fa.total))
}
