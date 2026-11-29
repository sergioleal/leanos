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
pub fn load(img: &[u8], space: &mut AddressSpace) -> Result<usize, &'static str> {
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
