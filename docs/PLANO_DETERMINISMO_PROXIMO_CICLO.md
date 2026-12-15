# Plano do próximo ciclo: determinismo primeiro (2026-12-15)

Ordem definida pelo usuário: **Determinismo → Performance → Limites extremos → Otimização → Latência → AutoCfg.** Este documento entrega só o **P0** (inicialização e resíduos) para execução e **registra** P1 a P6 sem implementar nem executar. Não altera `docs/PLANO_ATUAL.md`. Complementa `docs/PLANO_ISOLAMENTO_E_RECUPERACAO.md` (seções 8 a 13). Regras de leitura: todo número com unidade, N e configuração; dado medido é dado; interpretação é hipótese (H) com o que sustenta, o que refutaria e o teste que decide; nada de "confirmado".

## 0. Referência preservada (#0290, `out\testes\20261215-124430`)
Config: kernel da branch `claude/g1-isolamento` (G1), rig com `recupera=1` (G2), `v0` (passa-direto), 48 kHz, bloco 6, `nucleo=livre`, 20 rodadas de 60 s (N = 20). Dados da gestora, mantidos: perda 0 (entrada/saída/erros/underruns) em 20/20; laço no núcleo 2 em todos os segundos; 0 eventos de recuperação; acúmulo de entrada 250 µs; custo médio 0,09 µs e máximo 1,43 µs por bloco; intervalo da thread de áudio 45 a 51 µs; 0 violações de deadline. **G1 previne, G2 recupera. Nada disso muda sem evidência.** Escopo proibido neste ciclo: alterar G1/G2, aumentar buffer ou guarda, otimizar DSP, reabrir o USB arquivado, iniciar o P5, mexer no planejamento operacional (atualização e coleta remotas são frente independente).

## 1. P0(a): determinismo da inicialização
Pergunta: por que configurações idênticas dão **nível de atraso relativo** de 3,5 a 27,0 ms (constante dentro da rodada)?

### 1.1 O que o instrumento mede (leitura de código, não hipótese)
`vivo_atraso_por_s` = (quadros escritos pelo rig desde t0) − (quadros tocados desde t0). Em `src/drivers/usb_audio.rs` (`pcm_take`), `PLAYED` conta só os quadros **tirados da fila PCM** (silêncio inventado por fila vazia vai para outro contador, `SILENT`). Logo, por construção, o valor é **a variação da fila PCM desde t0**: `fila_pcm(t) − fila_pcm(t0)`. Ele não inclui o anel de pacotes já à frente do último pacote concluído, e a ocupação absoluta em t0 não é conhecida. Isso é fato do código; o que ele **significa** para a latência é o que os testes abaixo decidem.

### 1.2 Evidências já existentes
Nível relativo em 0,10 s e no fim (µs), núcleo antes de `rt(true)`, no #0290 (N = 20; o nível fica constante ±0,1 ms depois dos primeiros 100 ms):

| Núcleo antes de rt(true) | Rodadas e nível em 0,10 s (ms) | N | Mediana (ms) |
|---|---|---|---|
| 0 | r4 17,1; r8 23,2; r13 13,1 | 3 | 17,1 |
| 1 | r9 13,8; r11 7,5; r17 27,0; r20 16,3 | 4 | 15,0 |
| 2 | r3 10,0; r5 12,4; r6 7,1; r10 12,1; r12 4,9; r16 9,4 | 6 | 9,7 |
| 3 | r1 4,5; r2 8,4; r7 9,6; r14 12,4; r15 3,5; r18 12,4; r19 7,8 | 7 | 8,4 |

Dado: 6 das 7 rodadas com núcleo 0 ou 1 têm nível acima de 12,4 ms (13,1 a 27,0); 0 das 13 rodadas com núcleo 2 ou 3 passam de 12,4 ms; a rodada r11 (núcleo 1, 7,5 ms) mostra sobreposição. Depois de `rt(true)` o laço está no núcleo 2 em 20/20 (G1). **É correlação; não atribuo causa** (H-I4 abaixo).
Transitório nos primeiros 100 ms: r1 (2,25 → 4,50 ms), r2 (10,25 → 8,38 ms), r14 (11,13 → 12,38 ms), r16 (10,25 → 9,38 ms), r20 (17,13 → 16,25 ms). A partir de 0,2 s o nível só varia centésimos de ms: o nível **nasce e assenta nos primeiros ~100 ms**.
#0288 (G1, N = 40, 20 s): 33 de 40 rodadas sem evento conhecido têm nível em 0,10 s entre +4,1 e +16,9 ms (mediana ~9 ms), com caudas de +20,1 e +26 a +27 ms; #0287 (kernel padrão, N = 40): +1,0 a +16,4 ms em 31 rodadas, −0,1 ms em 7 (rodadas com recuperação do G2) e ~50 ms em 2.
Contra a hipótese de "acúmulo de entrada no início": o acúmulo de entrada máximo do rig foi 250 µs no #0290 e não houve nenhum evento de recuperação (limiar 2000 µs), com níveis de 3,5 a 27 ms. O nível não é um backlog que o rig leu e escreveu de uma vez.

### 1.3 As perguntas do usuário, com o que se sabe e o que decide
| Pergunta | O que já se sabe | O que decide (campo no log do bloqueio10) |
|---|---|---|
| O atraso é real ou artefato da instrumentação? | O relativo é `fila_pcm(t) − fila_pcm(t0)` (§1.1). Como t0 não tem ocupação absoluta, **não se sabe**. | `vivo_fila_abs`: anel + fila PCM **absolutos** a cada 10 ms. H-I1 × H-I2 |
| A fila de saída tem níveis de ocupação diferentes? | Sem dado absoluto ainda. | Dispersão da ocupação absoluta média em 400 a 500 ms entre rodadas |
| Há diferença entre o instante da inicialização e o da ativação efetiva do áudio? | O código faz `rt(true)` → `audio_latency` → sonda → folga de silêncio → dreno → leitura de esc0/toc0 → laço; as durações não são medidas. | `vivo_init_instantes`: cada etapa em µs relativos ao início do laço, com o núcleo |
| O núcleo antes do `rt(true)` influencia? | Correlação do §1.2 (n pequeno). | Braço **G** (`nucleo=guarda`) × **L** (`livre`): intervenção, não correlação (H-I4) |
| O adiantamento efetivo varia entre inicializações? | O relativo varia 3,5 a 27,0 ms. O absoluto é desconhecido. | `vivo_partida`: anel + pcm médios em ~10, ~100 e ~500 ms e na última janela |
| Há estado relevante estabelecido antes do isolamento? | A fila PCM, o anel e o fluxo existem antes de t0 (folga de silêncio e dreno em `pos_start`). | `vivo_init_instantes`: sonda da fila **antes** da folga; `vivo_fila_abs` desde 10 ms |
| O `rt(true)` ocorre cedo o suficiente? | Por ordem de código vem antes de `audio_latency`; sob G1 a reserva vale já com a thread rt viva. Falta saber quanto tempo o rig fica fora do núcleo 2 depois dele. | `vivo_init_instantes`: `rt(true) fim`, 1ª volta no núcleo 2 e o núcleo em cada etapa |
| A ordem de init de threads e filas é determinística? | A ordem de código é fixa; as **durações** não são conhecidas. | Variância das etapas entre as 40 rodadas |

### 1.4 Hipóteses (todas abertas)
| H | Enunciado | Sustenta | Refutaria |
|---|---|---|---|
| H-I1 | O nível é **real**: a fila PCM absoluta difere entre inicializações e o áudio de saída espera esse tempo a mais. | A ocupação absoluta (pcm média em 400 a 500 ms) varia entre rodadas na mesma ordem e com o mesmo tamanho do relativo (diferença entre rodadas ≥ 3 ms). | A ocupação absoluta é igual em todas as rodadas (dispersão < 1 ms). |
| H-I2 | O nível é **artefato do baseline**: a variação vem de `fila_pcm(t0)` (folga de silêncio, dreno e leitura de esc0/toc0 em instantes diferentes), e a ocupação absoluta final é a mesma. | Ocupação absoluta final com dispersão < 1 ms **e** relativo = absoluto final − sonda antes de t0 nas 40 rodadas. | A ocupação absoluta final varia como o relativo (H-I1). |
| H-I3 | O nível depende do **intervalo entre o início do fluxo e a primeira leitura do rig** (instante de ativação efetiva). | Correlação de ordem (Spearman, N = 40) entre o relativo e "dreno feito → 1ª volta" ou "audio_latency fim → 1ª volta" com |ρ| ≥ 0,6. | |ρ| < 0,3 e esses intervalos quase constantes. |
| H-I4 | O **núcleo em que o rig está quando liga o áudio** influencia o nível (do núcleo 0/1, a migração para o 2 só acontece na próxima troca de contexto daquele núcleo, 6 a 16 ms, e a inicialização roda antes disso). | No braço G (laço já no núcleo 2 antes de `audio_latency`), a mediana cai e a dispersão encolhe (faixa interquartil ≤ metade da de L); no braço L, rodadas com núcleo 0/1 seguem altas. | G e L têm a mesma distribuição (teste de soma de postos, p ≥ 0,2), ou o relativo de L em núcleo 2/3 já é igual ao de 0/1. |
| H-I5 | A causa está **antes do isolamento**: um estado (fila PCM, anel, fluxo) herdado do fim da rodada anterior ou do settle. | A sonda da fila antes da folga (`vivo_init_instantes`) tem n > 0 e pcm média > 0 e correlaciona com o nível. | Sonda antes da folga zerada em todas as rodadas. |

Os resultados não decidem sozinhos entre H-I3 e H-I4 se os dois valerem: nesse caso a sequência é intervenção (§1.6, pacote seguinte).

### 1.5 Instrumentação (já no pacote bloqueio10; só no rig, sem operação bloqueante no caminho crítico)
- `vivo_fila_abs`: sonda do kernel (anel à frente do último pacote concluído + fila PCM, em µs; já existente, op 15 do soak) lida pelo rig **a cada 10 ms nos primeiros 500 ms e a cada 1 s depois**; cada entrada traz o instante, o número de voltas da thread de áudio na janela (n), anel mín/média e pcm média. O agregado da rodada (`fila_saida`) é refeito no mesmo formato de antes.
- `vivo_init_instantes`: contador de ticks e núcleo em 7 pontos (rt(true) ini/fim, audio_latency ini/fim, folga escrita, dreno feito, esc0/toc0 lidos), relativos ao início do laço; mais a 1ª volta no núcleo 2 e a sonda da fila antes da folga. Só lê o contador e o núcleo.
- `vivo_partida`: resumo de H-B: núcleo antes/depois, adiantamento efetivo (anel + pcm médios) em ~10, ~100, ~500 ms e na última janela, e o relativo em 0,1 s e no fim.
- `vivo_eventos` (M4): início no núcleo 3, trocas de núcleo nos 100 ms, voltas do rig ≥ 2 ms com instante e duração, gap do kernel (maior intervalo e contagem acima de 5 ms), janelas de 10 ms sem voltas do áudio (instante aproximado do gap), recuperações do G2.
- Intrusão única: a leitura da sonda a cada 10 ms nos primeiros 500 ms e a cada 1 s depois (uma chamada de sistema que monta um texto curto, sem trava).
**Resolução.** A sonda já devolve mín/média/máx por janela. Se, nos dados, a diferença entre o máx e o mín dentro de uma janela passar de 1 ms **ou** o nível mudar mais de 1 ms entre janelas consecutivas de 10 ms, a resolução é insuficiente e o passo seguinte é uma instrumentação pontual de maior resolução: um anel de 512 amostras (instante em µs, anel, pcm) gravado pela própria `q_probe` do kernel com `store` atômico (sem trava, sem espera), lido pelo rig só depois da rodada. **Só entra se esse critério disparar** (mudança no kernel de instrumentação, decidida depois do resultado).

### 1.6 Matriz experimental mínima
| Pacote | Braços | N | Duração | Mede | Decide |
|---|---|---|---|---|---|
| **bloqueio10** (`bloq_gh7`, kernel G1, `recupera=1`, `v0`, 48 kHz, bloco 6) | **L**: `nucleo=livre` (como o #0290); **G**: `nucleo=guarda` (o laço só liga a baixa latência depois de cair no núcleo 2). Alternados nas rodadas. | 20 + 20 rodadas de 20 s | ~23 min | `vivo_fila_abs`, `vivo_init_instantes`, `vivo_partida`, `vivo_eventos` + os campos de sempre | H-I1 a H-I5; resíduos (P0b) |
| bloqueio11 (**só se o bloqueio10 não decidir H-I3 × H-I4; não montado**) | espera de X ms entre a folga de silêncio e o dreno (X escolhido pelos intervalos medidos) × controle | 20 + 20 | ~23 min | intervenção no instante de ativação | H-I3 |

### 1.7 Critérios
Cada critério usa os 40 resultados; classificar por rodada, sem excluir nenhuma.
1. **Real × artefato** (H-I1 × H-I2): dispersão (máx − mín) da ocupação absoluta média em 400 a 500 ms, por braço. ≥ 3 ms → real; < 1 ms → artefato do baseline; entre 1 e 3 ms → inconclusivo (registrar).
2. **Níveis diferentes**: o mesmo, comparando L e G.
3. **Instante de inicialização × ativação**: durações das 7 etapas (mediana, mín, máx, N = 40); H-I3 pelo Spearman do §1.4.
4. **Núcleo** (H-I4): G × L pelo critério do §1.4, **não** pela correlação com o núcleo de partida.
5. **Estado herdado** (H-I5): sonda da fila antes da folga.
6. **Determinismo da ordem**: coeficiente de variação de cada etapa; uma etapa com máx > 10 × mediana é registrada com a rodada.
O pacote **não** muda nenhum buffer, guarda, limiar ou política; o G2 (`recupera=1`) fica ligado como no #0290 e qualquer acionamento é registrado.

## 2. P0(b): resíduos (~50 ms, 11,8 a 13,2 ms, ~4 ms) seguem ABERTOS
A ausência dos resíduos nas 1200 s do #0290 **não prova** que foram eliminados (o #0288 teve 3 de 40 rodadas com ~50 ms e 3 com ~27 ms, o #0287 2 de 40 com ~50 ms). Antes de qualquer investigação por resíduo, checar se **compartilham causa com os níveis iniciais**.

### 2.1 O que os dados existentes já dizem (cruzamento)
| Resíduo | Onde | Nível | Cabe na faixa do nível inicial do #0290 (3,5 a 27,0 ms)? |
|---|---|---|---|
| ~4 ms | #0287 A-r4 (+4,48), A-r12 (+4,48), R-r19 (+4,0) | 4,0 a 4,5 ms | **sim** (o #0290 tem 3,5 e 4,5 ms) |
| ~27 ms | #0288 A-r16 (+26,9), R-r2 (+27,6 → +26,0), R-r9 (0 → +26,8) | 26 a 27,6 ms | **sim** (o #0290 tem 27,0 em r17) |
| ~12 ms (intervalo da thread de áudio, não nível) | #0288 A-r12, R-r1, R-r5: 11 789, 12 459, 13 231 µs | gap do kernel | **não é nível**; coincide com os três ~50 ms de #0288 |
| ~50 ms | #0287 A-r6, A-r7; #0288 A-r12, R-r1, R-r5 | 50,0 a 53,2 ms | **não** (fora da faixa) e com gap de 10,2 a 13,2 ms em 5 de 5 |
### 2.2 Hipóteses de causa comum (abertas)
| H | Enunciado | Sustenta | Refutaria |
|---|---|---|---|
| H-C1 | Os resíduos de ~4 e ~27 ms **são a mesma população** do nível inicial variável (cauda de uma distribuição contínua); não são eventos separados. | A ocupação absoluta do bloqueio10 mostra uma distribuição contínua de 3,5 a 27 ms sem agrupamentos e **nenhuma** rodada L/G com evento próprio nesses níveis. | Aparece um agrupamento em ~4 ou ~27 ms com um evento co-ocorrente (volta, gap, troca de núcleo). |
| H-C2 | O resíduo de ~50 ms nasce de um **intervalo de 10 a 13 ms da thread de áudio logo no início** (o fluxo ganha um ou mais "quanta" de espera). | Nas rodadas com gap ≥ 10 ms, o salto do nível coincide (±10 ms) com uma janela de `vivo_fila_abs` com n baixo, e o relativo sobe em ~4 vezes o gap (50,4/12,6; 26,9/13,4). | Rodada com gap ≥ 10 ms sem salto, ou salto sem gap. |
| H-C3 | O nível inicial variável e o ~50 ms têm a **mesma causa de inicialização** (H-I3/H-I4) com magnitudes diferentes. | A etapa mais longa de `vivo_init_instantes` correlaciona com o nível em **todas** as rodadas, inclusive as de ~50 ms. | Os ~50 ms aparecem com as etapas de init normais. |
Ainda sem investigação extensa por resíduo: o bloqueio10 registra **para todas as rodadas** os mesmos campos (instante e duração do evento via `vivo_eventos`, núcleo, sonda absoluta) e a decisão sai da comparação entre os níveis iniciais e os resíduos.

## 3. Manifesto do pacote bloqueio10
| Item | Valor |
|---|---|
| Branch | `claude/g1-isolamento` (kernel G1: `src/task/mod.rs` de `4d2409f`, sem outra mudança no kernel) |
| Rig | `user/src/bin/rig.rs` com `vivo_fila_abs`, `vivo_partida`, `vivo_eventos`, `vivo_init_instantes` (só leitura de contadores e da sonda; nenhum buffer, guarda ou limiar muda) |
| Plano | `sdcard/planos/bloqueio10.txt` (580 B): `semente limite=60`, `bloq_gh7 ab limite=…`, esperado 23 min (40 rodadas de 20 s mais abertura), limite = 4× |
| Sessão | `sdcard/files/testes/bloq_gh7/{teste.sh,apps.txt}`; `sdcard/files/testes/bloqueio/r.sh` leva `vivo_partida`, `vivo_eventos`, `vivo_init_instantes` ao log do autorun |
| Pacotes de áudio | `v0` (passa-direto); sem modelos NAM/IR |
| Montagem | `sd-stage -Plano bloqueio10` (kernel padrão da branch G1, sem features extras); a gestora monta e grava |
| Saída | `/dados/testes/bloq_gh7/<braço>-r<N>/resultado.txt` com as 4 linhas novas |
Prova em QEMU (encanamento, branch G1): `qemu-bloqueio-test` OK (`bloq_gh7` 1/1, 7 sessões, ids L-rN e G-rN, `check-bloqueio` ok) e `qemu-nucleo3-test -Exclusivo` com `recupera=1`: as 4 linhas novas aparecem no `resultado.txt` (por exemplo `vivo_init_instantes` com as 7 etapas, `rt(true) ini −19 440 µs` e `rt(true) fim −7 555 µs` no QEMU). **Limite:** o QEMU simula o áudio e a sonda da fila devolve 0 (n 0), então só o Pi real preenche `vivo_fila_abs` e `vivo_partida`; o analisador de texto da sonda (`parse_fila_q`) só foi provado com o caso n = 0 e por leitura do formato do kernel.

## 4. Decisões que dependem dos resultados
| Resultado do bloqueio10 | Decisão |
|---|---|
| H-I2 sustentada (ocupação absoluta igual entre rodadas) | O nível relativo é artefato do baseline; passa a ser reportado só como absoluto (`vivo_fila_abs`); nada a corrigir na inicialização; P1 segue. |
| H-I1 sustentada e H-I4 sustentada (G encolhe a dispersão) | A inicialização precisa ligar a baixa latência já no núcleo 2: decidir **com o usuário** se a guarda passa a ser padrão do rig (mudança só no rig, não no G1). |
| H-I1 sustentada, H-I4 refutada, H-I3 sustentada | Executar o bloqueio11 (intervenção no instante de ativação) antes de qualquer mudança. |
| H-I1 sustentada e nenhuma das duas | Resolução insuficiente ou causa fora do rig; ativar a instrumentação de maior resolução do §1.5 (kernel, sem bloqueio) antes de seguir. |
| Aparecem ~50 ms com gap (H-C2) | Registrar a causa candidata (gap da thread de áudio no início) para o ciclo de Performance; sem tratar agora. |
| Resíduos de ~4/~27 ms dentro da faixa contínua (H-C1) | Reclassificar como parte do nível inicial. |

## 5. Frentes registradas (NÃO implementar nem executar neste ciclo)
| # | Frente | Escopo registrado | Pré-requisito / regra |
|---|---|---|---|
| P1 | **Round-trip físico absoluto** | Quantum + loopback validado, G1+G2, cadeia vazia. Métricas: média, P50, P99, P99,9, máximo; variação por sessão, por inicialização e por boot; filas; integridade. Distinguir da métrica relativa. Decisão do usuário (2026-12-15): **tira o round-trip do backlog** assim que a origem dos níveis for entendida. | Cabo de loopback Main 1 → entrada 1 validado pelo usuário; P0(a) respondido. Item B1 do backlog (§13 do plano de isolamento) é movido para cá nesse momento. |
| P2 | **Cadeias reais progressivas** | NAM Full, IR curta, IR longa, NAM+IR, LOPS, cadeia musical, 2 e 4 em série. Separar custo de algoritmo, esperas, contenção, kernel, movimentação, picos e transporte. **Sem otimizar.** | P0 e P1; modelos e IRs do usuário (nada no repo). |
| P3 | **Fork-join com G1** | Afinidade, isolamento USB/controle, sincronização, espera, maior conclusão, migrações, prazos; 2 e 4 cadeias independentes com 1 e 2 threads. Paralelismo só com benefício líquido. | P2. |
| P4 | **Baseline 2 pós-determinismo** | Comparar com a histórica nas mesmas condições; reavaliar taxas, multitaxa, S1/S2, guarda, capacidade por núcleo e multicore. | P0 a P3. |
| P5 | **Inscenity Extreme Benchmark (FUTURO, NÃO EXECUTAR)** | Metas aspiracionais de round-trip: 1 NAM+IR < 1 ms; 4+4 em série < 1,5 ms; 8+8 < 2 ms; 16+16 < 2,5 ms; 32+32 < 3 ms. Sem confundir capacidade agregada com serial; sem paralelismo artificial. | Só depois de P4; não iniciar. |
| P6 | **Recalibração do AutoCfg na Baseline 2** | Sem compensar imprevisibilidade evitável com conservadorismo. | P4. |

## 6. Resultado do bloqueio10 (#0293) e o bloqueio11 (P0 continua; 2026-12-15)

Dados abaixo = os que a gestora colheu em `out\testes\20261215-142504\bloq_gh7` (N = 40 rodadas de 20 s, 20 L + 20 G, G1+G2, kernel G1; 37 OK, 3 PARCIAL). Interpretações = hipóteses.

### 6.1 O que o #0293 respondeu (dado)

| Pergunta do §1.3 | Resposta medida (N = 40) |
|---|---|
| O atraso inicial é real ou artefato do baseline? | **Real**: adiantamento absoluto (anel + fila PCM) em 100 ms = 9,5 a 63,3 ms, constante na rodada (= nível relativo + ~4 ms de anel). H-I1 sustentada, H-I2 refutada. |
| Três regimes | **A** 29/40: anel já cheio aos 20 ms, total 9,5 a 20,5 ms, estável desde ~70 ms. **B** 8/40 (L-r10, 12, 14, 18, 20; G-r11, 13, 17): a thread de áudio não dá nenhuma volta nas janelas 10 a 80 ms (n = 0, anel 0) e só começa por volta de 85 a 90 ms, com a fila PCM já em ~27 ms; nível 27 a 31 ms (4 rodadas em exatamente 31 000 us). **C** 3/40 (G-r2, 7, 8): nível 56 a 63 ms, anel já com 38 a 44 ms aos 20 ms e UM gap da thread de áudio de 13,0 / 18,6 / 13,0 ms nos primeiros 100 ms; as 3 falham `vivo_sem_gaps_5ms`. |
| Núcleo antes do `rt(true)` explica? | **Não**: com núcleo 2 antes (12 rodadas dos 2 braços) o nível vai de 11,7 a 61,7 ms; no braço L, medianas 13,9 / 16,0 / 14,9 ms (n = 7 / 6 / 7, sem ordem). A correlação do #0290 não se repetiu. |
| Instante do `rt(true)` ordena o nível? | Não (−0,6 a −44,6 ms antes do laço, sem ordem). |
| Resolução de 10 ms bastou? | Sim; `vivo_eventos` mostra gap só nos 3 do regime C; 0 recuperações G2; 0 perdas; laço no núcleo 2 em 40/40. |
| Resíduo ~50 ms | **Reproduzido**: regime C, 0/20 no braço L e 3/20 no G (20 rodadas não separam os braços). |

**Limite do braço G (dado):** `nucleo=guarda` não controlou o núcleo antes do `rt(true)` (G: antes = 0:2, 1:7, 2:6, 3:5), só garante o laço no 2 depois. O braço G não testou a causa direta; a conclusão sobre o núcleo vem do cruzamento.

**Dado novo, do `vivo_init_instantes` (L-r10, regime B):** `audio_latency` leva ~1 us (−576 → −575 us); ela só levanta bandeiras do kernel (`set_latency`). Quem executa a partida é a thread de áudio, que estava dormindo no modo normal (`ksleep(5)`) e só reage à bandeira na volta seguinte. Portanto "o instante da ativação" não é o da chamada: é o instante em que a thread de áudio acorda, se fixa (`kpin_audio`) e dá a 1ª volta tardia. Esse intervalo não estava medido.

### 6.2 Hipóteses refinadas (abertas; a numeração H-S1..H-S3 é a da gestora)

| H | Enunciado | Sustenta | Refutaria | Teste que decide |
|---|---|---|---|---|
| H-S1 | nível = (instante em que a thread de áudio começa a consumir) − (instante em que o rig começa a escrever); o regime B começa a consumir ~80 ms depois | no regime B o marco 6 (1º consumo da fila PCM) cai ≥ 60 ms depois do 1º instante do laço, e no regime A, ≤ 20 ms; no braço E (rig espera) o regime B some e o nível cai | no regime B o marco 6 cai cedo (< 20 ms) e a fila PCM já chega a 27 ms por outro caminho; ou o braço E mantém o regime B | marcos de kernel + braço E |
| H-S1a | o atraso do regime B está no sono da thread: `ksleep(5)` acordando tarde (a thread, não fixada, só roda nos núcleos 0/1 com G1) | marco 1 (a thread viu `low`), com valor "us desde o último sono" alto (≥ 50 ms), e o marco 2 logo depois | o marco 1 cai cedo e o atraso está depois (`kpin_audio` ou a 1ª volta) | marcos 9, 1, 2, 3 |
| H-S1b | o atraso está na migração para o núcleo 3 (`kpin_audio`) | marcos 1 → 2 com intervalo grande | marcos 1 → 2 curtos | marcos 1, 2 |
| H-S1c | o atraso está em `audio_service` (trava `AUDIO` / `AUDIO_HOLD`) ou na 1ª volta tardia | marcos 3 → 4 (ou 3 → 8) com intervalo grande | marcos 3, 4 e 8 juntos | marcos 3, 4, 8 |
| H-S2 | o regime C vem de uma parada de 13 a 18 ms da thread de áudio logo após o início (anel pré-cheio de 38 a 44 ms), talvez a mesma causa do gap de 10 a 13 ms dos resíduos antigos | no regime C o marco 6 cai cedo e há um intervalo ≥ 13 ms entre os marcos de início e o 1º consumo ou um gap em `vivo_eventos`; mesma duração nas rodadas antigas | regime C sem gap e com os marcos cedo | marcos + `vivo_eventos` |
| H-S3 | a fase de partida do fluxo USB de saída (1º envio isócrono, folga, assentamento) não é determinística, independente da thread | marco 5 (1ª campainha) tarde ou variável com o marco 4 estável; anel inicial ≠ do esperado | marco 5 colado ao marco 4 em todas as rodadas | marcos 4, 5, 7 |

### 6.3 Instrumentação de kernel (bloqueio11; só `store` atômico, sem trava, sem alocação, sem espera no caminho crítico)

Doze marcos (0 a 11), cada um guardando UMA vez (o 1º instante) o `cntpct` (o MESMO contador que o rig lê com `ticks()`, então tudo cai na mesma linha do tempo do 1º instante do laço), o núcleo e um valor. `set_latency` zera todos: os marcos valem para a rodada que começa nela. A leitura é o `audio_soak_text` op 26, feita UMA vez pelo rig aos ~600 ms de laço (fora do caminho crítico).

| # | Marco | Valor | Decide |
|---|---|---|---|
| 0 | `set_latency` chamado (núcleo de quem chamou) | argumento | referência |
| 9 | último `ksleep` do modo normal da thread de áudio | instante | H-S1a (sono) |
| 1 | a thread de áudio viu `low` | us desde o último sono | H-S1a |
| 2 | `kpin_audio(true)` retornou | – | H-S1b |
| 3 | 1ª volta já fixada (antes de `audio_service`) | – | H-S1c |
| 4 | 1º `fill_late` | quadros na fila PCM | H-S1, H-S1c |
| 5 | 1ª campainha com pacotes novos | pacotes no anel | H-S3 |
| 6 | 1º `pcm_take` que levou quadros (1º consumo) | quadros | H-S1 |
| 7 | 1ª volta que vê a fila PCM não vazia | us | H-S1 |
| 8 | 1ª `audio_service` concluída | 1 se fez algo | H-S1c |
| 10 | 1º pacote de captura válido (quadros > 0) depois de `set_latency` | quadros | IN Ready |
| 11 | 1ª conclusão de transferência de SAÍDA depois de `set_latency` (controlador; NÃO é reprodução pelo DAC) | – | OUT Ready |

Custo no caminho crítico: um `load` atômico por volta da thread de áudio (marcos 3, 4, 5, 8) e um no `pcm_take`; depois do marco tomado nada mais é escrito. Não muda buffer, guarda, limiar, afinidade, tique nem driver. No rig sai a linha `vivo_marcos_kernel` (cada marco em us relativos ao 1º instante do laço, com núcleo e valor).

### 6.4 Braço que ordena a partida (intervenção para H-S1; sem folga extra)

`partida=espera`: antes de QUALQUER escrita do rig (folga de silêncio, laço), o rig espera, fora do laço, o marco 4 (1º `fill_late`), até 500 ms (`vivo_marcos_kernel` registra quanto esperou e se o marco apareceu). Nada é acrescentado à fila: o que muda é só a ordem relativa entre "thread de áudio começa a consumir" e "rig começa a escrever". Efeito esperado, a verificar: se H-S1 vale, o regime B (nível 27 a 31 ms) some; se o rig esperar demais e a thread consumir uma fila vazia no início, aparecem silêncio inventado ou underrun no começo (seria dado, não ajuste). A variante inversa (o áudio só consumir depois da folga escrita) exige mexer na thread do kernel e fica para o bloqueio12, só se o resultado pedir.

### 6.5 Matriz mínima

| Sessão | Braços | N | Duração | Config comum |
|---|---|---|---|---|
| `bloq_gh8` (plano `bloqueio11`, ~35 min, limite 4 x = 8400 s) | C = controle (`nucleo=guarda recupera=1`, como o #0293) x E = `partida=espera` x T = controle + `trava=mede` (só mede a trava da fila PCM) | 20 por braço, ordem rotativa por rodada | 20 s | kernel G1 + marcos, G2 ligado, v0, 48 kHz, bloco 6, Quantum pos3 (usb0 p2), pos1 vazia |

Por que N = 20 por braço: o regime B apareceu em 8/40 (20 %); se o braço E o eliminar, 0/20 contra ~4/20 esperadas no controle (probabilidade de 0/20 sob p = 0,2 ≈ 1 %). O regime C (3/40) não será decidido por 20 rodadas: serve para ver o marco do atraso, não para separar braços.

### 6.6 Critérios

| Resultado | Leitura (hipótese) | Decisão |
|---|---|---|
| Marco 1 (ou 9→1) tarde no regime B, cedo no A | atraso no sono da thread (H-S1a) | próximo: por que a thread acorda tarde (tique, núcleos 0/1, concorrência); não mexer no escalonador sem OK |
| Marcos 1→2 grandes | migração (H-S1b) | idem, olhar `kpin_audio` |
| Marcos 3→4/8 grandes | trava `AUDIO` ou 1ª volta (H-S1c) | idem, olhar quem segura `AUDIO` |
| Braço E sem regime B e nível menor | H-S1 sustentada | decidir o desenho da partida determinística com o dono do kernel |
| Braço E mantém regime B | H-S1 refutada: o nível não é só ordem rig x thread | olhar H-S3 (partida do fluxo) |
| Regime C com intervalo ≥ 13 ms entre marcos | H-S2 | cruzar com o gap de 10 a 13 ms dos resíduos antigos |
| Marcos variam sem relação com o regime | nível vem de outra fonte | bloqueio12 por decisão |

### 6.7 Manifesto do pacote bloqueio11

| Item | Valor |
|---|---|
| Branch | `claude/g1-isolamento` |
| Plano | `-Plano bloqueio11` (`sdcard/planos/bloqueio11.txt`) |
| Sessão | `sdcard/files/testes/bloq_gh8/` (teste.sh + apps.txt); `sdcard/files/testes/bloqueio/r.sh` com a linha `marcos` |
| Kernel | G1 + marcos (`usb_audio.rs`, `xhci.rs`, `usb.rs`, `syscall.rs` op 26) + sonda estendida (op 15: entrada do kernel, tocados, silêncio inventado) + contador de voltas bloqueadas por `AUDIO_HOLD` |
| Rig | `partida=espera`, `trava=mede`, linhas `vivo_marcos_kernel`, `vivo_sequencia`, `vivo_assimetria`, `vivo_prontidao`, `vivo_evolucao`, `vivo_trava_pcm` |
| Duração esperada / limite | 35 min / 8 400 s (4 x) |
| Não montado | a gestora monta e grava |

## 7. Diretriz do usuário para o bloqueio11 (registrada em 2026-12-15, via gestora)

> **REVISÃO DA ARQUITETURA.** Caminho = Quantum → USB IN (núcleo 3) → fila de ENTRADA → DSP/rig (núcleo 2) → fila PCM → USB OUT (núcleo 3) → ANEL USB → Quantum. Entrada: produtor 3, consumidor 2. PCM: produtor 2, consumidor 3. Anel: produtor 3, consumidor controlador USB. O 3 é produtor da entrada E consumidor da saída; o 2 é consumidor da entrada E produtor da saída: são TRÊS estágios (IN, DSP, OUT), não dois núcleos.
>
> **PERGUNTA CENTRAL.** Por que o 3 produz entrada que deixa o 2 processar e escrever na fila PCM, mas não consome essa fila na cadência certa durante a inicialização? Hipótese de assimetria IN × OUT na partida, investigada primeiro, sem dá-la como confirmada.
>
> **P0 — MAPEAR A SEQUÊNCIA** com referência temporal COMUM entre núcleos (mesmo contador): init da thread USB (3); prep USB IN (3); prep USB OUT (3); 1ª captura válida (3); 1ª escrita na fila de entrada (3); init do rig (2); rt(true) (2); 1ª leitura da fila de entrada (2); 1º processamento (2); 1ª escrita na fila PCM (2); 1ª leitura da fila PCM (3); 1ª submissão USB OUT (3); 1ª conclusão USB OUT (controlador/kernel); entrada no regime estável (ambos). Registrar também: ocupação inicial de cada fila; evolução nos 500 ms; amostras produzidas e consumidas; adiantamento efetivo; intervalos entre voltas da thread USB; MOTIVOS pelos quais uma etapa deixa de progredir. Distinguir dado real de áudio, silêncio de preenchimento inicial e transferências já submetidas; NÃO confundir conclusão de transferência USB com reprodução física pelo DAC.
>
> **HIPÓTESES** (sempre com sustenta/refuta): **H-INOUT** (USB IN operacional antes do OUT, rig acumula na PCM; sustenta: produção de entrada e escrita PCM antes de consumo efetivo da saída; refuta: IN e OUT operacionais desde o início com consumo regular); **H-START** (acúmulo depende da ordem e do intervalo entre ativação dos 3 estágios; sustenta: associação reproduzível entre sequência e regimes A/B/C; refuta: sequências equivalentes com ocupações bem diferentes); **H-STOP** (parada de 13–18 ms da thread USB contribui para os níveis altos; determinar se afeta IN, OUT ou ambos; EXPLICAR como o núcleo 2 continua produzindo nesse intervalo, considerando dados já acumulados na entrada); **H-PRIME** (anel USB OUT preenchido acima do mínimo antes do regime; medir SEPARADAMENTE a contribuição do anel e da fila PCM); **H-QUEUE** (por que o nível inicial não converge para a menor ocupação sustentável).
>
> **P1 — ESTADOS DE PRONTIDÃO.** IN Ready (captura operacional, amostras válidas, fila de entrada preparada, cadência de produção estabelecida); DSP Ready (G1 aplicado, afinidade, memória, plugins inicializados, filas acessíveis, sem init tardia); OUT Ready (transporte de saída preparado, recursos e buffers inicializados, anel em condição conhecida, capacidade efetiva de consumir a fila PCM na cadência). A 1ª volta da thread USB NÃO equivale automaticamente a OUT Ready: identifique quais condições realmente demonstram OUT Ready e instrumente IN Ready, DSP Ready e OUT Ready.
>
> **P2 — PARTIDA DETERMINÍSTICA** (só PROPOR a menor alteração, NÃO implementar antes de apresentar análise, hipóteses, manifesto e a proposta): máquina de estados simples INIT → PREPARE → READY → PRIME → RUN; fluxo normal só começa quando todos os estágios necessários estiverem prontos; se o USB OUT depender de dados para iniciar, mecanismo explícito de preenchimento inicial MÍNIMO sem dependência circular produtor-consumidor. PROIBIDO: esperas fixas arbitrárias, aumento de buffers, aumento de guarda, acúmulo preventivo excessivo, descarte silencioso de amostras, reinicializações sucessivas para escolher um resultado favorável. A sincronização ocorre na inicialização e não pode introduzir bloqueio no caminho crítico em regime RT.
>
> **P3 — VALIDAR:** comparar a inicialização atual × ordenada, preservando Quantum ES 2, 48 kHz, bloco 6, cadeia vazia, G1, G2 como recuperação excepcional, mesmos parâmetros de transporte. Medir ocupação inicial da entrada, da PCM e do anel, adiantamento absoluto, variabilidade entre inicializações, tempo até o regime estável, perdas, underruns, erros, violações de deadline, acionamentos do G2; depois, latência física absoluta por loopback.
>
> **CRITÉRIOS:** zero perdas/erros/underruns/migrações/violações de deadline/G2 em operação normal; ocupação inicial MÍNIMA, CONHECIDA e REPRODUZÍVEL; sem crescimento persistente das filas; sem diferenças injustificadas entre inicializações; sem bloqueio adicional na execução; menor latência sustentável. «Não basta transformar 9–63 ms imprevisível em 10 ms previsível: queremos determinismo no MENOR patamar possível.»
>
> **ESCOPO:** não modificar o DSP; não reabrir a afinidade (G1 resolvido); não alterar driver nem escalonador antes de identificar a causa; sem sincronização complexa se uma máquina de estados simples bastar; não iniciar novos benchmarks enquanto a imprevisibilidade da inicialização não estiver explicada; aproveitar o bloqueio11 já planejado acrescentando só a instrumentação para distinguir IN Ready, DSP Ready e OUT Ready; apresentar análise, hipóteses, manifesto e a menor alteração proposta ANTES de implementar a solução. Princípio: isolamento = onde executar; sincronização = quando; controle das filas = quanto acumular; determinismo exige controlar os três.

## 8. Mapa dos 14 eventos: o que já havia, o que o bloqueio11 acrescenta

Todos no MESMO contador (`cntpct`, o `ticks()` do rig e o `counter()` do kernel), em us relativos ao 1º instante do laço; linha `vivo_sequencia` do resultado. «boot» = evento do início do fluxo, anterior à rodada (carimbos `t_*` do `audio info`, já existentes); os demais valem para a rodada (zerados por `set_latency`).

| # | Evento (estágio) | Fonte | Observação |
|---|---|---|---|
| 1 | init da thread USB (3) | `THREAD_T0` (novo, boot) | núcleo não registrado: a thread só se fixa no 3 depois de `low` |
| 2 | prep USB IN (3) | `t_cap_db` (existente, boot) | 1ª campainha da captura |
| 3 | prep USB OUT (3) | `t_out_db` (existente, boot) | 1ª campainha da saída do fluxo |
| 4 e 5 | 1ª captura válida / 1ª escrita na fila de entrada (3) | marco 10 (novo) | a escrita no anel da captura é feita na mesma volta de `on_cap`; um único instante |
| 6 | init do rig (2) | `INIT_T[0]` | início de `on_start_modo` |
| 7 | `rt(true)` (2) | `INIT_T[1]` | concluído |
| 8 | 1ª leitura da fila de entrada (2) | `RIG_T[0]` (novo) | `capture::read` com quadros, no laço |
| 9 | 1º processamento (2) | `RIG_T[1]` (novo), com o núcleo | 1º bloco em `process_block` |
| 10 | 1ª escrita na fila PCM (2) | `INIT_T[4]` (silêncio de folga) e `RIG_T[2]` (1ª real, no laço) | separa silêncio de preenchimento de dado real |
| 11 | 1ª leitura da fila PCM (3) | marco 6 | 1º `pcm_take` que levou quadros |
| 12 | 1ª submissão USB OUT (3) | marco 5 | 1ª campainha com pacotes novos |
| 13 | 1ª conclusão USB OUT | marco 11 (novo) | evento do controlador; NÃO é reprodução pelo DAC |
| 14 | regime estável | derivado de `vivo_fila_abs` | 1ª janela a partir da qual anel + PCM ficam a < 1000 us do valor final |

**Ocupação das 3 filas e anel × PCM separados** (`vivo_evolucao`, a cada 10 ms até 100 ms e a cada 50 ms até 500 ms): `anel` (us, já posto no anel USB à frente do último pacote concluído) e `pcm` (us, fila PCM) separados; `ek` (fila de entrada do kernel, quadros do anel da captura ainda não lidos); `er` (fila de entrada do rig, quadros); acumulados `lidos` (da captura), `esc` (escritos pelo rig), `toc` (tocados = quadros reais tirados da fila PCM, incluindo o silêncio de folga que o rig escreveu), `sil` (silêncio INVENTADO pelo kernel por falta de dado). Assim se distingue dado real, silêncio de preenchimento (entra em `toc`) e silêncio inventado (`sil`); as transferências já submetidas são o `anel`. Intervalos entre voltas da thread USB: `n` de voltas por janela e o gap máximo (`vivo_eventos`). Motivos de uma etapa não progredir: `hold_voltas` (voltas sem `audio_service` por `AUDIO_HOLD`), `n = 0` (thread parada), `pcm 0` com anel (nada a consumir), `er`/`ek` crescendo (consumidor parado).

## 9. Estados de prontidão (instrumentados em `vivo_prontidao`; condições são hipóteses de trabalho)

| Estado | Condição medida | Por que esta condição | O que ela NÃO demonstra |
|---|---|---|---|
| IN Ready | 1º pacote de captura válido no kernel (marco 10) E 1ª leitura pelo rig (`RIG_T[0]`) | captura operacional entregando quadros e rig consumindo; a cadência se vê em `lidos` e `ek` de `vivo_evolucao` | que a cadência já é estável (ver `ek` ao longo dos 500 ms) |
| DSP Ready | 1º bloco processado (`RIG_T[1]`) no núcleo 2 (G1 aplicado) | cadeia, memória e plugins já inicializados (a cadeia é montada antes do laço) | custo por bloco estável (é outra medida) |
| OUT Ready | thread em modo tardio (marco 4) E campainha com pacotes (5) E conclusão OUT (11) E 1º consumo da fila PCM com quadros (6) | mostra que o transporte de saída recebe e o controlador conclui; a 1ª volta da thread (marco 3) NÃO é usada | reprodução pelo DAC (não observável por software) nem que o consumo já seja regular (ver `toc` e `sil`) |

A linha informa também em que ordem os três ficaram prontos.

## 10. Hipóteses da diretriz (abertas) e como o bloqueio11 as decide

Dado de partida (§6.1, N = 40): a thread de áudio só começou a consumir ~85 a 90 ms depois do início do laço em 8/40 rodadas (regime B); em 3/40 houve um gap de 13 a 18 ms logo no início (regime C).

| H | Sustenta | Refutaria | Medida que decide |
|---|---|---|---|
| H-INOUT: IN operacional antes do OUT; o rig acumula na PCM | `lidos` e `esc` crescem antes de o marco 6 (1º consumo) e de o 11 (1ª conclusão OUT); no regime B o marco 6 vem ≥ 60 ms depois do 1º instante do laço | IN e OUT operacionais desde o início: marcos 10 e 6/11 juntos e `toc` crescendo desde a 1ª janela | `vivo_sequencia` + `vivo_evolucao` (`esc` x `toc`) |
| H-START: o acúmulo depende da ordem e do intervalo entre a ativação dos 3 estágios | associação reproduzível entre a ordem/intervalos dos marcos e os regimes A/B/C (N = 40 do braço C + braço E) | sequências equivalentes (mesmos intervalos) com ocupações bem diferentes | cruzar `vivo_sequencia`/`vivo_prontidao` com o nível por rodada |
| H-STOP: a parada de 13 a 18 ms da thread USB contribui para os níveis altos; afeta IN, OUT ou ambos | no regime C, `n = 0` ou gap numa janela e, nela, `ek`/`er` crescendo (IN parado) e/ou `pcm` crescendo sem `toc` (OUT parado); `ek` e `er` ajudam a explicar por que o núcleo 2 continua produzindo: o rig consome dados já acumulados na entrada (`ek` cai) e escreve na PCM enquanto o OUT está parado | gap sem relação com `ek`, `pcm` e `toc` | `vivo_evolucao` por janela de 10 ms |
| H-PRIME: o anel USB OUT é preenchido acima do mínimo antes do regime | `anel` > o lead pedido (`audio_latency`) em ~20 ms (regime C: 38 a 44 ms) | `anel` ≈ lead em todas as rodadas e o excesso está na PCM | `anel` e `pcm` separados em `vivo_evolucao` e `vivo_partida` |
| H-QUEUE: o nível inicial não converge para a menor ocupação sustentável | o total (anel + pcm) fica fixo no valor do regime até o fim, sem descer; nada na rodada o recupera (G2 só age sobre a entrada) | o total desce sozinho para um piso comum | `vivo_fila_abs` ao longo de 20 s |

## 11. PROPOSTA da menor alteração (SÓ PROPOSTA: nada implementado; depende do resultado do bloqueio11; refinada em duas opções na §12.5)

**Princípio** (do usuário): isolamento = onde executar (G1, já resolvido); sincronização = quando; controle das filas = quanto acumular.

**Máquina de estados simples, no rig (sem mexer em DSP, driver, escalonador nem afinidade):**

| Estado | O que faz | Condição de saída (evento, não espera fixa) |
|---|---|---|
| INIT | `rt(true)`, `audio_latency` (já feitos hoje) | concluídos |
| PREPARE | aguarda OUT Ready e IN Ready: lê o op 26 (marcos 4, 5, 10, 11 e 6 do kernel) com sono curto de 1 ms (já é o que o `partida=espera` faz, hoje só pelo marco 4) | OUT Ready E IN Ready; o limite de tempo (500 ms) é só detector de falha: se estourar, a rodada FALHA e registra o motivo (sem prosseguir em silêncio) |
| READY | DSP já pronto (cadeia montada antes do laço) | imediata |
| PRIME | escreve o MÍNIMO de silêncio de preenchimento, K blocos (K = o menor valor sustentável que o bloqueio11 mostrar em regime A, sem acrescentar folga), depois drena a entrada acumulada (`drena_entrada`, já existe) | K blocos escritos e entrada drenada |
| RUN | laço normal | fim do teste |

**Por que não há dependência circular:** o consumidor (thread USB) já está rodando e inventa silêncio (`sil`) enquanto não há dado; o produtor (rig) só começa depois de ver o consumidor pronto; o preenchimento é silêncio escrito sem esperar a entrada. A sincronização acontece antes do laço (INIT → RUN) e o laço de RT não ganha bloqueio nenhum.

**Mudança no kernel só se o resultado exigir:** se o OUT Ready não puder ser deduzido dos marcos (por exemplo, a thread nunca chegar ao marco 11 sem dado), o menor acréscimo seria um indicador de leitura `out_ready` no op 26 (já derivável hoje dos marcos 4, 5, 11), sem mudar nenhum comportamento. Mudança de comportamento do kernel (o consumo só começar depois do PRIME) fica FORA desta proposta: só entra por decisão, depois de o bloqueio11 dizer se a ordem rig x thread explica os regimes.

**Proibido e respeitado:** nenhuma espera fixa (só eventos; o limite de 500 ms detecta falha), nenhum aumento de buffer ou guarda, nenhum acúmulo preventivo (K é o mínimo medido), nenhum descarte silencioso (o `drena_entrada` existente descarta só a captura anterior ao laço e já é contabilizado), nenhum reinício sucessivo para escolher resultado.

**Validação (P3) depois da implementação, se decidida:** comparar a partida atual (braço C) x ordenada (braço E evoluído) com Quantum ES 2, 48 kHz, bloco 6, cadeia vazia, G1, G2: ocupação inicial da entrada, da PCM e do anel, adiantamento absoluto, variabilidade entre inicializações, tempo até o regime estável, perdas, underruns, erros, violações de deadline e acionamentos do G2; depois, a latência física absoluta por loopback (P1 do §5, que exige o cabo).

**Critério de sucesso (do usuário):** ocupação inicial mínima, conhecida e reprodutível, no menor patamar possível: não basta trocar 9–63 ms imprevisíveis por 10 ms previsíveis.

## 12. Complementos do usuário (17:2x a 17:5x): H-INOUT primeiro, trava, sinal, duas opções

### 12.1 Ordem das hipóteses (muda em relação ao §10)

A assimetria entre USB IN e USB OUT **dentro do próprio núcleo 3** é hipótese, não causa demonstrada, e vem PRIMEIRO. A sincronização entre núcleos (3 x 2) só entra se a H-INOUT for refutada.

| Ordem | Hipótese | Sustenta | Refutaria | Medida (mesmo contador, linha `vivo_assimetria`) |
|---|---|---|---|---|
| 1 | **H-INOUT dentro do 3**: a thread USB ativa/serve o IN e o OUT em instantes ou cadências diferentes na partida, e o 1º consumo da PCM vem depois de a captura já estar entregando | IN 1ª captura válida bem antes de OUT 1ª submissão / 1ª conclusão / 1º consumo da PCM, e a diferença acompanha o regime (B: grande) | OUT submissão, conclusão e consumo colados à captura válida em todos os regimes | fluxo: IN prep, OUT prep, feedback prep, IN/OUT/feedback 1ª conclusão (carimbos do início do fluxo); rodada: marcos 10 (IN válida), 5 (OUT submissão), 11 (OUT conclusão), 6 (1º consumo), 3 e 8 (1ª volta no modo novo); diferenças OUT − IN |
| 2 | **H-MODO** (achado de leitura de código da gestora, confirmado abaixo): a thread dormia no modo normal e só reage depois de acordar do `ksleep` | marco 1 (viu `low`) tarde no B/C, cedo no A; `gap_pulado_us` alto | 1ª volta no modo novo logo depois do `audio_latency` em todos os regimes | marcos 0 → 9 → 1 → 2 → 3 → 8 e `gap_pulado_us` |
| 3 | H-STOP, H-PRIME, H-QUEUE, H-START (§10) | como no §10 | como no §10 | `vivo_evolucao`, `vivo_sequencia` |
| 4 | Sincronização 3 x 2 (só se a 1 for refutada): ordem de ativação dos estágios e coupling pela trava | atraso do consumo explicado pela ordem rig x thread (braço E) ou pela espera na trava | braço E mantém o regime e a trava não tem espera relevante | braço E e `vivo_trava_pcm` |

### 12.2 Achados de leitura de código (fato, a gestora pediu confirmar ou refutar)

| # | Afirmação | Veredito | Observação |
|---|---|---|---|
| 1 | Entrada = `CAP_RING` com `CAP_WR`/`CAP_RD` atômicos, sem trava | **Confirmado** (`usb_audio.rs`: `cap_push` grava e publica `CAP_WR` com `Release`; um escritor, um leitor) | capacidade 16384 quadros (~340 ms) |
| 1 | PCM = `static PCM: SpinLock<Pcm>` (r/w/fill; 9600 quadros = 200 ms) entre o núcleo 2 (`pcm_write`) e o 3 (`pcm_take`) | **Confirmado** | o `SpinLock` (`sync.rs`) também DESLIGA as interrupções do núcleo que a segura; o consumidor (3) toma a trava mais de uma vez por volta: `pcm_take`, `pcm_frames` do cursor do `fill_late` e `pcm_frames` da sonda `q_probe`; o rig (2) toma uma vez por bloco. Tempo de posse e de espera não estavam medidos |
| 2 | `GAP_SKIP` engole a 1ª volta depois de `set_latency` | **Confirmado**, com um detalhe: o laço da thread calcula `low` no topo, fixa (`kpin_audio`) e só então chama `audio_service`; a 1ª volta de `feed` depois da troca já roda no modo novo e o intervalo desde o último `feed` do modo normal (sono + migração) é justamente o que o `GAP_SKIP` descarta | por isso o gap de partida NÃO aparece nas estatísticas; o regime C tem um gap CONTADO (> 5 ms), portanto um 2º intervalo longo, depois da 1ª volta. O valor engolido agora é registrado (`gap_pulado_us`) |

### 12.3 Instrumentação acrescentada (só medida)

* `vivo_assimetria`: o H-INOUT dentro do núcleo 3 (acima) e o `GAP_SKIP`.
* `vivo_trava_pcm` (só no braço T, `trava=mede`): espera para obter a trava e tempo de posse da fila PCM, por lado (0 = rig no núcleo 2, 1 = `pcm_take` no 3, 2 = `pcm_frames` no 3), com n, máximo e P99 (limite superior de balde de potência de 2, resolução 1 tick do contador = ~18,5 ns a 54 MHz), nos 600 ms da partida e na rodada inteira. A própria medida soma 2 leituras do contador por chamada: por isso só no braço T, e a comparação C x T mostra se a medida mexe nos regimes. `audio_soak_ctl(27)`; sempre explícito no início da rodada.
* `vivo_marcos_kernel` ganha `hold_voltas`, `gap_pulado_us` e, no T, a trava.

Critério sobre a trava (decide a opção da §12.5): se a espera máxima e o P99 ficam muito abaixo do intervalo de uma volta da thread (125 us) e do bloco do rig (~0,75 ms) e não coincidem com B/C, a trava NÃO contribui; se a espera chega a centenas de us ou coincide com a partida tardia/gap, contribui.

### 12.4 Sinal entre núcleos: para quê, e se vale no regime

| Onde | Proposta | Avaliação (hipótese a validar pelos dados) |
|---|---|---|
| Partida | estados IN/DSP/OUT Ready e handshake INIT → PREPARE → READY → PRIME → RUN por **flags atômicas** (wait-free, `Release`/`Acquire`); o rig consulta as flags (sem esperar com timeout arbitrário: o limite só detecta falha) | custo nulo no regime (corre antes do laço); é o que o `partida=espera` já ensaia pelo marco 4 |
| Regime | sinal real (SEV/WFE ou IPI) entre a thread USB (roda a cada 125 us) e o laço do rig (~0,5 ms) | **não propor** sem dados: o sinal acrescenta latência de acordar e jitter; as duas partes já giram sem dormir; só se `vivo_evolucao`/`vivo_trava_pcm` mostrarem espera ou atraso de descoberta (o consumidor ver o dado tarde) é que se reavalia |

### 12.5 PROPOSTA (só proposta, nada implementado): duas opções

| | **Opção mínima**: handshake de partida por flags | **Opção completa**: handshake + fila PCM wait-free |
|---|---|---|
| O que muda | rig: máquina INIT → PREPARE → READY → PRIME → RUN, lendo OUT Ready/IN Ready (flags/marcos já existentes, `out_ready` só de leitura no kernel se preciso); PRIME = o mínimo de silêncio, sem folga extra | a mínima + trocar `SpinLock<Pcm>` por anel SPSC wait-free (contadores atômicos `Acquire`/`Release`, como o `CAP_RING`): produtor núcleo 2, consumidor núcleo 3 |
| Toca o kernel? | quase nada (no máximo leitura de flag) | sim: `pcm_write`, `pcm_take`, `pcm_frames`; o SPSC já existe sob `exp_ablacao` (`EXP_Q`, `EXP_SELFTEST`), então o código e o teste parcial já existem |
| Toca o caminho crítico? | não (só antes do laço) | sim: troca a primitiva do RT; remove a posse da trava e o desligamento de IRQ nela |
| Risco | baixo | médio (mudança no RT; exige revalidar perdas, underruns e latência) |
| Benefício esperado | determinismo da PARTIDA se H-INOUT/H-MODO/H-START forem sustentadas | tira um acoplamento por trava do regime; só vale se `vivo_trava_pcm` mostrar espera/posse relevante (§12.3) |
| Critério para escolher | os regimes B/C são explicados pela ordem/intervalos da partida | a trava contribui (espera relevante) |

**Recomendação (hipótese de trabalho, a confirmar com o resultado do bloqueio11): a opção MÍNIMA primeiro.** Razões: (i) os regimes A/B/C são fenômeno da PARTIDA (nível constante na rodada, definido nos primeiros ~100 ms), e a partida se resolve antes do laço, sem tocar o RT; (ii) a opção completa mexe no caminho crítico para tratar um acoplamento cuja contribuição ainda não foi medida; (iii) é a de menor alteração e menor risco, coerente com «sem sincronização complexa se uma máquina de estados simples bastar». A completa só é recomendada se `vivo_trava_pcm` mostrar espera/posse relevante coincidindo com B/C, ou se a mínima não zerar a imprevisibilidade.

Proibições mantidas: sem espera fixa (só eventos; 500 ms apenas detecta falha), sem aumento de buffer ou guarda, sem acúmulo preventivo, sem descarte silencioso, sem reinício repetido, sem bloqueio no RT, e o critério «determinismo no menor patamar».


## 13. Análise do bloqueio11 (#0294, `out\testes\20261215-165410\bloq_gh8`, 60 rodadas, N=20 por braço, 48 kHz, bloco 6, adiantamento tardio 1,000 ms, usb0 porta 2): DADOS primeiro, hipóteses depois

### 13.1 Dados (nível = anel + fila PCM a ~100 ms; marcos relativos ao 1º instante do laço, mesmo cntpct)

| Braço | N | Nível a ~100 ms | Regimes (A/B/C) | PARCIAL | Maior gap da thread de audio |
|---|---|---|---|---|---|
| C (controle) | 20 | 9,0 a 60,9 ms (mediana 16,2) | 17 / 2 / 1 | 1 | 14,7 ms na rodada C |
| E (`partida=espera`) | 20 | 1,124 a 1,125 ms em 20/20 (anel 1,125 + PCM 0) | 20 / 0 / 0 | 0 | 71 µs |
| T (controle + `trava=mede`) | 20 | 9,4 a 60,4 ms (mediana 16,8) | 14 / 3 / 3 | 3 | 18,2 ms na rodada C |

Classificação usada (dos marcos, não do nível): **C** = o 1º `fill_late` veio ANTES de a thread ver `low` (fl menos set_latency = 147 a 259 µs nas 4 rodadas C/T: C11, T1, T6, T20; nas outras 56 rodadas é >= 2,7 ms); **B** = a thread só rodou fixada >= 41 ms depois de `set_latency` (C12, T10, T12, T13, E15; C6 32 ms é A longa); **A** = o resto.

| Dado | Valor | Onde |
|---|---|---|
| Atraso `set_latency` -> thread viu `low` | 0,1 a 9,7 ms (A); 28 a 36 ms (B) | marcos 0 e 1 |
| Atraso `low` -> `kpin_audio` retornou | 0,2 a 9,7 ms, distribuição ~uniforme (A); **51,7 / 52,3 / 53,2 / 53,3 ms em 4 das 5 rodadas B** (C12, T10, T12, E15); T13 2,7 ms | marcos 1 e 2 |
| Atraso `kpin` -> 1º `fill_late` | 0,59 a 1,90 ms, cresce com `kpin - low` (0,6 ms com 0,8 ms de espera; 1,9 ms com 52 ms) | marcos 2 e 4 |
| 1ª campainha com pacotes novos (marco 5) menos 1º `fill_late` | 32 a 45 ms em 55/60; 0 nas B longas | marcos 4 e 5 |
| OUT submissão menos IN válida (H-INOUT) | +24 a +53 ms | `vivo_assimetria` |
| OUT conclusão menos IN válida | +5 a +228 µs nas 56 rodadas sem corrida (IN e OUT concluem na mesma volta); +16,0 e +17,4 ms em 2 das rodadas C (T6, T1: thread ainda não fixada) | idem |
| Rodadas C (4): 1º consumo da fila PCM com quadros (marco 6) | +50,8 a +53,3 ms (nas demais = fl) | marco 6 |
| Rodadas C (4): anel(t) nas janelas de 10 ms | 41,9 / 34,3 / 24,7 / 13,6 / 4,6 ms em 20/30/40/50/60 ms, depois 4,0 ms; PCM sobe 20,9 -> 56,9 ms | `vivo_evolucao` C11 |
| Rodadas C (4): intervalo engolido pelo GAP_SKIP | 10,03 a 10,13 ms (1 volta normal); o gap CONTADO de 14,7 / 16,6 / 18,2 ms é o 2º (racing -> 1ª fixada) | `vivo_assimetria`, `vivo_gap_audio` |
| Rodadas B: quadros lidos pelo rig até a thread voltar | 0 (o rig só lê o que a thread entrega); ao voltar, rajada de 1296 a 1926 quadros (27 a 40 ms) | `vivo_evolucao` |
| Rodadas A (N=36, C+T, fl > 1 ms e nível < 40 ms) | nível = 12,4 ms + 0,25 x fl(relativo ao laço); r = 0,85 | regressão |
| Trava PCM (T, 20 rodadas x 2 janelas x 3 lados, rodada inteira) | espera máx 0,44 a 1,80 µs (a maior é a leitura de ocupação, lado 2), p99 <= 0,15 µs; posse máx 0,19 a 0,59 µs, p99 <= 0,30 µs | `vivo_trava_pcm` |
| Medida da trava mudou o controle? | não (C: 9,0-60,9 ms; T: 9,4-60,4 ms; medianas 16,2 e 16,8) | |
| E: espera do rig | 7, 10, 17, 20 ms (19 rodadas) e 120 ms (E15, atraso de 82 ms da thread); passos de ~3 a 10 ms | `partida=espera` |
| E: instante do 1º `fill_late` relativo ao início do laço do rig | -0,9 a -9,7 ms (E15 -38,5 ms): o rig começa 0,9 a 9,7 ms DEPOIS do marco (sobra de granularidade de `ulib::sleep(1)`; E15: 38 ms) | marco 4 |
| E: gap max, perdas, G2, núcleo do laço | 43 a 71 µs; 0; 0; núcleo 2 em tudo | |

### 13.2 Hipóteses (nenhuma "confirmada"; cada uma com o que a sustenta, o que refutaria e o teste que decide)

**H-CORRIDA (regime C, ~50 ms): uma volta da thread NÃO fixada roda `fill_late` com `late()` já verdadeiro e `lead_max` ainda do modo normal (464 pacotes = 58 ms), e posiciona o cursor do `fill_late` 58 ms à frente de `done`.**
- Mecanismo no código: `service()` lê `lead_max = lead_packets()` no INÍCIO da volta; `feed()` lê `late()` depois. Se `set_latency` cai entre as duas leituras, `safe = done + 464`. O cursor (`cur_slot`) fica ~58 ms à frente; as voltas seguintes só o reposicionam se `slot < safe` (o cursor à frente não é corrigido). O áudio só é escrito quando `done` avança o bastante para o cursor entrar em `pushed` (`pushed - done` cai abaixo de LATE_DEPTH=32: (464-32) x 125 µs = 54,0 ms depois).
- Sustenta (dados): (1) as 4 rodadas C são exatamente as 4 com 1º `fill_late` 147 a 259 µs depois de `set_latency` e ANTES de a thread ver `low`; (2) marco 6 em +50,8 a +53,3 ms ≈ 54,0 ms - 0,3 ms; (3) anel(t) cai 1 ms por ms a partir de ~58 ms (41,9 / 34,3 / 24,7 / 13,6 ms nas janelas de 15/25/35/45 ms: esperado 43/33/23/13); (4) nível final 56,5 a 60,9 ms = 58 ms + ~(0 a 3) ms; (5) o gap contado de 14,7 a 18,2 ms é do 2º intervalo (o GAP_SKIP já engoliu o 1º), por isso `vivo_sem_gaps_5ms` falha SÓ nessas rodadas.
- Refutaria: uma rodada C com `fill_late` DEPOIS de `low`, ou marco 6 em ~(fl + 5 ms); ou anel(t) plano em vez de cair 1 ms/ms.
- Teste que decide (sem mudar o comportamento): registrar `lead_max` e o núcleo no 1º `fill_late` (hoje não são gravados) e comparar com `lead_packets()` na hora; em 4 de 4 rodadas C esperado lead_max = 464 e núcleo != 3.
- Taxa: 4/40 (10%; IC95% de Wilson ~4 a 23%) nos braços sem espera; 0/20 em E. P(0/20 | p = 10%) = 12%: **E 0/20 NÃO é evidência de que a espera elimina o regime C.**

**H-RAJADA (regime B): enquanto a thread de audio não roda fixada o rig não recebe entrada; a captura só guarda ~30 ms no anel do controlador (CAP_FILL = 240 pacotes); ao voltar, a thread entrega uma rajada (27 a 40 ms) que o rig processa de uma vez e deixa como atraso fixo (sem recuperação, e relativo a t0 o `vivo_atraso_por_s` não vê).**
- Sustenta: quadros lidos 0 até a thread voltar, depois 1296 a 1926; nível B 26 a 31 ms ≈ 240 x 125 µs = 30 ms; o dreno da entrada do rig acontece ANTES do laço (em C a rajada chega depois dele).
- Refutaria: nível B muito diferente de ~30 ms, ou rajada que não depende de `CAP_FILL`.
- Teste que decide: registrar no kernel quantos eventos de captura a 1ª volta fixada processa (`n` de on_cap) em B; esperado ~240.
- Origem do atraso da thread em B (hipótese separada, H-ATRASO-KPIN, ABERTA): `kpin_audio(true)` levou 51,7 a 53,3 ms em 4 de 5 rodadas B (valor quase constante); em A é ~uniforme entre 0 e 10 ms (compatível com esperar o próximo tick do núcleo 3). Nenhum dado desta rodada diz o que acontece nos 52 ms; falta marcar DENTRO de `kpin_audio` (quando entra na fila do núcleo 3 e quando o núcleo 3 a escolhe).

**H-INOUT (assimetria dentro do núcleo 3): REFUTADA como causa de B e C, com ressalva.** IN e OUT são servidos na MESMA volta (conclusão OUT - IN válida +5 a +228 µs nas rodadas sem corrida); o OUT só começa (1º `fill_late`) 0,59 a 1,90 ms depois da 1ª captura válida, tempo que cresce com o acúmulo de eventos de captura (1,9 ms com ~240) porque a volta processa os eventos ANTES de `feed()`. A "submissão OUT" a +24..+53 ms não mede o início do OUT: o áudio é escrito sobre pacotes que o modo normal já deixou no anel (464 pacotes), e só há campainha nova quando `done` os consome. Ressalva: a assimetria de 0,6 a 1,9 ms é determinística e não aparece no nível.

**H-QUEUE (fila PCM com trava): REFUTADA como contribuinte de B/C e do nível:** espera máx 1,80 µs, posse máx 0,59 µs (N = 160 mil escritas, 160 mil leituras, 40 milhões de leituras de ocupação por rodada); a medida não alterou o controle. A fila PCM sem espera (opção completa da §12.5) não tem hoje o que justificar.

**H-MODO / GAP_SKIP:** o GAP_SKIP engole uma volta; em A ela é sono + migração (10 a 20 ms), em C engole a volta NORMAL (10,0 ms) e deixa contar a migração real (14,7 a 18,2 ms): ele não esconde o gap de C, ele o expõe. Não alterar (é o que torna o `vivo_sem_gaps_5ms` um detector da corrida).

### 13.3 O que `partida=espera` resolve e o que não resolve

| Característica | Resolve? | Por quê (dado ou hipótese) |
|---|---|---|
| Nível A (9 a 20 ms) | SIM em 20/20: 1,125 ms | o rig só escreve depois de o `fill_late` existir: o excedente na fila PCM não se forma (dado: PCM 0 em 20/20) |
| Regime B (rajada de ~30 ms) | SIM em E15 (thread 82 ms atrasada): 1,125 ms | a espera vem ANTES do dreno da entrada; a rajada é descartada pelo dreno (H-RAJADA) |
| Regime C (corrida do `lead_max`) | NÃO garantido | o marco 4 também é produzido pela volta da corrida (147 a 259 µs depois de `set_latency`); o rig sairia da espera com a thread ainda não fixada e o cursor 58 ms à frente. 0/20 em E é compatível com sorte (12%) |
| Espera sem tempo fixo | sim, mas sem garantia de limite | evento (marco 4), não atraso; o limite de 500 ms só detecta falha; a espera real vai a 120 ms |
| Resolução da espera | grosseira | `ulib::sleep(1)` + leitura de texto: passos de 3 a 10 ms e sobra de até 38 ms (E15); atrasa o início do laço do rig mas não mexeu no nível |
| Garante estar no núcleo 3 e fixada | NÃO | o marco 4 não diz o núcleo nem se `kpin_audio` já retornou |

### 13.4 O que falta para um handshake por flag atômico (PROPOSTA; nada implementado)

Estados do kernel (um `AtomicU32` de estado + um de "época" que `set_latency` incrementa; só `store(Release)` / `load(Acquire)`, sem trava, só na inicialização):

| Etapa | Quem | Condição para avançar | Flag |
|---|---|---|---|
| INIT | rig | `rt(true)` concluído | - |
| PREPARE | rig -> kernel | `audio_latency(arg)`: o kernel só ANOTA o pedido (época+1, modo, guarda) em UMA palavra atômica; NÃO muda LEAD/LOW/LATE por si | PEDIDO(época) |
| APLICA | thread de audio | no TOPO da volta, lê o pedido UMA vez (snapshot: modo, guarda, época), aplica `lead_max`/`late`/`low` de uma vez; se o modo muda: `kpin_audio`, reinicia o cursor (`cur_slot` = `safe`, `active` = falso) e zera `GAP_SKIP`/contadores; só então publica | APLICADO(época) com núcleo = 3 |
| READY | thread de audio | 1ª volta COMPLETA fixada no núcleo 3 na época certa (events + `feed` + `fill_late`) | PRONTO(época) |
| PRIME | rig | `load(Acquire)` de PRONTO(época atual) e núcleo = 3; só então folga de silêncio, dreno da entrada, laço | - |
| RUN | rig | laço; nada de espera | - |

- A corrida C some por construção: o `set_latency` deixa de mudar o estado "no meio" de uma volta; há um instante único em que a thread troca (snapshot). Hoje são três stores (LEAD, LOW, LATE) lidos em pontos diferentes da volta (`lead_max` no início de `service`, `late()` em `feed`, `low` no topo da thread).
- A espera do rig vira `spin` sobre um atômico no núcleo 2 (só na inicialização; o núcleo 2 é do rig; não afeta o caminho crítico): resolução de µs em vez dos 3 a 10 ms do `sleep(1)`. Sem WFE/SEV nem IPI: nenhum dado mostra atraso de descoberta que o spin não resolva (o atraso de 0 a 52 ms vem da thread de audio, não da detecção pelo rig).
- Limite do guarda-corpo: 500 ms só DETECTA falha (a rodada falha e é registrada; não mascara, não repete).
- Proibições mantidas: sem espera fixa, sem aumento de buffer/guarda, sem acúmulo preventivo, sem descarte silencioso (o dreno da entrada já existia), sem reinício sucessivo.
- O que NÃO resolve: o atraso de 0 a 10 ms (tick) e de ~52 ms (B) até a thread rodar fixada. Com o handshake ele deixa de virar nível (o rig espera), mas continua sendo tempo de partida. Para reduzi-lo, outra proposta depois de H-ATRASO-KPIN.

### 13.5 O nível de 1,125 ms é o mínimo estável?

Dado: 1,124 a 1,125 ms em 20/20 a ~100 ms; durante a rodada de 20 s o anel médio fica em ~1,17 ms (mínimo 1,000); o MÁXIMO da rodada inteira é 5,000 ms em 19 de 20 rodadas E (1,250 ms só em E15, a de partida mais antiga) e o instante não foi registrado; PCM 0 a 125 µs. Nas outras 19, o anel médio a 10 ms é 2,8 a 3,0 ms e só cai a 1,125 ms em ~40 a 50 ms (em E15 já está em 1,124 ms aos 10 ms). A guarda configurada é 1,000 ms (`vivo_config`: adiantamento 1.000 ms tardio, 8 pacotes) e o anel mede `cur.slot - done` + fração do pacote: **1,125 ms = guarda 1,000 ms + 1 pacote de 125 µs, ou seja, é a guarda configurada, não um mínimo físico medido.** Não houve variação da guarda nesta campanha; portanto "mínimo estável" NÃO está medido. Hipótese H-GUARDA: o nível estável = guarda + 1 pacote para qualquer guarda; sustenta: 1,125 = 8 x 125 + 125; refutaria: nível != guarda + 125 µs com guarda 0,5 ms ou 0. Teste que decide: braço E repetido com a guarda variando (1000, 500, 250, 0 µs; "tardio guarda 0" já existe em `set_latency` com `LATE_FLAG` e lead 0), contando perdas, `late_done` e `LATE_JUMPS` por guarda; só é "mínimo estável" o menor valor com 0 perdas e 0 `late_done` em rodadas longas (4 x 1000 s), não em 20 s.

### 13.6 Critérios para o próximo experimento (se autorizado; hoje só proposta)

| Pergunta | Instrumento mínimo (já existe + o que falta) | Decide |
|---|---|---|
| H-CORRIDA | marcar `lead_max` e núcleo no 1º `fill_late` (+2 campos); NÃO muda comportamento | 4/4 rodadas C com `lead_max` = 464 e núcleo != 3 |
| H-RAJADA | contar eventos de captura da 1ª volta fixada | ~240 em B |
| H-ATRASO-KPIN | marcas dentro de `kpin_audio` (enfileirou, núcleo 3 escolheu) | onde ficam os ~52 ms |
| Handshake | implementar §13.4 (kernel + rig) e repetir 3 braços x 40 rodadas: controle / E / handshake | C: 0 de 40 com margem (P(0/40 | 10%) = 1,5%); nível 1,125 ms em 40/40; sem aumentar gap |
| H-GUARDA | E (ou handshake) com guarda 1000/500/250/0 | nível = guarda + 125 µs; perdas por guarda |

**H-TRANSIENTE (E, anel de ~3 ms que cai a 1,125 ms em ~40 a 50 ms): o anel (`cur.slot - done`) fica inflado porque `done` está atrasado enquanto os pacotes pré-empurrados pelo modo normal (IOC a cada 2 a 32 pacotes) são consumidos; acaba quando a conclusão passa a vir de pacotes tardios (IOC a cada 1).**
- Sustenta: o fim do transitório (40 a 50 ms) coincide com a 1ª campainha com pacotes novos (marco 5 = 1º `fill_late` + 32 a 45 ms); em E15 (1º `fill_late` 38 ms antes do laço) o transitório já passou aos 10 ms; `done` atrasado até 32 pacotes (4 ms) bate com os ~1,7 a 1,9 ms de excesso (2,8 a 3,0 menos 1,125) mais a granularidade da janela.
- Refutaria: transitório que não acompanha o marco 5, ou anel inflado em E15.
- Consequência: nos primeiros ~40 ms o `anel` SUPERESTIMA o adiantamento real (o nível real pode já ser 1,125 ms); só o `vivo_partida` de ~100 ms é confiável. Sem efeito no critério de nível.


## 14. PLANO do bloqueio12: validação FÍSICA do adiantamento e da partida sincronizada (diretriz do usuário via gestora; SÓ PLANO: nada implementado, nada montado)

Nenhuma hipótese abaixo está confirmada. Dado = medido (arquivo/linha); hipótese = H com critério numérico escrito ANTES de rodar.

### 14.1 A contradição, com o que já está escrito no repositório (dados, não interpretação)

| Fonte | Configuração | O que mediu | Resultado |
|---|---|---|---|
| `docs/AUDIO.md` §6 (varredura do lead, `audio lat`, cabo Main 1 -> entrada 1, 20 cliques por rodada) | 48 kHz, UAC2 high-speed, pacote de 125 µs, IOC a cada 2, modo NORMAL com lead 2,3 a 6,0 ms | escrita -> 1º retorno (físico) | total - lead = 1,44 a 1,65 ms; reta de inclinação ~1 (cada ms de lead soma 1 ms); extrapolado a lead 0: ~1,5 ms (1,4 a 1,65) |
| `docs/LATENCIA_32_AMOSTRAS.md` | 48 e 192 kHz, S1 N=1 mf guarda 0 (#0201) e S2 (#0200), cadeia | 1º -> 2º retorno (round trip pela cadeia, `lat2`) | p50 1875..1999 µs (48 kHz) e 1375..1500 µs (192 kHz); piso 1500 a 1750 µs |
| #0294 (`out\testes\20261215-165410\bloq_gh8`) | 48 kHz, bloco 6, modo TARDIO, guarda 1,000 ms, `vivo` sem malha | anel + fila PCM a ~100 ms (SEM round trip físico) | C 9,0 a 60,9 ms; E 1,124 a 1,125 ms |

Leitura (hipótese, não conclusão): o benchmark de ~1,3 a 2,0 ms é "hardware + o que a fila já tinha à frente"; o próprio `AUDIO.md` mostra que o round trip físico CRESCE 1 ms por ms de lead. Se o #0294 deixou 9 a 61 ms de áudio válido à frente, a mesma conta dá um round trip físico de ~10 a ~63 ms, e a contradição não existe; se o round trip físico for ~1,3 ms COM 61 ms na fila, então o número 61 ms é artefato (H2). **Não havia round trip físico no #0293 nem no #0294**, então o que falta é medir os dois NA MESMA rodada. As configurações diferem (modo normal x tardio, guarda 0 x 1,000 ms, S1/S2 x parâmetros do pacote `bloqueio`, bloco 32/64 x 6, versão do driver e do rig), por isso a comparação é por inclinação e intercepto, não por igualdade de números.

### 14.2 O que já existe e responde a cada pedido (reutilizar) x o que falta (só o indispensável)

| Pedido | Já existe | Falta |
|---|---|---|
| LOOPBACK físico + pré-verificação | `rig soak <pasta> so=preverif` (1 clique a cada 100 ms por 3,5 s, ~6 s; usado no `eprod`; imprime `soak_preverif`: "N cliques voltaram, M perdidos"). Cabo analógico Main 1 -> entrada 1 da própria Quantum (sem porta USB do Pi), ganho da entrada no mínimo, 48 V e Inst desligados (`docs/AUDIO.md` §6.3). Quantum em usb0 porta 2 (posição 3), posição 1 vazia | o texto "33/33" NÃO existe no repositório; 3,5 s a 100 ms dá 33 a 35 cliques. Critério explícito proposto: N >= 33 e 0 perdidos, antes E depois da série; sem isso o teste não roda |
| RTL físico P50/P99/max na mesma rodada | `rig vivo ... malha` (já usa o loopback; o rig escreve o clique na PRÓPRIA fila de saída; `malha_tabela`: direto_p50, cadeia p50/p99/p999/max; `malha_direto`/`malha_cadeia` com a série) | só falta P99/max do DIRETO na tabela (mudança só no rig) |
| CAP_RING, PCM, anel, adiantamento | sonda do kernel (op 15): `entrada_k` min/média/máx (quadros), anel e PCM (µs), `vivo_evolucao`, `vivo_fila_abs` | converter quadros em µs na tabela (rig) |
| Descritores submetidos x áudio válido | `anel` = áudio JÁ ESCRITO a frente de `done`; descritores = `pushed - done` (atômico `LEAD`, não exportado na sonda) | exportar `descr` (min/média/máx) na sonda (1 campo) |
| Idade das amostras na entrada do DSP | `ek` + `er` (quadros na CAP_RING e na fila do rig) | nenhuma: em fila FIFO contínua a idade da amostra mais antiga = ocupação / taxa; para o clique a idade é exata (`tc` -> `open_us` do log do rig) |
| Idade na entrega ao USB | PCM em µs (idem), `ts` do clique | carimbo do instante em que o 1º quadro do clique SAI da fila PCM (hoje `ts` só existe se a PCM zerar, o que nunca acontece com excedente constante) |
| Passageiro com sequência | `RECS` por clique (seq, `tw`, `ts`, `tc`, `td`) + `click_log` do rig + `decompor` | o carimbo acima (marcador por índice cumulativo de quadros: 2 atômicos e 1 comparação em `pcm_take` só enquanto há marcador) |
| Descartes | `perdas`, G2, `sil` inventado, `tocados` | contador do DRENO da entrada (quadros descartados antes do laço; hoje não é gravado) |
| Janela do detector > 61 ms | 1º retorno espera até 500 ms; 2º retorno (cadeia) espera 80 ms depois do 1º (`audio_soak.rs`, `f*80/1000`) | 80 ms deixa ~15 ms de folga sobre 61 ms + 1,5 ms + cadeia: insuficiente para "retorno tardio não vira perda". Proposta: 2º retorno até 150 ms e CLASSE separada `tardio` (> 61 ms) x `perdido` (nenhum retorno). Intervalo entre cliques 200 ms (> 61 + 62 = 123 ms) |

Instrumentação nova indispensável (4 itens, todos só medida, sem lock, sem espera, sem mudar o comportamento): (1) carimbo "1º quadro do clique saiu da PCM"; (2) `descr` na sonda; (3) contador de quadros descartados pelo dreno + ek imediatamente antes do dreno; (4) janela do 2º retorno 80 -> 150 ms com classe `tardio`. Mais, no rig: tabela por rodada e P99/max do direto.

### 14.3 Matriz

| Item | Valor |
|---|---|
| Braços | C = partida convencional (`recupera=1`, como no #0294); E = `partida=espera` (idem). Os dois com `malha` (clique físico) |
| Rodadas | 20 por braço x 20 s, ordem ALTERNADA C,E,C,E,... (não a rotação de 3 do #0294) |
| Hardware | Quantum ES 2, usb0 porta 2 (posição 3), 48 kHz, bloco 6, cadeia vazia (`pk/v0`), G1 (núcleo 3 só da thread de áudio, núcleo 2 só do rig) + G2 (`recupera=1`), mesmos parâmetros de transporte do #0294 (guarda 1,000 ms tardio, `ctrl=thread`) |
| Pré-condição | `rig soak so=preverif` com N >= 33 e 0 perdidos ANTES; se falhar o plano para (como o `eprod`), sem rodadas; repete DEPOIS e registra |
| Cliques | 1 a cada 200 ms (~100 por rodada; o 1º cai no 1º instante do laço: dá a latência da 1ª amostra); marcação do instante de cada clique relativo ao início do laço |
| Duração esperada | 40 rodadas x ~35 s (20 s + partida/gravação, como no #0294) ~ 24 min + 2 x 6 s de pré-verificação; limite generoso 4x (`limite=` ~ 5700 s) |
| Plano de teste | grupo `gh9` no `gen-bloqueio.py`, plano `bloqueio12` (< 1024 B), sessão `bloq_gh9`; `check-bloqueio.py` e `qemu-bloqueio-test.ps1` estendidos |
| Saída por rodada | uma linha: rodada, braço, espera inicial (ms), CAP_RING (quadros e µs; min/média/máx), PCM (µs), anel (µs), descritores (µs), adiantamento a ~100 ms e no fim (µs), RTL direto P50/P99/max, RTL cadeia P50/P99/max, cliques (n, perdidos, tardios), perdas, descartes (dreno, G2, silêncio inventado), tempo de inicialização, RTL do 1º clique |
| Análise no PC | `scripts/analisa-bloqueio12.py`: CSV de 40 linhas + gráfico adiantamento (X) x RTL direto P50 (Y) por braço, com reta ajustada e o intercepto |
| Cuidado do cabo | o usuário precisa deixar o cabo Main 1 -> entrada 1 LIGADO antes da gravação do cartão; o gate da malha mantém a saída da cadeia muda (sem realimentação) |

### 14.4 A espera inicial do E (perguntas do usuário) com o que o código diz e o que a rodada vai provar

| Pergunta | Hoje (leitura de código; hipótese) | Como a rodada decide |
|---|---|---|
| O USB IN continua capturando? | Sim: a captura é do controlador (240 TRBs pré-enfileirados) e a thread de áudio (modo normal, uma volta a cada ~10 ms, depois fixada) trata os eventos | `ek` (CAP_RING) crescendo durante a espera |
| A CAP_RING recebe? | Sim, até 16384 quadros (341 ms); a espera máxima vista foi 120 ms (5760 quadros), sem estouro | `ek` máx no fim da espera; `perdas de entrada` = 0 |
| O núcleo 2 lê? Processa mas segura a entrega? | Não: o rig está no laço de espera (`sleep(1)` + leitura do texto do kernel), antes da folga de silêncio e do dreno; não lê nem processa; a PCM fica em 0 | `lidos`/`esc` = 0 e PCM = 0 durante a espera; marca do 1º `pump` |
| Amostras antigas acumuladas? Descarte? | Ficam na CAP_RING e o DRENO da entrada as DESCARTA antes do laço (comportamento existente, não novo). É descarte de amostras VELHAS antes de qualquer saída, mas é descarte: precisa aparecer | contador novo do dreno (quadros e µs) por rodada |
| Reinício de contadores? | `set_latency` zera marcos e `GAP_PULADO`; o rig zera seus contadores no início do laço | `lidos`, `esc`, `toc`, `sil` relativos ao início (já no `vivo_evolucao`) |
| O USB OUT manda silêncio? | Sim: pacotes de silêncio do modo normal (anel de 464 pacotes) e depois os de silêncio do modo tardio | `sil` (kernel) e `tocados` = 0 antes da 1ª escrita real |
| Idade da 1ª amostra válida entregue | depois do dreno a CAP_RING está vazia: idade ~ 1 pacote (125 µs) | RTL do 1º clique e `ek` logo depois do dreno |
| Inicialização x 1ª amostra x regime | três números distintos por rodada | T_init (`set_latency` -> 1º instante do laço), RTL do 1º clique, RTL P50 depois de 500 ms |

### 14.5 Hipóteses e critérios (escritos antes de rodar; N = 40 rodadas, ~60 a 100 cliques por rodada; R = RTL direto P50 da rodada; A = anel + PCM a ~100 ms; Pres = residência do clique na PCM, clique a clique)

| H | Afirma | SUSTENTA se | REFUTA se |
|---|---|---|---|
| H1 acúmulo real | o RTL físico cresce com o adiantamento | regressão R = a + b x A sobre as 40 rodadas com b em [0,8; 1,2] (IC95% dentro de [0,7; 1,3]) e R - Pres com IQR <= 0,5 ms (o resto do caminho é constante); a em [0,8; 2,2] ms (compatível com 1,4 a 1,65 ms do `AUDIO.md`) | IC95% de b abaixo de 0,5 |
| H2 artefato da métrica | A mede outra coisa (reserva/capacidade): A de 9 a 61 ms e R ~ 1,3 ms | b < 0,3 e R <= 2,5 ms em >= 10 rodadas C com A >= 9 ms | b >= 0,8 |
| H3 espera deslocada | no E a PCM cai a ~0 mas a espera aparece na entrada | no E, idade na entrada ((ek + er) / taxa) média >= 1 ms ACIMA da média dos C, ou R_E nao cai pelo menos 0,5 x (mediana A_C - A_E) | no E, ek + er <= 0,5 ms e R_E cai >= 0,9 x (mediana A_C - A_E) |
| H4 preenchimento inicial | parte do A é silêncio/reserva, não áudio válido | (prime + silêncio inventado + descritores de silêncio) > 20% de A em rodadas C com A >= 9 ms, ou R acompanha A - reserva melhor que A | essa fração < 5% e R acompanha A |
| H5 redução real | o E reduz a latência física sem deslocar a espera nem descartar áudio válido | R_E <= mediana R_C - 0,9 x (mediana A_C - A_E) +- 1 ms, E ek + er <= C, 0 perdas, 0 G2, e o descarte do dreno só de amostras anteriores ao 1º `fill_late` | R_E >= mediana R_C - 0,5 x (mediana A_C - A_E) |

Respostas do ENCERRAMENTO (a escrever só com o resultado): (1) "os 60,9 ms são latência real": sim se, em rodada C com A >= 50 ms, R >= A - 1 ms (R - Pres constante); valor interno mal interpretado se R ~ 1,3 ms. (2) "a partida sincronizada reduz a latência física ou só muda onde o áudio espera": reduz se H5; só desloca se H3; a rodada informa ainda o CUSTO no tempo de inicialização (T_init do E: 7 a 120 ms a mais no #0294).

Critérios gerais de aceitação: 0 perdas e 0 G2 nas rodadas válidas; nenhum retorno tardio (> 61 ms) contado como perdido; sem descarte nenhum para fabricar latência menor (o dreno entra na tabela); resultados registrados como dados, hipóteses com a regra de sustenta/refuta acima.

### 14.6 Escopo e manifesto previsto (NADA disso foi feito)

Arquivos: `src/drivers/audio_soak.rs` (carimbo de saída da PCM, janela 150 ms, classe tardio), `src/drivers/usb_audio.rs` (marcador em `pcm_take`, `descr` na sonda), `src/drivers/xhci.rs` (exportar `descr`), `user/src/bin/rig.rs` (contador do dreno, tabela por rodada, P99/max do direto), `scripts/gen-bloqueio.py`, `scripts/check-bloqueio.py`, `scripts/qemu-bloqueio-test.ps1`, `scripts/analisa-bloqueio12.py`, `sdcard/planos/bloqueio12.txt`, `sdcard/files/testes/bloq_gh9/`, `sdcard/files/testes/bloqueio/r.sh`. Fora de escopo (mantido): handshake definitivo, spinlock, driver além da instrumentação, buffer/guarda, DSP, investigação paralela, descarte para reduzir latência.
Dry-run: (a) `check-bloqueio.py` (tamanho do plano < 1024 B, duração); (b) `qemu-bloqueio-test.ps1` (só encanamento: sem loopback físico no QEMU a malha pode não devolver cliques); (c) `sd-stage.ps1` só com a liberação da gestora; o teste NÃO roda se a pré-verificação do loopback não der N >= 33 e 0 perdidos.


## 15. SINCRONIA de consumo entre os nucleos 3 e 2 (diretriz do usuário via gestora): o que existe, o que foi implementado (versão mínima), o desenho do fluxo e como entra no bloqueio12

Branch `claude/sincronia-3-2` (a partir de `claude/g1-isolamento`). Nenhuma hipótese confirmada; o que está medido é só o QEMU (encanamento).

### 15.1 O que existe hoje em cada sentido (leitura do código antes desta branch)

| Sentido | Mecanismo | Sinalização / handshake? |
|---|---|---|
| 3 -> 2 (thread USB -> rig): captura | `CAP_RING` por atômicos (`CAP_WR` Release do produtor, `CAP_RD` do consumidor), sem trava | Nenhuma. O rig não é avisado: ele GIRA ~0,5 ms por volta lendo a ocupação por syscall (polling). Não existe estado "a captura está pronta/válida" |
| 2 -> 3 (rig -> thread USB): saída | `PCM`: `SpinLock<Pcm>` (também desliga IRQ); a thread USB leva quadros a cada volta (`pcm_take` em `queue_out`/`fill_late`) | Nenhuma. A thread USB consome o que existir na PCM no instante em que roda; não sabe se o rig já começou nem se terminou a folga/dreno |
| Partida (`set_latency`) | três `store` (LEAD, LOW, LATE) lidos em pontos diferentes da volta da thread (`lead_max` no início de `service`, `late()` em `feed`, `low` no topo da thread) | Nenhuma: a corrida do regime C (§13.2) vem daqui |
| `partida=espera` (#0294) | o rig lê o texto do kernel em laço com `sleep(1)` até o marco 4 (1º `fill_late`), no máximo 500 ms | É só ESPERA por um marco de MEDIDA (que também é produzido pela volta da corrida); não há estado, não há aplicação atômica, passos de 3 a 10 ms |

### 15.2 Implementado nesta branch (versão mínima: sincronia de PARTIDA nos dois sentidos, por flags atômicos, sem espera fixa, sem buffer/guarda maior, sem descarte novo, sem mexer no escalonador)

Estados por época (cada `set_latency` abre uma época): **INIT** (rig: `rt(true)`) -> **PREPARE** (`set_latency` só ANOTA o pedido, época+modo+guarda numa palavra atômica) -> **APLICADO** (a PRÓPRIA thread de áudio aplica LEAD/LOW/LATE de uma vez no topo da volta, entre duas voltas, e zera o cursor do `fill_late`) -> **PRONTO_OUT** (1ª volta COMPLETA fixada no núcleo 3 na época aplicada) -> **PRONTO_IN** (1ª captura válida já na CAP_RING depois do PRONTO_OUT) -> **PRIME** (o rig escreveu a folga de silêncio e fez o dreno) -> **RUN** (laço). Só `store(Release)`/`load(Acquire)`; o rig espera o estado por espera ativa no núcleo 2 (só na inicialização, nenhum tempo fixo; o limite de 500 ms só DETECTA falha e a rodada falha, não mascara nem repete).

| Braço | `sync=` | 3 -> 2 (captura -> rig) | 2 -> 3 (rig -> USB) |
|---|---|---|---|
| C | (nenhum) | o rig começa sem esperar nada | `set_latency` aplica direto (corrida possível) |
| E | `partida=espera` | — | espera o marco 4 (medida), como no #0294 |
| H1 | 1 | o rig só começa em PRONTO_IN | `set_latency` aplica direto (corrida possível) |
| H2 | 2 | o rig começa em PRONTO_OUT | pedido aplicado pela thread; a thread USB só consome a PCM depois do PRIME |
| H | 3 | o rig só começa em PRONTO_IN | os dois acima |

Arquivos: `src/drivers/usb_audio.rs` (estado, `sync_aplica`, `sync_pronto_out`, `sync_pronto_in`, `sync_prime`, `sync_pcm_fechada`, ping), `src/drivers/usb.rs` (aplica no topo da volta; publica PRONTO_OUT; responde ao ping), `src/drivers/xhci.rs` (reset do cursor; PRONTO_IN em `on_cap`; portão da PCM em `fill_late`), `src/syscall.rs` (ops 28 a 32), `src/rigk.rs` (QEMU), `user/src/lib.rs` (`audio_soak_val`), `user/src/bin/rig.rs` (`sync=`, espera do estado, PRIME, `vivo_sincronia`, `rig ping`, `minimo=` na pré-verificação), scripts de teste. O que NÃO muda: escalonador, spinlock da PCM, buffers, guarda, DSP, afinidade dos núcleos, tick.

### 15.3 Desenho do fluxo por lote/evento (princípio do usuário) e os 3 pontos de disparo

```
  núcleo 3 (thread USB)                    núcleo 2 (rig)                          xHCI / DAC
  -------------------------------          --------------------------------        -------------------
  evento IN (controlador) ---------------> [ESPERA dados novos na CAP_RING]
  on_cap: empilha o lote na CAP_RING
  (1) DISPARO 3->2: CAP_WR (Release) + SEV  --->  acorda, lê o lote, processa
                                           (2) DISPARO 2->3: PCM.write do lote + flag/SEV
  [LIVRE: espera o próximo evento]  <------------------------------------------
  fill_late: leva o lote da PCM e o escreve no slot
  (3) DISPARO da saída: o slot está pronto (modo tardio: sem campainha nova;      controlador lê o slot
      só há campainha quando entra pacote novo)  ------------------------------->  na sua agenda
```
- (1) 3 -> 2: hoje não existe (o rig gira). Variantes a comparar: espera ativa por flag; flag + SEV/WFE; IPI (não medido: exigiria SGI do GIC e tratador).
- (2) 2 -> 3: hoje a thread USB já gira e vê a PCM na volta seguinte (custo = a volta). Variantes: igual às acima.
- (3) saída: em modo tardio o disparo à saída é a escrita no slot (o controlador busca na agenda dele); a campainha só existe para pacote novo.
- O núcleo 3 NÃO pode dormir esperando "o próximo lote": o evento do controlador chega por DMA/IRQ, não por SEV; ele continua em espera ativa sobre o anel de eventos (como hoje). Quem ganha com o disparo é o núcleo 2 (deixa de martelar a syscall de leitura) e a passagem 2 -> 3.
- **Não implementado nesta branch:** o regime por lote/evento (pontos 1 e 2 em regime). Só a sincronia de PARTIDA e a MEDIDA do custo/jitter do aviso (abaixo). A decisão de pôr o disparo no regime é por dado.

### 15.4 Custo e jitter de acordar (`rig ping`; passo final do bloqueio12)

Mede, com a thread USB fixada no núcleo 3 e o rig em rt no núcleo 2, o ida e volta 2 -> 3 -> 2 em ns (2000 pings por modo, os 16 primeiros descartados; min, p50, p99, p999, max, média): **volta_real** (a resposta sai na próxima volta de `audio_service`: o polling de hoje), **flag_espera_ativa** (a thread se dedica e gira lendo o flag), **flag_sev_wfe** (a thread dorme em WFE; o núcleo 2 dá SEV). WFE só nos primeiros ~100 us de cada espera (depois gira) para nenhum lado dormir sem fim. Critério de decisão (escrito antes): o disparo por flag vale para o regime só se o p99 e o max da espera ativa ou do WFE forem MENORES que os da volta real e o max < 1 volta de bloco (125 us); WFE só se p99(WFE) < p99(espera ativa) + 0,5 us e max(WFE) < 125 us; senão fica a espera ativa. Os números do QEMU não valem.

### 15.5 Como entra no bloqueio12 (validação física, um pacote só)

Plano `bloqueio12` (grupo `bloq_gh9`): **C, E, H, H1, H2** com o loopback físico (`malha` + `saida_db=20`, que compensa o volume -20 dB do v0; clique do kernel a cada 200 ms), Quantum ES 2, 48 kHz, bloco 6, cadeia vazia (v0), G1 + G2 (`recupera=1`), guarda 1,000 ms, 20 rodadas de 20 s por braço (100 rodadas, ordem alternada: rotação por 5 e inversão nas rodadas pares), pré-verificação do loopback ANTES e DEPOIS (`rig soak so=preverif minimo=33`: >= 33 cliques e 0 perdidos; sem isso o plano PARA e diz o porquê), `rig ping` no fim. Duração esperada **59 min (3560 s)**, limite 14240 s, plano de 711 B. Por rodada saem: `vivo_sincronia` (estado e instantes), `malha_tabela`/`malha_direto`/`malha_cadeia` (RTL físico P50/P99/max), `vivo_fila_abs`/`vivo_evolucao` (CAP_RING, PCM, anel), `vivo_marcos_kernel`, perdas e G2. Hipóteses e critérios do §14.5 valem (H1..H5 daquele texto: acúmulo real, artefato, espera deslocada, preenchimento inicial, redução real) e ganham a pergunta nova: **a sincronia de partida (H) torna o nível determinístico no menor patamar sem a corrida do C e sem o custo do E?** Critério: H com 0 de 20 rodadas no regime C e nível em 1,125 ms (+-1 pacote) em 20/20; H1 e H2 isolam qual fase pesa (H2 deve remover a corrida; H1, a rajada da captura).

Pendente do §14.2 (instrumentação só de medida que o plano pedia): carimbo "1º quadro do clique saiu da PCM", `descr` na sonda, contador do dreno e janela de 150 ms com classe `tardio`. Não implementados nesta etapa (a gestora priorizou a sincronia); sem eles a tabela por rodada usa o que já existe (RTL direto e pela cadeia, ocupações, `vivo_sincronia`); a residência do clique na PCM (Pres) e o descarte do dreno ficam para a próxima etapa.

### 15.6 Prova no QEMU (só encanamento; aparelho falso)

`sync=3`, `sync=1` e `sync=2`: o estado chegou nos três (espera de 7 a 29 ms no QEMU), PRONTO_OUT no núcleo 3, PRONTO_IN, PRIME no núcleo 2 (H e H2), a thread só consome a PCM depois do PRIME (portão), rodada terminou sem travar. `check-bloqueio.py` ok (plano de 711 B, 59 min).

### 15.7 Revisão (gestora, análise endossada pelo usuário): WFE+SEV como 1ª implementação experimental do braço H; polling mantido como controle

**O que foi implementado (branch `claude/sincronia-3-2`):** disparo 3→2 **no regime** (não só na partida), em dois mecanismos, ligados por `sync=N` (bit 2 = WFE+SEV; bit 3 = LDAXR+WFE sem SEV; os bits 0-1 seguem sendo a sincronia de partida):
- **HW (WFE+SEV):** a thread USB (núcleo 3) carimba o início da publicação do lote, publica (`CAP_WR` Release), executa `dsb ish; sev`; o rig (núcleo 2), quando a leitura da captura volta vazia, chama a syscall `espera` (op 33) que dorme em `wfe`.
- **HL (LDAXR+WFE, sem SEV):** o kernel arma o monitor exclusivo em `CAP_WR` (`ldaxr`) antes de conferir; a escrita da thread em `CAP_WR` limpa o monitor e gera o evento. Diferença esperada: acorda já no 1º quadro do lote (o `CAP_WR` é publicado por quadro; o SEV do HW só sai depois dos 6), então pode ler lote parcial.
- **H (controle):** sincronia de partida com o rig girando (polling), como hoje. **C** e **E** como antes.

**Pontos da análise e como foram atendidos**

| Ponto | Tratamento |
|---|---|
| (1) publicar antes de sinalizar | `CAP_WR.store(Release)` por quadro; `dsb ish` imediatamente antes do `sev` (`esp_pub_fim`) |
| (2) SEV não é direcionado; evento nunca substitui contador | a espera confere SEMPRE `CAP_WR != CAP_RD` em cada acordar; evento perdido ou espúrio só custa uma volta; `wfes` e `por_prazo` são contados |
| (3) ninguém dorme indefinidamente | o núcleo 3 **não usa WFE** (continua em espera ativa sobre o anel de eventos do xHCI: o evento do controlador vem por DMA, não por SEV). O núcleo 2 tem 2 redes de segurança: prazo de 50 µs em ticks do contador (conferido a cada acordar) e **evento periódico do timer genérico** (`CNTKCTL_EL1.EVNTEN`, EVNTI=7, 1 evento a cada ~4,7 µs a 54 MHz) ligado só durante a rodada, no núcleo do rig, e desligado no fim; um WFE nunca passa de ~5 µs sem acordar nem por SEV perdido. Nenhuma espera fixa arbitrária (o prazo só limita a espera por dado) |
| (4) custo | medido por rodada (`vivo_espera`): chamadas, acordadas com dado, saídas por prazo, WFEs executados e **latência de despertar** (do início da publicação do lote até o rig ver `CAP_WR` mudado) em 8 faixas (<1, <2, <5, <10, <20, <50, <100, ≥100 µs) + média e máximo; mais `rig ping` (agora 4 modos, n = 2000 por modo): volta_real, flag_espera_ativa, flag_sev_wfe, **flag_ldaxr_wfe**. Orçamento escrito antes (hipótese, não medida): 8.000 lotes/s a 48 kHz bloco 6 = 16.000 sinalizações/s (3→2 e 2→3); 1 µs por lote nas duas transições = 16.000 µs/s = 1,6% de um núcleo (0,8% por transição); só valem os números do Pi |

**WFE é interceptado?** Lido no código (não medido): (a) EL2: `boot.s` põe `HCR_EL2 = RW` só (TWE = 0) e desce para o EL1; não há hypervisor, então nenhum WFE do EL1 é interceptado no EL2; (b) EL1: `SCTLR_EL1 = 0x30D00800` (nTWE, bit 18 = 0) e `mmu.rs` só liga M/C/I: **um WFE em EL0 é interceptado para o EL1** (`exception.rs` reconhece a classe 0x01 “WFI/WFE interceptado”). Por isso a espera é uma **syscall** (WFE em EL1). O kernel já usa `wfe` em EL1 (`arch/mod.rs`, ocioso). Não limitar nem mexer em `nTWE`/escalonador. (c) No QEMU (TCG) o WFE existe e o SEV acorda, mas o tempo não vale nada. **Hipótese a testar no Pi:** a memória do anel é Normal Inner-Shareable cacheável, condição para o monitor exclusivo global do LDAXR funcionar entre núcleos; se o HL tiver `por_prazo` alto e `com_dado` baixo com despertar na casa de 5 µs (só o timer acordando), o monitor não está gerando o evento.

**Critérios escritos antes (cada um vale como hipótese, com N e configuração: Quantum ES 2, 48 kHz, bloco 6, cadeia vazia, G1+G2, 20 rodadas de 20 s por braço):**

| Hipótese | Sustenta | Refuta | Teste que decide |
|---|---|---|---|
| H-WFE-DESPERTAR: acordar o rig por WFE+SEV é mais rápido e menos variável que girar | despertar p99 e máximo (`vivo_espera`) menores que a latência de percepção do dado no polling (volta ~0,5 ms do `on_tick`; no `rig ping`, `volta_real` p99/max) e max < 125 µs em 20/20 rodadas | p99 do HW maior que o p99 do polling no `rig ping`, ou max ≥ 125 µs em alguma rodada | `rig ping` + `vivo_espera` (HW) |
| H-WFE-CUSTO: o custo de sinalizar não aparece no RTL físico | mediana do RTL físico de HW dentro de ±1 pacote (125 µs) da de H nas 20 rodadas, e sem aumento de laços lentos (voltas do rig ≥ 2 ms: 0) | RTL de HW acima da de H por mais de 1 pacote em mais de 3 de 20 rodadas | `malha_tabela` de H x HW |
| H-LDAXR: o monitor exclusivo basta (sem SEV) | HL: `com_dado` ≥ 95% das chamadas e despertar p50 ≤ o do HW | HL com `por_prazo` > 20% e faixas concentradas em 2-5 µs (só o timer) | `vivo_espera` (HL) x (HW) |
| H-DETERMINISMO (do §15.5, mantida) | H/HW/HL com 0 de 20 rodadas no regime C e nível em 1,125 ms (±1 pacote) em 20/20 | alguma rodada no regime C ou nível fora disso | `malha_tabela` + `vivo_sincronia` |

**Duração esperada do pacote:** 5 braços x 20 rodadas x (20 s + ~15 s de abertura) = **59 min** (3560 s), limite 14240 s, mais pré/pós-verificação do loopback (~12 s) e `rig ping` (4 modos). Plano `bloqueio12` (717 B), braços **C, E, H, HW, HL** (H1/H2 ficam para depois, se H ou HW mostrarem efeito).

**Não implementado:** (i) o disparo 2→3 no regime (a thread USB já gira; custo = a volta; só se medirá o ida e volta no ping); (ii) IPI; (iii) WFE no núcleo 3; (iv) a instrumentação do §14.2.

**QEMU (só encanamento):** `sync=7` e `sync=11` rodaram sem travar: `vivo_espera` mostra chamadas, acordadas com dado, prazos e faixas (HW: 32.145 chamadas, 32.028 com dado; HL: 55.289 chamadas, 23.010 com dado, 32.279 por prazo); `rig ping` respondeu nos 4 modos. Esses números não valem (tempo do TCG).

## 16. Análise do #0296 (bloqueio12) e plano do bloqueio13

Dados do #0296 (`out\testes\20261215-203401\bloq_gh9`, 100 rodadas + 2 pré-verificações + ping; harvest da gestora). Dado é dado; o resto é hipótese.

### 16.1 Achados do #0296

| # | Dado (N, configuração) | Hipótese | Sustenta | Refuta | Teste que decide |
|---|---|---|---|---|---|
| 1 | malha pela cadeia 0 de 97 em 100/100 rodadas; 1º retorno 97/97; pico da cadeia 0,054 (−25,3 dBFS); limiar −42,9 dBFS | H-GANHO: com `saida_db=20` e volume −20 dB do v0 o ganho líquido é 0 dB; o 2º retorno ficaria em ~−48 dBFS < limiar | com `saida_db=38` (líquido +18 dB) o pico da cadeia sobe para ~0,43 (−7 dBFS, abaixo do teto de −3,1) e a malha pela cadeia mede 97/97 | continua 0/97 com o pico da cadeia ≥ 0,3 | rodada CHK antes do pacote (bloqueio13) |
| 2 | E: 19/20 em 1,12 ms e 1/20 em 40,1 ms (E-r15: 1º `fill_late` no núcleo 0 a −50,4 ms, `kpin_audio` +46 ms, gap do kernel 98 ms) | H-CORRIDA: o marco que o E espera (1º `fill_late`) é o da volta ainda não fixada | 1º `fill_late` em núcleo ≠ 3 antes do `kpin` | 1º `fill_late` no núcleo 3 numa rodada a 40 ms | marcos por rodada (já existem); H/HW/HL 60/60 em 1,124–1,125 ms |
| 3 | RTL direto p50 − nível(anel+pcm a ~100 ms): mediana 1,52 (E), 1,59 (H), 1,48 (HL), 1,58 (HW) ms; min 1,36, max 1,84; dentro da rodada max−min ≈ 0,22 ms | H-CONSTANTE-USB: a constante de ~1,5 ms é USB + hardware (histórico: lead + 1,4 a 1,65 ms), igual em todos os braços | `ts→tc` ≈ nível + 1,5 ms por clique | `ts→tc` muito menor que isso (o resto seria fila) | `cliques.csv` por rodada (bloqueio13) |
| 4 | leitura da captura 0,48 µs (média), 224 leituras por bloco no H-r3; HW despertar média 255 ns, max 2,05 µs; HL 198 ns / 1,09 µs | H-WFE-SEM-GANHO: no regime o WFE não reduz latência (polling já vê o lote em ≤ 0,5 µs); o ganho possível é de CPU | despertar do polling medido igual ao do HW | despertar do polling > 10 µs | carimbo da 1ª leitura com dado em TODOS os braços (bloqueio13) |
| 5 | HW-r3: 2 WFEs por chamada, por_prazo 0; HL-r3: ~11 por chamada, por_prazo 50% | H-EVSTREAM-HW: no HW o evento do timer não acordava o WFE (causa provável: ligado em `esp_liga`, antes de o rig migrar para o núcleo 2, ou seja, no núcleo errado) | intervalos entre acordadas do HW ≈ 4,7 µs depois da correção (ligado no 1º `esp_espera`, no núcleo certo) | continuar com 1 acordada por lote | histograma de intervalos + `cntkctl_el1` no relatório (`vivo_espera`) |
| 6 | pré-verificação 34 cliques em 3,7 s (9,2/s) antes e 85 em 8,7 s (9,8/s) depois, 0 perdidos, margem 17,5 dB | a contagem sozinha não distingue cabo ruim; a duração da captura difere | — | — | critério novo: taxa ≥ 9,0 cliques/s, 0 perdidos, margem ≥ 6 dB |

### 16.2 Implementado (branch `claude/sincronia-3-2`)

(a) `saida_db=38` no `rm.sh` e rodada CHK antes do pacote (o plano PARA se `malha_cliques` falhar); (b) carimbo da 1ª leitura com dado por lote em TODOS os braços (kernel em modo 3 = só medida; WFE só nos modos 1/2); (c) `cliques.csv` por rodada (seq, res, tw, tw→ts, tw→tc, tw→td em µs; últimos 400 cliques); (d) histograma do intervalo entre acordadas do WFE, `cntkctl_el1` lido no núcleo que espera e máscara dos núcleos com o evento ligado; o evento do timer agora é ligado no 1º `esp_espera` por núcleo (antes: em `esp_liga`, núcleo possivelmente errado); não afirmar que a rede de segurança do HW funciona até a medida; (e) braço de guarda no H: `sync=19/35/51` = guarda 500/250/125 µs (só REDUZ; a de 1000 µs é o próprio H); integridade eliminatória (0 perdas, 0 G2, 0 gaps > 5 ms) a conferir na análise.

### 16.3 Plano bloqueio13 (`bloq_gh10`)

Braços: E, H, HW (20 rodadas cada), HL (10), C (4, controle), guarda 500/250/125 µs no H (20 cada) = 134 rodadas + 1 CHK; ordem alternada (rotação + inversão nas pares); mesmo loopback, 48 kHz, bloco 6, v0, G1+G2, 20 s por rodada. Duração esperada **79 min (4725 s)**, limite 19140 s (4x o plano com folga), plano de 681 B. Antes: pré-verificação com taxa; CHK; depois: pré-verificação e `rig ping`.

Não implementado: script `analisa-bloqueio13.py` (tabela por braço com RTL, nível, perdas, G2, gaps, despertar), IPI, disparo 2→3 no regime, instrumentação do §14.2 (a do `cliques.csv` cobre parte: tw→ts).
