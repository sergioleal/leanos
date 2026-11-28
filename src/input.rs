//! Fila de teclas digitadas: o driver de teclado empurra, a syscall `getchar` tira.

use crate::sync::SpinLock;
use alloc::collections::VecDeque;

static KEYS: SpinLock<VecDeque<u8>> = SpinLock::new(VecDeque::new());

pub fn push(c: u8) {
    KEYS.lock(|q| {
        if q.len() < 256 {
            q.push_back(c);
        }
    });
}

pub fn pop() -> Option<u8> {
    KEYS.lock(|q| q.pop_front())
}
