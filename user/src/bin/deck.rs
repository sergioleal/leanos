//! deck: usa o FIFINE AmpliGame D6 (15 teclas com tela LCD) como painel do LeanOS.
//!
//! Mostra o layout configurado (perfil, páginas e ícones, exportados do estúdio
//! do usuário: veja user/deck_assets/README.md) e trata as teclas. As teclas do
//! tipo "page" navegam de verdade; as demais ações (abrir app, atalho, mídia...)
//! eram do Windows e ainda não têm equivalente no LeanOS: por enquanto só avisam
//! na tela qual tecla foi apertada. 'q' no teclado encerra e apaga as teclas.
#![no_std]
#![no_main]

use ulib::println;

ulib::entry!(main);

struct Key {
    label: &'static str,
    kind: &'static str,
    value: &'static str,
    /// JPEG 100x100 já girado 180 graus, como o aparelho espera.
    jpeg: &'static [u8],
}

struct Page {
    name: &'static str,
    /// Em ordem visual (0 = canto superior esquerdo); `None` = tecla vazia.
    keys: [Option<Key>; 15],
}

struct Profile {
    name: &'static str,
    pages: &'static [Page],
}

// PROFILES: gerado a partir do d6-layout.json.
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/deck_assets/layout.rs"));

fn main() {
    if !ulib::deck_present() {
        println!("deck: nenhum D6 encontrado. Ligue-o numa porta USB, espere uns segundos e veja 'lsusb'.");
        return;
    }
    let pages: usize = PROFILES.iter().map(|p| p.pages.len()).sum();
    println!("[deck] D6 conectado: perfil '{}', {pages} paginas. 'q' sai.", PROFILES[0].name);

    ulib::deck_brightness(80);
    let (mut p, mut g) = (0usize, 0usize);
    show(p, g);
    loop {
        // 'q' sai; F1..F15 = teclas 1-15 do D6 (as teclas do layout).
        if let Some(c) = ulib::try_getchar() {
            if c == b'q' {
                break;
            }
            if let Some(pos) = ulib::app::fkey_pos(c) {
                if on_press(&mut p, &mut g, pos) {
                    show(p, g);
                }
            }
        }
        match ulib::deck_event() {
            Some((pos, true)) => {
                if on_press(&mut p, &mut g, pos) {
                    show(p, g);
                }
            }
            Some(_) => {} // tecla solta
            None => ulib::sleep(10),
        }
    }
    ulib::deck_clear();
    ulib::deck_commit();
    // Espera o kernel mandar tudo ao aparelho antes de sair.
    for _ in 0..100 {
        if ulib::deck_pending() == 0 {
            break;
        }
        ulib::sleep(20);
    }
    println!("[deck] tchau");
}

/// Envia a página para o aparelho (apaga, manda as 15 imagens, confirma).
fn show(p: usize, g: usize) {
    let page = &PROFILES[p].pages[g];
    println!("[deck] pagina '{}' ({})", page.name, PROFILES[p].name);
    ulib::deck_clear();
    for (pos, key) in page.keys.iter().enumerate() {
        if let Some(k) = key {
            ulib::deck_image(pos, k.jpeg);
        }
    }
    ulib::deck_commit();
}

/// Trata uma tecla apertada. Retorna true se a página mudou (precisa redesenhar).
fn on_press(p: &mut usize, g: &mut usize, pos: usize) -> bool {
    let Some(key) = &PROFILES[*p].pages[*g].keys[pos] else { return false };
    println!(
        "[deck] tecla {:>2} (linha {}, coluna {}): {} -> {}",
        pos + 1,
        pos / 5 + 1,
        pos % 5 + 1,
        key.label,
        key.kind
    );
    if key.kind == "page" {
        let before = (*p, *g);
        goto(p, g, key.value);
        return (*p, *g) != before;
    }
    false
}

/// Navegação, igual à do estúdio: "Perfil: nome", "Próxima", "Anterior",
/// nome da página ou o número dela.
fn goto(p: &mut usize, g: &mut usize, value: &str) {
    let v = value.trim();
    if ulib::util::starts_with_ci(v, "perfil:") {
        let name = v[7..].trim();
        if let Some(i) = PROFILES.iter().position(|pr| pr.name.eq_ignore_ascii_case(name)) {
            *p = i;
            *g = 0;
        }
        return;
    }
    let pages = PROFILES[*p].pages;
    let n = pages.len();
    if ulib::util::starts_with_ci(v, "próx") || ulib::util::starts_with_ci(v, "prox") || v.eq_ignore_ascii_case("next") {
        *g = (*g + 1) % n;
    } else if ulib::util::starts_with_ci(v, "ant") || v.eq_ignore_ascii_case("prev") {
        *g = (*g + n - 1) % n;
    } else if let Some(i) = pages.iter().position(|pg| pg.name.eq_ignore_ascii_case(v)) {
        *g = i;
    } else {
        // Número da página (1, 2, 3...).
        let mut num = 0usize;
        for c in v.bytes().filter(u8::is_ascii_digit) {
            num = num * 10 + (c - b'0') as usize;
        }
        *g = num.saturating_sub(1) % n;
    }
}
