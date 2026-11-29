//! "initramfs" mínimo: programas de usuário embutidos na imagem do kernel.
//!
//! Aparecem como /BIN/<NOME> quando não há cartão SD (ex.: QEMU virt) ou
//! quando o arquivo não está no cartão. Assim o shell sempre consegue rodar.

include!(concat!(env!("OUT_DIR"), "/programs.rs"));

/// Procura "/BIN/NOME" (sem diferenciar maiúsculas).
pub fn lookup(path: &str) -> Option<&'static [u8]> {
    let path = path.trim_start_matches('/');
    let (dir, name) = path.split_once('/')?;
    let table = if dir.eq_ignore_ascii_case("BIN") {
        FILES
    } else if dir.eq_ignore_ascii_case("LIB") {
        LIBS
    } else {
        return None;
    };
    table.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, data)| *data)
}
