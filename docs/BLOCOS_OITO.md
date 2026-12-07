# Cadeia completa e oito cadeias por bloco, com round trip (sessão `blocos`)

Pedido: P0 do usuário, repassado pela gestora em 2026-12-06 17:58. Medir a cadeia completa e as OITO cadeias completas simultâneas nos blocos de
6, 12, 24 e 48 quadros, COM round trip. A medição é conjunta no laço de áudio, não uma soma de projeções.

## O que roda

- **Taxa:** 48 kHz. O NAM só roda a 48 kHz. 96 e 192 kHz ficam N/A para cadeias com NAM; nenhuma taxa fracionária.
- **Blocos:** 6, 12, 24 e 48 quadros, isto é, 1, 2, 4 e 8 microquadros de 125 µs.
- **Degraus:**
  - D0: cadeia vazia (passa-direto), a referência do mesmo bloco.
  - D3: cadeia completa, NAM A2 Full + IR de caixa.
  - D8: oito cadeias D3 na mesma chamada do laço (pacote `/testes/nam/oito`, 8 instâncias com estado próprio).
- **Passo 1, `rig sim`:** D3 e D8 em cada bloco, N 20000 blocos. É o custo isolado, só CPU.
- **Passo 2, `autoconf degraus=D0,D3,D8 blocos=6,12,24,48 chamadas=4`:**
  - 12 itens (degrau × bloco), sorteados juntos em cada uma das 4 rodadas.
  - S1 e S2 pareados na mesma chamada, guarda 0, cargas sintéticas 0 e 62,5 µs/mf.
  - Toda chamada assenta e usa `ac=1` (correção 8267de2 do #0206).
  - Nomes dos itens: `D0b6` … `D8b48`.
  - "Degrau − D0" compara com o D0 do MESMO bloco e da mesma rodada.
  - Correção (#0213): o S2 NÃO virou `s2na`. As chamadas D3/D8 rodaram `bloco var`, que processa o que chegou, até o bloco pedido. Por isso o S2 não espera o bloco fechar e o round trip dele quase não muda com o bloco. Só o S1 mede o bloco fixo.
- **Saídas:** `real/resumo.txt`, `real/degraus.csv`, `real/progresso.txt` e o histórico em `/dados/testes/blocos_hist`.
  - O `degraus.csv` ganha duas colunas no fim, `bloco_quadros` e `aquec_p50_us`. A segunda é o p50 do passo de aquecimento da chamada (H6 do Lab).
  - O resumo traz por item: o round trip (p50 e p99 por chamada), o custo da cadeia por bloco no laço real (P99,9 e máximo), "degrau − D0" e a LATENCIA declarada.
- **Tempo:** cerca de 79 s por chamada (#0212), então 48 chamadas dão cerca de 65 min. O #0210 teve chamadas de cerca de 220 s; com elas, cerca de 90 min.
  - Limite: 21600 s, que é 4× 90 min.
- **Plano:** `sdcard/planos/blocos.txt`. Prova de encanamento: `scripts/qemu-blocos-test.ps1`.

## Hipóteses (pré-registro)

- **H-b1: D8 em bloco 6 não cabe no microquadro.**
  - Sustenta: `rig sim` do #0208, oito cadeias em bloco 6: p50 82,4 µs, p99 508,3 µs, pior 594,2 µs para um orçamento de 125 µs; 2603 de 20000 blocos acima de 100%.
  - Refutaria: chamadas D8b6 íntegras com custo P99,9 no laço abaixo de 125 µs.
  - Teste: integridade e custo do D8b6 nos degraus.
- **H-b2: o round trip cresce com o bloco em cerca de (bloco/6 − 1) × 125 µs.**
  - Sustenta: o laço junta o bloco inteiro antes de processar.
  - Refutaria: D0b48 − D0b6 (p50) perto de 0 ou muito acima de 875 µs.
  - Teste: p50 do D0 em cada bloco, na mesma rodada.
- **H-b3: o menor bloco em que D8 é íntegro é 24 ou 48 quadros.**
  - Sustenta: custo por bloco do D8 no `rig sim` contra o orçamento de bloco/6 × 125 µs.
  - Refutaria: D8b12 íntegro, ou D8b48 não íntegro.
  - Teste: integridade do D8 por bloco e `custo_d8_bX`.
- **H6 (Lab): o round trip tem excursões de milissegundos no aquecimento que não dependem do reinício do `assentar`.**
  - Sustenta: #0210/#0212, aquecimento com p50 acima de 3000 µs em 11 de 16 rodadas.
  - Refutaria: `aquec_p50_us` perto do p50 dos passos de dados nas novas chamadas.
  - Teste: a coluna `aquec_p50_us` do `degraus.csv`, por item e rodada.

## f18len: a f18 cortada (H-cache/H-len do Lab, gestora 19:40)

- Sessão `f18len`, no mesmo plano, antes do `blocos`: a MESMA f18 (balão, 192 kHz nativa, convertida a 48 kHz) cortada no PC em 1000, 2000
  e 4000 ms (`player-tmp/f18len.py` → `models/ir/irtNNNN.nbi`, só cartão local, nunca em repo, site ou pacote publicado) e inteira (7067 ms).
- `rig sim` em bloco 6, N 20000, duas execuções. Só CPU, cerca de 1 min, limite 600 s.
- Previsão do Lab, linear em partições: cerca de 1,7 / 1,9 / 2,3 µs de média.
  - H-len sustenta se t1000 ficar entre 1,4 e 2,0 µs; refuta se passar de 3 µs.
  - H-cache: média acima da linear a partir de 2000 ms (espectro passa do L2/L3). Detalhes em `lab/data/derived/ir_perfil/F18_balao_nota.md`.

## Resultado do #0213 (colheita 20261206-195136, 48 kHz, Quantum no usb0 xhci0 porta 2)

Conclusão: com carga de 62,5 µs/mf, o menor bloco em que as 8 cadeias ficaram íntegras é 24 quadros (500 µs). Sem carga extra elas foram íntegras já no bloco 6 (com +877 µs de round trip) e no 12 (2 de 3), mas com mais 62,5 µs/mf o laço desmorona nesses blocos.

- **`real_pareado` código 1:** defeito do teste, não do dado. A linha existe, mas começa no byte 18268 do `resumo.txt` (19578 B), e o `grep` do sh lê só 16384 B (TXTBUF em `sh.rs`). As conferências agora usam linhas dos primeiros 16 KB.
- **28 passos não íntegros (de 184):**
  - 16 por sobrecarga com carga de 62,5 µs/mf: D8b6 em 8 de 8, D8b12 em 4. Round trip p50 de 14,9 a 18,9 ms, fila crescendo.
  - 8 em duas chamadas sem clique, D8b12r02 e D3b12r03: "assentar: sem retorno no loopback". As duas vêm logo depois de um travamento.
  - 2 chamadas travadas (`vivo_travou`, d0b6r02 em local 10 e d8b12r03 em local 12, "núcleos vistos 0b0000") perderam 8 passos. A Quantum voltou com outro número (MIDI #0, #1, #3).
  - 8 de S2 no D0 em bloco 12/48, rodadas 1 e 4: nenhum clique voltou pela cadeia; o caminho direto funcionou.
- **Medida saturada:** o histograma de custo do rig ia até 512 µs. Todo D8 mostra P99,9 = 512,0, que é a borda e não o valor. No #0214 o histograma vai até 2048 µs.
- **Round trip, S1, carga 0, p50 / p99 mediano por chamada (µs):**

| bloco | D0 | D3 (1 cadeia) | D8 (8 cadeias) | D8 íntegras, carga 0 / 62,5 |
|---|---|---|---|---|
| 6 | 1750 | 2000 / 2125 | 2503 / 2638 | 4 de 4 / 0 de 4 |
| 12 | 1750 | 2125 / 2250 | 2619 / 2773 | 2 de 3 / 0 de 3 |
| 24 | 2125 | 2250 / 2375 | 2747 / 3014 | 4 de 4 / 4 de 4 |
| 48 | 2500 | 2875 / 3001 | 3139 / 3629 | 4 de 4 / 4 de 4 |

- **H-b1:** refutada em parte. Sem carga, o D8b6 é íntegro, com +877 µs de round trip sobre o D0. Com mais 62,5 µs/mf, 0 de 4. No rig sim a média é 118,2 µs para um orçamento de 125 µs.
- **H-b2:** não refutada. D0b48 − D0b6 = +750 µs, contra 875 previstos (resolução de 125 µs).
- **H-b3:** não decidida pelo critério literal: com carga 0 o D8b12 foi íntegro (2 de 3), o que a refutaria. Só com carga de 62,5 µs/mf o menor bloco íntegro é 24 (Lab, report do #0213).
- **H6:** 11 de 44 chamadas íntegras com aquecimento p50 acima de 3000 µs (pior 9375 µs, no D0b48).
- **f18len (rig sim b6, N 20000, 2 execuções):** t1000 2,5 µs, t2000 3,4, t4000 8,7, t7067 18,0 µs de média.
  - H-len e H-cache: não decididas (Lab, report do #0213).
    - Inclinação de 4,8 ns/ms entre 1 e 2 s e de 14,1 ns/ms entre 2 e 4 s; sem joelho em ~1,3 s.
    - F17 e F18-1000 ms têm os mesmos taps, mas a F17 deu 1,7 µs.
    - No #0214 entram os cortes de 1500 e 3000 ms.
    - Correção: antes eu tinha escrito que a H-cache sustentava.
- **H-46 (nova):** há um travamento recorrente de 46 a 47 ms, inclusive no D0.
  - Sustenta: rig sim D8b24 pior 46134 µs; D8b12r04 máximo 46182,7 µs; D0b48r03 S2 p99 47003 µs; intervalo de 47159 µs do kernel no d8b12r03.
  - Refutaria: só aparecer com cadeias pesadas.
  - Teste: procurar 46 a 47 ms nas próximas colheitas e ver se coincide com gravação no `/dados`.

## #0214: fronteira (sessão `fronteira`, plano `fronteira`)

- **f18len no mesmo plano (gestora 20:12):** a f18 cortada em 1000, 1500, 2000, 3000 e 4000 ms, mais a inteira. `rig sim` b6, N 20000, 2 execuções, cerca de 1 min. As IRs ficam só no cartão local.
- **H-46 (gestora 21:12):** repetir o `rig sim` D8 em bloco 24, N 20000, 2 execuções (`custo_d8_b24_1/2`).
  - Sustenta: o pior de 46134 µs do #0213.
  - Refutaria: as duas execuções sem bloco acima de 40 ms.
- **Passo 1, `rig sim` em bloco 6 com 1, 2, 4, 6 e 8 cadeias**, N 20000. Pacotes `/testes/nam/{namir,dois,quatro,seis,oito}`. Mede quantas cadeias cabem em 125 µs.
- **Passo 2, `autoconf degraus=D0,D4,D6,D8 blocos=6,12,24 chamadas=4`:** 48 chamadas, cerca de 65 min, limite 21600 s. O b48 (todo íntegro) e o D3 (já medido) ficam de fora.
- **Correções:**
  - Histograma de custo do rig até 2048 µs.
  - A 1a linha do resumo conta `vivo_travou` e as chamadas "sem retorno no loopback".
  - O `real_pareado` confere o D0b6, que fica nos primeiros 16 KB.
  - H-46: todo resultado do rig (vivo e `rig sim`) traz, logo depois da 1a linha:
    - `INFO gravacoes_dados`: as últimas 32 gravações do rig no formato `ms_desde_boot:duracao_ms:bytes`;
    - `INFO gap_audio`: os últimos 16 intervalos acima de 5 ms da thread de áudio do kernel.
    Os dois usam o mesmo relógio. Na colheita, cruzar intervalos de 46 a 47 ms com as gravações no `/dados`. O aumento do TXTBUF do sh fica com a gestora, que leva ao usuário.
- **H-f1:** o maior número de cadeias íntegras em bloco 6 com carga 0 fica entre 4 e 6.
  - Sustenta: 8 cadeias dão média de 118,2 µs, cerca de 14,8 µs por cadeia; 6 dariam cerca de 89 µs, com folga para os picos.
  - Refutaria: D6b6 íntegro com carga de 62,5 µs/mf, ou D4b6 não íntegro com carga 0.
  - Teste: integridade do D4b6/D6b6 e `custo_quatro_b6`/`custo_seis_b6`.
- **H-f2:** o travamento do laço não depende da cadeia.
  - Sustenta: no #0213 houve um com D0 e outro com D8.
  - Refutaria: travamentos só com D6/D8.
  - Teste: "chamadas travadas" e as pastas com `vivo_travou`.

## decomp: o D8 decomposto nos componentes (proposta do usuário, gestora 2026-12-06 20:25; sessão `decomp`, no mesmo plano)

Objetivo: achar a origem do sobrecusto do D8 antes de promover um bloco maior como referência.

- **Método:** igual ao do #0213. `rig sim` (só CPU, um núcleo, sequencial), 48 kHz, blocos 6, 12, 24 e 48, N 20000. Mesmo modelo NAM (mesa.nbn, Full) e mesma IR (`/mesa412.nbi`, 1115 taps, ou `/rig/ir/cab.nbi`).
- **Boards** (`testes/decomp/pk/rig.txt`):
  - `lops1` (gate + eq + delay), `lops8a` (8× gate + eq) e `lops8b` (8× delay). O board aceita até 16 estágios, então o 8× LOPS é a SOMA de `lops8a` com `lops8b`;
  - `octave1`, só 1×: o validador do pacote estima 648 µs de pior bloco por octave e recusa 8× no mesmo board;
  - `tuner1`/`tuner8`;
  - `nam1`/`nam8`, `ir1`/`ir8`;
  - `ir8def`: 8 IRs com `fase` 0, 5, 10, 15, 4, 9, 14, 3, em blocos de 16. Os calendários das partições ficam defasados (o ciclo de 4 blocos e o de 16 são cobertos);
  - `namir1`/`namir8`: o D3/D8 do #0213, repetido no MESMO boot, para comparar com nam8 + ir8 sem misturar boots.
- **Por cenário (análise da colheita):** custo médio por amostra (média ÷ bloco), p50, p99, p99,9, pior bloco, blocos acima de 50% e de 100% do prazo, razão 8×/1× e latência declarada (`INFO latencia <board>`).
- **Novo no plugin IR:** parâmetro `fase`, registrado também no validador `rigpkg` (padrão 0, igual ao de antes). Ao montar e no reset, passa `fase` × 16 zeros pelo `Hib`; a saída é a mesma. Teste do PC: `fase_nao_muda_a_saida`, com diferença ≤ 1e-4 do pico nos blocos 6/12/24/48.

### Hipóteses do usuário (pré-registro)

- **H1: o NAM ganha eficiência com bloco maior** (vetorização e custo fixo por chamada).
  - Sustenta: no #0213, D3 rig sim com média de 9,5 µs em b6 (1,58 µs/amostra) e 60,3 µs em b48 (1,26 µs/amostra).
  - Refutaria: `nam1` e `nam8` com custo por amostra igual (±5%) entre b6 e b48.
  - Teste: média ÷ bloco do `nam1`/`nam8` nos 4 blocos.
- **H2: as violações das 8 IRs vêm da coincidência temporal dos picos de convolução** (partições alinhadas nas 8 instâncias).
  - Sustenta: a cauda processa um bloco de 16 a cada 16 amostras, no mesmo instante em todas as instâncias.
  - Refutaria: `ir8def` com pior bloco e p99,9 iguais aos do `ir8` (±10%).
  - Teste: `ir8` contra `ir8def`, no p99,9, no pior bloco e nos blocos acima de 100%, por bloco.
- **H3: NAM e IR isolados vão bem e juntos disputam cache e memória.**
  - Sustenta: a média do D8 em b6 (118,2 µs) está perto de 8 × 14,8 µs.
  - Refutaria: `namir8` com média ≤ (`nam8` + `ir8`) × 1,05 e pior bloco perto da soma.
  - Teste: `namir8` contra `nam8` + `ir8` (média, p99,9 e pior) no mesmo boot, por bloco.

## Escala, determinismo e distribuição das 8 cadeias (diretriz do usuário, 2026-12-07 09:40)

Latência primeiro: otimizar custo, distribuição no tempo e núcleos ANTES de aumentar a bufferização. Etapas pequenas; cada uma decide a seguinte.
Hipóteses com prefixo **HN** (numeração do usuário), para não colidir com H1–H3 do decomp.

**Item 1 (lido no código, não medido):** o `rig sim` roda num processo só, numa thread só, e chama `board.process` em série.
As 8 cadeias de um board rodam uma depois da outra no mesmo núcleo, no núcleo que o escalonador der (sem afinidade fixada).
**Todos os `rig sim` anteriores (decomp, fronteira, #0213 a #0216) mediram 1 núcleo, em série.** O laço de áudio do `rig vivo` é outra coisa (núcleo do áudio, `docs/AUDIO.md` §16).

### Sessão `escala` (1.º pacote da diretriz: itens 2, 3 e 5; só `rig sim`, ~6 min)

Pacote `sdcard/files/testes/escala/pk`, mesmos modelo NAM (`mesa.nbn`, Full) e IR do #0216. Blocos 6/12/24/48 a 48 kHz, N 20000 por célula,
**2 execuções independentes** (r1, r2) de cada bloco.

| Board | Item | O que é |
|---|---|---|
| nam1, nam2, nam3, nam4, nam6, nam8 | 5 | NAM isolado, sem IR, com 1/2/3/4/6/8 instâncias |
| nam8, ir8, ir8def, namir8 | 2 | reprodução do #0216 (referências da gestora: média 91,5 / 10,3 / 10,3 / 118,3 µs; ir8 pior 155,1 µs com 469 violações; ir8def pior 43,4 µs com 0 violações; namir8 3204 violações) |
| namir8def | 3 | 8 × (NAM + IR) com o calendário das convoluções da cauda defasado (`fase` 0,5,10,15,4,9,14,3 blocos de 16). O sinal **não** é defasado: a saída é igual (`fase_nao_muda_a_saida`, tolerância fixada antes: 1e-4 do pico) e a latência algorítmica é a mesma (o `Hib` tem latência zero com ou sem fase) |

Pré-registro (bloco 6, orçamento 125 µs; "violação" = bloco acima de 100 % do orçamento):
- **Reprodutibilidade (item 2):**
  - **Sustenta:** a média de cada board de referência dentro de ±10 % do #0216 nas duas execuções, e violações na mesma ordem de grandeza (ir8def com 0).
  - **Refutaria:** uma diferença maior. Nesse caso, a comparação entre boards deste pacote só vale dentro do mesmo boot.
- **HN2/HN3 (defasagem das convoluções):**
  - **Sustenta:** namir8def com menos violações e pior bloco menor que o namir8 nas 2 execuções, e média até +2 % (o sobrecusto da defasagem).
  - **Refutaria:** violações iguais ou maiores.
  - A equivalência sonora é a do teste do PC: a mesma saída, sem atraso extra.
- **HN1 (o NAM é o principal custo médio das 8 cadeias):**
  - **Sustenta:** média de nam8 ≥ 70 % da de namir8.
  - **Refutaria:** < 50 %.
- **HN7, parte do NAM (o NAM ganha com bloco maior):**
  - É a curva custo por amostra × bloco de nam1..nam8: custo fixo por chamada = intercepto do ajuste custo(B) = fixo + por_amostra × B.
  - **Sustenta:** custo por amostra do nam8 em bloco 48 ≤ 80 % do custo em bloco 6.
  - **Refutaria:** > 95 %.
  - A comparação com a IR usa ir8 nos mesmos blocos.
- **Crescimento não linear (item 5):** a razão custo(nam k)/custo(nam1) contra k. O início do crescimento não linear é o primeiro k em que a razão passa de 1,1 × k.

Ficam para os pacotes seguintes (montados um a um assim que prontos):
- distribuição em núcleos (item 4, precisa de threads no `rig sim`);
- instrumentação dos ~46 ms (item 7);
- bufferização seletiva (item 8, só depois);
- round trip com USB (item 9);
- round trip do multitaxa.

Os sims do multitaxa A/B/C/D (plano `multitaxa_sim`, docs/MULTITAXA.md §10) vão no pacote seguinte.

### Sessão `longos` (#0219; item 7, H-tempo do Lab, gestora 10:44)

O `rig sim` passa a datar cada bloco >= 40 ms em cntpct (o relógio do kernel), com a duração e o núcleo (lido fora do trecho cronometrado),
linhas `INFO longos <board>` e `INFO longo <board> <i>`. O novo `tempo=S` roda cada board mais S s só contando e datando (`INFO tempo`,
`INFO longo_t`). O instante dos ticks de 100 Hz fica N/D: o kernel não o expõe ao app (precisa de contador no kernel; proposta à parte).
Boards ir8def e namir8 (os do escala), 48 kHz, bloco 6, N 200000 + 60 s cada (~3 min).
- **H-tempo:** o evento é proporcional ao tempo de execução (~1,2 por 10 s no #0217).
  - **Sustenta:** ~6 eventos (entre 2 e 14) em cada 60 s, nos dois boards.
  - **Refutaria:** 0 em >= 60 s.
- **H-46b:** preempção por ~4,5 ticks.
  - **Sustenta:** duração agrupada em ~45 ms e o mesmo núcleo antes e depois.
  - O teste que decide de vez precisa do instante dos ticks (kernel).
