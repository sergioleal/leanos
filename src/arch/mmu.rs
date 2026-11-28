//! MMU: tabelas de página e ligação dos caches.
//!
//! Esquema (por enquanto, mapeamento identidade: virtual == físico):
//! - Granule de 4 KiB, endereços virtuais de 39 bits (T0SZ=25) => a tradução
//!   começa no nível 1, onde cada entrada cobre 1 GiB (512 entradas = 512 GiB).
//! - O 1º GiB aponta para uma tabela de nível 2 (entradas de 2 MiB), para
//!   podermos tratar o framebuffer diferente do resto da RAM.
//! - Tipos de memória (MAIR):
//!     0 = Device-nGnRnE  (registradores de periféricos: sem cache, sem reordenar)
//!     1 = Normal, write-back (RAM: rápida, com cache)
//!     2 = Normal, sem cache (framebuffer: a GPU lê direto da memória)
//!
//! Na fase 4, cada processo terá sua própria tabela de nível 1 que reaproveita
//! as entradas do kernel (como o x86 de 32 bits fazia) e mapeia o programa
//! numa faixa alta separada (veja USER_BASE).

use crate::board;
use crate::mm::memmap::MemoryMap;
use core::arch::asm;

const ENTRIES: usize = 512;
const GIB: usize = 1 << 30;
const MIB2: usize = 2 << 20;

// Bits dos descritores
pub const VALID: u64 = 1 << 0;
pub const TABLE: u64 = 1 << 1; // em L1/L2: aponta para outra tabela; em L3: página
pub const BLOCK: u64 = VALID; // bit 1 = 0
const fn attr(idx: u64) -> u64 {
    idx << 2
}
pub const AP_EL0: u64 = 1 << 6; // EL0 também acessa
pub const AP_RO: u64 = 1 << 7; // somente leitura
pub const SH_INNER: u64 = 3 << 8;
pub const AF: u64 = 1 << 10; // "access flag": sem isso, o 1º acesso gera falha
pub const PXN: u64 = 1 << 53; // kernel não executa
pub const UXN: u64 = 1 << 54; // usuário não executa

pub const DEVICE: u64 = attr(0) | AF | PXN | UXN;
pub const NORMAL: u64 = attr(1) | AF | SH_INNER;
pub const NORMAL_NC: u64 = attr(2) | AF | SH_INNER | PXN | UXN;

/// Endereço onde programas de usuário serão mapeados (GiB 256 = 256 GiB).
/// Longe da RAM e dos periféricos, então não colide com o mapa do kernel.
pub const USER_BASE: usize = 256 * GIB;
pub const USER_L1_INDEX: usize = USER_BASE / GIB;

#[repr(C, align(4096))]
pub struct Table(pub [u64; ENTRIES]);

static mut KERNEL_L1: Table = Table([0; ENTRIES]);
/// Tabelas de nível 2 para os GiBs que precisam de detalhe de 2 MiB.
const L2_POOL: usize = 4;
static mut KERNEL_L2: [Table; L2_POOL] = [const { Table([0; ENTRIES]) }; L2_POOL];

pub fn kernel_l1() -> *mut Table {
    &raw mut KERNEL_L1
}

/// Monta as tabelas do kernel a partir do mapa de memória.
/// `uncached`: faixas de RAM que devem ficar SEM cache (framebuffer, DMA).
/// O GiB 0 e todo GiB que contém uma dessas faixas é detalhado em blocos de
/// 2 MiB; os demais usam um bloco de 1 GiB só.
pub fn build_kernel_tables(map: &MemoryMap, uncached: &[(usize, usize)]) {
    let overlaps = |ranges: &[(usize, usize)], s: usize, e: usize| ranges.iter().any(|&(b, sz)| s < b + sz && b < e);
    let kind = |s: usize, e: usize, fine: bool| {
        if fine && overlaps(uncached, s, e) {
            NORMAL_NC
        } else if overlaps(board::MMIO_RANGES, s, e) {
            DEVICE
        } else if map.ram.overlaps(s, e) {
            NORMAL
        } else {
            0
        }
    };

    unsafe {
        let l1 = &raw mut KERNEL_L1;
        let mut next_l2 = 0;
        for i in 0..ENTRIES {
            let (s, e) = (i * GIB, (i + 1) * GIB);
            let needs_detail = i == 0 || overlaps(uncached, s, e);
            if needs_detail && next_l2 < L2_POOL {
                let l2 = (&raw mut KERNEL_L2).cast::<Table>().add(next_l2);
                next_l2 += 1;
                for j in 0..ENTRIES {
                    let bs = s + j * MIB2;
                    let flags = kind(bs, bs + MIB2, true);
                    (*l2).0[j] = if flags == 0 { 0 } else { bs as u64 | flags | BLOCK };
                }
                (*l1).0[i] = l2 as u64 | TABLE | VALID;
            } else {
                let flags = kind(s, e, false);
                (*l1).0[i] = if flags == 0 { 0 } else { s as u64 | flags | BLOCK };
            }
        }
    }
}

/// Liga a MMU e os caches de dados e instruções.
pub fn enable() {
    // MAIR: um byte por tipo de memória (índices 0, 1, 2 usados acima).
    let mair: u64 = 0x00 | (0xFF << 8) | (0x44 << 16);

    // Tamanho do endereço físico suportado pela CPU (ID_AA64MMFR0_EL1.PARange).
    let mmfr0: u64;
    unsafe { asm!("mrs {}, id_aa64mmfr0_el1", out(reg) mmfr0) };
    let ips = (mmfr0 & 0xF).min(5);

    let tcr: u64 = 25            // T0SZ: 64 - 25 = 39 bits de endereço virtual
        | (1 << 8)               // IRGN0: tabelas cacheáveis (write-back)
        | (1 << 10)              // ORGN0
        | (3 << 12)              // SH0: inner shareable
        | (0 << 14)              // TG0: granule de 4 KiB
        | (1 << 23)              // EPD1: não usar TTBR1 (metade alta) por enquanto
        | (ips << 32);           // IPS

    unsafe {
        asm!(
            "dsb ishst",
            "msr mair_el1, {mair}",
            "msr tcr_el1, {tcr}",
            "msr ttbr0_el1, {ttbr}",
            "isb",
            "tlbi vmalle1",
            "dsb ish",
            "isb",
            "mrs {tmp}, sctlr_el1",
            "orr {tmp}, {tmp}, #(1 << 0)",   // M: MMU
            "orr {tmp}, {tmp}, #(1 << 2)",   // C: cache de dados
            "orr {tmp}, {tmp}, #(1 << 12)",  // I: cache de instruções
            "msr sctlr_el1, {tmp}",
            "isb",
            mair = in(reg) mair,
            tcr = in(reg) tcr,
            ttbr = in(reg) kernel_l1() as u64,
            tmp = out(reg) _,
        );
    }
}

/// Troca a tabela de páginas ativa (TTBR0) e limpa a TLB.
pub fn switch_table(l1_phys: usize) {
    unsafe {
        asm!(
            "dsb ishst",
            "msr ttbr0_el1, {}",
            "isb",
            "tlbi vmalle1",
            "dsb ish",
            "isb",
            in(reg) l1_phys as u64,
        );
    }
}

/// Torna código recém-escrito na memória visível para a busca de instruções.
///
/// No ARM os caches de dados e de instruções NÃO são coerentes entre si: o
/// carregador de ELF escreve o programa pelo cache de dados, mas a CPU busca
/// instruções pelo cache de instruções, que pode ainda ter o código ANTIGO
/// daquelas páginas físicas (ex.: de um programa que acabou de terminar).
/// Lição do Pi 500 real: `spin &` logo depois de `hello` saltou para lixo.
/// Sequência padrão: limpar o cache de dados até o "ponto de unificação"
/// e invalidar o cache de instruções de todos os cores.
pub fn sync_icache(addr: usize, len: usize) {
    const LINE: usize = 64;
    let mut a = addr & !(LINE - 1);
    while a < addr + len {
        unsafe { asm!("dc cvau, {}", in(reg) a) };
        a += LINE;
    }
    unsafe { asm!("dsb ish", "ic ialluis", "dsb ish", "isb") };
}

/// Limpa e invalida uma faixa no cache de dados (para memória compartilhada
/// com a GPU/firmware ou com DMA de periféricos).
pub fn dcache_clean_invalidate(addr: usize, len: usize) {
    const LINE: usize = 64;
    let mut a = addr & !(LINE - 1);
    while a < addr + len {
        unsafe { asm!("dc civac, {}", in(reg) a) };
        a += LINE;
    }
    unsafe { asm!("dsb sy") };
}
