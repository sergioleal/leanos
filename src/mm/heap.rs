//! Heap do kernel: habilita `alloc::{Box, Vec, String, BTreeMap...}`.
//!
//! Pega um bloco contíguo de páginas do alocador de frames e entrega para o
//! `linked_list_allocator`, protegido pela nossa SpinLock (que desliga IRQs,
//! então é seguro alocar até dentro de tratadores de interrupção).

use super::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use core::alloc::{GlobalAlloc, Layout};
use core::ptr::{null_mut, NonNull};
use linked_list_allocator::Heap;

pub const HEAP_SIZE: usize = 32 << 20; // 32 MiB

struct KernelHeap(SpinLock<Heap>);

#[global_allocator]
static HEAP: KernelHeap = KernelHeap(SpinLock::new(Heap::empty()));

unsafe impl GlobalAlloc for KernelHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.0
            .lock(|h| h.allocate_first_fit(layout).map(|p| p.as_ptr()).unwrap_or(null_mut()))
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(p) = NonNull::new(ptr) {
            self.0.lock(|h| unsafe { h.deallocate(p, layout) });
        }
    }
}

/// Precisa da MMU ligada (o heap usa atômicos e memória cacheável).
/// Retorna (endereço, tamanho).
pub fn init() -> (usize, usize) {
    let base = frame::alloc_contiguous(HEAP_SIZE / PAGE_SIZE).expect("sem memoria para o heap");
    HEAP.0.lock(|h| unsafe { h.init(base as *mut u8, HEAP_SIZE) });
    (base, HEAP_SIZE)
}

/// (bytes usados, bytes livres)
pub fn stats() -> (usize, usize) {
    HEAP.0.lock(|h| (h.used(), h.free()))
}
