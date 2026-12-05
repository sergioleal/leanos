# LCPC: S1 × S2 sob o mesmo orçamento absoluto de latência, análise dos dados existentes (seção 17)

Pedido do usuário: `lab/experimentos/LCPC_S1_S2_orcamento_absoluto.md` (2026-12-04). Capacidade no Lab: **Latency-Constrained Processing Capacity**.
Este documento cobre só a seção 17: análise dos dados que já existem, revisão de método, lacunas, protocolo, critérios e estimativa.
Nada foi medido para ele; nenhum pacote foi montado por causa dele.

Ordem: dados → interpretações → hipóteses (H1–H4 do texto e H5–H8 do Player) → método e protocolo.

> **#0184 = dado parcial, não é a fase 1:** o `sh` cortou a lista de cargas (argumento de script em 48 bytes, linha expandida em 256). Rodaram 11 cargas C2 × 1 passo por abertura, sem 122–126 µs/mf e sem as repetições dentro da abertura. O dado está em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md), seção "DADO PARCIAL do #0184". A fase 1 completa é o `rig_lcpc1b` (#0189: lista em arquivo, conferência do número de passos, 123 e 125 incluídos); ver [ORCAMENTO_TEMPORAL_DSP.md](ORCAMENTO_TEMPORAL_DSP.md). Colhido (out/testes/20261204-222549/rig_lcpc1b) e analisado no TAXAS_CONSOLIDADO.

## Conclusões parciais com os dados que já existem

**Atenção a todas: 1 passo de 6,4 s por ponto, numa única abertura por taxa, só carga C1 (espera fixa por chamada).**

1. **"Mesmo atraso por chamada" não é "mesma carga".**
   - Com espera fixa por chamada, o S2 faz mais chamadas por microquadro que o S1: no atraso 0, 1,86 a 192 kHz, 1,29 a 96 kHz e 1,05 a 48 kHz. O S1 faz 1,00.
   - O eixo certo para comparar capacidade é a **carga por microquadro**: µs de espera por 125 µs de áudio = atraso × chamadas ÷ microquadros processados.
   - Pela carga, o S2 a 192 kHz com 60 µs por chamada já estava com 111 µs/microquadro.
2. **Os dois chegam ao mesmo teto de carga:**
   - o S1 aguenta 120 µs/microquadro sem perda e perde a 125;
   - o S2 satura em 122–124 µs/microquadro sem perda: acima disso junta mais quadros por chamada e transforma o excesso em latência, em degraus de 125 µs.
3. **Sob o mesmo limite absoluto de latência, o S2 carregou mais no limite de entrada do S1 e foi o único a cumprir o limite de entrada do S2**, nas 3 taxas (envelope; tabela abaixo):
   - no patamar inicial do S1: +26 µs/microquadro (+53%) a 192 kHz, +22 (+23%) a 96 kHz, +30 (+35%) a 48 kHz;
   - nos limites largos (≥ 2 patamares acima do inicial do S2), a diferença cai para +4 a +49 µs/microquadro e depende de 1 passo do S1 com cliques sem retorno (192 kHz, 90 µs) ou do S1 não medido entre 120 e 125 µs.
4. **O patamar da latência é sorteado por passo, não só por abertura.** Na mesma abertura e sem carga relevante:
   - o S1 a 192 kHz caiu em 1250 µs em 3 de 10 passos com atraso ≤ 50 µs e em 1375 µs nos outros;
   - o S2 a 192 kHz alternou 1250 e 1375 µs entre 0 e 30 µs.
   - Um ponto medido 1 vez não separa o efeito da carga do sorteio do patamar. Isso é a maior lacuna do método atual.
5. **As "transições" da tabela da seção 2 não são perda de prazo no host:**
   - no S2 vêm do critério de violação (custo > n/taxa em chamadas de 1 quadro);
   - no S1 são degraus de +125 µs da cadeia que não coincidem com a folga do traço chegar a zero (seção 12).

## Dados

### O que rodou (#0182, rig_p2c; e #0181, #0178 para o atraso 0)
- Quantum ES 2, usb0 xhci0@0x1f00200000 porta 2, high-speed; posição 3 com a posição 1 vazia; kernel normal; rig de usuário.
- Cadeia vazia, guarda 0, modo tardio, prime=0, fila=1, tela=0, loopback Main 1 → entrada 1.
- #0182, commit 884ef47, 2026-12-04 22:11:
  - por taxa, 1 abertura;
  - 1 aquecimento S1 descartado;
  - S1 e S2 alternados nos atrasos 0, 5, 10, 20, 30, 40, 50, 60, 75, 90, 100, 110, 120, 125, 150 e 250 µs por chamada, mais 3 refinos por cenário;
  - 6,4 s e 27 cliques por passo;
  - integridade e traço em todos os passos.
- #0181 (63dd7ff): atraso 0, 8+4 passos por cenário e taxa, 47 cliques por passo. #0178 (b2a9602): atraso 0, 6–8 passos por cenário e taxa, 27 cliques por passo.

### Tamanho amostral e percentis
- 27 cliques por passo:
  - p50 = média das ordens 13 e 14;
  - p95 ≈ 2º maior;
  - **p99 = p99,9 = máximo**.
- Com N = 27, **p99 e p99,9 não são sustentados**: o "p99" das tabelas é o máximo do passo.
- Para estimar p99 com pelo menos 1 amostra acima são precisos ≥ 100 cliques por configuração; para p99,9, ≥ 1000.
- Nenhuma configuração do #0182 tem mais de 27 cliques (1 passo por ponto).

### Curvas latência × carga (#0182; cadeia p50 / p99 em µs; carga em µs/microquadro; "!" = passo com perda de quadro ou clique sem retorno pela cadeia)

#### 192 kHz (N = 24 quadros = 125 µs; guarda 0; 1 passo de 6,4 s e 27 cliques por linha e cenário)

| atraso por chamada (µs) | S1 carga (µs/mf) | S1 cadeia p50 / p99 (µs) | S2 carga (µs/mf) | S2 chamadas por mf | S2 cadeia p50 / p99 (µs) | S2 violações n/taxa |
|---|---|---|---|---|---|---|
| 0 | 0 | 1375 / 1500 | 0 | 1,86 | 1251 / 1376 | 0 |
| 1,2 | — | — | 2 | 1,86 | 1250 / 1250 | 0 |
| 1,8 | — | — | 3 | 1,86 | 1375 / 1376 | 0 |
| 2,5 | — | — | 5 | 1,86 | 1375 / 1376 | 0 |
| 5 | 5 | 1375 / 1500 | 9 | 1,86 | 1250 / 1375 | 2 |
| 10 | 10 | 1374 / 1375 | 19 | 1,86 | 1251 / 1375 | 1225 |
| 20 | 20 | 1250 / 1376 | 37 | 1,85 | 1250 / 1250 | 5708 |
| 30 | 30 | 1375 / 1500 | 56 | 1,85 | 1250 / 1375 | 9849 |
| 40 | 40 | 1250 / 1375 | 75 | 1,86 | 1375 / 1375 | 22833 |
| 45 | 45 | 1250 / 1375 | — | — | — | — |
| 47,5 | 48 | 1374 / 1375 | — | — | — | — |
| 48,7 | 49 | 1375 / 1375 | — | — | — | — |
| 50 | 50 | 1499 / 1500 | 93 | 1,86 | 1500 / 1500 | 29651 |
| 60 | 60 | 1500 / 1501 | 111 | 1,84 | 1500 / 1501 | 32755 |
| 75 | 75 | 1499 / 1500 | 110 | 1,46 | 1500 / 1624 | 28522 |
| 90 | 90 | 1375 / 1375 ! | 118 | 1,31 | 1374 / 1377 | 22922 |
| 100 | 100 | 1375 / 1501 | 119 | 1,19 | 1372 / 1375 | 16784 |
| 110 | 110 | 1500 / 1500 | 122 | 1,11 | 1499 / 1502 | 10152 |
| 120 | 120 | 1375 / 1500 | 123 | 1,02 | 1500 / 1625 | 2183 |
| 125 | 125 | 9501 / 9627 ! | 123 | 0,98 | 1501 / 1626 | 46095 |
| 150 | 150 | 11877 / 12874 ! | 123 | 0,82 | 1500 / 1625 | 30570 |
| 250 | 250 | 21126 / 24499 ! | 124 | 0,50 | 1874 / 1876 | 22900 |

#### 96 kHz (N = 12 quadros = 125 µs; guarda 0; 1 passo de 6,4 s e 27 cliques por linha e cenário)

| atraso por chamada (µs) | S1 carga (µs/mf) | S1 cadeia p50 / p99 (µs) | S2 carga (µs/mf) | S2 chamadas por mf | S2 cadeia p50 / p99 (µs) | S2 violações n/taxa |
|---|---|---|---|---|---|---|
| 0 | 0 | 1499 / 1500 | 0 | 1,29 | 1375 / 1375 | 0 |
| 5 | 5 | 1375 / 1500 | 6 | 1,30 | 1374 / 1375 | 0 |
| 7,5 | — | — | 10 | 1,31 | 1375 / 1375 | 0 |
| 8,7 | — | — | 11 | 1,31 | 1375 / 1375 | 0 |
| 9,3 | — | — | 12 | 1,32 | 1375 / 1376 | 0 |
| 10 | 10 | 1375 / 1500 | 13 | 1,32 | 1374 / 1375 | 1 |
| 20 | 20 | 1375 / 1501 | 26 | 1,32 | 1375 / 1375 | 935 |
| 30 | 30 | 1375 / 1500 | 39 | 1,32 | 1375 / 1375 | 1313 |
| 40 | 40 | 1375 / 1500 | 53 | 1,32 | 1374 / 1375 | 4172 |
| 50 | 50 | 1499 / 1500 | 65 | 1,31 | 1375 / 1500 | 6463 |
| 60 | 60 | 1375 / 1500 | 78 | 1,30 | 1499 / 1500 | 7676 |
| 75 | 75 | 1500 / 1500 | 93 | 1,24 | 1500 / 1500 | 18083 |
| 90 | 90 | 1499 / 1500 | 107 | 1,19 | 1499 / 1500 | 15697 |
| 95 | 95 | 1499 / 1500 | — | — | — | — |
| 97,5 | 98 | 1499 / 1625 | — | — | — | — |
| 98,7 | 99 | 1500 / 1874 ! | — | — | — | — |
| 100 | 100 | 1500 / 1625 ! | 114 | 1,14 | 1499 / 1500 | 12370 |
| 110 | 110 | 1500 / 1625 | 120 | 1,09 | 1499 / 1501 | 8294 |
| 120 | 120 | 1500 / 1626 | 123 | 1,03 | 1624 / 1625 | 2450 |
| 125 | 125 | 9500 / 9626 ! | 123 | 0,99 | 1625 / 1626 | 46628 |
| 150 | 150 | 12000 / 12626 ! | 124 | 0,82 | 1624 / 1626 | 31002 |
| 250 | 250 | 21625 / 25501 ! | 124 | 0,50 | 1874 / 1876 | 23299 |

#### 48 kHz (N = 6 quadros = 125 µs; guarda 0; 1 passo de 6,4 s e 27 cliques por linha e cenário)

| atraso por chamada (µs) | S1 carga (µs/mf) | S1 cadeia p50 / p99 (µs) | S2 carga (µs/mf) | S2 chamadas por mf | S2 cadeia p50 / p99 (µs) | S2 violações n/taxa |
|---|---|---|---|---|---|---|
| 0 | 0 | 1874 / 1999 | 0 | 1,05 | 1750 / 1875 | 0 |
| 5 | 5 | 1874 / 1875 | 5 | 1,05 | 1750 / 1875 | 0 |
| 10 | 10 | 1875 / 1999 | 11 | 1,05 | 1750 / 1875 | 0 |
| 20 | 20 | 1874 / 1875 | 21 | 1,05 | 1750 / 1875 | 0 |
| 21,2 | — | — | 22 | 1,06 | 1750 / 1875 | 1178 |
| 22,5 | — | — | 24 | 1,06 | 1750 / 1875 | 1182 |
| 25 | — | — | 26 | 1,06 | 1750 / 1875 | 1246 |
| 30 | 30 | 1874 / 2000 | 32 | 1,06 | 1750 / 1875 | 1289 |
| 40 | 40 | 1874 / 2000 | 42 | 1,05 | 1750 / 1875 | 1221 |
| 50 | 50 | 1874 / 1999 | 53 | 1,05 | 1750 / 1875 | 1277 |
| 60 | 60 | 1875 / 1876 | 63 | 1,05 | 1875 / 1875 | 1231 |
| 75 | 75 | 1875 / 2000 | 79 | 1,05 | 1875 / 2000 | 3681 |
| 82,5 | 82 | 1875 / 2001 | — | — | — | — |
| 84,3 | 84 | 1874 / 1876 | — | — | — | — |
| 86,2 | 86 | 1999 / 2000 | — | — | — | — |
| 90 | 90 | 1999 / 2000 | 94 | 1,05 | 1875 / 2000 | 3626 |
| 100 | 100 | 2000 / 2000 | 105 | 1,05 | 1875 / 2002 | 3347 |
| 110 | 110 | 1999 / 2126 | 114 | 1,04 | 1875 / 2000 | 3516 |
| 120 | 120 | 2000 / 2000 | 122 | 1,02 | 2000 / 2250 | 1848 |
| 125 | 125 | 9875 / 10000 ! | 124 | 0,99 | 2000 / 2126 | 46899 |
| 150 | 150 | 12250 / 13126 ! | 124 | 0,83 | 2000 / 2125 | 31218 |
| 250 | 250 | 20127 / 22376 ! | 124 | 0,50 | 2250 / 2375 | 23486 |


### Patamar no atraso 0 por pacote (cadeia p50, passos por patamar; o patamar muda entre aberturas e entre passos)

| taxa (kHz) | cenário | #0178 (27 cliques/passo) | #0181 (47 cliques/passo) | #0182 (27 cliques) |
|---|---|---|---|---|
| 192 | S1 | 1250: 2, 1375: 1, 1625: 3 | 1250: 3, 1375: 9 | 1375 |
| 192 | S2 | 1125: 2, 1250: 1, 1375: 1, 1500: 4 | 1125: 3, 1250: 9 | 1251 |
| 96 | S1 | 1375: 3, 1625: 1, 1750: 2 | 1500: 12 | 1499 |
| 96 | S2 | 1250: 3, 1375: 1, 1625: 4 | 1375: 10, 1500: 2 | 1375 |
| 48 | S1 | 1750: 3, 2000: 3 | 1750: 7, 1875: 5 | 1874 |
| 48 | S2 | 1625: 2, 1750: 2, 1875: 4 | 1750: 12 | 1750 |

- Na mesma abertura, o S2 ficou 1 patamar (125 µs) abaixo do S1 em 23 de 36 pares do #0181. Os limites absolutos dependem da abertura (#0178 × #0181 diferem até 375 µs), então **um limite absoluto só compara S1 e S2 dentro da mesma abertura**.
- **Jitter dentro do patamar (#0182, pior por passo):** S1 0–3 µs, S2 1–5 µs, em 19 passos por cenário e taxa.

### Comparação sob o mesmo limite absoluto (#0182, mesma abertura por taxa)

Regras, fixadas antes de olhar os números desta tabela (mas os dados já existiam):
- **Passo válido:**
  - 0 quadros perdidos na entrada, 0 erros e 0 underruns;
  - sequência OK e bit a bit;
  - 27 de 27 cliques com retorno pela cadeia;
  - cadeia (p50 ou p99) ≤ limite + 5 µs. Os 5 µs cobrem o jitter dentro do patamar, de até 5 µs.
- **Envelope:** a maior carga tal que TODOS os passos com carga menor ou igual sejam válidos. É o número conservador.
- **Qualquer passo:** a maior carga com algum passo válido, entre colchetes os válidos sobre os passos até ela. É o número otimista; com o patamar sorteado por passo, ele mede sorte tanto quanto capacidade.
- Carga em µs de espera por microquadro de áudio, com o atraso por chamada entre parênteses.
- As violações n/taxa NÃO entram no critério (hipótese H2 do #0182 / H4 do texto). O "p99" é o máximo de 27 cliques.


#### Limite na cadeia p50 (tolerância +5 µs); carga em µs de espera por microquadro de áudio (atraso por chamada entre parênteses)

| taxa (kHz) | N | limite (µs) | S1 carga máx., envelope | S2 carga máx., envelope | S2 − S1, envelope | S1 carga máx., qualquer passo [atendem / passos até ela] | S2 idem |
|---|---|---|---|---|---|---|---|
| 192 | 24 | 1250 | nenhum | 2 (1,2) | só o S2 atende | 45 (45) [3/7] | 56 (30) [6/8] |
| 192 | 24 | 1375 | 49 (48,7) | 75 (40) | +26 µs (+53%) | 120 (120) [11/16] | 119 (100) [11/14] |
| 192 | 24 | 1500 | 75 (75) | 123 (150) | +48 µs (+64%) | 120 (120) [15/16] | 123 (150) [18/18] |
| 192 | 24 | 1750 | 75 (75) | 123 (150) | +48 µs (+64%) | 120 (120) [15/16] | 123 (150) [18/18] |
| 192 | 24 | 2000 | 75 (75) | 124 (250) | +49 µs (+65%) | 120 (120) [15/16] | 124 (250) [19/19] |
| 96 | 12 | 1375 | nenhum | 65 (50) | só o S2 atende | 60 (60) [6/8] | 65 (50) [10/10] |
| 96 | 12 | 1500 | 98 (97,5) | 120 (110) | +22 µs (+23%) | 120 (120) [14/16] | 120 (110) [15/15] |
| 96 | 12 | 1625 | 98 (97,5) | 124 (150) | +26 µs (+27%) | 120 (120) [14/16] | 124 (150) [18/18] |
| 96 | 12 | 1875 | 98 (97,5) | 124 (250) | +26 µs (+27%) | 120 (120) [14/16] | 124 (250) [19/19] |
| 96 | 12 | 2000 | 98 (97,5) | 124 (250) | +26 µs (+27%) | 120 (120) [14/16] | 124 (250) [19/19] |
| 48 | 6 | 1750 | nenhum | 53 (50) | só o S2 atende | nenhum [0/0] | 53 (50) [10/10] |
| 48 | 6 | 1875 | 84 (84,3) | 114 (110) | +30 µs (+35%) | 84 (84,3) [11/11] | 114 (110) [15/15] |
| 48 | 6 | 2000 | 120 (120) | 124 (150) | +4 µs (+3%) | 120 (120) [16/16] | 124 (150) [18/18] |
| 48 | 6 | 2250 | 120 (120) | 124 (250) | +4 µs (+3%) | 120 (120) [16/16] | 124 (250) [19/19] |
| 48 | 6 | 2500 | 120 (120) | 124 (250) | +4 µs (+3%) | 120 (120) [16/16] | 124 (250) [19/19] |

#### Limite na cadeia p99 (tolerância +5 µs; p99 com 27 cliques = o máximo); carga em µs de espera por microquadro de áudio (atraso por chamada entre parênteses)

| taxa (kHz) | N | limite (µs) | S1 carga máx., envelope | S2 carga máx., envelope | S2 − S1, envelope | S1 carga máx., qualquer passo [atendem / passos até ela] | S2 idem |
|---|---|---|---|---|---|---|---|
| 192 | 24 | 1250 | nenhum | nenhum | nenhum atende | nenhum [0/0] | 37 (20) [2/7] |
| 192 | 24 | 1375 | nenhum | 75 (40) | só o S2 atende | 49 (48,7) [6/9] | 119 (100) [11/14] |
| 192 | 24 | 1500 | 75 (75) | 93 (50) | +18 µs (+24%) | 120 (120) [15/16] | 122 (110) [14/15] |
| 192 | 24 | 1750 | 75 (75) | 123 (150) | +48 µs (+64%) | 120 (120) [15/16] | 123 (150) [18/18] |
| 192 | 24 | 2000 | 75 (75) | 124 (250) | +49 µs (+65%) | 120 (120) [15/16] | 124 (250) [19/19] |
| 96 | 12 | 1375 | nenhum | 53 (40) | só o S2 atende | nenhum [0/0] | 53 (40) [9/9] |
| 96 | 12 | 1500 | 95 (95) | 120 (110) | +25 µs (+26%) | 95 (95) [11/11] | 120 (110) [15/15] |
| 96 | 12 | 1625 | 98 (97,5) | 124 (150) | +26 µs (+27%) | 120 (120) [14/16] | 124 (150) [18/18] |
| 96 | 12 | 1875 | 98 (97,5) | 124 (250) | +26 µs (+27%) | 120 (120) [14/16] | 124 (250) [19/19] |
| 96 | 12 | 2000 | 98 (97,5) | 124 (250) | +26 µs (+27%) | 120 (120) [14/16] | 124 (250) [19/19] |
| 48 | 6 | 1750 | nenhum | nenhum | nenhum atende | nenhum [0/0] | nenhum [0/0] |
| 48 | 6 | 1875 | nenhum | 63 (60) | só o S2 atende | 84 (84,3) [4/11] | 63 (60) [11/11] |
| 48 | 6 | 2000 | 100 (100) | 114 (110) | +14 µs (+14%) | 120 (120) [15/16] | 114 (110) [15/15] |
| 48 | 6 | 2250 | 120 (120) | 124 (150) | +4 µs (+3%) | 120 (120) [16/16] | 124 (150) [18/18] |
| 48 | 6 | 2500 | 120 (120) | 124 (250) | +4 µs (+3%) | 120 (120) [16/16] | 124 (250) [19/19] |


**Leitura dos números (dado, não causa):**
- Com o limite no p50, o S2 é maior ou é o único a atender em 15 de 15 linhas; com o limite no "p99", o S2 é maior ou é o único a atender em 13 de 15 linhas, e nenhum dos dois atende nas outras 2 (1250 µs a 192 kHz, 1750 µs a 48 kHz). Em nenhuma linha o S1 fica acima.
- No limite = patamar de entrada do S2, o S1 não tem envelope nas 3 taxas: o S1 no atraso 0 já está 1 patamar acima.
- No "qualquer passo", o S1 a 192 kHz chega a 45 µs/microquadro em 1250 µs (3 de 7 passos). O S1 pode cair no patamar do S2, mas não de forma repetível nesses dados.
- Acima de ~120 µs/microquadro não há medida do S1 sem perda (120 → 125 com perda). O "+4 µs" a 48 kHz é a diferença entre o último passo bom do S1 (120) e o teto do S2 (124): está dentro da resolução da grade.

## Seção 12: a folga do traço (~119–123 µs) e as transições antes dela

**Como foi calculada (código do rig, #0182):**
- Por bloco casado: folga = (T8 − T7e) + (125 − fase(T8)):
  - T7e = fim da escrita do bloco;
  - T8 = evento FILL, o quadro posto no pacote OUT;
  - fase(T8) = posição de T8 dentro do microquadro.
- A fase é **inferida**, por ajuste aos eventos IN (largura dos restos 9 µs, deriva +0,0063 µs por microquadro no #0181), não lida do controlador.
- **Deadline usado:** o fim do microquadro em que o FILL aconteceu. É uma suposição; o instante em que o xHCI busca o TRB de OUT não é observado, e a antecipação do xHCI não está descontada. Por isso o valor foi chamado de teto inferido.
- **Acompanha os mesmos quadros?** Não por identidade de quadro: o traço casa por bloco (IN → leitura → bloco → escrita → FILL → conclusão do OUT). No S1 um bloco = N quadros = 1 pacote; no S2 a chamada tem n variável e um pacote pode ser dividido entre chamadas. A identidade por quadro só existe na integridade (hash por posição), que não tem tempo.
- **O atraso muda a formação dos blocos?** No S1 não (1 chamada por microquadro, 12/24/6 quadros). No S2 sim: chamadas por microquadro de 1,86 → 0,50 (192 kHz), 1,29 → 0,50 (96 kHz), 1,05 → 0,50 (48 kHz) entre 0 e 250 µs.

**A folga do traço por passo (S1, p1, µs) acompanhou o atraso:**
- 96 kHz: 123 − atraso até 97,5 µs (119, 114, 103, 94, 83, 73, 64, 49, 34, 29, 26).
- Em 98,7 e 100 µs: p1 6 e 4, min 2. Em 110 e 120 µs, a folga "dá a volta": min 1, p1 124–128, ou seja, o quadro passa a ser posto no microquadro seguinte. A 125 µs, perdas.
- 192 kHz: a volta começa em 90 µs. 48 kHz: em 120 µs.

**Por que as transições vieram antes (dados):**
- **S2:** os passos INSTAVEL de 10 / 5 / 21 µs têm a cadeia igual à do atraso 0; o que mudou foi só a contagem de violações n/taxa (chamadas de 1 quadro).
- **S1:** os degraus de +125 µs da cadeia não coincidem com a folga chegar a zero:
  - a 96 kHz a cadeia foi a 1499 µs com folga p1 73 µs (50 µs) e voltou a 1375 µs com folga 64 µs (60 µs);
  - a 192 kHz, depois da volta da folga (90–120 µs), a cadeia ficou em 1375 µs em 3 de 4 passos, abaixo dos 1500 µs de 50–75 µs;
  - a 48 kHz o degrau (86,2 µs) veio com folga p1 38 µs, maior que a do passo anterior (29 µs).
- **Overhead da instrumentação:** custo da cadeia vazia p99,9 0,2 µs por chamada. O custo do traço em si não foi medido separadamente. No #0181 os passos sem traço (c0) caíram nos mesmos patamares que os com traço (g0).

**O que não dá para dizer com estes dados:** se há um prazo intermediário não instrumentado (a busca do TRB pelo xHCI), e se a folga do traço corresponde à oportunidade de saída efetivamente usada. A volta da folga no S1 (o quadro indo para o microquadro seguinte) não aumentou a cadeia de forma consistente, e isso pede rastreamento por quadro (lacuna D).

## Não medido

- **C2 (custo proporcional aos quadros) e C3 (carga computacional real):** nada medido. Tudo acima é C1, espera ocupada fixa por chamada.
- **Repetições:** 1 passo por ponto, 1 abertura por taxa, 1 boot.
- **Percentis:** p99 e p99,9 com N ≥ 100 / ≥ 1000 cliques por configuração.
- **Faixas da grade:** S1 entre 120 e 125 µs/microquadro; S2 entre 111 e 122 µs/microquadro a 192 kHz (a grade em µs por chamada saltou de 60 para 75 µs).
- **Rastreamento:** oportunidades de ônibus (1ª/2ª/3ª) por quadro; instante de busca do TRB pelo xHCI; MFINDEX.
- **CPU:** utilização além da espera sintética; throughput fora dos quadros processados.

## Hipóteses (nenhuma decidida)

**Do texto do usuário:**
- **H1 (espera adicional do S1):** o S1 usa uma oportunidade de saída posterior à do S2.
  - Sustenta: no atraso 0, [T3−T2] 125 µs no S1 e 0 no S2 e [T10−T1] 252 × 127 µs, em 3 de 3 taxas no #0182 e 2 de 2 no #0181; S2 1 patamar abaixo em 23 de 36 pares (#0181).
  - Contra: o S1 caiu no patamar do S2 em 3 de 10 passos com atraso ≤ 50 µs a 192 kHz (#0182) e em 3 de 12 (#0181).
  - Refutaria: no rastreamento por quadro (D), S1 e S2 saindo no mesmo microquadro para o mesmo quadro de entrada.
  - Teste: D.
- **H2 (dominância do S2):** para a mesma carga, latência igual ou menor; para o mesmo orçamento, carga igual ou maior.
  - Sustenta: as tabelas de limite absoluto acima: S2 ≥ S1 em todas as linhas em que algum atende, com C1, 1 passo por ponto.
  - Refutaria: com C2/C3 e repetições, alguma linha com S1 > S2 além da tolerância (critérios abaixo).
  - Teste: protocolo abaixo.
- **H3 (custo do S2 variável):** o S2 tem overhead que reduz a capacidade sob carga.
  - Sustenta, com C1: o S2 faz até 1,86 chamadas por microquadro e paga a espera em cada uma.
  - Sustenta, de forma geral: chamadas de 1 quadro existem (1 a 2% das chamadas) e um DSP real tem custo fixo por chamada (setup, estado).
  - Refutaria: C2/C3 com a mesma carga por quadro dando ao S2 o mesmo teto do S1 sem perda de patamar.
  - Teste: C2 + C3 na mesma grade.
- **H4 (artefato experimental):** parte das diferenças vem do método.
  - Sustenta: (a) a janela de 10/1,8/21 µs do S2 é o critério de violação; (b) C1 dá carga diferente por modo no mesmo atraso; (c) o patamar sorteado por passo.
  - Refutaria: repetições com o critério do microquadro e C2 reproduzindo a mesma vantagem do S1 nos limites largos.

**Do Player:**
- **H5 (teto comum de vazão):** o teto de vazão é o mesmo para os dois, ~120–124 µs de trabalho por 125 µs de áudio. O S1 perde quadros ao passar dele; o S2 converte o excesso em latência.
  - Sustenta: S1 sem perda a 120, com perda a 125 (3 taxas); S2 saturando em 122–124 µs/microquadro sem perda (3 taxas).
  - Refutaria: C2 com o S2 aguentando > 125 µs/microquadro sem perda, ou o S1 aguentando 122–124.
  - Teste: grade fina 115–126 µs/microquadro com C2, 3 repetições.
- **H6 (patamar sorteado no rearme):** o patamar (±125 µs) é sorteado no rearme de cada passo pela fase de início, independente da carga.
  - Sustenta: alternância 1250/1375 µs na mesma abertura sem relação com o atraso (192 kHz, S1 e S2).
  - Refutaria: repetições no mesmo ponto sempre no mesmo patamar.
  - Teste: R ≥ 3 passos por ponto, intercalados (ascendente/descendente).
- **H7 (folga não determina a saída):** a folga do traço chegar a zero (o quadro ir para o microquadro seguinte no host) não determina a latência da cadeia.
  - Sustenta: após a volta da folga, a cadeia a 192 kHz ficou em 1375 µs em 3 de 4 passos (90–120 µs), abaixo dos 1500 µs de 50–75 µs; a 96 kHz ficou igual (1500 µs) em 2 de 2.
  - Refutaria: D mostrando o quadro saindo 1 microquadro depois a cada volta.
  - Teste: D (MFINDEX ou índice do quadro na conclusão do OUT).
- **H8 (vantagem decai com N):** a vantagem do S2 no limite apertado diminui com N menor (48 kHz), porque o S2 faz menos chamadas parciais.
  - Sustenta: chamadas por microquadro 1,05 a 48 kHz contra 1,86 a 192 kHz.
  - Contra: a vantagem no patamar do S1 foi +35% a 48 kHz contra +53% a 192 kHz e +23% a 96 kHz, sem ordem.
  - Teste: o mesmo protocolo nas 3 taxas.

## Revisão do método

1. **Eixo de carga:** usar carga por microquadro de áudio (µs de trabalho por 125 µs), não atraso por chamada.
   - C2 dá isso direto: atraso × n/N por chamada, com `atraso_por=quadro` (implementado no rig_p2d, ainda sem commit).
   - Em C1 o eixo é calculado: atraso × chamadas ÷ microquadros.
2. **Critério de estabilidade:** separar falha de integridade, que invalida, de violação informativa.
   - Falha de integridade: perda de quadro, erro, underrun, sequência, bit a bit, clique sem retorno.
   - Violação informativa: n/taxa, e a violação do microquadro, custo > max(n, N)/taxa (`crit=mf`).
3. **Patamar sorteado:** cada ponto com R ≥ 3 passos, intercalados em ordem ascendente e descendente.
   - A capacidade no limite L passa a ser: a maior carga em que os R passos são válidos e têm p50 ≤ L + 5 µs.
   - Informar também a fração de passos que atende (P(p50 ≤ L)).
4. **Percentis:** juntar os cliques dos R passos de um ponto.
   - 3 passos de 8 s a 5 cliques/s = 120 cliques: p99 sustentado.
   - p99,9 só numa rodada longa (≥ 1000 cliques, ~200 s) nos pontos de decisão.
5. **Mesma abertura:** S1 e S2 alternados na mesma abertura (já é assim). Repetir em ≥ 3 aberturas por taxa, porque o patamar de entrada muda entre aberturas (#0178 × #0181).
6. **Resolução adaptativa:** grade grossa (0, 20, 40, 60, 80, 100 µs/microquadro), fina perto dos degraus e do teto (110, 115, 118, 120, 122, 124, 126), e repetições extras onde as R discordam.

## Lacunas de instrumentação (consultada a Lab, resposta pendente)

| lacuna | existe hoje | o que falta |
|---|---|---|
| C1 custo fixo por chamada | rig `atraso=`/`atrasos=` | nada |
| C2 custo proporcional por quadro | rig `atraso_por=quadro` (rig_p2d, sem commit, validação no QEMU em curso) | commit e registro na Lab |
| C3 carga real determinística | rig tem cadeias DSP (ganho, NAM via PluginBoard; `nambench`), mas sem trabalho fixo por quadro independente do bloco | instrumento novo na Lab: FIR/biquad com K operações por quadro, mesmo resultado com qualquer n |
| D identidade por quadro | integridade com hash por posição (sem tempo); traço por bloco (com tempo) | índice do quadro em cada evento (IN, leitura, escrita, FILL, conclusão do OUT); MFINDEX nos eventos do kernel |
| Oportunidades 1ª/2ª/3ª | não existe | microquadro elegível (1º após dados completos + processamento) × microquadro efetivo, por quadro |
| Percentis com N mínimo | o rig dá p50/p95/p99/p99,9/max por passo | juntar os cliques de R passos e marcar "N insuficiente" por percentil |

## Protocolo proposto (para quando o usuário autorizar)

**Fase 1, 192 kHz primeiro (seção 6 do texto):**
- 3 aberturas;
- em cada uma, S1/S2 alternados com C2 na grade 0, 20, 40, 60, 80, 100, 110, 115, 118, 120, 122, 124, 126 µs/microquadro, subindo, descendo e subindo (R = 3);
- passos de 8 s.
- Mais C1 nos mesmos pontos de carga em 1 abertura, para ligar ao #0182.

**Fase 2:** 96 e 48 kHz com a mesma grade, ajustada pelo que a fase 1 mostrar.

**Fase 3:** C3 (carga real) nos pontos de decisão, quando a Lab tiver o instrumento.

**Fase 4:** D (rastreamento por quadro), quando houver o instrumento.

**Critérios de aceitação** (fixados antes de medir):
- **Passo válido:**
  - 0 perdidos na entrada, 0 erros e 0 underruns;
  - sequência OK e bit a bit;
  - 100% dos cliques com retorno pela cadeia.
- **Ponto válido no limite L:** os R = 3 passos válidos e com p50 ≤ L + 5 µs. O p99 dos cliques juntos (≥ 100) ≤ L + 5 µs vale para o limite em p99.
- **Jitter dentro do patamar:** ≤ 10 µs.
- **S2 dominante em L:** carga máxima do S2 ≥ a do S1 em todas as 3 aberturas. **S1 superior:** maior em todas as 3, além da resolução da grade. Fora disso: indeciso, e a região é registrada.

**Estimativa** (pelo ritmo do #0182: ~8,7 s por passo com o traço e a troca):
- Fase 1: 13 cargas × 2 modos × 3 repetições = 78 passos + aquecimento por abertura ≈ 12 min por abertura. 3 aberturas ≈ 36 min, mais o C1 de ligação (~4 min): **~40 min, 1 boot**.
- Fase 2: ~70 min (2 taxas × 3 aberturas).
- Fase 3: depende do instrumento, ~30 min por taxa.
- Boots: as aberturas cobrem a variação de abertura. Variação de boot × abertura foi igual no #0179 (P3); 2 boots extras só se a fase 1 mostrar diferença entre aberturas.

## Adendo pré-registrado (2026-12-04, antes da coleta do #0184)

**Arredondamento da carga:**
- carga = atraso × chamadas ÷ (Σ quadros ÷ N), com os quadros tirados do histograma `quadros por bloco executado` do passo;
- a faixa "63+" conta como 63 quadros (limite inferior, porque o histograma para em 63), então a carga dessas linhas é um limite superior;
- o valor exibido é o arredondamento ao inteiro mais próximo (Python `.0f`).
- Na linha 192 kHz / S2 / 250 µs: 659 de 25 252 chamadas caíram em "63+", e o valor é 123,88 → 124 µs/mf.
- Outra fonte de quadros (outra janela, ou "63+" com outro peso) dá ±1 µs. Isso está abaixo do passo da grade e não muda nenhum envelope.

**Relatório do #0184 (rig_lcpc1) com duas variantes de "passo válido":**
- **A (principal, já no teste.sh):** integridade dos quadros (0 perdidos, erros, underruns; sequência e bit a bit) E 100% dos cliques com retorno pela cadeia.
- **B (secundária):** só a integridade dos quadros, sem exigir o retorno de todos os cliques. O número de cliques sem retorno é informado por passo.
- O relatório mostra os envelopes A e B lado a lado. A decisão (S2 dominante / S1 superior / indeciso) usa a variante A; a B mostra quanto do limite vem de clique sem retorno e não de latência ou perda de quadros.
- No #0182, a variante B sobe o envelope do S1 de 75 para 120 µs/mf a 192 kHz, por causa do passo de 90 µs com 11 de 16 cliques sem retorno e 0 quadros perdidos (dado reproduzido pela Lab, lab commit b1a5d24).

## O que muda no rig_p2d

O rig_p2d foi liberado antes deste texto: S1/S2 de 60 a 125 µs, 3 repetições, C2, `crit=mf`. À luz desta análise, a proposta é que ele seja a **fase 1 acima** em vez da grade de 60–125 µs por chamada:
- o eixo vira carga por microquadro (C2), começando em 0 para cobrir os limites apertados, onde está a diferença;
- 192 kHz primeiro;
- 3 aberturas;
- o C1 de ligação no mesmo pacote.

Essa mudança depende da liberação da gestora (o texto do usuário pede autorização explícita para pacote novo).
