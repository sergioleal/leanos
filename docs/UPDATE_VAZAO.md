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
