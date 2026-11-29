# Como criar um aplicativo do LeanOS

Um aplicativo é um arquivo em `user/src/bin/<nome>.rs`; o Cargo o transforma em `/BIN/<NOME>`
no cartão e embutido no kernel. Tudo que é comum a todos os apps mora em `ulib` (`user/src/lib.rs`)
e em `ulib::app` (`user/src/app.rs`).

## Esqueleto

```rust
#![no_std]
#![no_main]

use ulib::app::{self, Deck};
use ulib::println;

ulib::entry!(main);

const POS_MENU: usize = 14;                     // tecla do D6 (0 = canto superior esquerdo)
const ICONS: [(usize, &[u8]); 2] = [
    (0, ulib::icon!("meu_icone")),              // user/ui_assets/meu_icone.jpg
    (POS_MENU, app::ICON_MENU),
];

fn main() {
    let mut deck = Deck::new();                 // descarta toques que sobraram do menu
    loop {
        deck.tick(|| app::show_icons(&ICONS));  // a cada 1 s: liga/desliga do D6, envia ícones
        let mut idle = true;
        if let Some(c) = ulib::try_getchar() {
            idle = false;
            if Deck::is_quit(c) { break; }      // plano B: 'q', só quando não há D6
        }
        if let Some(pos) = deck.press() {       // só teclas apertadas
            idle = false;
            match pos { POS_MENU => break, _ => {} }
        }
        if idle { ulib::sleep(10); }
    }
    // A tela não é apagada: o menu guarda a última tela para o app de screenshot.
}
```

## Regras do sistema

- Navegação entre apps é pelo D6; toda tela tem uma tecla **Menu** que volta ao `home`.
  O teclado só é plano B quando o D6 está ausente.
- Teclas do D6 no teclado (plano B) e nas telas são sempre em **hexadecimal**, um caractere por
  tecla: posição+1 = 1-9, A-F (tecla 15 = F). Nunca exija dois dígitos.
- Sempre dormir (`ulib::sleep(10)`) quando não há o que fazer.
- Não apagar a tela ao sair (o screenshot depende dela). `print!("\x0c")` limpa ao entrar.
- Ícones: JPEG 100x100 já girado 180°, em `user/ui_assets/` (gerados por `scripts/make-ui-icons.py`).
  Ícones muito específicos de um app podem ter pasta própria (`calc_assets/`).
- Apps com ponto flutuante/NEON precisam de feature `fp` e build à parte (ver `user/Cargo.toml`, nambench).

## Registrar no menu

1. Adicione o app em `APPS` em `user/src/bin/home.rs` (nome, caminho, posição, ícone `launch_*`).
2. Para ícone de lançamento novo, inclua-o em `scripts/make-ui-icons.py`.
3. Teste: `scripts/qemu-test.ps1 -Features demo_deck`; depois no Pi 500.
