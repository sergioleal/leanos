//! Mapa de memória: onde existe RAM e quais pedaços dela já estão ocupados.
//! Vem do device tree (nós /memory, /reserved-memory e o bloco /memreserve/).

use crate::board;
use core::sync::atomic::{AtomicBool, Ordering};

/// O firmware subiu com o flag `tryboot` (propriedade `tryboot` de `/chosen/bootloader` no device tree): este boot leu o
/// `tryboot.txt` em vez do `config.txt` (docs/UPDATE.md).
static TRYBOOT: AtomicBool = AtomicBool::new(false);
pub fn tryboot() -> bool {
    TRYBOOT.load(Ordering::Relaxed)
}

/// Linha de comando que o firmware passou (`cmdline=` do config.txt; `/chosen/bootargs`). O `update` usa `leanos_slot=a|b`
/// para saber qual kernel o firmware carregou (A/B, docs/UPDATE.md).
static mut BOOTARGS: [u8; 512] = [0; 512];
static BOOTARGS_LEN: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
pub fn bootargs() -> &'static str {
    let n = BOOTARGS_LEN.load(Ordering::Acquire);
    #[allow(static_mut_refs)]
    unsafe {
        core::str::from_utf8(&BOOTARGS[..n]).unwrap_or("")
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Region {
    pub start: usize,
    pub end: usize, // exclusivo
}

impl Region {
    pub const fn new(start: usize, size: usize) -> Self {
        Self { start, end: start + size }
    }
    pub fn size(&self) -> usize {
        self.end - self.start
    }
    pub fn overlaps(&self, start: usize, end: usize) -> bool {
        self.start < end && start < self.end
    }
}

/// Lista de tamanho fixo (ainda não temos heap quando isto é montado).
#[derive(Clone, Copy)]
pub struct RegionList<const N: usize> {
    items: [Region; N],
    len: usize,
}

impl<const N: usize> RegionList<N> {
    pub const fn new() -> Self {
        Self { items: [Region { start: 0, end: 0 }; N], len: 0 }
    }
    pub fn push(&mut self, r: Region) {
        if r.end > r.start && self.len < N {
            self.items[self.len] = r;
            self.len += 1;
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = &Region> {
        self.items[..self.len].iter()
    }
    pub fn overlaps(&self, start: usize, end: usize) -> bool {
        self.iter().any(|r| r.overlaps(start, end))
    }
}

pub struct MemoryMap {
    pub ram: RegionList<16>,
    pub reserved: RegionList<32>,
    pub model: Option<&'static str>,
    pub from_dtb: bool,
}

/// Lê o device tree (se houver) e monta o mapa de memória.
pub fn build(dtb: usize, framebuffer: Option<(usize, usize)>) -> MemoryMap {
    let mut map = MemoryMap {
        ram: RegionList::new(),
        reserved: RegionList::new(),
        model: None,
        from_dtb: false,
    };

    // O kernel (e tudo abaixo dele: firmware, spin tables) fica reservado.
    map.reserved.push(Region { start: 0, end: super::align_up(super::kernel_end(), super::PAGE_SIZE) });
    if let Some((base, size)) = framebuffer {
        map.reserved.push(Region::new(base, size));
    }

    let fdt = if dtb != 0 && dtb % 8 == 0 {
        unsafe { fdt::Fdt::from_ptr(dtb as *const u8).ok() }
    } else {
        None
    };

    match fdt {
        Some(fdt) => {
            map.from_dtb = true;
            if let Some(p) = fdt.find_node("/chosen/bootloader").and_then(|n| n.property("tryboot")) {
                TRYBOOT.store(p.as_usize().unwrap_or(1) != 0, Ordering::Relaxed);
            }
            if let Some(b) = fdt.chosen().bootargs() {
                let b = b.trim_matches(|c: char| c == '\0' || c.is_whitespace()).as_bytes();
                let n = b.len().min(512);
                #[allow(static_mut_refs)]
                unsafe {
                    BOOTARGS[..n].copy_from_slice(&b[..n])
                };
                BOOTARGS_LEN.store(n, Ordering::Release);
            }
            map.model = Some(fdt.root().model());
            map.reserved.push(Region::new(dtb, fdt.total_size()));
            for r in fdt.memory().regions() {
                if let Some(size) = r.size {
                    map.ram.push(Region::new(r.starting_address as usize, size));
                }
            }
            for r in fdt.memory_reservations() {
                map.reserved.push(Region::new(r.address() as usize, r.size()));
            }
            if let Some(node) = fdt.find_node("/reserved-memory") {
                for child in node.children() {
                    for r in child.reg().into_iter().flatten() {
                        if let Some(size) = r.size {
                            map.reserved.push(Region::new(r.starting_address as usize, size));
                        }
                    }
                }
            }
        }
        None => {
            for &(start, size) in board::FALLBACK_RAM {
                map.ram.push(Region::new(start, size));
            }
        }
    }
    map
}
