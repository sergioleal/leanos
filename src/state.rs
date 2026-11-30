//! Estado dos aplicativos: cada app guarda um bloco de bytes (a `ulib::state` cuida do
//! formato, da versão e do checksum) para continuar de onde parou quando é aberto de novo.
//!
//! O bloco fica na RAM enquanto o sistema roda (trocar de app não perde nada) e pode ser
//! gravado no cartão, em /state/<nome>.bin, ao reiniciar ou desligar. No primeiro `get` depois
//! do boot, se não houver nada na RAM, o kernel procura o arquivo no cartão. A chave é o nome
//! do processo (o programa que chamou), então um app só enxerga o próprio estado.

use crate::drivers::uart;
use crate::fs;
use crate::sync::SpinLock;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// Tamanho máximo do estado de um app.
pub const MAX_BLOB: usize = 8192;
const MAX_APPS: usize = 24;

static STORE: SpinLock<Vec<(String, Vec<u8>)>> = SpinLock::new(Vec::new());

fn path_of(name: &str) -> String {
    format!("/state/{name}.bin")
}

/// Guarda o estado de `name` na RAM.
pub fn put(name: &str, data: &[u8]) -> bool {
    if data.len() > MAX_BLOB {
        return false;
    }
    let ok = STORE.lock(|s| {
        if let Some(e) = s.iter_mut().find(|e| e.0 == name) {
            e.1 = data.to_vec();
            true
        } else if s.len() < MAX_APPS {
            s.push((String::from(name), data.to_vec()));
            true
        } else {
            false
        }
    });
    if ok {
        uart::write_str(&format!("[state] {name}: {} bytes guardados\n", data.len()));
    }
    ok
}

/// Estado de `name`: da RAM ou, se não houver, do cartão (/state/<nome>.bin).
pub fn get(name: &str) -> Option<Vec<u8>> {
    if let Some(v) = STORE.lock(|s| s.iter().find(|e| e.0 == name).map(|e| e.1.clone())) {
        uart::write_str(&format!("[state] {name}: {} bytes restaurados da RAM\n", v.len()));
        return Some(v);
    }
    let data = fs::read_file(&path_of(name)).ok().filter(|d| d.len() <= MAX_BLOB)?;
    STORE.lock(|s| {
        if s.len() < MAX_APPS {
            s.push((String::from(name), data.clone()));
        }
    });
    uart::write_str(&format!("[state] {name}: {} bytes restaurados do cartao\n", data.len()));
    Some(data)
}

/// Esquece o estado de `name` (RAM e cartão).
pub fn clear(name: &str) {
    STORE.lock(|s| s.retain(|e| e.0 != name));
    let _ = fs::remove(&path_of(name));
}

/// Grava no cartão o estado de todos os apps. Retorna quantos foram gravados.
pub fn persist() -> Result<usize, &'static str> {
    crate::clock::save(); // a hora vai junto (/state/clock.bin)
    let all: Vec<(String, Vec<u8>)> = STORE.lock(|s| s.clone());
    if all.is_empty() {
        return Ok(0);
    }
    match fs::mkdir("/state") {
        Ok(()) | Err("ja existe") => {}
        Err(e) => return Err(e),
    }
    for (name, data) in &all {
        fs::write_file(&path_of(name), data)?;
    }
    uart::write_str(&format!("[state] {} estado(s) gravados no cartao\n", all.len()));
    Ok(all.len())
}
