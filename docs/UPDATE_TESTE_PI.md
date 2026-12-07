# Teste da atualização pela Cloudflare no Pi: passo a passo

Objetivo: provar, no Pi de verdade, que o `update` baixa um pacote da Cloudflare, troca o kernel com segurança e, se o kernel novo
for ruim, volta sozinho ao kernel antigo. São duas rodadas: **sucesso** e **falha**. Tudo vai para arquivos de log; a tela do Pi
é só para acompanhar. Não precisa tirar foto da tela: quem lê os resultados são os arquivos colhidos e o retorno pela Cloudflare.

## Resumo de 1 passada (janela curta, cerca de 15 a 20 minutos)
Pacotes: sucesso **#0220**, falha **#0221** (só publicado depois do OK do sucesso). Cabo de rede ligado; cartão com número menor que o pacote.
1. `update apply verbose` e depois `update install verbose` (reinicia sozinho em tryboot).
2. Depois do boot, espere cerca de 1 minuto e o `RESULTADO update_hash` na tela. Não digite nada antes.
3. `update real /dados/testes/update_real marca=real1 conferir verbose` (esperado PARCIAL).
4. Reinicie uma vez (boot normal) e repita o comando do passo 3 (esperado `RESULTADO update_real OK`).
5. Desligue com `poweroff`; no PC: `.\scripts\testes-colher.ps1` e `.\scripts\cf-log.ps1 -Pacote 220`.
A rodada de falha (#0221) é outra janela: ver "Rodada de falha" abaixo. Antes de cada janela confira o `D:\pacote.txt` / `HISTORICO.md`: se o cartão passou de #0219, remonte com números maiores.

## Antes de começar
- O cartão tem um `update`: se for o antigo (#0200, só `instalar`), use `update instalar` no passo 2; o `update` novo (comandos `install` e `real`)
  chega junto com o pacote de sucesso, e é ele que roda os passos 4 e 5. Se o cartão já tiver o `update` novo, `install` também serve.
- O Pi está com o **cabo de rede ligado** e acha a internet (o `update` espera até 60 s o endereço da rede).
- Os dois pacotes de teste estão publicados no Worker, com números **maiores** que o do cartão (o `update` só instala número maior).
  Quem monta e confere é o script `scripts\pkg-teste-real.ps1` (sucesso: `-Marca real1`; falha: `-Marca ruim`); quem publica é o usuário,
  na aba do Terminal dele: `cd <pasta da worktree>; .\scripts\pkg-publish.ps1 -Site`.
- Números de hoje (cartão em **#0216**, commit `173c891`): sucesso = **#0220** (`marca=real1`, worktree `os-pkgteste`, publicado em 2026-12-07 09:22) e falha = **#0221** (`marca=ruim`, worktree **separada** `os-pkgteste-ruim`, montado e guardado, só publicado depois da rodada de sucesso OK). Os dois saem do mesmo commit `173c891`; só muda a marca do kernel (os binários não são idênticos byte a byte porque o caminho da worktree entra na compilação; o `bin/update` do pacote de falha nunca chega a ser instalado). Se o número do cartão passar de 220, o teste não acha pacote novo: remonte com números maiores (`pkg-teste-real.ps1 -Base <commit do cartão> -Numero <maior>`).
- O manifesto publicado pode diferir do guardado em `out\pkg-<marca>-manifest.txt` **só na linha `data`** (o `-Site` reconstrói e reassina o manifesto na hora de publicar; a lista de arquivos e hashes é a mesma). Vale o que está no Worker: confira com `curl` (hash do manifesto baixado).
- Publique **primeiro o de sucesso**. O da falha só depois de a rodada de sucesso fechar OK (o Worker serve sempre o pacote mais novo).

## Rodada de sucesso (kernel novo bom)
Digite no shell do Pi, um comando por vez, esperando cada um terminar (de 3 a 5 minutos por etapa é normal):
1. `update apply verbose`  
   Baixa o pacote e confere a assinatura e o SHA-256 de cada arquivo. No fim aparece que o pacote está pronto.
2. `update install verbose`  
   Grava o kernel novo no slot B e **reinicia sozinho** em modo de teste (tryboot).
3. O Pi sobe no kernel novo. Espere cerca de 1 minuto (o `update` confirma o kernel e instala os arquivos em segundo plano) **e espere aparecer `RESULTADO update_hash` na tela**: o plano do pacote roda o `update_hash` (até uns 20 s, sem reinício) no primeiro boot; digitar outro comando antes interrompe esse teste (foi o que aconteceu na colheita de 17:28).
4. `update real /dados/testes/update_real marca=real1 conferir verbose`  
   Resultado esperado: **PARCIAL** (o kernel confirmou, falta provar o slot permanente).
5. Reinicie o Pi **uma vez** (boot normal: desligar e ligar, ou o comando de reinício do shell) e rode **o mesmo comando** de novo.  
   Resultado esperado: `RESULTADO update_real OK`.

## Rodada de falha (kernel novo ruim)
1. `update real /dados/testes/update_real marca=ruim verbose`  
   Baixa o pacote, grava o kernel ruim no slot B e reinicia. O kernel ruim sobe mas **não confirma** (de propósito).
2. Quando o Pi estiver nesse kernel (pode ficar sem responder direito), **desligue e ligue** (tire da tomada e ponha de novo; não basta reset).
3. Depois do boot normal, rode **o mesmo comando** de novo.  
   Resultado esperado: `OK`, com o kernel antigo de volta (slot A), o `/pacote.txt` igual ao de antes e o registro `VOLTOU`.

Se o kernel ruim travar a ponto de não ligar mais: ciclo de energia; o kernel antigo está intacto.

## Onde ficam os resultados (sem foto)
No cartão, volume DADOS:
- `testes\update_real\resultado.txt` (primeira linha: `RESULTADO update_real OK|FALHA|PARCIAL`) e `testes\update_real\progresso.txt`;
- `update\progresso-acum.txt` (diário com o tempo desde o boot, em milissegundos), `update\update_real.log`, `update\ultimo.txt`.

No PC:
- `.\scripts\testes-colher.ps1` copia tudo (os arquivos de `update\` vão para `update_dados\` dentro da colheita);
- `.\scripts\cf-log.ps1 -Pacote <número>` traz o que o Pi enviou pela Cloudflare (se o cabo estava ligado e `retorno=on`).

## O que cada parada significa (hipóteses, não conclusões)
- Tela parada depois de `[rp1-eth] ... link 1000 full`: sem `verbose` o `update` não escreve nada na tela durante o DHCP e o download. Veja o
  `update\progresso-acum.txt`: a última linha diz em que etapa está ("rede: iniciando", "dhcp: ok em N ms", "baixando …", "baixado …").
- Sem `dhcp: ok` em 60 s: aparece `FALHA ... sem rede`; confira o cabo.
- Última linha `hash FAT: copiando …` sem `copia em N ms`: a cópia do kernel/arquivo da FAT para o `/dados` travou ou foi interrompida.

## O que o QEMU não cobre
O QEMU não tem disco exFAT (`/dados`), nem o firmware do Pi (tryboot), nem a rede real do Pi. Lá se testam só a lógica (`scripts\qemu-update-test.ps1`,
`cargo test` do `updcore`). A troca de kernel, a volta automática, o tempo de cópia na FAT e a rede só se provam no Pi.
