# Testes automáticos no cartão (um roteiro por sessão)

Objetivo: o usuário roda **um único comando no Pi** e todas as sessões recebem seus resultados, sem fotografar telas.

```
Pi 500:      source /testes.sh                      (roda o roteiro de cada sessão e grava o resultado em /dados)
Windows:     .\scripts\testes-colher.ps1            (só LÊ o cartão: copia só o pacote atual de /dados/testes para out\testes\AAAAMMDD-HHMMSS; -Tudo traz os pacotes antigos)
Cada sessão: lê out\testes\<AAAAMMDD-HHMMSS>\<sessao>\resultado.txt (a pasta datada; out\testes\ultimo é só cópia de conveniência)
```

O painel de gestão (aba **Testes**, http://localhost:8770/#testes) mostra o último resultado de cada sessão.

## Regras

1. **Nenhuma sessão grava no cartão.** Os roteiros vão na imagem local (`sdcard\files\testes\<sessao>\teste.sh`, que o
   `sd-stage` copia para `/testes/<sessao>/teste.sh` na raiz do cartão) e o usuário grava a imagem como sempre.
   Os **resultados** nascem no Pi, em `/dados/testes/<sessao>/` (partição exFAT `DADOS`); o `sd-install` não mexe nela.
2. **Nomes das sessões (pastas):** cada pasta de `sdcard/files/testes/` é uma sessão (`sh`, `dados`, `gfx`, `rig`, `rede`, `cartao`, `mem`,
   `usb_portas`, `update` (rede real + pacote assinado, `docs/UPDATE.md`; pacote próprio com `sd-stage.ps1 -Plano update`), mais dezenas de `rig_*`...); o plano da rodada é o arquivo `testes/lista.txt` (um nome por linha, com argumentos). Acrescentar uma sessão = acrescentar o nome em `/testes/lista.txt`.
3. **Contrato do roteiro** `/testes/<sessao>/teste.sh`: recebe em `$1` a pasta de resultados (`/dados/testes/<sessao>`,
   já criada pelo `/testes.sh`). Deve:
   - gravar tudo nessa pasta (só comandos **internos** redirecionam hoje: `echo`, `ls`, `cat`, `set`, `date`...; um app
     de `/bin` que precise deixar resultado deve gravar o próprio arquivo com `ulib::fs`, por exemplo aceitando um
     argumento de saída; um arquivo de texto cresce até 24 KiB, então use vários arquivos);
   - escrever `resultado.txt` com **a primeira linha** `RESULTADO <sessao> <OK|FALHA|PARCIAL> <passou>/<total>` e depois
     uma linha por verificação: `OK nome`, `FALHA nome: o que se viu` ou `INFO nome: valor` (medidas, versões);
   - ser **automático e finito**: nada que exija o usuário (cabo, guitarra, tecla) e no máximo ~60 s por roteiro. O que
     for manual fica como linha `MANUAL nome: o que o usuário precisa fazer` (não conta no total);
   - terminar com `exit 0` mesmo se houver falhas (a falha é registrada no `resultado.txt`, não no código de saída).
4. **O `/testes.sh`** (de responsabilidade da sessão do shell) para cada nome em `/testes/lista.txt`: cria a pasta, anota
   a hora, roda o roteiro e, se ele não escrever `resultado.txt` (travou, não existe), grava `RESULTADO <sessao> FALHA 0/0`
   com o motivo. No fim grava `/dados/testes/resumo.txt` com o `/pacote.txt` (número e commit do pacote testado), a hora e
   uma linha por sessão. Cada execução apaga o `resultado.txt` anterior da pasta antes de rodar.
5. **O `testes-colher.ps1`** (sessão do `/dados`) acha o volume `DADOS` (somente leitura), copia de `\testes` só as sessões do pacote atual
   (`quando.txt` com `pacote #N`, mais `semente`, `cartao`, as sessoes da linha `plano:` do `resumo.txt` do mesmo pacote e as pastas `<sessao>_hist` e `<sessao>_b<N>` (por boot, ex.: `rtl_decomp_b1`); `-Pacote N` escolhe outro, `-Tudo` traz as antigas) para
   `out\testes\AAAAMMDD-HHMMSS\` com robocopy `/MT`, confere a pasta datada contra a origem (nomes, tamanhos e SHA-256 no modo de pacote) e replica
   em `out\testes\ultimo\` (só conveniência; `-SemUltimo` dispensa). Mostra os segundos de cada fase. Nunca escreve no cartão. Cada sessão lê só a sua pasta datada.
6. **Tudo o que o teste precisa vai no pacote** (decisão do usuário): arquivos de teste, modelos, amostras, scripts auxiliares,
   apps de apoio. O usuário **não** copia nada à mão para o cartão. Arquivos de apoio vão em
   `sdcard\files\testes\<sessao>\` (viram `/testes/<sessao>/...` na partição FAT) e o roteiro os copia para `/dados`
   quando precisar (o `sd-install` não escreve no `/dados`). Arquivos grandes (por exemplo 16 MiB para o `rdbench`) não
   devem inflar a imagem: o próprio roteiro os **gera** em `/dados/testes/<sessao>/` (e confere o tamanho/CRC), ou o app
   ganha uma opção de gerar o arquivo. Se um teste só puder rodar com algo que não está no pacote, o roteiro registra
   `FALHA ou MANUAL nome: falta <arquivo>` e a sessão corrige o pacote. Apps usados pelos testes **não** ficam em teclas do estúdio D6 (o pacote leva só os apps das teclas do Menu, decisão do usuário): a sessão lista os que precisa em `sdcard\files\testes\<sessao>\apps.txt` (um app por linha) ou, para várias pastas de uma vez, em `sdcard\files\testes\apps.txt` (`padrao: app app`, por exemplo `rig*: rig`). O `sd-stage.ps1` junta ao `APPS.TXT` os apps das sessões que estão no plano da rodada (`lista.txt` ou `-Plano`), antes do build, e então entram no kernel e no `bin\` do cartão; sessão fora do plano não leva app. O `d6-leanos-app.ps1` não é mais necessário para testes. Validação sem montar pacote: `scripts\qemu-apps-testes-test.ps1` (QEMU em worktree limpo; confere kernel = teclas do Menu + `apps.txt` do plano, nada além). Se mesmo assim algo não
   couber, o roteiro usa `test -f` e registra `INFO`.
7. **O que testar:** tudo o que a sessão consegue verificar sem ajuda do usuário (comandos, arquivos, tamanhos, hashes,
   leitura de volta do que gravou, descritores USB, desempenho com limites, regressões que já pegaram). Um teste que
   falha no Pi mas passa no QEMU é exatamente o que este roteiro existe para mostrar.

## Tela: só `n/N descrição` (decisão do usuário, 2026-12-04)

Durante a rodada o usuário **não lê logs**: a tela mostra só uma linha por passo, descendo, e uma linha final.

```
1/9 96000 Hz: troca de taxa
2/9 96000 Hz: guarda 0 (60 s)
...
RESULTADO plano OK 9/9                      (ou)   RESULTADO plano FALHOU 7/9: 192000 Hz: guarda 0 (60 s)
```

- **N** = soma dos passos de todas as sessões do plano (`/testes/lista.txt`). Cada roteiro declara os seus com uma linha
  `#passos K` (comentário, em qualquer lugar do `teste.sh`) e chama `tstep descrição curta` K vezes, no início de cada passo
  (`rig_p1`: 9 = 3 taxas x troca/guarda 0/guarda 125 us; `rig_p3`: 90 aberturas). **Sem `#passos` a sessão inteira é 1 passo**
  e a linha é o nome da sessão (o `um.sh` a mostra ao começar). Passo longo = vários `tstep` (nunca uma linha que rola).
- Um passo **falha** se alguma verificação (`ck`/`ckeq`) falhar durante ele ou, valendo mais, se o **veredito do `resultado.txt`** da
  sessão não for `RESULTADO <sessao> OK` (FALHA/PARCIAL, mesmo escrito à mão pelo roteiro sem `ck`), se não gravar `resultado.txt`
  ou for cortado por tempo (`um.sh` marca com `tmarca`). A tela nunca dá OK para o que o `resultado.txt` dá como falha.
- **`PARCIAL` é neutro** (teste de vários reinícios, rodada intermediária: `update_ab_*`, `update_tryboot`): não conta como falha;
  se nada falhou e alguma sessão terminou PARCIAL, a linha final é `RESULTADO plano PARCIAL: rode source /testes.sh de novo`.
  FALHA (ou resultado ausente/cortado) continua falho e vence o PARCIAL (`RESULTADO plano FALHOU ...`). A linha final traz quantos passaram e o **primeiro** passo que falhou.
- Todo o resto (`OK`/`FALHA`/`INFO`, DIAG, a saída dos apps como `rig`, o resumo) vai **só** para os arquivos de resultado em
  `/dados/testes/` (`resultado.txt`, `ab.txt`...), que o `testes-colher.ps1` colhe. Não precisa mais de `cat` na tela.
- Mecanismo: `tquiet on` (no `/testes.sh`) liga o **modo mudo**: o `print!` do shell é descartado e o kernel descarta o que os
  outros processos escrevem na tela (`SYS_QUIET`, 49; só o shell dono imprime). O mudo some quando o shell sai e volta ao prompt
  (Ctrl+C no meio não deixa a tela muda). Builtins do shell: `tconta` (N), `tabre SESSAO`, `tstep DESCRICAO`, `tmarca`, `tfecha`,
  `tfim` (linha final e desliga o mudo). `scripts\qemu-testes-test.ps1` confere no QEMU que a tela tem **só** essas linhas.
- **Progresso de dentro de um programa (rodada longa):** um app mudo publica o próprio passo com `ulib::passo("par 3 de 8")`
  (uma linha, ~200 bytes): o kernel a mostra como `n/N par 3 de 8` (passa pelo mudo) e avança o contador do plano; o shell o
  adota no próximo `tstep`/`tfecha`/`tfim`. O roteiro conta esses passos no `#passos K` da sessão (ex.: `rig_p2b` com 8 pares =
  `#passos 8`, uma chamada só do `rig`, que chama `ulib::passo` a cada par). Sessão que só tem passos de filhos falha na linha
  final com o nome da sessão se alguma verificação falhar ou o roteiro for cortado. Só o texto da linha vai à tela; o detalhe
  continua nos arquivos. Sem plano (app rodado à mão) `passo` imprime só o texto. Teste: `hello passo texto` (o
  `qemu-testes-test.ps1` confere).
- Para depurar vendo tudo: rode `source /testes/um.sh <sessao>` direto (sem plano e sem mudo) ou `tquiet off` no roteiro.

## Como o `/testes.sh` roda (implementação da sessão do shell)

- `source /testes.sh` lê `/testes/lista.txt`; para cada nome chama `source /testes/um.sh <nome>`, que cria `/dados/testes/<nome>`,
  apaga o `resultado.txt` antigo, roda `timeout $TS_LIMITE source /testes/<nome>/teste.sh /dados/testes/<nome>` (`TS_LIMITE`
  padrão 60 s: o shell corta o roteiro — `sleep`, `for`, programa de `/bin` — e segue) e, se não houver `resultado.txt`,
  grava `RESULTADO <nome> FALHA 0/0` + `FALHA roteiro: roteiro_ausente|nao_gravou_resultado (codigo N, limite S s)`.
- **A lista é o plano da rodada** (definido pela sessão gestora ao montar o pacote; o usuário sempre roda só `source /testes.sh`): uma sessão por linha, `sessao` ou `sessao args...` (os args vão ao `teste.sh` depois de `$1`, até 7); linhas vazias e `#` são ignoradas. O `resumo.txt` traz no topo `pacote:` e `plano:` (o conteúdo da lista).
- **`limite=SEGUNDOS`** em qualquer posição dos argumentos da linha do plano (limitado a 1..7200 com `clamp`; valores fora disso são ajustados, não recusados) troca o tempo máximo DAQUELA linha (padrão `TS_LIMITE` = 60 s; ex.: `rig_soak min=30 limite=2000`). O `um.sh` o consome (o `teste.sh` não o recebe). O shell só confere o prazo entre comandos, dentro do `sleep` e na espera de programas de `/bin`, e não trava o resto do sistema. Um roteiro longo deve gravar o `resultado.txt` incrementalmente (linha `RESULTADO ...` primeiro): se o prazo cortar, o resultado fica como está e o runner acrescenta `FALHA roteiro: cortado_por_tempo`; sem a linha `RESULTADO`, o que existir vira `parcial.txt` e o `resultado.txt` é `FALHA 0/0`. O `resumo.txt` mostra `limite N s` e `CORTADO POR TEMPO` em cada linha.
- **Cada execução começa com a pasta da sessão limpa**: o `um.sh` move `/dados/testes/<sessao>` para `/dados/testes/<sessao>.ant` (substitui a
  anterior) e cria a pasta vazia; os roteiros não precisam limpar restos nem ser tolerantes a eles (o `rm -r` do shell repete a listagem até esvaziar: pastas com centenas de arquivos). O `.ant` serve para comparar com a execução anterior.
- **Cada sessão roda sozinha**: `source /testes/um.sh <sessao>` funciona direto (o `um.sh` define `TS_LIMITE` = 60 se faltar e cria `/dados/testes`);
  o `/testes.sh` só repete isso para a lista. O `qemu-testes-test.ps1` confere esse caso.
- `resumo.txt`: `pacote: <o /pacote.txt>`, `atualizado: <hora>` e uma linha por sessão da lista que já tem resultado:
  `<1a linha do resultado.txt> | <hora da execução> | <pacote>`. É **refeito inteiro** (`/testes/resumo.sh`) a cada `um.sh` e a cada `/testes.sh`,
  então reflete sempre o `resultado.txt` atual de cada sessão, mesmo rodando uma sessão sozinha.
- O shell tem **`$(...)`**, **`$((conta))`**, `head`, `grep`, `timeout` e comandos que montam o `resultado.txt` sem contar na mão
  (`tstart`, `ck`, `ckeq`, `tinfo`, `tmanual`, `tend`; veja `docs/SHELL.md`). Um roteiro pode usá-los ou montar o arquivo à mão
  como o `gfx` faz; o contrato é só o formato do arquivo. `tend SESSAO ARQ` escreve `OK` se nenhuma verificação falhou, senão `FALHA`.
- Limites do shell que valem para os roteiros: script até 12 KiB, 8 níveis, 28 variáveis (as que o roteiro cria ficam depois dele:
  faça `unset`), linha até 256 caracteres depois de expandida, arquivo de texto redirecionado até 24 KiB.
- Teste no PC: `.\scripts\qemu-testes-test.ps1` (QEMU com cartão FAT32 + exFAT simulado; ~3 min).

## Autorun: o boot já entra no plano (pedido do usuário, 2026-12-05)

- O pacote leva `/autostart` (`sh autorun`): o LeanOS liga direto no shell em vez do menu, e o shell roda o `/init.sh`.
  Com o argumento `autorun`, ele roda o `/init.sh` mesmo com estado restaurado (`/state/sh.bin`); aberto pelo menu, continua como antes
  (só sem estado). A tecla Menu sai para o home, como sempre.
- A lógica fica no próprio `/init.sh`, sem outro `source`: cada nível de script gasta pilha do `sh` (64 KiB), e com um nível a
  mais (init > autorun > testes > um > teste) o `sh` estourou no QEMU.
- **Uma vez por pacote:** o `/init.sh` roda `source /testes.sh` e, quando o plano **termina sem PARCIAL**, grava em
  `/dados/testes/autorun.txt` a linha `montado:` do `/pacote.txt` (única por pacote), sem espaços: no `sh`, `test "$A" = "$B"` com valores de `$(...)` com espaços dá falso mesmo com textos iguais (medido no QEMU). No boot seguinte, com o mesmo pacote, mostra só
  `testes do pacote #NNNN ja rodaram; para repetir: source /testes.sh` e fica no shell. Pacote novo = roda de novo.
- **PARCIAL roda de novo no próximo boot**: é o caso dos testes que reiniciam o Pi entre rodadas (`update_ab_ciclo`), que antes
  pediam `source /testes.sh` à mão depois de cada reinício. Um reinício no meio do plano (queda) também roda de novo; o `um.sh`
  guarda a execução anterior em `<sessao>.ant`.
- **Cancelar sem tirar o cartão:** Ctrl+C na contagem de 5 s (ou entre linhas do roteiro) cai no shell. Para desligar de vez:
  `touch /dados/sem_autorun` (apagar o arquivo religa).
- **Sem `/dados`:** uma linha de ERRO e o shell. O `/init.sh` roda uma vez por boot, então não há laço.
- **Estado do `sh` (defeito do #0193, 2º boot repetiu o plano) [hipótese H-cheio, teste no QEMU]:** o `sh autorun` restaura
  `/state/sh.bin` com as variáveis de todos os boots anteriores (o menu salva ao sair) e a tabela do `sh` tem 28. Cheia, as `TA_*`
  não gravavam e a comparação com o marcador falhava. Agora o `/init.sh` faz `unset` das variáveis dos roteiros do cartão, guarda
  `env` e o estado em `/dados/testes/autorun_env.txt` e `autorun_sh_estado.bin` (a colheita traz), e, se não consegue ler o pacote
  ou o marcador, **não roda** (ERRO e shell). O `sh` passou a dizer `ERRO: ... tabela de variaveis cheia` em vez de falhar calado
  (ok do usuário, 2026-12-05). Teste: `qemu-autorun-test.ps1 -EstadoDe <serial do boot 1> -Cheio 24`.
- **`/autostart` de um teste** (P3, `rig p3boot`): o pacote desse plano traz o seu `/autostart` no lugar deste, e quem manda é o teste.
- **Tela:** uma linha antes do plano (`testes do pacote #NNNN em 5 s (Ctrl+C cancela)`), depois só `n/N descrição` e `RESULTADO`.
- Teste no PC: `.\scripts\qemu-autorun-test.ps1` (quatro boots no mesmo cartão simulado: roda, não repete, `sem_autorun`, PARCIAL, pacote novo, `sh autorun` com estado restaurado e `sh` sem `autorun`).

## O app `testes` (substitui `/testes.sh` + `um.sh` + `eachline`; proposta do Lab, 2026-12-05)

Motivo: o #0199 inteiro falhou porque o `eachline` do sh lê no máximo 1023 B e o plano tinha 1490 B. O executor virou um app Rust
(`user/src/bin/testes.rs`), uma peça a menos no sh. `testes autorun` é o que o `/init.sh` chama; `testes` sozinho roda o plano sem marcador.

- **Plano**: `/testes/lista.txt` lido por inteiro (até 64 KiB), mesmo formato `sessao [limite=SEG] [args]`; `#` e linhas vazias ignoradas.
  `limite=` fora de 1..86400 ou inválido não é cortado em silêncio: vale o limite ajustado/padrão (60 s) e o AVISO vai ao log.
- **Execução**: cada sessão roda em um `sh script LIMITE /testes/<sessao>/teste.sh /dados/testes/<sessao> args` (shell novo: tabela de
  variáveis e pilha zeradas; o `timeout` do sh corta o roteiro e seus filhos, código 124). O app mata o sh se ele passar do limite + 30 s.
  Os `teste.sh` não mudam.
- **Arquivos** (iguais aos de antes, para o `testes-colher` e o Lab): `<sessao>/resultado.txt`, `parcial.txt`, `quando.txt`, `dmesg.txt` (`klog`),
  `<sessao>.ant`, e `/dados/testes/resumo.txt`. Não grava `rodada.txt`.
- **Log**: `/dados/testes/autorun.log`, o MESMO arquivo que o `/init.sh` abre (um por boot, o anterior em `.ant`); o app acrescenta
  `AAAA-MM-DD HH:MM:SS testes: ...` por evento (decisão do autorun, plano lido, cada sessão com limite efetivo e argumentos, código de saída e
  motivo, fim do plano, marcador) e regrava o arquivo inteiro a cada evento (o fs não tem append; limite de 56 KiB, depois "LOG CHEIO").
- **Marcador** `/dados/testes/autorun.txt`: só com o plano inteiro rodado e sem PARCIAL; sem ler pacote ou marcador, não roda. PARCIAL (por exemplo o
  `update_ab_ciclo` entre reinícios) não grava o marcador: o boot seguinte roda de novo.
- **Tela**: `n/N sessao` e `RESULTADO plano OK|FALHA|PARCIAL k/K`. O n/N de passos fica no log e no `resultado.txt`.
- **Fallback**: o app sai com 0 ao rodar (qualquer veredito) ou ao decidir não rodar, e com **2 em erro de execução** (plano ilegível ou acima de
  64 KiB, sh que não inicia). Se `/bin/testes` não existe ou sai com 2, o `/init.sh` registra `FALLBACK` no log e roda a ponte antiga (`source /testes.sh`).
  O app precisa estar no deck: `sdcard/files/testes/apps.txt` tem `*: klog testes`.
- **Prova** (QEMU, só por log): `scripts/qemu-testes-app-test.ps1`. Plano > 1 KiB, corte por tempo, roteiro ausente, não repete, PARCIAL,
  reentrada (sessão que dá PARCIAL até a 3ª execução, emulando o `update_ab_ciclo` sem reiniciar de verdade) e os dois fallbacks.
- **Pendente**: contagem regressiva de 5 s com Ctrl+C dentro do app (hoje o Ctrl+C mata o app em primeiro plano e o boot segue para o shell); prova no Pi.

## Esqueleto de roteiro

```
# /testes/dados/teste.sh  (exemplo; $1 = /dados/testes/dados)
R=$1/resultado.txt
echo > $R
P=0; T=0
test -d /dados && echo OK dados_montado >> $R || echo FALHA dados_montado >> $R
...
echo INFO versao: $(cat /pacote.txt) >> $R      # $(...) existe (docs/SHELL.md)
exit 0
```

(Cada sessão adapta ao que o shell já aceita; ver `docs/SHELL.md`. O primeiro linha `RESULTADO ...` tem de ser a
**primeira** do arquivo: monte as linhas em um arquivo temporário e grave o resultado por último, ou reescreva o arquivo.)

## Sessão `rede` (pilha TCP/IP, driver gem-rp1, netdemo)

`/testes/rede/teste.sh` chama `netdemo selftest $1`: o próprio app grava `resultado.txt`, `info.txt` (o texto cru de `Net::info`:
placa, MAC, linhas `eth*` do driver) e, se houver internet, `http.txt` (começo da resposta do GET). Duração máxima ~45 s.

- **O `netdemo` precisa estar numa tecla do estúdio** (é o que leva o app e a `/lib/net` ao cartão; nada mais vai à mão). O
  roteiro confere `test -f /bin/netdemo`; sem ele grava `RESULTADO rede PARCIAL 0/0` e `MANUAL falta /bin/netdemo`.
- **Verificações** (OK/FALHA): `nic_presente`, `lib_net` (biblioteca carregada e mapeada), `placa_abre`, e no Pi `gem_responde`
  (MID da GEM), `phy_responde` (PHY no MDIO; se falhar, ETH_RST_N = GPIO 32 do RP1), `link` (1000 Mb/s full), `tx_quadros`,
  `dhcp`, `ping_gateway` (ARP + ICMP), `tcp_gateway_80` (conectar OU receber RST), `udp_bind`. `INFO`: placa, mac, phy_id,
  eth_rst_n_gpio32, contadores (rx/tx/TSR/RSR/NSR), ip, gateway, dns_servidor, `rx_quadros` (0 sem outro aparelho), `dns` e
  `http_get` (internet: sem ela ficam INFO), duração. `MANUAL`: `cabo` (sem link em 10 s) e `servidor_dhcp` (nenhum DHCP em 15 s).
- **Sem cabo / sem servidor** (por exemplo só o switch): resultado `OK` com INFO/MANUAL, nunca FALHA. Com cabo e DHCP, uma falha em
  `tx_quadros` ou `ping_gateway` mostra problema do driver.
- **Estado do driver do Pi (2026-12-02): VALIDADO no aparelho** (pacote #0042, `RESULTADO rede OK 14/14`): GEM (MID 0x70109),
  PHY BCM54213PE (id 0x600d84a2), link 1000 Mb/s full, DHCP (~7 s), envio e recebimento de quadros, ping no gateway, TCP,
  UDP, DNS e GET HTTP. (A 1ª e a 2ª execuções reais deram falso FALHA/INFO por um bug do texto, cortado em 96 bytes na
  `/lib/net`; corrigido no #0041. O ping medido em 20 ms era só a granularidade do `sleep(10)` do teste; agora o teste gira
  com `yield_now` e mede o tempo real.)
- **Topologia dos testes reais (2026-12-02):** Pi 500 → **switch gigabit** (LS1005G) → **roteador 10/100** (o MR3020 em modo
  WISP ou outro, não gigabit) → internet. O link de 1000 Mb/s do Pi é com o switch; o roteador é 100 Mb/s e pode somar
  alguns ms (principalmente em WISP). Por isso o `ping_gateway` é o **mínimo de 4 pings** (`INFO ping_rtts` traz min/max e
  quantas respostas) e dá para medir uma referência numa LAN gigabit: `netdemo selftest $1 ping=IP_DO_PC` grava
  `INFO ping_referencia`. A espera do teste gira com `yield_now` (o `sleep` só acorda a cada tick de 10 ms).
  **Referência (2026-12-02):** o PC do usuário foi ligado por cabo ao MESMO switch gigabit (192.168.1.102, DHCP do roteador,
  firewall liberando só o ping de 192.168.1.0/24). O plano da rodada põe `rede ping=192.168.1.102` em `/testes/lista.txt`; o
  `teste.sh` repassa `$2 $3 $4` ao `netdemo selftest`, que grava `INFO ping_referencia` (mín/máx). Se o PC não responder (IP
  mudou, firewall) é só INFO (0/4 respostas), nunca FALHA. (Antes o PC estava no Wi-Fi, em outra rede, e não servia de referência.)
- No QEMU `virt` o mesmo roteiro roda com `scripts/qemu-net-test.ps1` (servidor HTTP no PC, `http=10.0.2.2:8089/`).

## Formatos dos arquivos que uma colheita traz (para qualquer sessão saber o que ler)

Uma colheita é a pasta `out	estes\<aaaammdd-hhmmss>\` (cópia de `/dados/testes` do cartão). Ferramentas de leitura no Lab: `python lab.py analisar <colheita>`
(relatório completo: `domains/audio/colheita_report.py`) e `python lab.py analisar-update <colheita>` (update real: `analytics/update_leitura.py`).

| arquivo | quem grava | formato (uma linha = um registro) | o que ler / cuidados |
|---|---|---|---|
| `autorun.log` | `init.sh` e o app `testes` | `aaaa-mm-dd hh:mm:ss <texto>` (hora do relógio do Pi); por linha do plano: `testes: n/N sessao [s]: limite L s, args ...` e `... terminou com codigo C em T s; RESULTADO ...`; no `um.sh`: `um.sh: <s>: limite N s ...`; `sem progresso ha N min` a cada minuto parado (parado = nada mudou na pasta da sessao NEM nas subpastas dela, um nivel abaixo, e o contador de passos nao andou; antes do #0213 o vigia olhava so a pasta de topo e avisava em falso enquanto o autoconf escrevia em `real/`); avisos/erros do sh como linhas soltas | duração por linha = diferença das horas; código 124 = cortado pelo limite; arquivo é reescrito inteiro a cada evento (teto 56 KiB) |
| `resumo.txt` | `testes`/`testes.sh` | `pacote: pacote #NNNN`, `atualizado: <data hora>`, `plano: <linhas>`, `log: ...`, depois uma linha `RESULTADO <sessao> OK\|FALHA\|PARCIAL k/K \| <data hora> \| pacote #NNNN \| limite L s` por sessão | primeira fonte para saber o que rodou |
| `<sessao>/resultado.txt` | `ck`/`ckeq`/`tfecha` do roteiro | 1ª linha `RESULTADO <sessao> OK\|FALHA\|PARCIAL k/K`; depois `OK nome: texto`, `FALHA nome: texto`, `MANUAL nome: texto` (precisa de olho/ação humana), `INFO chave: texto` (medida ou contexto, não verifica nada) | `INFO` carrega os números medidos; `FALHA` e `MANUAL` pedem leitura; limite do arquivo 60 KiB (acima disso o syscall de gravação perde o arquivo: ver `varre_parcial.txt`) |
| `<sessao>/parcial.txt`, `quando.txt`, `dmesg.txt` | `tparcial`, `testes`, klog | `parcial.txt` = resultado até o corte; `quando.txt` = `pacote #NNNN` e hora; `dmesg.txt` = log do kernel da sessão | `quando.txt` assina o pacote para o `lab analisar` |
| `rig_core1/<aN>/resultado.txt` | `rig varre` | `INFO varre: lead 0 us bloco fixo\|var [aquecimento] atraso X us passo i: ... cliques, direto/cadeia min p50 p95 p99, violacoes, erros +E underruns +U perdas P => ESTAVEL\|...`; `INFO varre_integridade: ... perdidos na entrada N, sequencia OK, bit a bit sim\|nao`; `INFO varre_pacotes: ... IN ok i erro e missed m overrun o esperados x faltando f \| OUT submetidos s concluidos c pendentes p erro e missed m underrun u`; `INFO varre_traco`, `varre_blocos`, `varre_orcamento` | contadores em pacotes USB; faixa `63+` do histograma de quadros por chamada conta como 63 (limite inferior): não usar para calls/mf (calls/mf = chamadas / (duracao_ms × 8)) |
| `autoconf/resultado.txt` | `autoconf` (verificações da sessão) | como `resultado.txt` acima; `INFO real_camada_N: camada N (...): OK\|FALHA\|nao medido\|parcial ...`, `INFO real_confianca`, `real_sugerido`, `real_veredito` | camadas 1–4 do autoconf; confiança e sugestão são do autoconf, não hipótese nossa |
| `autoconf/real/relatorio.txt`, `cenarios.csv`, `sugestao.cfg` | `autoconf` | `cenarios.csv`: cabeçalho `medida,candidato,rotulo,guarda_us,carga_us_mf,cliques,cadeia_p50_us,cadeia_p99_exploratorio_us,cadeia_max_us,jitter_us,patamares,perdas,underruns,sequencia,bit_a_bit,...`; `relatorio.txt`: texto por fase (fronteiras, candidatos, resultado); `sugestao.cfg`: chave=valor | p99 de passo com menos de 1000 cliques é exploratório; leitura: `python lab.py analisar` |
| `autoconf/real/patamares.txt` (do #0201) | `autoconf` | uma linha por PASSO, separada por espaço, 9 campos: `medida candidato rotulo passo guarda_us carga_us_mf cadeia_p50_us patamar integro`; `rotulo` com `_` no lugar de espaço; `patamar = round(p50 / 125)` (múltiplos de 125 µs); cabeçalho começa com `#` | patamar é calculado do p50 (inteiro); `integro` = integridade do passo |
| `update_real/resultado.txt` | `update real` | `RESULTADO update_real OK\|PARCIAL\|FALHA k/K` e as verificações (`pendente`, `sem_orfaos`, `marca`, `slot`, `pacote_instalado`, `instalado_txt`) repetidas a cada boot | boot em tryboot = `slot` PARCIAL esperado (regra do #0201); no #0200 saía FALHA; veredito final só no 2º boot normal |
| `update_real/progresso.txt`, `update_dados/progresso-acum.txt` | `update` | `<uptime ms> ms: texto`; o uptime volta a ~0 a cada boot (o acumulado fica em `/dados/update`) | um recuo do uptime = novo boot; `hash FAT: copia em N ms`, `hash: pedaco ...` medem a verificação |
| `update_dados/ultimo.txt` | `update` | `RESULTADO update: pacote #NNNN INSTALADO no cartao (kernel no slot x, N arquivos trocados)` ou o motivo da recusa | decide se instalou |
| `update_dados/update_ab_ciclo.log`, `update_ab_include.log` | testes do A/B | `OK nome: ...`, `MANUAL reinicio: ...`, `INFO ...` | `MANUAL reinicio` = o ciclo pede boot; rode `source /testes.sh` de novo |
| `out	estes\cf\<NNNN>
<n>\<nome>` | `scripts\cf-log.ps1` | cópia dos `.txt`/`.log` que o Pi enviou ao Worker de retorno (rodada `r<n>`) | só existe depois de baixar (precisa da chave de leitura) |

Regras de leitura: medido é dado; interpretação e causa são hipótese (H1, H2...) com o que sustenta, o que refutaria e o teste que decide; todo número com unidade
e N; percentil sempre com a definição (`docs/PERCENTIS.md`).

## Pacote que estreia o app `testes` no Pi: plano e o que a colheita deve mostrar (proposta do Lab, 2026-12-06)

Plano: `sdcard/planos/testes_app.txt` (semente 60 s, sh 120 s, plugins_custo 240 s, plugins_custo_alt 300 s; menos de 1024 bytes por causa do sd-stage).
É a "colheita curta no Pi" que decide se o app pode ficar: nada de rig, nada de autoconf, minutos em vez de 1 hora.

O que a colheita DEVE mostrar (qualquer item ausente = o app não está provado no Pi):
1. `autorun.log`: `boot: /init.sh (autorun)`, `init: pacote [...]`, linha `inicio (autorun): pacote [pacote #NNNN]` (é o app, não o `testes.sh`: não aparece `FALLBACK`),
   quatro pares `n/4 sessao [...]: limite L s` + `terminou com codigo 0 ... RESULTADO ... OK`, e `plano completo: linhas rodadas 4 de 4: marcador [...] gravado`.
2. Cada linha do `autorun.log` com a hora; duração por sessão (do log) bem abaixo do limite: semente ~2 s, sh ~40 s, plugins_custo ~1 s, plugins_custo_alt poucos s.
3. `resumo.txt`: quatro linhas `RESULTADO <sessao> OK k/K | <data hora> | pacote #NNNN | limite L s`, com K esperado: semente 4/4, sh 87/87, plugins_custo 8/8, plugins_custo_alt (K do `#passos` do teste.sh: 2 passos de tela).
4. `colheita.txt` (carimbo do app): `<data hora> | pacote #NNNN | sessoes: semente sh plugins_custo plugins_custo_alt`.
5. `quando.txt` de cada sessão com o MESMO `pacote #NNNN` do `colheita.txt`; pasta com `quando.txt` de outro pacote = herdada (o report marca HERDADO).
6. Nenhuma linha `sem progresso ha N min` (o plano roda em minutos) e nenhuma `o sh nao cortou no limite; app matou o sh`.
7. `autorun.txt` (marcador) com a linha `montado:` do pacote; reboot seguinte NÃO repete o plano (`testes do pacote ja rodaram`).
8. Tela (foto/vídeo do usuário, se houver): linha `hh:mm:ss n/N sessao` e `hh:mm:ss RESULTADO plano OK 4/4`; barra de status do Player `passo i/N`.

Como a colheita NÃO herda resultado antigo (o #0201 trouxe `rig_core1` e `update_*` do #0200): o app grava `/dados/testes/colheita.txt` ao começar o plano
(pacote, hora, sessões), e cada sessão grava `quando.txt` com o pacote. O report (`python lab.py analisar <colheita>`) só trata como desta colheita a sessão que
está no `autorun.log` E cujo `quando.txt` tem o pacote da colheita; o resto sai como HERDADO, fora das conclusões, e `analisar-update` devolve HERDADO quando
`update_real` e `update_dados` são idênticos aos de uma colheita anterior. Nada é apagado do cartão (a pasta antiga continua lá, só deixa de contar).

### Arquivo dos pacotes anteriores: `/dados/testes_arq` (gestora 2026-12-07 10:39; a partir do #0220)

As colheitas estavam lentas: a `\testes` do #0217 tinha 4104 arquivos e 339 MB, a maior parte de pacotes antigos (rig_lcpc1b 91 MB + `.ant` 91 MB, autoconf 43 MB, 97 pastas).
- **Quando arquiva:** no autorun, quando o app `testes` decide rodar um pacote NOVO (marcador diferente). Antes do plano, ele move tudo o que está em `/dados/testes` para `/dados/testes_arq/p<número do pacote anterior>/`.
  - Isso inclui as pastas de sessão, os `<sessao>.ant`, o `resumo.txt` e o `colheita.txt`.
  - O número vem do `colheita.txt` antigo (`pacote #0218` vira `p0218`). Sem ele, a pasta é `psem_numero`; se a pasta já existir, ganha `_2`, `_3`...
- **O que fica em `/dados/testes`:** o `autorun.log` e o `autorun.log.ant`, o marcador `autorun.txt` e o que o `/init.sh` deste boot já gravou (`autorun_env.txt`, `dmesg_boot.txt`, `autorun_sh_estado.bin`).
- **Como move:** `rename` do exFAT (mesmo volume, sem copiar dados, também pastas). Se o rename falhar, faz cópia arquivo por arquivo; a origem só é apagada depois de conferir que o tamanho é igual.
  - Uma falha deixa o item em `/dados/testes`, com uma linha `arquivo: FALHOU ...` no log.
  - Nada é apagado: tudo continua no cartão.
- **Rodada repetida do mesmo pacote** (plano PARCIAL, sem marcador): o `colheita.txt` é do mesmo pacote, então nada é arquivado e as sessões se sobrepõem como antes.
- `testes` manual (sem `autorun`) não arquiva.
- **Log:** uma linha por arquivamento no `autorun.log`: `arquivo: N item(ns) do pacote anterior [0218] movidos para /dados/testes_arq/p0218 (R por rename, C por copia verificada), F falha(s), T ms`.
- **Colheita:** o `testes-colher` copia só `\testes`, então leva só o pacote atual. Os antigos ficam em `\testes_arq` no volume DADOS (recuperáveis no PC copiando essa pasta).
- **Prova:** `scripts\qemu-autorun-test.ps1`. Em 3 pacotes seguidos no mesmo cartão (TESTE, TESTE2, TESTE3):
  - `sh` vai para `pteste`; `parc` e `ok` vão para `pteste2`;
  - o `ok` do pacote atual fica em `/dados/testes`, e o log e o env do boot também ficam.

Limitação conhecida do app (registrada 2026-12-06): só o `sh` de cada sessão tem watchdog (o app mata o `sh` em limite + 30 s, provado no QEMU com uma sessão que
trava no `read`). O app `testes` INTEIRO não tem watchdog: um laço infinito dentro dele não é cortado por ninguém, e o fallback do `init.sh` só cobre saída com
código 2 ou app ausente, não travamento. Por isso a estreia no Pi é um plano curto de minutos; se a tela parar sem `sem progresso ha N min` avançando, o app travou.
