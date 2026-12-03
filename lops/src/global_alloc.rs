//! Alocador global dos plugins: repassa ao `HostApi` que o host entregou em `create`.
//!
//! Uso no crate do plugin (com a feature `global-alloc`):
//! ```ignore
//! #[global_allocator]
//! static A: lops::HostAlloc = lops::HostAlloc;
//! ```
//! O ponteiro do host fica numa variavel do modulo (cada processo tem a sua copia); `create` o grava
//! antes de qualquer alocacao do plugin.

use crate::HostApi;
use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicPtr, Ordering};

static HOST: AtomicPtr<HostApi> = AtomicPtr::new(core::ptr::null_mut());

/// Grava o `HostApi` (chamado por `create`). O host garante que ele vive enquanto houver instancias.
pub fn set_host(host: *const HostApi) {
    HOST.store(host as *mut HostApi, Ordering::Release);
}

pub struct HostAlloc;

unsafe impl GlobalAlloc for HostAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let h = HOST.load(Ordering::Acquire);
        if h.is_null() {
            return core::ptr::null_mut();
        }
        unsafe { ((*h).alloc)(layout.size(), layout.align()) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let h = HOST.load(Ordering::Acquire);
        if !h.is_null() {
            unsafe { ((*h).free)(ptr, layout.size(), layout.align()) }
        }
    }
}
