//! Inclui o carregador original e troca só a MMU por um espaço de endereçamento simulado
//! (páginas na memória do host), para exercitar o parser com entradas malformadas.
#![allow(dead_code)]
mod mm {
    pub const PAGE_SIZE: usize = 4096;
    pub mod vm {
        use std::collections::HashMap;
        pub const USER_START: usize = 256 << 30;
        pub const USER_END: usize = USER_START + (1 << 30);
        #[derive(Clone, Copy)]
        pub struct Perm { pub write: bool, pub exec: bool }
        #[derive(Default)]
        pub struct AddressSpace { pages: HashMap<usize, Box<[u8; 4096]>>, limit: usize }
        impl AddressSpace {
            pub fn new() -> Self { Self { pages: HashMap::new(), limit: 64 } }
            pub fn translate(&self, va: usize) -> Option<usize> {
                let p = self.pages.get(&(va & !4095))?;
                Some(p.as_ptr() as usize + (va & 4095))
            }
            pub fn alloc_page(&mut self, va: usize, _: Perm) -> Option<usize> {
                if self.pages.len() >= self.limit { return None; }
                self.pages.insert(va, Box::new([0; 4096]));
                Some(va)
            }
            pub fn add_perm(&mut self, _: usize, _: Perm) {}
            pub fn pages(&self) -> usize { self.pages.len() }
        }
    }
}
mod arch { pub mod mmu { pub fn sync_icache(_: usize, _: usize) {} } }
#[path = "../../../src/task/elf.rs"]
mod elf;

#[cfg(test)]
mod tests {
    use super::mm::vm::{AddressSpace, USER_START};
    use super::elf;

    /// ELF mínimo válido: 1 PT_LOAD executável com 16 bytes de código, memsz 4096.
    fn valid() -> Vec<u8> {
        let mut b = vec![0u8; 64 + 56 + 16];
        b[..6].copy_from_slice(b"\x7fELF\x02\x01");
        b[18..20].copy_from_slice(&183u16.to_le_bytes());
        b[24..32].copy_from_slice(&(USER_START as u64).to_le_bytes());
        b[32..40].copy_from_slice(&64u64.to_le_bytes());
        b[54..56].copy_from_slice(&56u16.to_le_bytes());
        b[56..58].copy_from_slice(&1u16.to_le_bytes());
        let ph = 64;
        b[ph..ph + 4].copy_from_slice(&1u32.to_le_bytes());
        b[ph + 4..ph + 8].copy_from_slice(&5u32.to_le_bytes()); // R+X
        b[ph + 8..ph + 16].copy_from_slice(&120u64.to_le_bytes());
        b[ph + 16..ph + 24].copy_from_slice(&(USER_START as u64).to_le_bytes());
        b[ph + 32..ph + 40].copy_from_slice(&16u64.to_le_bytes());
        b[ph + 40..ph + 48].copy_from_slice(&4096u64.to_le_bytes());
        b
    }
    fn put64(b: &mut [u8], o: usize, v: u64) { b[o..o + 8].copy_from_slice(&v.to_le_bytes()); }
    fn load(b: &[u8]) -> Result<usize, &'static str> { elf::load(b, &mut AddressSpace::new()) }

    #[test]
    fn valid_elf_loads() { assert_eq!(load(&valid()), Ok(USER_START)); }

    #[test]
    fn truncated_at_every_position_never_panics() {
        let v = valid();
        for n in 0..v.len() {
            assert!(load(&v[..n]).is_err(), "prefixo de {n} bytes foi aceito");
        }
    }

    #[test]
    fn only_signature_is_error() { assert!(load(b"\x7fELF").is_err()); }

    #[test]
    fn extreme_offsets_do_not_panic() {
        for bad in [u64::MAX, u64::MAX - 7, 1 << 63, usize::MAX as u64 - 55] {
            for field in [32usize, 64 + 8, 64 + 16, 64 + 32, 64 + 40] {
                let mut v = valid();
                put64(&mut v, field, bad);
                let _ = load(&v); // só não pode dar panic
            }
        }
    }

    #[test]
    fn no_segments_is_rejected() {
        let mut v = valid();
        v[56..58].copy_from_slice(&0u16.to_le_bytes());
        assert!(load(&v).is_err());
    }

    #[test]
    fn bad_phentsize_is_rejected() {
        for sz in [0u16, 1, 55] {
            let mut v = valid();
            v[54..56].copy_from_slice(&sz.to_le_bytes());
            assert!(load(&v).is_err());
        }
    }

    #[test]
    fn filesz_greater_than_memsz_is_rejected() {
        let mut v = valid();
        put64(&mut v, 64 + 40, 8);
        assert!(load(&v).is_err());
    }

    #[test]
    fn entry_outside_executable_segment_is_rejected() {
        let mut v = valid();
        put64(&mut v, 24, USER_START as u64 + 8192);
        assert!(load(&v).is_err());
        let mut v = valid();
        v[64 + 4..64 + 8].copy_from_slice(&6u32.to_le_bytes()); // R+W, sem X
        assert!(load(&v).is_err());
    }

    #[test]
    fn segment_outside_user_area_is_rejected() {
        let mut v = valid();
        put64(&mut v, 64 + 16, 0x1000);
        assert!(load(&v).is_err());
    }

    #[test]
    fn wrong_class_or_machine_is_rejected() {
        let mut v = valid(); v[4] = 1; assert!(load(&v).is_err());
        let mut v = valid(); v[18] = 62; assert!(load(&v).is_err());
    }
}
