//! Espaço de endereçamento de um processo.
//!
//! Cada processo tem sua tabela de nível 1. As entradas do kernel são
//! copiadas da tabela do kernel (acessíveis só em EL1), e a entrada
//! `USER_L1_INDEX` (o GiB que começa em 0x40_0000_0000) aponta para tabelas
//! próprias do processo, com páginas de 4 KiB acessíveis em EL0.

use super::{frame, PAGE_SIZE};
use crate::arch::mmu::{self, Table, AF, AP_EL0, AP_RO, PXN, SH_INNER, TABLE, UXN, VALID};
use crate::sync::SpinLock;
use alloc::vec::Vec;

pub const USER_START: usize = mmu::USER_BASE;
pub const USER_END: usize = mmu::USER_BASE + (1 << 30);

/// Permissões de uma página de usuário.
#[derive(Clone, Copy)]
pub struct Perm {
    pub write: bool,
    pub exec: bool,
}

pub struct AddressSpace {
    l1: usize,
    /// Todas as páginas físicas deste processo (dados e tabelas), para liberar no fim.
    frames: SpinLock<Vec<usize>>,
}

const ADDR_MASK: u64 = 0x0000_FFFF_FFFF_F000;

impl AddressSpace {
    pub fn new() -> Option<Self> {
        let l1 = frame::alloc_zeroed()?;
        unsafe {
            let k = &*mmu::kernel_l1();
            let t = &mut *(l1 as *mut Table);
            t.0.copy_from_slice(&k.0);
            t.0[mmu::USER_L1_INDEX] = 0;
        }
        Some(Self { l1, frames: SpinLock::new(alloc::vec![l1]) })
    }

    /// Endereço físico da tabela de nível 1 (para o TTBR0).
    pub fn root(&self) -> usize {
        self.l1
    }

    /// Devolve a tabela apontada por `entry`, criando-a se não existir.
    fn next_table(&self, entry: *mut u64) -> Option<*mut Table> {
        unsafe {
            if *entry & VALID == 0 {
                let t = frame::alloc_zeroed()?;
                self.frames.lock(|f| f.push(t));
                *entry = t as u64 | TABLE | VALID;
            }
            Some((*entry & ADDR_MASK) as *mut Table)
        }
    }

    pub fn map_page(&self, va: usize, pa: usize, perm: Perm) -> Option<()> {
        debug_assert!((USER_START..USER_END).contains(&va));
        let mut flags = pa as u64 | mmu::NORMAL | AF | SH_INNER | AP_EL0 | PXN | TABLE | VALID;
        if !perm.write {
            flags |= AP_RO;
        }
        if !perm.exec {
            flags |= UXN;
        }
        unsafe {
            let l1 = self.l1 as *mut Table;
            let l2 = self.next_table(&raw mut (*l1).0[(va >> 30) & 511])?;
            let l3 = self.next_table(&raw mut (*l2).0[(va >> 21) & 511])?;
            (*l3).0[(va >> 12) & 511] = flags;
        }
        Some(())
    }

    /// Aloca uma página zerada e a mapeia em `va`. Retorna o endereço físico.
    pub fn alloc_page(&self, va: usize, perm: Perm) -> Option<usize> {
        let pa = frame::alloc_zeroed()?;
        self.frames.lock(|f| f.push(pa));
        self.map_page(va, pa, perm)?;
        Some(pa)
    }

    /// Amplia as permissões de uma página já mapeada (ex.: quando dois segmentos
    /// do ELF dividem a mesma página, um só leitura e outro gravável).
    pub fn add_perm(&self, va: usize, perm: Perm) {
        unsafe {
            let mut table = self.l1 as *mut Table;
            for shift in [30, 21] {
                let e = (*table).0[(va >> shift) & 511];
                if e & VALID == 0 {
                    return;
                }
                table = (e & ADDR_MASK) as *mut Table;
            }
            let leaf = &mut (*table).0[(va >> 12) & 511];
            if perm.write {
                *leaf &= !AP_RO;
            }
            if perm.exec {
                *leaf &= !UXN;
            }
        }
    }

    /// Endereço virtual de usuário -> físico (None se não mapeado).
    pub fn translate(&self, va: usize) -> Option<usize> {
        if !(USER_START..USER_END).contains(&va) {
            return None;
        }
        unsafe {
            let mut table = self.l1 as *const Table;
            for shift in [30, 21] {
                let e = (*table).0[(va >> shift) & 511];
                if e & VALID == 0 {
                    return None;
                }
                table = (e & ADDR_MASK) as *const Table;
            }
            let e = (*table).0[(va >> 12) & 511];
            (e & VALID != 0).then(|| (e & ADDR_MASK) as usize + (va & (PAGE_SIZE - 1)))
        }
    }

    /// Descritor da página (nível 3) que contém `va`, se mapeada.
    fn leaf(&self, va: usize) -> Option<u64> {
        if !(USER_START..USER_END).contains(&va) {
            return None;
        }
        unsafe {
            let mut table = self.l1 as *const Table;
            for shift in [30, 21] {
                let e = (*table).0[(va >> shift) & 511];
                if e & VALID == 0 {
                    return None;
                }
                table = (e & ADDR_MASK) as *const Table;
            }
            let e = (*table).0[(va >> 12) & 511];
            (e & VALID != 0).then_some(e)
        }
    }

    /// (endereço físico da página, gravável?, executável?) se `va` está mapeada.
    pub fn page_info(&self, va: usize) -> Option<(usize, bool, bool)> {
        let e = self.leaf(va)?;
        Some(((e & ADDR_MASK) as usize, e & AP_RO == 0, e & UXN == 0))
    }

    /// Todos os bytes de [va, va+len) estão mapeados (e graváveis, se `write`)?
    /// Toda syscall que recebe ponteiro do usuário precisa checar isto.
    pub fn check_range(&self, va: usize, len: usize, write: bool) -> bool {
        let Some(end) = va.checked_add(len) else { return false };
        let mut p = va & !(PAGE_SIZE - 1);
        while p < end {
            match self.leaf(p) {
                Some(e) if !write || e & AP_RO == 0 => {}
                _ => return false,
            }
            p += PAGE_SIZE;
        }
        true
    }

    /// Quantas páginas físicas este processo usa (dados + tabelas).
    pub fn pages(&self) -> usize {
        self.frames.lock(|f| f.len())
    }
}

impl Drop for AddressSpace {
    fn drop(&mut self) {
        for &f in self.frames.lock(|f| f.clone()).iter() {
            frame::free(f);
        }
    }
}
