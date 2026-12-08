# LeanOS: regras para todas as sessões

## Escopo exclusivo (decisão do usuário, 2026-12-08): vale acima de todas as outras regras

O LeanOS é **um SO para processar streaming de dados (entrada e saída) com a mínima latência e de forma determinística**.
- **IO** (USB, GPIO, ...) entra e sai do SO; o **processamento** é uma **cadeia de plugins LOPS** (`docs/LOPS.md`).
- **A aplicação não importa** (áudio, vídeo, robótica...). O SO **não faz absolutamente nada além disso.**
- **Nada adicional pode ser acrescentado**: nenhum app, serviço, driver, recurso, teste ou análise que não sirva a esse
  caminho (IO → cadeia LOPS → IO). O código existente fora do foco **não é apagado**, mas fica **congelado** (sem novo
  trabalho) até o usuário decidir.
- Todo plano abre pelo funil: afeta o caminho IO → cadeia → IO? é controlável por projeto? qual benefício medido? qual o custo?
  Ciclo de trabalho: **adicionar um componente à cadeia → medir (latência, prazo de bloco, determinismo) → otimizar.**
- Instrumento novo no kernel só se um problema desse caminho ficar sem explicação pela medida simples. Escalonador: não mudar.
- Em dúvida se algo está no escopo: **não faça; pergunte à gestora.**
- **Sessões de apoio** (site, distribuição/Cloudflare, estúdio, documentação, análise) **não impactam o produto
  diretamente** e têm outra abordagem: não são congeladas e seguem com as próprias regras, mas **nunca acrescentam
  nada ao SO** nem mudam o que ele é; o que dizem do LeanOS deve refletir este escopo.

## Cartão SD: imagem local + um único script

- A **imagem local** do cartão é `out\sdroot\` (config.txt, leanos.img, `bin\`, modelos `.nbn`,
  `leiame.txt` e `MANIFEST.txt` com tamanhos, hashes e o commit de origem). Ela é uma cópia exata do
  que vai para a partição FAT do cartão.
- **Toda sessão altera só essa imagem local**, nunca o cartão: mude o código/dados, depois
  `.\scripts\sd-stage.ps1 -Build` (compila e remonta `out\sdroot`). Não edite `out\sdroot` à mão: ela
  é recriada do zero. Arquivo extra que precise estar no cartão (dados de teste etc.) vai em
  `sdcard\files\` (copiado para a raiz da imagem).
- **O único código que grava no cartão é `scripts\sd-install.ps1`**, que sincroniza `out\sdroot` com
  o cartão (copia só o que mudou, remove de `bin\` o que saiu, preserva o Linux). Nada de
  `Copy-Item`/`robocopy`/observador gravando direto em `D:`.
- **Exceção aprovada pelo usuário (2026-12-04, fase 3 do `docs/UPDATE.md`): o app `update` rodando NO Pi pode gravar a
  partição FAT**, e só ele, só a partir de um staging **completo e verificado** (assinatura Ed25519 do manifesto + SHA-256 de
  cada arquivo), só arquivos de sistema da allowlist, com A/B (`tryboot`) e volta automática: o cartão nunca pode ficar sem
  boot (o kernel/`config.txt` antigo só é trocado depois de o novo confirmar). No PC continua valendo: só o `sd-install.ps1`
  grava (nada de `Copy-Item`/`robocopy`), e **a sessão nunca grava, zera nem ejeta o cartão**: monta o pacote em `out\sdroot`, avisa
  a gestora com o procedimento exato **antes** de qualquer teste que mexa na FAT do Pi, e o usuário grava e roda.
- `sd-stage.ps1` e `sd-install.ps1` usam um mutex (`Global\LeanOSSdroot`): duas sessões não montam a
  imagem nem gravam ao mesmo tempo.
- **Antes de rodar `sd-install.ps1` no cartão real, pergunte ao usuário** (e use `-DryRun` para
  mostrar o que mudaria). Ejetar (`scripts\sd-eject.ps1 -Drive D:`, que descarrega o cache e confirma que
  a unidade sumiu) também só depois do "sim". Build e QEMU seguem sem pedir.
- O D6 do LeanOS fica no **Pi 500**, não no Windows: o estúdio (C:\tmp\d6, http://localhost:8766) só **edita** o perfil
  LeanOS. O painel **Cartão SD (LeanOS)** da UI web dispara os scripts (Montar imagem, Ver mudanças, Gravar,
  Ejetar, Tudo) via `scripts\sd-run.ps1 -Step status|stage|dryrun|install|eject` (acha o cartão removível
  sozinho; o `stage` também exporta o layout do estúdio para `sdcard\files\DECK`). Os apps se arrastam do painel "Apps do LeanOS" para as teclas (app fora de tecla não é gravado nem
  embutido no kernel; ver `user/APPS.md`). A confirmação de gravar é o
  `confirm()` do navegador. É o usuário clicando: não rode `sd-run` nem chame `/api/sd` por conta própria.
- **Zerar o cartão** (`scripts\sd-wipe.ps1`, botão "Zerar cartão…" do painel, passo `wipe`): apaga TODAS as partições e recria
  uma FAT32 só com o firmware do Pi (copiado antes para `sdcard\firmware`, fora do git; backup da partição em
  `out\sd-backup`). Exige digitar APAGAR no navegador e o UAC do Windows. **Nunca rode por conta própria.**
  `-DryRun` só valida o plano. Depois de zerar, é preciso Montar imagem + Gravar para instalar o LeanOS.
  O sd-wipe cria a FAT32 de boot (`-SizeGB`, padrão 1) e uma partição exFAT `DADOS` com todo o resto do cartão (até 2 TB;
  `-DataGB` limita), que o kernel monta como `/dados` (`docs/STORE.md`). O `sd-install` só mexe na FAT.

- **Historico dos pacotes:** cada `sd-stage.ps1` numera um pacote (`#0012`) e escreve em `historico\HISTORICO.md` (fora do git,
  o mais recente embaixo) o commit, os apps, o que mudou desde o pacote anterior (novos/alterados/removidos), os commits
  que entraram e as alterações ainda sem commit; cada `sd-install.ps1` acrescenta uma linha `gravado #NNNN em D:`. O cartão
  também leva `/pacote.txt`. **Antes de montar ou dizer "já está no cartão", leia o fim do `HISTORICO.md`** para saber o que
  subiu em cada pacote. Os manifestos completos ficam em `historico\pacotes\pNNNN.txt`.

## Outros
- **Nenhum app existe sem ícone.** Todo `user/src/bin/<nome>.rs` precisa de uma linha em `user/app_icons.txt`
  (`nome|emoji|rótulo|cor`; o `home` é do sistema e fica de fora). Sem ela o `scripts/build.ps1` falha, o estúdio D6
  mostra o app como "sem ícone" e não deixa pô-lo numa tecla. Ao criar um app, acrescente a linha na mesma hora.
- **Nomes de arquivo: minúsculas e case sensitive, como no Unix.** O FAT32 do kernel lê e grava nomes longos
  (VFAT, até 255 caracteres, caixa preservada) e compara os nomes IGUAIS: `Leia.txt` e `leia.txt` são arquivos
  diferentes. Os caminhos do sistema são sempre minúsculos: `/bin/<nome>`, `/lib/<nome>`, `/state/<nome>.bin`,
  `/init.sh`, `/dados`. Nunca escreva um caminho do SO em maiúsculas (nem compare com `eq_ignore_ascii_case`).
  O Windows não distingue a caixa: o `sd-install.ps1` renomeia no cartão o que ainda estiver em maiúsculas.
- Hexadecimal nas teclas do D6, Menu = tecla F; comentários em português; veja `user/APPS.md`.
- `user/deck_assets/` é gerada a partir do estúdio D6 (`C:\tmp\d6`), não mover.
