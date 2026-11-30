//! "initramfs" mínimo: programas de usuário embutidos na imagem do kernel.
//!
//! Aparecem como /bin/<nome> quando não há cartão SD (ex.: QEMU virt) ou
//! quando o arquivo não está no cartão. Assim o shell sempre consegue rodar.

include!(concat!(env!("OUT_DIR"), "/programs.rs"));

/// Procura "/bin/nome" (a caixa conta, como em todo o sistema de arquivos).
pub fn lookup(path: &str) -> Option<&'static [u8]> {
    let path = path.trim_start_matches('/');
    let (dir, name) = path.split_once('/')?;
    let table = if dir == "bin" {
        FILES
    } else if dir == "lib" {
        LIBS
    } else {
        return None;
    };
    table.iter().find(|(n, _)| *n == name).map(|(_, data)| *data)
}
