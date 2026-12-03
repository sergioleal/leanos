//! Fila de teclas digitadas: o driver de teclado empurra, a syscall `getchar` tira.

use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use core::sync::atomic::{AtomicU64, Ordering};

static KEYS: SpinLock<VecDeque<u8>> = SpinLock::new(VecDeque::new());

/// Processo em primeiro plano (o shell avisa antes de esperar por um programa; 0 = nenhum).
static FOREGROUND: AtomicU64 = AtomicU64::new(0);

pub fn set_foreground(pid: u64) {
    FOREGROUND.store(pid, Ordering::Release);
}

/// Ctrl+C (3) e Ctrl+\ (0x1C) com um programa em primeiro plano: o kernel o mata AQUI, no caminho do teclado (não
/// depende do shell nem de ele estar rodando). Ctrl+C ainda deixa o 3 na fila para o shell abortar o script em curso;
/// Ctrl+\ só mata o programa.
pub fn push(c: u8) {
    if c == 3 || c == 0x1C {
        let pid = FOREGROUND.swap(0, Ordering::AcqRel);
        if pid != 0 {
            if c == 3 {
                push_raw(3); // antes de matar: o shell já encontra o 3 quando acordar
            }
            if crate::task::kill(pid) {
                crate::println!("[teclado] {} interrompeu o processo {pid}", if c == 3 { "Ctrl+C" } else { "Ctrl+\\" });
                return;
            }
            if c == 3 {
                return; // o 3 já foi para a fila (o programa já tinha terminado)
            }
        }
    }
    push_raw(c);
}

fn push_raw(c: u8) {
    KEYS.lock(|q| {
        if q.len() < 256 {
            q.push_back(c);
        }
    });
}

pub fn pop() -> Option<u8> {
    KEYS.lock(|q| q.pop_front())
}
