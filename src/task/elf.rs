//! Carregador de executáveis ELF64 (AArch64), só o necessário:
//! lê os segmentos PT_LOAD e copia cada um para o endereço virtual pedido.
//! Referência: "man 5 elf".

use crate::mm::vm::{AddressSpace, Perm, USER_END, USER_START};
use crate::mm::PAGE_SIZE;

const PT_LOAD: u32 = 1;
const PF_X: u32 = 1;
const PF_W: u32 = 2;
const EM_AARCH64: u16 = 183;

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o.checked_add(2)?)?.try_into().ok()?))
}
fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o.checked_add(4)?)?.try_into().ok()?))
}
fn u64_at(b: &[u8], o: usize) -> Option<usize> {
    Some(u64::from_le_bytes(b.get(o..o.checked_add(8)?)?.try_into().ok()?) as usize)
}

/// Carrega a imagem no espaço de endereçamento. Retorna o ponto de entrada.
pub fn load(img: &[u8], space: &AddressSpace) -> Result<usize, &'static str> {
    if img.get(0..4) != Some(b"ELF") {
        return Err("nao e um ELF");
    }
    if img.get(4) != Some(&2) || img.get(5) != Some(&1) {
        return Err("ELF precisa ser 64 bits little-endian");
    }
    if u16_at(img, 18) != Some(EM_AARCH64) {
        return Err("ELF nao e AArch64");
    }
    let bad = "ELF corrompido";
    let entry = u64_at(img, 24).ok_or(bad)?;
    let phoff = u64_at(img, 32).ok_or(bad)?;
    let phentsize = u16_at(img, 54).ok_or(bad)? as usize;
    let phnum = u16_at(img, 56).ok_or(bad)? as usize;
    if phentsize < 56 || phnum == 0 || phnum > 64 {
        return Err(bad);
    }
    let mut entry_ok = false;

    for i in 0..phnum {
        let ph = i
            .checked_mul(phentsize)
            .and_then(|x| x.checked_add(phoff))
            .ok_or(bad)?;
        if u32_at(img, ph).ok_or(bad)? != PT_LOAD {
            continue;
        }
        let flags = u32_at(img, ph + 4).ok_or(bad)?;
        let offset = u64_at(img, ph + 8).ok_or(bad)?;
        let vaddr = u64_at(img, ph + 16).ok_or(bad)?;
        let filesz = u64_at(img, ph + 32).ok_or(bad)?;
        let memsz = u64_at(img, ph + 40).ok_or(bad)?;
        if vaddr < USER_START || vaddr.checked_add(memsz).is_none_or(|e| e > USER_END) {
            return Err("segmento fora da area de usuario");
        }
        if filesz > memsz {
            return Err(bad);
        }
        let end = offset.checked_add(filesz).ok_or(bad)?;
        let data = img.get(offset..end).ok_or(bad)?;
        if flags & PF_X != 0 && (vaddr..vaddr + memsz).contains(&entry) {
            entry_ok = true;
        }
        let perm = Perm { write: flags & PF_W != 0, exec: flags & PF_X != 0 };

        // Mapeia as páginas que o segmento ocupa (zeradas = .bss pronto). Se a
        // página já existe (outro segmento na mesma página), soma as permissões.
        let mut page = vaddr & !(PAGE_SIZE - 1);
        while page < vaddr + memsz {
            if space.translate(page).is_none() {
                space.alloc_page(page, perm).ok_or("sem memoria")?;
            } else {
                space.add_perm(page, perm);
            }
            page += PAGE_SIZE;
        }
        // Copia os bytes do arquivo, página por página (via endereço físico).
        let mut done = 0;
        while done < filesz {
            let va = vaddr + done;
            let pa = space.translate(va).ok_or(bad)?;
            let n = (PAGE_SIZE - (va % PAGE_SIZE)).min(filesz - done);
            unsafe { core::ptr::copy_nonoverlapping(data[done..].as_ptr(), pa as *mut u8, n) };
            if perm.exec {
                // Código: precisa chegar ao cache de instruções (veja sync_icache).
                crate::arch::mmu::sync_icache(pa, n);
            }
            done += n;
        }
    }
    if !entry_ok || !(USER_START..USER_END).contains(&entry) {
        return Err("ponto de entrada invalido");
    }
    Ok(entry)
}

// ---------------------------------------------------------------------------------------------
// Modulos independentes de posicao (plugins LOPS, veja docs/PLUGINS.md e docs/LOPS.md)
// ---------------------------------------------------------------------------------------------

/// Janela do espaco de usuario reservada aos modulos de plugin (acima da janela das bibliotecas
/// compartilhadas; deixa 1 MiB livre antes do fim para a pilha do usuario).
pub const MODULE_WINDOW_START: usize = USER_START + 0x3000_0000;
pub const MODULE_WINDOW_END: usize = USER_END - 0x10_0000;

const ET_DYN: u16 = 3;
const PT_DYNAMIC: u32 = 2;
const DT_NULL: usize = 0;
const DT_RELA: usize = 7;
const DT_RELASZ: usize = 8;
const DT_RELAENT: usize = 9;
const R_AARCH64_RELATIVE: u32 = 1027;

/// Carrega um ELF ET_DYN (PIE) com a base em `base` (alinhada a pagina, dentro da janela de
/// modulos) e aplica as relocacoes R_AARCH64_RELATIVE. Cada processo ganha copias proprias das
/// paginas. Retorna o ponto de entrada ja somado a base.
pub fn load_module(img: &[u8], space: &AddressSpace, base: usize) -> Result<usize, &'static str> {
    if img.get(0..4) != Some(b"ELF") || img.get(4) != Some(&2) || img.get(5) != Some(&1) {
        return Err("nao e um ELF de 64 bits little-endian");
    }
    if u16_at(img, 18) != Some(EM_AARCH64) {
        return Err("ELF nao e AArch64");
    }
    if u16_at(img, 16) != Some(ET_DYN) {
        return Err("modulo precisa ser independente de posicao (ET_DYN)");
    }
    let bad = "ELF corrompido";
    if base % PAGE_SIZE != 0 || base < MODULE_WINDOW_START || base >= MODULE_WINDOW_END {
        return Err("base fora da janela de modulos");
    }
    let entry = u64_at(img, 24).ok_or(bad)?;
    let phoff = u64_at(img, 32).ok_or(bad)?;
    let phentsize = u16_at(img, 54).ok_or(bad)? as usize;
    let phnum = u16_at(img, 56).ok_or(bad)? as usize;
    if phentsize < 56 || phnum == 0 || phnum > 64 {
        return Err(bad);
    }
    let ph_at = |i: usize| i.checked_mul(phentsize).and_then(|x| x.checked_add(phoff));

    // 1) Tamanho total (para checar a janela e que nada ali esta mapeado).
    let mut span_end = 0usize;
    for i in 0..phnum {
        let ph = ph_at(i).ok_or(bad)?;
        if u32_at(img, ph).ok_or(bad)? != PT_LOAD {
            continue;
        }
        let vaddr = u64_at(img, ph + 16).ok_or(bad)?;
        let memsz = u64_at(img, ph + 40).ok_or(bad)?;
        span_end = span_end.max(vaddr.checked_add(memsz).ok_or(bad)?);
    }
    if span_end == 0 {
        return Err("modulo sem segmentos");
    }
    let span_pages = span_end.div_ceil(PAGE_SIZE) * PAGE_SIZE;
    if base.checked_add(span_pages).is_none_or(|e| e > MODULE_WINDOW_END) {
        return Err("modulo nao cabe na janela");
    }
    let mut va = base;
    while va < base + span_pages {
        if space.translate(va).is_some() {
            return Err("a faixa do modulo ja esta ocupada");
        }
        va += PAGE_SIZE;
    }

    // 2) Segmentos: mapeia e copia (como em `load`, com o deslocamento `base`).
    let mut entry_ok = false;
    let mut dynamic: Option<(usize, usize)> = None; // (offset no arquivo, tamanho)
    for i in 0..phnum {
        let ph = ph_at(i).ok_or(bad)?;
        let kind = u32_at(img, ph).ok_or(bad)?;
        let offset = u64_at(img, ph + 8).ok_or(bad)?;
        let filesz = u64_at(img, ph + 32).ok_or(bad)?;
        if kind == PT_DYNAMIC {
            dynamic = Some((offset, filesz));
            continue;
        }
        if kind != PT_LOAD {
            continue;
        }
        let flags = u32_at(img, ph + 4).ok_or(bad)?;
        let vaddr = base + u64_at(img, ph + 16).ok_or(bad)?;
        let memsz = u64_at(img, ph + 40).ok_or(bad)?;
        if filesz > memsz {
            return Err(bad);
        }
        let data = img.get(offset..offset.checked_add(filesz).ok_or(bad)?).ok_or(bad)?;
        let rel_entry = base + entry;
        if flags & PF_X != 0 && (vaddr..vaddr + memsz).contains(&rel_entry) {
            entry_ok = true;
        }
        let perm = Perm { write: flags & PF_W != 0, exec: flags & PF_X != 0 };
        let mut page = vaddr & !(PAGE_SIZE - 1);
        while page < vaddr + memsz {
            if space.translate(page).is_none() {
                space.alloc_page(page, perm).ok_or("sem memoria")?;
            } else {
                space.add_perm(page, perm);
            }
            page += PAGE_SIZE;
        }
        let mut done = 0;
        while done < filesz {
            let va = vaddr + done;
            let pa = space.translate(va).ok_or(bad)?;
            let n = (PAGE_SIZE - (va % PAGE_SIZE)).min(filesz - done);
            unsafe { core::ptr::copy_nonoverlapping(data[done..].as_ptr(), pa as *mut u8, n) };
            done += n;
        }
    }
    if !entry_ok {
        return Err("ponto de entrada invalido");
    }

    // 3) Relocacoes: tabela DT_RELA no segmento dinamico.
    if let Some((doff, dsz)) = dynamic {
        let (mut rela, mut relasz, mut relaent) = (0usize, 0usize, 24usize);
        let mut k = 0;
        while k + 16 <= dsz {
            let tag = u64_at(img, doff + k).ok_or(bad)?;
            let val = u64_at(img, doff + k + 8).ok_or(bad)?;
            match tag {
                DT_NULL => break,
                DT_RELA => rela = val,
                DT_RELASZ => relasz = val,
                DT_RELAENT => relaent = val,
                _ => {}
            }
            k += 16;
        }
        if relasz > 0 {
            if relaent != 24 {
                return Err("tamanho de entrada de relocacao inesperado");
            }
            // A tabela esta no mapeamento ja carregado (vaddr relativo a base).
            let read64 = |space: &AddressSpace, va: usize| -> Result<usize, &'static str> {
                let pa = space.translate(va).ok_or("relocacao fora do modulo")?;
                Ok(unsafe { core::ptr::read_unaligned(pa as *const u64) } as usize)
            };
            let mut off = 0;
            while off + 24 <= relasz {
                let at = base + rela + off;
                let r_offset = read64(space, at)?;
                let r_info = read64(space, at + 8)?;
                let r_addend = read64(space, at + 16)?;
                let kind = (r_info & 0xFFFF_FFFF) as u32;
                if kind != R_AARCH64_RELATIVE {
                    return Err("tipo de relocacao nao suportado (so R_AARCH64_RELATIVE)");
                }
                let target = base.checked_add(r_offset).filter(|t| *t < base + span_pages).ok_or("relocacao fora do modulo")?;
                let pa = space.translate(target).ok_or("relocacao fora do modulo")?;
                // Um deslocamento de 8 bytes pode cruzar a pagina so se desalinhado: nao aceita.
                if target % 8 != 0 {
                    return Err("relocacao desalinhada");
                }
                unsafe { core::ptr::write(pa as *mut u64, base.wrapping_add(r_addend) as u64) };
                off += 24;
            }
        }
    }

    // 4) Codigo pronto: limpa o cache de instrucoes de todas as paginas executaveis.
    let mut va = base;
    while va < base + span_pages {
        if let Some((pa, _write, exec)) = space.page_info(va) {
            if exec {
                crate::arch::mmu::sync_icache(pa, PAGE_SIZE);
            }
        }
        va += PAGE_SIZE;
    }
    Ok(base + entry)
}
