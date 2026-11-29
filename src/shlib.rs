//! Bibliotecas compartilhadas (/LIB/<NOME>): um ELF ligado numa faixa fixa do espaço de
//! usuário (a janela de bibliotecas) que vários programas usam ao mesmo tempo.
//!
//! O kernel carrega a biblioteca UMA vez, num espaço de endereçamento "molde" que nunca é
//! liberado. Quando um programa pede (`lib(0, nome)`), as páginas só de leitura (código e dados
//! constantes) são mapeadas no processo apontando para os MESMOS quadros físicos (uma cópia na
//! RAM para todos) e as páginas graváveis (.data/.bss) são copiadas, uma cópia por processo.
//!
//! A biblioteca exporta uma única função, o ponto de entrada do ELF, que devolve a tabela de
//! funções (`extern "C"`); o ponto de entrada é o que a syscall retorna. Veja `user/lib/gfx.rs`.
//!
//! Só existe no kernel/cartão se algum app escolhido declarar `//@ usa: <nome>` (veja build.rs).

use crate::drivers::uart;
use crate::mm::vm::{AddressSpace, Perm, USER_START};
use crate::mm::PAGE_SIZE;
use crate::sync::SpinLock;
use crate::task::elf;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// Janela do espaço de usuário reservada às bibliotecas (os programas ficam abaixo).
pub const WINDOW_START: usize = USER_START + 0x2000_0000;
pub const WINDOW_END: usize = USER_START + 0x3000_0000;

struct Lib {
    name: String,
    /// Espaço molde: guarda os quadros compartilhados e as páginas iniciais das graváveis.
    template: AddressSpace,
    entry: usize,
    start: usize,
    end: usize,
}

static LIBS: SpinLock<Vec<Lib>> = SpinLock::new(Vec::new());

fn build(name: &str) -> Result<Lib, &'static str> {
    let image = crate::fs::read_file(&format!("/LIB/{}", name.to_ascii_uppercase()))
        .map_err(|_| "biblioteca nao encontrada em /LIB")?;
    let mut template = AddressSpace::new().ok_or("sem memoria")?;
    let entry = elf::load(&image, &mut template)?;
    if !(WINDOW_START..WINDOW_END).contains(&entry) {
        return Err("a biblioteca precisa estar ligada na janela de bibliotecas");
    }
    // Faixa realmente ocupada.
    let (mut start, mut end) = (usize::MAX, 0);
    let mut va = WINDOW_START;
    while va < WINDOW_END {
        if template.translate(va).is_some() {
            start = start.min(va);
            end = end.max(va + PAGE_SIZE);
        }
        va += PAGE_SIZE;
    }
    if end == 0 {
        return Err("biblioteca vazia");
    }
    uart::write_str(&format!("[shlib] {name}: carregada ({} KiB, entrada {entry:#x})\n", (end - start) / 1024));
    Ok(Lib { name: String::from(name), template, entry, start, end })
}

/// Mapeia a biblioteca `name` no processo `space`. Retorna o ponto de entrada.
/// Se já estiver mapeada, só devolve a entrada.
pub fn attach(space: &mut AddressSpace, name: &str) -> Result<usize, &'static str> {
    LIBS.lock(|libs| {
        if !libs.iter().any(|l| l.name.eq_ignore_ascii_case(name)) {
            libs.push(build(name)?);
        }
        let lib = libs.iter().find(|l| l.name.eq_ignore_ascii_case(name)).unwrap();
        if space.translate(lib.start).is_some() {
            return Ok(lib.entry);
        }
        let mut va = lib.start;
        while va < lib.end {
            if let Some((pa, write, exec)) = lib.template.page_info(va) {
                let perm = Perm { write, exec };
                if write {
                    // .data/.bss: uma cópia por processo.
                    let mine = space.alloc_page(va, perm).ok_or("sem memoria")?;
                    let page = unsafe { core::slice::from_raw_parts(pa as *const u8, PAGE_SIZE) };
                    if page.iter().any(|&b| b != 0) {
                        unsafe { core::ptr::copy_nonoverlapping(pa as *const u8, mine as *mut u8, PAGE_SIZE) };
                    } // (.bss: a página nova já vem zerada)
                } else {
                    // Código e constantes: o mesmo quadro físico para todos os processos.
                    space.map_page(va, pa, perm).ok_or("sem memoria")?;
                }
            }
            va += PAGE_SIZE;
        }
        uart::write_str(&format!("[shlib] {name}: mapeada no processo ({} KiB)\n", (lib.end - lib.start) / 1024));
        Ok(lib.entry)
    })
}
