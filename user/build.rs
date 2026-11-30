use std::{env, fs, path::Path};

fn main() {
    let dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    // Programas (src/bin/*.rs) usam user.ld; as bibliotecas compartilhadas (lib/<nome>.rs) usam
    // <nome>.ld, ligadas na janela de bibliotecas.
    if let Ok(rd) = fs::read_dir(format!("{dir}/src/bin")) {
        for e in rd.filter_map(|e| e.ok()) {
            if let Some(name) = e.file_name().to_str().and_then(|n| n.strip_suffix(".rs")) {
                println!("cargo:rustc-link-arg-bin={name}=-T{dir}/user.ld");
            }
        }
    }
    println!("cargo:rustc-link-arg-bin=gfx=-T{dir}/gfx.ld");
    println!("cargo:rustc-link-arg-bin=net=-T{dir}/net.ld");
    println!("cargo:rerun-if-changed=user.ld");
    println!("cargo:rerun-if-changed=gfx.ld");
    println!("cargo:rerun-if-changed=net.ld");
    println!("cargo:rerun-if-changed=src/bin");
    gen_version(&dir);
    gen_layout(&dir);
}

/// Versao do build para mostrar na tela dos apps: `<commit curto> <hora do build>` (LEANOS_VERSION).
fn gen_version(dir: &str) {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/refs/heads");
    let hash = std::process::Command::new("git")
        .args(["-C", dir, "rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "?".into());
    // Hora (UTC-3, Brasilia) do build, so HH:MM do dia, para distinguir builds do mesmo commit.
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let local = secs.saturating_sub(3 * 3600);
    println!("cargo:rustc-env=LEANOS_VERSION={hash} {:02}:{:02}", local / 3600 % 24, local / 60 % 60);
}

/// Escapa um texto para um literal Rust.
fn lit(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Layout das teclas do D6 exportado pelo estúdio (LEANOS_DECK_DIR/LAYOUT.TXT + ícones JPEG):
/// vira a tabela `PAGES` dentro do `ulib`, para o `home` montar o menu sem ler o cartão.
/// Sem a variável (ou sem LAYOUT.TXT) `HAS_LAYOUT` é false e o `home` usa o menu de registry.rs.
///
/// Formato (uma linha por item, sem acentos): `PAGE|nome` e `KEY|pos|tipo|valor|rotulo|ARQUIVO.JPG`.
/// Tipos usados: `leanos` (valor = /bin/nome, `reboot`, `off` ou `planejado`) e `page`.
fn gen_layout(manifest: &str) {
    println!("cargo:rerun-if-env-changed=LEANOS_DECK_DIR");
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("deck_layout.rs");
    let deck = env::var("LEANOS_DECK_DIR").ok().map(|d| {
        let p = Path::new(&d).to_path_buf();
        if p.is_absolute() { p } else { Path::new(manifest).join("..").join(p) }
    });
    let layout = deck.as_ref().map(|d| d.join("LAYOUT.TXT")).filter(|f| f.is_file());
    let (Some(deck), Some(layout)) = (deck, layout) else {
        fs::write(&out, "pub const HAS_LAYOUT: bool = false;\npub static PAGES: &[Page] = &[];\n").unwrap();
        return;
    };
    println!("cargo:rerun-if-changed={}", layout.display());

    let text = fs::read_to_string(&layout).unwrap();
    let mut code = String::from("pub const HAS_LAYOUT: bool = true;\npub static PAGES: &[Page] = &[\n");
    let mut open = false; // há uma página aberta
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.splitn(6, '|').collect();
        match f[0] {
            "PAGE" if f.len() >= 2 => {
                if open {
                    code.push_str("    ] },\n");
                }
                code.push_str(&format!("    Page {{ name: \"{}\", slots: &[\n", lit(f[1])));
                open = true;
            }
            "KEY" if f.len() == 6 && open => {
                let (pos, kind, value, label, file) = (f[1], f[2], f[3], f[4], f[5]);
                let action = match kind {
                    "page" => format!("Action::Page(\"{}\")", lit(value)),
                    "leanos" if value.to_ascii_lowercase().starts_with("/bin/") => {
                        // O estudio pode mandar /BIN/CALC: o sistema de arquivos distingue a caixa, entao vira /bin/calc.
                        format!("Action::App(\"{}\")", lit(&value.to_ascii_lowercase()))
                    }
                    "leanos" if value.eq_ignore_ascii_case("reboot") => "Action::Reboot".into(),
                    "leanos" if value.eq_ignore_ascii_case("off") => "Action::Off".into(),
                    "leanos" => "Action::Planned".into(),
                    _ => continue, // tipos do Windows (atalho, url...) não existem no LeanOS
                };
                let icon = deck.join(file);
                assert!(icon.is_file(), "icone do layout nao encontrado: {}", icon.display());
                println!("cargo:rerun-if-changed={}", icon.display());
                let icon = icon.to_string_lossy().replace('\\', "/");
                code.push_str(&format!(
                    "        Slot {{ pos: {pos}, label: \"{}\", action: {action}, icon: include_bytes!(\"{}\") }},\n",
                    lit(label),
                    lit(&icon)
                ));
            }
            _ => {}
        }
    }
    if open {
        code.push_str("    ] },\n");
    }
    code.push_str("];\n");
    fs::write(&out, code).unwrap();
}
