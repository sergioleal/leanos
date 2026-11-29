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
    for prog in ["home", "calc", "shot", "sh", "midimon", "deck", "hello", "spin", "crash", "eco", "ls", "cat", "nambench", "tela2"] {
        println!("cargo:rerun-if-changed={user}/{prog}");
    }
    println!("cargo:rerun-if-changed=src/arch/boot.s");
    println!("cargo:rerun-if-changed=src/arch/vectors.s");
}
