// Gera o linker script da placa escolhida e passa para o rust-lld.
fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out = std::env::var("OUT_DIR").unwrap();

    // Onde o kernel é carregado: Pi e QEMU raspi4b carregam em 0x80000; o
    // QEMU virt tem a RAM em 0x4000_0000 e carrega em RAM + 0x80000.
    let base = if std::env::var("CARGO_FEATURE_BOARD_VIRT").is_ok() { "0x40080000" } else { "0x80000" };
    let template = std::fs::read_to_string(format!("{dir}/linker.ld")).unwrap();
    let script = format!("KERNEL_BASE = {base};\n{template}");
    std::fs::write(format!("{out}/linker.ld"), script).unwrap();
    println!("cargo:rustc-link-arg=-T{out}/linker.ld");
    println!("cargo:rerun-if-changed=linker.ld");

    // Programas de usuário embutidos no kernel (compilados antes pelo scripts/build.ps1).
    let user = format!("{dir}/target/user/aarch64-unknown-none-softfloat/release");
    println!("cargo:rustc-env=USER_BIN_DIR={user}");
    // A lista vem dos arquivos de user/src/bin/*.rs: um programa novo entra sozinho no
    // /BIN embutido (e nos scripts, que leem a mesma pasta).
    let mut progs: Vec<String> = std::fs::read_dir(format!("{dir}/user/src/bin"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".rs").map(String::from))
        .collect();
    progs.sort();
    // Layout do estúdio D6 (LEANOS_DECK_DIR/APPS.TXT): só entram no /BIN embutido os programas que
    // estão em alguma tecla, mais o `home` (o menu, do sistema). Sem a variável, entram todos
    // (desenvolvimento e testes do QEMU).
    println!("cargo:rerun-if-env-changed=LEANOS_DECK_DIR");
    if let Ok(deck) = std::env::var("LEANOS_DECK_DIR") {
        let file = std::path::Path::new(&deck).join("APPS.TXT");
        println!("cargo:rerun-if-changed={}", file.display());
        if let Ok(text) = std::fs::read_to_string(&file) {
            let wanted: Vec<String> = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(str::to_uppercase)
                .collect();
            progs.retain(|p| p == "home" || wanted.contains(&p.to_uppercase()));
        }
    }
    let mut table = String::from("/// (nome em maiúsculas, executável ELF) — gerado pelo build.rs.
pub const FILES: &[(&str, &[u8])] = &[
");
    for p in &progs {
        table.push_str(&format!("    (\"{}\", include_bytes!(concat!(env!(\"USER_BIN_DIR\"), \"/{p}\"))),
", p.to_uppercase()));
        println!("cargo:rerun-if-changed={user}/{p}");
    }
    table.push_str("];
");
    std::fs::write(format!("{out}/programs.rs"), table).unwrap();
    println!("cargo:rerun-if-changed=user/src/bin");
    println!("cargo:rerun-if-changed=src/arch/boot.s");
    println!("cargo:rerun-if-changed=src/arch/vectors.s");
}
