//! "initramfs" mínimo: programas de usuário embutidos na imagem do kernel.
//!
//! Aparecem como /BIN/<NOME> quando não há cartão SD (ex.: QEMU virt) ou
//! quando o arquivo não está no cartão. Assim o shell sempre consegue rodar.

/// (nome em maiúsculas, executável ELF)
pub const FILES: &[(&str, &[u8])] = &[
    ("HOME", include_bytes!(concat!(env!("USER_BIN_DIR"), "/home"))),
    ("CALC", include_bytes!(concat!(env!("USER_BIN_DIR"), "/calc"))),
    ("SHOT", include_bytes!(concat!(env!("USER_BIN_DIR"), "/shot"))),
    ("SH", include_bytes!(concat!(env!("USER_BIN_DIR"), "/sh"))),
    ("MIDIMON", include_bytes!(concat!(env!("USER_BIN_DIR"), "/midimon"))),
    ("DECK", include_bytes!(concat!(env!("USER_BIN_DIR"), "/deck"))),
    ("HELLO", include_bytes!(concat!(env!("USER_BIN_DIR"), "/hello"))),
    ("SPIN", include_bytes!(concat!(env!("USER_BIN_DIR"), "/spin"))),
    ("CRASH", include_bytes!(concat!(env!("USER_BIN_DIR"), "/crash"))),
    ("ECO", include_bytes!(concat!(env!("USER_BIN_DIR"), "/eco"))),
    ("LS", include_bytes!(concat!(env!("USER_BIN_DIR"), "/ls"))),
    ("CAT", include_bytes!(concat!(env!("USER_BIN_DIR"), "/cat"))),
    ("NAMBENCH", include_bytes!(concat!(env!("USER_BIN_DIR"), "/nambench"))),
    ("TELA2", include_bytes!(concat!(env!("USER_BIN_DIR"), "/tela2"))),
    ("FC", include_bytes!(concat!(env!("USER_BIN_DIR"), "/fc"))),
];

/// Procura "/BIN/NOME" (sem diferenciar maiúsculas).
pub fn lookup(path: &str) -> Option<&'static [u8]> {
    let path = path.trim_start_matches('/');
    let (dir, name) = path.split_once('/')?;
    if !dir.eq_ignore_ascii_case("BIN") {
        return None;
    }
    FILES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, data)| *data)
}
