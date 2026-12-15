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
