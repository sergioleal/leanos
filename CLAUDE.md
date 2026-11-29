# LeanOS: regras para todas as sessões

## Cartão SD: imagem local + um único script

- A **imagem local** do cartão é `out\sdroot\` (config.txt, leanos.img, `BIN\`, modelos `.NBN`,
  `LEIAME.TXT` e `MANIFEST.txt` com tamanhos, hashes e o commit de origem). Ela é uma cópia exata do
  que vai para a partição FAT do cartão.
- **Toda sessão altera só essa imagem local**, nunca o cartão: mude o código/dados, depois
  `.\scripts\sd-stage.ps1 -Build` (compila e remonta `out\sdroot`). Não edite `out\sdroot` à mão: ela
  é recriada do zero. Arquivo extra que precise estar no cartão (dados de teste etc.) vai em
  `sdcard\files\` (copiado para a raiz da imagem).
- **O único código que grava no cartão é `scripts\sd-install.ps1`**, que sincroniza `out\sdroot` com
  o cartão (copia só o que mudou, remove de `BIN\` o que saiu, preserva o Linux). Nada de
  `Copy-Item`/`robocopy`/observador gravando direto em `D:`.
- `sd-stage.ps1` e `sd-install.ps1` usam um mutex (`Global\LeanOSSdroot`): duas sessões não montam a
  imagem nem gravam ao mesmo tempo.
- **Antes de rodar `sd-install.ps1` no cartão real, pergunte ao usuário** (e use `-DryRun` para
  mostrar o que mudaria). Ejetar (`scripts\sd-eject.ps1 -Drive D:`, que descarrega o cache e confirma que
  a unidade sumiu) também só depois do "sim". Build e QEMU seguem sem pedir.
- O estúdio D6 (`C:\tmp\d6`, página **Cartão SD** do perfil Sérgio, tecla Dev→14) dispara esses passos
  por `scripts\sd-run.ps1 -Step stage|dryrun|install|eject|all` (acha o cartão removível sozinho; o
  `install` pede confirmação s/N no terminal). É o usuário apertando a tecla: não rode `sd-run` por conta própria.

## Outros
- Hexadecimal nas teclas do D6, Menu = tecla F; comentários em português; veja `user/APPS.md`.
- `user/deck_assets/` é gerada a partir do estúdio D6 (`C:\tmp\d6`), não mover.
