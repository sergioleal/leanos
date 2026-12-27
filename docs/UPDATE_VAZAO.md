# Vazão do download do `update` (análise e plano, 2026-12-27)

Escopo: o update é apoio (entrega de pacotes); nada aqui toca o caminho IO → cadeia LOPS → IO. Só análise: nenhum código de rede foi alterado.

## 1. O que foi medido

**Servidor (medido do PC, canal de teste, sem imprimir o token):** manifesto de 63.925 B / 620 arquivos (#0373); `leanos.img` = 8.311.760 B. O Worker responde em 0,06 a 0,13 s (TTFB) e entrega o `leanos.img` inteiro em ~1,2 a 1,4 s (**6 a 7 MB/s**), `CF-Cache-Status: HIT`. Um arquivo de 175 KB leva 0,11 s. Ou seja, o servidor não é o gargalo: **o Pi recebe a 1 a 4 % do que o PC recebe**.

**Pi (dados que existem nesta máquina):** o #0316 (pasta `out\testes\20261217-133315`, app com janela TCP de 8 KiB) e o relato do #0369 (tela: 111, 256 e 365 KB/s). Os arquivos de retorno dos #0369–#0371 **não estão em `out\testes\cf` aqui** (só 0218, 0255, 0301, 0306); se estiverem noutra pasta, falta o caminho.

| Arquivo (#0316) | Bytes | Tempo | KB/s |
|---|---|---|---|
| bin/cadeia | 653.568 | 1,43 s | 446 |
| bin/rig | 829.336 | 4,60 s | 176 |
| bin/nambench | 334.384 | 1,93 s | 169 |
| bin/netdemo | 201.152 | 1,81 s | 109 |
| bin/midimon | 157.008 | 2,00 s | 76 |
| bin/sh | 294.144 | 3,92 s | 73 |

O tempo **não cresce com o tamanho** (653 KB em 1,4 s; 294 KB em 3,9 s). Isso aponta para **paradas** (esperas de retransmissão ou de laço), não para uma taxa constante baixa. Retransmissão inicial do TCP costuma ser de ~1 s e cabe nos 1,4 a 3,9 s observados (hipótese, não medida).

**Achado novo, medido: o Worker de assets NÃO atende `Range`** (pedido `Range: bytes=0-1048575` volta HTTP 200 com o arquivo inteiro). Consequência: a retomada por segmentos (`56df5c1`) cai no download inteiro em produção (o app detecta e segue), então um download interrompido por prazo **recomeça do zero**.

## 2. Hipóteses do gargalo (do Pi)

| # | Hipótese | Sustenta | Refutaria / teste que decide |
|---|---|---|---|
| H1 | **Anel de recepção da GEM pequeno**: `RX_BUFS = 16` quadros de 2 KiB (`src/net/rp1_gem.rs`). Com janela TCP de 60 KiB chegam ~41 quadros em ~0,5 ms; se o app não passa no `poll` a cada ~150 µs, a GEM descarta, o TCP espera a retransmissão e a vazão despenca. Com a janela de 8 KiB (6 quadros) cabia, mas a latência por janela limitava | `RSR = 0x7` (BNA + overrun) já logo após o DHCP no #0316 (a GEM zera o RSR em `begin()`, na abertura da placa); variância por arquivo independente do tamanho | Zerar o RSR (escrita de 1 em cada bit) antes de cada arquivo e lê-lo depois: overrun **só durante** o arquivo sustenta; sem overrun refuta. Contar quadros recebidos x esperados (tamanho/1448) |
| H2 | **O app não vê a rede enquanto grava no /dados**: o laço lê do socket, grava (Writer exFAT) e só então volta ao `poll`; durante a gravação os quadros se acumulam no anel de 16 | O `perfil` por segundo (KB recebidos / ms gravando) já está no diário desde o `56df5c1` | Se `ms gravando` por segundo for alto (centenas de ms), sustenta. Teste direto: baixar um segmento de 1 MiB só em RAM (sem gravar) e medir |
| H3 | `yield_now` entre polls vazios devolve a CPU por até um quantum do escalonador (10 ms a 100 Hz) quando há outra tarefa pronta | `SYS_YIELD` troca de tarefa no núcleo (`task::yield_now`) | Registrar o maior intervalo entre dois `poll` e a contagem de yields por arquivo; se o máximo passar de ~1 ms, sustenta |
| H4 | Custo fixo por arquivo (handshake + Worker): no PC é 0,1 s. No Pi o `conexao` / `1o byte` já saem no diário (`56df5c1`) | — | Se `conexao + 1o byte` no Pi for ≪ 1 s, o tempo fixo não explica |
| H5 | Janela 8 KiB (limite = janela/RTT) | só valia até o `dc23c5c` (60 KiB); depois dele H1 passa a dominar | A mesma máquina com janela 60 KiB e anel 16 deve piorar ou não melhorar |

Não há evidência de que o `smoltcp` em si, o HTTP/1.0 ou o handshake por arquivo (0,03 s de conexão no PC) sejam o problema.

## 3. Opções, ordenadas por ganho/risco

| Ordem | Opção | Onde | Ganho esperado | Risco |
|---|---|---|---|---|
| 0 | **Medir antes** (M1 RSR/quadros por arquivo; M2 maior intervalo entre polls; M3 baixar 1 MiB só em RAM) | só app `update` (M1 usa a escrita diagnóstica de registrador que já existe) | decide H1/H2/H3 | nenhum no produto; é log |
| 1 | **Receber em RAM, gravar depois**: baixar cada pedaço (1 MiB) para um buffer estático com laço de `poll` sem gravar e sem `yield`; gravar no /dados com a conexão já fechada | só app | alto se H1/H2 (tira a gravação do caminho do tráfego) | baixo (+1 MiB de RAM) |
| 2 | **Janela anunciada ≤ capacidade do anel** (rx do socket ≈ 16 KiB) | só app/lib de rede | médio, estabiliza; limita a vazão a ~janela/RTT | baixo |
| 3 | **Retomada sem Range**: publicar os arquivos grandes também em partes de 1 MiB (`blobs/<sha>.p000…`), sem mudar o manifesto nem a assinatura; o app tenta `.p000` e, se der 404, baixa inteiro | `pkg_publish` + app | transforma timeout em progresso | baixo/médio (publicação ~2× nos arquivos grandes) |
| 4 | **Menos bytes**: não rebaixar o que não mudou (já feito com `/instalado.txt`); delta do `leanos.img` por blocos de 4 KiB contra o instalado, ou compressão (deflate; hash conferido sobre o descomprimido) | app + publicação | até ~2× no `leanos.img`; delta depende de quanto muda de build em build (**medir**) | médio (formato novo) |
| 5 | **Reuso de conexão** (HTTP/1.1 keep-alive): poupa 1 handshake por arquivo | só app | pequeno (0,03 s no PC; no Pi só se H4) | baixo |
| 6 | **Conexões paralelas** (até 4 sockets) | só app | só depois de 1 e 2; antes piora o H1 | médio |
| 7 | **Anel de recepção maior** (`RX_BUFS` 16 → 128; memória irrelevante) e/ou contador de overrun nas estatísticas | **kernel/driver de rede** | alto e definitivo se H1 | baixo, **mas toca o kernel: só com aprovação do usuário** |

## 4. O que fica onde

- **Só no app `update` (sem kernel):** 0, 1, 2, 3 (com o script de publicação), 4, 5, 6.
- **Toca kernel/driver (aprovação do usuário):** 7. Também qualquer contador novo de overrun no driver.
- **Escopo:** nada acrescenta serviço ao SO; o caminho de áudio, o escalonador e o xHCI não são tocados.

## 5. Plano de execução proposto

1. Pacote de medida (só log): M1 + M2 + M3, no mesmo pacote de teste, com os números por arquivo no `update_falha.log`/progresso. Resultado decide a ordem 1, 2 ou 7.
2. Se H1/H2 se confirmarem: opção 1 + 2 (app) e, com aprovação, a 7.
3. Em paralelo, no PC: opção 3 (partes de 1 MiB no publicador) e medir quanto do `leanos.img` muda entre builds consecutivos (opção 4), sem nenhum pacote.

## 6. Adendo 2026-12-27: foto do #0371→#0373, CPU nos 4 núcleos e custo por arquivo

Dados da foto (gestora): 18 arquivos / 10.374 KB; plano "20174 ms"; real >3 min; taxa 141 → 57 KB/s; arquivos de poucos KB levam 15 a 20 s cada; barra de CPU 78/100/78/78 %, `threads 5` (menu ocioso: 0/0/0/0 %, `threads 4`); DHCP 10,9 s. Baseline no PC: `leanos.img` a ~6 MB/s, arquivo pequeno em ~40 ms.

### 6.1 CPU 78–100 % nos 4 núcleos (prioridade)

**O que o código diz (lido, não medido):**
- A barra faz `100 − ticks_do_idle×100/100` por núcleo (`src/main.rs update_status_bar`). O idle de cada núcleo é um `wfi` (`smp.rs secondary_main`, `main.rs`): ocioso de verdade, não espera ativa.
- O tick é contado na thread que **está rodando no instante do tick** (`task::on_tick`, 100 Hz por núcleo). Um núcleo sem tick (`timer::tick_off`, usado no núcleo 3 pela thread de áudio em baixa latência) **não acumula ticks ociosos e aparece como 100 %**, mesmo parado.
- O app `update` é **uma** thread; o laço `net.poll()` + `yield_now` ocupa **1** núcleo. `yield_now` com uma só thread pronta devolve a mesma thread no mesmo núcleo (`switch` cai em `eligible(cur)`), então não espalha a carga. `ulib::wait` do pai dorme 20 ms entre consultas (não gira). `threads 5` = as 4 de antes + o update.
- Logo, **a leitura do código explica no máximo 1 núcleo ocupado**. Os outros 3 não têm dono identificado.

| # | Hipótese | Sustenta | Refutaria / teste que decide |
|---|---|---|---|
| C1 | Artefato de contagem: núcleos sem tick (ou com IRQ mascarada por muito tempo) leem 100 % sem trabalho | núcleo 1 a 100 % exato, os outros em 78 % | `info` (ticks e IRQs por núcleo) antes e durante: núcleo cujo contador de ticks **não anda** = artefato |
| C2 | Thread do kernel gira com o update ligado (`usb`/`audio`/outra): a thread de áudio gira em laço ocupado **só** com `low_latency()` e fluxo ativo (`ACTIVE`); `MIDI 1` na foto mostra aparelho presente | `ps` mostra CPU(s) crescendo numa thread `[k]` | `ps` duas vezes com 10 s: quem cresce ~10 s por 10 s é o girador, e a coluna CORE diz onde |
| C3 | Carga espalhada: duas ou mais threads prontas que cedem a vez (`update` + outra) migram entre núcleos a cada tick (afinidade só "suave") | `ps` com CPU dividida em vários núcleos | mesma medida; somar CPU(s) por thread ≈ 3,3 s/s mostra se é uma thread espalhada ou várias |
| C4 | Interrupção em excesso (GEM/USB) por núcleo | IRQs por núcleo altas no `info` | `info` antes/depois |
| C5 | Disputa da trava global do escalonador (todo tick de todo núcleo e todo `yield`) | só se C2/C3 mostrarem muita troca | contagem de trocas; baixo prazo de verificação |

**Medida pedida sem tocar no produto — duas formas:**
1. **Sem código (já existe):** no cartão com o app atual, rodar `update autoboot &` seguido de `ps; info; sleep 10; ps; info` no shell e fotografar. `ps` dá, por thread, estado, núcleo e CPU(s); `info` dá ticks/IRQs por núcleo.
2. **Com o novo log do app (este commit, só diagnóstico):** a cada arquivo baixado o diário traz `cpu <arquivo> (s: % dos nucleos 0/1/2/3)` por segundo e, **uma vez por execução**, as linhas `ps:` (thread, núcleo, CPU). Aparece no `rede_diag`/`progresso` e volta pelo retorno.

Não se prova no QEMU (a conta de CPU do QEMU/TCG não representa o Pi); a medida é no Pi.

### 6.2 As quatro perguntas da gestora

**(a) Custo fixo por arquivo pequeno (15–20 s).** Não há nada no PC parecido (40 ms). O app termina o corpo quando recebe `Content-Length` (não espera o FIM da conexão), então o tempo está **antes** (conexão/pedido/cabeçalho) ou **depois** (fechar o socket, abrir o seguinte). Hipóteses: **H-a1** perda do SYN/SYN-ACK com retransmissão do TCP em 1, 2, 4, 8 s (soma 15 s, a ordem de grandeza observada); sustenta: a faixa 15–20 s por arquivo; refutaria: `conexao` (ms) já anotada por arquivo no diário < 1 s. **H-a2** porta local reaproveitada enquanto o servidor ainda guarda a conexão anterior (TIME-WAIT) e ignora o SYN; teste: a mesma medida mais a porta local de cada tentativa. **H-a3** o `poll` do app não roda durante a gravação do arquivo anterior no exFAT. Teste decisivo: o diário já traz, por arquivo, conexão, 1º byte e corpo (`56df5c1`); ler esses três números dos arquivos pequenos separa as três.

**(b) Média cai com o tempo (141 → 57 KB/s).** O que mudou ao longo do download: tamanho do `/dados` (pasta de staging com mais arquivos), SD mais "sujo" (gravação cada vez mais lenta), retransmissões acumuladas. Hipóteses: **H-b1** a gravação no SD fica mais lenta (fragmentação/limpeza de bloco): `ms gravando` por segundo cresce no `perfil`; **H-b2** o anel de recepção (16 quadros) transborda mais quando a gravação demora mais (H1/H2 do §2). Não há segmentação Range em produção (o Worker não atende Range), então segmentos não explicam a queda.

**(c) A CPU alta interfere?** Só interferiria se um girador ocupasse o mesmo núcleo do app ou o do driver. Depende de 6.1; hoje **não há evidência de interferência**, só de uso alto sem dono. A medida de C2/C3 responde.

**(d) Prazo "plano em N ms" mal calibrado.** O plano assume ~500 KB/s (10.374 KB → 20 s); a vazão real foi 57–141 KB/s (cerca de 3 min). Proposta: o plano usa a vazão **medida** (a do primeiro arquivo, com piso de 50 KB/s) em vez de constante, e a tela mostra "estimativa" só depois do primeiro arquivo. É só texto; não muda o comportamento (o prazo real de download é o orçamento próprio de 480 s por arquivo).

### 6.3 Ordem proposta (nenhuma altera rede ou kernel antes da medida)
1. Medir 6.1 (item 1 acima, sem código, ou o pacote com o log novo).
2. Se C2/C3: corrigir o girador/afinidade (decisão do dono do código; **toca o kernel: só com aprovação do usuário**).
3. Em seguida as opções 1 e 2 do §3 (receber em RAM e gravar depois; janela ≤ anel) e, se H1 for provada, a 7.

## 7. Adendo 2026-12-27 (tarde): espera ativa do app e o que `sleep` custaria

Pedido: trocar `net.poll()` + `yield_now()` por espera que não consome CPU e tirar hash/gravação do laço de recepção.
- **`sleep` não serve para o laço de recepção.** O `sleep` do kernel dorme em ticks de 10 ms (100 Hz, mínimo 1 tick). A placa tem anel de 16 quadros × 2 KiB (≈ 0,25 ms de linha cheia a 1 Gb/s): dormir 10 ms perde quadros e a vazão cai. Uma espera curta só serve **entre** pedidos (depois do fim de um arquivo), não durante o corpo.
- **O `yield_now` de uma thread só não "consome outros núcleos"**: ele ocupa o núcleo dela (100 % de 1 núcleo). O que sobra dos 334 % da foto continua sem dono (§6.1) e só a medida diz. Não mexer no laço antes dela.
- **Espera sem CPU de verdade = interrupção da placa + syscall bloqueante** (`net_wait(timeout)`): **toca o kernel/driver; só com aprovação do usuário**. Só no app (sem kernel) o que cabe é (i) receber em RAM e gravar depois (tira hash/gravação do laço, §3 opção 1) e (ii) dormir 1 tick só nas esperas sem corpo em andamento (DHCP, DNS, aguardar cabeçalho). Ganho de (ii): reduz CPU, não vazão.
- Medir uma variável por vez (KB/s e % por núcleo, via o log novo): linha de base → (i) → (ii).

## 8. Bug "entrou no teste do #0371 em vez do #0373" (2026-12-27)

**Leitura do código (hipótese principal, sustentada pelo código, falta a confirmação nos logs do Pi):** o boot de 22:15 já era o **kernel do #0373 em tryboot**, mas os arquivos ainda eram os do #0371.
1. O A/B grava só o **kernel** no slot B e reinicia em tryboot (`instalar_i`). Os demais arquivos (`bin/`, `testes.sh`, `init.sh`, **`/pacote.txt`**) só são trocados **depois** da confirmação, pelo `finalizar` do `update ab-boot`, que o kernel roda **em segundo plano** (`src/main.rs:158-164`, "atualizacao pendente: update ab-boot em segundo plano"). Com os 18 arquivos / 10 MB lentos de gravar, isso leva minutos.
2. O `/init.sh` do boot lê o `/pacote.txt` (`init.sh:54-56`), **sem esperar o `/pendente.txt` sumir**. Lê o do #0371, acha "plano do 371 ainda não rodou" e roda o plano do #0371, no kernel do #0373, enquanto o `finalizar` troca os arquivos por baixo. É a H2 da gestora (a H3 é a mesma corrida vista de outro lado).
3. Os marcadores que a gestora citou **não** indicam falha: `rede_etapa 280780 ms etapa: instalacao` é o último marcador do app antes do `reboot_tryboot` (a instalação do #0373 no boot do #0371); como o app reiniciava sem escrever `fim`, o boot seguinte dizia "BOOT ANTERIOR NAO TERMINOU". **Era alarme falso do meu diagnóstico** (corrigido neste commit: `rastro_fim(true)` antes do reinício).

| # | Hipótese | Sustenta | Refutaria (log que já existe no retorno) |
|---|---|---|---|
| B1 (principal) | Kernel #0373 em tryboot + arquivos #0371 (corrida init.sh × finalizar) | dmesg_boot com `Tryboot : sim` e `leanos_slot=b` (ou commit do kernel `d0b381c`); autorun.log às 22:15:34 antes do `resultado ... INSTALADO` do #0373 | dmesg_boot com `Tryboot : nao`/slot a e commit `3d464e6`: então foi H1 |
| B2 (H1) | O kernel novo não confirmou, volta automática ao #0371 | `update_falha.log`/resultado com `VOLTOU: o kernel do pacote #0373 ... nao confirmou`; `pendente.txt` apagado | a linha acima ausente e `Tryboot: sim` |
| B3 (H4) | #0373 baixado mas `pacote.txt`/slot não trocou | `pacote.txt` ainda 0371 **depois** de um boot normal seguinte, sem `pendente.txt` | `pacote.txt` = 0373 no boot seguinte |

Teste que decide, sem pacote: (a) no dmesg_boot do boot de 22:15, ler a linha do banner (commit/versão do kernel), `Tryboot` e `Bootargs`; (b) ver o `/instalado.txt`/`pacote.txt` e o resultado do update **no boot seguinte** (se for 0373 e sem `VOLTOU`, é B1).

**Correção proposta (só `init.sh`/app, sem tocar A/B nem assinatura):** enquanto existir `/pendente.txt` o autorun **não lê o `/pacote.txt` nem roda o plano**; espera (até ~600 s, com 1 linha de progresso) o `ab-boot` terminar e, ao sumir o pendente, **reinicia normal** (`reboot`), de modo que o plano rode já com kernel e arquivos do mesmo pacote. Custo: um reinício a mais (~30 s). Alternativa sem reinício: depois de esperar, reexecutar o `init.sh` novo (mais frágil: o script é trocado enquanto roda). Recomendo a primeira.

## 9. Diretriz do usuário: WFE/SEV no lugar da espera ativa (2026-12-27)

**O que já existe e o que impede usar no app:**
- O kernel já usa WFE/SEV em espera medida (`usb_audio.rs esp_espera`: confere o contador, `wfe`, reconfere; o SEV nunca substitui o contador; rede de segurança = evento do timer genérico a cada ~4,7 µs, prazo próprio). Microbenchmark isolado em `drivers/wfe_iso.rs` (`docs/PLANO_WFE_ISOLADO.md`).
- **`wfe` em EL0 é interceptado** (`SCTLR_EL1.nTWE = 0`, `boot.s`): o app `update` (usuário) **não pode** executar WFE. Só dentro do kernel, por syscall.
- **A placa não gera evento de RX**: a GEM do RP1 não tem IRQ ligada no driver e nenhum código dá `sev` quando um quadro chega. Sem ele, só o evento periódico do timer acorda o `wfe`.

**Proposta (toca o kernel: precisa de aprovação do usuário; escalonador e timers intactos):**

| Passo | O quê | Onde | Observação |
|---|---|---|---|
| W0 | Medir a linha de base (KB/s, % por núcleo, `ps`) com o log novo `ae11a68` | só app | sem mudança |
| W1 | Syscall `net_wait(timeout_us)`: laço `confere descritor RX da GEM → wfe → reconfere`, prazo em ticks do contador, evento do timer como rede de segurança (mesmo protocolo do `esp_espera`); o app troca `yield_now()` por ela nos laços de espera de rede (`update.rs` ~328/397/485/649/2122) | kernel (driver de rede + syscall) | acorda em ≤ ~5 µs, muito menos que o anel (~250 µs); nunca dorme sem prazo |
| W2 | Meça: KB/s e % por núcleo antes/depois, uma variável por vez | Pi | critério de aceite: KB/s não cai e os núcleos de fora do download param de subir |
| W3 (opcional, depois) | IRQ da GEM acordando uma thread bloqueada (o núcleo vai ao `wfi` do idle) | kernel/driver | só se W2 mostrar que W1 não basta |

**Limite a registrar (hipótese, a medir em W2):** a barra de CPU conta "fora da thread idle". Uma thread dentro de `net_wait` (WFE dentro da syscall) **continua contando como núcleo ocupado**, mesmo gastando pouca energia. Para a barra cair, a thread precisa **bloquear** (estado dormindo, núcleo no `wfi` do idle), que é o W3. Portanto W1 melhora latência/energia e tira a disputa de trava (`yield_now` bate na trava global do escalonador a cada volta), mas **não zera a barra**. Isso vale para o app inteiro: só o W3 faz o `update` não aparecer nos núcleos.

**No app (sem kernel), enquanto isso:** receber em RAM e gravar depois (§3 opção 1), e dormir 1 tick só onde não há corpo em curso (DHCP, DNS, cabeçalho).

## 10. Segunda medida: #0374 a ~500 KB/s (2026-12-27, relato do usuário)

**Dado (1 amostra, sem log por arquivo):** download do #0374 (`update autoboot`, kernel novo, ~14 MB) "subiu para 500 KB/s", contra 57–141 KB/s no #0373 (foto) e 73–457 KB/s por arquivo no #0316. O app de rede é o mesmo (o #0374 leva `925d37a`, sem o log do `ae11a68`); mudou só o pacote e o momento.

**Não há conclusão com uma amostra.** Hipóteses a separar (nenhuma sustentada ainda):

| # | Hipótese | Sustenta | Refutaria |
|---|---|---|---|
| V1 | Variação do momento: hora, tráfego do Worker/CDN ou da rede do usuário | repetir o mesmo pacote em horas diferentes varia muito; no PC o mesmo servidor entrega ~6 MB/s | o mesmo pacote, no mesmo cartão, 3 vezes seguidas, com vazão estável |
| V2 | Composição do pacote: o #0374 tem poucos arquivos pequenos e um arquivo grande; a média do #0373 foi puxada para baixo pelos 15–20 s fixos de cada arquivo pequeno | #0373: 18 arquivos; #0374: `leanos.img` grande (kernel novo); o custo fixo (H-a1) pesa pouco quando há poucos arquivos | KB/s **do arquivo grande** igual nos dois pacotes (se o `leanos.img` do #0373 também correu a ~500 KB/s, a queda era dos pequenos) |
| V3 | Ordem: o grande vem primeiro (início rápido) e a média cai depois | no #0373 a média caiu de 141 para 57 KB/s ao longo do tempo | KB/s por arquivo na ordem do download, no log |
| V4 | Carga de CPU/gravação diferente (menos arquivos = menos gravações pequenas no exFAT) | só o log de CPU/perfil mostra | `perfil` e `cpu` por arquivo |
| V5 | O pacote tinha quase tudo em cache local (menos a baixar) e a conta de KB/s mudou | relato fala em KB/s da tela do app | `faltam N arquivos`, bytes a baixar e KB/s por arquivo do diário |

**Isto não derruba nem confirma o W1** (§9): 500 KB/s ainda é ~8× abaixo dos ~6 MB/s do PC e a causa da lentidão (parada por retransmissão, anel de 16 quadros, gravação no laço) continua aberta. Mas **sustenta a cautela**: antes de decidir o W1 (kernel), medir.

**Pedido de amostras (sem mudar o app, só coleta):** num pacote com o `ae11a68` (log por arquivo: conexão, 1º byte, corpo, KB/s, perfil, `cpu`, `ps`): 3 downloads do mesmo pacote em horas diferentes (manhã, tarde, noite), com os dois casos: pacote com kernel novo (arquivo grande) e pacote só de arquivos pequenos. Registrar por download: hora, nº de arquivos, bytes, KB/s do maior arquivo, mediana dos pequenos, tempo de conexão, % dos 4 núcleos. A decisão do W1 só depois de ver V1–V3 separadas.

## 11. Correção de premissa: topologia da rede (2026-12-27)

Segundo o usuário (via gestora), o **PC e o Pi estão ligados por Ethernet no mesmo switch**; o roteador Wi-Fi é só a saída para a internet (o PC não está no Wi-Fi). Um comunicado anterior dizia "mesmo wifi do Pi": **está superado**.

Efeito na análise:
- A linha de base do PC (`leanos.img` 8.117 KB em 1,4 s ≈ 5.970 KB/s; blobs pequenos 21–54 ms; as minhas medidas do §1: 6–7 MB/s, TTFB 0,06–0,13 s) vem de uma máquina **cabeada, no mesmo switch e no mesmo caminho até o Worker** que o Pi. A comparação PC × Pi passa a valer com mais força: o caminho (switch, roteador, internet, Cloudflare) entrega ~60× mais rápido do que o Pi recebe (57–141 KB/s no #0373; ~500 KB/s no #0374).
- Isso **reforça** que o gargalo está no receptor (pilha smoltcp, anel/driver da GEM, laço do app, gravação no SD), não no canal. As hipóteses H1–H5 (§2), C1–C5 (§6.1) e a-b (§6.2) continuam as mesmas; V1 (variação de rede do usuário) perde peso, mas não some: o Pi pode estar atrás de um trecho diferente (porta do switch, negociação).
- Observação que a medida já cobre: o link do Pi negocia 1000 Mb/s full (`rede_diag`, DHCP em <1 s no #0316; no #0373 o DHCP levou 10,9 s, o que merece nota à parte). Não há dado de perda de pacotes no cabo; o `RSR`/contagem de quadros do §2 (H1) é o que distingue perda no anel do Pi de perda na rede.

## 12. Proposta independente: `net_wait` (para aprovação; NÃO implementado)

**Resumo para o usuário (5 linhas):** hoje o app `update` espera a rede girando (`poll` + `yield_now`), 100 % de um núcleo, e cada volta ainda aloca 2 KiB no kernel. Proponho **uma** syscall nova, `net_wait(prazo)`, que dorme em WFE até chegar um quadro (ou o prazo vencer) e trocar o `yield_now` por ela nos laços de espera de rede. É uma mudança **isolada**: não mexe no escalonador, nos timers, nem no K1/regime único, e não mistura WFE de outro assunto. Só vale se a medida (linha de base com o `ae11a68`) mostrar que a espera custa vazão ou CPU; senão, não se faz.

**1) Justificativa.** Diretriz do usuário: WFE/SEV substitui espera ativa sempre que possível. Hoje o app e o kernel de rede giram: custo de CPU, disputa pela trava global do escalonador (`yield_now`) e uma alocação de heap por volta. Falta medir quanto disso limita os KB/s (hipóteses H1–H3 do §2).

**2) Código atual.**

| Onde | O quê |
|---|---|
| `user/src/bin/update.rs:325-337` (`wait`), `:473`, `:538`, `:2157`, `:2198` | laços `net.poll()` → confere → `ulib::yield_now()` (DHCP/DNS/conexão, aguardar cabeçalho, receber corpo, enviar pedido, PUT do retorno) |
| `user/lib/net.rs:163-168` (`Phy::receive`) | cada `poll` chama `sys_recv` (zera um `[u8;1536]` antes) |
| `src/syscall.rs:1037-1046` (`NIC` op 3) | **aloca `vec![0u8; 2048]` a cada chamada**, mesmo sem quadro, e toma `NIC.lock` |
| `src/net/mod.rs:87-92` (`recv`) | `NIC.lock` → `nic.recv` |
| `src/net/rp1_gem.rs:413-443` (`recv`) | lê o descritor `rx_idx`; bit 0 do `w0` = "da CPU"; copia e devolve o descritor; **anel de 16 buffers de 2 KiB** (`:70-72`); sem IRQ da GEM, sem `sev` |

**3) Alteração proposta.**
- **Syscall:** `NIC` op 7 `net_wait(prazo_us)` (mesma família da op 3). No kernel: `NIC.lock` só para achar o descritor, **solta a trava**, e laço `confere w0&1 do descritor rx_idx → wfe → reconfere`, prazo em ticks do contador (`timer::counter`), evento periódico do timer (~4,7 µs) como rede de segurança, mesmo protocolo de `usb_audio.rs esp_espera` (o evento nunca substitui a conferência; nunca dorme sem prazo). Devolve 1 se há quadro, 0 se venceu o prazo.
- **Driver:** função de leitura sem efeito colateral `rx_pronto()` em `rp1_gem.rs` (só lê `w0&1` do descritor corrente). **Não** liga IRQ, não muda o anel, não muda `recv`/`send`.
- **App:** nos laços acima, `yield_now()` → `net_wait(100)` (prazo curto de 100 µs, para o `poll` do smoltcp seguir rodando seus relógios). `Net::poll` continua igual.
- **Fora do escopo desta alteração:** corrigir a alocação por volta (`vec!` do `:1039`); é um ajuste separado de uma linha (buffer estático), a medir à parte (uma variável por vez).

**4) Problema operacional que resolve (a medir; sem número ainda).** A medir com o log `ae11a68`: KB/s por arquivo, `% dos núcleos 0/1/2/3` por segundo, `ps` (quem gasta CPU). Custo para outros testes: enquanto o `update` roda (4 min no #0373) ele ocupa um núcleo a 100 % e a barra mostra 78–100 % em 4 núcleos (origem dos 3 outros ainda desconhecida, §6.1), o que **suja qualquer teste de latência/áudio rodado junto** e compete pela trava do escalonador. Dados atuais: #0373 57–141 KB/s, #0374 ~500 KB/s, PC cabeado ~6 MB/s no mesmo caminho.

**5) Impacto esperado (hipótese).** Menos disputa de trava e de heap por volta; vazão igual ou melhor se o anel estava transbordando por causa do tempo gasto fora do `poll` (H1/H2). **A barra de CPU não deve cair a zero**: a thread continua "ocupada" dentro da syscall (só o bloqueio real, W3, faz o núcleo ir ao `wfi`).

**6) Riscos.**

| Risco | Mitigação |
|---|---|
| Kernel/driver: mexe só no `net` e na tabela de syscalls (op nova); leitura do descritor sem efeito | função só-leitura; sem IRQ novo |
| Perder o acordar (quadro chega entre conferir e `wfe`) | o evento do timer (~4,7 µs) e o prazo de 100 µs; o contador é a verdade |
| Escalonador: a thread fica em syscall longa (até 100 µs) com IRQ do tick ativa; não cede o núcleo | prazo curto; nenhuma mudança de escalonador; o tick a preempta como a qualquer syscall |
| `wfe` no EL1 já provado no áudio (núcleo 2); aqui é o núcleo do app, que também roda o tick | usa o mesmo código-base testado (`esp_espera`) |
| Regressão de vazão se `wfe` atrasar o `poll` | critério abaixo; reverte trocando de volta `net_wait` → `yield_now` |

**7) Critérios de validação (uma variável por vez, mesmo pacote, mesmo cartão, mesma hora).** Linha de base: 3 downloads do mesmo pacote com `yield_now`. Depois: 3 com `net_wait`. Comparar: KB/s do arquivo grande e mediana dos pequenos, `% dos 4 núcleos`, tempo total. Aceite: KB/s não cai (≥ linha de base − variação observada), CPU dos núcleos de fora não sobe e o `ps` não mostra thread nova girando. Reprova: queda de vazão, ou travada em `net_wait` (prazo estourando sempre). Testes obrigatórios antes de gravar: build, `qemu-rede-graciosa-test`, `qemu-range-test`, `qemu-manifesto-grande-test` (o QEMU não mede vazão real; a medida é no Pi).

## 13. Plano: batimento remoto de progresso dos testes (2026-12-27; só plano, nada implementado)

Pedido do usuário: "os testes deveriam fazer registros remotos que você pudesse acompanhar". Escopo: só infraestrutura de coleta; nada no caminho IO → cadeia → IO.

**Resumo (5 linhas):** hoje o retorno só envia ao **fim** do plano (`update coletar` no fim do `/testes.sh`) e a gestora fica cega durante os ~71 min do M1. Proposta: um arquivo minúsculo `status.txt` (≈200 B), **regravado no mesmo nome** no Worker de retorno, enviado só em **pontos seguros** (fim de cada passo, entre células), **nunca no meio de uma medida**, desligável por plano. Roda no user space (shell/`update`), **sem código de kernel e sem mudar o Worker**. Leitura: `cf-log -Pacote N -Status` (GET de um arquivo).

**1) O que existe hoje.**
- `update coletar` (`/testes.sh`, `timeout 90 update coletar prazo=60`, só com `/retorno.key`) varre `/dados/testes` + `/dados/update`, só `.txt`/`.log` filtrados, e faz um PUT por arquivo (HTTP puro, HMAC `x-sig` sobre `caminho\nsha256`). Blocos `b0001..` pelo `update retorno`. Chega **depois** do plano (ou no boot seguinte).
- Worker `cloud/retorno/src/index.js`: ≤ 64 KiB por arquivo, 3 MiB por pacote, nome `[a-z0-9_.-]{1,48}.(txt|log)` (`:16`; **`status.txt` já é aceito**), rodada de 1–2 dígitos, regravar o mesmo nome **substitui** (`:89`) e não soma ao total do pacote (`:83-86`). **Cada PUT custa 2 gravações no KV** (contador do dia + arquivo; o plano gratuito do KV tem 1000 gravações/dia) e `CAP_DIA = 1000` PUTs/dia (`wrangler.toml:16`): na prática ~500 PUTs/dia antes de o KV recusar. Atenção: o batimento divide essa cota com a coleta final (até 40 arquivos).
- Progresso já existe no Pi: `ulib::quiet_steps(i, n)` e o passo `n/N` + uptime (`sh.rs:2396-2410`), `console::step_status`.

**2) O batimento.** Uma linha: `pacote #0375 | plano custo_m1 | passo 7/42 "descricao" | uptime 00:41:12 | OK(falhas 0) | temp 58,2 C clock 2400 MHz | seq 14`. Fonte: o shell já conhece plano, `tp_i/tp_n`, falhas (`tfail_all`) e uptime; temperatura e clock vêm de `ulib::stats::read()` (uma syscall barata, já usada). Mesmo nome sempre (`status.txt`), mais um `status.log` opcional de poucas linhas (últimas 20) para ver a trajetória. Em caso de FALHA de passo, envia na hora (ponto seguro: o passo já terminou).

**3) Riscos e como evitar** (hipóteses até medir; o objetivo é **não** perturbar medidas de latência/M1):

| Risco | Evitar |
|---|---|
| Rede/CPU do envio dentro de uma medida (a thread de rede roda no user space e o `net.poll`/`yield` ocupa núcleo, §6) | Só envia no **fim do passo/célula**, com o relógio da medida já fechado; nunca por temporizador |
| Ruído térmico/SD: abrir a rede, gravar arquivo temporário | Envio **sem gravar disco** (corpo montado em RAM) e sem hash de arquivo; tamanho ≤ 300 B; um PUT, sem retentativas longas (prazo 5 s, 1 tentativa; falha = pula, nunca atrasa o plano) |
| Núcleo/momento: a rede do batimento disputa com a cadeia/áudio | Entre células, no núcleo do shell (0/1); o plano M1 **declara** os pontos seguros (`tbat`) em vez de enviar em todo `tstep`; plano pode ligar/desligar (`tbat off`, ou ausência de `/retorno.key`/`bat=off` no `/update.cfg`) |
| Cota do KV | Máximo 1 envio/30 s e ≤ 150 envios por pacote (contador no shell); acima disso só envia FALHA e o último passo |
| A rede não está de pé durante o plano (a rede abre só no `update`) | O envio abre/fecha a rede por conta própria **entre** células; se DHCP/ARP passar de 5 s, desiste e anota `bat_falhou` no log local (`status` volta no `coletar` final). Alternativa: só enviar nos passos já marcados "sem medida" (preparação, resumo) |

**4) Onde cabe.** User space: um subcomando `update batimento "<linha>"` (reaproveita `retorno_put_id`, `prazo=5`) e um comando do shell `tbat` chamado pelos scripts de plano (`testes.sh`) nos pontos seguros; `/retorno.key` e `retorno_url` já estão no cartão. **Não exige kernel** (a leitura de temperatura/clock usa a syscall `stats` existente) **nem mudança no Worker** (nome já aceito). Se o plano M1 é um plano `.sh` à parte, só ganha as linhas `tbat`.

**5) Como a gestora lê.** `scripts\cf-log.ps1 -Pacote N` já lista `rodada/nome bytes`; acrescentar o parâmetro `-Status` (GET de `r/<pacote>/<rodada>/status.txt`, mostra a linha e a idade) e `-Seguir` (repete a cada 60 s). Sem chave de escrita; só leitura, como hoje.

**Decisão a aprovar:** (a) escopo do primeiro corte: só `status.txt` + `tbat` nos fins de passo; (b) M1 e planos de latência só enviam no fim de **célula** ou **passo marcado**, nunca dentro; (c) desligado por padrão no cartão de **latência** (`bat=off`), ligado no cartão de cadeia/colheita (a distinção "dois cartões" da memória do projeto). Não altero o #0375.

### 13.1 Ajuste (complemento do usuário): registros progressivos e incrementais

O batimento (`status.txt`, um instantâneo) continua, mas o principal passa a ser um **diário incremental**: o que o teste produz vai chegando **aos pedaços, só o novo**, e eu leio o resultado parcial antes do fim. Só plano; nada implementado; o #0375 não é tocado.

**Diário local.** O shell acrescenta, no **fecho de cada passo/célula** (ponto seguro, `passo_fecha` em `sh.rs`), uma linha de resumo em `/dados/testes/diario.log`: `hhmmss passo i/N <desc> OK|FALHA | chave=valor ...` (as medidas-chave que o passo já imprime: P50/P99, KB/s, N etc.; o que o plano marcar com `tbat chave=valor`). O resumo de cada célula **vai para o arquivo na hora**, mas a rede não é usada nesse momento. Só texto, linha a linha, sem reescrever o que já foi gravado.

**Envio incremental (fatias).** Um cursor local `/dados/testes/diario.cur` guarda `enviado=<bytes já aceitos pelo Worker>` e `seq`. Em ponto seguro (e no máximo 1 vez a cada 30 s, ≤ 150 por pacote), o app lê do diário **só o que passou do cursor** e envia uma fatia `pNNNN.txt` (mesmo regex do Worker; sem mudar o Worker):
```
#p 0007 off=1840 len=212 ant=9c41a2d0e7b35f10 sha=5b0e...(16)
<os 212 bytes novos>
```
`ant` = sha16 da fatia anterior, `sha` = sha16 desta; `off/len` = faixa do diário. **Só depois do HTTP 200** o cursor avança (grava `enviado` e `seq`). Isso dá:
- **Detecção de lacuna:** `seq` contíguo + `off` de cada fatia = `off + len` da anterior + a cadeia `ant`/`sha`. Falta `p0007`, ou `off` não fecha, ou `ant` não bate = lacuna, apontada pelo número.
- **Reenvio idempotente:** se o PUT falhar, o cursor não avança; o próximo envio **reaproveita o mesmo `seq` e o mesmo `off`**, com o conteúdo possivelmente maior (inclui o que chegou desde então). O mesmo nome regravado substitui a fatia, e `sha`/`len` descrevem o conteúdo atual. Um PUT repetido com o mesmo corpo dá o mesmo resultado.
- **Tamanho mínimo:** a fatia é só o novo (tipicamente 100–600 B); teto de 8 KiB por fatia (o resto fica para a próxima).

**Fim do plano.** O `testes.sh`, ao terminar, grava a fatia final e `fim.txt`: `total=<bytes do diário> sha=<sha16 do diário inteiro> fatias=<n> resultado=<RESULTADO plano ...>`. Depois disso o `update coletar` de hoje continua enviando os arquivos completos (resultado.txt etc.); o diário parcial e o arquivo final se conferem.

**Como o `cf-log` remonta o parcial** (extensão do `scripts\cf-log.ps1`, só leitura): `-Pacote N -Parcial` lista as `pNNNN.txt`, ordena pelo número, confere `seq` contíguo, `off+len` e a cadeia `ant`/`sha` e escreve `out\testes\cf\<N>\r<rodada>\diario.log` (o que chegou, na ordem). Saídas:
- `PLANO INCOMPLETO` (padrão) enquanto **não existir `fim.txt`** ou a soma das fatias não igualar `total` com o `sha` do diário inteiro;
- `LACUNA: falta p0007` (ou `off` inconsistente) quando a sequência quebra, com a última linha **válida** mostrada mesmo assim (o parcial até a lacuna continua útil);
- `SEM SINAL ha N min` (idade do `status.txt`/última fatia) para parada ou queda;
- `COMPLETO` só com `fim.txt` + faixa fechada + sha igual; aí marca o diário como definitivo e o compara com o `resultado.txt` do `coletar`.
`-Seguir` repete a cada 60 s e mostra **só as linhas novas** do diário (a partir do último `off` lido).

**Mantido.** Envio só em pontos seguros (fim de passo/célula), nunca no meio de uma medida; sem gravar disco **no envio** (a gravação local do diário é no fecho do passo, já fora da medida); prazo de 5 s e **uma tentativa** (falha = pula; o cursor guarda o que falta); desligável (`tbat off`, `bat=off`, ou sem `/retorno.key`); cota: ≤ 150 PUTs por pacote (fatias + `status.txt`), acima disso só falhas e a última fatia; sem kernel, sem mudança no Worker (nomes `pNNNN.txt`, `fim.txt`, `status.txt` já passam no regex), mais o aumento do total do pacote: 150 fatias × ≤ 8 KiB < 3 MiB. Perguntas ao usuário: o diário parcial é suficiente ou o `resultado.txt` inteiro também deve ir por fatias (arquivos > 64 KiB)?

### 13.2 Decisao do usuario (2026-12-27)

So o diario por fatias acompanha o teste; `resultado.txt` e demais arquivos completos seguem chegando so ao fim, pelo `update coletar`, como hoje (sem fatiar arquivos > 64 KiB). Implementacao aguarda aprovacao explicita do usuario.

## 14. Implementado (2026-12-27): batimento do diario e espera do `/pendente.txt` (user space; kernel intocado)

| Item | O que mudou | Onde |
|---|---|---|
| Diario local | `ulib::util::diario(texto)` acrescenta `HH:MM:SS texto` a `/dados/testes/diario.log` (le, acrescenta, regrava; teto 56000 B; sem rede) | `user/src/util.rs` |
| Linhas do diario | cada `n/N descricao` de passo (`passo_abre` do sh) e o `RESULTADO plano ...` do `tfim` | `user/src/bin/sh.rs` |
| Linhas do plano | `inicio do plano`, `sessao n/N nome fechou` e `RESULTADO plano ...` (o diario recomeca a cada plano) | `user/src/bin/testes.rs` |
| Envio | `update batimento [fim=RES]`: fatias `pNNNN.txt` <= 8 KiB (`#p seq off len ant sha`), cursor `diario.cur` so avanca com HTTP 200, reenvio idempotente, `fim.txt`; no maximo 1 envio/30 s e 150 fatias; `bat=off` desliga | `user/src/bin/update.rs` |
| Ponto seguro | o `testes` chama o `update batimento` (prazo 20 s, 60 s no fim) so entre sessoes e no fim do plano; qualquer erro vira linha no `autorun.log` | `user/src/bin/testes.rs` |
| PC | `cf-log.ps1 -Pacote N -Parcial [-Rodada R] [-Seguir]`: remonta `diario.log`, confere sequencia/off/cadeia `ant`/SHA e o `fim.txt`; `COMPLETO`, `LACUNA: falta pNNNN`, `PLANO INCOMPLETO`, `SEM SINAL ha N min` (so com `-Seguir`) | `scripts/cf-log.ps1` |
| Init (B1) | o `testes autorun` espera ate 600 s enquanto existir `/pendente.txt` (ab-boot em curso) e, quando some, reinicia normal para rodar com os arquivos novos; estourou = nao roda; a ponte do `init.sh` tambem nao roda com `/pendente.txt` | `user/src/bin/testes.rs`, `sdcard/files/init.sh` |

Limites assumidos: o diario so cobre os passos do `tstep`/`tabre` do sh e as sessoes do `testes` (os passos publicados por filhos via `ulib::passo` nao entram, para nao pesar 60 KiB de buffer em todo app). Plano que passar de 56000 B de diario perde as linhas excedentes (o `fim.txt` registra o total real do arquivo). Um segundo plano no mesmo boot reaproveita os nomes `pNNNN` da mesma rodada: o `cf-log` acusa LACUNA/cadeia se sobrar fatia antiga.

Validacao: `scripts\qemu-batimento-test.ps1` (QEMU virt + Worker falso: 3 fatias de um diario sintetico, a `p0002` com a resposta perdida e reenviada, `fim.txt`, remontagem COMPLETO / LACUNA / PLANO INCOMPLETO) e `scripts\qemu-autorun-test.ps1` (QEMU raspi4b com disco: o `diario.log` nasce com inicio, sessao e RESULTADO). O QEMU nao tem disco e rede juntos: o envio real do diario em `/dados` so se prova no Pi. A espera do `/pendente.txt` (600 s) tambem so no Pi (no QEMU o `/pendente.txt` so some com o ab-boot).

## 15. Falha de download do #0376 e retry automatico (2026-12-27 ~12:30)

**Fato do Pi (foto da tela):** DHCP 10.962 ms; manifesto #0376 (instalado #0375): 625 arquivos, 613 iguais, 11 a baixar (10.565 KB); 2/11 arquivos e 776.992 B em 60 s (~13 KB/s); `FALHA bin/midimon: o servidor parou de enviar (15 s)`; `eth.trafego rx 1068 tx 837`, fila de TX cheia 0, **RSR 0x7**, TSR 0x21, NSR 0x6, link 1000 full. A 2a tentativa funcionou, continuando do staging.

**Lado servidor, medido no PC agora (sem imprimir URL/chaves):** o canal ja estava no #0377 (625 arquivos). Os 625 blobs do manifesto responderam, com tamanho e SHA-256 conferidos (0 problema; 14.049.304 B, 32 s no total pelo PowerShell). `bin/midimon` (157.008 B): 5 downloads em 121–234 ms (`CF-Cache-Status: HIT`). So o `leanos.img` novo demorou 6,0 s na 1a leitura do PC (cache frio de um blob de 8,5 MB). O #0376 em si nao e mais lido (o canal so serve o `latest`); como os blobs sao enderecados por SHA, o que o Pi pediu e o que foi conferido aqui, salvo diferenca entre #0376 e #0377.

**O que o RSR diz (dado, nao causa):** no GEM o RSR acumula bits desde a ultima limpeza: 0x1 = buffer nao disponivel, 0x2 = quadro recebido, 0x4 = **overrun de RX**. `0x7` significa que o anel de 16 buffers de 2 KiB ficou sem espaco pelo menos uma vez nesta sessao.

| H | Hipotese do stall de 15 s (e dos 13 KB/s) | Sustenta | Refutaria | Teste |
|---|---|---|---|---|
| H1 | O anel RX (16 x 2 KiB, sem IRQ) transbordou enquanto o app gravava/hasheava e nao fazia `poll`; o quadro perdido so volta por retransmissao do servidor (RTO >= 1 s e dobrando) | RSR 0x7; vazao que cai de 500 para 13 KB/s sem o servidor mudar; o stall aparece no meio do corpo | RSR sem 0x4 em downloads lentos; stall na fase `cabecalho` | ler o RSR/contagem antes e depois de cada download (o `vazao` ja loga conexao/1o byte/corpo); repetir com anel RX 16 -> 64 (branch `claude/net-rx128`): se H1, a vazao sobe e o 0x4 some |
| H2 | Worker/borda fria (cache MISS de blob novo; o #0376 trouxe binarios novos) | blob novo = MISS; no PC o `leanos.img` novo levou 6 s na 1a vez | `update_falha.log` mostra `fase=corpo` com bytes ja recebidos; blobs antigos (HIT) tambem lentos | `update_falha.log` (`fase=`, `HTTP=`, `recebidos X/Y`): `fase=cabecalho` ou 1o byte alto = servidor; `fase=corpo` = Pi/rede; no PC o 1o GET de blob novo pode ser medido |
| H3 | O DHCP lento (10,9 s) e o stall tem a mesma origem: link/switch/roteador instavel (auto-negociacao, flow control, buffer do switch) | DHCP 10,9 s em #0373 e #0376, < 1 s no #0316; PC cabeado no mesmo switch a 6 MB/s | `vazao` repetido com o mesmo link estavel dar >= 500 KB/s | `update vazao n=10` em horas diferentes; comparar com o tempo de DHCP de cada boot (`rede_etapa.txt`) |
| H4 | Janela/ACK do smoltcp (janela 60 KiB, ACK atrasado) limita a vazao | vazao proporcional a janela/RTT | RTT baixo (rede local) e janela suficiente | `vazao`: 1o byte + corpo; se o corpo for linear em bytes e sem paradas, nao e H4 |
| H5 | Laco de recepcao com gravacao/hash na FAT dentro do `poll` (o `yield_now` so cede depois) | `corpo` >> bytes/6 MB/s | `vazao` (so RAM + hash, sem gravar) tambem lento | `update vazao` (sem disco) x download real: a diferenca e o custo da gravacao |

**Ler no Pi (`/dados/testes/`):** `update_falha.log` (por GET: `fase=conectar|cabecalho|corpo`, `HTTP=`, `recebidos X/Y B`, ms), `rede_etapa.txt` (DHCP: link, discover, offer; marcas por etapa), `progresso-acum.txt`. O que ha de diferente no #0376: kernel novo (K1, commit dd87575) e arquivos novos de teste (`k1_valida`, plano `bloqueio58`); eles aumentam o numero de arquivos a baixar mas nao mudam o caminho de rede do app. A coincidencia com os 4 "BOOT ANTERIOR NAO TERMINOU" e do marcador antigo (corrigido em `9df480f`, so entra no pacote com esse commit).

### 15.1 Implementado (user space; branch `claude/update-retry`)
- **Retry automatico:** cada arquivo e baixado em ate 3 tentativas completas (o Worker nao serve Range): erro `parou de enviar`, `a conexao TCP nao abriu` ou `sem resposta HTTP` -> aborta a escrita, espera 2 s, recomeca o arquivo (escrita e hash novos). Falha de SHA/tamanho/disco nao repete. O staging continua valendo entre execucoes.
- **Inatividade:** 15 s -> **30 s** sem nenhum byte (constante `INATIVO_MS`).
- **`update vazao [n=10] [alvo=bin/update]`:** teste `rede_vazao` repetivel: baixa `n` vezes o mesmo blob do manifesto assinado so em RAM (sem gravar), conferindo o SHA, e loga por download KB/s, conexao, 1o byte e corpo (mais o log por nucleo do `ae11a68`); fecha com mediana, quartis, min/max e `RESULTADO rede_vazao OK|FALHA`. Criterio: **mediana >= 500 KB/s e 0 falha em n/n**.
- Provado no QEMU: `qemu-retry-test.ps1` (servidor fica mudo 40 s no meio do 1o arquivo: o update diz `parou de enviar (30 s)`, refaz e fecha com o pacote conferido) e `qemu-vazao-test.ps1`.
- **Ficou de fora (kernel, uma variavel por pacote, em branches proprias):** `claude/net-wait` (espera em WFE), `claude/net-recv-buf` (buffer estatico no `recv`), `claude/net-rx128` (anel RX 16 -> 64, so se o pool de DMA tiver folga).

### 15.2 #0377 (foto, 13:0x): DHCP 0,96 s e depois 11,2 s, `DNS FALHOU`, stall no corpo em outro arquivo
Dado: 1a tentativa DHCP 959 ms, 4/9 arquivos a 112 KB/s e `FALHA bin/sh: parou de enviar (15 s)`; 2a tentativa DHCP 11.216 ms e `DNS FALHOU`. O PC cabeado no mesmo switch vai bem. Hipoteses (nao ha causa confirmada):

| H | Hipotese | Teste |
|---|---|---|
| R1 | Perda/estagnacao entre o Pi e o roteador/switch (ou DHCP/DNS relay intermitente no roteador wifi) | rodar `update vazao n=10` e ver falhas ao longo do tempo; ver o `placa na falha:` do `update_falha.log` (RSR 0x4 = overrun no Pi; RSR limpo com falha = perda fora do Pi) |
| R2 | O anel RX do Pi transborda (RSR 0x7 no #0376) | branch `claude/net-rx128` (anel 64): se for R2 some o stall |
| R3 | Troca de DHCP lento / DNS falho = o roteador demora a responder apos o Pi ficar parado (cache/ARP/ofertas) | log de tempo por etapa em `rede_etapa.txt`; repetir logo apos o boot x depois de minutos |

Implementado (user space, `claude/update-retry`): **DNS com ate 3 consultas de 8 s** e, se as 3 falharem, o **ultimo IP que resolveu** (`/dados/update/dns-cache.txt`, escrito em todo sucesso; sem cache = erro como antes); e, a cada falha de GET ou de DNS, o `update_falha.log` ganha `placa na falha: eth.trafego=...` (quadros rx/tx, fila de TX, TSR/RSR/NSR). Contadores finos da GEM (descartes/overrun por contador) exigiriam mudanca de kernel e ficam de fora. Provado no QEMU: retry e vazao seguem passando (o DNS so roda com nome; o QEMU usa IP literal, o ramo do DNS so o Pi exerce).

## 16. Espera ativa do update trocada por sleep de 1 tick (2026-12-27)

Observacao do usuario no #0381: "o update acaba quando surge a barra do topo". Hipotese H1: o laco de rede (net.poll + yield_now) mantem uma thread Ready no
nucleo 0 o tempo todo, entao a idle nao roda e a barra some; sustenta: a barra volta so quando o update termina; refutaria: barra ainda ausente com o sleep.
Mudanca (user space, so `update.rs`): os 5 `yield_now` dos lacos sem dado/quadro (wait, envio e leitura do GET, envio e leitura do PUT) viraram `ocioso()` =
`ulib::sleep(1)` (1 tick = 10 ms). Com dado o laco nao chega la. Risco/H2: acordar so a cada 10 ms limita a vazao pelo anel RX (16 quadros ~ 2,4 MB/s; 64 no net-rx128) e
soma ate 10 ms por espera de ACK; sustenta: vazao cair com a barra aparecendo; teste: `update vazao n=10` antes/depois (criterio mediana >= 500 KB/s, 0 falha) e a CPU por
nucleo do perfil (linha `cpu` do log). Resultado esperado: CPU do nucleo do update cai de ~100% para baixa, a barra anda durante o download. WFE/SEV (branch net-wait) fica separado.

## 17. Plano de medicao `update vazao n=10` (2026-12-27, so plano; sem pacote)

Dado do usuario (N=1 cada): 5 KB/s com Quantum conectada, 52 KB/s sem. Um N=1 nao separa nada; este plano repete com n=10 e uma variavel por rodada.

**Regras.** Mesmo cartao, mesma hora (rodadas intercaladas, nao em blocos longos), mesmo alvo (`alvo=bin/update`), mesma rede. Uma variavel por rodada. Nao misturar rede, escalonador e audio.
Nao aumentar o anel RX (net-rx128) sem evidencia de overrun (RSR 0x4 em `placa na falha:` ou no `eth.trafego`). Anotar xHCI/porta da Quantum (usb0/usb1, posicao).

**Matriz (A = pacote com 1a63332, sem sleep; B = pacote com b7a0345, sleep 1 tick).**

| Rodada | Pacote | Quantum | Fluxo de audio | Variavel |
|---|---|---|---|---|
| A1 | A | desconectada | - | linha de base |
| A2 | A | plugada | parado | presenca do dispositivo |
| A3 | A | plugada | ativo | carga de audio |
| B1 | B | desconectada | - | sleep |
| B2 | B | plugada | parado | sleep + dispositivo |
| B3 | B | plugada | ativo | sleep + audio |

Ordem sugerida: A1, A2, A3, A1', depois B1..B3, B1' (a repeticao A1'/B1' mede a deriva da rede no tempo). O pacote B so entra depois de A concluido (pacotes separados).

**Por rodada, registrar (tabela com unidade e N):** mediana, quartis, min, max (KB/s, n=10); falhas/10; `conexao`, `1o byte`, `corpo` medianos (ms); CPU por nucleo (%) do perfil; RSR/TSR e quadros rx/tx de `eth.trafego`; linhas `placa na falha:` e `fase=`/`recebidos` do `update_falha.log`.

**Validacao separada em seis itens (barra andando NAO basta):**

| Item | Medida | Aprova |
|---|---|---|
| Responsividade da barra | barra do topo anda durante o download; CPU do nucleo do update | so informativa |
| Vazao | mediana e quartis de KB/s | mediana >= 500 KB/s |
| Integridade | SHA-256 de cada download | 10/10 conferem |
| Conclusao | `rede_vazao OK`, 0 falha, sem retry | n/n |
| Convivencia com a Quantum | A2/A3 contra A1; B2/B3 contra B1 | sem perda de vazao relevante |
| Preservacao do audio | com fluxo ativo: erros/xruns do audio durante o `vazao` (relatorio do teste de audio existente) | 0 a mais que sem `vazao` |

**Hipoteses (nunca "confirmado"):**
- H1 overrun do anel RX: sustenta = RSR 0x4 e vazao que sobe sem a Quantum; refutaria = RSR limpo com vazao baixa; teste = A1 contra A3 com o RSR.
- H2 espera ativa disputa CPU: sustenta = CPU do update alta e B melhor que A; refutaria = CPU baixa e vazao igual; teste = A contra B nas mesmas condicoes.
- H3 sleep de 10 ms atrapalha: sustenta = B pior que A sem Quantum, com RSR 0x4; refutaria = B >= A; teste = A1 contra B1.
- H4 perda fora do Pi: sustenta = RSR limpo, vazao igual com e sem Quantum, PC no mesmo switch ~6 MB/s; teste = A1 e B1 no mesmo horario do `vazao` do PC.
- H5 a Quantum (interrupcoes/xHCI ou a thread de audio) tira tempo do nucleo da rede: sustenta = A3 pior que A2 pior que A1; teste = o proprio gradiente.

**Decisao a partir do resultado.** RSR 0x4 presente -> net-rx128 sozinho como proximo pacote. RSR limpo e Quantum pior -> o problema e de escalonamento/CPU, fora desta frente (outra sessao). Nenhum dos dois -> investigar fora do Pi.

## 18. Orcamento do autoboot e kernel em partes de 1 MiB (2026-12-27, branch claude/autoboot-orcamento)

Dado: o `timeout 150 update autoboot` do `testes.sh` cortava o app aos 150 s, mas o orcamento do app e 60 s de rede + 480 s de download (renovado a cada arquivo). O Worker
(arquivos estaticos) responde 200 a Range, entao o `leanos.img` (~8,5 MiB) baixava inteiro de novo a cada boot; a 7-50 KB/s nao cabe em 150 s (precisa de >= 57 KB/s).
Hipotese H1 (sustenta: log do #0383 para em "baixando leanos.img" e recomeca; refutaria: staging com o leanos.img completo apos o corte; teste: `update vazao` + ver o staging).
Mudancas (so user space e scripts): (1) `timeout 600 update autoboot` (cobre 60+480 s + instalacao); (2) `scripts/pkg_publish.py` publica TAMBEM `blobs/<sha>.pNNN` (partes de 1 MiB)
para todo blob > 1 MiB (export e R2; a poda mantem as partes dos blobs vivos); (3) `update.rs`: sem Range (200), tenta as partes (GET simples, mesmos segmentos `.sNNN` retomaveis) e,
se der 404, volta ao arquivo inteiro. Cada parte que conclui renova o orcamento; um corte deixa o staging mais perto do fim e o proximo boot continua da primeira parte que falta.
**O PC precisa:** nada alem do fluxo de sempre (`pkg-atualizar.ps1` publica as partes sozinho); o proximo pacote publicado ja leva as partes. Pacotes antigos (sem partes) seguem funcionando (404 -> inteiro).
QEMU: `qemu-range-test.ps1` com 3 casos (com Range; sem Range e sem partes; sem Range com partes de 2048 B). Nao provado no QEMU: gravacao/montagem no /dados do Pi.
