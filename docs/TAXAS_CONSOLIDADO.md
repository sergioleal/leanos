# Números consolidados por taxa: 48, 96 e 192 kHz (rig de usuário, cadeia vazia)

Pedido do usuário (2026-12-04): os números de 48, 96 e 192 kHz em espaço de usuário, com a mesma régua.

**Régua:**
- rig de usuário (`rig vivo ... passa malha varre`), cadeia vazia;
- tela fora do laço (tela=0) e volta de aquecimento;
- sem folgas (prime=0, fila=1);
- bloco N = 1 microquadro (48k: N=6; 96k: N=12; 192k: N=24), ou seja, 125 µs nas três taxas;
- varredura S1 da guarda do modo tardio: 1000 → 125 µs em passos de 125 µs, e a guarda 0; 4 s e 17 cliques por passo;
- loopback Main 1 → entrada 1;
- Quantum ES 2 em usb0 xhci0@0x1f00200000, porta 2, high-speed (teclado em usb1 xhci1@0x1f00300000 porta 2);
- kernel normal, 1 boot; cada taxa aberta pelo `rig taxa` (reinício completo do fluxo: reset da porta + enumeração).

**Medidas:**
- **direto** = clique escrito → 1º retorno;
- **cadeia** = 1º retorno → 2º retorno, passando pela captura, pela cadeia vazia e pela saída do rig;
- **acréscimo** = cadeia − direto, por clique.
- Medida ausente = N/A (nunca 0). Cada número traz o pacote e a pasta de onde veio.

**Fonte estruturada:** [resultados_quantum.json](resultados_quantum.json) traz os mesmos números, um registro por passo, mais a chave
`melhor` (o menor direto válido). O site lê esse arquivo. Cada pacote analisado atualiza os dois juntos.

## LCPC Fase 2, P4 etapa 1 (#0192, rig_lcpc2): estabilidade por passo de 30 s, 192 kHz (out/testes/20261205-113525/rig_lcpc2)

**Configuração de todos os números:**
- Quantum ES 2 em usb0 xhci0@0x1f00200000, porta 2 (posição 3, posição 1 vazia); 192 kHz, N = 24; cadeia vazia; guarda 0; modo tardio; prime=0, fila=1, tela=0.
- Carga C2 (`atraso_por=quadro`, µs por microquadro; P2: consumido = pedido ±0,3%).
- 3 aberturas (a1, a2, a3); por abertura, S1/S2 alternados, a lista 0, 0, 100, 100, 120, 120, 123, 123, 124, 0 µs/mf e aquecimento S1 descartado.
- Passos de 30 s com 147 cliques (146 em 1 passo). Traço T0–T10 de 1,2 s por passo (até 3000 blocos casados).
- Commit 823de60; RESULTADO rig_lcpc2 OK 17/17; 63 passos de tela, 60 de dados, 21 traços por abertura (vigia: prazo de 60 s em 21/21 passos).

**Rótulos (usuário, 2026-12-05):**
- 2 passos de 30 s por variante, com pausa e descarte da captura entre eles, **não** equivalem a 60 s contínuos. O nome aqui é **estabilidade por passo de 30 s**.
- p99 **exploratório**: ~147 cliques por passo, ~294 por abertura e variante, ~882 nas 3 aberturas (abaixo de 1000).
- Matriz diferente da do #0189 (8,4 s e 37 cliques por passo, 3 repetições): a comparação vale só com essa ressalva.

Classes: **[medido]**, **[reproduzido]** (igual ao #0189), **[indício]**, **[hipótese]**, **[limitação]**, **[proposta]**.

**Conclusão:**
- **[medido]** 54 de 60 passos de dados válidos. Os 6 inválidos são os do controle negativo de 124 µs/mf (3 aberturas × 2 modos).
- **[medido]** A 0, 100, 120 e 123 µs/mf, as **24 variantes são íntegras** pelo critério pré-registrado: os 2 passos de 30 s válidos, 0 perdas, 0 perdidos na entrada, erros +0, underruns +0, sequência e bit a bit OK, todos os cliques com retorno pela cadeia.
- **[reproduzido]** O teto de integridade observado continua em **123 µs/mf** (#0189: 123 com passos de 8,4 s). A 124 µs/mf há perdas nas 3 aberturas e nos 2 modos.
- **[medido]** Recuperação depois do 124, pelo critério pré-registrado (passo de carga 0 válido e cadeia p50 a ±5 µs de algum 0 inicial da mesma abertura e modo): **5 de 6**. Falhou a1 S2: 1375 µs contra 1250/1250 nos iniciais, +125 µs.
- **[medido]** Na recuperação, a fila PCM máxima do S2 foi **2375–2458 µs**, contra **109–114 µs** nos passos de 0 iniciais (~21–23×; conferido pela Lab, 91185de: o 104 era de S2 a 120), nas 3 aberturas. No S1 ficou em 125 µs (os iniciais 520–692 µs são o 1º passo de cada abertura).
  - [limitação] O máximo isolado não mostra se a fila ficou cheia ou se foi um pico no começo do passo: falta a série temporal (H-R1, abaixo).
- **[medido]** Pares S1 × S2 válidos (mesma abertura, carga e repetição; ±5 µs = igual): **27**.
  - Cadeia: S2 menor 13 (48,1%), igual 12 (44,4%), S2 maior 2 (7,4%).
  - Host [T10−T1]: S2 menor 14, igual 13, **S2 maior 0**.
  - #0189: 108 pares (S2 menor 57 = 52,8%, igual 38 = 35,2%, maior 13 = 12,0%). Matrizes diferentes.
- **[medido]** Agregação a 123 µs/mf, S2: blocos com n > 24 em **37,1–39,2%** das chamadas (6 passos), contra ≤ 0,008% de 0 a 120. Chamadas por microquadro: 1,84–1,87 de 0 a 120, **0,83** a 123, **0,056** a 124.

### Por carga e modo (passos válidos; 2 passos por abertura × 3 aberturas = 6 por célula)

Cadeia medida no aparelho, µs. "Mediana dos p50" = mediana dos 6 p50 de passo (descritivo, não é a mediana agrupada de cliques).

| carga (µs/mf) | modo | válidos | cadeia: mediana dos p50 (mín–máx) | host [T10−T1] p50 (mediana) | [T10−T8] p50 (mediana) | chamadas por microquadro (mediana) | blocos n > 24 (% das chamadas, mín–máx) | cliques |
|---|---|---|---|---|---|---|---|---|
| 0 | S1 | 6/6 | 1375 (1374–1500) | 252 | 123 | 1,00 | 0 | 882 |
| 0 | S2 | 6/6 | 1312,5 (1250–1375) | 127 | 123 | 1,86 | 0,002–0,004 | 882 |
| 100 | S1 | 6/6 | 1500 (1375–1625) | 253 | 26 | 1,00 | 0 | 882 |
| 100 | S2 | 6/6 | 1437 (1374–1500) | 252 | 150 | 1,86 | 0,001–0,004 | 882 |
| 120 | S1 | 6/6 | 1500 (1375–1750) | 377 | 123 | 1,00 | 0 | 882 |
| 120 | S2 | 6/6 | 1499,5 (1374–1626) | 252 | 124 | 1,85 | 0,001–0,008 | 882 |
| 123 | S1 | 6/6 | 1625 (1625–1875) | 502 | 123 | 1,00 | 0 | 881 |
| 123 | S2 | 6/6 | 1625,5 (1625–1750) | 502 | 201 | 0,83 | 37,1–39,2 | 882 |
| 124 | S1 | 0/3 | 9500 (9250–9500) | 17 753 | 85 | 1,00 | 0 | 316 |
| 124 | S2 | 0/3 | 11 875 (11 751–11 876) | 6627 | 124 | 0,056 | 98,0 (63+ quadros: 95,7–95,8%) | 441 |

- **[medido]** A 124: perdas S1 38 602–38 941 e S2 4998–5144 por passo, todas como perdidos na entrada. Cliques sem retorno pela cadeia: S1 18–24, S2 0. Acúmulo máximo de 8000 µs nos dois modos.
- **[medido]** A 123, o host p50 é 502 µs nos dois modos (a2 S1 r1: 627). A vantagem do S2 no host, que existe de 0 a 120 (127 contra 252 a 0 µs/mf; 252 contra 377 a 120), desaparece a 123.
- Comparação com o #0189 nas mesmas cargas (mediana dos p50 de 9 passos de 8,4 s): S1 1375/1500/1500/1750 e S2 1251/1499/1625/1625 µs a 0/100/120/123. **[reproduzido]** só no S2 a 123 (1625); os outros pontos mudam de patamar (±125 µs) entre as duas matrizes, como já mudavam entre repetições no #0189 (H6).

### Variante íntegra por abertura (critério pré-registrado: os 2 passos de 30 s válidos)

| carga (µs/mf) | S1 a1 · a2 · a3 | S2 a1 · a2 · a3 |
|---|---|---|
| 0 | íntegra · íntegra · íntegra | íntegra · íntegra · íntegra |
| 100 | íntegra · íntegra · íntegra | íntegra · íntegra · íntegra |
| 120 | íntegra · íntegra · íntegra | íntegra · íntegra · íntegra |
| 123 | íntegra · íntegra · íntegra | íntegra · íntegra · íntegra |
| 124 (controle, 1 passo) | inválido · inválido · inválido | inválido · inválido · inválido |

Pelo critério, as 24 variantes de 0–123 são candidatas a 5 min (próxima etapa do P4).

### Controle 124 e recuperação

| abertura | modo | 124 | perdas a 124 | recuperação: válido | recuperação: cadeia p50 (µs) | 0 iniciais: p50 (µs) | fila PCM máx. recuperação / iniciais (µs) | recuperação (±5 µs) |
|---|---|---|---|---|---|---|---|---|
| a1 | S1 | inválido | 38 602 | sim | 1500 | 1500, 1375 | 125 / 520, 125 | OK |
| a1 | S2 | inválido | 4998 | sim | 1375 | 1250, 1250 | 2458 / 109, 109 | **NÃO (+125)** |
| a2 | S1 | inválido | 38 941 | sim | 1375 | 1375, 1374 | 125 / 692, 125 | OK |
| a2 | S2 | inválido | 5072 | sim | 1249 | 1250, 1375 | 2375 / 109, 114 | OK |
| a3 | S1 | inválido | 38 893 | sim | 1375 | 1375, 1375 | 125 / 557, 125 | OK |
| a3 | S2 | inválido | 5144 | sim | 1375 | 1375, 1375 | 2375 / 109, 109 | OK |

### Pares S1 × S2 por abertura (S2 − S1, µs; cadeia / host; r3 = recuperação)

| abertura | 0 (r1, r2, r3) | 100 (r1, r2) | 120 (r1, r2) | 123 (r1, r2) |
|---|---|---|---|---|
| a1 | −250/−125, −125/−125, −125/0 | −124/0, −1/−1 | −250/0, +1/−124 | **+125/0**, −125/0 |
| a2 | −125/−125, +1/−125, −126/−125 | −125/−1, −125/−1 | −1/−125, −124/−125 | −125/−125, +1/0 |
| a3 | 0/−125, 0/−125, 0/−125 | **+125/0**, −251/−1 | +1/−125, −1/−125 | 0/0, 0/0 |

- No #0189, a 122–123 o S2 ficou acima na cadeia em 7 de 18 pares (S1 melhor). No #0192, a 123: **1 de 6** (a1 r1, +125 na cadeia com o host igual). **[indício]** Os pares com S1 melhor a 123 voltam, mas em menor proporção. Com 6 pares e matrizes diferentes, isso não decide.
- A 123, a mediana dos 6 p50 é praticamente igual nos dois modos (1625 contra 1625,5 µs). Isso é compatível com a H11 do #0189, mas **sem relação causal estabelecida** com a fusão.

### Hipóteses pré-registradas do #0192

- **H-I (vigia) [medido]:** o vigia usou o prazo do passo (60 s) em 21/21 passos nas 3 aberturas, com 0 `vivo_travou`. A falha de instrumento do #0191 não se repetiu.
- **H-L1 (vantagem do S2 nas cargas 0/100/120/123, por abertura) [hipótese, parcialmente sustentada]:**
  - Sustenta: no host, o S2 nunca ficou acima (0 de 24 pares fora da recuperação). Na cadeia, S2 ≤ S1 em 22 de 24 pares.
  - Contra: por abertura, a vantagem na cadeia varia. a1 tem S2 menor em 5 de 8 pares, a2 em 5 de 8, **a3 em 1 de 8** (6 iguais e 1 S2 maior). A 123, o host é igual em 5 de 6 pares.
  - Refutaria: S2 acima de S1 na maioria dos pares de uma abertura.
  - Teste: 5 min contínuos por variante (P6), por abertura, com o p50 agrupado dos cliques (`ac=1` grava os cliques brutos).
- **H-L2 (teto de 123 µs/mf íntegro na estabilidade por passo de 30 s) [medido + reproduzido]:** 12/12 passos válidos a 123 nas 3 aberturas e nos 2 modos.
  - [limitação] Vale para passos de 30 s com pausa entre eles, não para 60 s contínuos.
- **H-L3 (124 inválido e recuperação a ±5 µs) [medido]:** 124 inválido em 6 de 6. Recuperação em 5 de 6; a falha é a1 S2 (+125 µs).
  - **H-R1 [hipótese]:** depois da sobrecarga, o S2 fica com ocupação residual na fila de saída (histerese), e é por isso que a1 S2 subiu 125 µs e a fila PCM máxima ficou ~21–23× maior.
    - Sustenta: a fila PCM máx. de 2375–2458 µs nas 3 aberturas e o +125 µs em a1.
    - Contra: a2 e a3 voltaram ao p50 inicial com a mesma fila máxima. O máximo pode ser só um pico no começo do passo (H-R2).
    - Refutaria: a série temporal da fila voltar ao nível inicial nos primeiros segundos do passo.
    - Teste (rig, sem Core): fila registrada antes de cada passo (`ac=1`) e ao longo do passo; sequência sobe/desce/sobe de cargas na mesma abertura; mais de 2 passos de recuperação.
  - **H-R2 [hipótese]:** o máximo é um pico transitório no começo do passo, sem ocupação residual. Mesmo teste.

### H-ônibus: a 123 µs/mf o S2 perde o microquadro OUT seguinte (hipótese do usuário, 2026-12-05)

**Números verificados [medido]:**
- Chamadas do S2 por microquadro (chamadas × 24 / quadros processados): #0189 1,86 a 0–118, 1,85 a 120, 1,54 a 122, 0,87 a 123 e **0,08 a 124**. Os números do usuário batem. O de 124 só sai da conta com os quadros processados: o histograma tem a classe aberta "63+", que só dá um teto de ≤ 0,40.
- #0192: 1,84–1,87 a 0–120, 0,83 a 123 e 0,056 a 124.
- Blocos n > 24: #0192 ≤ 0,008% até 120, 37,1–39,2% a 123 e 98,0% a 124. #0189: 27,7–30,8% a 123 e 94,5–96,8% a 124.

**O que o traço já mede [código: `src/drivers/traco.rs`]:**
- Evento FILL (T8): o número do pacote OUT em que o quadro foi posto (`s`), quantos pacotes à frente do último concluído (`s − done`) e o MFINDEX no instante.
- Evento de conclusão do OUT (T10): pacotes concluídos (`done`) e o MFINDEX.
- O casamento é **por bloco**, não por quadro (`rig.rs`, traço): o bloco é casado com o FILL da sua posição de escrita.
- Assim, **o pacote OUT, e com ele o microquadro OUT usado por cada bloco, é observável com o traço atual**, pelo número `s` do pacote e por mf_T10 − mf_T1 (microquadros entre a captura IN e a conclusão do OUT). Isso já está nos `traco_0_NN.txt` do #0192.
- **[limitação]** Sem Core não se observa: o microquadro em que o xHCI de fato transmitiu o pacote (o MFINDEX da conclusão é lido quando a thread trata o evento, não no barramento), o quadro a quadro dentro de um bloco dividido entre pacotes, e mais de 1,2 s por passo (o anel do traço enche).

**O que os traços do #0192 mostram [medido]** (mf_T10 − mf_T1, microquadros; até 3000 blocos casados por passo, 6 passos por célula):

| carga (µs/mf) | S1 | S2 (todos os blocos) | S2 só n > 24 | S2: s − done no FILL (n ≤ 24 · n > 24) |
|---|---|---|---|---|
| 0 | 2: 100% | 1: 88,3%, 2: 11,5% | — (1 bloco) | 0: 88,3%, 1: 11,7% · — |
| 100 | 2: 82,7%, 3: 17,2% | 2: 93,7%, 3: 6,3% | — (1 bloco) | 1: 99,9% · — |
| 120 | 3: 100% | 2: 78,1%, 3: 21,7% | — (3 blocos) | 0: 45,1%, 1: 54,9% · — |
| 123 | 4: 92,8%, 5: 7,1% | **4: 99,9%** | 4: 99,8% (11 140 blocos) | 1: 100% · 0: 58,6%, 1: 41,4% |

- **[medido]** De 120 para 123, o S2 passa de 2–3 para 4 microquadros entre a captura e a conclusão do OUT. O S1 passa de 3 para 4. **A 123, os dois modos usam o mesmo microquadro OUT** (4 depois da captura), o que bate com o host p50 de 502 µs nos dois.
- **[medido]** No traço, 61,9% dos blocos casados do S2 a 123 têm n > 24. No passo inteiro, são 37–39% das chamadas. A janela do traço (1,2 s, até 3000 blocos) não é uma amostra uniforme do passo.

**Hipóteses (para a fronteira "agregação" do AutoConfig):**
- **H1 (H-ônibus) [hipótese]:** a 123 µs/mf, os 2 µs de margem nominal até 125 µs (sem descontar o resto do caminho de áudio) não bastam para o bloco do S2 entrar no pacote OUT seguinte. Os quadros chegam, mas esperam mais um microquadro OUT, e as chamadas se fundem (n > 24). Perder o ônibus não é perder passageiros: as perdas só vêm a 124.
  - Sustenta: mf_T10 − mf_T1 do S2 sobe de 2–3 para 4 microquadros entre 120 e 123; o host p50 do S2 sobe de 252 para 502 µs; as chamadas por microquadro caem de 1,85 para 0,83; os blocos n > 24 vão de ≤ 0,008% para 37–39%; as perdas só a 124.
  - Contra: o S1 também ganha 1 microquadro (3 → 4) entre 120 e 123, sem fusão nenhuma. O salto não é exclusivo do S2.
  - Refutaria: blocos n ≤ 24 e n > 24 do mesmo passo saírem no mesmo microquadro OUT relativo, ou o salto de 3 para 4 aparecer antes da fusão (ex.: a 121–122, com n > 24 ainda ≈ 0).
  - Teste (sem Core, com o traço atual): grade fina 120–123,5 µs/mf (P2 das prioridades) com o traço e `ac=1`. Por passo: distribuição de mf_T10 − mf_T1 e de `s − done` separada por n ≤ 24 e n > 24, e o instante do salto contra o início da fusão.
- **H2 (custo do driver) [hipótese]:** o que falta a 123 é o custo fixo do caminho do driver (tratamento do IN e do OUT, FILL), não a formação do bloco.
  - Sustenta: o S1 (sem fusão) também perde um microquadro.
  - Refutaria: o salto do S1 e o do S2 em cargas diferentes, com o mesmo custo do driver.
  - Teste: [T8−T7e] e [T10−T8] por bloco a 120–123,5, e o custo do tratamento da conclusão (Core: contadores, proposta já escrita).
- **H3 (fila de saída do S2 mais cheia, H-P1b) [hipótese]:** a 123, a fila de saída do S2 fica mais cheia, e o quadro espera mais um pacote.
  - Sustenta: `s − done` = 1 em 100% dos blocos n ≤ 24 do S2 a 123 (54,9% a 120); fila PCM máx. 218–250 µs a 123 contra 104–208 µs a 120.
  - Refutaria: `s − done` igual entre 120 e 123.
  - Teste: estado da fila antes de cada passo (`ac=1`) e `s − done` por bloco na grade fina.
- **H4 (outra) [hipótese]:** fase entre o início do bloco e o MFINDEX (o S2 começa logo depois do IN e o S1 espera a formação do bloco). A carga empurra o fim da escrita para depois do instante em que o xHCI busca o pacote.
  - Teste: fase_T7/fase_T8 do traço por carga e por modo.
- **Para o AutoConfig [proposta]:** a fronteira "agregação" (início da fusão n > 24, aqui entre 120 e 123) chega **antes** da fronteira de integridade (124). O ponto ótimo tem de ficar antes da saturação, com margem, e não só antes da primeira perda.

## LCPC Fase 2: P1 e P2, reanálise do #0189 sem pacote novo (2026-12-05)

Pedido: `lab/experimentos/LCPC_fase2.md`, seções P1 e P2. A P2 é obrigatória antes de interpretar a fronteira 123–124.
Não rodou nada novo: só os dados do #0189 (out/testes/20261204-222549/rig_lcpc1b, commit a80c9c8) e o código do `rig`.

Classes usadas: **[medido]** resultado medido; **[código]** lido no código; **[indício]**; **[hipótese]**; **[limitação]** limitação experimental; **[proposta]** proposta arquitetural.

Configuração: a do #0189 (Quantum ES 2 em usb0 xhci0@0x1f00200000 porta 2, 192 kHz, N = 24, cadeia vazia, guarda 0, 3 aberturas × 3 repetições, 8,4 s e 37 cliques por passo, traço de 1,2 s por passo).

**Conclusão:**
- **P2 [código + medido]:** a carga sintética é aplicada **por quadro**: em cada chamada, espera = carga × n / 24. Ela é a mesma por segundo no S1 e no S2, com ou sem fusão de blocos.
  - O consumido ([T5−T4] somado) fica a +0,2 a +0,4 µs por microquadro do pedido, nos dois modos e em todas as cargas.
  - A diferença S2 − S1 é ≤ 0,11 µs por microquadro (0,09% de 125 µs).
  - **Não há o que renormalizar.** O #0191 não precisa virar "matriz reduzida de verificação".
- **P1 [medido]:** dos 13 pares em que o S2 fica 125 µs acima na cadeia, **12 têm o degrau fora da janela do host** [T1, T10]: o host é igual (11) ou menor no S2 (1), e a parte de fora (cadeia − host) é 125–250 µs maior.
  - Só 1 tem o degrau no host: c2a, 123 µs/mf, repetição 1 (host S2 +125, parte de fora igual).
  - Na c2b, os 375 µs entre as medianas sem carga = 125 µs de espera inicial do S1 (no host) + 250 µs fora do host. O "direto" (escrita do rig → 1º retorno) também sobe 230 µs.
- **[hipótese]** A parte fora do host (saída do anel de OUT até o DAC, e ADC até o IN) muda em degraus de 125 µs entre passos da mesma abertura, nos dois modos. Os 13 pares do S1 e os 250 µs da c2b vêm desses degraus, não de algo próprio do S1.
  - Teste que decide: registrar o estado das filas antes de cada rodada, e D (microquadro de saída usado por quadro).

### P2: como a carga sintética é aplicada

**[código]** `user/src/bin/rig.rs`, `process_block`:
- espera ocupada no contador (spin, sem syscall, sem desligar interrupções), dentro da chamada da cadeia;
- com `atraso_por=quadro` (C2), cada chamada de n quadros espera `atraso × n / N` (N = 24), em ns, convertido a ticks do contador;
- truncamento: < 1 ns pela divisão e ≤ 1 tick do contador por chamada.

Consequências:
- **[código]** Por segundo, o pedido é carga × 8000 microquadros/s nos dois modos, qualquer que seja o tamanho dos blocos.
- **[código]** Um bloco fundido de 48 quadros espera 2 × carga numa chamada só. O custo instantâneo da chamada dobra (o p99,9 do custo do S2 a 123 µs/mf é 246 µs), mas a soma por segundo não muda.
- **[código]** Fora do spin, cada chamada tem um custo fixo (laço, leitura da captura, escrita, contadores). O S2 faz mais chamadas por segundo até 122 µs/mf e menos a 123; esse custo não é igual entre os modos.

**[medido] Pedido × consumido** (mediana dos 9 passos válidos por carga e modo; janela do traço de 1,2 s por passo):

| carga (µs/mf) | modo | execuções/s | pedido (µs/s) | consumido [T5−T4] (µs/s) | consumido por microquadro (µs) | excedente por execução (µs) | ocupação [T7e−T3] (% do tempo) | custo fora da espera por microquadro (µs) |
|---|---|---|---|---|---|---|---|---|
| 0 | S1 | 8000 | 0 | 1950 | 0,24 | 0,24 | 0,9 | 0,90 |
| 0 | S2 | 14514 | 0 | 2598 | 0,32 | 0,18 | 1,1 | 1,11 |
| 60 | S1 | 8000 | 479976 | 482227 | 60,28 | 0,28 | 49,0 | 0,96 |
| 60 | S2 | 14742 | 480069 | 483171 | 60,39 | 0,21 | 49,3 | 1,25 |
| 100 | S1 | 8000 | 799962 | 802114 | 100,27 | 0,27 | 81,0 | 0,97 |
| 100 | S2 | 14591 | 800012 | 803100 | 100,38 | 0,21 | 81,3 | 1,22 |
| 120 | S1 | 8000 | 959954 | 962136 | 120,27 | 0,27 | 96,9 | 0,91 |
| 120 | S2 | 14709 | 959978 | 963010 | 120,38 | 0,20 | 97,3 | 1,20 |
| 122 | S1 | 8000 | 975951 | 978167 | 122,28 | 0,28 | 98,5 | 0,91 |
| 122 | S2 | 11618 | 975971 | 978608 | 122,33 | 0,23 | 98,7 | 1,05 |
| 123 | S1 | 8000 | 983950 | 986191 | 123,28 | 0,28 | 99,3 | 0,91 |
| 123 | S2 | 6128 | 983971 | 985971 | 123,25 | 0,33 | 99,3 | 0,83 |

- As cargas 20, 40, 80, 110, 115 e 118 seguem o mesmo padrão (script: `scripts/lcpc189/p2.py`).
- Quadros por segundo: 191990–192028 nos dois modos (taxa nominal).
- **[medido]** A 123 µs/mf, a ocupação [T7e−T3] é 99,3% nos dois modos. O S2 roda 6128 execuções/s contra 8000 do S1, e o custo fora da espera por microquadro fica menor no S2 (0,83 × 0,91 µs).
- **[hipótese]** Até 122 µs/mf o S2 paga ~0,3 µs por microquadro a mais de custo fixo (≈1,8 chamada por microquadro). A 123 µs/mf, a fusão reduz esse custo abaixo do S1. Isso não muda o teto: os dois param a 124.
  - Refutaria: um S2 sem fusão (limitado) com teto diferente. Esse teste não está liberado (P3: não limitar blocos antes de entender).
- **[limitação]**
  - Os tempos do traço são inteiros em µs. Excedentes abaixo de 0,5 µs por execução têm erro de arredondamento comparável ao valor.
  - A ocupação [T7e−T3] não inclui o laço fora do bloco (espera da captura, leitura); não há contador de ocioso do núcleo.
  - O custo do próprio gerador está no "excedente por execução" (0,2–0,3 µs, junto com a cadeia vazia).

### P1: os 13 pares favoráveis ao S1

**[medido]** Por par (S1 | S2): cadeia p50, host [T10−T1] p50, parte de fora = cadeia − host, espera do bloco [T3−T2], [T10−T8], fila do anel de saída (média durante o passo), fusão no traço (n > 24), e quem rodou primeiro. Todos os 26 passos são válidos (integridade OK).

| abertura | carga (µs/mf) | rep. | 1º a rodar | cadeia (µs) | host (µs) | fora do host (µs) | [T10−T8] (µs) | anel médio (µs) | n > 24 no traço |
|---|---|---|---|---|---|---|---|---|---|
| c2a | 0 | 3 | S1 | 1374 \| 1500 | 252 \| 252 | 1122 \| 1248 | 123 \| 248 | 147 \| 199 | 0 \| 0% |
| c2a | 100 | 3 | S2 | 1375 \| 1500 | 253 \| 253 | 1122 \| 1247 | 26 \| 201 | 145 \| 181 | 0 \| 0% |
| c2a | 120 | 1 | S2 | 1500 \| 1625 | 377 \| 378 | 1123 \| 1247 | 123 \| 248 | 153 \| 212 | 0 \| 0% |
| c2a | 120 | 2 | S1 | 1500 \| 1625 | 377 \| 378 | 1123 \| 1247 | 123 \| 248 | 155 \| 222 | 0 \| 0% |
| c2a | 122 | 3 | S1 | 1500 \| 1625 | 377 \| 253 | 1123 \| 1372 | 123 \| 164 | 192 \| 208 | 0 \| 0% |
| c2a | 123 | 1 | S2 | 1750 \| 1874 | 503 \| 627 | 1247 \| 1247 | 123 \| 248 | 188 \| 227 | 0 \| 56,7% |
| c2b | 100 | 3 | S2 | 1625 \| 1749 | 253 \| 253 | 1372 \| 1496 | 26 \| 177 | 143 \| 186 | 0 \| 0% |
| c2b | 122 | 1 | S1 | 1750 \| 1875 | 377 \| 378 | 1373 \| 1497 | 123 \| 248 | 175 \| 212 | 0 \| 0% |
| c2b | 123 | 2 | S1 | 1750 \| 1875 | 502 \| 502 | 1248 \| 1373 | 123 \| 222 | 153 \| 215 | 0 \| 57,1% |
| c2c | 100 | 3 | S2 | 1375 \| 1499 | 253 \| 252 | 1122 \| 1247 | 26 \| 150 | 144 \| 173 | 0 \| 0% |
| c2c | 122 | 1 | S1 | 1499 \| 1624 | 378 \| 377 | 1121 \| 1247 | 123 \| 248 | 190 \| 229 | 0 \| 0% |
| c2c | 122 | 2 | S2 | 1375 \| 1500 | 377 \| 377 | 998 \| 1123 | 123 \| 248 | 179 \| 221 | 0 \| 0% |
| c2c | 122 | 3 | S1 | 1375 \| 1500 | 377 \| 253 | 998 \| 1247 | 123 \| 124 | 153 \| 186 | 0 \| 0% |

**Concentração [medido]:**
- **por carga:** 0 (1), 100 (3), 120 (2), 122 (5), 123 (2). Nenhum de 20 a 80 µs/mf nem a 110–118.
- **por abertura:** c2a 6, c2b 3, c2c 4.
- **por repetição:** 1ª 4, 2ª 3, 3ª 6.
- **ordem:** o S1 rodou primeiro em 7 e o S2 em 6, sem concentração.
- **saturação e fusão:** só os 2 pares a 123 têm fusão. Os outros 11 não têm bloco com n > 24.
- **onde está o degrau:**
  - host igual e fora +125 µs: 10;
  - host do S2 −125 e fora +250: 2 (c2a 122 r3, c2c 122 r3);
  - host do S2 +125 e fora igual: 1 (c2a 123 r1).
  - O "direto" do S2 também fica 125–260 µs acima nesses pares.
- **fila do anel de saída:** maior no S2 em todos os 13 (média 173–229 µs, contra 143–192 µs no S1). Nos passos do S2 até 100 µs/mf, a fila do anel separa os dois estados do host: host 127 µs com anel médio 117 µs (N = 17); host 252 µs com anel médio 180 µs (N = 41).
- **parte de fora entre passos consecutivos:** varia em degraus de 125 µs, nos dois modos e em todas as aberturas (c2a 1125↔1250; c2b 1250↔1500; c2c 1000↔1250). Por isso o empate ou a vantagem de um par depende do degrau em que cada passo caiu.

**A diferença de 375 µs na c2b** (carga 0; medianas S1 1750 e S2 1375):

| modo | rep. | cadeia (µs) | direto (µs) | host (µs) | fora do host (µs) | [T3−T2] (µs) | anel médio (µs) |
|---|---|---|---|---|---|---|---|
| S1 | 1 | 1625 | 1544 | 252 | 1373 | 125 | 151 |
| S1 | 2 | 1750 | 1575 | 252 | 1498 | 125 | 174 |
| S1 | 3 | 1750 | 1604 | 252 | 1498 | 125 | 201 |
| S2 | 1 | 1375 | 1342 | 127 | 1248 | 0 | 123 |
| S2 | 2 | 1375 | 1345 | 127 | 1248 | 0 | 120 |
| S2 | 3 | 1624 | 1596 | 252 | 1372 | 0 | 211 |

- **[medido]** No par da 2ª repetição (−375 µs): 125 µs vêm do host (a espera inicial do S1). Os outros 250 µs ficam fora do host (1498 × 1248) e aparecem também no direto (1575 × 1345).
- **[medido]** Nas aberturas c2a e c2c, a parte de fora sem carga é 1122–1248 µs. Na c2b, é 1248–1498 µs: um nível de abertura cerca de 125 µs acima, com degraus por passo por cima.

**Hipóteses (P1):**
- **H-P1a [hipótese]:** a parte fora do host (do fim do OUT ao DAC, e do ADC ao IN) tem um nível sorteado na abertura e degraus de 125 µs entre passos. Os 13 pares e os 250 µs da c2b são esses degraus, não uma desvantagem do S2 no host.
  - Sustenta: em 12 de 13 pares o degrau está fora do host; a parte de fora muda entre passos consecutivos do mesmo modo (c2b S1: 1373 → 1498).
  - Refutaria: com o estado das filas registrado antes de cada passo, degraus fora do host sem nenhuma mudança de estado da fila de saída.
  - Teste que decide: P4 com o estado das filas antes de cada rodada (precisa de instrumento) e D (microquadro de saída por quadro).
- **H-P1b [hipótese]:** no S2, uma fila de saída mais cheia no começo do passo (anel ~180 µs contra ~117 µs) faz o quadro esperar mais um pacote OUT ([T10−T8] 248 contra 123 µs). Sem dreno entre passos, esse estado persiste.
  - Sustenta: host 252 × 127 µs separado pela média do anel (N = 41 e 17).
  - Refutaria: o anel medido antes do passo igual nos dois estados.
  - Teste: o mesmo de H-P1a. É mudança de instrumento no `rig`, não no Core.
- **[limitação]** "Fora do host" junta medianas de amostras diferentes (cliques em 8,4 s × blocos do traço em 1,2 s) e inclui conversores, buffers da interface e transporte, sem separá-los. A fase no microquadro (fase_T8) não mostrou padrão nos 13 pares (5–38 µs nos dois modos).

**O que não foi medido:**
- estado das filas antes de cada passo;
- tamanho e limites dos pacotes IN e OUT por bloco;
- ocioso do núcleo;
- microquadro de saída por quadro (D).

## LCPC fase 1 completa (#0189, rig_lcpc1b): S1 × S2 sob o mesmo orçamento absoluto, 192 kHz (out/testes/20261204-222549/rig_lcpc1b)

Reexecução completa do #0184, que fica registrado mais abaixo como dado parcial. Texto do pedido: `lab/experimentos/LCPC_reexecucao_0184.md`.
As respostas às 10 questões da seção 11 estão em [ORCAMENTO_TEMPORAL_DSP.md](ORCAMENTO_TEMPORAL_DSP.md).

**Conclusão (dado primeiro, leitura como hipótese):**
- **Dado: o S2 não espera para começar o bloco; o S1 espera 1 microquadro.** [T3−T2] p50 = 0 µs em 114 de 114 passos válidos do S2 e 125–126 µs em 113 de 113 do S1.
- **Dado: na cadeia medida, o S2 fica abaixo ou igual ao S1 na maioria dos pares, mas não em todos.** Nos 108 pares válidos (mesma abertura, carga e repetição):
  - S2 abaixo em 57 (−125 µs em 42, −250 µs em 14, −375 µs em 1);
  - igual em 38;
  - acima em 13 (+125 µs).
  - Mediana S2 − S1 = −125 µs; média −69 µs.
- **Dado: o teto de carga é o mesmo nos dois modos.** O último ponto válido é 123 µs/mf nas 3 aberturas, nos dois modos. A 124 µs/mf os dois perdem quadros (S1 0,59%, S2 0,01%).
- **Veredito pré-registrado (regra: cada um dos 3 passos válido e com p50 ≤ L + 5 µs):** S2 dominante nos limites 1250, 1375, 1500, 1625 e 2000 µs. **Indeciso em 1750 µs:** na c2a, S1 123 contra S2 122 µs/mf, 1 ponto da grade. Pela mediana dos 3 passos (leitura alternativa, ver as correções abaixo), 1750 µs vira empate (S2 ≥ S1).
- **Leitura (hipótese H1′, abaixo):** o S2 tira a espera inicial sempre. Ela chega à latência total em cerca de metade dos pares. Na outra metade, o quadro do S2 espera o mesmo pacote OUT que o S1 usaria.
  - O ganho de orçamento só aparece nos limites apertados, onde o S1 muda de patamar antes.
  - No teto (123 µs/mf) não há ganho.

**Correções de 2026-12-05 (pedido do usuário, antes de o AutoConfig usar este relatório):**
1. **48 + 59 = 107, não 108** (classe: resultado medido; erro de apresentação). São dois critérios diferentes:
   - **cadeia** (clique medido no aparelho): S2 menor em 57, igual em 38, maior em 13 = 108;
   - **host** ([T10−T1] p50, inferido pelo traço): S1 maior em 48, igual em 59, **S2 maior em 1** = 108.
   - A célula que faltava: c2a, 123 µs/mf, repetição 1. Host S1 503 × S2 627 µs; cadeia S1 1750 × S2 1874 µs.
   - O cruzamento dos dois critérios está na tabela "cadeia × host" da seção de pares.
2. **Fusão separada do pacote natural N+1** (classe: resultado medido + limitação experimental). Ver a tabela de blocos.
   - O traço não registra o tamanho nem o limite de cada pacote IN.
   - O S2 executa blocos menores que 24 (92% sem carga), então uma chamada não coincide com um pacote.
   - Separação possível:
     - n = 25: ambíguo (pacote natural de 25 quadros, ou dois pedaços);
     - n ≥ 26: abrange ≥ 2 pacotes IN, supondo pacote IN ≤ 25 quadros. A suposição se apoia no S2 sem carga: n máximo 25 em 1,12 milhão de blocos;
     - n ≥ 48: ≥ 2 microquadros de áudio inteiros.
3. **Critério do limite de 1250 µs no S2 da c2a** (classe: limitação experimental, regra ambígua nos textos).
   - A regra pré-registrada no `teste.sh` é "os 3 passos válidos e **cada** p50 ≤ L + 5 µs" (inclusiva, com +5 µs de tolerância; usa p50, não máximo).
   - Valor que decidiu: c2a, S2, carga 0, repetição 3, p50 = 1500 µs (as outras duas: 1250 e 1250).
   - O texto de leitura (ORCAMENTO, "na mediana dos 3 passos") e o rótulo "mediana" das tabelas contradizem essa regra. As tabelas seguem a regra pré-registrada.
   - Pela mediana, a c2a S2 atende 1250 µs com carga 0: mediana exatamente 1250 = **limite exato**.
   - As 12 células em que as duas regras diferem estão listadas na seção por abertura.
4. **p99 com 37 cliques por passo é EXPLORATÓRIO** (classe: limitação experimental). O p99 de 37 cliques é o próprio máximo.
   - N mínimo para o percentil não ser o máximo: p99 com N ≥ 100; p99,9 com N ≥ 1000.
   - Para uma estimativa estável (~10 observações na cauda): p99 com N ≥ 1000; p99,9 com N ≥ 10 000.
5. **Integridade por pacote: ainda NÃO instrumentada** (classe: limitação experimental). Não há contadores de pacotes IN esperados × recebidos × submetidos ao OUT, nem de duplicados ou inseridos.
   - Ausência de cliques perdidos e sequência/bit a bit OK não bastam para escolher configuração.
   - A instrumentação entra no desenho do AutoConfig.

**O que rodou:**
- Pacote #0189, commit a80c9c8, 2026-12-04.
- Roteiro `rig_lcpc1b`: 287 passos de tela planejados, 287 executados.
- Passos de dados: 282 planejados = 3 aberturas × 15 cargas × 3 repetições × 2 modos + C1 (6 cargas × 2 modos). Executados 282.
- Traços colhidos: 91, 91 e 91 nas aberturas C2 e 13 na C1. Conferência do rig: `conta=91/91/45` e `conta=13/13/6`, `tracos=91` e `tracos=13`.
- Faltou: nada. A Lab conferiu em separado (`lab/data/derived/rel_lcpc1b_rig_lcpc1b/resultado.json`: estado COMPLETO, faltam [], inesperados []).

**Configuração (vale para todas as tabelas desta seção):**
- Quantum ES 2 em usb0 xhci0@0x1f00200000, porta 2 (posição 3 com a posição 1 vazia);
- 192 kHz, N = 24, cadeia vazia, guarda 0, modo tardio, prime=0, fila=1, tela=0;
- 8,4 s e ~37 cliques por passo;
- S1 e S2 alternados em cada carga, aquecimento S1 descartado;
- C2: espera de carga × n/24 µs em cada chamada de n quadros. Cargas 0, 20, 40, 60, 80, 100, 110, 115, 118, 120, 122, 123, 124, 125 e 126 µs/mf, na ordem subindo, descendo, subindo (3 repetições na mesma abertura);
- C1: espera fixa por chamada (0, 20, 40, 60, 120 e 124 µs), 1 abertura, 1 passo por ponto;
- passo válido = 0 perdas, 0 perdidos na entrada, 0 erros, 0 underruns, sequência OK, bit a bit OK, 0 cliques sem retorno pela cadeia, 0 recusados.

### Integridade

| faixa C2 (µs/mf) | passos | válidos | perdas S1 por passo (quadros, %) | perdas S2 por passo (quadros, %) |
|---|---|---|---|---|
| 0–123 | 216 (3 aberturas × 12 cargas × 3 rep. × 2 modos) | 216 | 0 | 0 |
| 124 | 18 | 0 | 9085–9180 (0,59%) | 147–173 (0,01%) |
| 125 | 18 | 0 | ~21300 (1,39%) | ~12200 (0,79%) |
| 126 | 18 | 0 | ~33200 (2,16%) | ~24200 (1,57%) |

- Nos passos inválidos, a sequência falha e o bit a bit dá OK: os quadros que saem estão certos, mas faltam quadros.
- Cliques por passo: 37 em todos os passos válidos e 21–37 nos inválidos. O S1 tem 1–8 cliques sem retorno pela cadeia a 124–126 µs/mf.
- Contas fechadas em todos os 282 passos: recebidos − processados − na fila = 0 e processados − escritos = 0.
- Violação do microquadro: 0 em todos os passos válidos. O S1 teve 1–2 a 124 µs/mf (c2b, c2c).
- Violação de chamada curta (critério antigo, n < N): 0–3 por passo no S2, entre 115 e 122 µs/mf. Não houve perda nesses passos.
- C1 (1 abertura, 1 passo por ponto): o S1 é válido até 120 µs e perde 9133 quadros a 124 µs. O S2 é válido a 124 µs, o topo da grade.

**Limitações declaradas:**
- **LATE_JUMPS = 0 nos 282 passos, mas o contador é vazio por construção com guarda 0 (P4):** não prova ausência de atraso. O contador que conta (LATE_DONE) só sai no diag do kernel.
- Fila mínima do tardio: 0 pacotes em cerca de 1 de cada 2 passos.
- A sequência e o bit a bit cobrem a saída da cadeia. Não há contagem de duplicação ou inserção por pacote nem de amostras em fila no fim do passo. Ausência de cliques perdidos não prova integridade integral.
- **p99 EXPLORATÓRIO = máximo por passo:** com 37 cliques por passo, o p99 do passo é o próprio máximo (p99 só vale como indicador com N ≥ 100; p99,9 com N ≥ 1000). O p99 dos 3 passos juntos (N = 111) não sai dos resumos. Ele fica entre o 2º maior e o maior dos 3 máximos.
- [T3−T2], [T10−T1] e as fases do microquadro são inferidos pelo traço do host. Não são latência medida na ponta; a cadeia é.

### Curvas por carga (C2, 3 aberturas × 3 repetições = 9 passos por modo e carga)

Cadeia medida no aparelho, µs. p50 = mediana das 9 p50 de passo. p99 (EXPLORATÓRIO: 37 cliques por passo, é o próprio máximo) e máx = o maior entre os 9 passos. Jitter = pior jitter dentro do patamar. LATE_JUMPS = 0 em todos (vazio por construção).

| carga (µs/mf) | S1 p50 | S1 p99 (expl.) | S1 máx | S1 jitter | S2 p50 | S2 p99 (expl.) | S2 máx | S2 jitter | válidos S1 · S2 |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1375 | 1876 | 1876 | 6 | 1251 | 1750 | 1750 | 3 | 9/9 · 9/9 |
| 20 | 1499 | 1751 | 1751 | 2 | 1375 | 1750 | 1750 | 2 | 9/9 · 9/9 |
| 40 | 1500 | 1750 | 1750 | 2 | 1375 | 1626 | 1626 | 4 | 9/9 · 9/9 |
| 60 | 1499 | 1750 | 1750 | 5 | 1375 | 1625 | 1625 | 3 | 9/9 · 9/9 |
| 80 | 1499 | 1875 | 1875 | 2 | 1375 | 1750 | 1750 | 5 | 9/9 · 9/9 |
| 100 | 1500 | 1875 | 1875 | 5 | 1499 | 1751 | 1751 | 2 | 9/9 · 9/9 |
| 110 | 1624 | 1876 | 1876 | 2 | 1624 | 1751 | 1751 | 3 | 9/9 · 9/9 |
| 115 | 1625 | 1875 | 1875 | 2 | 1499 | 1751 | 1751 | 3 | 9/9 · 9/9 |
| 118 | 1625 | 1875 | 1875 | 2 | 1501 | 1876 | 1876 | 3 | 9/9 · 9/9 |
| 120 | 1500 | 2000 | 2000 | 2 | 1625 | 1876 | 1876 | 3 | 9/9 · 9/9 |
| 122 | 1625 | 1876 | 1876 | 2 | 1625 | 2000 | 2000 | 4 | 9/9 · 9/9 |
| 123 | 1750 | 2000 | 2000 | 2 | 1625 | 2000 | 2000 | 4 | 9/9 · 9/9 |
| 124 | 9376 | 9626 | 9626 | 4 | 9125 | 12250 | 12250 | 5 | 0/9 · 0/9 |
| 125 | 9500 | 10002 | 10002 | 6 | 12001 | 12376 | 12376 | 8 | 0/9 · 0/9 |
| 126 | 9625 | 10000 | 10000 | 6 | 12125 | 12501 | 12501 | 7 | 0/9 · 0/9 |

**Host: [T10−T1] p50 por passo** (mesmos 9 passos; contagem por patamar, µs):

| carga (µs/mf) | S1 | S2 |
|---|---|---|
| 0 | 250×9 | 125×7, 250×2 |
| 20 | 250×9 | 125×3, 250×6 |
| 40 | 250×9 | 125×2, 250×7 |
| 60 | 250×9 | 125×2, 250×7 |
| 80 | 250×9 | 250×9 |
| 100 | 250×9 | 250×9 |
| 110 | 375×9 | 250×7, 375×2 |
| 115 | 375×9 | 250×8, 375×1 |
| 118 | 375×9 | 250×7, 375×2 |
| 120 | 375×9 | 250×7, 375×2 |
| 122 | 375×9 | 250×5, 375×4 |
| 123 | 500×9 | 500×8, 625×1 |

- A curva não é monótona nos dois modos: S1 a 120 tem mediana 1500, abaixo da de 118 (1625). Os patamares mudam entre repetições (ver H6).
- A 124–126 µs/mf os dois modos acumulam fila (cadeia 9–12,5 ms) e perdem quadros.

### Por abertura (indicadores da seção 8)

Cada célula: maior carga C2 (µs/mf) em que os 3 passos são válidos e **cada um** atende o critério (regra pré-registrada), para todas as cargas menores também (envelope). Tolerância +5 µs, limite inclusivo. "—" = não atendido nem na carga 0 (diferente de orçamento 0). Formato S1/S2.

| indicador | c2a | c2b | c2c |
|---|---|---|---|
| latência sem carga, cadeia p50 dos 3 passos (µs), S1 | 1375 / 1499 / 1374 | 1625 / 1750 / 1750 | 1375 / 1375 / 1374 |
| latência sem carga, cadeia p50 dos 3 passos (µs), S2 | 1250 / 1250 / 1500 | 1375 / 1375 / 1624 | 1251 / 1250 / 1125 |
| espera inicial [T3−T2] p50 (µs), S1/S2 | 125/0 | 125/0 | 125/0 |
| p50 ≤ 1250 µs | —/— | —/— | —/0 |
| p50 ≤ 1375 µs (L1) | —/— | —/— | 0/80 |
| p50 ≤ 1500 µs (L2) | 100/100 | —/— | 100/120 |
| p50 ≤ 1625 µs (L3) | 122/122 | —/80 | 123/123 |
| p50 ≤ 1750 µs (L4) | 123/122 | 100/120 | 123/123 |
| p50 ≤ 2000 µs | 123/123 | 123/123 | 123/123 |
| todas as observações ≤ 1500 µs | —/40 | —/— | 20/118 |
| todas as observações ≤ 1625 µs | 100/118 | —/— | 122/120 |
| todas as observações ≤ 1750 µs | 122/122 | —/115 | 123/123 |
| sem perdas, underruns nem violação do microquadro | 123/123 | 123/123 | 123/123 |
| sem violação de chamada curta (critério antigo) | 123/123 | 123/115 | 123/110 |

- **C1** (1 abertura, 1 passo por ponto, cargas em µs de espera por chamada): latência sem carga S1 1499, S2 1500 µs. p50 ≤ 1500: S1 40, S2 60. p50 ≤ 1625: S1 120, S2 120. Sem perdas: S1 120, S2 ≥ 124 (topo da grade, limite inferior). A Lab converte para µs/mf pelas chamadas por microquadro (S2: 110,4 e 122,7).
- **Regra dos 3 passos × mediana dos 3 passos** (p50 ≤ L + 5 µs). As 12 células que mudam (S1/S2; regra pré-registrada → mediana):
  - 1250 µs: c2a S2 — → 0 (limite exato: mediana 1250);
  - 1375 µs: c2a S1 — → 0; c2a S2 — → 80; c2b S2 — → 0; c2c S2 80 → 120;
  - 1500 µs: c2b S2 — → 20; c2c S1 100 → 110; c2c S2 120 → 122;
  - 1625 µs: c2a S2 122 → 123;
  - 1750 µs: c2a S2 122 → 123; c2b S1 100 → 122; c2b S2 120 → 122.
  - Pela mediana, o veredito em 1750 µs passa de indeciso para S2 ≥ S1 nas 3 aberturas. Nos outros limites, não muda.
- **p99 agrupado:** N insuficiente nos resumos (ver limitações). A Lab também marca "N insuficiente".
- **Cruzamento com a Lab:** as capacidades por limite (mediana e todas as observações), H5, H6 e os vereditos batem com `lab/data/derived/rel_lcpc1b_rig_lcpc1b/resultado.json`. A Lab não lista 1625 µs nos vereditos (variantes A e B usam 1250/1375/1500/1750/2000).

### Pares S1 × S2 (108 pares válidos, cargas 0–123 µs/mf)

| faixa (µs/mf) | pares | host [T10−T1] S1 − S2 = +125 µs | cadeia S2 − S1 (µs: pares) |
|---|---|---|---|
| 0–40 | 27 | 12 | −375: 1, −250: 5, −125: 14, 0: 6, +125: 1 |
| 60–100 | 27 | 2 | −250: 3, −125: 8, 0: 13, +125: 3 |
| 110–120 | 36 | 29 | −250: 6, −125: 16, 0: 12, +125: 2 |
| 122–123 | 18 | 5 (e −125 em 1) | −125: 4, 0: 7, +125: 7 |
| **todas** | **108** | **48 (igual em 59; S2 maior em 1: c2a 123 r1)** | **−375: 1, −250: 14, −125: 42, 0: 38, +125: 13** |

**Cadeia × host nos 108 pares** (S2 − S1, µs; os dois critérios não são o mesmo):

| cadeia S2 − S1 | host −125 | host 0 | host +125 | total |
|---|---|---|---|---|
| −375 | 1 | 0 | 0 | 1 |
| −250 | 10 | 4 | 0 | 14 |
| −125 | 21 | 21 | 0 | 42 |
| 0 | 14 | 24 | 0 | 38 |
| +125 | 2 | 10 | 1 | 13 |
| **total** | **48** | **59** | **1** | **108** |

| abertura | pares | host S1 − S2 = +125 µs | cadeia S2 − S1 (µs: pares) |
|---|---|---|---|
| c2a | 36 | 17 | −250: 2, −125: 13, 0: 15, +125: 6 |
| c2b | 36 | 14 | −375: 1, −250: 4, −125: 15, 0: 13, +125: 3 |
| c2c | 36 | 17 | −250: 8, −125: 14, 0: 10, +125: 4 |

### Para onde vai a espera do S1 (empates)

- **Host igual ([T10−T1] S1 = S2): 59 de 108 pares.**
  - [T10−T8] do S2 fica +125 µs em 58 (+250 em 1).
  - [T8−T7e] fica igual em 57.
  - Por faixa: 0–40: 15 de 27; 60–100: 25 de 27; 110–120: 7 de 36; 122–123: 12 de 18.
- **Empates na cadeia: 38 pares.** Decomposição:
  - 24: host igual, e o [T10−T8] do S2 +125 µs;
  - 7: host do S1 +125 µs, e o [T10−T8] igual;
  - 7: host do S1 +125 µs, e o [T10−T8] do S2 +125 µs.
  - Por faixa: 0–40: 6; 60–100: 13; 110–120: 12; 122–123: 7.
- **#0184 (12 empates no host):** mesmo desenho. O S2 ganha 125 µs no [T3−T2] e os perde no [T10−T8], com o [T8−T7e] igual.

### Fronteira 110–126 µs/mf

- Primeira carga inválida: 124 nas 3 aberturas e nos 2 modos. Último ponto válido: 123.
- Jitter dentro do patamar nos passos válidos da fronteira: 1–4 µs.
- Acúmulo máximo na entrada:
  - S1: até 250 µs de 110 a 122, 369 µs a 123;
  - S2: 218–255 µs;
  - a 124: ~8000 µs (S1 e S2).
- Fila do anel de saída: máximo 250 µs em todos os passos válidos.
- **Custo efetivo consumido por chamada** (medido pelo rig):
  - p99,9 ≈ carga + 0,2 µs nos dois modos até 122 µs/mf;
  - máximo do S2 cresce com o tamanho do bloco (até ~225 µs a 120);
  - S2 a 123: p99,9 = 246 µs (blocos fundidos).
- **Blocos do S2** (quadros por chamada, soma das 9 por carga):

| carga (µs/mf) | chamadas por microquadro | n < 24 | n = 24 | n = 25 (ambíguo: pacote natural ou 2 pedaços) | n 26–47 (≥ 2 pacotes IN) | n = 48 (2 microquadros inteiros) | n ≥ 49 | n máx. |
|---|---|---|---|---|---|---|---|---|
| 0 | 1,86 | 92,45% | 7,54% | 0,003% (34 blocos) | 0% | 0% | 0% | 25 |
| 100 | 1,86 | 92,65% | 7,35% | 0,003% | 0,002% | 0% | 0% | 42 |
| 120 | 1,85 | 91,64% | 8,35% | 0,003% | 0,004% | 0% | 0% | 45 |
| 122 | 1,54 | 70,35% | 29,65% | 0,005% | 0,005% | 0% | 0% | 43 |
| 123 | 0,87 | 0,63% | 70,55% | 0,91% | 26,39% | 1,53% | 0,001% | 49 |

- No S1, n = 24 em 100% das chamadas em todas as cargas.
- Fusão efetiva (≥ 2 pacotes IN) a 123 µs/mf: 27,9% (n ≥ 26). O "28,8% com n > 24" de antes somava os 0,91% ambíguos de n = 25.
- Limitação: o traço não registra o tamanho dos pacotes IN. A separação supõe pacote IN ≤ 25 quadros.

- A 124 µs/mf, o host do S2 fica em 6250 µs e a cadeia em ~9000 µs.

### Hipóteses

- **H1′ (latência total): o S2 tira a espera inicial sempre, mas ela só chega ao total quando o bloco do S2 cabe num pacote OUT anterior.**
  - Sustenta: [T3−T2] 0 contra 125 µs em todos os passos. Host S1 +125 µs em 48 de 108 pares. Nos 59 pares com host igual, o [T10−T8] do S2 fica +125 µs (58 de 59).
  - Refutaria: pares com host igual em que o [T10−T8] também é igual (a espera sumiria sem rastro). Houve 1 de 59 (+250).
  - Teste que decide: D (microquadro de saída usado × pretendido, por quadro).
- **H2 (orçamento): com o mesmo limite, o S2 sustenta carga maior ou igual à do S1.**
  - Sustenta: S2 ≥ S1 nas 3 aberturas em 1250, 1375, 1500, 1625 e 2000 µs.
  - Contra: c2a a 1750 µs (S1 123, S2 122). É 1 ponto da grade, dentro da tolerância do pré-registro ("indeciso").
  - Refutaria: S1 > S2 nas 3 aberturas por mais de 1 ponto da grade em algum limite. Não aconteceu.
  - Teste: grade fina 120–123 com mais repetições; p99 com N ≥ 100 por ponto.
- **H5 (teto comum): o teto é o próprio microquadro (125 µs de áudio por 125 µs de CPU), não o modo.** Pré-registro: sustentada.
  - Sustenta: último ponto válido 123 µs/mf nos 6 cenários, dentro de 120–124.
  - Refutaria: um modo válido a 124–126 com o outro inválido nas 3 aberturas.
- **H6 (patamar sorteado): o patamar da cadeia muda entre repetições da mesma carga, abertura e modo.** Pré-registro (≥ 20% dos pontos com carga ≤ 100): sustentada.
  - Sustenta: patamares diferentes em 15 de 18 pontos no S1 (83%) e 16 de 18 no S2 (89%). A Lab dá 31 de 36 (86%).
  - Teste que decide a origem (host ou xHCI): H9 (10 aberturas) e D. Só com liberação.
- **H10 (carga média): sob 60–100 µs/mf, o S2 perde na saída o microquadro que ganhou na entrada.**
  - Sustenta: host igual em 25 de 27 pares nessa faixa.
  - Contra: na faixa 0–40 também ocorre (15 de 27). A dependência da carga existe, mas não é exclusiva.
  - Refutaria: frequência de host igual sem relação com a carga. Não é o que se vê: 110–120 tem 7 de 36.
- **H11 (nova, fronteira): a 123 µs/mf, o S2 funde blocos (n até 49) e perde a vantagem de latência.**
  - Sustenta: n > 24 em 28,8% dos blocos (fusão efetiva, n ≥ 26: 27,9%); host 500 µs em 8 de 9 passos, igual ao S1; cadeia S2 − S1 = +125 µs em 7 de 18 pares a 122–123.
  - A 123 µs/mf, a fração com n > 24 fica entre 27,7% e 30,8% em todos os 9 passos. A tabela por passo é da Lab: `lab/data/derived/blocos_0189_rig_lcpc1b.csv`, e bate com estes números.
  - Contra (Lab): o único passo do S2 com host 627 µs (c2a r1) tem 27,9% de fusão, a mesma faixa dos passos com 502 µs. A fusão sozinha não explica o patamar do host.
  - Refutaria: um passo a 123 µs/mf com n > 24 abaixo de 5% e host 502 µs.
  - Teste: grade fina 122,0–123,5 µs/mf, mais passos a 123, com o n de cada chamada no traço do host.

**Siglas:**
- S1 = bloco fixo de 24 quadros; S2 = bloco variável.
- C1 = espera fixa por chamada; C2 = espera proporcional (µs por microquadro, µs/mf).
- L0..L4 = limites absolutos de latência 1250/1375/1500/1625/1750 µs.
- [T3−T2] = espera do bloco; [T8−T7e] = escrita → quadro posto no OUT; [T10−T8] = posto → conclusão do OUT; [T10−T1] = caminho no host.
- LATE_JUMPS = pulos da janela do modo tardio; LATE_DONE = conclusões tardias (diag do kernel).

**O que não foi medido:**
- microquadro de saída por quadro (D);
- p99/p99,9 agrupado (precisa dos cliques brutos ou ≥ 1000 cliques por ponto);
- 48/96 kHz, C3 (DSP real), H9 em 10 aberturas: só com liberação.

## DADO PARCIAL do #0184 (rig_lcpc1, LCPC fase 1 incompleta): S1 × S2 sob o mesmo orçamento absoluto, 192 kHz (out/testes/20261204-202317/rig_lcpc1)

> **Não é o resultado da fase 1 da LCPC.** O `sh` cortou a lista de cargas em dois pontos: o argumento de script tem 48 bytes (`args: [Text<48>; 10]`, user/src/bin/sh.rs:89) e a linha expandida, 256 (`expand`, sh.rs:621). Por isso rodaram 11 cargas C2 × 1 passo por modo em cada abertura (78 passos de dados no total, não 251).
> Os vereditos abaixo são o critério pré-registrado aplicado a esse dado parcial, só como registro; eles **não decidem** H2, H5 nem H6.
> O `ck rodou_` só conferia se havia uma linha `varre_atraso:`, e o `#passos 251` só alimenta a tela; nada conferia o número de passos, por isso deu `OK 5/5`.
> A repetição com a grade completa (15 cargas C2, 123 e 125 incluídos; 287 passos) é o `rig_lcpc1b`, pacote #0189, autorizado pelo usuário e montado depois do #0188. A lista vem de arquivo (`atrasos=@arquivo`), e os `ck passos_`/`colhidos_` conferem cargas lidas, passos executados e traços gravados. O `sh` agora dá ERRO explícito em vez de cortar. Plano e leitura: [ORCAMENTO_TEMPORAL_DSP.md](ORCAMENTO_TEMPORAL_DSP.md). **Colhido e analisado: seção "LCPC fase 1 completa (#0189)" acima.**

**Dados medidos (conclusão primeiro; leituras nas hipóteses, abaixo):**
- **Integridade: 66 de 66 passos C2 válidos (0 a 120 µs/microquadro, S1 e S2, 3 aberturas).**
  - 0 quadros perdidos na entrada, 0 erros, 0 underruns;
  - sequência OK e bit a bit;
  - 37 de 37 cliques com retorno pela cadeia.
  - As variantes A (com retorno de 100% dos cliques) e B (só integridade) dão o MESMO resultado em todos os passos.
- **C1 (fixo por chamada, 1 abertura):**
  - S1 válido a 120 µs; a 124 µs, 9517 quadros perdidos, sequência FALHA, cadeia p50 9376 µs.
  - S2 válido até 124 µs por chamada = 122,8 µs/microquadro (0 perdas), com 5 violações do microquadro.
- **Veredito pelo critério pré-registrado** (capacidade por abertura, S2 dominante = S2 ≥ S1 nas 3 aberturas):

| limite (µs) | p50: capacidade S1 / S2 (µs/mf) em c2a; c2b; c2c | p50: veredito | p99 (máx. de 37 cliques): capacidade S1 / S2 em c2a; c2b; c2c | p99: veredito |
|---|---|---|---|---|
| 1250 | —/0; —/—; —/60 | S2 dominante (S2 atende em 2 de 3 aberturas, S1 em 0 de 3) | —/0; —/—; —/0 | S2 dominante (idem) |
| 1375 | 40/0; 0/—; 40/110 | **indeciso** | —/0; —/—; —/60 | S2 dominante (S1 em 0 de 3) |
| 1500 | 115/120; 40/60; 100/120 | S2 dominante | 60/120; 0/—; 100/110 | **indeciso** |
| 1750 | 120/120 nas 3 | **empate no topo da grade** (o critério conta como S2 ≥ S1; censurado: 122–126 não rodaram) | 120/120 nas 3 | empate censurado |
| 2000 | 120/120 nas 3 | empate censurado | 120/120 nas 3 | empate censurado |

- "—" = não atende nem na carga 0. Com o ponto espúrio de 12 µs/mf fora, muda só c2a em 1250/1375 (S2 20/40 em vez de 0/0); os vereditos são os mesmos.
- **Pareado S2 − S1** (mesma abertura e carga, patamar da cadeia p50, 33 pares): −250 µs em 4, −125 µs em 13, 0 em 10, **+125 µs em 6**.
- **Patamar na carga 0:** S1 1375 / 1375 / 1375 µs (3 aberturas C2) e 1376 (C1); S2 1125 / 1500 / 1250 µs e 1125 (C1).
- **Jitter dentro do patamar** (pior por passo): 1–4 µs nos 66 passos C2.

**Desvio do plano (o que não rodou):**
- A lista `atrasos=<39 cargas>` (137 bytes) foi **cortada duas vezes pelo `sh`**, sem aviso:
  - primeiro como argumento de script (`$4`, 48 bytes): `0,…,120,122,124,126,12`;
  - depois na linha expandida do `rig vivo` (256 bytes): `0,…,120,12`.
  - A hipótese do `LINE = 128` (sh.rs:26) não se aplica: esse limite vale só para a linha digitada no console.
- Cada abertura C2 rodou só 0, 20, 40, 60, 80, 100, 110, 115, 118, 120, mais um "12" que sobrou do corte (rodou por último). Rodaram 83 dos 251 passos da tela: 78 de dados (3 × 22 em C2 + 12 em C1), mais 4 aquecimentos e a troca de taxa.
- Faltaram: 122, 124 e 126 µs/mf, e as repetições descendo/subindo DENTRO de cada abertura.
- O QEMU curto não pegou o corte porque usou listas curtas.
- Consequências para os critérios pré-registrados:
  - "3 passos por ponto" só existe ENTRE aberturas (1 passo por abertura);
  - H6 pelo critério registrado: SEM DADOS;
  - H5: censurada pela grade.

**O que rodou:**
- pacote #0184, commit 5cfe88d, plano rig_lcpc1, rodado em 2026-12-04, `RESULTADO rig_lcpc1 OK 5/5` (só execução);
- Quantum ES 2, usb0 xhci0@0x1f00200000 porta 2 (posição 3, posição 1 vazia), high-speed; kernel normal, 1 boot;
- rig de usuário, cadeia vazia, guarda 0, modo tardio, prime=0, fila=1, tela=0, loopback Main 1 → entrada 1, **192 kHz (N = 24)**;
- 4 aberturas do fluxo, cada uma com 1 aquecimento S1 descartado e S1/S2 alternados:
  - c2a, c2b e c2c: carga C2 (`atraso_por=quadro`), 11 cargas;
  - c1: carga C1 (fixa por chamada), 6 atrasos;
- `crit=mf`; 8,4 s e 37 cliques por passo; integridade e traço em todos os passos.
- Cruzamento independente: o relatório da Lab (`python -m domains.audio.lcpc1`, lab a6683d9) dá os mesmos envelopes, abertura por abertura, nas variantes A e B. Ele também dá H5 INDECISO (censurada) e H6 SEM DADOS.

**Siglas:**
- **C1:** espera fixa por chamada.
- **C2:** espera proporcional aos quadros da chamada, em µs por microquadro de áudio.
- **µs/mf:** µs de espera por microquadro (125 µs) de áudio.
- **envelope / capacidade em L:** a maior carga tal que todos os passos com carga menor ou igual são válidos e têm cadeia ≤ L + 5 µs.

### Traço por passo: o S1 perde um microquadro sempre? (78 passos de dados do #0184; p50 por passo, ~9600 blocos casados por passo)

**Dado medido** (o tempo no host vai de T1, o IN tratado, a T10, a conclusão do OUT; a cadeia é o clique medido na Quantum):

| trecho | S1 | S2 |
|---|---|---|
| [T3−T2] leu → bloco começa | 125 µs em 38 de 38 passos válidos (C2 33 + C1 5) | 0 µs em 39 de 39 |
| [T10−T1] host, C2 | 252–253 µs em 20, 376–378 µs em 13 (de 33) | 127 µs em 10, 252–253 µs em 21, 377 µs em 2 (de 33) |
| [T10−T1] host, C1 | 252 µs em 4, 377 µs em 1, 18 377 µs no passo inválido de 124 µs | 127 µs em 2, 252 µs em 2, 377 µs em 2 |

Pares S1 × S2 em C2 (mesma abertura e carga, 33 pares):
- [T10−T1] do S1 − do S2: **+124/125 µs em 21, 0 (±1) em 12**, negativo em 0.
- Por carga:
  - 0, 20 e 40 µs/mf: +125 µs em 9 de 9;
  - 60 e 80: 0 em 6 de 6;
  - 100: 0 em 2 de 3;
  - 12: 0 em 2 de 3;
  - 110 a 120: +125 µs em 10 de 12.
- Nos 12 pares com [T10−T1] igual, o S2 ganha os 125 µs no [T3−T2] e os perde no [T10−T8] (posto → conclusão do OUT), que fica ~125 µs maior que o do S1 (por exemplo, a 60 µs/mf: 190 × 65 µs). O [T8−T7e] fica igual nos dois (1–19 µs).
- **A diferença na cadeia não acompanha a do host:**
  - nos 6 pares com a cadeia do S2 125 µs ACIMA da do S1, o [T10−T1] do S1 é +125 µs em 4 e igual em 2;
  - nos 10 pares com cadeia igual, o [T10−T1] do S1 é +125 µs em 7 e igual em 3.
- C1 (6 pares; o de 124 µs é inválido no S1): [T10−T1] do S1 +125 µs em 2 (0 e 20 µs), igual em 3 (40, 60, 120 µs).

**Hipóteses (nenhuma decidida):**
- **H1a: o S1 espera 1 microquadro para começar o bloco, sempre.**
  - Sustenta: [T3−T2] p50 = 125 µs em 38 de 38 passos válidos do S1 e 0 em 39 de 39 do S2, em todas as cargas e aberturas.
  - Refutaria: um passo do S1 com [T3−T2] p50 ≈ 0.
  - Teste: as repetições do rig_lcpc1b (3 × 13 cargas × 3 aberturas).
- **H1b: essa espera chega ao total do host.**
  - Sustenta: +125 µs em 21 de 33 pares, nunca a favor do S1.
  - Contra: igual em 12 de 33. Pelo critério registrado ("mesmo [T10−T1] refutaria"), H1b não vale nesses 12 pares: o S1 não perde o microquadro **sempre** no host.
  - Teste: o mesmo par repetido dentro da abertura (rig_lcpc1b), e D (MFINDEX por quadro).
- **H10 (nova): sob carga, o S2 perde na saída o microquadro que ganhou na entrada.**
  - Sustenta: com [T10−T1] igual, o [T10−T8] do S2 fica +125 µs; isso concentra-se nas cargas 60–100 µs/mf (8 de 9 pares).
  - Refutaria: as repetições do rig_lcpc1b mostrando o [T10−T8] do S2 +125 µs sem relação com a carga (sorteado por passo).
  - Teste: rig_lcpc1b (subindo e descendo na mesma abertura).
- **H9/H6: a diferença da cadeia vem de fora do host (antes de T1, do lado da captura e da fase do aparelho), sorteada por passo ou abertura.**
  - Sustenta: a cadeia do S2 ficou +125 µs em 6 pares, e o host do S1 estava +125 µs em 4 deles.
  - Teste: as repetições dentro da abertura, e D.

### Cadeia p50 / p99 por carga C2 (µs; 1 passo de 8,4 s e 37 cliques por célula; todos válidos)
| carga (µs/mf) | S1 c2a | S2 c2a | S1 c2b | S2 c2b | S1 c2c | S2 c2c |
|---|---|---|---|---|---|---|
| 0 | 1375 / 1500 | 1125 / 1250 | 1375 / 1501 | 1500 / 1625 | 1375 / 1500 | 1250 / 1251 |
| 20 | 1250 / 1375 | 1250 / 1251 | 1500 / 1626 | 1375 / 1376 | 1250 / 1375 | 1250 / 1375 |
| 40 | 1375 / 1500 | 1375 / 1501 | 1500 / 1625 | 1375 / 1376 | 1250 / 1375 | 1250 / 1375 |
| 60 | 1499 / 1500 | 1500 / 1501 | 1624 / 1626 | 1500 / 1501 | 1499 / 1500 | 1250 / 1251 |
| 80 | 1500 / 1625 | 1375 / 1500 | 1499 / 1501 | 1625 / 1625 | 1499 / 1501 | 1376 / 1501 |
| 100 | 1500 / 1625 | 1500 / 1501 | 1625 / 1750 | 1500 / 1625 | 1375 / 1500 | 1250 / 1375 |
| 110 | 1500 / 1625 | 1375 / 1501 | 1500 / 1625 | 1625 / 1625 | 1624 / 1626 | 1375 / 1500 |
| 115 | 1500 / 1500 | 1375 / 1501 | 1500 / 1625 | 1625 / 1626 | 1500 / 1625 | 1500 / 1625 |
| 118 | 1625 / 1750 | 1499 / 1501 | 1625 / 1750 | 1500 / 1625 | 1501 / 1625 | 1500 / 1502 |
| 120 | 1625 / 1625 | 1376 / 1501 | 1500 / 1625 | 1624 / 1625 | 1499 / 1501 | 1500 / 1625 |
| 12 (rodou por último; sobra do corte) | 1375 / 1500 | 1499 / 1501 | 1500 / 1625 | 1499 / 1501 | 1375 / 1500 | 1250 / 1374 |

### Abertura C1 (fixo por chamada; ligação ao #0182)
| atraso por chamada (µs) | S1 carga (µs/mf) | S1 cadeia p50 / p99 (µs) | S1 perdidos na entrada | S2 carga (µs/mf) | S2 cadeia p50 / p99 (µs) | S2 perdidos na entrada | S2 violações curtas / do microquadro |
|---|---|---|---|---|---|---|---|
| 0 | 0,0 | 1376 / 1501 | 0 | 0,0 | 1125 / 1251 | 0 | 0 / 0 |
| 20 | 20,0 | 1250 / 1375 | 0 | 37,0 | 1374 / 1375 | 0 | 8083 / 0 |
| 40 | 40,0 | 1374 / 1375 | 0 | 74,2 | 1500 / 1501 | 0 | 30436 / 0 |
| 60 | 60,0 | 1250 / 1375 | 0 | 110,3 | 1250 / 1376 | 0 | 43626 / 0 |
| 120 | 120,0 | 1499 / 1624 | 0 | 122,7 | 1500 / 1625 | 0 | 2876 / 0 |
| 124 | 124,0 | 9376 / 9502 | 9517 | 122,8 | 1375 / 1500 | 0 | 3 / 5 |

**Não medido:**
- 122–126 µs/mf em C2;
- repetições dentro da abertura;
- 96 e 48 kHz;
- C3 (carga real);
- D (rastreamento por quadro);
- p99 e p99,9 verdadeiros (37 cliques por passo: o "p99" é o máximo).

**Hipóteses (nenhuma decidida):**
- **H2 do usuário (dominância do S2).**
  - Sustenta: S2 ≥ S1 nos vereditos de 1250 e 1500 (p50) e de 1250 e 1375 (p99); o S1 não atende 1250 em nenhuma abertura.
  - Contra: 1375 (p50) e 1500 (p99) ficaram indecisos por uma abertura (c2b) em que o S2 abriu em 1500 µs, acima do S1; os limites largos empatam no topo censurado da grade.
  - Refutaria: S1 > S2 nas 3 aberturas em algum limite.
  - Teste que decide: a fase 1 completa (com 122–126 e repetições dentro da abertura) em ≥ 3 aberturas.
- **H1 do usuário (o S1 espera um ônibus a mais).**
  - Sustenta: −125/−250 µs em 17 de 33 pares.
  - Contra: +125 µs em 6 de 33 (no #0181 eram 0 de 36).
  - Teste que decide: D (rastreamento por quadro), mais várias aberturas.
- **H3 do usuário (overhead do S2).**
  - Com C2, nenhum custo extra visível até 120 µs/mf: mesma integridade, 0–4 violações curtas.
  - Refutaria/decide: C3 com custo real por chamada.
- **H5 (teto comum ~120–124 µs/mf).**
  - Não refutada: nenhum passo inválido ≤ 118 µs/mf; C1: S1 perde a 124, S2 válido a 122,8.
  - Pelo critério pré-registrado: **indecisa** (grade censurada em 120).
  - Teste que decide: 122, 124 e 126 em C2.
- **H6 (patamar sorteado).**
  - Pelo critério pré-registrado (dentro da abertura): sem dados.
  - Exploratório, entre aberturas: patamares diferentes em 5 de 7 pontos do S1 e em 7 de 7 do S2, com carga ≤ 100; dentro de cada abertura o patamar sobe e desce sem ordem com a carga.
  - Teste que decide: as repetições dentro da abertura.
- **H9 (nova): o patamar de entrada do S2 varia mais entre aberturas que o do S1, e a vantagem do S2 depende da abertura.**
  - Sustenta: carga 0, S1 1375/1375/1375/1376 µs × S2 1125/1500/1250/1125 µs (4 aberturas).
  - Refutaria: ≥ 10 aberturas com a mesma dispersão nos dois.
  - Teste que decide: 10 aberturas só na carga 0, S1/S2 alternados.

**Proposta, sem montar** (precisa da liberação do usuário):
1. Corrigir o corte silencioso do `sh`: aumentar o buffer de expansão, ou falhar com erro quando a linha passar do limite. Até lá, dividir as listas longas em chamadas mais curtas.
2. Repetir a fase 1 completa (122–126, 3 repetições dentro da abertura, 3 aberturas), ~45 min.
3. Juntar H9: 10 aberturas na carga 0, ~10 min.

## P2c: atraso sintético S1 × S2 e orçamento da cadeia (#0182, out/testes/20261204-191821/rig_p2c)

**Dados medidos (conclusão primeiro; leituras nas hipóteses H1–H5, abaixo):**
- **S1 (bloco fixo) quebra entre 120 e 125 µs de atraso por bloco, nas 3 taxas:**
  - a 120 µs: 0 quadros perdidos na entrada, sequência OK; cadeia p50 1500 µs (96 kHz), 1375 µs (192 kHz) e 2000 µs (48 kHz);
  - a 125 µs: 4706 / 15557 / 1634 quadros perdidos na entrada (96 / 192 / 48 kHz), sequência FALHA, cadeia p50 9500 / 9501 / 9875 µs;
  - teto inferido pelo traço no atraso 0 (folga escrita → fim do microquadro): min 121 / 120 / 94 µs, p1 123 / 123 / 124 µs.
- **S2 (bloco variável) não perdeu nenhum quadro em nenhum atraso, até 250 µs por chamada, nas 3 taxas:** 0 perdidos na entrada, sequência OK e bit a bit nos 19 passos S2 de cada taxa.
  - A cadeia p50 do S2 sobe em degraus de 125 µs; a 96 kHz: 1375 µs (0–50 µs), 1499 µs (60–110), 1624 µs (120–150), 1874 µs (250).
  - A 250 µs a chamada típica do S2 junta 2 microquadros: 24 quadros a 96 kHz (98% das chamadas), 12 a 48 kHz, 48 a 192 kHz.
- **O "primeiro que muda" da linha `varre_orcamento` do S2 (10,0 / 1,8 / 21,2 µs) não marca piora da cadeia:**
  - a 96 e 48 kHz o passo é INSTAVEL só por `violacoes` > 0, com cadeia p50 igual à do atraso 0, 0 erros, 0 underruns, 0 perdas e 27 de 27 cliques;
  - no código (user/src/bin/rig.rs:924), violação = custo da chamada > n / taxa, com n = quadros daquela chamada;
  - o S2 faz chamadas de 1 quadro (879 de 65 981 chamadas a 96 kHz, atraso 0); 1 quadro dura 10,4 µs (96 kHz), 5,2 µs (192 kHz) e 20,8 µs (48 kHz);
  - a 192 kHz o refino seguiu a cadeia: 1,2 µs → 1250 µs, 1,8 µs → 1375 µs, mas os passos de 5, 10 e 20 µs ficaram em 1250–1251 µs.
- **O "primeiro que muda" do S1 (98,7 / 50,0 / 86,2 µs) é o 1º passo com cadeia p50 ≥ referência + 62 µs ou com clique sem retorno:**
  - 96 kHz: o passo de 98,7 µs teve 1 de 26 cliques sem retorno pela cadeia e p99 1874 µs; abaixo de 75 µs a cadeia p50 ficou em 1375 µs em 6 passos e em 1499 µs em 2 (atraso 0 e 50); de 75 a 120 µs, em 1499–1500 µs nos 8 de 8 passos;
  - 192 kHz: a cadeia p50 alterna 1250 / 1375 / 1500 µs sem ordem com o atraso, de 0 a 120 µs; no passo de 90 µs, 11 de 16 cliques sem retorno pela cadeia, com 0 quadros perdidos;
  - 48 kHz: cadeia p50 1874–1875 µs em 12 de 12 passos até 84,3 µs e 1999–2000 µs em 5 de 5 passos de 86,2 a 120 µs.
- **Traço no atraso 0 (agora com 192 kHz):** [T10−T1] p50 252 µs no S1 e 127 µs no S2 nas 3 taxas; [T3−T2] 125 µs no S1 e 0 no S2. Repete o #0181.
- **Integridade:** 117 passos medidos + 3 de aquecimento. Sequência FALHA só nos 9 passos S1 de 125, 150 e 250 µs (os que perderam quadros); bit a bit sim nos 120.
- **DIAG por taxa:** erros 0, underruns 0. `RESULTADO rig_p2c OK 6/6`.

**O que rodou:**
- pacote #0182, commit 884ef47, plano rig_p2c (limite 1620 s), rodado em 2026-12-04 22:11;
- Quantum ES 2 em usb0 xhci0@0x1f00200000 porta 2 (posição 3, posição 1 vazia), high-speed; kernel normal;
- rig de usuário, cadeia vazia, tela=0, prime=0, fila=1, loopback Main 1 → entrada 1, **guarda 0**, modo tardio;
- por taxa (96, 192, 48 kHz), na MESMA abertura do fluxo:
  - 1 passo de aquecimento S1, descartado;
  - S1 e S2 em ordem alternada nos atrasos 0, 5, 10, 20, 30, 40, 50, 60, 75, 90, 100, 110, 120, 125, 150 e 250 µs;
  - mais 3 passos de refino por cenário.
- 39 passos por taxa, cada um com 6,4 s e 27 cliques; traço T0–T10 em todos.
- **Atraso sintético:** espera ocupada FIXA por chamada da cadeia, não proporcional aos quadros da chamada.

**Siglas:**
- **S1:** bloco FIXO de N quadros = 1 microquadro (125 µs).
- **S2:** bloco VARIÁVEL: processa o que a captura entregou, então a chamada tem de 1 a 2N quadros.
- **cadeia:** do clique ao 2º retorno, pela cadeia vazia e pela saída do rig.
- **violação:** chamada cujo custo passou de n / taxa, a duração de áudio dos quadros daquela chamada.
- **perdidos na entrada:** quadros capturados que o rig não leu a tempo (o anel da captura sobrescreveu).

### Por atraso (cadeia em µs; 1 passo por linha e cenário; "—" = passo de refino só do outro cenário)

#### 96 kHz (N = 12 quadros = 125 µs; guarda 0; por atraso e cenário: 1 passo de 6,4 s, 27 cliques)

| atraso por chamada (µs) | S1 cadeia p50 / p99 (µs) | S1 cliques sem retorno pela cadeia / cliques | S1 perdidos na entrada (quadros) | S1 violações | S2 cadeia p50 / p99 (µs) | S2 perdidos na entrada (quadros) | S2 violações | S2 quadros por chamada: moda (fração, chamadas) |
|---|---|---|---|---|---|---|---|---|
| 0 | 1499 / 1500 | 0 / 27 | 0 | 0 | 1375 / 1375 | 0 | 0 | 12 (55%, 65981) |
| 5 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1374 / 1375 | 0 | 0 | 12 (54%, 66409) |
| 7,5 (refino) | — | — | — | — | 1375 / 1375 | 0 | 0 | 12 (52%, 67252) |
| 8,7 (refino) | — | — | — | — | 1375 / 1375 | 0 | 0 | 12 (52%, 67308) |
| 9,3 (refino) | — | — | — | — | 1375 / 1376 | 0 | 0 | 12 (52%, 67346) |
| 10 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1374 / 1375 | 0 | 1 | 12 (52%, 67353) |
| 20 | 1375 / 1501 | 0 / 27 | 0 | 0 | 1375 / 1375 | 0 | 935 | 12 (52%, 67353) |
| 30 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1375 / 1375 | 0 | 1313 | 12 (52%, 67326) |
| 40 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1374 / 1375 | 0 | 4172 | 12 (52%, 67370) |
| 50 | 1499 / 1500 | 0 / 27 | 0 | 0 | 1375 / 1500 | 0 | 6463 | 12 (53%, 67012) |
| 60 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1499 / 1500 | 0 | 7676 | 12 (53%, 66743) |
| 75 | 1500 / 1500 | 0 / 27 | 0 | 0 | 1500 / 1500 | 0 | 18083 | 12 (62%, 63357) |
| 90 | 1499 / 1500 | 0 / 27 | 0 | 0 | 1499 / 1500 | 0 | 15697 | 12 (68%, 60982) |
| 95 (refino) | 1499 / 1500 | 0 / 27 | 0 | 0 | — | — | — | — |
| 97,5 (refino) | 1499 / 1625 | 0 / 27 | 0 | 0 | — | — | — | — |
| 98,7 (refino) | 1500 / 1874 | 1 / 26 | 0 | 0 | — | — | — | — |
| 100 | 1500 / 1625 | 2 / 25 | 0 | 0 | 1499 / 1500 | 0 | 12370 | 12 (76%, 58174) |
| 110 | 1500 / 1625 | 0 / 27 | 0 | 0 | 1499 / 1501 | 0 | 8294 | 12 (84%, 55744) |
| 120 | 1500 / 1626 | 0 / 27 | 0 | 0 | 1624 / 1625 | 0 | 2450 | 12 (95%, 52505) |
| 125 | 9500 / 9626 | 1 / 24 | 4706 | 47594 | 1625 / 1626 | 0 | 46628 | 12 (98%, 50516) |
| 150 | 12000 / 12626 | 0 / 27 | 99037 | 39702 | 1624 / 1626 | 0 | 31002 | 12 (78%, 42159) |
| 250 | 21625 / 25501 | 11 / 14 | 288722 | 23935 | 1874 / 1876 | 0 | 23299 | 24 (98%, 25366) |

#### 192 kHz (N = 24 quadros = 125 µs; guarda 0; por atraso e cenário: 1 passo de 6,4 s, 27 cliques)

| atraso por chamada (µs) | S1 cadeia p50 / p99 (µs) | S1 cliques sem retorno pela cadeia / cliques | S1 perdidos na entrada (quadros) | S1 violações | S2 cadeia p50 / p99 (µs) | S2 perdidos na entrada (quadros) | S2 violações | S2 quadros por chamada: moda (fração, chamadas) |
|---|---|---|---|---|---|---|---|---|
| 0 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1251 / 1376 | 0 | 0 | 12 (18%, 95128) |
| 1,2 (refino) | — | — | — | — | 1250 / 1250 | 0 | 0 | 12 (18%, 95249) |
| 1,8 (refino) | — | — | — | — | 1375 / 1376 | 0 | 0 | 12 (18%, 95198) |
| 2,5 (refino) | — | — | — | — | 1375 / 1376 | 0 | 0 | 12 (18%, 95142) |
| 5 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1250 / 1375 | 0 | 2 | 12 (17%, 95183) |
| 10 | 1374 / 1375 | 0 / 27 | 0 | 0 | 1251 / 1375 | 0 | 1225 | 12 (17%, 95466) |
| 20 | 1250 / 1376 | 0 / 27 | 0 | 0 | 1250 / 1250 | 0 | 5708 | 12 (17%, 94764) |
| 30 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1250 / 1375 | 0 | 9849 | 12 (17%, 94885) |
| 40 | 1250 / 1375 | 0 / 27 | 0 | 0 | 1375 / 1375 | 0 | 22833 | 12 (18%, 95364) |
| 45 (refino) | 1250 / 1375 | 0 / 27 | 0 | 0 | — | — | — | — |
| 47,5 (refino) | 1374 / 1375 | 0 / 27 | 0 | 0 | — | — | — | — |
| 48,7 (refino) | 1375 / 1375 | 0 / 27 | 0 | 0 | — | — | — | — |
| 50 | 1499 / 1500 | 0 / 27 | 0 | 0 | 1500 / 1500 | 0 | 29651 | 12 (18%, 95341) |
| 60 | 1500 / 1501 | 0 / 27 | 0 | 0 | 1500 / 1501 | 0 | 32755 | 12 (17%, 94381) |
| 75 | 1499 / 1500 | 0 / 27 | 0 | 0 | 1500 / 1624 | 0 | 28522 | 24 (37%, 74874) |
| 90 | 1375 / 1375 | 11 / 16 | 0 | 0 | 1374 / 1377 | 0 | 22922 | 24 (52%, 67302) |
| 100 | 1375 / 1501 | 0 / 27 | 0 | 0 | 1372 / 1375 | 0 | 16784 | 24 (68%, 61082) |
| 110 | 1500 / 1500 | 0 / 27 | 0 | 0 | 1499 / 1502 | 0 | 10152 | 24 (80%, 56767) |
| 120 | 1375 / 1500 | 0 / 27 | 0 | 0 | 1500 / 1625 | 0 | 2183 | 24 (95%, 52363) |
| 125 | 9501 / 9627 | 2 / 16 | 15557 | 47333 | 1501 / 1626 | 0 | 46095 | 24 (98%, 50296) |
| 150 | 11877 / 12874 | 4 / 23 | 202659 | 39532 | 1500 / 1625 | 0 | 30570 | 24 (78%, 41975) |
| 250 | 21126 / 24499 | 11 / 13 | 577970 | 23807 | 1874 / 1876 | 0 | 22900 | 48 (97%, 25252) |

#### 48 kHz (N = 6 quadros = 125 µs; guarda 0; por atraso e cenário: 1 passo de 6,4 s, 27 cliques)

| atraso por chamada (µs) | S1 cadeia p50 / p99 (µs) | S1 cliques sem retorno pela cadeia / cliques | S1 perdidos na entrada (quadros) | S1 violações | S2 cadeia p50 / p99 (µs) | S2 perdidos na entrada (quadros) | S2 violações | S2 quadros por chamada: moda (fração, chamadas) |
|---|---|---|---|---|---|---|---|---|
| 0 | 1874 / 1999 | 0 / 27 | 0 | 0 | 1750 / 1875 | 0 | 0 | 6 (91%, 53588) |
| 5 | 1874 / 1875 | 0 / 27 | 0 | 0 | 1750 / 1875 | 0 | 0 | 6 (90%, 53972) |
| 10 | 1875 / 1999 | 0 / 27 | 0 | 0 | 1750 / 1875 | 0 | 0 | 6 (90%, 53775) |
| 20 | 1874 / 1875 | 0 / 27 | 0 | 0 | 1750 / 1875 | 0 | 0 | 6 (91%, 53735) |
| 21,2 (refino) | — | — | — | — | 1750 / 1875 | 0 | 1178 | 6 (89%, 54032) |
| 22,5 (refino) | — | — | — | — | 1750 / 1875 | 0 | 1182 | 6 (89%, 54031) |
| 25 (refino) | — | — | — | — | 1750 / 1875 | 0 | 1246 | 6 (89%, 54120) |
| 30 | 1874 / 2000 | 0 / 27 | 0 | 0 | 1750 / 1875 | 0 | 1289 | 6 (89%, 54165) |
| 40 | 1874 / 2000 | 0 / 27 | 0 | 0 | 1750 / 1875 | 0 | 1221 | 6 (90%, 54006) |
| 50 | 1874 / 1999 | 0 / 27 | 0 | 0 | 1750 / 1875 | 0 | 1277 | 6 (90%, 53991) |
| 60 | 1875 / 1876 | 0 / 27 | 0 | 0 | 1875 / 1875 | 0 | 1231 | 6 (90%, 53810) |
| 75 | 1875 / 2000 | 0 / 27 | 0 | 0 | 1875 / 2000 | 0 | 3681 | 6 (90%, 53782) |
| 82,5 (refino) | 1875 / 2001 | 0 / 27 | 0 | 0 | — | — | — | — |
| 84,3 (refino) | 1874 / 1876 | 0 / 27 | 0 | 0 | — | — | — | — |
| 86,2 (refino) | 1999 / 2000 | 0 / 27 | 0 | 0 | — | — | — | — |
| 90 | 1999 / 2000 | 0 / 27 | 0 | 0 | 1875 / 2000 | 0 | 3626 | 6 (91%, 53716) |
| 100 | 2000 / 2000 | 0 / 27 | 0 | 0 | 1875 / 2002 | 0 | 3347 | 6 (91%, 53527) |
| 110 | 1999 / 2126 | 0 / 27 | 0 | 0 | 1875 / 2000 | 0 | 3516 | 6 (93%, 53070) |
| 120 | 2000 / 2000 | 0 / 27 | 0 | 0 | 2000 / 2250 | 0 | 1848 | 6 (96%, 52183) |
| 125 | 9875 / 10000 | 0 / 25 | 1634 | 47688 | 2000 / 2126 | 0 | 46899 | 6 (99%, 50624) |
| 150 | 12250 / 13126 | 2 / 25 | 48949 | 39765 | 2000 / 2125 | 0 | 31218 | 6 (79%, 42252) |
| 250 | 20127 / 22376 | 16 / 9 | 143917 | 23935 | 2250 / 2375 | 0 | 23486 | 12 (99%, 25422) |


**Não medido / pendente:**
- **Custo proporcional aos quadros:** o atraso foi fixo por chamada. Uma cadeia real custa mais ou menos proporcional a n; o S2 com custo proporcional não foi medido.
- **Repetição:** 1 passo de 6,4 s por atraso e cenário, numa única abertura por taxa. O patamar da cadeia muda 125 µs entre passos sem mudar o atraso (192 kHz), então 1 passo não separa ruído de patamar de efeito do atraso.
- **Entre 120 e 125 µs:** não medido no S1; a quebra fica nessa faixa de 5 µs.
- **Antecipação do xHCI:** quanto antes do microquadro ele lê o pacote OUT segue sem medida direta.
- Só guarda 0 e cadeia vazia.

**Hipóteses (nenhuma decidida):**
- **H1: o limite do S1 é de vazão: a cadeia por bloco tem de caber em 1 microquadro (125 µs menos o custo fixo do laço), e o teto inferido pelo traço (~120–123 µs) o prevê.**
  - Sustenta: 0 perdas a 120 µs e perdas a 125 µs nas 3 taxas; teto p1 123 / 123 / 124 µs; custo medido p99,9 = atraso + 0,2 µs.
  - Refutaria: perdas abaixo de 120 µs numa repetição, ou nenhuma perda a 123–124 µs.
  - Teste que decide: S1 de 118 a 125 µs em passos de 1 µs, 3 repetições cada, por taxa.
- **H2: a "janela" pequena do S2 (10 / 1,8 / 21 µs) vem do critério de estabilidade, não de um limite da cadeia.**
  - O critério marca violação quando a chamada passa de n / taxa, e o S2 faz chamadas de 1 quadro (10,4 / 5,2 / 20,8 µs).
  - Sustenta: os limiares a 96 e 48 kHz batem com 1 quadro / taxa; o S2 não perdeu quadro nem clique até 250 µs; a 192 kHz a mudança 1,2 → 1,8 µs não se manteve (5, 10 e 20 µs voltaram a 1250 µs).
  - Refutaria: violações do S2 em chamadas com n ≥ N (o rig hoje não separa por n), ou perda de quadro no S2 abaixo de 120 µs.
  - Teste que decide: contar violações por tamanho de chamada e trocar o critério do S2 para "custo > tempo até o prazo do microquadro"; repetir a varredura com o critério novo.
- **H3: o S2 absorve um custo FIXO por chamada juntando mais quadros por chamada: a vazão não falta e a latência sobe ~2× o atraso, arredondada para microquadros.**
  - Sustenta: cadeia p50 do S2 a 96 kHz +124 µs (60 µs), +249 µs (120 µs) e +499 µs (250 µs); a 48 kHz +125, +250 e +500 µs; a 250 µs a chamada típica tem 2N quadros; 0 perdas.
  - Refutaria: com custo PROPORCIONAL a n, o S2 também absorver sem perda acima de 125 µs por microquadro (aí a absorção não viria do custo fixo).
  - Teste que decide: atraso sintético proporcional (µs por quadro) no S1 e no S2, mesma grade. É instrumento novo: combinar com a Lab antes.
- **H4: o degrau de +125 µs do S1 antes da quebra (48 kHz a partir de ~86 µs; 96 kHz a partir de ~75 µs) é a escrita perdendo a oportunidade de saída do microquadro, por causa da antecipação do xHCI.**
  - Sustenta: a 48 kHz, 1874 µs em 12 de 12 passos até 84,3 µs e 1999 µs em 5 de 5 passos de 86,2 a 120 µs, sem perdas; a 96 kHz, 8 de 8 passos ≥ 75 µs em 1499–1500 µs.
  - Contra: a 192 kHz não há degrau ordenado, e a 96 kHz o atraso 0 já estava em 1499 µs.
  - Refutaria: repetições com o mesmo espalhamento abaixo e acima de ~80 µs.
  - Teste que decide: o teste de H1 estendido para 60–120 µs em passos de 5 µs, 3 repetições na mesma abertura, olhando [T10−T8] por passo. Se o degrau é a saída, [T10−T8] passa de 1 para 2 microquadros.
- **H5: para o orçamento de DSP vale o número do S1 (~120 µs por microquadro; ~75–85 µs se H4 valer); o S2 ganha 1 microquadro de latência, não mais orçamento.**
  - Sustenta: H1 e o traço (o S2 economiza 125 µs no host com o mesmo teto inferido: min 119 / 119 / 97 µs, p1 123 / 122 / 123 µs).
  - Refutaria: o teste de H3, com custo proporcional, mostrar o S2 aguentando mais custo por microquadro que o S1.
  - Teste que decide: o teste de H3.

## P2b consolidado: S1 × S2 com integridade e traço T0–T10 (#0181, out/testes/20261204-184703/rig_p2b)

**Dados medidos (conclusão primeiro; leituras ficam nas hipóteses H1–H5, abaixo):**
- **Traço do host, 96 e 48 kHz, g0 (8 S1 + 8 S2 por taxa, 32 passos):** [T10−T1] p50 252 µs no S1 e 127 µs no S2 nos 32 de 32 passos; [T3−T2] p50 125 µs no S1 e 0 µs no S2. Leitura: H1.
- **Cadeia pelo loopback, pareado S2 − S1, 36 pares (6 rodadas, 3 taxas, guarda 0):** −125 µs em 23, −250 µs em 2, 0 em 11, pior em 0. A cadeia p99 do S2 ficou 1 patamar (125 µs) abaixo da do S1 nas 6 de 6 rodadas. Leitura: H2.
- **48 kHz g0 (traço):** 7 de 8 pares com diferença 0; cadeia p50 S1 1750 µs, S2 1749 µs; p99 1875 → 1750 µs. **48 kHz c0 (controle):** S1 1874 µs, 4 de 4 pares −124/−125 µs. Leitura: H3.
- **Integridade (61 de 61 passos com o arquivo):** sequência OK e saída da cadeia igual à entrada bit a bit; 0 quadros perdidos na entrada, 0 recusados na saída, 0 cliques perdidos (47 cliques por passo). Nenhuma abertura caiu no patamar de 1625 µs a 48 kHz, onde o #0179 perdeu 5 de 6 cliques. Leitura: H5.
- **`travou_g0_192000` ("arquivo não encontrado"):** os 17 passos rodaram (varre_parcial.txt e ab.txt completos, 8/8 S1 e 8/8 S2 estáveis); o resultado.txt e todos os `traco_*.txt` não foram gravados. Tamanho do resultado.txt esperado acima de 60 KiB, o limite de uma gravação inteira no kernel (FS op 9). Integridade e traço do g0_192000: N/A. O rig do #0182 grava em etapas acima de 60 KiB.

**O que rodou:**
- pacote #0181, commit 63dd7ff;
- Quantum ES 2 em usb0 xhci0@0x1f00200000 porta 2, high-speed; kernel normal, 1 boot;
- rig de usuário, cadeia vazia, tela=0, sem folgas (prime=0, fila=1), loopback Main 1 → entrada 1;
- **guarda 0 só**, modo tardio;
- por taxa (ordem 96, 192, 48 kHz), na MESMA abertura do fluxo:
  - `rig taxa`;
  - **g0** = A/B com traço: 1 passo de aquecimento S1 descartado + 8 pares S1/S2 de 10 s, ordem alternada (S1 S2, S2 S1, …); o traço cobre 1,2 s de cada passo;
  - **c0** = A/B de controle sem traço: aquecimento + 4 pares;
  - a DIAG.
- 47 cliques por passo (1 a cada 200 ms em ~9,6 s). `RESULTADO rig_p2b OK 9/9`.

**Siglas:**
- **S1:** bloco FIXO de N = 1 microquadro (espera o bloco fechar).
- **S2:** bloco VARIÁVEL (processa o que a captura entregou).
- **direto:** clique escrito → 1º retorno. **cadeia:** 1º → 2º retorno, pela captura, cadeia vazia e saída do rig. **acréscimo:** cadeia − direto, por clique.
- **T1:** captura IN tratada. **T2:** o app leu. **T3:** o bloco começa. **T7e:** a escrita termina. **T8:** o quadro é posto no pacote OUT (FILL). **T10:** a conclusão desse pacote OUT é tratada.
- **pareado:** diferença S2 − S1 dentro do mesmo par (passos vizinhos, mesma abertura).

### Por rodada (mediana dos p50 de cada passo; N = passos × 47 cliques; aquecimento fora)

| taxa (kHz) | N (quadros) / bloco (µs) | guarda (µs) | rodada | cenário | passos × duração | cliques | direto p50 (µs) | cadeia p50 / p99 (µs) | acréscimo p50 (µs) | estáveis | integridade (sequência / bit a bit) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 96 | 12 / 125 | 0 | g0 (traço) | S1 fixo | 8 × 10 s | 376 | 1377 | 1500 / 1625 | 128 | 8/8 | 8/8 / 8/8 |
| 96 | 12 / 125 | 0 | g0 (traço) | S2 variável | 8 × 10 s | 376 | 1336 | 1375 / 1500 | 39 | 8/8 | 8/8 / 8/8 |
| 96 | 12 / 125 | 0 | c0 (controle) | S1 fixo | 4 × 10 s | 188 | 1382 | 1500 / 1625 | 139 | 4/4 | 4/4 / 4/4 |
| 96 | 12 / 125 | 0 | c0 (controle) | S2 variável | 4 × 10 s | 188 | 1356 | 1375 / 1501 | 19 | 4/4 | 4/4 / 4/4 |
| 192 | 24 / 125 | 0 | g0 (traço) | S1 fixo | 8 × 10 s | 376 | 1223 | 1375 / 1376 | 126 | 8/8 | N/A (arquivo não gravado) |
| 192 | 24 / 125 | 0 | g0 (traço) | S2 variável | 8 × 10 s | 376 | 1127 | 1250 / 1251 | 56 | 8/8 | N/A (arquivo não gravado) |
| 192 | 24 / 125 | 0 | c0 (controle) | S1 fixo | 4 × 10 s | 188 | 1232 | 1375 / 1500 | 130 | 4/4 | 4/4 / 4/4 |
| 192 | 24 / 125 | 0 | c0 (controle) | S2 variável | 4 × 10 s | 188 | 1221 | 1250 / 1313 | 30 | 4/4 | 4/4 / 4/4 |
| 48 | 6 / 125 | 0 | g0 (traço) | S1 fixo | 8 × 10 s | 376 | 1648 | 1750 / 1875 | 143 | 8/8 | 8/8 / 8/8 |
| 48 | 6 / 125 | 0 | g0 (traço) | S2 variável | 8 × 10 s | 376 | 1618 | 1749 / 1750 | 133 | 8/8 | 8/8 / 8/8 |
| 48 | 6 / 125 | 0 | c0 (controle) | S1 fixo | 4 × 10 s | 188 | 1689 | 1874 / 1876 | 144 | 4/4 | 4/4 / 4/4 |
| 48 | 6 / 125 | 0 | c0 (controle) | S2 variável | 4 × 10 s | 188 | 1669 | 1750 / 1750 | 82 | 4/4 | 4/4 / 4/4 |

### Pareado: cadeia p50 S2 − S1 por par (µs)

| taxa (kHz) | rodada | pares | −250 | −125 | 0 | pior que S1 | valores (µs) |
|---|---|---|---|---|---|---|---|
| 96 | g0 (traço) | 8 | 0 | 7 | 1 | 0 | −124 −126 −125 −1 −125 −125 −125 −125 |
| 96 | c0 (controle) | 4 | 0 | 3 | 1 | 0 | −1 −125 −125 −125 |
| 192 | g0 (traço) | 8 | 2 | 4 | 2 | 0 | −126 0 −125 −250 0 −125 −125 −250 |
| 192 | c0 (controle) | 4 | 0 | 4 | 0 | 0 | −125 −125 −125 −125 |
| 48 | g0 (traço) | 8 | 0 | 1 | 7 | 0 | −1 0 −1 0 −124 −1 −1 −1 |
| 48 | c0 (controle) | 4 | 0 | 4 | 0 | 0 | −124 −124 −125 −125 |
| **total** | | **36** | **2** | **23** | **11** | **0** | |

- O traço não muda o resultado: com traço e no controle, o S2 fica no mesmo patamar (96 kHz: 1375 µs nos dois; 192 kHz: 1250; 48 kHz: 1750).
- O passo de aquecimento confirma o motivo de ser descartado.
  - Cadeia 2125–2624 µs, de +625 a +875 µs acima dos pares.
  - No traço, [T8−T7e] = 629 µs e [T10−T1] = 1002 µs: a fila de saída herdada do início está ~5 pacotes à frente.
- **Deriva** (quadros recebidos / taxa nominal, contra o contador da CPU): −17 a −38 ppm, ±12 ppm de borda. É estimativa.

### Traço T0–T10 (g0, 96 e 48 kHz; p50 por bloco; ~9 600 blocos casados por passo no S1, ~10 000–12 500 no S2)

| taxa (kHz) | cenário | [T2−T1] IN → app leu (µs) | [T3−T2] leu → bloco começa (µs) | [T5−T4] cadeia (µs) | [T8−T7e] escrita → quadro posto no OUT (µs) | [T10−T8] posto → conclusão do OUT (µs) | [T10−T1] total do host (µs) | passos |
|---|---|---|---|---|---|---|---|---|
| 96 | S1 fixo | −1 | 125 | 0 | 4 | 123 | 252 | 8 |
| 96 | S2 variável | −1 | 0 | 0 | 4 | 123 | 127 | 8 |
| 48 | S1 fixo | −1 | 125 | 0 | 4 | 123 | 252 | 8 |
| 48 | S2 variável | −1 | 0 | 0 | 4 | 123 | 127 | 8 |

- **Fase no microquadro, inferida:**
  - T1 (IN tratado) e T8 (quadro posto) caem em 0–24 µs em todos os blocos.
  - T7 (escrita) cai em 0–24 µs em 94–97% dos blocos e em 100–124 µs no resto.
  - O ajuste da fase tem largura dos restos de 9 µs e deriva de +0,0063 µs por microquadro (~50 ppm entre o relógio do xHCI e o contador da CPU).
- **[T8−T7e] p50 4 µs (o quadro aparece no pacote OUT ~4 µs depois da escrita) e [T10−T8] = 1 microquadro em 99,9% dos blocos.** Leitura: H4.
  - Com isso o "orçamento = folga até o FILL" do pacote rig_p2c (~4 µs) foi trocado pela folga até o FIM do microquadro em que o quadro foi posto.
  - Esse valor é um teto inferido: não desconta a antecipação com que o xHCI lê o pacote. O #0182 mede com atraso sintético.
- **Captura pulada e silêncio inventado na saída:** 0 quadros em todos os passos com traço.
- **[T2−T1] = −1 µs:** o app lê no mesmo µs em que o IN é tratado (leitura do negativo: nas hipóteses).

**Não medido / pendente:**
- Integridade e traço do g0_192000: o resultado.txt não foi gravado (limite de 60 KiB; corrigido).
- Os arquivos por bloco `traco_*.txt`, pelo mesmo motivo.
- T0 (o som entra no conversor) e T9 (o som sai): não observáveis no host.
- A antecipação do xHCI (quanto antes do microquadro ele lê o pacote OUT) não aparece no traço: o orçamento real fica para o #0182.
- Só guarda 0, cadeia vazia, uma abertura por taxa. A taxa de 48 kHz com traço caiu no patamar de baixo; o controle, no de cima.

**Hipóteses (status de cada uma: hipótese; nenhuma está decidida):**
- **H1: o S1 perde 1 microquadro no host porque o bloco fixo só fecha com o pacote IN seguinte.**
  - Sustenta: [T3−T2] = 125 µs no S1 e 0 no S2 em 32 de 32 passos; no fim de cada janela ficam na fila do S1 9–11 de 12 quadros (96 kHz), 21–22 de 24 (192 kHz) e 0 ou 5 de 6 (48 kHz).
  - Refutaria: um passo S1 com [T3−T2] ≈ 0 e fila vazia no fim da janela, ou um S2 com [T3−T2] = 125 µs.
  - Teste que decide: traço do S1 com o início do bloco alinhado ao pacote (bloco começando na 1ª amostra de cada IN); se H1 vale, [T3−T2] cai a 0.
- **H2: a economia do host (H1) aparece no round trip como −125 µs na cadeia; os pares iguais não contradizem H1.**
  - Sustenta: 23 de 36 pares em −125 µs e p99 1 patamar abaixo em 6 de 6 rodadas; nenhum par pior.
  - Refutaria: pares iguais com [T10−T1] também igual entre S1 e S2 (aí o host não teria economizado naquele par).
  - Teste que decide: o g0_192000 do #0182, com traço e integridade agora gravados, casando cada par igual com o seu [T10−T1].
- **H3: os pares iguais vêm da posição do clique no bloco ou do patamar da abertura (S1 já no patamar de baixo).**
  - Sustenta: 48 kHz g0 com S1 em 1750 µs teve 7 de 8 pares iguais; 48 kHz c0 com S1 em 1874 µs teve 4 de 4 em −125 µs.
  - Refutaria: pares iguais distribuídos igualmente entre aberturas de patamar alto e baixo.
  - Teste que decide: várias aberturas por taxa (como no P3) com A/B em cada uma, anotando o patamar do S1 e a fase do clique no bloco.
- **H4: o quadro entra no pacote OUT na própria escrita (FILL ≈ escrita), então o prazo real é o fim do microquadro, não o FILL.**
  - Sustenta: [T8−T7e] p50 4 µs; [T10−T8] = 1 microquadro em 99,9% dos blocos; T1 e T8 na fase 0–24 µs do microquadro em todos os blocos.
  - Refutaria: no #0182, a cadeia piorar com atraso sintético bem abaixo do teto inferido, ou não piorar acima dele.
  - Teste que decide: varredura de atraso sintético do #0182 (0–250 µs, S1 e S2, refino de 3 passos), comparando o atraso medido da 1ª mudança com o `ORCAMENTO INFERIDO` (teto, sem descontar a antecipação do xHCI).
- **H5: os cliques perdidos a 48 kHz no #0179 estão ligados ao patamar de 1625 µs ou à detecção do clique, e não à integridade do fluxo.**
  - Sustenta: 5 de 6 perdas do #0179 foram nesse patamar; aqui 61 de 61 passos íntegros e nenhuma abertura nesse patamar.
  - Refutaria: perda de clique com integridade bit a bit OK fora desse patamar, ou integridade falhando quando há perda.
  - Teste que decide: aberturas a 48 kHz repetidas até cair no patamar de 1625 µs, com integridade ligada.
- **[T2−T1] = −1 µs (dado):** a leitura proposta é a resolução do evento (o app lê o anel antes de o evento do IN ser registrado). Também é hipótese; refutaria um [T2−T1] negativo maior que 1 µs.

## P4 e P3 consolidados (#0179, out/testes/20261204-174617: rig_p4, rig_p3, p3_boots)

**Conclusão:**
- **P4 (eventos do cursor tardio):** hipótese (sustentada por 6 rodadas de 60 s, 3 taxas × 2 guardas).
  - As 6 rodadas (3 taxas × guarda 0 e 125 µs, 297 cliques cada) ficaram estáveis, sem erro, underrun, perda nem clique perdido.
  - **Todos os eventos tardios caíram nos primeiros 10 s do fluxo e nenhum entre 10 e 60 s.**
  - Na guarda 0 eles viram "atraso em pacote já concluído" (6/11/23 a 48/96/192 kHz); na guarda 125 µs viram "pulo na guarda" (5/12/24).
  - Por rodada, a contagem é ≈ N (6/12/24).
- **P3 (determinismo da abertura):** hipótese (sustentada por 90 reaberturas + 10 boots × 4 aberturas).
  - **A latência NÃO é determinada pela abertura.** Cada abertura cai num de 4 ou 5 patamares de 125 µs, e mesmo dentro de uma abertura de 5 s há 2–3 patamares.
  - Os campos de fase gravados na abertura (diferença OUT − captura em microquadros, no 1º evento e na campainha) são quase constantes e não separam os patamares.
  - A abertura do boot não é mais determinística que uma reabertura.
  - O direto varia junto com a cadeia, então o patamar está no transporte (saída/aparelho), não no rig.

**O que rodou:**
- pacote #0179, commit 1de9169;
- Quantum ES 2 em usb0 xhci0@0x1f00200000 porta 2, high-speed;
- kernel normal; rig de usuário; bloco FIXO de N = 1 microquadro; cadeia vazia; tela=0; sem folgas (prime=0, fila=1); loopback Main 1 → entrada 1.
- **P4 (`rig_p4`):** o mesmo roteiro do P1 (60 s por guarda, DIAG depois), agora com os eventos do cursor tardio na DIAG. Ordem 96, 192, 48 kHz; fim 19:37:31.
- **P3 reaberturas (`rig_p3`):** por taxa, 30 × (`rig taxa` = reinício completo do fluxo, depois 5 s de `rig vivo ... malha` na guarda 0, 22 cliques). Mesmo boot; fim 20:04:28.
- **P3 boots (`p3boot` via /autostart):** 10 boots. Em cada um:
  - a abertura do boot (48 kHz, 8 s, 37 cliques);
  - reaberturas em 96, 192 e 48 kHz (8 s, 37 cliques cada);
  - o reinício.
  - `fim.txt` = "10 de 10".
- **Sobreposição com o /testes.sh:** não houve.
  - O contador de enumeração da Quantum (MIDI #n) termina o boot 10 em #3, e o `rig_p4` começa em #3 → #4: o plano rodou no mesmo boot, depois do `p3boot` acabar.
  - Os boots 2–9 reiniciaram a cada ~88–102 s (log.txt), o que mataria um plano rodando junto.
  - Os 10 boots mediram as 4 aberturas com código 0.

**Siglas:**
- **guarda:** quanto o rig escreve à frente do pacote de saída em curso, no modo tardio (0 = o primeiro pacote ainda não concluído).
- **pulo na guarda:** o cursor tardio caiu dentro da guarda e pulou para o primeiro pacote permitido (antes chamado LATE_JUMPS).
- **atraso em pacote já concluído:** o áudio chegou para um pacote que o xHCI já tinha concluído (não era contado antes do P4).
- **patamar:** grupo de cliques com a mesma latência, a menos de alguns µs; patamares vizinhos distam 125 µs (1 microquadro).
- **p50:** mediana; **p99:** 1 clique em 100 passa disso.

### P4: rodadas de 60 s com os eventos tardios (N = 297 cliques por rodada)

| taxa (kHz) | N (quadros) | guarda (µs) | direto p50 / p99 (µs) | cadeia p50 / p99 (µs) | acréscimo p50 / p99 (µs) | patamares da cadeia (µs, n cliques) | erros / underruns / perdas | pulos na guarda <1 s / 1–10 s / 10–60 s / ≥60 s | atrasos em pacote concluído <1 s / 1–10 s / 10–60 s / ≥60 s | fila mínima (pacotes) | estável? |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 96 | 12 | 0 | 1241 / 1356 | 1375 / 1500 | 133 / 373 | 1250 (8), 1375 (260), 1500 (29) | 0 / 0 / 0 | 0 / 0 / 0 / 0 | 2 / 9 / 0 / 0 (11) | 1 | sim |
| 96 | 12 | 125 | 1606 / 1721 | 1750 / 1751 | 144 / 259 | 1625 (10), 1750 (287) | 0 / 0 / 0 | 3 / 9 / 0 / 0 (12) | 0 / 0 / 0 / 0 | 2 | sim |
| 192 | 24 | 0 | 1331 / 1455 | 1499 / 1501 | 150 / 279 | 1250 (1), 1375 (96), 1500 (200) | 0 / 0 / 0 | 0 / 0 / 0 / 0 | 4 / 19 / 0 / 0 (23) | 1 | sim |
| 192 | 24 | 125 | 1377 / 1476 | 1500 / 1625 | 121 / 343 | 1375 (11), 1500 (263), 1625 (23) | 0 / 0 / 0 | 5 / 19 / 0 / 0 (24) | 0 / 0 / 0 / 0 | 2 | sim |
| 48 | 6 | 0 | 1710 / 1815 | 1874 / 1876 | 164 / 269 | 1750 (61), 1875 (236) | 0 / 0 / 0 | 0 / 0 / 0 / 0 | 1 / 5 / 0 / 0 (6) | 1 | sim |
| 48 | 6 | 125 | 1794 / 1898 | 1875 / 2000 | 123 / 311 | 1750 (1), 1875 (159), 2000 (137) | 0 / 0 / 0 | 1 / 4 / 0 / 0 (5) | 0 / 0 / 0 / 0 | 2 | sim |

- **Os eventos tardios são um transitório do início (hipótese sustentada por 6 de 6 rodadas com os eventos só nos primeiros 10 s):**
  - Nas 6 rodadas, 0 eventos entre 10 e 60 s e 0 depois de 60 s.
  - O tempo conta desde o início do fluxo, e o laço medido começa ~5,6 s depois (assentar), então parte dos eventos é anterior à medida.
  - A guarda 125 µs troca "atraso em pacote concluído" por "pulo na guarda" em contagem quase igual (11→12, 23→24, 6→5): é o mesmo evento visto pelos dois lados da guarda.
- **Contagem ≈ N por rodada:** igual ao P1 (#0176: 6/12/24 pulos na guarda 125 µs). A explicação é hipótese (abaixo).
- **96 kHz, guarda 0: direto p50 1241 µs**, o menor já medido a 96 kHz (#0175: 1388; #0176: 1398), com cadeia p50 1375 µs (antes 1500).
  - É o patamar em que esta abertura caiu, não um ganho de método (ver P3): "o menor medido", não um valor garantido.
- A 48 kHz a cadeia ficou um patamar acima do P1 (1874 contra 1750), e a 192 kHz igual (1499). Também é efeito da abertura.

### P3: patamar da cadeia por abertura (guarda 0, cadeia p50 de cada abertura arredondada a 125 µs)

| taxa (kHz) | origem | aberturas | cliques por abertura | 1125 | 1250 | 1375 | 1500 | 1625 | 1750 | 1875 | 2000 | cadeia p50 mín / mediana / máx (µs) | direto p50 mín / mediana / máx (µs) | aberturas com 2 / 3 patamares em 5 s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 96 | reabertura (rig_p3) | 30 | 22 | – | – | 1 | 15 | 9 | 5 | – | – | 1375 / 1500 / 1750 | 1201 / 1387 / 1637 | 14 / 16 |
| 192 | reabertura (rig_p3) | 30 | 22 | 1 | 10 | 12 | 6 | 1 | – | – | – | 1125 / 1375 / 1625 | 1017 / 1258 / 1470 | 20 / 9 (1 com 1) |
| 48 | reabertura (rig_p3) | 30 | 22 | – | – | – | – | 3 | 21 | 5 | 1 | 1624 / 1750 / 2000 | 1419 / 1627 / 1877 | 17 / 13 |
| 48 | abertura do boot | 10 | 24–37 | – | – | – | – | 3 | 5 | 2 | – | 1624 / 1750 / 1874 | 1440 / 1638 / 1689 | – |
| 96 | reabertura no boot | 10 | 37 | – | – | 2 | 3 | 4 | 1 | – | – | 1375 / 1562 / 1750 | 1200 / 1424 / 1648 | – |
| 192 | reabertura no boot | 10 | 37 | – | 1 | 3 | 4 | 2 | – | – | – | 1250 / 1500 / 1625 | 1163 / 1373 / 1476 | – |
| 48 | reabertura no boot | 10 | 37 | – | – | – | – | 1 | 6 | 3 | – | 1625 / 1750 / 1874 | 1460 / 1647 / 1690 | – |

- **Espalhamento entre aberturas:** 375 µs a 96 e a 48 kHz (4 patamares) e 500 µs a 192 kHz (5 patamares). O patamar mais frequente é 1500 µs a 96 kHz, 1375 µs a 192 kHz e 1750 µs a 48 kHz.
- **O menor patamar visto num clique** é 1249 µs a 96 kHz, 1000 µs a 192 kHz e 1499 µs a 48 kHz: aparecem por poucos cliques, dentro de uma abertura.
- **Fase gravada na abertura × patamar** (OUT − captura no 1º evento, em microquadros):
  - 96 kHz: 3 em 27/30 aberturas, que se espalham por 1375–1750;
  - 192 kHz: 5 em 25/30, espalhadas por 1125–1625;
  - 48 kHz: com 1 (12 aberturas), 11 caíram em 1750; com 2 (18 aberturas), 1625–2000. Hipótese fraca (sustentada só pela taxa de 48 kHz).
  - Os mesmos valores dão patamares diferentes: a fase que decide o patamar é mais fina que o microquadro, ou não está nesses campos (hipótese).
- **Boot × reabertura:** a abertura do boot cai nos mesmos patamares que as reaberturas (48 kHz: 1625/1750/1875). Reiniciar o Pi não fixa o patamar.
- **Cliques perdidos pela cadeia:** 6 medidas de 130, TODAS a 48 kHz.
  - Na abertura do boot: boots 2, 3 e 5, com 13, 10 e 2 cliques perdidos.
  - Na reabertura de 48 kHz dentro do boot: boots 6 e 10, com 9 e 2.
  - Na reabertura 22 do rig_p3: 10 de 22.
  - Nenhum clique perdido no retorno direto, perdas de quadros = 0, e 0 de 70 medidas a 96/192 kHz.
  - 5 dos 6 casos estão no patamar mais baixo de 48 kHz (1625 µs).
  - Como a integridade da sequência só entrou no #0181, não se sabe se o áudio foi perdido ou só a detecção do clique (não medido).
  - O `rig_p3` deu OK 90/90 porque o roteiro só confere que a medida existe; o `p3boot` marcou essas 5 como PARCIAL 5/6.

**Não medido / pendente:**
- A **lista dos primeiros eventos tardios** (pacotes atrás, quadro no pacote, guarda, MFINDEX) saiu cortada: o rig lia a DIAG com 1 KiB. Corrigido para 4 KiB (vale do próximo pacote com `rig diag`). Por isso não se sabe em que fase do início os eventos ocorrem.
- Integridade da sequência e traço T0–T10: não existiam no #0179 (entram no #0181).
- Medidas curtas (5–8 s): o patamar de uma abertura pode mudar em rodadas longas (no P4 houve 2–3 patamares em 60 s).
- Só a Quantum ES 2 em usb0 porta 2; só bloco fixo (S1); só cadeia vazia.

**Hipóteses e propostas:**
- **Hipótese:** os ~N eventos tardios do início vêm do enchimento inicial da fila de saída. A contagem ≈ N sugere 1 evento por quadro do 1º pacote, mas isso não está provado.
  - **Proposta:** a DIAG com 4 KiB no próximo pacote e o traço do #0181 mostram cada evento com o MFINDEX.
- **Hipótese:** o patamar de cada abertura vem da fase sub-microquadro entre o relógio de amostras do aparelho e o quadro USB, que os campos MFINDEX não resolvem.
  - **Proposta:** com o traço T0–T10 (#0181), comparar a fase inferida do microquadro (T1/T8) entre aberturas de patamares diferentes.
- **Hipótese:** a perda de cliques a 48 kHz no patamar de 1625 µs é da detecção (porta do modo MALHA), não do áudio.
  - **Proposta:** a integridade da sequência do #0181 separa as duas causas.

## P2 consolidado: S1 (bloco fixo) × S2 (bloco variável), #0178, out/testes/20261204-160332/rig_p2

**Conclusão:**
- O ganho do S2 é QUANTIZADO: em cada par, o p50 da cadeia cai 125 µs ou não cai nada, nunca um valor intermediário.
  Nos 18 pares válidos, 13 caem 125 µs e 5 ficam iguais.
- Os "−125 µs nas 6 combinações" do `ab.txt` vêm de agregar comportamentos diferentes:
  - o resumo incluiu o 1º passo (aquecimento);
  - a 48 kHz guarda 0 o S2 alterna entre dois patamares.
- **Correção do report anterior:** "a 48 kHz guarda 0 o S2 não ganha" está errado.
  - O p50 da cadeia cai 125 µs em 2 de 3 pares.
  - O p99 e o máximo caem 125 µs em 3 de 3 pares.
- **192 kHz guarda 0:** o acréscimo cai 94–136 µs em 3 de 3 pares. Mesmo assim, o total da cadeia fica igual em 2 de 3 pares, porque o direto do mesmo passo subiu 100–126 µs.
- Classificação: **hipótese** (sustentada por 1 boot, 1 abertura por taxa, 27 cliques por passo).

**O que rodou:**
- pacote #0178, commit b2a9602;
- Quantum ES 2 em usb0 xhci0@0x1f00200000, porta 2;
- 1 boot, 1 `rig taxa` por taxa;
- cadeia vazia, sem folgas;
- A/B na mesma abertura: S1, S2, S1, S2…, 4 pares de 6,4 s, 27 cliques por passo.

**Passo de aquecimento:** o 1º passo de cada A/B (sempre S1) herda a fila do início.
- Fica de +750 a +1000 µs acima dos outros passos.
- Tem anel máximo de 1125 µs e `fila_pcm` média de 410–590 µs.
- Ficou FORA das tabelas abaixo (par 1 excluído).
- **Defeito do roteiro:** o S1 vinha sempre primeiro. O próximo A/B alterna a ordem e descarta um passo de aquecimento.

**S2 − S1 por par** (pares 2, 3 e 4; µs; 27 cliques por passo, 6,4 s por passo; p50 = mediana dos 27 cliques do passo):

| Taxa kHz | N quadros (bloco µs) | Guarda µs | Cadeia p50 | Cadeia p99 (= máx) | Acréscimo p50 | Direto p50 | Acúmulo máx na entrada S1 → S2 |
|---|---|---|---|---|---|---|---|
| 48 | 6 (125) | 0 | −125, −124, 0 | −125, −125, −125 | −125, −165, +40 | −21, +20, −41 | 250 → 145 |
| 96 | 12 (125) | 0 | −2, −125, −124 | −125, −125, −125 | −3, −106, −123 | 0, −20, −2 | 250 → 135 |
| 192 | 24 (125) | 0 | −125, 0, 0 | −1, −2, +1 | −136, −94, −111 | +17, +100, +126 | 244 → 130 |
| 48 | 6 (125) | 125 | −124, −125, −125 | −125, −126, −124 | −102, −104, −145 | −1, −20, +20 | 250 → 145 |
| 96 | 12 (125) | 125 | −1, −124, −124 | −125, −125, −125 | −10, −33, −20 | +10, +11, −11 | 239–250 → 135 |
| 192 | 24 (125) | 125 | −125, −124, −124 | 0, −124, −125 | −141, −125, −97 | +22, +5, −26 | 244 → 125–130 |

**Mediana das diferenças pareadas × diferença das medianas:**
- Sem o par 1, as duas coincidem (±20 µs) em todas as combinações.
- Com o par 1 elas se separam. Por exemplo, a cadeia p50 a 192 kHz guarda 0 dá −62 µs (mediana das diferenças) contra −125 µs (diferença das medianas).
- A mediana de 3 ou 4 valores que só podem ser 0 ou −125 não descreve o efeito. O que descreve é a contagem de pares (13 de 18).

**Mecanismo (hipótese):**
- **Acúmulo na entrada:** o S1 deixa juntar até 2 blocos (244–250 µs); o S2, até um pouco mais de 1 bloco (125–145 µs). Vale em 24 de 24 pares.
- **Onde aparece a diferença:** os 125 µs aparecem na parte [4] da decomposição (escrita → 2º retorno), não na [1a] (espera do bloco).
  - A escrita do S2 sai dezenas de µs antes, e às vezes isso basta para pegar uma oportunidade de saída mais cedo.
  - **Hipótese:** o resultado (0 ou −125) depende de onde a escrita cai em relação ao prazo do microquadro de saída. Isso é o assunto das etapas (5) e (6).
- **[1a] (S2 − S1, p50):**

  | Taxa kHz | Guarda 0 µs | Guarda 125 µs |
  |---|---|---|
  | 48 | 0 | 0 |
  | 96 | −10 | −41 |
  | 192 | −32 | −11 |

- **Leituras parciais da captura** (do total de leituras):

  | Taxa kHz | Leituras parciais |
  |---|---|
  | 48 | 6–7% |
  | 96 | 53–58% |
  | 192 | 93–95% |

  A 48 kHz quase toda leitura é um pacote inteiro: S1 e S2 escrevem quase no mesmo instante, e o desfecho fica por conta da fase da abertura.

**Integridade (só contagens; continuidade e conteúdo NÃO medidos):**
- **S2:** quadros processados = quadros lidos em 24 de 24 passos.
- **S1:** deixa 0–3 quadros (menos que N) esperando o próximo bloco. É o esperado.
- **Quadros por passo:** entre 0,9998 e 1,0001 × (6,4 s × taxa).
- **Pacotes N+1:** de 0 a 9 leituras de N+1 por passo, executadas como bloco de N+1.
- **Contadores:** erros, underruns, perdas e violações = 0; 27 de 27 cliques em todos os passos.
- **DIAG:**
  - os pacotes IN trazem só N e N+1;
  - o feedback ficou em exatamente 6, 12 e 24,000 amostras por microquadro.

**O que estes dados NÃO dão:**
- **Percentis:** com 27 cliques, o p99 é o máximo e o p99,9 não é estimável.
  - Não há distribuição completa por clique, só p50/p95/p99/máx.
  - O jitter é só o "pior dentro do patamar".
- **Ordem do roteiro:** o par 1 é sempre aquecimento do S1, então S1 × S2 nunca foi medido em ordem trocada.
- **Contadores de atraso:** não há LATE_JUMPS nem atrasos em pacote já concluído (`late_done`) por passo.
  - A DIAG só cobre a última rodada.
  - O `late_done` não existia no #0178.
- **Sequência das amostras:** não dá para verificar continuidade, duplicação, inversão nem enchimento; só há contagens.
- **Instantes:** não há T0–T10, nem o microquadro de saída usado, nem a margem até o prazo do controlador.
- **Filas:** a ocupação só tem mín/média/máx no instante da escrita, sem distribuição.
- **Variação entre aberturas e boots:** fora do escopo deste pacote (é o P3).

## Rodadas longas da guarda 0 (P1, #0176, out/testes/20261204-152450/rig_p1)

**Conclusão:** a guarda 0 ficou estável nas três taxas (48, 96 e 192 kHz), em rodadas de 60 s, sem erro, underrun, perda ou clique
perdido. Ela passa a hipótese sustentada por duas medidas.

**O que rodou:**
- pacote #0176, commit cf6eb81;
- Quantum ES 2 em usb0 xhci0@0x1f00200000 porta 2, high-speed;
- kernel normal, 1 boot; a taxa é trocada por `rig taxa` (reinício completo do fluxo), na ordem 96, 192, 48 kHz;
- rig de usuário com bloco FIXO de N = 1 microquadro;
- cadeia vazia, tela=0, sem folgas (prime=0, fila=1), loopback Main 1 → entrada 1;
- uma rodada fixa de 60 s por guarda (`rig vivo ... malha`), seguida da DIAG.

**Siglas e estatísticas:**
- **guarda:** quanto o rig escreve à frente do pacote de saída em curso, no modo tardio. 0 = o primeiro pacote ainda não concluído.
- **p50:** mediana. **p99:** quase o pior caso (1 clique em 100 passa disso).
- **direto:** clique escrito → 1º retorno (só o transporte).
- **cadeia:** 1º retorno → 2º retorno (captura, cadeia vazia e saída do rig).
- **acréscimo:** cadeia − direto, por clique.
- **LATE_JUMPS (pulos da janela):** quantas vezes, com o fluxo contínuo, havia áudio esperando mas a janela de escrita já tinha passado
  da guarda. O cursor do modo tardio então pula para o primeiro pacote ainda permitido. 0 = nenhum pulo.
- **N+1:** pacote com 1 quadro a mais que o nominal.
- **ppm:** partes por milhão.

| taxa (kHz) | N (quadros) / bloco (µs) | guarda (µs) | cliques / rodada (s) | direto p50 / p99 (µs) | cadeia p50 / p99 (µs) | acréscimo p50 / p99 (µs) | erros / underruns / perdas | LATE_JUMPS | fila mínima (pacotes) | estável? |
|---|---|---|---|---|---|---|---|---|---|---|
| 48 | 6 / 125 | 0 | 297 / 60 | 1626 / 1731 | 1750 / 1875 | 124 / 353 | 0 / 0 / 0 | 0 | 1 | sim |
| 48 | 6 / 125 | 125 | 297 / 60 | 1627 / 1732 | 1750 / 1875 | 123 / 352 | 0 / 0 / 0 | 6 | 2 | sim |
| 96 | 12 / 125 | 0 | 297 / 60 | 1398 / 1505 | 1500 / 1625 | 112 / 341 | 0 / 0 / 0 | 0 | 1 | sim |
| 96 | 12 / 125 | 125 | 297 / 60 | 1826 / 1940 | 2000 / 2000 | 154 / 279 | 0 / 0 / 0 | 12 | 2 | sim |
| 192 | 24 / 125 | 0 | 297 / 60 | 1372 / 1476 | 1499 / 1624 | 122 / 316 | 0 / 0 / 0 | 0 | 1 | sim |
| 192 | 24 / 125 | 125 | 297 / 60 | 1460 / 1565 | 1624 / 1626 | 149 / 279 | 0 / 0 / 0 | 24 | 2 | sim |

**Guarda 0 contra o #0175** (mesma régua; o #0175 é a varredura de 17 cliques em 4 s; a diferença é #0176 − #0175):

| taxa (kHz) | N (quadros) | direto p50 #0175 → #0176 (µs) | diferença (µs) | cadeia p50 #0175 → #0176 (µs) | diferença (µs) |
|---|---|---|---|---|---|
| 48 | 6 | 1564 → 1626 | +62 | 1749 → 1750 | +1 |
| 96 | 12 | 1388 → 1398 | +10 | 1500 → 1500 | 0 |
| 192 | 24 | 1241 → 1372 | +131 | 1375 → 1499 | +124 |

- A estabilidade se repete. O valor muda em patamares de 125 µs (1 microquadro) conforme a fase em que o fluxo abriu: a 192 kHz subiu um
  patamar.
- O menor valor medido continua sendo o do #0175. Isso é "o menor medido", não um valor garantido.

**Quadros por pacote IN (DIAG, rodada da guarda 0, ~68 s de fluxo):**

| taxa (kHz) | N nominal (quadros) | pacotes com N | pacotes com N+1 | pacotes com N−1 | N+1 por segundo | deriva (ppm) |
|---|---|---|---|---|---|---|
| 48 | 6 | 548284 | 75 | 0 | ~1,1 | ~22 |
| 96 | 12 | 550344 | 146 | 0 | ~2,1 | ~22 |
| 192 | 24 | 550052 | 298 | 0 | ~4,3 | ~22 |

- O OUT espelha o IN.
- O feedback ficou em 6,000/12,000/24,000 quadros por microquadro (mínimo = média = máximo, ~8600 leituras). Com 3 casas decimais,
  22 ppm não aparecem.
- Leituras da captura pelo rig: ~8% das leituras a 48 kHz trazem pacote PARCIAL (de 1 a 5 quadros). É aí que o bloco variável (S2) pode
  diferir do fixo.
- Decomposição (p50): [1a] espera do bloco 62–83 µs; software, cadeia e escrita ≤ 1 µs; o resto é [4], da escrita ao 2º retorno.

**Não medido / pendente:**
- só bloco fixo (S1); o bloco variável (S2) é o P2;
- os LATE_JUMPS = N na guarda 125 µs ainda não têm explicação (o P4, #0179, mostra que todos caem nos primeiros 10 s do fluxo);
- só 1 boot por taxa: a distribuição dos patamares entre aberturas não foi medida (medida no P3, #0179);
- 44,1, 88,2 e 176,4 kHz estão fora do escopo (decisão do usuário).

## Tabela principal (#0175, out\testes\20261204-080039\rig_192u)

Pastas: `v48000`, `v96000`, `v192000` (varredura) e `t*`/`d*` (DIAG). Ordem da rodada: 96k, 192k, 48k.

| taxa / N | guarda | direto p50 / p99 | cadeia p50 / p99 | acréscimo p50 / p99 | erros / underruns / perdas | estável? |
|---|---|---|---|---|---|---|
| 48 kHz / N=6 | 125 µs | 1669 / 1731 µs | 1874 / 1875 µs | 205 / 249 µs | 0 / 0 / 0 | sim |
| 48 kHz / N=6 | **0** | 1564 / 1607 µs | 1749 / 1750 µs | 186 / 248 µs | 0 / 0 / 0 | sim (17 cliques) |
| 96 kHz / N=12 | 125 µs | 1523 / 1575 µs | 1625 / 1750 µs | 102 / 301 µs | 0 / 0 / 0 | sim |
| 96 kHz / N=12 | **0** | 1388 / 1429 µs | 1500 / 1625 µs | 111 / 290 µs | 0 / 0 / 0 | sim (17 cliques) |
| 192 kHz / N=24 | 125 µs | 1414 / 1501 µs | 1500 / 1625 µs | 86 / 263 µs | 0 / 0 / 0 | sim |
| 192 kHz / N=24 | **0** | 1241 / 1278 µs | 1375 / 1375 µs | 133 / 206 µs | 0 / 0 / 0 | sim (17 cliques) |

- **Piso da varredura:** guarda 0 µs nas três taxas. Nenhum passo foi instável ("margem N/A": a varredura chegou ao mínimo sem falhar).
- Com 17 cliques, o p99 é praticamente o máximo.

**DIAG de cada taxa** (abertura e fim):
- GET_CUR igual à taxa pedida e clock válido nas três;
- IN sem pacotes vazios: 48k 144–168 B (6–7 quadros); 96k 288–312 B (12–13); 192k 576–600 B (24–25);
- OUT 6–7 / 12–13 / 24–25 quadros por pacote;
- feedback 6,000 / 12,000 / 24,000;
- 0 erros e 0 underruns;
- reinício do fluxo: 96k 1164 ms, 192k 1717 ms, 48k 1687 ms.

**Pico por canal na DIAG "depois":** c1=712 (0,0%) é o ruído de fundo, não o clique.
- O `rig diag` zerava o pico e lia 2 s depois, sem clique nesse intervalo.
- Corrigido no código depois do #0175: sem a opção `zera`, a DIAG cobre a varredura inteira, desde a abertura.

**As 3 FALHAs do resumo (`taxa_N: codigo 1`) eram do roteiro, não do rig:** as três trocas de taxa deram certo.
- O `grep` do sh procura texto simples, sem `^` e sem tratar aspas: `'^OK taxa'` procurava o texto `'^OK` ao pé da letra.
- O check agora é "nenhuma linha FALHA no resultado do `rig taxa`": `ckeq taxa_N 0 "$(grep -c FALHA ...)"`.
- Conferido no QEMU: sem FALHA dá OK; com FALHA real, ou sem o arquivo, dá FALHA.

## Todos os passos (#0175)

Valores em µs: direto p50 / cadeia p50 / acréscimo p50. Todos os passos estáveis, com 0 erros, underruns, perdas e violações.

| guarda | 48 kHz / N=6 | 96 kHz / N=12 | 192 kHz / N=24 |
|---|---|---|---|
| 1000 | 2523 / 2749 / 226 | 2388 / 2500 / 112 | 2267 / 2375 / 108 |
| 875 | 2460 / 2500 / 40 | 2262 / 2375 / 112 | 2241 / 2375 / 133 |
| 750 | 2314 / 2499 / 186 | 2118 / 2250 / 131 | 2054 / 2249 / 191 |
| 625 | 2252 / 2374 / 123 | 2022 / 2125 / 103 | 1841 / 2000 / 158 |
| 500 | 2085 / 2125 / 59 | 1887 / 2000 / 113 | 1789 / 1875 / 98 |
| 375 | 1940 / 2124 / 185 | 1762 / 1875 / 113 | 1809 / 2000 / 181 |
| 250 | 1814 / 1999 / 184 | 1607 / 1750 / 144 | 1607 / 1750 / 142 |
| 125 | 1669 / 1874 / 205 | 1523 / 1625 / 102 | 1414 / 1500 / 86 |
| 0 | 1564 / 1749 / 186 | 1388 / 1500 / 111 | 1241 / 1375 / 133 |

## Leitura

**Por que as taxas dão números parecidos.**
- O bloco é sempre 1 microquadro (125 µs), e o USB anda em microquadros nas três taxas.
- A fila, o escalonamento e a ida e volta pelo USB custam o mesmo tempo em qualquer taxa.
- O que depende da taxa é o que a Quantum faz em amostras: filtros do DAC e do ADC e buffers internos. Isso encolhe quando a taxa sobe.

Na guarda 0, o direto cai 176 µs de 48 para 96 kHz (1564 → 1388) e 147 µs de 96 para 192 kHz (1388 → 1241).

**Estimativa, não é medida.**
- Suponha que a parte da Quantum seja um número fixo de amostras, S.
- A queda de 48 para 96 kHz vale S/96000 = 176 µs, o que dá S ≈ 17 amostras: ≈ 350 µs a 48k e ≈ 90 µs a 192k.
- A parte fixa ficaria em ≈ 1,15–1,2 ms: o USB, o host e o que a Quantum não faz em amostras.
- O modelo não fecha exato. Ele prevê −88 µs de 96 para 192 kHz e saíram −147 µs, com só 17 cliques por taxa. Vale só como ordem de grandeza.

**Cadeia e acréscimo.**
- A cadeia é quantizada em 125 µs: o p50 cai exatamente 125 µs por passo de guarda, nas três taxas.
- Ou seja, a guarda é tempo puro na fila de saída.
- O acréscimo da cadeia sobre o direto, p50 de 40 a 226 µs, é a espera pelo bloco somada ao arredondamento para o microquadro.

**O que sobra no piso.** Decomposição na guarda 0, p50, com os cliques casados com o log do rig:

| parcela | 48 kHz | 96 kHz | 192 kHz |
|---|---|---|---|
| [1a] espera do bloco (posição da amostra no bloco) | 62 µs | 72 µs | 57 µs |
| [1b] software do laço do rig | 0 µs (máx 60) | 7 µs (máx 51) | 0 µs (máx 64) |
| [2] cadeia + [3] chamada de escrita | ≤ 1 µs | ≤ 1 µs | ≤ 1 µs |
| [4] escrita → 2º retorno (fila + USB + hardware + volta) | 1627 µs | 1499 µs | 1253 µs |
| TOTAL da cadeia | 1749 µs | 1500 µs | 1375 µs |

- Praticamente tudo é a parcela [4], o caminho pelo USB e pela Quantum.
- O software do rig custa perto de zero, e a espera do bloco é no máximo 1 microquadro.
- Daqui para baixo, só há três caminhos:
  - menos microquadros entre a escrita e a saída (a guarda já está em 0);
  - uma taxa mais alta (menos tempo nos filtros da Quantum);
  - outro aparelho.

**A guarda 0 é segura? Ainda não está provado.**

A favor:
- os 51 cliques (3 × 17) voltaram todos, no patamar;
- 0 erros, 0 underruns e 0 violações em 3 × 4,4 s, cerca de 105 mil pacotes de saída.

Contra:
- 17 cliques por taxa é pouco: com 0 falhas em 17, o limite de 95% (regra de 3) ainda admite até ~18% de cliques ruins por taxa
  (~6% somando as três);
- não ficou registrado se o cursor do modo tardio precisou pular (LATE_JUMPS), o que diria se a escrita chegou depois da janela.

Por que pode funcionar:
- no modo tardio há um evento a cada pacote de saída, então o "último pacote concluído" está sempre em dia;
- pelo resultado, o xHC parece ler os dados do pacote só na hora de enviar; o mecanismo não está confirmado.

Próximo passo sugerido:
- rodadas fixas longas na guarda 0, por exemplo 60 s por taxa (~250 cliques), primeiro sem e depois com carga de CPU;
- registrar LATE_JUMPS e LATE_MIN_DEPTH;
- a mesma rodada na guarda 125 µs, para comparar.

**Comparação com rodadas anteriores na mesma régua.**

| pacote | taxa | guarda | direto | cadeia | acréscimo |
|---|---|---|---|---|---|
| #0169 | 48 kHz | 125 µs | 1731 µs | 1874 µs | 143 µs |
| #0175 | 48 kHz | 125 µs | 1669 µs | 1874 µs | 205 µs |
| #0172 | 192 kHz | 125 µs | 1444 µs | 1625 µs | 181 µs |
| #0175 | 192 kHz | 125 µs | 1414 µs | 1500 µs | 86 µs |

- A 48 kHz a cadeia é a mesma.
- A 192 kHz a cadeia mudou 1 patamar de microquadro (125 µs), o que depende da fase em que o fluxo abriu.

### Rodadas anteriores (comparação)

| taxa / N | direto p50 | cadeia p50 | cadeia p99 | acréscimo p50 / p99 | perdas | estável? | origem |
|---|---|---|---|---|---|---|---|
| 48 kHz / N=6, varredura | 1731 µs | 1874 µs | N/A (a varredura dava p95 do direto: 1774) | 143 / 331 µs | 0 | sim, de 1000 a 125 µs | #0169, out\testes\20261203-213416\rig_folgas\varre_n6 |
| 48 kHz / N=6, rodada fixa de 15 s | 1815 µs | 1997 µs | 2001 µs | 141 / 290 µs | 0 | sim (0 violações) | #0169, rig_folgas\n6_sem |
| 192 kHz / N=24, varredura | 1444 µs | 1625 µs | 1626 µs | 181 / 238 µs | 0 erros, 0 underruns | sim, de 1000 a 125 µs | #0172, out\testes\20261204-064556\rig_192u\v192000 |

## Referências que NÃO são a mesma régua (não misturar com a tabela)

Estes números ajudam a ler a tabela, mas vêm de outro caminho:
- **48 kHz, kernel normal, S0** (clique da thread de medida, sem rig), guarda 125 µs: mediana 1,81 ms.
  - Origem: #0167 boot 1, out\testes\20261203-205432\rig_microframe\s0_48k.
- **48 kHz, passagem INLINE** (cadeia vazia dentro da thread de áudio, sem rig de usuário), guarda 125 µs:
  - direto 1749 µs, pela passagem 2000 µs (p99 2001), acréscimo 250 µs.
  - Origem: #0167 boot 1, rig_microframe\s1i_48k_n6.
- **96 kHz, kernel-rig, passagem INLINE**, guarda 125 µs:
  - direto 1374 µs, pela passagem 1500 µs (p99 1500), acréscimo p50 126 µs, jitter 5 µs, estável nos 4 leads.
  - Origem: #0167 boot 2, out\testes\20261203-211013\rig\taxas.txt.
  - Nos outros leads o acréscimo varia entre 0, 126 e 250 µs, conforme a fase: é quantizado em 125 µs.
  - É o kernel-rig (outro kernel) e a passagem inline, não o rig de usuário.
- **96 kHz, kernel-rig, S0** (thread de medida): 2,8–3,1 ms, com picos de 200–300 ms e erros +1/+2 em 3 dos 4 leads.
  - Origem: #0167 boot 2.
  - Não é comparável ao inline (método diferente).
- **Inválidos por defeito do rig de usuário (não usar):** 48 kHz/N=6 do #0166 e do #0167 (direto ~9,6–10,4 ms).
  - Era a varredura bombeando o acúmulo entre passos até o teto de 8 ms.
  - Corrigido no #0169 (docs/RIG.md §13.10).

## Outros N a 48 kHz (rig de usuário, sem folgas, guarda 125 µs, #0169)

| N | cadeia p50 | acréscimo p50 / p99 | perdas |
|---|---|---|---|
| 16 | 2124 µs | 374 / 518 µs | 0 |
| 32 | 2499 µs | 707 / 833 µs | 0 |
| 32 com folgas (prime=1, fila=32) | 2374 µs | 688 / 832 µs | 0 |

## #0201: AutoConfig a 48 kHz e custo dos plugins no Pi (colheita 20261205-211941; só dado medido no LeanOS)

**Régua:** 48 kHz, N = 6 amostras por microquadro, cadeia vazia (degrau D0), Pi 500 + Quantum ES 2 (usb0 xhci0 porta 2), 1 rodada do `autoconf` com 101 passos de 30 s (147 cliques por passo), `percentil_def` = posto mais próximo (posto = ceil(n·p), igual ao rig; p99 por passo é exploratório: p99 pede N ≥ 100 e p99,9 N ≥ 1000). Dados: `docs/resultados_quantum.json`, chaves `autoconf48_0201` e `plugins_pi_0201` (aditivas). O commit do pacote #0201 não está registrado nos arquivos da colheita. `rig_core1` e `update_*` dessa pasta são do #0200 (herdados) e não entram aqui.

### Piso e carga de operação por candidato (medido; carga em µs por microquadro, µs/mf)

| candidato | guarda (µs) | piso: cadeia p50 (µs) | carga de operação (µs/mf) | base da carga | recuperação |
|---|---|---|---|---|---|
| S2 (bloco variavel) | 0 | 1749 | 116.75 | agregacao | recupera |
| S1 N=1mf | 0 | 1750 | 116.75 | agregacao | recupera |

### p50 e p99 da cadeia por candidato (guarda 0 µs; passos de 30 s; p99 por passo exploratório, 147 cliques)

| candidato | carga (µs/mf) | passos (N) | p50 mín–máx (µs) | p99 exploratório mín–máx (µs) | íntegros |
|---|---|---|---|---|---|
| s2 | 0 | 6 | 1749–1750 | 1750–1875 | 6 de 6 |
| s2 | 116.7 | 15 | 1750–1875 | 1875–2000 | 15 de 15 |
| s1n1 | 0 | 7 | 1750–1875 | 1875–1876 | 6 de 7 |
| s1n1 | 116.7 | 21 | 1874–2000 | 1875–2001 | 21 de 21 |

A carga 116,7 µs/mf é a carga de operação (116,75 µs/mf no relatório, arredondada no CSV); nela ficam os passos da fase 4 (3 passos × 5 aberturas) e das fases anteriores. Passos íntegros em toda a rodada: 98 de 101 (3 FALHA de integridade).

### Fronteiras (medidas; resolução da grade em µs/mf)

- S2: latencia: comeca entre 85.90 e 93.70 us/mf (resolucao 7.80; a 93.70 us/mf: cadeia p50 1874 us (carga 0: 1749 us)); distancia do ponto -30.85 us/mf (-24.7% do microquadro)
- S2: previsibilidade: nao alcancada ate 123.70 us/mf (limite inferior); distancia do ponto >= +6.95 us/mf (+5.6% do microquadro)
- S2: agregacao: comeca entre 123.00 e 123.70 us/mf (resolucao 0.70; a 123.70 us/mf: 10.32% das chamadas com mais de 1 microquadro (limiar 1%)); distancia do ponto +6.25 us/mf (+5.0% do microquadro)
- S2: integridade: nao alcancada ate 123.70 us/mf (limite inferior); distancia do ponto >= +6.95 us/mf (+5.6% do microquadro)
- S1 N=1mf: latencia: comeca entre 62.50 e 70.30 us/mf (resolucao 7.80; a 70.30 us/mf: cadeia p50 1874 us (carga 0: 1750 us)); distancia do ponto -54.25 us/mf (-43.4% do microquadro)
- S1 N=1mf: previsibilidade: nao alcancada ate 123.70 us/mf (limite inferior); distancia do ponto >= +6.95 us/mf (+5.6% do microquadro)
- S1 N=1mf: agregacao: comeca entre 123.00 e 123.70 us/mf (resolucao 0.70; a 123.70 us/mf: 22.40% das chamadas com mais de 1 microquadro (limiar 1%)); distancia do ponto +6.25 us/mf (+5.0% do microquadro)
- S1 N=1mf: integridade: nao alcancada ate 123.70 us/mf (limite inferior); distancia do ponto >= +6.95 us/mf (+5.6% do microquadro)
- (ponto escolhido S1 N=1mf) recuperabilidade: recupera depois de 125.00 us/mf: distancia do ponto >= +8.25 us/mf (limite inferior: uma so sobrecarga testada)

### Camada 3 (dado independente: aberturas reservadas) — medida

- OK: 6 passos de 6; integros sim; p50 [1876, 1875, 1999, 1875, 1875, 1875] us na faixa 1875..1999 us +-67: sim; p99 2000 us (confirmacao 2000): sim
- Camada 2 (outro boot) e camada 5 (soak) NÃO medidas; camada 1 e camada 4 parciais.

### Recuperabilidade (fase 3; sobrecarga = 1ª carga com perda real) — medida

- S2 (bloco variavel) (1a perda real na fase 2: nenhuma): recupera (sobrecarga 125.00 us/mf; 3o passo de carga 0 no estado inicial)
- carga 0 inicial: cadeia p50 1750 us, fila PCM (mediana das amostras) 41 us; sobrecarga 125.00 us/mf (1a com perda real): perdas 3006, fila PCM maior 8000 us
- recuperacao 1: cadeia p50 1750 us (volta ao inicial), integridade OK; fila PCM pico 83 us, nivel final 41 us (limiar 166 us) => sem pico, volta em 1.0 s
- recuperacao 2: cadeia p50 1750 us (volta ao inicial), integridade OK; fila PCM pico 83 us, nivel final 41 us (limiar 166 us) => sem pico, volta em 1.0 s
- recuperacao 3: cadeia p50 1750 us (volta ao inicial), integridade OK; fila PCM pico 83 us, nivel final 41 us (limiar 166 us) => sem pico, volta em 1.0 s
- S1 N=1mf (1a perda real na fase 2: nenhuma): recupera (sobrecarga 125.00 us/mf; 3o passo de carga 0 no estado inicial)
- carga 0 inicial: cadeia p50 1875 us, fila PCM (mediana das amostras) 0 us; sobrecarga 125.00 us/mf (1a com perda real): perdas 9417, fila PCM maior 125 us
- recuperacao 1: cadeia p50 1875 us (volta ao inicial), integridade OK; fila PCM pico 0 us, nivel final 0 us (limiar 125 us) => sem pico, volta em 1.0 s
- recuperacao 2: cadeia p50 1875 us (volta ao inicial), integridade OK; fila PCM pico 0 us, nivel final 0 us (limiar 125 us) => sem pico, volta em 1.0 s
- recuperacao 3: cadeia p50 1875 us (volta ao inicial), integridade OK; fila PCM pico 0 us, nivel final 0 us (limiar 125 us) => sem pico, volta em 1.0 s

### Custo dos plugins LOPS no Pi (`rig sim`, N = 6000 blocos de 64 amostras, 48000 Hz, orçamento 1333 µs por bloco)

| plugin | média (µs) | p50 (µs) | p99 (µs) | pior bloco (µs) | pior (% do bloco) | blocos > 50 % | blocos > 100 % |
|---|---|---|---|---|---|---|---|
| gate (so) | 0.7 | 0.7 | 0.7 | 0.8 | 0.1 | 0 | 0 |
| 1 eq | 0.6 | 0.6 | 0.6 | 0.8 | 0.1 | 0 | 0 |
| gate + 3 eq | 1.4 | 1.4 | 1.5 | 2.8 | 0.2 | 0 | 0 |
| octave -12 st | 11.2 | 1 | 646.6 | 647.9 | 48.6 | 0 | 0 |
| octave +12 st | 21.3 | 1 | 646.8 | 648 | 48.6 | 0 | 0 |
| octave +7 st | 11.8 | 1.1 | 646.7 | 648.4 | 48.6 | 0 | 0 |
| delay padrao | 5.3 | 5.3 | 5.4 | 6.5 | 0.5 | 0 | 0 |
| delay 0-100 detune 50 | 5.1 | 5.2 | 5.2 | 6.4 | 0.5 | 0 | 0 |

Critério do octave (pré-registrado, 2026-12-05): pior bloco > 50 % do orçamento OU qualquer bloco > 100 % = FALHA. Resultado: RESULTADO plugins_custo OK 8/8; o pior bloco do octave fica em 48,6 % do bloco (1,4 ponto percentual abaixo do limite).

## #0202: AutoConfig a 96 kHz e custo dos plugins no Pi (colheita 20261206-084913, commit ab6c14b; só dado medido no LeanOS)

**Régua:** 96 kHz, N = 12 amostras por microquadro, cadeia vazia (degrau D0), Pi 500 + Quantum ES 2 (usb0 xhci0 porta 2), 1 rodada do `autoconf` com 111 passos de 30 s (147 cliques por passo), `percentil_def` = posto mais próximo (posto = ceil(n·p), igual ao rig; p99 por passo é exploratório: p99 pede N ≥ 100, p99,9 N ≥ 1000). Dados: `docs/resultados_quantum.json`, chaves `autoconf96_0202` e `plugins_pi_0202` (aditivas). Higiene: 0 arquivos de resultado idênticos a colheita anterior; p50 recalculado dos cliques = `patamares.txt` em todos os passos. `update_dados` e `rig_core1` desta pasta são de colheitas anteriores (herdados) e não entram aqui.

### Comparativo por taxa na mesma tabela (autoconf, guarda 0 µs; p50 da cadeia em µs; passos de 30 s)

| taxa (Hz) | N (amostras/mf) | candidato | passos (N) | p50 carga 0 (µs) | p50 carga de operação (µs) | carga de operação (µs/mf) | íntegros |
|---|---|---|---|---|---|---|---|
| 48000 | 6 | S2 | 34 | 1749–1750 | 1750–1875 | 116.75 | 33 de 34 |
| 48000 | 6 | S1 N=1mf | 42 | 1750–1875 | 1874–2000 | 116.75 | 40 de 42 |
| 96000 | 12 | S2 | 42 | 1500–1624 | 1500–1750 | 116.15 | 41 de 42 |
| 96000 | 12 | S1 N=1mf | 34 | 1375–1625 | 1500–1750 | 116.15 | 33 de 34 |
| 192000 | — | — | — | — | — | — | ERRATA (2026-12-06): o autoconf do #0200 rodou a 192 kHz (N = 24); ver a seção "#0200: AutoConfig a 192 kHz" e o comparativo no fim deste arquivo |

Leitura (hipótese H1, taxa desloca o piso de latência da cadeia vazia): sustenta: S2 sai de 1749–1750 µs (48 kHz, carga 0) para 1500–1624 µs (96 kHz); refutaria: p50 de 96 kHz dentro da faixa de 48 kHz entre aberturas (a variação entre aberturas já é de 2–4 patamares de 125 µs, e esta é 1 rodada, 1 boot por taxa); teste: ≥ 3 boots por taxa, S1 e S2 na mesma abertura (varredura de aberturas).

### Piso e carga de operação por candidato (medido; carga em µs por microquadro, µs/mf)

| candidato | guarda (µs) | piso: cadeia p50 (µs) | carga de operação (µs/mf) | base da carga | recuperação |
|---|---|---|---|---|---|
| S2 (bloco variavel) | 0 | 1624 | 116.15 | agregacao | recupera |
| S1 N=1mf | 0 | 1500 | 116.15 | agregacao | recupera |

### p99 exploratório por candidato e carga (guarda 0 µs; 147 cliques por passo)

| candidato | carga (µs/mf) | passos (N) | p50 mín–máx (µs) | p99 exploratório mín–máx (µs) | íntegros |
|---|---|---|---|---|---|
| s2 | 0 | 7 | 1500–1624 | 1500–1626 | 7 de 7 |
| s2 | 116,1 | 21 | 1500–1750 | 1625–1875 | 21 de 21 |
| s1n1 | 0 | 6 | 1375–1625 | 1375–1750 | 6 de 6 |
| s1n1 | 116,1 | 15 | 1500–1750 | 1625–1876 | 15 de 15 |

Passos íntegros em toda a rodada: 109 de 111 (os 2 FALHA são as sobrecargas de 125 µs/mf com perda real: S2 11872 e S1 N=1mf 27092 perdas).

### Fronteiras (medidas; resolução da grade em µs/mf)

- S2: latencia: comeca entre 46.80 e 62.50 us/mf (resolucao 15.70; a 62.50 us/mf: cadeia p50 1624 us (carga 0: 1500 us)); distancia do ponto -69.35 us/mf (-55.5% do microquadro)
- S2: previsibilidade: comeca entre 46.80 e 62.50 us/mf (resolucao 15.70; a 62.50 us/mf: 3 patamares no passo (carga 0: 2)); distancia do ponto -69.35 us/mf (-55.5% do microquadro)
- S2: agregacao: comeca entre 122.40 e 123.00 us/mf (resolucao 0.60; a 123.00 us/mf: chamadas por microquadro 1.14 (carga 0: 1.30; limiar 90%)); distancia do ponto +6.25 us/mf (+5.0% do microquadro)
- S2: integridade: nao alcancada ate 123.70 us/mf (limite inferior); distancia do ponto >= +7.55 us/mf (+6.0% do microquadro)
- S1 N=1mf: latencia: comeca entre 85.90 e 93.70 us/mf (resolucao 7.80; a 93.70 us/mf: cadeia p50 1749 us (carga 0: 1625 us)); distancia do ponto -30.25 us/mf (-24.2% do microquadro)
- S1 N=1mf: previsibilidade: comeca entre 123.00 e 123.70 us/mf (resolucao 0.70; a 123.70 us/mf: 4 patamares no passo (carga 0: 3)); distancia do ponto +6.85 us/mf (+5.5% do microquadro)
- S1 N=1mf: agregacao: comeca entre 122.40 e 123.00 us/mf (resolucao 0.60; a 123.00 us/mf: 2.98% das chamadas com mais de 1 microquadro (limiar 1%)); distancia do ponto +6.25 us/mf (+5.0% do microquadro)
- S1 N=1mf: integridade: comeca entre 123.00 e 123.70 us/mf (resolucao 0.70; a 123.70 us/mf: fila: acumulo 520 us > 375 us (3 blocos)); distancia do ponto +6.85 us/mf (+5.5% do microquadro)

### Camadas — medida

- Camada 1: nao medido (parcial): 124 us/mf invalido sim; carga 0 integra depois sim; S1 N=4mf recusado pela recuperabilidade N/A (nao medida: nenhuma sobrecarga perdeu de verdade (125.00 nao perdeu, 127.00 nao perdeu, 130.00 nao perdeu, 140.00 nao perdeu, 150.00 nao perd
- Camada 2: nao medido (nenhuma busca desta taxa em outro boot ainda; esta ficou registrada)
- Camada 3: OK: 6 passos de 6; integros sim; p50 [1500, 1500, 1500, 1500, 1500, 1500] us na faixa 1500..1750 us +-67: sim; p99 1625 us (confirmacao 1875): sim
- Camada 4: parcial (media (contadores de erro IN/OUT do kernel em 111 passos; integridade: faltando so informativo (H1 sustentada no #0200: faltando 0 em 26/26 pelo MFINDEX; hipotese, nao confirmacao)))
- Camada 5: nao medido (proxima etapa)

### Recuperabilidade (fase 3) — medida

- S2 (bloco variavel) (1a perda real na fase 2: nenhuma): recupera (sobrecarga 125.00 us/mf; 3o passo de carga 0 no estado inicial)
- carga 0 inicial: cadeia p50 1500 us, fila PCM (mediana das amostras) 104 us; sobrecarga 125.00 us/mf (1a com perda real): perdas 11872, fila PCM maior 5333 us
- recuperacao 1: cadeia p50 1500 us (volta ao inicial), integridade OK; fila PCM pico 104 us, nivel final 104 us (limiar 229 us) => sem pico, volta em 1.0 s
- recuperacao 2: cadeia p50 1500 us (volta ao inicial), integridade OK; fila PCM pico 104 us, nivel final 104 us (limiar 229 us) => sem pico, volta em 1.0 s
- recuperacao 3: cadeia p50 1500 us (volta ao inicial), integridade OK; fila PCM pico 104 us, nivel final 104 us (limiar 229 us) => sem pico, volta em 1.0 s
- S1 N=1mf (1a perda real na fase 2: nenhuma): recupera (sobrecarga 125.00 us/mf; 3o passo de carga 0 no estado inicial)
- carga 0 inicial: cadeia p50 1375 us, fila PCM (mediana das amostras) 0 us; sobrecarga 125.00 us/mf (1a com perda real): perdas 27092, fila PCM maior 125 us
- recuperacao 1: cadeia p50 1375 us (volta ao inicial), integridade OK; fila PCM pico 125 us, nivel final 0 us (limiar 125 us) => sem pico, volta em 1.0 s
- recuperacao 2: cadeia p50 1375 us (volta ao inicial), integridade OK; fila PCM pico 0 us, nivel final 0 us (limiar 125 us) => sem pico, volta em 1.0 s
- recuperacao 3: cadeia p50 1375 us (volta ao inicial), integridade OK; fila PCM pico 125 us, nivel final 0 us (limiar 125 us) => sem pico, volta em 1.0 s

### Custo dos plugins LOPS no Pi (`rig sim`, N = 6000 blocos de 64 amostras, 48000 Hz, orçamento 1333 µs por bloco)

O `plugins_custo` rodou com `config` a 48000 Hz também neste pacote de 96 kHz (a linha de configuração do próprio teste diz 48000 Hz): o custo por bloco de 64 amostras não é de 96 kHz.

| plugin | média (µs) | p50 (µs) | p99 (µs) | pior bloco (µs) | pior (% do bloco) | blocos > 50 % | blocos > 100 % |
|---|---|---|---|---|---|---|---|
| gate (so) | 0.6 | 0.6 | 0.6 | 0.7 | 0.1 | 0 | 0 |
| 1 eq | 0.5 | 0.5 | 0.5 | 0.7 | 0.1 | 0 | 0 |
| gate + 3 eq | 1.6 | 1.6 | 1.6 | 2 | 0.1 | 0 | 0 |
| octave -12 st | 11.3 | 1.1 | 646.7 | 647.1 | 48.5 | 0 | 0 |
| octave +12 st | 21.4 | 1.1 | 646.9 | 647.5 | 48.6 | 0 | 0 |
| octave +7 st | 11.7 | 1 | 646.6 | 647.2 | 48.5 | 0 | 0 |
| delay padrao | 5.2 | 5.2 | 5.2 | 5.6 | 0.4 | 0 | 0 |
| delay 0-100 detune 50 | 5.3 | 5.3 | 5.4 | 5.7 | 0.4 | 0 | 0 |
| mute ligado | 0.3 | 0.3 | 0.3 | 0.6 | 0 | 0 | 0 |
| meter | 1 | 1 | 1 | 1.1 | 0.1 | 0 | 0 |
| metronome 120 bpm | 0.4 | 0.4 | 0.8 | 1 | 0.1 | 0 | 0 |
| tuner ligado | 55.6 | 55.8 | 63.8 | 64.2 | 4.8 | 0 | 0 |

12 casos medidos, RESULTADO plugins_custo OK 12/12. Critério do octave (pré-registrado, 2026-12-05): pior bloco > 50 % do orçamento OU qualquer bloco > 100 % = FALHA; pior octave nesta rodada: 48.6 % do bloco. Tuner ligado: média 55,6 µs, pior 64,2 µs (4,8 % do bloco).

## #0200: AutoConfig a 192 kHz (colheita 20261205-185735, commit d0df947; só dado medido no LeanOS) — acrescentado em 2026-12-06

**Errata:** o comparativo publicado antes dizia que o autoconf não rodou a 192 kHz. Rodou: o `autoconf` do #0200 mediu a 192 kHz (`RESULTADO autoconf OK 20/20`, `real_taxa 192000 Hz`). Esta seção traz esses números; o comparativo abaixo foi refeito.

**Régua:** 192 kHz, N = 24 amostras por microquadro, cadeia vazia (degrau D0), Pi 500 + Quantum ES 2, 1 rodada do `autoconf` com 94 passos de 30 s (147 cliques por passo), `percentil_def` = posto mais próximo (igual ao rig; p99 por passo exploratório). Esta colheita não tem `patamares.txt`: o campo `integro` é CALCULADO do `cenarios.csv` (perdas 0, underruns 0, sequência OK, bit a bit OK; sem os contadores de erro IN/OUT do kernel) e o passo é a ordem dentro da medida. Dados: chave `autoconf192_0200` (aditiva).

### Piso e carga de operação por candidato (medido; µs/mf)

| candidato | guarda (µs) | piso: cadeia p50 (µs) | carga de operação (µs/mf) | base da carga | recuperação |
|---|---|---|---|---|---|
| S2 (bloco variavel) | 0 | 1500 | 114.95 | agregacao | nao medida |
| S1 N=1mf | 0 | 1624 | 71.85 | agregacao | recupera |

### p50 e p99 exploratório por candidato (guarda 0 µs; só passos íntegros pelo critério calculado)

| candidato | carga (µs/mf) | passos (N) | p50 (µs) | p99 exploratório (µs) |
|---|---|---|---|---|
| s2 | 0 | 7 | 1125–1625 | 1251–1751 |
| s2 | 114,95 | 21 | 1250–1500 | 1375–1626 |
| s1n1 | 0 | 6 | 1499–1624 | 1501–1626 |
| s1n1 | 71,85 | 15 | 1250–1624 | 1375–1626 |

Passos íntegros (critério calculado): 92 de 94; FALHA: s1n1 123.7 µs/mf (27446 perdas, p50 9376 µs); s2 124 µs/mf (4567 perdas, p50 12001 µs).

Sugerido (medido pelo autoconf): S2 (bloco variavel) com guarda 0 us; carga de operacao 114.95 us/mf (92% do microquadro, fronteira de agregacao - margem 6.25); p99 agrupado da cadeia 1501 us (exploratorio) com 2205 cliques em 5 aberturas a 192000 Hz; sensivel a abertura: sim (2 patamares). Confiança: baixa (nao medida: recuperabilidade).

### Camadas — medida

- Camada 1: nao medido (parcial): 124 us/mf invalido sim; carga 0 integra depois sim; S1 N=4mf recusado pela recuperabilidade N/A (nao medida: o controle negativo (125.00 us/mf) nao perdeu nada)
- Camada 2: nao medido (nenhuma busca desta taxa em outro boot ainda; esta ficou registrada)
- Camada 3: FALHA: 6 passos de 6; integros sim; p50 [1375, 1500, 1500, 1250, 1500, 1500] us na faixa 1375..1500 us +-67: NAO; p99 1625 us (confirmacao 1501): sim
- Camada 4: parcial (media (contadores de erro IN/OUT do kernel em 94 passos; integridade: faltando so informativo (H1 pendente)))
- Camada 5: nao medido (proxima etapa)

Camada 3 FALHA: p50 das aberturas reservadas [1375, 1500, 1500, 1250, 1500, 1500] µs fora da faixa 1375–1500 µs ± 67 µs. Hipótese H (a 192 kHz o p50 entre aberturas varia mais que a faixa pré-registrada): sustenta: 6 aberturas com 4 valores distintos em 250 µs; refutaria: aberturas repetidas com faixa estreita; teste: varredura de aberturas com ≥ 3 boots.

## Comparativo por taxa: 48 / 96 / 192 kHz na mesma tabela (autoconf × aberturas do rig)

Só dado já publicado neste consolidado/JSON; **o método muda por linha** e as linhas de métodos diferentes NÃO são comparáveis entre si. Unidades em µs; guarda 0 µs; `percentil_def` = posto mais próximo.

| taxa (Hz) | método | N (amostras/mf) | unidade (N) | S2 p50, carga 0 (µs) | S1 N=1mf p50, carga 0 (µs) | S2 p50, carga de operação (µs) | S1 N=1mf p50, carga de operação (µs) | p50 mediano (µs) | pacote(s) |
|---|---|---|---|---|---|---|---|---|---|
| 48000 | autoconf (1 rodada, passos de 30 s) | 6 | passos íntegros (carga 0: S2 6, S1 6) | 1749–1750 | 1750–1875 | 1750–1875 (a 116.75 µs/mf) | 1874–2000 (a 116.75 µs/mf) | — | #201 |
| 96000 | autoconf (1 rodada, passos de 30 s) | 12 | passos íntegros (carga 0: S2 7, S1 6) | 1500–1624 | 1375–1625 | 1500–1750 (a 116.15 µs/mf) | 1500–1750 (a 116.15 µs/mf) | — | #202 |
| 192000 | autoconf (1 rodada, passos de 30 s) | 24 | passos íntegros (carga 0: S2 7, S1 6) | 1125–1625 | 1499–1624 | 1250–1500 (a 114.95 µs/mf) | 1250–1624 (a 71.85 µs/mf) | — | #200 |
| 48000 | aberturas do rig (config do rig; sem S1/S2; reabertura no mesmo boot) | 6 (campo n do rig) | aberturas (N=30) | — | — | — | — | 1750 (faixa 1624–2000) | #179 |
| 96000 | aberturas do rig (config do rig; sem S1/S2; reabertura no mesmo boot) | 12 (campo n do rig) | aberturas (N=30) | — | — | — | — | 1500 (faixa 1375–1750) | #179 |
| 192000 | aberturas do rig (config do rig; sem S1/S2; reabertura no mesmo boot) | 24 (campo n do rig) | aberturas (N=30) | — | — | — | — | 1375 (faixa 1125–1625) | #179 |

Como ler (hipótese): as linhas de autoconf (48, 96 e 192 kHz) usam o mesmo método e podem ser lidas lado a lado; as linhas do rig dizem só onde cai o p50 por abertura, não S1 vs S2. Diferença entre taxas dentro do mesmo método tem 1 rodada e 1 boot por taxa (autoconf) ou aberturas de boots/pacotes diferentes (rig): não separa taxa de boot. Teste que decide: varredura de aberturas com ≥ 3 boots por taxa e S1/S2 na mesma abertura.

## #0203: custo no Pi dos plugins, carga real e reamostrador (colheita 20261206-092333; só dado medido no LeanOS)


Colheita `20261206-092333` (2026-12-06 12:05:19 | pacote #0203 | sessoes: semente sh plugins_custo plugins_custo_alt carga_real resamp_pi); só medido no LeanOS, N e configuração em cada tabela; hipóteses H1/H2 no fim.

### Conclusão

- Plugins (12, bloco de 64 amostras, 48 kHz, orçamento 1333 µs, N=6000): pior octave 48.6 % do bloco (limite pré-registrado 50 %); tuner 64.3 µs de pior bloco. Variantes: octavesp 111.7 µs (pior bloco, 8.4 % do bloco) e tunerlite 22.4 µs (1.7 % do bloco).
- Carga real (cadeias NAM+IR em 3 núcleos enquanto a Quantum é medida): 45 passos de `rig lead` em 5 cargas, 0 perdas, 0 erros, 0 underruns e nenhuma pausa > 5 ms; jitter 0.11–0.12 ms em todas.
- Reamostrador no Pi: média de 2,9 a 3,0 µs (qualidade 0) e 7,7 a 8,0 µs (qualidade 1) por bloco de 64 amostras da taxa alta, contra 23–63 µs projetados no QEMU; a qualidade 1 passa do limite pré-registrado de ~6 µs de média por reamostrador (8 cadeias a 192 kHz), a qualidade 0 não.

### Custo por plugin no Pi (µs por bloco de 64 amostras; N=6000 blocos; 48 kHz)

| plugin | média (µs) | pior bloco (µs) | pior (% de 1333 µs) | média #0202 (µs) | pior #0202 (µs) | Δ pior (µs) |
|---|---|---|---|---|---|---|
| gate (so) | 0.6 | 0.8 | 0.1 | 0.6 | 0.7 | 0.1 |
| 1 eq | 0.4 | 0.6 | 0.0 | 0.5 | 0.7 | -0.1 |
| gate + 3 eq | 1.5 | 2.8 | 0.2 | 1.6 | 2.0 | 0.8 |
| octave -12 st | 11.3 | 648.0 | 48.6 | 11.3 | 647.1 | 0.9 |
| octave +12 st | 21.4 | 648.0 | 48.6 | 21.4 | 647.5 | 0.5 |
| octave +7 st | 11.7 | 647.9 | 48.6 | 11.7 | 647.2 | 0.7 |
| delay padrao | 5.1 | 6.3 | 0.5 | 5.2 | 5.6 | 0.7 |
| delay 0-100 detune 50 | 5.2 | 6.4 | 0.5 | 5.3 | 5.7 | 0.7 |
| mute ligado | 0.2 | 0.4 | 0.0 | 0.3 | 0.6 | -0.2 |
| meter | 1.0 | 2.2 | 0.2 | 1.0 | 1.1 | 1.1 |
| metronome 120 bpm | 0.4 | 1.0 | 0.1 | 0.4 | 1.0 | 0.0 |
| tuner ligado | 55.5 | 64.3 | 4.8 | 55.6 | 64.2 | 0.1 |

Nota: o #0202 também mediu os plugins a 48 kHz (a linha de configuração do teste diz 48000 Hz); ambos os pacotes são o mesmo teste, então Δ pior mostra a repetibilidade do pior bloco (N=6000), não efeito de taxa. Não há projeção QEMU por plugin no repositório (só do reamostrador, abaixo). Na cadeia de `carga_real` a média (76 µs) fica abaixo do p50 (86 µs): há blocos mais rápidos que a mediana (H: gate fechado em silêncio; teste: repetir com sinal contínuo).

### octave × octavesp e tuner × tunerlite (pior bloco; N=6000; 48 kHz; orçamento 1333 µs)

| plugin | média original (µs) | média alternativo (µs) | pior original (µs) | pior alternativo (µs) | pior alt. (% de 1333 µs) | alt./original (pior) |
|---|---|---|---|---|---|---|
| octave -12 st | 11.3 | 12.5 | 648.2 | 111.8 | 8.4 | 17 % |
| octave +12 st | 21.4 | 22.1 | 648.1 | 111.8 | 8.4 | 17 % |
| octave +7 st | 11.7 | 12.1 | 647.9 | 111.7 | 8.4 | 17 % |
| tuner ligado | 55.6 | 1.2 | 63.9 | 22.4 | 1.7 | 35 % |

### Carga real: custo por processo (`rig sim`, 100 % de ocupação sem pacing, nos núcleos 0–2; µs por bloco de 64 amostras; N=20000, octave N=20000)

| processo | média (µs) | p50 (µs) | p99,9 (µs) | pior (µs) | pior (% de 1333 µs) |
|---|---|---|---|---|---|
| cadeia_c1a (gate nam eq ir delay) | 76.0 | 85.9 | 86.7 | 87.7 | 6.6 |
| cadeia_c2a (gate nam eq ir delay) | 76.0 | 86.0 | 86.8 | 97.5 | 7.3 |
| cadeia_c2b (gate nam eq ir delay) | 76.0 | 86.0 | 86.9 | 90.1 | 6.8 |
| cadeia_c3a (gate nam eq ir delay) | 76.2 | 86.0 | 87.8 | 151.9 | 11.4 |
| cadeia_c3b (gate nam eq ir delay) | 76.2 | 86.0 | 87.4 | 144.1 | 10.8 |
| cadeia_c3c (gate nam eq ir delay) | 76.2 | 86.0 | 87.4 | 115.6 | 8.7 |
| cadeia_c4a (gate nam eq ir delay) | 76.0 | 86.0 | 87.0 | 130.1 | 9.8 |
| cadeia_c4b (gate nam eq ir delay) | 76.0 | 86.0 | 86.9 | 87.7 | 6.6 |
| octave_c4o (octave +7 st) | 11.6 | 1.1 | 647.0 | 652.1 | 48.9 |

### Carga real: o que a Quantum viu (`rig lead modo=tardio kernel`, 9 passos de lead 2500 → 125 µs, 15 cliques por passo)

| carga | passos (N) | perdas (soma) | erros (soma) | underruns (soma) | jitter (ms) | gap_audio (µs) | pausas > 5 ms | mediana do round trip em lead 125 µs (ms) | pico (dBFS) |
|---|---|---|---|---|---|---|---|---|---|
| 0 processos (referência) | 9 | 0 | 0 | 0 | 0.11–0.12 | 39–44 | 0 | 1.71 | -34.9..-22.7 |
| 1 cadeia NAM Full+IR | 9 | 0 | 0 | 0 | 0.11–0.12 | 41–45 | 0 | 1.83 | -20.5..-20.5 |
| 2 cadeias | 9 | 0 | 0 | 0 | 0.11–0.12 | 40–44 | 0 | 1.70 | -34.9..-22.7 |
| 3 cadeias | 9 | 0 | 0 | 0 | 0.12–0.12 | 39–44 | 0 | 1.82 | -20.5..-20.5 |
| 2 cadeias + octave | 9 | 0 | 0 | 0 | 0.11–0.12 | 39–45 | 0 | 1.83 | -20.5..-20.5 |

Observação (dado): o nível de pico muda entre cargas (-34,9..-22,7 dBFS em 0 e 2 cadeias; -20,5 dBFS em 1, 3 e 2+octave), então a margem sobre o limiar de ruído (8,0 vs 22,4 dB) acompanha o nível do sinal de entrada, não o número de processos.

### Reamostrador (`resamp_pi`; `rig sim`; N=20000 blocos de 64 amostras da taxa alta; µs por bloco)

| caso | média (µs) | pior bloco (µs) | pior (% de 1333 µs) | projeção QEMU média / pior (µs) | atraso (ms, medido no PC, não no Pi) |
|---|---|---|---|---|---|
| bypass (referencia) | 0.3 | 1.2 | 0.1 | — | — |
| 192k qualidade 1 | 7.7 | 10.1 | 0.8 | 63,2 / 1076 | 1,44 |
| 192k qualidade 0 | 2.9 | 4.1 | 0.3 | 23,3 / 487 | 0,46 |
| 96k qualidade 1 | 8.0 | 9.2 | 0.7 | 57,5 / 1291 | 1,44 |
| 96k qualidade 0 | 3.0 | 4.1 | 0.3 | — (só razão 4 qualidade 0) | 0,46 |

O atraso do reamostrador não foi medido neste pacote (o `resamp_pi` mede só custo); os 1,44 ms (qualidade 1) e 0,46 ms (qualidade 0) vêm do protótipo no PC (docs/MULTITAXA.md §2), em ida e volta.

### Hipóteses (interpretação, não dado)

- **H1 (a carga real de 3 núcleos não degrada o áudio da Quantum):** sustenta: jitter 0.11–0.12 ms e 0 perdas/erros/underruns/pausas > 5 ms em todas as cargas (critério pré-registrado: jitter com 3 cadeias ≤ referência + 5 µs e sem pausas > 5 ms); refutaria: perda, underrun, pausa > 5 ms ou jitter crescente com o número de processos em outra repetição ou com 8 cadeias; teste: repetir com 4+ processos e ≥ 3 boots, ou com `carga_real` a 96/192 kHz.
- **H2 (o pior bloco do octave é rajada do SOLA e a variante octavesp o espalha):** sustenta: pior bloco 648 → 112 µs com média igual (11–12 µs) em 3 casos; refutaria: pior bloco do octavesp voltar a > 50 % do bloco em N maior ou com carga; teste: octavesp dentro da cadeia sob `carga_real` e N=1e6.
- **H3 (o custo do reamostrador é pequeno frente ao NAM; o preço da multitaxa é o atraso):** sustenta: média 2,9–8,0 µs contra ~76 µs de cadeia (média de `carga_real`); refutaria: média > ~6 µs por reamostrador (critério pré-registrado para 8 cadeias a 192 kHz: 3 × (21,5 + R) × 2 ≤ 166 µs): a qualidade 1 (7,7 µs a 192 kHz) NÃO atende esse critério, a qualidade 0 (2,9 µs) atende; teste: 8 cadeias a 192 kHz com reamostrador de qualidade 0 e 1 no Pi, pior bloco incluído.
- **H4 (o pior bloco do Pi é repetível entre pacotes):** sustenta: pior bloco de cada plugin igual ao #0202 dentro de ~1 µs (coluna Δ pior); refutaria: Δ ≥ 10 % em plugin sem rajada; teste: um 3º pacote igual.

Dados: `docs/resultados_quantum.json`, chaves `plugins_pi_0203` e `custo_pi_0203` (aditivas).


## #0206: NAM + IR, degraus D0–D3, custo por bloco e carga real a bloco 6 (colheita 20261206-143247; só dado medido no LeanOS)

Colheita `20261206-143247` (pacote #0206, commit do pacote 7148859; sessões semente, nam, plugins_custo_bloco, carga_real_b6, plugins_custo_alt_b6, todas com pacote #0206 em `quando.txt`); só medido, N e configuração em cada tabela; hipóteses no fim. `percentil_def`: posto mais próximo, ceil(n·p). `autoconf/real` desta colheita é herdado da colheita 20261206-094413 e **não entra**.

### Conclusão

- **Degraus sem round trip:** 96 de 104 passos de dados são FALHA (192 previstos; causas por sessão d<degrau>r<rodada>: `varre_piso_achado` 24, `vivo_travou` 22). Os passos íntegros têm p50 N/A (0 cliques); não há S2−S1, degrau−D0 nem p99 por patamar.
- **Custo (rig sim, 48 kHz, bloco 6, N 20000):** NAM Full sozinho média 8.3 µs, p50 7.2 µs, pior 30.1 µs (24 % de 125 µs).
- **Carga real a bloco 6:** 45 passos de `rig lead` em 5 cargas (0 a 4 cadeias), 0 perdas em 630 cliques, 0 erros, 0 underruns, nenhuma pausa > 5 ms; jitter máximo 0,12 ms.

### Integridade e custo no laço por degrau (µs por bloco de 6 amostras; orçamento 125 µs)

A carga sintética entra no custo bruto (D0 com 62,5 µs/mf marca ~63 µs): a coluna útil é o líquido (− D0, mesma config e carga). Passos = chamadas de 15 s (rodadas) com linha no `degraus.csv`; íntegros = sem perda, erro, underrun ou falha de sequência; direto p50 só dos íntegros.

| degrau | config | carga (µs/mf) | passos | íntegros | com p50 | P99,9 mediana (µs) | líquido − D0 (µs) | máx pior (µs) | direto p50 (µs, íntegros) |
|---|---|---|---|---|---|---|---|---|---|
| D0 | s1n1 | 0.0 | 5 | 0 | 0 | 0.2 | 0.0 | 0.1 | — |
| D0 | s1n1 | 62.5 | 5 | 0 | 0 | 62.8 | 0.0 | 63.4 | — |
| D0 | s2 | 0.0 | 5 | 0 | 0 | 0.2 | 0.0 | 0.1 | — |
| D0 | s2 | 62.5 | 5 | 0 | 0 | 62.8 | 0.0 | 73.0 | — |
| D1 | s1n1 | 0.0 | 3 | 0 | 0 | 0.2 | 0.0 | 0.4 | — |
| D1 | s1n1 | 62.5 | 3 | 0 | 0 | 62.8 | 0.0 | 62.8 | — |
| D1 | s2 | 0.0 | 3 | 0 | 0 | 0.2 | 0.0 | 0.3 | — |
| D1 | s2 | 62.5 | 3 | 0 | 0 | 62.8 | 0.0 | 73.0 | — |
| D2a | s1n1 | 0.0 | 4 | 1 | 0 | 13.5 | 13.3 | 15.0 | 1634 |
| D2a | s1n1 | 62.5 | 4 | 1 | 0 | 76.2 | 13.4 | 76.0 | 1582 |
| D2a | s2 | 0.0 | 4 | 1 | 0 | 13.5 | 13.3 | 13.8 | 1583 |
| D2a | s2 | 62.5 | 4 | 1 | 0 | 76.2 | 13.4 | 77.1 | 1520 |
| D2b | s1n1 | 0.0 | 4 | 1 | 0 | 29.1 | 28.9 | 29.2 | 1848 |
| D2b | s1n1 | 62.5 | 4 | 1 | 0 | 91.7 | 28.9 | 91.7 | 1806 |
| D2b | s2 | 0.0 | 4 | 1 | 0 | 29.1 | 28.9 | 29.5 | 1810 |
| D2b | s2 | 62.5 | 4 | 1 | 0 | 91.7 | 28.9 | 93.1 | 1744 |
| D2c | s1n1 | 0.0 | 4 | 0 | 0 | 28.5 | 28.3 | 31.7 | — |
| D2c | s1n1 | 62.5 | 4 | 0 | 0 | 91.0 | 28.2 | 94.3 | — |
| D2c | s2 | 0.0 | 4 | 0 | 0 | 28.5 | 28.3 | 32.9 | — |
| D2c | s2 | 62.5 | 4 | 0 | 0 | 91.0 | 28.2 | 94.6 | — |
| D3 | s1n1 | 0.0 | 6 | 0 | 0 | 47.6 | 47.4 | 47.7 | — |
| D3 | s1n1 | 62.5 | 6 | 0 | 0 | 92.0 | 29.2 | 110.1 | — |
| D3 | s2 | 0.0 | 6 | 0 | 0 | 40.8 | 40.6 | 48.1 | — |
| D3 | s2 | 62.5 | 6 | 0 | 0 | 110.1 | 47.3 | 129.7 | — |

O custo vem de passos quase todos não íntegros: vale como medida do laço quando ele rodou, não como custo em operação validada.

### Custo por tamanho de bloco (`rig sim`, 48 kHz, N=20000 por board; µs por bloco; orçamento = N/48 ms)

| board | média N=6 | média N=12 | média N=24 | média N=48 | média N=64 | p50 N=6 | p50 N=64 | pior N=6 (% de 125 µs) |
|---|---|---|---|---|---|---|---|---|
| nam Full (so) | 8.3 | 13.0 | 24.8 | 50.7 | 63.7 | 7.2 | 74.3 | 30.1 (24 %) |
| nam Lite (so) | 2.9 | 4.6 | 9.0 | 18.7 | 22.9 | 2.4 | 28.2 | 13.5 (11 %) |
| octave +12 st | 2.7 | 5.3 | 10.5 | 15.9 | 21.3 | 0.1 | 1.0 | 646.8 (517 %) |
| octave +7 st | 1.4 | 2.8 | 5.5 | 8.6 | 11.6 | 0.2 | 1.1 | 645.2 (516 %) |
| octave -12 st | 1.0 | 1.9 | 5.4 | 8.4 | 11.1 | 0.1 | 1.0 | 645.2 (516 %) |
| tuner ligado | 5.1 | 10.4 | 20.9 | 41.6 | 55.9 | 5.3 | 55.9 | 14.3 (11 %) |
| delay padrao | 0.6 | 1.0 | 2.0 | 4.0 | 5.3 | 0.6 | 5.3 | 1.8 (2 %) |

Octave: pior bloco ~647 µs em todos os tamanhos de 6 a 48 (acima do orçamento do bloco), igual ao #0203 em bloco 64: dado; a leitura está na hipótese H4.

### Carga real a bloco 6: custo por processo (`rig sim`, N=20000 blocos de 6 amostras; cadeia gate nam eq delay, sem IR)

| processo | média (µs) | p50 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) |
|---|---|---|---|---|---|
| cadeia_c1a | 9.0 | 7.9 | 29.6 | 30.0 | 24 |
| cadeia_c2a | 9.0 | 7.9 | 29.6 | 33.1 | 26 |
| cadeia_c2b | 9.0 | 8.0 | 29.7 | 30.2 | 24 |
| cadeia_c3a | 9.1 | 8.0 | 29.7 | 30.8 | 25 |
| cadeia_c3b | 9.1 | 8.0 | 29.7 | 55.3 | 44 |
| cadeia_c3c | 9.0 | 8.0 | 29.6 | 30.4 | 24 |
| cadeia_c4a | 9.0 | 7.9 | 29.6 | 30.2 | 24 |
| cadeia_c4b | 9.1 | 8.0 | 29.7 | 45.6 | 36 |
| octave_c4o | 1.5 | 0.2 | 644.0 | 1228.1 | 982 |

### Carga real a bloco 6: o que a Quantum viu (`rig lead modo=tardio kernel`, 9 passos de lead por carga, 15 cliques por passo)

| carga | passos | perdas (soma) | erros (soma) | underruns (soma) | jitter máx (ms) | gap_audio máx (µs) | pausas > 5 ms |
|---|---|---|---|---|---|---|---|
| 0 processos (referência) | 9 | 0/126 | 0 | 0 | 0.12 | 47 | 0 |
| 1 cadeia | 9 | 0/126 | 0 | 0 | 0.12 | 49 | 0 |
| 2 cadeias | 9 | 0/126 | 0 | 0 | 0.12 | 45 | 0 |
| 3 cadeias | 9 | 0/126 | 0 | 0 | 0.12 | 44 | 0 |
| 2 cadeias + octave +7 st | 9 | 0/126 | 0 | 0 | 0.12 | 57 | 0 |

A cadeia deste teste não tem o IR (o `carga_real` do #0203 tinha, a bloco 64): as médias de custo por processo não se comparam entre os dois pacotes.

### Variantes de plugin a bloco 6 (`plugins_custo_alt_b6`; N=20000)

| plugin | média (µs) | p50 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) |
|---|---|---|---|---|---|
| octave -12 st | 1.1 | 0.2 | 10.5 | 11.7 | 9 |
| octave +12 st | 2.9 | 0.3 | 10.5 | 12.0 | 10 |
| octave +7 st | 1.6 | 0.3 | 10.5 | 11.0 | 9 |
| tuner ligado | 0.3 | 0.1 | 8.8 | 8.8 | 7 |

### Hipóteses (interpretação, não dado)

- **H1 (custo fixo por bloco, H-d3):** sustenta: p50 do NAM Full em bloco 6 acima de ~15 µs; refutaria: p50 ≈ 8 µs (proporcional ao bloco 64); medido: p50 7.2 µs contra 7.0 µs proporcional (p50 74.3 µs × 6/64), do lado do refutador para o NAM sozinho (o IR não tem `rig sim` próprio); teste: `custo_d3_b6` do #0207.
- **H2 (o IR cabe no bloco 6, H-ir6):** sustenta: P99,9 líquido do D2c ≤ 60 µs (medido até 28.3 µs); refutaria: > 60 µs ou violação do microquadro; ressalva: passos não íntegros; teste: repetir com passos íntegros.
- **H3 (as FALHAs dos degraus não vêm do custo do NAM):** sustenta: D0 e D1 (cadeia vazia e ganho) falharam como os demais, com as mesmas causas; refutaria: falha só nos degraus com NAM; teste: D0 isolado.
- **H4 (o pior bloco do octave é rajada, não custo médio):** sustenta: média 1–3 µs e pior ~647 µs em todos os tamanhos; a variante alt_b6 fica em 11–12 µs de pior bloco; refutaria: pior bloco da variante voltar a > 50 % do bloco; teste: variante com carga real.

Dados: `docs/resultados_quantum.json`, chave `nam_0206` (aditiva).


## #0208: reamostrador q2 no Pi, custo da reverb por bloco, custo do oito e do D3 (colheita 20261206-154700; só dado medido no LeanOS)

Colheita `20261206-154700` (datada; `ultimo` nunca): 2026-12-06 12:58:07 | pacote #0208 | sessoes: semente resamp_q2_pi reverb_custo_bloco oito. Todo número tem unidade, N e configuração na tabela; `percentil_def`: posto mais próximo, ceil(n·p) (docs/PERCENTIS.md). Medido (`rig sim` no Pi) separado de referência (PC) e de hipótese.

### Higiene da colheita

- pacote da colheita: #0208; sessões do plano com o mesmo pacote em `quando.txt`: 4 de 4.
- `autoconf/real` (fora do pacote #0208): 322 de 372 arquivos com SHA-256 igual ao de colheita anterior (20261206-143247); são restos do cartão, **não entram** nesta análise.
- `nam/` e `nam_hist/p0206` são restos do #0206 (colheita de pacote #0208): não entram nesta análise.

### Conclusão (dado medido; causa é hipótese)

- **Reamostrador q2 a 192 kHz:** média 3.9 µs, p50 3.9 µs, pior 5.1 µs por bloco de 64 amostras (N 20000); critério de média ≤ ~6 µs: atende. A latência de ida e volta **não foi medida no Pi** (o `rig sim` não devolve o áudio); referência do PC: < 499 µs.
- **Bloco 6 (125 µs):** D3 (NAM Full + IR) média 9.6 µs, p50 7.4 µs, pior 30.4 µs; oito cadeias média 114.3 µs, p50 82.4 µs, pior 594.2 µs, 2603 de 20000 blocos acima de 125 µs.
- **Degraus do `oito`:** 58 de 60 passos de dados FALHA; sem round trip (assentar=off, H-out do Player): não usado.

### Reamostrador q2 no Pi (`resamp_q2_pi`; `rig sim`; N=20000 blocos de 64 amostras da taxa alta; 48 kHz; orçamento 1333 µs)

| caso | média (µs) | p50 (µs) | p99,9 (µs) | pior (µs) | pior (% de 1333 µs) |
|---|---|---|---|---|---|
| bypass (referencia) | 0.3 | 0.3 | 0.4 | 0.6 | 0.0 |
| 192k qualidade 1 | 7.8 | 7.8 | 7.9 | 9.9 | 0.7 |
| 192k qualidade 2 | 3.9 | 3.9 | 4.1 | 5.1 | 0.4 |
| 96k qualidade 2 | 3.9 | 3.9 | 4.0 | 5.2 | 0.4 |

Latência: não medida no Pi. Referência do PC (docs/MULTITAXA.md §8.1, protótipo, não Pi): pico do impulso 104 µs a 192 kHz, centroide 144 µs; alvo < 499 µs.

### Custo da reverb por bloco (`reverb_custo_bloco`; `rig sim`; 48 kHz; IR de 2 s modo sala; N=20000 por board)

| board | média N=6 (µs) | média N=12 (µs) | média N=24 (µs) | média N=48 (µs) | média N=64 (µs) | p50 N=6 (µs) | p99,9 N=6 (µs) | pior N=6 (% de 125 µs) | pior N=64 (% de 1333 µs) |
|---|---|---|---|---|---|---|---|---|---|
| 1 sala 2 s | 3.4 | 7.4 | 14.6 | 29.1 | 18.0 | 0.2 | 26.9 | 34 | 8 |
| 2 salas 2 s (barramento) | 10.0 | 20.3 | 40.8 | 81.0 | 44.8 | 0.4 | 60.7 | 80 | 15 |
| 8 salas 2 s (uma por cadeia) | 58.0 | 117.1 | 245.4 | 462.1 | 246.9 | 1.6 | 299.5 | 246 | 67 |

### custo_oito_b6 e custo_d3_b6 (`rig sim`, 48 kHz, N=20000 blocos de 6 amostras; orçamento 125 µs)

| board | média (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) | blocos > 50 % | blocos > 100 % |
|---|---|---|---|---|---|---|---|---|
| D3: nam Full + IR (1 cadeia) | 9.6 | 7.4 | 29.0 | 29.1 | 30.4 | 24 | 0 | 0 |
| oito: 8 × (nam Full + IR) | 114.3 | 82.4 | 508.3 | 566.0 | 594.2 | 475 | 20000 | 2603 |

Razão oito/D3: média 11.9×, p50 11.1× (linear seria 8×); 8 × D3: média 76.8 µs, p50 59.2 µs.

### Degraus do `oito` (D0, D3, D8; autoconf `degraus=`): só integridade, sem round trip

Passos de dados: 60 de 96 previstos; FALHA: 58; causas por sessão: `varre_piso_achado` 15, `vivo_travou` 9; `progresso.txt`: 24 linhas de passo, última: `00:54:05 degraus: fim, 60 passos de dados, 3173 s`.

| degrau | passos | íntegros | FALHA | íntegros com p50 |
|---|---|---|---|---|
| D0 | 16 | 0 | 16 | 0 |
| D3 | 20 | 0 | 20 | 0 |
| D8 | 24 | 2 | 22 | 0 |

Custo no laço do D8 (`custo_p99_9_us`): mediana 512.0 µs em todas as 4 células config × carga (valor idêntico em todas: provável teto do estimador, **não** é medida do custo).

### Hipóteses (interpretação, não dado)

- **H1 (custo fixo por bloco, H-d3):** sustenta: p50 do D3 em bloco 6 acima de ~15 µs; refutaria: p50 ≈ 8 µs (proporcional ao bloco 64); medido: p50 7.4 µs, do lado do refutador; teste: `custo_d3_b6` (esta tabela). O NAM Full sozinho no #0206 deu p50 7,2 µs: o IR acrescenta pouco no p50.
- **H2 (8 cadeias cabem em 125 µs no bloco 6, H-d8):** refutaria: p50 do `custo_oito_b6` acima de 125 µs, ou blocos acima do orçamento. Medido: p50 82.4 µs (abaixo de 125 µs), mas 2603 blocos (13.0 %) acima de 125 µs e pior 594 µs; leitura: o critério de p50 não refuta, o critério de pior bloco sim (hipótese: o custo cresce mais que linear, p50 11.1× o do D3 contra 8× linear, e há rajadas; teste: oito com o laço real íntegro, que exige corrigir assentar).
- **H3 (o reamostrador q2 cabe no orçamento de 8 cadeias a 192 kHz):** sustenta: média 3.9 µs ≤ ~6 µs; refutaria: média > ~6 µs; teste: esta tabela; a latência (< 499 µs) só se decide com round trip no Pi.
- **H4 (as FALHAs dos degraus do `oito` não vêm do custo):** sustenta: D0 (cadeia vazia) e D3 falharam como o D8; refutaria: falha só no D8; teste: D0 isolado com assentar corrigido (H-out do Player).

Dados: `docs/resultados_quantum.json`, chave `oito_0208` (aditiva).

## #0210: plano irf, IR em 17 formatos e round trip no laço real com assentar OK (colheita 20261206-171541; só dado medido no LeanOS)

Colheita `20261206-171541` (datada; `ultimo` nunca): 2026-12-06 17:53:01 | pacote #0210 | sessoes: semente ir_formatos. Todo número tem unidade, N e configuração; `percentil_def`: posto mais próximo, ceil(n·p) (docs/PERCENTIS.md). Medido (Pi) separado de hipótese. **Escopo:** as células de 44,1 e 88,2 kHz rodaram antes da decisão "só 48/96/192 kHz" e entram como medidas, marcadas *fora do escopo daqui em diante*; só 48 e 96 kHz seguem para o site.

### Higiene da colheita

- pacote da colheita: #0210; sessões do plano com o mesmo pacote em `quando.txt`: 2 de 2.
- `autoconf/real` (fora do pacote #0210): 322 de 372 arquivos com SHA-256 igual ao de colheita anterior (20261206-154700); são restos do cartão, **não entram** nesta análise.
- `irf_hist/p0210/degraus.csv` idêntico de `ir_formatos/real/degraus.csv` (usado aqui).
- restos de pacotes anteriores nesta colheita (fora do pacote #0210, **não entram**): `nam` (#0206), `oito` (#0208), `nam_hist` (sem quando.txt), `oito_hist` (sem quando.txt).
- `semente`: RESULTADO semente OK 4/4; `ir_formatos`: RESULTADO ir_formatos OK 3/3.
- `degraus.csv`: 136 passos de dados; avisos de leitura: 0; `lat_decl_am` no csv: valores [0.0]; cliques por passo íntegro: [72]; `progresso.txt`: `00:44:52 degraus: fim, 136 passos de dados, 2672 s`.

### Conclusão (dado medido; causa é hipótese)

- **Round trip no laço real agora existe:** 115 de 136 passos íntegros (85 %), 115 deles com cliques (72 por passo), contra #0206 (nam, assentar=off) 8/104; #0208 (oito, assentar=off) 2/60. H-out (assentar=off, saída recusada) **se sustenta**: recusados pela saída 0 blocos e `assentar: OK` em 34 de 34 rodadas com a linha; sobram 21 passos FALHA: 16 de F04 e F12 (0 cliques pela cadeia nas duas rodadas) e 5 isolados.
- **Round trip D0 (cadeia vazia, 48 kHz, bloco 6):** p50 1750 µs (S1) / 1749 µs (S2); as IRs íntegras ficam entre -62 e +187 µs de D0 (passos de ~62 µs; S1 em geral +1 patamar de 125 µs, S2 ≈ D0), **exceto F02 (+1500 µs)**; latência declarada 0 amostras em todas as células.
- **Custo por IR (`rig sim`, bloco 6, N 20000):** média 1,3–1,6 µs, p50 0,2 µs, p99,9 18,4–19,4 µs, pior até 21.9 µs (≤ 18 % de 125 µs) nos 17 formatos; o custo varia pouco com o formato e pouco com o comprimento (H-len, abaixo).

### Células: formato, comprimento, escopo e integridade (`ir_formatos`; cadeia a 48 kHz; N 8 passos de 15 s por degrau: 2 rodadas × 2 configs × 2 cargas)

| célula | formato | comprimento (ms) | escopo | passos íntegros | com cliques | latência declarada (amostras) | causa das FALHA |
|---|---|---|---|---|---|---|---|
| D0 | cadeia vazia | — | — | 8/8 | 8 | — | — |
| F01 | 44,1 kHz i16 mono | 107 | fora do escopo (rodada antes da decisão) | 6/8 | 6 | 0 | sem causa no relatorio.txt |
| F02 | 44,1 kHz i16 est | 93 | fora do escopo (rodada antes da decisão) | 8/8 | 8 | 0 | — |
| F03 | 44,1 kHz i24 mono | 100 | fora do escopo (rodada antes da decisão) | 8/8 | 8 | 0 | — |
| F04 | 44,1 kHz i24 est | 101 | fora do escopo (rodada antes da decisão) | 0/8 | 0 | 0 | `varre_piso_achado` 2 |
| F05 | 44,1 kHz f32 mono | 100 | fora do escopo (rodada antes da decisão) | 8/8 | 8 | 0 | — |
| F06 | 44,1 kHz f32 est | 24 | fora do escopo (rodada antes da decisão) | 8/8 | 8 | 0 | — |
| F07 | 48 kHz i16 mono | 53 | 48/96 kHz | 8/8 | 8 | 0 | — |
| F08 | 48 kHz i16 est | 249 | 48/96 kHz | 8/8 | 8 | 0 | — |
| F09 | 48 kHz i24 mono | n/d no mapa | 48/96 kHz | 8/8 | 8 | 0 | — |
| F10 | 48 kHz i24 est | n/d no mapa | 48/96 kHz | 8/8 | 8 | 0 | — |
| F11 | 48 kHz f32 mono | 105 | 48/96 kHz | 8/8 | 8 | 0 | — |
| F12 | 88,2 kHz i16 mono | 99 | fora do escopo (rodada antes da decisão) | 0/8 | 0 | 0 | `varre_piso_achado` 2 |
| F13 | 88,2 kHz i24 mono | n/d no mapa | fora do escopo (rodada antes da decisão) | 8/8 | 8 | 0 | — |
| F14 | 88,2 kHz i24 est | n/d no mapa | fora do escopo (rodada antes da decisão) | 6/8 | 6 | 0 | sem causa no relatorio.txt |
| F15 | 96 kHz i24 mono | n/d no mapa | 48/96 kHz | 8/8 | 8 | 0 | — |
| F16 | 96 kHz i24 est | n/d no mapa | 48/96 kHz | 7/8 | 7 | 0 | sem causa no relatorio.txt |
| F17 | 96 kHz f32 mono | 1000 | 48/96 kHz | — (só `rig sim`) | — | 0 | — |

F17 (96 kHz f32 mono, 1000 ms) só tem `rig sim`: não está nos degraus. Comprimento "n/d": o mapa não informou (IR sem duração impressa).

### H-out: o que mudou frente ao #0206 e ao #0208

| pacote | passos íntegros / previstos | com cliques (p50 medido) |
|---|---|---|
| #0206 (nam, assentar=off) | 8/104 | 0 |
| #0208 (oito, assentar=off) | 2/60 | 0 |
| #0210 (ir_formatos, assentar OK, `ac=1`) | 115/136 | 115 |

Causas de FALHA no #0210: `varre_piso_achado` 4 rodada(s) (nível rodada: F04 e F12 nas duas rodadas); mais 5 passos FALHA isolados sem causa no `relatorio.txt`: F01 S2 (2 passos, uma rodada; num deles `sequencia FALHA`, 426 quadros perdidos na entrada e p50 9625 µs), F16 S2 carga 0 (1 passo) e F14 S2 (2 passos, 0 cliques pela cadeia).

`assentar`: round trip de assentamento 1390–1640 µs (alvo ≤ 1700 µs) em 34 rodadas; reinícios por rodada: [0, 1, 2, 3].

### Round trip por célula (p50 e p99 por chamada íntegra; µs; N = chamadas, 72 cliques cada)

Mediana das chamadas íntegras com cliques; S1 = bloco fixo, S2 = bloco variável; cargas 0 e 62,5 µs/mf. Δ = célula − D0 (mesma rodada, config e carga; medianas dos pares); com 2 rodadas por célula não há IC: o limiar de 125 µs é só descritivo.

| célula | S1 p50 c0 | S1 p50 c62,5 | S2 p50 c0 | S2 p50 c62,5 | p99 S1 c0 | p99 S2 c0 | Δ S1 p50 | Δ S2 p50 | N chamadas (S1/S2) | P99,9 líquido no laço (µs, mín–máx das 4) |
|---|---|---|---|---|---|---|---|---|---|---|
| D0 | 1750 | 1750 | 1749 | 1749 | 1875 | 1750 | — | — | 4/4 | — |
| F01 | 1750 | 1750 | 1749 | 1749 | 1876 | 1750 | 0 | 0 | 4/2 | 18.7–18.8 |
| F02 | 3312 | 3312 | 3250 | 3312 | 3438 | 3314 | 1562 | 1500 | 4/4 | 18.4–18.6 |
| F03 | 1874 | 1874 | 1750 | 1750 | 1876 | 1750 | 124 | 1 | 4/4 | 18.3–18.6 |
| F04 | — | — | — | — | — | — | — | — | 0/0 | 18.4–18.6 |
| F05 | 1874 | 1875 | 1750 | 1750 | 1938 | 1814 | 125 | 1 | 4/4 | 18.5–18.6 |
| F06 | 1937 | 1937 | 1812 | 1812 | 1938 | 1876 | 187 | 63 | 4/4 | 18.3–18.4 |
| F07 | 1874 | 1874 | 1750 | 1812 | 2000 | 1876 | 124 | 1 | 4/4 | 18.3–18.4 |
| F08 | 1875 | 1875 | 1812 | 1750 | 1938 | 1876 | 125 | 1 | 4/4 | 19.0–19.0 |
| F09 | 1875 | 1875 | 1750 | 1750 | 2000 | 1876 | 125 | 1 | 4/4 | 18.4–18.4 |
| F10 | 1750 | 1750 | 1687 | 1687 | 1876 | 1750 | 0 | -62 | 4/4 | 18.4–18.6 |
| F11 | 1750 | 1750 | 1687 | 1687 | 1813 | 1688 | 0 | -62 | 4/4 | 18.6–18.7 |
| F12 | — | — | — | — | — | — | — | — | 0/0 | 18.4–18.7 |
| F13 | 1874 | 1874 | 1750 | 1750 | 1876 | 1751 | 124 | 1 | 4/4 | 18.4–18.6 |
| F14 | 1750 | 1750 | 1749 | 1750 | 1813 | 1750 | 0 | 0 | 4/2 | 18.5–18.7 |
| F15 | 1812 | 1812 | 1687 | 1688 | 1876 | 1750 | 62 | -62 | 4/4 | 18.4–18.6 |
| F16 | 1812 | 1874 | 1749 | 1750 | 1938 | 1751 | 124 | 0 | 4/3 | 18.4–18.6 |

S2 − S1 pareado na mesma chamada, p50 (células F íntegras, as duas cargas): N 51 pares; mediana -124 µs, IC 95 % bootstrap por chamada [-125; -124] µs; 51 pares negativos, 0 zeros; extremos -126 e -1 µs; patamar = 125 µs.

S2 − S1 pareado na mesma chamada, p99 (células F íntegras, as duas cargas): N 51 pares; mediana -125 µs, IC 95 % bootstrap por chamada [-125; -125] µs; 49 pares negativos, 2 zeros; extremos -126 e 0 µs; patamar = 125 µs.

O P99,9 líquido é o custo da cadeia por bloco medido dentro do laço menos o D0 (mesma config e carga), que remove a carga sintética (62,5 µs/mf). Concorda com o P99,9 do `rig sim` (18,4–19,4 µs).

### Custo por IR (`rig sim`, 48 kHz, bloco 6, N=20000 blocos; orçamento 125 µs)

| IR | formato | comprimento (ms) | escopo | média (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) | blocos > 100 % | latência declarada (amostras) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| F01 | 44,1 kHz i16 mono | 107 | fora | 1.3 | 0.2 | 18.8 | 18.8 | 19.2 | 15 | 0 | 0 |
| F02 | 44,1 kHz i16 est | 93 | fora | 1.3 | 0.2 | 18.6 | 18.6 | 19.9 | 16 | 0 | 0 |
| F03 | 44,1 kHz i24 mono | 100 | fora | 1.3 | 0.2 | 18.5 | 18.6 | 19.8 | 16 | 0 | 0 |
| F04 | 44,1 kHz i24 est | 101 | fora | 1.3 | 0.2 | 18.6 | 18.6 | 19.8 | 16 | 0 | 0 |
| F05 | 44,1 kHz f32 mono | 100 | fora | 1.3 | 0.2 | 18.6 | 18.6 | 18.7 | 15 | 0 | 0 |
| F06 | 44,1 kHz f32 est | 24 | fora | 1.3 | 0.2 | 18.5 | 18.5 | 18.7 | 15 | 0 | 0 |
| F07 | 48 kHz i16 mono | 53 | 48/96 | 1.3 | 0.2 | 18.5 | 18.6 | 18.7 | 15 | 0 | 0 |
| F08 | 48 kHz i16 est | 249 | 48/96 | 1.5 | 0.2 | 19.0 | 19.0 | 20.3 | 16 | 0 | 0 |
| F09 | 48 kHz i24 mono | n/d | 48/96 | 1.4 | 0.2 | 18.6 | 18.6 | 19.9 | 16 | 0 | 0 |
| F10 | 48 kHz i24 est | n/d | 48/96 | 1.3 | 0.2 | 18.4 | 18.4 | 19.7 | 16 | 0 | 0 |
| F11 | 48 kHz f32 mono | 105 | 48/96 | 1.3 | 0.2 | 18.8 | 18.8 | 18.8 | 15 | 0 | 0 |
| F12 | 88,2 kHz i16 mono | 99 | fora | 1.3 | 0.2 | 18.5 | 18.5 | 19.8 | 16 | 0 | 0 |
| F13 | 88,2 kHz i24 mono | n/d | fora | 1.3 | 0.2 | 18.5 | 18.5 | 18.5 | 15 | 0 | 0 |
| F14 | 88,2 kHz i24 est | n/d | fora | 1.4 | 0.2 | 18.9 | 18.9 | 20.2 | 16 | 0 | 0 |
| F15 | 96 kHz i24 mono | n/d | 48/96 | 1.4 | 0.2 | 18.6 | 18.7 | 20.0 | 16 | 0 | 0 |
| F16 | 96 kHz i24 est | n/d | 48/96 | 1.3 | 0.2 | 18.5 | 18.5 | 18.8 | 15 | 0 | 0 |
| F17 | 96 kHz f32 mono | 1000 | 48/96 | 1.6 | 0.2 | 19.4 | 19.4 | 21.9 | 18 | 0 | 0 |

### H-len: custo segue o comprimento, não o formato

- Células de ~100 ms (93–107 ms; F01 (44,1 kHz i16 mono, 107 ms), F02 (44,1 kHz i16 est, 93 ms), F03 (44,1 kHz i24 mono, 100 ms), F04 (44,1 kHz i24 est, 101 ms), F05 (44,1 kHz f32 mono, 100 ms), F11 (48 kHz f32 mono, 105 ms), F12 (88,2 kHz i16 mono, 99 ms)): média 1.3–1.3 µs, p99,9 18.5–18.8 µs, pior 18.7–19.9 µs: **spread entre formatos** 0.0 µs na média, 0.3 µs no p99,9, 1.2 µs no pior.
- Por comprimento (só células com comprimento no mapa; formato muda junto, ver ressalva): 24 ms F06: média 1.3, p99,9 18.5, pior 18.7; 53 ms F07: média 1.3, p99,9 18.6, pior 18.7; 93 ms F02: média 1.3, p99,9 18.6, pior 19.9; 99 ms F12: média 1.3, p99,9 18.5, pior 19.8; 100 ms F03: média 1.3, p99,9 18.6, pior 19.8; 100 ms F05: média 1.3, p99,9 18.6, pior 18.7; 101 ms F04: média 1.3, p99,9 18.6, pior 19.8; 105 ms F11: média 1.3, p99,9 18.8, pior 18.8; 107 ms F01: média 1.3, p99,9 18.8, pior 19.2; 249 ms F08: média 1.5, p99,9 19.0, pior 20.3; 1000 ms F17: média 1.6, p99,9 19.4, pior 21.9 (µs).
- Ajuste linear da média contra o comprimento (11 células; calculado, não é modelo validado): 0.34 µs por 1000 ms de IR; maior comprimento 1000 ms, menor 24 ms.
- p50 por bloco é 0,2 µs em todas as 17 IRs e o p99 ≈ pior ≈ 18,5–21,9 µs: o custo é bimodal (blocos quase de graça e um tipo de bloco caro, que explica a média de ~1,3 µs).

### Latência declarada (`lat_decl_am`, `latencia fNN`) contra round trip medido

- Declarada: 0 amostras para as 17 IRs no `rig sim` e valor(es) [0.0] na coluna `lat_decl_am` das 136 linhas de degraus.
- Medido, Δ p50 contra D0 (mesma rodada, config e carga; medianas): S1 F01 +0, F02 +1562, F03 +124, F05 +125, F06 +187, F07 +124, F08 +125, F09 +125, F10 +0, F11 +0, F13 +124, F14 +0, F15 +62, F16 +124 µs; S2 F01 +0, F02 +1500, F03 +1, F05 +1, F06 +63, F07 +1, F08 +1, F09 +1, F10 -62, F11 -62, F13 +1, F14 +0, F15 -62, F16 +0 µs.
- Sem F02, Δ S1 vai de +0 a +187 µs e Δ S2 de -62 a +63 µs, sem relação visível com o comprimento (F08, 249 ms, +125 µs em S1 como F03, 100 ms); **F02 +1500 µs em S1 e S2, nas duas rodadas e nas duas cargas**, com 0 amostras declaradas. A coluna `lat_decl_am` (0 em todas) e o p50 medido não concordam só em F02.

### Hipóteses (interpretação, não dado)

- **H1 (H-out: assentar=off e a saída recusada causavam as FALHAS do #0206/#0208):** sustenta: com `assentar: OK` e `ac=1`, 0 blocos recusados pela saída e 115 de 136 passos íntegros (era 8 de 104 e 2 de 60); refutaria: manter o padrão de FALHA geral com assentar OK; teste: as FALHAs que sobraram (F04, F12) têm outra causa, ver H2; ressalva: o #0210 trocou o pacote e a cadeia (IR em vez de NAM+IR), então H1 é a leitura mais curta, não a única diferença.
- **H2 (F04 e F12 falham por algo do arquivo/formato, não do laço):** sustenta: as duas rodadas das duas, nas duas configs e cargas, 0 cliques pela cadeia (resposta da cadeia não detectada), enquanto F01–F03, F05–F11, F13–F16 respondem; sem relação com taxa ou profundidade (F04 44,1 kHz i24 est; F12 88,2 kHz i16 mono; F03 e F13 i24 e F01 i16 funcionam); refutaria: F04/F12 passarem num novo ciclo sem mudar o arquivo; teste: tocar o IR no `rig sim`/PC e olhar o início da resposta (silêncio ou nível abaixo do limiar do detector) e repetir F04/F12 a 48/96 kHz (F12 e F04 são fora do escopo).
- **H3 (F02 +1500 µs = silêncio inicial do próprio IR, que o `lat_decl_am`=0 não conta):** sustenta: Δ idêntico em S1 e S2, nas duas rodadas e cargas, e os outros 14 IRs íntegros não têm esse deslocamento; o round trip mede o primeiro retorno detectável da cadeia, que inclui o atraso do próprio IR; refutaria: F02 reconstruído sem o silêncio inicial continuar com +1500 µs; teste: ler o início de `f02` e acrescentar a latência declarada ao IR (a coluna `lat_decl_am` existe para isso).
- **H4 (H-len: o custo segue o comprimento, não o formato):** sustenta: média 1,3 µs nas células de ~100 ms de formatos diferentes (spread de média 0,0 µs) contra 1,3→1,6 µs de 24 a 1000 ms; refutaria: spread entre formatos de ~100 ms maior que a variação por comprimento (medido: 0,0 contra 0,3 µs na média, 0,3 contra 0,9 µs no p99,9, 1,2 contra 3,2 µs no pior: do lado do sustenta nas três métricas; a média fica plana em 1,3 µs de 24 a 107 ms e só sobe a 1,5 µs em 249 ms e 1,6 µs em 1000 ms); teste: repetir `rig sim` com mesmo IR em vários formatos e o mesmo formato em vários comprimentos (hoje o formato muda junto com o comprimento nas pontas: F08 e F17 são os únicos acima de 105 ms e diferem de formato; N 1 execução por IR, sem estimativa de ruído).
- **H5 (nas células com IR o S2, bloco variável, nunca é mais lento que o S1, bloco fixo, e na mediana fica 1 patamar abaixo):** sustenta: S2 − S1 p50 mediana -124 µs, IC 95 % [-125; -124] µs, S2 ≤ S1 em 51 de 51 pares (diferença de −1 µs em F01 e F14, que ficam em D0 nos dois) (|efeito| 1 µs abaixo de 125 µs: pela regra pré-declarada, "separa < 1 patamar", porque o round trip é quantizado em ~125 µs); refutaria: IC incluir 0 ou pares positivos (nenhum par positivo); ressalva: no D0 o p50 não mostra o efeito (S1 1750 µs, S2 1749 µs) mas o p99 sim (−125 µs, do `resumo.txt`); causa não identificada; teste: mais rodadas por célula e S1/S2 do D0 com a mesma carga alternada.

Dados: `docs/resultados_quantum.json`, chave `irf_0210` (aditiva).

## #0212: plano irf (F07–F11, F15–F18): balão F18, repetição das IRs de 48/96 kHz e relógio do Pi (colheita 20261206-175156; só dado medido no LeanOS)

Colheita `20261206-175156` (datada; `ultimo` nunca): 2026-12-06 19:02:09 | pacote #0212 | sessoes: semente ir_formatos. Comparada com a colheita `20261206-171541` (#0210). Só 48/96/192 kHz. Todo número tem unidade, N e configuração; `percentil_def`: posto mais próximo, ceil(n·p) (docs/PERCENTIS.md). Medido (Pi) separado de hipótese.

### Higiene da colheita

- pacote da colheita: #0212; sessões do plano com o mesmo pacote em `quando.txt`: 2 de 2.
- `autoconf/real` (fora do pacote #0212): 322 de 372 arquivos com SHA-256 igual ao de colheita anterior (20261206-171541); são restos do cartão, **não entram** nesta análise.
- `irf_hist/p0212/degraus.csv` idêntico de `ir_formatos/real/degraus.csv` (usado aqui).
- restos de pacotes anteriores nesta colheita (fora do pacote #0212, **não entram**): `nam` (#0206), `oito` (#0208), `nam_hist` (sem quando.txt), `oito_hist` (sem quando.txt).
- `semente`: RESULTADO semente OK 4/4; `ir_formatos`: RESULTADO ir_formatos OK 3/3; `degraus.csv`: 64 passos de dados; avisos de leitura: 0; `lat_decl_am` no csv: [0.0]; cliques por passo íntegro: [72].

### Conclusão (dado medido; causa é hipótese)

- **F18 (192 kHz int16 estéreo, 7067 ms, só `rig sim` bloco 6, N 20000):** média 18.6 µs, p50 0.2 µs, p99,9 68.3 µs, pior 93.3 µs (75 % de 125 µs); **não estoura o bloco** (0 blocos acima de 100 %, 217 acima de 50 %). Custo 11–14× o das IRs de ≤ 1000 ms (média 1,3–1,7 µs): não é linear no comprimento.
- **Repetição (7 IRs de 48/96 kHz, #0210 × #0212):** passos íntegros 55/56 no #0210 e 55/56 no #0212; custo por IR no `rig sim` difere até 0.1 µs na média e 0.2 µs no p99,9 entre as duas execuções; D0 p50 1750/1750 µs (S1).
- **Relógio do Pi:** o horário gravado no Pi parte do carimbo da imagem (primeira linha 2026-12-06 19:02:04; imagem 2026-12-06 16:02 no PC, diferença 3.00 h); só durações valem. O `vigia` avisou "sem progresso" 21 vezes em plano que avançava (ver seção).

### (1) Custo por IR no `rig sim` (48 kHz, bloco 6, N=20000 blocos; orçamento 125 µs), F18 contra as demais

| IR | formato | comprimento (ms) | média (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) | blocos > 50 % | blocos > 100 % | latência declarada (amostras) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| F07 | 48 kHz i16 mono | 53 | 1.3 | 0.2 | 18.6 | 18.7 | 19.9 | 16 | 0 | 0 | 0 |
| F08 | 48 kHz i16 est | 249 | 1.5 | 0.2 | 19.1 | 19.2 | 21.3 | 17 | 0 | 0 | 0 |
| F09 | 48 kHz i24 mono | n/d | 1.4 | 0.2 | 18.7 | 18.7 | 20.4 | 16 | 0 | 0 | 0 |
| F10 | 48 kHz i24 est | n/d | 1.3 | 0.2 | 18.5 | 18.5 | 19.8 | 16 | 0 | 0 | 0 |
| F11 | 48 kHz f32 mono | 105 | 1.3 | 0.2 | 18.7 | 18.7 | 20.0 | 16 | 0 | 0 | 0 |
| F15 | 96 kHz i24 mono | n/d | 1.4 | 0.2 | 18.6 | 18.6 | 19.9 | 16 | 0 | 0 | 0 |
| F16 | 96 kHz i24 est | n/d | 1.3 | 0.2 | 18.4 | 18.5 | 19.9 | 16 | 0 | 0 | 0 |
| F17 | 96 kHz f32 mono | 1000 | 1.7 | 0.2 | 19.6 | 19.6 | 22.2 | 18 | 0 | 0 | 0 |
| F18 | 192 kHz i16 est (balao tunel) | 7067 | 18.6 | 0.2 | 62.7 | 68.3 | 93.3 | 75 | 217 | 0 | 0 |

F18 **não roda nos degraus** (só `rig sim`): sem round trip. O `rig sim` não devolve áudio nem lê o conteúdo do arquivo.

Extrapolação do ajuste linear da média contra o comprimento nas IRs ≤ 1000 ms (4 células; calculado): 0.41 µs por 1000 ms → 4.2 µs previstos a 7067 ms; medido 18.6 µs.

### (2) Reprodutibilidade #0210 × #0212 (IRs de 48/96 kHz; duas execuções, N 20000 blocos por IR em cada)

Custo por IR no `rig sim` (bloco 6):

| IR | média #0210 / #0212 (µs) | p50 (µs) | p99,9 #0210 / #0212 (µs) | pior #0210 / #0212 (µs) | Δ p99,9 (µs) | Δ pior (µs) |
|---|---|---|---|---|---|---|
| F07 | 1.3 / 1.3 | 0.2 / 0.2 | 18.6 / 18.7 | 18.7 / 19.9 | +0.1 | +1.2 |
| F08 | 1.5 / 1.5 | 0.2 / 0.2 | 19.0 / 19.2 | 20.3 / 21.3 | +0.2 | +1.0 |
| F09 | 1.4 / 1.4 | 0.2 / 0.2 | 18.6 / 18.7 | 19.9 / 20.4 | +0.1 | +0.5 |
| F10 | 1.3 / 1.3 | 0.2 / 0.2 | 18.4 / 18.5 | 19.7 / 19.8 | +0.1 | +0.1 |
| F11 | 1.3 / 1.3 | 0.2 / 0.2 | 18.8 / 18.7 | 18.8 / 20.0 | -0.1 | +1.2 |
| F15 | 1.4 / 1.4 | 0.2 / 0.2 | 18.7 / 18.6 | 20.0 / 19.9 | -0.1 | -0.1 |
| F16 | 1.3 / 1.3 | 0.2 / 0.2 | 18.5 / 18.5 | 18.8 / 19.9 | +0.0 | +1.1 |
| F17 | 1.6 / 1.7 | 0.2 / 0.2 | 19.4 / 19.6 | 21.9 / 22.2 | +0.2 | +0.3 |

Round trip (p50 por chamada íntegra, mediana; µs; S1 bloco fixo, S2 bloco variável; carga 0 e 62,5 µs/mf). Cada pacote tem 2 rodadas × 2 cargas por célula:

| célula | íntegros #0210 | íntegros #0212 | S1 p50 c0 #0210 / #0212 | S2 p50 c0 #0210 / #0212 | S1 p50 c62,5 #0210 / #0212 | S2 p50 c62,5 #0210 / #0212 | maior \|Δ\| entre pacotes (µs) |
|---|---|---|---|---|---|---|---|
| D0 | 8/8 | 8/8 | 1750 / 1750 | 1749 / 1749 | 1750 / 1750 | 1749 / 1625 | 124 |
| F07 | 8/8 | 8/8 | 1874 / 1812 | 1750 / 1750 | 1874 / 1812 | 1812 / 1750 | 62 |
| F08 | 8/8 | 8/8 | 1875 / 1812 | 1812 / 1688 | 1875 / 1812 | 1750 / 1687 | 124 |
| F09 | 8/8 | 8/8 | 1875 / 3937 | 1750 / 1750 | 1875 / 1874 | 1750 / 1749 | 2062 |
| F10 | 8/8 | 8/8 | 1750 / 1750 | 1687 / 1687 | 1750 / 1750 | 1687 / 1687 | 0 |
| F11 | 8/8 | 8/8 | 1750 / 1749 | 1687 / 1624 | 1750 / 1750 | 1687 / 1625 | 62 |
| F15 | 8/8 | 7/8 | 1812 / 1812 | 1687 / 1750 | 1812 / 1812 | 1688 / 1874 | 186 |
| F16 | 7/8 | 8/8 | 1812 / 1812 | 1749 / 1750 | 1874 / 1812 | 1750 / 1750 | 62 |

Passos íntegros nas 7 células de IR: #0210 55/56, #0212 55/56. Diferença do p50 por célula, config e carga (32 pares #0212 − #0210; calculado): mediana -0 µs, extremos -124 e 2062 µs; 2 de 32 com |Δ| ≥ 125 µs (1 patamar).
- S2 − S1 pareado na mesma chamada, p50, #0210 (só as 7 IRs): N 27 pares, mediana -125 µs, extremos -125 e -1 µs, 0 pares positivos.
- S2 − S1 pareado na mesma chamada, p50, #0212: N 27 pares, mediana -124 µs, extremos -4250 e -1 µs, 0 pares positivos.

Passos não íntegros nas 7 células: #0210 1; #0212 1. Causas no `relatorio.txt` do #0212: F16 `varre_piso_achado` 1. Atenção: FALHA no nível da rodada (`varre_piso_achado`, no passo de aquecimento) não implica passo de dados não íntegro.

#### Excursões de round trip (p50 acima de 3000 µs)

| pacote | passos de aquecimento (5 s, fora do `degraus.csv`) com p50 > 3000 µs | desses, com 0 reinícios do `assentar` | células de dados com chamada > 3000 µs (p50 máximo, µs) |
|---|---|---|---|
| #0210 | 13 de 34 | 7 | F02 s1n1 c0: 3375; F02 s1n1 c62.5: 3375; F02 s2 c0: 3250; F02 s2 c62.5: 3374 |
| #0212 | 11 de 16 | 6 | F09 s1n1 c0: 6000 |

O aquecimento é descartado da análise. No #0212 há um passo de dados **íntegro** com p50 6000 µs (F09 S1, carga 0, rodada 2; as outras chamadas da célula ficam em 1750–1876 µs); a mediana por célula e o pareado por chamada o isolam, mas ele puxa o extremo do S2 − S1 (−4250 µs). No #0210 a célula F02 tem +1500 µs em todas as chamadas (44,1 kHz, fora do escopo).

### (3) Relógio e uptime do início (autorun.log, quando.txt, progresso.txt)

| item | valor (dado) |
|---|---|
| primeira linha do autorun.log (relógio do Pi) | 2026-12-06 19:02:04 |
| carimbo da imagem (`os/historico/pacotes`, hora do PC) | commit 51c4746, 2026-12-06 16:02 |
| Pi − imagem | 10804 s (3.00 h) |
| sessão `semente`: início → fim (relógio do Pi) | 2026-12-06 19:02:10 → 2026-12-06 19:02:11 |
| sessão `ir_formatos`: início → fim (relógio do Pi) | 2026-12-06 19:02:11 → 2026-12-06 19:23:22 |
| boot estimado = hora do aviso − uptime citado (21 avisos) | 2026-12-06 19:01:57 (dispersão 0 s) |
| uptime no 1º passo dos degraus / no fim | 21 s / 1285 s (`degraus: fim, 16 passos, 1263 s`) |
| avisos "sem progresso" no autorun.log | 21 (todos citando o passo [2]); `progresso.txt` tem 17 linhas (16 passos avançando) |
| mesmo no #0210 | primeira linha 2026-12-06 17:52:56; imagem 2026-12-06 14:53; Pi − imagem 3.00 h; 44 avisos "sem progresso" |

`quando.txt` de cada sessão registra o instante do **fim** da sessão (semente 19:02:11 = fim da semente de 1 s; ir_formatos 19:23:22 = fim dos ~21 min), não o início.

### Hipóteses (interpretação, não dado)

- **H1 (H-len: o custo segue o comprimento da IR):** sustenta: média 18.6 µs a 7067 ms contra 1,3–1,7 µs até 1000 ms (a ordem é a esperada); refutaria: média de F18 dentro da faixa das IRs curtas; medido: sustenta na direção, mas **não linear** (o ajuste linear das IRs curtas prevê 4.2 µs; medido 18.6 µs). Leitura candidata: a convolução particionada muda de regime em IRs longas (mais partições por bloco ou um nível extra), ou a taxa de 192 kHz do arquivo pesa; teste: F18 truncada a 1000 ms (separa comprimento de taxa e formato) e uma IR de 3–4 s a 48 kHz.
- **H2 (H-balão: F18 é uma resposta ao impulso de um estouro de balão, não uma varredura):** o dado desta colheita não decide (o `rig sim` mede custo, não lê o conteúdo; o mapa só traz o rótulo `balao tunel`); sustenta: energia concentrada no início da resposta e decaimento exponencial; refutaria: espectro plano e envelope longo e uniforme, típico de varredura; teste: ler `irf18.nbi` no PC e olhar envelope e espectro (só leitura).
- **H3 (o resultado do #0210 se reproduz nas IRs de 48/96 kHz):** sustenta: custo por IR com p99,9 e média iguais dentro do passo de leitura (0,1 µs na média), passos íntegros e Δ de round trip na mesma faixa; refutaria: |Δ| ≥ 125 µs em células ou queda de integridade; teste: a tabela da seção (2) e uma terceira execução; ressalva: 2 execuções, mesma placa e mesmo cartão (sem independência de hardware).
- **H4 (o relógio do Pi parte do carimbo da imagem em UTC e não tem fonte de hora real):** sustenta: primeira linha do autorun.log = carimbo da imagem + 3 h (fuso do PC −03:00; o carimbo da imagem só tem minuto, então ±1 min) nos dois pacotes (#0210: 17:52:56 contra 14:53; #0212: 19:02:04 contra 16:02); refutaria: diferença que não seja o fuso, ou hora do Pi coerente com o PC; teste: comparar um carimbo do PC no momento de ligar e olhar o relógio no log do primeiro boot de uma imagem montada a outra hora. Consequência: horários do Pi (`quando.txt`, autorun.log) servem para duração e ordem, não para hora do dia.
- **H5 (o `vigia` de progresso olha só a pasta de topo da sessão):** sustenta: 21 avisos "sem progresso" citando sempre o passo [2] enquanto `progresso.txt` avançava 16 passos (a cada ~76 s) e o `degraus.csv` ficou completo; refutaria: avisos só quando o plano de fato parou; teste: o vigia olhar `real/` e `progresso.txt`, ou um passo parado de propósito. É erro de aviso, não de dado: o resultado não depende dele.
- **H6 (o round trip tem excursões de milissegundos que não dependem do reinício do `assentar`):** sustenta: aquecimento acima de 3000 µs em boa parte das rodadas dos dois pacotes, inclusive com 0 reinícios, e um passo de dados com 6000 µs; refutaria: excursões só em rodadas com reinício, ou nenhuma em passo de dados em novas colheitas; teste: registrar o p50 do aquecimento no `degraus.csv` e repetir a célula F09 com mais rodadas. Causa: nenhuma sustentada.

Dados: `docs/resultados_quantum.json`, chave `irf_0212` (aditiva).

## #0213 — `f18len` (F18 cortada), `blocos` (D3/D8 nos blocos 6/12/24/48 com round trip) e hipóteses H-b1, H-b2, H-b3

Colheita `20261206-195136` (datada; `ultimo` nunca): 2026-12-06 22:42:02 | pacote #0213 | limite 21600 s (horário do Pi, relógio da imagem + 3 h; só durações valem; hora da pasta no PC 19:51). Só 48 kHz (o NAM só roda a 48 kHz; 96 e 192 kHz são N/A para cadeias com NAM). Todo número tem unidade, N e configuração; `percentil_def`: posto mais próximo, ceil(n·p) (docs/PERCENTIS.md) nos percentis por chamada e no `rig sim`; medianas entre chamadas são medianas. Medido (Pi) separado de calculado e de hipótese.

### Higiene da colheita

- pasta datada `20261206-195136`; pacote da colheita: #0213 (`colheita.txt`/`origem.txt`).
- sessões do plano com `pacote #0213` em `quando.txt`: 3 de 3 (semente, f18len, blocos).
- `blocos_hist/p0213/degraus.csv` idêntico a `blocos/real/degraus.csv` (usado aqui: `blocos_hist/p0213`).
- `degraus.csv`: 184 passos de dados; configs ['s1n1', 's2']; `lat_decl_am` [0.0]; boots ['p0213_70087']; colunas novas `bloco_quadros`, `aquec_p50_us` presentes.
- restos de pacotes anteriores na colheita (`nam`, `oito`, `ir_formatos`, `irf_hist`, `rig*` …): **não entram**; só `f18len`, `blocos` e `blocos_hist/p0213`.
- resultados das sessões: `RESULTADO semente OK 4/4`; `RESULTADO f18len OK 1/1`; `RESULTADO blocos FALHA 2/3`.

### Conclusão (dado medido; causa é hipótese)

- **f18len (`rig sim`, bloco 6, N 20000 blocos, 2 execuções):** média 2.5 / 3.4 / 8.7 / 18.1 µs para 1000 / 2000 / 4000 / 7067 ms; as duas execuções diferem até 0.1 µs na média. **H-len: o corte de 1000 ms (2.5 µs) não cai na faixa que sustentaria (1,4–2,0 µs) nem na que refutaria (> 3 µs).** H-cache: sem joelho em ~1,3 s; a inclinação sobe entre 2 e 4 s (tabela 1.2). Nenhuma das duas decidida.
- **D3 (NAM A2 Full + IR, `rig sim`):** pior caso de 24.6 % do orçamento do bloco no pior bloco, nos 4 blocos. **D8 (oito cadeias):** p99,9 de 553 / 847 / 905 / 1026 µs contra orçamentos de 125 / 250 / 500 / 1000 µs; só o bloco 48 fica perto de caber (p99,9 102.6 % do orçamento, 182 de 20000 blocos acima de 100 %).
- **Round trip (laço real, S1, carga 0):** D8 íntegro em b6 4/4, b12 2/3, b24 4/4, b48 4/4; com carga 62,5 µs/mf: b6 0/4, b12 0/3, b24 4/4, b48 4/4. H-b1 não refutada; H-b2 não refutada no bloco fixo (D0b48 − D0b6 = 750 µs, previsto 875 µs) e não vale no bloco variável; H-b3 depende da carga (seção 4). `real_pareado` falhou por limite do `grep` do Pi (seção 3.7), não por falta de dado.

### (1) `f18len`: a mesma F18 cortada em 1000 / 2000 / 4000 ms e inteira (`rig sim`, 48 kHz, bloco 6, N 20000 blocos por execução; orçamento 125 µs)

| corte | taps (48 kHz) | partições etapa 2 (calc.) | espectros (KB, calc.) | execução | média (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) | blocos > 50 % | blocos > 100 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1000 ms | 48000 | 185 | 371 | 1 | 2.5 | 0.2 | 21.9 | 22.2 | 29.4 | 23.5 | 0 | 0 |
| 1000 ms | 48000 | 185 | 371 | 2 | 2.5 | 0.2 | 21.8 | 22.2 | 28.7 | 22.9 | 0 | 0 |
| 2000 ms | 96000 | 372 | 747 | 1 | 3.4 | 0.2 | 24.3 | 24.6 | 80.8 | 64.7 | 3 | 0 |
| 2000 ms | 96000 | 372 | 747 | 2 | 3.4 | 0.2 | 24.3 | 24.5 | 76.4 | 61.1 | 3 | 0 |
| 4000 ms | 192000 | 747 | 1500 | 1 | 8.7 | 0.2 | 39.2 | 44.2 | 64.2 | 51.3 | 1 | 0 |
| 4000 ms | 192000 | 747 | 1500 | 2 | 8.7 | 0.2 | 39.3 | 43.7 | 73.3 | 58.6 | 1 | 0 |
| 7067 ms (inteira) | 339222 | 1323 | 2656 | 1 | 18.0 | 0.2 | 64.6 | 69.9 | 104.6 | 83.7 | 402 | 0 |
| 7067 ms (inteira) | 339222 | 1323 | 2656 | 2 | 18.1 | 0.2 | 64.6 | 69.6 | 149.3 | 119.4 | 397 | 1 |

Partições e espectros são **calculados** (partições = ceil((taps − 768)/256), espectros = partições × 257 bins × 2 floats × 4 B; `os-irf/nam/src/conv.rs`, b = 16), não medidos.

#### 1.1 Mesma contagem de taps, outro arquivo (referência medida no #0212, `rig sim` bloco 6, N 20000)

| arquivo (#0212 ou #0213) | média (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | N (blocos) |
|---|---|---|---|---|---|---|
| F08 | 1.5 | 0.2 | 19.1 | 19.2 | 21.3 | 20000 |
| F17 | 1.7 | 0.2 | 19.6 | 19.6 | 22.2 | 20000 |
| F18 | 18.6 | 0.2 | 62.7 | 68.3 | 93.3 | 20000 |
| F18 cortada 1000 ms (#0213, execução 1) | 2.5 | 0.2 | 21.9 | 22.2 | 29.4 | 20000 |

F17 (1000 ms, 48000 taps) e F18-1000 ms têm a **mesma contagem de taps**, mas a média difere 0.8 µs (47 %) e o p99,9 2.6 µs; as duas execuções do #0213 coincidem (±0,0 a 0,1 µs na média). A previsão do Lab ("o `rig sim` não olha o conteúdo") estava ancorada na igualdade F17 = F18-1000 ms: ela **não se confirma** na média.

#### 1.2 Custo marginal por partição (calculado das médias das duas execuções)

| corte | partições (calc.) | média das 2 execuções (µs) | média ÷ partições (ns/partição) | inclinação desde o corte anterior (ns/partição) |
|---|---|---|---|---|
| 1000 ms | 185 | 2.5 | 13.5 | — |
| 2000 ms | 372 | 3.4 | 9.1 | 4.8 |
| 4000 ms | 747 | 8.7 | 11.6 | 14.1 |
| 7067 ms | 1323 | 18.1 | 13.6 | 16.2 |

Previsão do Lab (nota `F18_balao_nota.md`, linear em partições a partir de F08 e F17 do #0210/#0212): 1000 ms 1.7 µs (observado 2.5 µs, 0.8 µs acima); 2000 ms 1.9 µs (observado 3.4 µs, 1.5 µs acima); 4000 ms 2.3 µs (observado 8.7 µs, 6.4 µs acima). Valores da previsão: calculados; observados: medidos.

#### 1.3 Veredito (hipóteses; o pré-registro está em `F18_balao_nota.md`)

- **H-len (custo segue o comprimento, não o formato): nem sustentada nem refutada.** Critério do pré-registro: sustenta se F18-1000 ms ficar entre 1,4 e 2,0 µs; refuta se passar de 3 µs. Medido 2.5 µs nas duas execuções: fora da faixa de sustento e abaixo da de refutação. A direção se confirma (média cresce com o corte), mas não é linear: média ÷ partições = 13.5 / 9.1 / 11.6 / 13.6 ns.
- **H-cache (espectro além do L2/L3): não decidida; o joelho previsto não aparece onde foi previsto.** A inclinação entre 1000 e 2000 ms é a menor (4.8 ns/partição; espectros 371 → 747 KB, onde o L2 de 512 KB seria cruzado) e o salto vem entre 2000 e 4000 ms (14.1 ns/partição; 747 → 1500 KB, abaixo dos 2 MB de L3; caches por especificação do BCM2712, não medidos). Com 4 pontos, uma curva suave convexa (sem joelho de cache) explica os dados igualmente bem. Teste que decide: cortes em 1500 e 3000 ms no `rig sim` (só CPU).

### (2) Custo de D3 (NAM A2 Full + IR de caixa) e D8 (oito cadeias) por bloco no `rig sim` (48 kHz, N 20000 blocos por célula)

| item | orçamento do bloco (µs) | média (µs) | média por quadro (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% do orçamento) | blocos > 50 % | blocos > 100 % | blocos > 100 % (% de 20000) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D3b6 | 125 | 9.5 | 1.58 | 7.4 | 28.0 | 28.1 | 30.7 | 24.6 | 0 | 0 | 0.0 |
| D3b12 | 250 | 15.1 | 1.26 | 12.1 | 35.6 | 49.9 | 50.0 | 20.0 | 0 | 0 | 0.0 |
| D3b24 | 500 | 29.7 | 1.24 | 25.5 | 61.5 | 61.7 | 61.9 | 12.4 | 0 | 0 | 0.0 |
| D3b48 | 1000 | 60.3 | 1.26 | 68.3 | 83.1 | 84.1 | 86.4 | 8.6 | 0 | 0 | 0.0 |
| D8b6 | 125 | 118.2 | 19.70 | 88.2 | 508.6 | 552.8 | 637.9 | 510.4 | 20000 | 2930 | 14.7 |
| D8b12 | 250 | 188.8 | 15.73 | 127.7 | 604.4 | 846.9 | 918.9 | 367.5 | 12482 | 2952 | 14.8 |
| D8b24 (outlier no pior) | 500 | 351.0 | 14.62 | 262.6 | 863.4 | 904.8 | 46134.2 | 9226.8 | 12700 | 4090 | 20.4 |
| D8b48 | 1000 | 652.3 | 13.59 | 721.3 | 999.2 | 1025.9 | 1082.6 | 108.3 | 11665 | 182 | 0.9 |

**Outlier em D8b24:** pior bloco 46134.2 µs (9226.8 % do orçamento de 500 µs), 51× o p99,9 do mesmo `rig sim` (904.8 µs); 1 bloco em 20000. Fica na tabela como medido. Sem ele, a média seria 348.7 µs (calculado de média × N − pior, com a média arredondada a 0,1 µs); p50, p99 e p99,9 não mudam por 1 bloco. Interpretação (H8): interrupção/preempção de um único bloco; sustenta: 1 bloco entre 20000 e p99,9 normal; refuta: repetir o `rig sim` D8b24 e o mesmo valor aparecer; teste: nova execução (só CPU, cerca de 1 min).

Razão D8 ÷ D3 (calculada; 8 se o custo fosse linear nas 8 instâncias):

| bloco | média | p50 | p99 |
|---|---|---|---|
| b6 | 12.4 | 11.9 | 18.2 |
| b12 | 12.5 | 10.6 | 17.0 |
| b24 | 11.8 | 10.3 | 14.0 |
| b48 | 10.8 | 10.6 | 12.0 |

### (3) Degraus D0/D3/D8 × blocos 6/12/24/48, laço real com round trip

184 passos de dados (de 192 previstos), 28 não íntegros; 4 rodadas de 15 s por passo; S1 = bloco fixo, S2 = bloco variável (`config` `s1n1` e `s2` no csv; não aparece `s2na`: o S2 também rodou nos itens com NAM); cargas sintéticas 0 e 62,5 µs/mf; unidade de análise = chamada (rodada). Estatística só sobre passos íntegros com cliques; N entre parênteses.

#### 3.1 Integridade (passos íntegros / passos de dados)

| item | S1 carga 0 | S1 carga 62,5 | S2 carga 0 | S2 carga 62,5 |
|---|---|---|---|---|
| D0b6 | 3/3 | 3/3 | 3/3 | 3/3 |
| D0b12 | 4/4 | 4/4 | 2/4 | 2/4 |
| D0b24 | 4/4 | 4/4 | 4/4 | 4/4 |
| D0b48 | 4/4 | 4/4 | 2/4 | 2/4 |
| D3b6 | 4/4 | 4/4 | 4/4 | 4/4 |
| D3b12 | 3/4 | 3/4 | 3/4 | 3/4 |
| D3b24 | 4/4 | 4/4 | 4/4 | 4/4 |
| D3b48 | 4/4 | 4/4 | 4/4 | 4/4 |
| D8b6 | 4/4 | 0/4 | 4/4 | 0/4 |
| D8b12 | 2/3 | 0/3 | 2/3 | 0/3 |
| D8b24 | 4/4 | 4/4 | 4/4 | 4/4 |
| D8b48 | 4/4 | 4/4 | 4/4 | 4/4 |

Chamadas sem nenhum passo de dados (`FALHA vivo_travou`, o laço não terminou no prazo): D0b6 rodada 2 (43 s, fase 3 de 5, local 10 = ler captura); D8b12 rodada 3 (68 s, fase 3 de 5, local 12 = cadeia).

Passos com 0 cliques medidos (íntegro = FALHA, sem p50): 14, em D0b12 s2, D0b48 s2, D3b12 s1n1, D3b12 s2, D8b12 s1n1, D8b12 s2.

#### 3.2 Round trip pela cadeia no passo (S1, bloco fixo): p50 e p99 por chamada, mediana [mín–máx] (N chamadas íntegras), µs

| item | p50 carga 0 | p99 carga 0 | p50 carga 62,5 | p99 carga 62,5 |
|---|---|---|---|---|
| D0b6 | 1750 [1750–1750] (3) | 1750 [1750–1875] (3) | 1750 [1749–1750] (3) | 1750 [1750–1875] (3) |
| D0b12 | 1812 [1749–1875] (4) | 1876 [1750–2001] (4) | 1812 [1750–1875] (4) | 1876 [1750–2000] (4) |
| D0b24 | 2125 [2124–2249] (4) | 2251 [2250–2251] (4) | 2125 [2125–2250] (4) | 2250 [2250–2251] (4) |
| D0b48 | 2562 [2499–2749] (4) | 2688 [2500–2751] (4) | 2562 [2499–2749] (4) | 2688 [2501–2751] (4) |
| D3b6 | 2062 [1875–2125] (4) | 2126 [2000–2250] (4) | 2124 [1875–2125] (4) | 2250 [2000–2250] (4) |
| D3b12 | 2250 [2125–2250] (3) | 2250 [2250–2375] (3) | 2250 [2125–2250] (3) | 2375 [2250–2375] (3) |
| D3b24 | 2312 [2250–2375] (4) | 2376 [2375–2500] (4) | 2437 [2375–2500] (4) | 2501 [2500–2625] (4) |
| D3b48 | 2938 [2875–3000] (4) | 3063 [3000–3125] (4) | 3062 [3000–3125] (4) | 3188 [3125–3250] (4) |
| D8b6 | 2565 [2498–7276] (4) | 2638 [2636–8891] (4) | — (0) | — (0) |
| D8b12 | 2621 [2619–2623] (2) | 2820 [2773–2866] (2) | — (0) | — (0) |
| D8b24 | 2749 [2631–2877] (4) | 3016 [3014–3134] (4) | 2887 [2769–2994] (4) | 3130 [3109–3255] (4) |
| D8b48 | 3190 [2990–3250] (4) | 3632 [3505–3749] (4) | 3122 [3000–3251] (4) | 3688 [3505–3752] (4) |

Passos S1 não íntegros que têm p50 (ficam fora da tabela): D8b6 15128 [14872–15250] (4) µs; D8b12 18752 [18623–18882] (2) µs.
Passos **íntegros** com p50 ≥ 2000 µs acima da mediana da própria célula (excursão de ms, H6): D8b6 s1n1 carga 0 rodada 4: p50 7276 µs (mediana da célula 2565).

#### 3.3 Degrau − D0 na mesma rodada e no mesmo bloco (S1), µs: mediana [mín–máx] (N pares)

| item | p50 carga 0 | p99 carga 0 | p50 carga 62,5 | p99 carga 62,5 |
|---|---|---|---|---|
| D3b6 | 250 [125–375] (3) | 375 [250–376] (3) | 375 [126–375] (3) | 375 [250–500] (3) |
| D3b12 | 376 [375–500] (3) | 499 [249–500] (3) | 375 [375–500] (3) | 500 [375–500] (3) |
| D3b24 | 187 [1–251] (4) | 124 [124–250] (4) | 312 [125–375] (4) | 250 [249–375] (4) |
| D3b48 | 376 [126–500] (4) | 437 [250–500] (4) | 438 [375–625] (4) | 562 [375–625] (4) |
| D8b6 | 877 [748–5526] (3) | 888 [888–7016] (3) | — (0) | — (0) |
| D8b12 | 872 [869–874] (2) | 1006 [897–1116] (2) | — (0) | — (0) |
| D8b24 | 624 [382–753] (4) | 765 [763–884] (4) | 762 [519–869] (4) | 880 [858–1005] (4) |
| D8b48 | 508 [491–742] (4) | 1001 [885–1005] (4) | 562 [373–626] (4) | 1003 [874–1125] (4) |

#### 3.4 S1 (bloco fixo) × S2 (bloco variável) na mesma chamada: S2 − S1, µs (regra: IC 95 % por bootstrap de chamadas, 2000 reamostragens, semente 1, exclui 0 e |efeito| ≥ 125 µs)

| item | carga (µs/mf) | N pares | Δp50 mediana [mín–máx] (N) | veredito p50 | Δp99 mediana [mín–máx] (N) | veredito p99 |
|---|---|---|---|---|---|---|
| D0b6 | 0 | 3 | -125 [-125–-1] (3) | separa (≥ 1 patamar) | 0 [-125–0] (3) | não separa |
| D0b6 | 62.5 | 3 | -124 [-125–-1] (3) | separa < 1 patamar | 0 [-125–0] (3) | não separa |
| D0b12 | 0 | 2 | -188 [-250–-126] (2) | separa (≥ 1 patamar) | -188 [-251–-126] (2) | separa (≥ 1 patamar) |
| D0b12 | 62.5 | 2 | -188 [-250–-126] (2) | separa (≥ 1 patamar) | -188 [-250–-126] (2) | separa (≥ 1 patamar) |
| D0b24 | 0 | 4 | -438 [-499–-375] (4) | separa (≥ 1 patamar) | -500 [-501–-376] (4) | separa (≥ 1 patamar) |
| D0b24 | 62.5 | 4 | -438 [-500–-376] (4) | separa (≥ 1 patamar) | -500 [-501–-373] (4) | separa (≥ 1 patamar) |
| D0b48 | 0 | 2 | -937 [-998–-876] (2) | separa (≥ 1 patamar) | 21626 [-1001–44252] (2) | não separa |
| D0b48 | 62.5 | 2 | -938 [-1000–-875] (2) | separa (≥ 1 patamar) | -1000 [-1001–-999] (2) | separa (≥ 1 patamar) |
| D3b6 | 0 | 4 | -124 [-125–-1] (4) | separa < 1 patamar | -124 [-126–0] (4) | não separa |
| D3b6 | 62.5 | 4 | -63 [-126–0] (4) | não separa | -125 [-250–-125] (4) | separa (≥ 1 patamar) |
| D3b12 | 0 | 3 | -250 [-250–-250] (3) | separa (≥ 1 patamar) | -250 [-250–-125] (3) | separa (≥ 1 patamar) |
| D3b12 | 62.5 | 3 | -250 [-250–-126] (3) | separa (≥ 1 patamar) | -250 [-250–-250] (3) | separa (≥ 1 patamar) |
| D3b24 | 0 | 4 | -438 [-500–-376] (4) | separa (≥ 1 patamar) | -500 [-501–-375] (4) | separa (≥ 1 patamar) |
| D3b24 | 62.5 | 4 | -562 [-625–-501] (4) | separa (≥ 1 patamar) | -624 [-626–-501] (4) | separa (≥ 1 patamar) |
| D3b48 | 0 | 4 | -1000 [-1000–-876] (4) | separa (≥ 1 patamar) | -1000 [-1001–-999] (4) | separa (≥ 1 patamar) |
| D3b48 | 62.5 | 4 | -1125 [-1125–-1125] (4) | separa (≥ 1 patamar) | -1125 [-1125–-1125] (4) | separa (≥ 1 patamar) |
| D8b6 | 0 | 4 | -65 [-4649–1] (4) | não separa | -124 [-3149–-13] (4) | separa < 1 patamar |
| D8b6 | 62.5 | 0 | — (0) | sem dados | — (0) | sem dados |
| D8b12 | 0 | 2 | -124 [-127–-120] (2) | separa < 1 patamar | -248 [-254–-242] (2) | separa (≥ 1 patamar) |
| D8b12 | 62.5 | 0 | — (0) | sem dados | — (0) | sem dados |
| D8b24 | 0 | 4 | -132 [-254–-127] (4) | separa (≥ 1 patamar) | -367 [-389–-268] (4) | separa (≥ 1 patamar) |
| D8b24 | 62.5 | 4 | -254 [-267–-245] (4) | separa (≥ 1 patamar) | -414 [-489–-356] (4) | separa (≥ 1 patamar) |
| D8b48 | 0 | 4 | -694 [-751–-616] (4) | separa (≥ 1 patamar) | -1112 [-1124–-979] (4) | separa (≥ 1 patamar) |
| D8b48 | 62.5 | 4 | -504 [-628–-500] (4) | separa (≥ 1 patamar) | -988 [-1107–-975] (4) | separa (≥ 1 patamar) |

Com N ≤ 4 pares o IC por bootstrap é grosseiro; a coluna de pares mostra todos os extremos.

#### 3.5 Custo da cadeia por bloco no laço real (S1, carga 0) contra o `rig sim` do mesmo bloco, µs

| item | P99,9 no laço: mediana [mín–máx] (N passos) | máximo no laço, pior passo | `rig sim` p99,9 | `rig sim` pior |
|---|---|---|---|---|
| D0b6 | 0.2 [0.2–0.2] (3) | 0.1 | — | — |
| D0b12 | 0.2 [0.2–0.2] (4) | 0.3 | — | — |
| D0b24 | 0.2 [0.2–0.2] (4) | 0.4 | — | — |
| D0b48 | 0.2 [0.2–0.2] (4) | 0.4 | — | — |
| D3b6 | 28.5 [28.2–46.5] (4) | 46.7 | 28.1 | 30.7 |
| D3b12 | 50.1 [50.0–50.2] (4) | 50.3 | 49.9 | 50.0 |
| D3b24 | 61.5 [61.5–62.0] (4) | 61.9 | 61.7 | 61.9 |
| D3b48 | 83.0 [82.8–83.5] (4) | 83.7 | 84.1 | 86.4 |
| D8b6 | 512.0 [512.0–512.0] (4) | 872.6 | 552.8 | 637.9 |
| D8b12 | 512.0 [512.0–512.0] (3) | 883.4 | 846.9 | 918.9 |
| D8b24 | 512.0 [512.0–512.0] (4) | 991.1 | 904.8 | 46134.2 |
| D8b48 | 512.0 [512.0–512.0] (4) | 1111.7 | 1025.9 | 1082.6 |

D3: o P99,9 no laço (mediana dos passos) e o p99,9 do `rig sim` do mesmo bloco diferem até 1.1 µs nos 4 blocos.

**P99,9 do laço = 512,0 µs em 60 de 60 passos de D8** (todos os blocos), enquanto o máximo do mesmo passo chega a 46182.7 µs e o `rig sim` dá p99,9 de 553 a 1026 µs. Isso é medido; a causa é a hipótese H7 (a seção 4).

#### 3.6 Aquecimento (`aquec_p50_us`: p50 do passo de aquecimento da chamada) × p50 dos passos de dados (S1, carga 0)

| item | aquec p50 por chamada: mediana [mín–máx] (N) | chamadas com aquec = 0 (sem cliques) | p50 dos dados S1 c0: mediana [mín–máx] (N) | aquec − dados: mediana [mín–máx] (N) | chamadas com diferença ≥ 125 µs |
|---|---|---|---|---|---|
| D0b6 | 2500 [2500–2500] (3) | 0 | 1750 [1750–1750] (3) | 750 [750–750] (3) | 3 |
| D0b12 | 2562 [2374–4500] (4) | 0 | 1812 [1749–1875] (4) | 750 [625–2625] (4) | 4 |
| D0b24 | 2625 [2624–5249] (4) | 0 | 2125 [2124–2249] (4) | 500 [375–3124] (4) | 4 |
| D0b48 | 2625 [2375–9375] (4) | 0 | 2562 [2499–2749] (4) | -62 [-124–6875] (4) | 1 |
| D3b6 | 3062 [2750–3750] (4) | 0 | 2062 [1875–2125] (4) | 938 [750–1875] (4) | 4 |
| D3b12 | 2812 [0–3000] (4) | 1 | 2250 [2125–2250] (3) | 625 [625–750] (3) | 3 |
| D3b24 | 2750 [2625–2750] (4) | 0 | 2312 [2250–2375] (4) | 376 [375–500] (4) | 4 |
| D3b48 | 3625 [3000–6750] (4) | 0 | 2938 [2875–3000] (4) | 688 [0–3875] (4) | 3 |
| D8b6 | 2440 [2376–2628] (4) | 0 | 2565 [2498–7276] (4) | -184 [-4648–-5] (4) | 0 |
| D8b12 | 2500 [0–2623] (3) | 1 | 2621 [2619–2623] (2) | -60 [-119–0] (2) | 0 |
| D8b24 | 2746 [2630–2883] (4) | 0 | 2749 [2631–2877] (4) | -0 [-6–6] (4) | 0 |
| D8b48 | 3126 [2996–3248] (4) | 0 | 3190 [2990–3250] (4) | -5 [-122–6] (4) | 0 |

Chamadas com aquecimento medido (> 0 µs) e dado íntegro S1 c0: 44; aquecimento > 3000 µs em 11; diferença ≥ 125 µs em 26 de 44.

Por grupo: D0 e D3 têm aquecimento ≥ 125 µs acima do p50 dos dados em 26 de 30 chamadas (diferença mediana 626 µs); D8, em 0 de 14 (diferença mediana -6 µs, pois o próprio p50 de dados do D8 é de 2,5 a 3,2 ms). Aquecimento ≥ 4000 µs em 4 de 44 chamadas.

**Aquecimento × reinício do `assentar`** (reinícios lidos de `relatorio.txt`): 0 reinício(s): 2628 [2375–9375] (33) µs; 1 reinício(s): 2750 [2374–6750] (10) µs; 2 reinício(s): 2741 [2741–2741] (1) µs.

#### 3.7 Por que `real_pareado` falhou

- Código (`os-nam/sdcard/files/testes/blocos/teste.sh:29`): `ck real_pareado "grep 'D8b48 carga 0.00 PAREADO' $1/real/resumo.txt"`. Medido na colheita: a linha **existe** em `blocos/real/resumo.txt` (sim), a partir do byte 18268 de 19578 B.
- `grep` do shell do Pi (`user/src/bin/sh.rs`, `cmd_text`) lê o arquivo em `TXTBUF` de 16384 B (lido do código, não medido no Pi). Linhas que cabem: 97 de 118. Os `resumo.txt` das sessões que passaram em `real_pareado` na mesma colheita têm ir_formatos 13490 B, nam 8351 B, oito 4111 B (todos < 16384 B).
- **H9: `real_pareado` falhou porque o `resumo.txt` (19578 B) passa do buffer de leitura do `grep` do Pi, e a linha procurada fica depois do corte.** Sustenta: byte da linha > tamanho do buffer; as outras sessões têm resumo menor e passam; as demais linhas `ck`/`tinfo` do mesmo teste usam linhas do início do arquivo. Refutaria: `grep 'D8b48 carga 0.00 PAREADO'` achar a linha no Pi com este mesmo arquivo. Teste: no Pi, `grep -c 'D8b48 LATENCIA' /dados/testes/blocos/real/resumo.txt` deve dar 0 (linha também depois do corte) e `grep -c 'D0b6 carga 0.00 S1' ...` deve dar 1. **Não é falha de medição**: os 184 passos de dados e o `resumo.txt` estão completos. Proposta ao Core (escrita, não aplicada): checar a linha no início do arquivo ou ampliar o buffer.

#### 3.8 Falhas por chamada e estabilidade do microquadro por passo

Linhas `FALHA` do `relatorio.txt` por causa e item (rodada inteira, não passo de dados): D0B6 vivo_travou × 1; D3B12 varre_piso_achado × 1; D8B12 varre_piso_achado × 3; D8B12 vivo_travou × 1; D8B24 varre_piso_achado × 4; D8B48 varre_piso_achado × 4; D8B6 varre_piso_achado × 4.

Passos de dados com critério de microquadro ESTAVEL / passos de dados (do `resultado.txt` de cada chamada, linha `INFO varre`):

| item | S1 carga 0 | S1 carga 62,5 | S2 carga 0 | S2 carga 62,5 |
|---|---|---|---|---|
| D0b6 | 3/3 | 3/3 | 3/3 | 3/3 |
| D0b12 | 4/4 | 4/4 | 2/4 | 2/4 |
| D0b24 | 4/4 | 4/4 | 4/4 | 4/4 |
| D0b48 | 4/4 | 4/4 | 2/4 | 2/4 |
| D3b6 | 4/4 | 4/4 | 4/4 | 4/4 |
| D3b12 | 3/4 | 3/4 | 3/4 | 3/4 |
| D3b24 | 4/4 | 4/4 | 4/4 | 4/4 |
| D3b48 | 4/4 | 4/4 | 4/4 | 4/4 |
| D8b6 | 0/4 | 0/4 | 0/4 | 0/4 |
| D8b12 | 0/3 | 0/3 | 0/3 | 0/3 |
| D8b24 | 0/4 | 0/4 | 0/4 | 0/4 |
| D8b48 | 0/4 | 0/4 | 4/4 | 4/4 |

### (4) Hipóteses (interpretação, não dado)

#### H-b1: D8 em bloco 6 não cabe no microquadro

- **Veredito: não refutada.** O critério de refutação do pré-registro (chamadas D8b6 íntegras com P99,9 no laço < 125 µs) **não ocorre**: D8b6 S1 carga 0 tem 4/4 passos íntegros, mas com P99,9 no laço de 512.0 [512.0–512.0] (4) µs (≥ 125 µs em todos; ver H7 sobre o teto de 512,0 µs); com carga 62,5 µs/mf são 0/4 íntegros (p50 dos passos FALHA: 15128 [14872–15250] (4) µs).
- Sustenta: `rig sim` D8b6 p99,9 553 µs (442 % de 125 µs), 2930 de 20000 blocos acima de 100 %; microquadro ESTAVEL em 0 de 16 passos de dados de D8b6; D8b6 − D0b6 (p50, carga 0) 877 [748–5526] (3) µs.
- Ressalva medida: com carga 0 o D8b6 passa na integridade (sequência e contagem), mas já às custas de latência (+875 µs ≈ 7 microquadros no round trip); integridade não é critério de microquadro. Refutaria: passos D8b6 com ESTAVEL e P99,9 < 125 µs. Teste: já feito aqui; repetir só se o código do laço mudar.

#### H-b2: o round trip cresce com o bloco em cerca de (bloco/6 − 1) × 125 µs

| diferença (p50, mesma rodada) | S | carga (µs/mf) | observado, µs: mediana [mín–máx] (N pares) | previsto (bloco/6 − 1) × 125 (µs, calc.) | veredito (IC 95 %) |
|---|---|---|---|---|---|
| D0b12 − D0b6 | S1 | 0 | 0 [-1–124] (3) | 125 | não separa |
| D0b12 − D0b6 | S1 | 62.5 | 1 [0–125] (3) | 125 | não separa |
| D0b12 − D0b6 | S2 | 0 | -1 [-1–-1] (1) | 125 | separa < 1 patamar |
| D0b12 − D0b6 | S2 | 62.5 | 0 [0–0] (1) | 125 | não separa |
| D0b24 − D0b6 | S1 | 0 | 375 [374–499] (3) | 375 | separa (≥ 1 patamar) |
| D0b24 − D0b6 | S1 | 62.5 | 375 [375–501] (3) | 375 | separa (≥ 1 patamar) |
| D0b24 − D0b6 | S2 | 0 | 1 [0–125] (3) | 375 | não separa |
| D0b24 − D0b6 | S2 | 62.5 | 0 [0–125] (3) | 375 | não separa |
| D0b48 − D0b6 | S1 | 0 | 750 [749–999] (3) | 875 | separa (≥ 1 patamar) |
| D0b48 − D0b6 | S1 | 62.5 | 751 [749–875] (3) | 875 | separa (≥ 1 patamar) |
| D0b48 − D0b6 | S2 | 0 | 126 [126–126] (1) | 875 | separa (≥ 1 patamar) |
| D0b48 − D0b6 | S2 | 62.5 | 125 [125–125] (1) | 875 | separa (≥ 1 patamar) |

- **Veredito: não refutada (sustentada).** D0b48 − D0b6 (S1, carga 0, p50) = 750 µs (previsto 875 µs; o critério de refutação era "perto de 0 ou muito acima de 875 µs"). Os blocos 12 e 24 dão 0 e 375 µs (previstos 125 e 375 µs): desvio de até 1 patamar de 125 µs, que é a resolução do relógio de cliques.
- **Só vale para o bloco fixo (S1).** No S2 (bloco variável) o round trip do D0 quase não cresce com o bloco: D0b24 − D0b6 = 1 µs (previsto 375 µs; N 3 pares), e D0b48 S2 tem 1 par (2 de 4 chamadas sem cliques). Hipótese (H11): no bloco variável o laço processa o que chegou, sem juntar o bloco inteiro. Sustenta: Δ de S2 ≈ 0 em b12 e b24. Refuta: S2 crescer como S1 com N ≥ 4 pares em b48. Teste: repetir D0b48 S2 (os passos sem cliques são o H2, fora do escopo). Critério de refutação do pré-registro da H-b2: D0b48 − D0b6 perto de 0 ou muito acima de 875 µs (não ocorre no S1).

#### H-b3: o menor bloco em que D8 é íntegro é 24 ou 48 quadros

| item | íntegros S1 carga 0 | íntegros S1 carga 62,5 | microquadro ESTAVEL S1 carga 0 | microquadro ESTAVEL S1 carga 62,5 | microquadro ESTAVEL S2 carga 0 | microquadro ESTAVEL S2 carga 62,5 | `rig sim` p99,9 (µs) | orçamento (µs) | p99,9 (% do orçamento) |
|---|---|---|---|---|---|---|---|---|---|
| D8b6 | 4/4 | 0/4 | 0/4 | 0/4 | 0/4 | 0/4 | 553 | 125 | 442 |
| D8b12 | 2/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 847 | 250 | 339 |
| D8b24 | 4/4 | 4/4 | 0/4 | 0/4 | 0/4 | 0/4 | 905 | 500 | 181 |
| D8b48 | 4/4 | 4/4 | 0/4 | 0/4 | 4/4 | 4/4 | 1026 | 1000 | 103 |

- **Veredito: não decidida; depende da carga e do critério.** (a) Pelo critério literal do pré-registro ("D8b12 íntegro" refuta), D8b12 carga 0 tem 2/3 íntegros, **o que refuta H-b3 em carga 0**; mas D8b6 também é íntegro em carga 0 (4/4), então integridade em carga 0 não separa os blocos. (b) Com carga 62,5 µs/mf, o menor bloco íntegro é 24 (b6 0/4, b12 0/3, b24 4/4, b48 4/4), **o que sustenta H-b3**. D8b48 é íntegro (não refuta pelo segundo critério).
- O custo por bloco do `rig sim` não prevê isso: D8b24 tem p99,9 de 905 µs (181 % de 500 µs) e mesmo assim passa; só o b48 fica em 103 %. Isto sugere que o laço absorve estouros de bloco em latência (H-b2) antes de perder quadros. Sugestão para o pré-registro seguinte: dizer a carga e usar ESTAVEL do microquadro além de íntegro.

#### H6 (Lab): o round trip tem excursões de milissegundos no aquecimento que não dependem do reinício do `assentar`

- **Veredito: sustentada em parte.** Critério de refutação (pré-registro): `aquec_p50_us` perto do p50 dos passos de dados. Em D0 e D3 não está perto: aquecimento acima do dado em 26 de 30 chamadas (mediana 626 µs, quase sempre um deslocamento de 375 a 940 µs, não uma excursão), com 4 chamadas de 44 em ≥ 4000 µs (excursões de ms). Em D8 o aquecimento é igual ao dado (0 de 14). Independência do reinício: 0 reinício(s): mediana 2628 µs (N 33); 1 reinício(s): mediana 2750 µs (N 10); 2 reinício(s): mediana 2741 µs (N 1) (sem diferença de ordem de patamar).
- Alternativa a testar (H12): o aquecimento é o primeiro passo depois do `assentar`, de 5 s (`seg_aq=5`), e carrega o transitório de acomodação; sustenta: deslocamento quase constante por item (D0b6: 750 µs nas 3 chamadas); refuta: aquecimento de 15 s com o mesmo deslocamento; teste: `autoconf` com `seg_aq=15` (Core; proposta escrita).

#### Hipóteses novas

| # | afirmação | sustenta | refutaria | teste |
|---|---|---|---|---|
| H7 | o P99,9 de 512,0 µs no laço é teto do histograma de custo, não medida | 512,0 em 60/60 passos de D8 de blocos de orçamento diferentes, com máximo do mesmo passo acima disso e `rig sim` p99,9 de 553 a 1026 µs | algum passo D8 com P99,9 ≠ 512,0 e máximo < 512 µs | ler o código do histograma do laço (Core; proposta escrita) |
| H-len | o custo da IR longa segue o número de taps, não o conteúdo | direção: média sobe com o corte (2.5 / 3.4 / 8.7 / 18.1 µs) | F18-1000 ms > 3 µs (não ocorreu: 2.5 µs) | F17 e F18-1000 ms (mesmos taps) diferem 0.8 µs: contradiz "só taps"; teste: `rig sim` de um arquivo de 48000 taps de outra fonte, no mesmo boot |
| H-cache | o custo por partição sobe quando o espectro passa do L2/L3 | inclinação marginal sobe de 4.8 a 14.1 ns/partição entre 1–2 s e 2–4 s | média ÷ partições constante de 1 a 7 s (não é: 13.5 / 9.1 / 11.6 / 13.6 ns) | cortes em 1500 e 3000 ms e `perf` de cache-miss (não existe no LeanOS: fora do alcance) |
| H10 | oito cadeias custam mais que 8× uma cadeia (razão 10,8–12,5× na média) | razão > 8 nos 4 blocos | razão ≤ 8 em algum bloco com N 20000 | `rig sim` com 2, 4 e 8 instâncias no mesmo bloco |

Dados: `docs/resultados_quantum.json`, chave `blocos_0213` (aditiva).

## #0216 — f18len (5 cortes), decomp do D8, fronteira (1–8 cadeias, D0/D4/D6/D8) e H-46

Colheita `20261207-091005` (datada; `ultimo` nunca): 2026-12-07 01:20:53 | pacote #0216 | limite 21600 s (horário do Pi, relógio da imagem + 3 h; só durações valem; hora da pasta no PC 09:10). Só 48 kHz (o NAM só roda a 48 kHz). Todo número tem unidade, N e configuração; `percentil_def`: posto mais próximo, ceil(n·p) (docs/PERCENTIS.md); medianas entre chamadas são medianas. Medido (Pi) separado de calculado e de hipótese. `rig sim`: bloco 6 (125 µs) salvo indicação, N 20000 blocos.

### Higiene da colheita

- pasta datada `20261207-091005` em `os\out\testes` (não `os-pkgteste`); pacote da colheita: #0216 (`colheita.txt`, `fronteira_hist/p0216/origem.txt`).
- sessões do plano com `pacote #0216` em `quando.txt`: 4 de 4 (semente, f18len, decomp, fronteira).
- `fronteira_hist/p0216/degraus.csv` idêntico a `fronteira/real/degraus.csv` (usado aqui: `fronteira_hist/p0216`).
- `degraus.csv`: 192 passos de dados; configs ['s1n1', 's2']; `lat_decl_am` [0.0]; boots ['p0216_152409'].
- `decomp.ant`, `f18len.ant`, `autoconf`, `nam`, `oito`, `blocos`, `ir_formatos`, `rig*` …: restos de pacotes anteriores, **não entram**.
- `gap_audio` e `gravacoes_dados` (linhas novas, 2ª e 3ª do resultado do rig): presentes em 59 resultados; latência declarada nos boards do decomp: [0] amostras.
- resultados das sessões: `RESULTADO semente OK 4/4`; `RESULTADO f18len OK 1/1`; `RESULTADO decomp OK 1/1`; `RESULTADO fronteira OK 3/3`.

### Conclusão (dado medido; causa é hipótese)

- **f18len (média, µs; 2 execuções, N 20000):** 1000 ms 2.4 / 1500 ms 3.0 / 2000 ms 3.7 / 3000 ms 5.0 / 4000 ms 8.5 / 7067 ms 17.4. Inclinação (ns/partição): 1000→1500 ms 6.4 / 1500→2000 ms 7.5 / 2000→3000 ms 6.9 / 3000→4000 ms 18.7 / 4000→7067 ms 15.5. Duas faixas: 6.4–7.5 ns/partição até 3000 ms e 15.5–18.7 ns/partição depois. H-len segue não decidida; H-cache, sustentada em parte (joelho existe; não está nos tamanhos de cache previstos).
- **decomp (bloco 6):** NAM 8×/1× = 10.89× na média; IR 8×/1× = 7.92×; IR defasada (`ir8def`) reduz o p99,9 de 149.2 para 32.6 µs sem mudar a média (10.3 × 10.3 µs): **H2 não refutada**. namir8 118.3 µs contra nam8 + ir8 = 101.8 µs (1.16×): H3 não refutada. H1: custo por amostra do nam1 cai 25 % de b6 a b48.
- **fronteira (bloco 6, S1, íntegros carga 0 / carga 62,5 µs/mf):** D0 4/4 · 4/4; D4 4/4 · 4/4; D6 4/4 · 0/4; D8 4/4 · 0/4. `vivo_travou` 0, sem retorno no loopback 0. H-f1 não refutada pelos critérios do pré-registro (vale com carga 62,5; com carga 0 até 8 cadeias são íntegras). H-f2 não decidida (0 travamentos).
- **H-46:** D8 b24 no `rig sim`, 2 execuções dedicadas: pior 1166 e 952 µs, nenhuma acima de 40 ms (critério de refutação do pré-registro atendido para o D8b24 isolado); mas 2 boards do decomp b24 tiveram 1 bloco de ~45 ms (e 1 passo vivo D6b24 com máximo de 45574 µs). Todos em b24. Intervalos de 40–50 ms do kernel: 12 em 59 resultados; 5 são testáveis contra as gravações no /dados: 1 começa junto ao fim de uma gravação (±2 ms) e 4 ficam a 5.5–17.8 s da gravação mais próxima (H-f3: não decidida).

### (1) f18len: a mesma F18 cortada em 1000 / 1500 / 2000 / 3000 / 4000 ms e inteira (`rig sim`, bloco 6, N 20000 por execução)

| corte | taps (48 kHz) | partições (calc.) | espectros (KB, calc.) | execução | média (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) | blocos > 50 % | blocos > 100 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1000 ms | 48000 | 185 | 371 | 1 | 2.4 | 0.2 | 21.7 | 22.7 | 33.3 | 26.7 | 0 | 0 |
| 1000 ms | 48000 | 185 | 371 | 2 | 2.4 | 0.2 | 21.7 | 22.6 | 35.6 | 28.5 | 0 | 0 |
| 1500 ms | 72000 | 279 | 560 | 1 | 3.0 | 0.2 | 23.2 | 23.4 | 40.0 | 32.0 | 0 | 0 |
| 1500 ms | 72000 | 279 | 560 | 2 | 3.0 | 0.2 | 23.1 | 23.3 | 35.4 | 28.3 | 0 | 0 |
| 2000 ms | 96000 | 372 | 747 | 1 | 3.7 | 0.2 | 25.1 | 25.5 | 40.0 | 32.0 | 0 | 0 |
| 2000 ms | 96000 | 372 | 747 | 2 | 3.7 | 0.2 | 25.0 | 25.4 | 40.8 | 32.7 | 0 | 0 |
| 3000 ms | 144000 | 560 | 1124 | 1 | 5.0 | 0.2 | 28.3 | 29.0 | 66.3 | 53.0 | 1 | 0 |
| 3000 ms | 144000 | 560 | 1124 | 2 | 5.0 | 0.2 | 28.2 | 29.0 | 66.4 | 53.1 | 1 | 0 |
| 4000 ms | 192000 | 747 | 1500 | 1 | 8.5 | 0.2 | 38.7 | 40.4 | 55.5 | 44.4 | 0 | 0 |
| 4000 ms | 192000 | 747 | 1500 | 2 | 8.5 | 0.2 | 38.6 | 40.4 | 77.9 | 62.3 | 2 | 0 |
| 7067 ms (inteira) | 339222 | 1323 | 2656 | 1 | 17.4 | 0.2 | 62.4 | 69.4 | 92.3 | 73.8 | 196 | 0 |
| 7067 ms (inteira) | 339222 | 1323 | 2656 | 2 | 17.4 | 0.2 | 62.6 | 69.3 | 74.7 | 59.8 | 204 | 0 |

Partições = ceil((taps − 768)/256) e espectros = partições × 2056 B são **calculados** (`conv.rs`, b = 16), não medidos.

#### 1.1 Custo marginal por partição (média das 2 execuções) e comparação com o #0213

| corte | partições (calc.) | média #0216 (µs) | média ÷ partições (ns/partição) | inclinação desde o corte anterior (ns/partição) | média #0213 (µs; só 1000/2000/4000/7067 ms) |
|---|---|---|---|---|---|
| 1000 ms | 185 | 2.4 | 13.0 | — | 2.5 |
| 1500 ms | 279 | 3.0 | 10.8 | 6.4 | — |
| 2000 ms | 372 | 3.7 | 9.9 | 7.5 | 3.4 |
| 3000 ms | 560 | 5.0 | 8.9 | 6.9 | — |
| 4000 ms | 747 | 8.5 | 11.4 | 18.7 | 8.7 |
| 7067 ms | 1323 | 17.4 | 13.2 | 15.5 | 18.1 |

#### 1.2 Veredito (hipóteses; pré-registro em `F18_balao_nota.md` e `BLOCOS_OITO.md`)

- **H-len (custo segue o comprimento, não o formato): não decidida.** Critério: sustenta se F18-1000 ms ficar entre 1,4 e 2,0 µs; refuta se passar de 3 µs. Medido 2.4 µs nas duas execuções (no #0213: 2.5 µs): de novo entre as duas faixas. Os 5 cortes crescem com o comprimento, de modo não linear.
- **H-cache (espectro além do L2/L3): sustentada em parte.** Com os cortes de 1500 e 3000 ms o joelho aparece: a inclinação é 6.4–7.5 ns/partição até 3000 ms (espectros até 1124 KB, calc.) e 15.5–18.7 ns/partição de 3000 a 7067 ms (≥ 1500 KB), ~2.5× maior. Sustenta o formato (dois regimes). Não sustenta a localização: o joelho cai entre 1,15 e 1,5 MB de espectro (calc.), longe dos 512 KB do L2 e dos 2 MB do L3 (especificação do BCM2712, não medida). Refutaria: média ÷ partições constante de 1 a 7 s (não é: 13.0 / 10.8 / 9.9 / 8.9 / 11.4 / 13.2 ns). Teste: corte em 3500 ms e `rig sim` com a IR de 3000 ms em dois núcleos (se o joelho depender de cache compartilhada).

### (2) decomp: o D8 decomposto no `rig sim` (48 kHz, N 20000 blocos por célula; custo por amostra = média ÷ bloco)

| bloco | board | orçamento (µs) | média (µs) | média por amostra (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% do bloco) | blocos > 50 % | blocos > 100 % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| b6 | lops1 | 125 | 0.6 | 0.100 | 0.6 | 0.6 | 0.7 | 3.0 | 2 | 0 | 0 |
| b6 | lops8a | 125 | 0.8 | 0.133 | 0.8 | 0.8 | 0.8 | 2.0 | 2 | 0 | 0 |
| b6 | lops8b | 125 | 4.0 | 0.667 | 4.0 | 4.0 | 4.2 | 8.6 | 7 | 0 | 0 |
| b6 | octave1 | 125 | 1.0 | 0.167 | 0.2 | 0.2 | 644.0 | 646.3 | 517 | 25 | 25 |
| b6 | tuner1 | 125 | 5.1 | 0.850 | 5.3 | 5.3 | 13.4 | 14.7 | 12 | 0 | 0 |
| b6 | tuner8 | 125 | 40.7 | 6.783 | 42.0 | 42.0 | 106.3 | 111.5 | 89 | 29 | 0 |
| b6 | nam1 | 125 | 8.4 | 1.400 | 7.4 | 28.0 | 28.1 | 28.1 | 22 | 0 | 0 |
| b6 | nam8 | 125 | 91.5 | 15.250 | 73.6 | 388.0 | 406.2 | 530.7 | 425 | 20000 | 1028 |
| b6 | ir1 | 125 | 1.3 | 0.217 | 0.2 | 18.5 | 18.5 | 20.9 | 17 | 0 | 0 |
| b6 | ir8 | 125 | 10.3 | 1.717 | 1.3 | 149.0 | 149.2 | 155.1 | 124 | 469 | 469 |
| b6 | ir8def | 125 | 10.3 | 1.717 | 1.3 | 32.5 | 32.6 | 43.4 | 35 | 0 | 0 |
| b6 | namir1 | 125 | 9.7 | 1.617 | 7.6 | 28.1 | 28.2 | 28.6 | 23 | 0 | 0 |
| b6 | namir8 | 125 | 118.3 | 19.717 | 87.9 | 507.3 | 551.9 | 673.9 | 539 | 20000 | 3204 |
| b6 | lops8 = lops8a + lops8b (soma das médias, calc.) | 125 | 4.8 | 0.800 | — | — | — | — | — | — | — |
| b12 | lops1 | 250 | 1.2 | 0.100 | 1.2 | 1.2 | 1.3 | 2.7 | 1 | 0 | 0 |
| b12 | lops8a | 250 | 1.3 | 0.108 | 1.3 | 1.3 | 1.4 | 2.6 | 1 | 0 | 0 |
| b12 | lops8b | 250 | 7.7 | 0.642 | 7.7 | 7.8 | 8.0 | 10.6 | 4 | 0 | 0 |
| b12 | octave1 | 250 | 1.9 | 0.158 | 0.3 | 0.3 | 644.1 | 646.2 | 258 | 51 | 51 |
| b12 | tuner1 | 250 | 10.4 | 0.867 | 10.5 | 10.5 | 18.6 | 20.6 | 8 | 0 | 0 |
| b12 | tuner8 | 250 | 82.3 | 6.858 | 83.6 | 84.8 | 148.0 | 158.2 | 63 | 58 | 0 |
| b12 | nam1 | 250 | 12.7 | 1.058 | 10.6 | 31.2 | 31.2 | 33.0 | 13 | 0 | 0 |
| b12 | nam8 | 250 | 135.1 | 11.258 | 103.1 | 402.7 | 429.8 | 573.0 | 229 | 4015 | 2000 |
| b12 | ir1 | 250 | 2.5 | 0.208 | 1.6 | 18.6 | 18.7 | 24.2 | 10 | 0 | 0 |
| b12 | ir8 | 250 | 20.4 | 1.700 | 13.2 | 150.1 | 150.3 | 153.9 | 62 | 937 | 0 |
| b12 | ir8def | 250 | 20.4 | 1.700 | 19.4 | 33.6 | 34.4 | 36.1 | 14 | 0 | 0 |
| b12 | namir1 | 250 | 15.2 | 1.267 | 12.3 | 35.7 | 49.9 | 50.0 | 20 | 0 | 0 |
| b12 | namir8 | 250 | 188.5 | 15.708 | 133.3 | 571.7 | 776.8 | 823.4 | 329 | 16352 | 2884 |
| b12 | lops8 = lops8a + lops8b (soma das médias, calc.) | 250 | 9.0 | 0.750 | — | — | — | — | — | — | — |
| b24 | lops1 | 500 | 2.3 | 0.096 | 2.3 | 2.3 | 2.4 | 3.6 | 1 | 0 | 0 |
| b24 | lops8a | 500 | 2.4 | 0.100 | 2.4 | 2.4 | 2.4 | 3.6 | 1 | 0 | 0 |
| b24 | lops8b | 500 | 15.1 | 0.629 | 15.2 | 15.4 | 16.5 | 17.7 | 4 | 0 | 0 |
| b24 | octave1 | 500 | 5.5 | 0.229 | 0.5 | 0.6 | 644.3 | 645.6 | 129 | 155 | 155 |
| b24 | tuner1 | 500 | 20.8 | 0.867 | 21.0 | 21.0 | 29.0 | 32.7 | 6 | 0 | 0 |
| b24 | tuner8 | 500 | 165.9 | 6.913 | 167.1 | 168.3 | 231.6 | 236.8 | 47 | 0 | 0 |
| b24 | nam1 | 500 | 25.0 | 1.042 | 20.9 | 41.4 | 41.5 | 43.2 | 9 | 0 | 0 |
| b24 | nam8 | 500 | 251.9 | 10.496 | 187.4 | 490.7 | 522.6 | 45445.1 | 9089 | 4008 | 71 |
| b24 | ir1 | 500 | 5.0 | 0.208 | 3.1 | 20.4 | 20.4 | 20.6 | 4 | 0 | 0 |
| b24 | ir8 | 500 | 40.4 | 1.683 | 25.5 | 165.2 | 165.3 | 165.8 | 33 | 0 | 0 |
| b24 | ir8def | 500 | 40.5 | 1.688 | 37.4 | 66.6 | 66.7 | 67.2 | 13 | 0 | 0 |
| b24 | namir1 | 500 | 29.7 | 1.238 | 25.4 | 61.4 | 61.6 | 62.1 | 12 | 0 | 0 |
| b24 | namir8 | 500 | 349.1 | 14.546 | 263.0 | 858.7 | 889.8 | 45989.6 | 9198 | 12821 | 4078 |
| b24 | lops8 = lops8a + lops8b (soma das médias, calc.) | 500 | 17.5 | 0.729 | — | — | — | — | — | — | — |
| b48 | lops1 | 1000 | 4.4 | 0.092 | 4.4 | 4.5 | 4.6 | 6.5 | 1 | 0 | 0 |
| b48 | lops8a | 1000 | 4.4 | 0.092 | 4.4 | 4.4 | 4.6 | 7.4 | 1 | 0 | 0 |
| b48 | lops8b | 1000 | 30.0 | 0.625 | 30.1 | 30.5 | 32.0 | 34.1 | 3 | 0 | 0 |
| b48 | octave1 | 1000 | 8.5 | 0.177 | 0.9 | 646.4 | 646.5 | 648.3 | 65 | 234 | 0 |
| b48 | tuner1 | 1000 | 41.6 | 0.867 | 41.9 | 50.0 | 50.0 | 51.7 | 5 | 0 | 0 |
| b48 | tuner8 | 1000 | 331.0 | 6.896 | 333.9 | 398.3 | 398.5 | 405.5 | 40 | 0 | 0 |
| b48 | nam1 | 1000 | 50.5 | 1.052 | 60.6 | 60.9 | 62.6 | 63.1 | 6 | 0 | 0 |
| b48 | nam8 | 1000 | 469.3 | 9.777 | 562.1 | 603.9 | 620.1 | 687.7 | 69 | 10000 | 0 |
| b48 | ir1 | 1000 | 9.8 | 0.204 | 7.9 | 22.1 | 22.3 | 25.0 | 2 | 0 | 0 |
| b48 | ir8 | 1000 | 79.6 | 1.658 | 63.9 | 179.4 | 181.4 | 182.4 | 18 | 0 | 0 |
| b48 | ir8def | 1000 | 79.7 | 1.660 | 86.4 | 101.1 | 102.7 | 103.6 | 10 | 0 | 0 |
| b48 | namir1 | 1000 | 60.7 | 1.265 | 68.8 | 83.4 | 83.5 | 85.4 | 8 | 0 | 0 |
| b48 | namir8 | 1000 | 653.9 | 13.623 | 719.0 | 991.3 | 1016.5 | 1048.6 | 105 | 12427 | 90 |
| b48 | lops8 = lops8a + lops8b (soma das médias, calc.) | 1000 | 34.4 | 0.717 | — | — | — | — | — | — | — |

**Blocos longos (> 40 ms) no `rig sim` do decomp:** nam8 b24: 45445.1 µs (p99,9 522.6 µs; 1 bloco em 20000); namir8 b24: 45989.6 µs (p99,9 889.8 µs; 1 bloco em 20000). Ficam nas tabelas como medidos; ver H-46.

#### 2.1 Razão 8×/1× (média, calculada; 8 se o custo fosse linear nas 8 instâncias) e p99,9

| componente | bloco | média 1× (µs) | média 8× (µs) | razão 8×/1× | p99,9 8× (µs) | p99,9 1× (µs) |
|---|---|---|---|---|---|---|
| lops | b6 | 0.6 | 4.8 | 8.00 | — | 0.7 |
| lops | b12 | 1.2 | 9.0 | 7.50 | — | 1.3 |
| lops | b24 | 2.3 | 17.5 | 7.61 | — | 2.4 |
| lops | b48 | 4.4 | 34.4 | 7.82 | — | 4.6 |
| tuner | b6 | 5.1 | 40.7 | 7.98 | 106.3 | 13.4 |
| tuner | b12 | 10.4 | 82.3 | 7.91 | 148.0 | 18.6 |
| tuner | b24 | 20.8 | 165.9 | 7.98 | 231.6 | 29.0 |
| tuner | b48 | 41.6 | 331.0 | 7.96 | 398.5 | 50.0 |
| nam | b6 | 8.4 | 91.5 | 10.89 | 406.2 | 28.1 |
| nam | b12 | 12.7 | 135.1 | 10.64 | 429.8 | 31.2 |
| nam | b24 | 25.0 | 251.9 | 10.08 | 522.6 | 41.5 |
| nam | b48 | 50.5 | 469.3 | 9.29 | 620.1 | 62.6 |
| ir | b6 | 1.3 | 10.3 | 7.92 | 149.2 | 18.5 |
| ir | b12 | 2.5 | 20.4 | 8.16 | 150.3 | 18.7 |
| ir | b24 | 5.0 | 40.4 | 8.08 | 165.3 | 20.4 |
| ir | b48 | 9.8 | 79.6 | 8.12 | 181.4 | 22.3 |
| ir defasada | b6 | 1.3 | 10.3 | 7.92 | 32.6 | 18.5 |
| ir defasada | b12 | 2.5 | 20.4 | 8.16 | 34.4 | 18.7 |
| ir defasada | b24 | 5.0 | 40.5 | 8.10 | 66.7 | 20.4 |
| ir defasada | b48 | 9.8 | 79.7 | 8.13 | 102.7 | 22.3 |
| nam+ir | b6 | 9.7 | 118.3 | 12.20 | 551.9 | 28.2 |
| nam+ir | b12 | 15.2 | 188.5 | 12.40 | 776.8 | 49.9 |
| nam+ir | b24 | 29.7 | 349.1 | 11.75 | 889.8 | 61.6 |
| nam+ir | b48 | 60.7 | 653.9 | 10.77 | 1016.5 | 83.5 |

octave: só 1× (o validador recusa 8× no mesmo board); `octave1` tem p99,9 de 644 / 644 / 644 / 646 µs em b6/b12/b24/b48 (pico isolado de ~644 µs, 25 blocos no b6).

#### 2.2 H1, H2, H3 (hipóteses do usuário; pré-registro em `BLOCOS_OITO.md`)

| board | média por amostra b6 (µs) | b12 (µs) | b24 (µs) | b48 (µs) | b48 contra b6 (%) |
|---|---|---|---|---|---|
| nam1 | 1.400 | 1.058 | 1.042 | 1.052 | -25 |
| nam8 | 15.250 | 11.258 | 10.496 | 9.777 | -36 |
| ir1 | 0.217 | 0.208 | 0.208 | 0.204 | -6 |
| ir8 | 1.717 | 1.700 | 1.683 | 1.658 | -3 |
| namir1 | 1.617 | 1.267 | 1.238 | 1.265 | -22 |
| namir8 | 19.717 | 15.708 | 14.546 | 13.623 | -31 |

- **H1 (NAM ganha eficiência com bloco maior): não refutada.** Critério de refutação: custo por amostra igual (±5 %) entre b6 e b48. Medido: nam1 -25 % e nam8 -36 % de b6 para b48. Sustenta: o nam1 cai de 1.40 (b6) para 1.06 (b12) e fica em 1.04 / 1.05 µs por amostra em b24/b48: a queda está quase toda entre b6 e b12; o nam8 continua caindo até b48. A IR (ir1, ir8) varia no máximo 6 % entre b6 e b48. Hipótese de causa (custo fixo por chamada e vetorização) não testada aqui. Teste: nam1 em b96 e b192 no `rig sim`.
- **H2 (violações das 8 IRs vêm da coincidência dos picos de convolução): não refutada.** Critério de refutação: `ir8def` com pior bloco e p99,9 iguais aos do `ir8` (±10 %).
| bloco | ir8 média (µs) | ir8def média (µs) | ir8 p99,9 (µs) | ir8def p99,9 (µs) | variação do p99,9 (%) | ir8 pior (µs) | ir8def pior (µs) | variação do pior (%) | ir8 blocos > 100 % | ir8def blocos > 100 % |
|---|---|---|---|---|---|---|---|---|---|---|
| b6 | 10.3 | 10.3 | 149.2 | 32.6 | -78 | 155.1 | 43.4 | -72 | 469 | 0 |
| b12 | 20.4 | 20.4 | 150.3 | 34.4 | -77 | 153.9 | 36.1 | -77 | 0 | 0 |
| b24 | 40.4 | 40.5 | 165.3 | 66.7 | -60 | 165.8 | 67.2 | -59 | 0 | 0 |
| b48 | 79.6 | 79.7 | 181.4 | 102.7 | -43 | 182.4 | 103.6 | -43 | 0 | 0 |

  Sustenta: a média não muda (a mesma conta, só mais bem distribuída no tempo) e o p99,9 e o pior caem em todos os blocos; em b6 os 469 blocos acima de 100 % do `ir8` somem. Refuta: variação do p99,9 e do pior dentro de ±10 %. Observação: no b48 a queda é menor, e as 8 IRs já cabem no orçamento sem defasar.
- **H3 (NAM e IR vão bem isolados e juntos disputam cache/memória): não refutada.** Critério de refutação: `namir8` com média ≤ (`nam8` + `ir8`) × 1,05 e pior bloco perto da soma.
| bloco | nam8 média (µs) | ir8 média (µs) | soma (µs, calc.) | namir8 média (µs) | namir8 ÷ soma | nam8 + ir8 p99,9 (µs, calc.) | namir8 p99,9 (µs) | nam8 + ir8 pior (µs, calc.) | namir8 pior (µs) |
|---|---|---|---|---|---|---|---|---|---|
| b6 | 91.5 | 10.3 | 101.8 | 118.3 | 1.16 | 555.4 | 551.9 | 685.8 | 673.9 |
| b12 | 135.1 | 20.4 | 155.5 | 188.5 | 1.21 | 580.1 | 776.8 | 726.9 | 823.4 |
| b24 | 251.9 | 40.4 | 292.3 | 349.1 | 1.19 | 687.9 | 889.8 | 45610.9 | 45989.6 |
| b48 | 469.3 | 79.6 | 548.9 | 653.9 | 1.19 | 801.5 | 1016.5 | 870.1 | 1048.6 |

  Sustenta: a média do namir8 fica 1.16–1.21× a soma nos 4 blocos (acima de 1,05 em todos); o pior bloco fica perto da soma em b6 (674 × 686 µs) e acima dela em b12 e b48; o p99,9 do namir8 passa da soma em b12, b24 e b48. Refuta: razão ≤ 1,05 com pior perto da soma (não ocorre). Parte do sobrecusto já está no `nam8` isolado (razão 8×/1× de 10.89 em b6, tabela 2.1), e a IR sozinha é linear (7.92×). Teste: `nam2` e `nam4` no mesmo bloco (onde o custo por instância começa a subir).

### (3) fronteira: quantas cadeias cabem (NAM A2 Full + IR de caixa), com round trip

#### 3.1 `rig sim`, bloco 6 (125 µs), N 20000: 1, 2, 4, 6 e 8 cadeias na mesma chamada

| cadeias | média (µs) | média por cadeia (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% de 125 µs) | blocos > 50 % | blocos > 100 % |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 9.6 | 9.6 | 7.6 | 28.1 | 28.1 | 30.1 | 24 | 0 | 0 |
| 2 | 19.8 | 9.9 | 15.6 | 57.0 | 57.2 | 61.9 | 50 | 0 | 0 |
| 4 | 43.2 | 10.8 | 34.5 | 117.5 | 117.9 | 121.3 | 97 | 1469 | 0 |
| 6 | 67.4 | 11.2 | 53.4 | 185.4 | 189.4 | 217.5 | 174 | 5315 | 1469 |
| 8 | 116.4 | 14.6 | 85.4 | 512.9 | 570.2 | 642.0 | 514 | 20000 | 2784 |

#### 3.2 Integridade dos degraus (passos íntegros / passos de dados; 4 rodadas, S1 = bloco fixo, S2 = bloco variável)

| item | S1 carga 0 | S1 carga 62,5 | S2 carga 0 | S2 carga 62,5 |
|---|---|---|---|---|
| D0b6 | 4/4 | 4/4 | 4/4 | 4/4 |
| D0b12 | 4/4 | 4/4 | 4/4 | 4/4 |
| D0b24 | 4/4 | 4/4 | 4/4 | 4/4 |
| D4b6 | 4/4 | 4/4 | 4/4 | 4/4 |
| D4b12 | 4/4 | 4/4 | 4/4 | 4/4 |
| D4b24 | 4/4 | 4/4 | 3/4 | 3/4 |
| D6b6 | 4/4 | 0/4 | 4/4 | 0/4 |
| D6b12 | 4/4 | 4/4 | 4/4 | 4/4 |
| D6b24 | 3/4 | 4/4 | 4/4 | 4/4 |
| D8b6 | 4/4 | 0/4 | 4/4 | 0/4 |
| D8b12 | 4/4 | 0/4 | 4/4 | 0/4 |
| D8b24 | 4/4 | 4/4 | 4/4 | 4/4 |

1ª linha do `resumo.txt`: «degraus da cadeia: 192 passos de dados de 192 previstos; 27 nao integros; 4030 s; semente 11400714819323047756; chamadas travadas (vivo_travou) 0; assentar sem retorno no loopback 0». Chamadas `vivo_travou`: 0; chamadas sem retorno no loopback: 0. Passos com 0 cliques: 0 (em nenhum).

#### 3.3 Round trip pela cadeia (S1): p50 e p99 por chamada, mediana [mín–máx] (N chamadas íntegras), µs

| item | p50 carga 0 | p99 carga 0 | p50 carga 62,5 | p99 carga 62,5 |
|---|---|---|---|---|
| D0b6 | 1750 [1749–1750] (4) | 1875 [1750–1883] (4) | 1750 [1749–1750] (4) | 1875 [1751–1875] (4) |
| D0b12 | 1875 [1875–1999] (4) | 2000 [2000–2000] (4) | 1875 [1875–1999] (4) | 2000 [2000–2001] (4) |
| D0b24 | 2125 [2124–2249] (4) | 2250 [2125–2251] (4) | 2125 [2125–2249] (4) | 2250 [2126–2251] (4) |
| D4b6 | 1874 [1750–1875] (4) | 1938 [1875–2000] (4) | 1875 [1874–1999] (4) | 2000 [1876–2000] (4) |
| D4b12 | 1875 [1874–1875] (4) | 2062 [2000–2126] (4) | 2000 [1999–2000] (4) | 2188 [2125–2250] (4) |
| D4b24 | 2124 [2000–2125] (4) | 2375 [2251–2500] (4) | 2125 [2000–2125] (4) | 2438 [2375–2500] (4) |
| D6b6 | 1999 [1999–2000] (4) | 2001 [2000–2125] (4) | — (0) | — (0) |
| D6b12 | 2000 [1875–2125] (4) | 2188 [2126–2374] (4) | 2124 [2000–2250] (4) | 2250 [2250–2500] (4) |
| D6b24 | 2249 [2125–2375] (3) | 2501 [2500–2626] (3) | 2374 [2250–2374] (4) | 2625 [2624–2625] (4) |
| D8b6 | 2622 [2493–2750] (4) | 2640 [2627–3002] (4) | — (0) | — (0) |
| D8b12 | 2562 [2501–2624] (4) | 2752 [2636–2768] (4) | — (0) | — (0) |
| D8b24 | 2877 [2745–2891] (4) | 3130 [3022–3147] (4) | 2938 [2862–2996] (4) | 3134 [3130–3259] (4) |

Passos S1 não íntegros que têm p50 (fora da tabela): D6b6 10250 [10250–10375] (4) µs; D6b24 2374 [2374–2374] (1) µs; D8b6 14750 [14507–15251] (4) µs; D8b12 18569 [18496–18866] (4) µs.

#### 3.4 Degrau − D0 (mesma rodada e bloco, S1), µs: mediana [mín–máx] (N pares)

| item | p50 carga 0 | p99 carga 0 | p50 carga 62,5 | p99 carga 62,5 |
|---|---|---|---|---|
| D4b6 | 124 [0–125] (4) | 59 [0–250] (4) | 125 [125–249] (4) | 125 [125–125] (4) |
| D4b12 | 0 [-125–0] (4) | 62 [0–126] (4) | 125 [0–125] (4) | 188 [124–250] (4) |
| D4b24 | -62 [-125–1] (4) | 186 [1–250] (4) | -62 [-125–0] (4) | 187 [124–374] (4) |
| D6b6 | 249 [249–251] (4) | 126 [118–375] (4) | — (0) | — (0) |
| D6b12 | 63 [0–250] (4) | 188 [126–374] (4) | 188 [125–375] (4) | 250 [249–500] (4) |
| D6b24 | 124 [-124–251] (3) | 250 [249–501] (3) | 187 [125–249] (4) | 374 [373–499] (4) |
| D8b6 | 872 [743–1001] (4) | 760 [752–1252] (4) | — (0) | — (0) |
| D8b12 | 626 [624–749] (4) | 752 [636–768] (4) | — (0) | — (0) |
| D8b24 | 692 [617–766] (4) | 896 [862–897] (4) | 754 [733–871] (4) | 944 [881–1008] (4) |

#### 3.5 S2 − S1 na mesma chamada, µs (regra: IC 95 % por bootstrap de chamadas, 2000 reamostragens, semente 1, exclui 0 e |efeito| ≥ 125 µs; N ≤ 4 pares: IC grosseiro)

| item | carga (µs/mf) | N pares | Δp50 mediana [mín–máx] (N) | veredito p50 | Δp99 mediana [mín–máx] (N) | veredito p99 |
|---|---|---|---|---|---|---|
| D0b6 | 0 | 4 | -1 [-125–-1] (4) | separa < 1 patamar | -124 [-132–-124] (4) | separa < 1 patamar |
| D0b6 | 62.5 | 4 | -63 [-125–-1] (4) | separa < 1 patamar | -125 [-126–-125] (4) | separa (≥ 1 patamar) |
| D0b12 | 0 | 4 | -126 [-249–-126] (4) | separa (≥ 1 patamar) | -250 [-250–-249] (4) | separa (≥ 1 patamar) |
| D0b12 | 62.5 | 4 | -250 [-250–-249] (4) | separa (≥ 1 patamar) | -250 [-251–-248] (4) | separa (≥ 1 patamar) |
| D0b24 | 0 | 4 | -499 [-500–-376] (4) | separa (≥ 1 patamar) | -500 [-501–-375] (4) | separa (≥ 1 patamar) |
| D0b24 | 62.5 | 4 | -438 [-500–-376] (4) | separa (≥ 1 patamar) | -500 [-501–-376] (4) | separa (≥ 1 patamar) |
| D4b6 | 0 | 4 | -124 [-125–-124] (4) | separa < 1 patamar | -125 [-126–-125] (4) | separa (≥ 1 patamar) |
| D4b6 | 62.5 | 4 | -62 [-125–1] (4) | não separa | -62 [-125–0] (4) | não separa |
| D4b12 | 0 | 4 | -125 [-125–-124] (4) | separa (≥ 1 patamar) | -250 [-251–-249] (4) | separa (≥ 1 patamar) |
| D4b12 | 62.5 | 4 | -250 [-250–-249] (4) | separa (≥ 1 patamar) | -375 [-375–-250] (4) | separa (≥ 1 patamar) |
| D4b24 | 0 | 3 | -375 [-375–-374] (3) | separa (≥ 1 patamar) | -625 [-750–-501] (3) | separa (≥ 1 patamar) |
| D4b24 | 62.5 | 3 | -375 [-376–-375] (3) | separa (≥ 1 patamar) | -625 [-626–-622] (3) | separa (≥ 1 patamar) |
| D6b6 | 0 | 4 | -124 [-126–-124] (4) | separa < 1 patamar | -124 [-124–-1] (4) | separa < 1 patamar |
| D6b6 | 62.5 | 0 | — (0) | sem dados | — (0) | sem dados |
| D6b12 | 0 | 4 | -0 [-125–0] (4) | não separa | -188 [-250–-124] (4) | separa (≥ 1 patamar) |
| D6b12 | 62.5 | 4 | -125 [-126–-124] (4) | separa (≥ 1 patamar) | -189 [-366–-125] (4) | separa (≥ 1 patamar) |
| D6b24 | 0 | 3 | -374 [-375–-250] (3) | separa (≥ 1 patamar) | -501 [-625–-499] (3) | separa (≥ 1 patamar) |
| D6b24 | 62.5 | 4 | -437 [-499–-374] (4) | separa (≥ 1 patamar) | -686 [-749–-500] (4) | separa (≥ 1 patamar) |
| D8b6 | 0 | 4 | -122 [-375–6] (4) | não separa | -126 [-501–-118] (4) | separa (≥ 1 patamar) |
| D8b6 | 62.5 | 0 | — (0) | sem dados | — (0) | sem dados |
| D8b12 | 0 | 4 | -126 [-127–-124] (4) | separa (≥ 1 patamar) | -192 [-364–-127] (4) | separa (≥ 1 patamar) |
| D8b12 | 62.5 | 0 | — (0) | sem dados | — (0) | sem dados |
| D8b24 | 0 | 4 | -121 [-265–-30] (4) | separa < 1 patamar | -304 [-375–-213] (4) | separa (≥ 1 patamar) |
| D8b24 | 62.5 | 4 | -360 [-368–-150] (4) | separa (≥ 1 patamar) | -364 [-478–-254] (4) | separa (≥ 1 patamar) |

#### 3.6 Custo da cadeia por bloco no laço real (S1, carga 0; histograma agora até 2048 µs) e `rig sim` do mesmo item, µs

| item | P99,9 no laço: mediana [mín–máx] (N passos) | máximo no laço, pior passo | `rig sim` p99,9 (execução 1) | `rig sim` pior (execução 1) |
|---|---|---|---|---|
| D0b6 | 0.2 [0.2–0.2] (4) | 0.1 | — | — |
| D0b12 | 0.2 [0.2–0.2] (4) | 0.4 | — | — |
| D0b24 | 0.2 [0.2–0.2] (4) | 0.1 | — | — |
| D4b6 | 117.3 [117.2–192.5] (4) | 193.2 | 117.9 | 121.3 |
| D4b12 | 207.5 [207.0–208.0] (4) | 226.0 | — | — |
| D4b24 | 253.9 [253.5–254.8] (4) | 273.5 | — | — |
| D6b6 | 257.8 [194.2–317.0] (4) | 348.9 | 189.4 | 217.5 |
| D6b12 | 335.2 [334.0–336.2] (4) | 367.0 | — | — |
| D6b24 | 408.1 [406.5–409.2] (4) | 45574.4 | — | — |
| D8b6 | 686.5 [576.8–802.2] (4) | 858.7 | 570.2 | 642.0 |
| D8b12 | 842.3 [825.0–867.2] (4) | 926.4 | — | — |
| D8b24 | 954.6 [915.2–995.2] (4) | 1051.8 | 964.4 | 1166.4 |

P99,9 do laço igual a 512,0 µs: 0 de 48 passos de D8 (no #0213 eram 60 de 60). Com o histograma ampliado o P99,9 deixa de ser constante: H7 do #0213 (teto do estimador) fica **sustentada** por este contraste (a causa do teto como hipótese; mudança medida).

#### 3.7 Microquadro ESTAVEL / passos de dados (do `resultado.txt` de cada chamada, linha `INFO varre`)

| item | S1 carga 0 | S1 carga 62,5 | S2 carga 0 | S2 carga 62,5 |
|---|---|---|---|---|
| D0b6 | 4/4 | 4/4 | 4/4 | 4/4 |
| D0b12 | 4/4 | 4/4 | 4/4 | 4/4 |
| D0b24 | 4/4 | 4/4 | 4/4 | 4/4 |
| D4b6 | 1/4 | 0/4 | 0/4 | 0/4 |
| D4b12 | 4/4 | 0/4 | 4/4 | 4/4 |
| D4b24 | 4/4 | 4/4 | 3/4 | 3/4 |
| D6b6 | 0/4 | 0/4 | 0/4 | 0/4 |
| D6b12 | 0/4 | 0/4 | 0/4 | 0/4 |
| D6b24 | 3/4 | 3/4 | 4/4 | 4/4 |
| D8b6 | 0/4 | 0/4 | 0/4 | 0/4 |
| D8b12 | 0/4 | 0/4 | 0/4 | 0/4 |
| D8b24 | 0/4 | 0/4 | 0/4 | 0/4 |

#### 3.8 Aquecimento (`aquec_p50_us`) × p50 dos dados (S1, carga 0)

| item | aquec p50: mediana [mín–máx] (N) | p50 dos dados: mediana [mín–máx] (N) | aquec − dados: mediana [mín–máx] (N) |
|---|---|---|---|
| D0b6 | 2624 [2500–7625] (4) | 1750 [1749–1750] (4) | 874 [750–5876] (4) |
| D0b12 | 2624 [2500–8374] (4) | 1875 [1875–1999] (4) | 688 [625–6499] (4) |
| D0b24 | 2624 [2500–4125] (4) | 2125 [2124–2249] (4) | 437 [375–2001] (4) |
| D4b6 | 2500 [2499–2500] (4) | 1874 [1750–1875] (4) | 626 [625–750] (4) |
| D4b12 | 2437 [2374–2624] (4) | 1875 [1874–1875] (4) | 562 [500–749] (4) |
| D4b24 | 2374 [2125–2499] (4) | 2124 [2000–2125] (4) | 250 [125–374] (4) |
| D6b6 | 2500 [2499–2624] (4) | 1999 [1999–2000] (4) | 500 [500–625] (4) |
| D6b12 | 2375 [2374–2626] (4) | 2000 [1875–2125] (4) | 437 [375–501] (4) |
| D6b24 | 2374 [2250–2376] (3) | 2249 [2125–2375] (3) | 1 [-1–251] (3) |
| D8b6 | 2380 [2378–3482] (4) | 2622 [2493–2750] (4) | -177 [-246–732] (4) |
| D8b12 | 2500 [2499–2628] (4) | 2562 [2501–2624] (4) | -2 [-123–4] (4) |
| D8b24 | 2872 [2634–2881] (4) | 2877 [2745–2891] (4) | -16 [-111–11] (4) |

#### 3.9 H-f1 e H-f2

- **H-f1 (o maior número de cadeias íntegras em b6 com carga 0 fica entre 4 e 6): não refutada pelos critérios do pré-registro; vale só com carga 62,5 µs/mf.** Refutaria: D6b6 íntegro com 62,5 µs/mf (medido 0/4: não) ou D4b6 não íntegro com carga 0 (medido 4/4 íntegros: não). Com carga 62,5: D4b6 4/4, D6b6 0/4: o máximo íntegro está entre 4 e 6, como previsto. **Com carga 0** D6b6 e D8b6 também são íntegros (4/4 e 4/4), então o enunciado "entre 4 e 6 com carga 0" não se sustenta pela integridade; pelo `rig sim` (3.1) 4 cadeias cabem no bloco (pior 97 % de 125 µs) e 6 não (pior 174 %, 1469 blocos > 100 %). Custo por cadeia na média: 9.6 / 9.9 / 10.8 / 11.2 / 14.6 µs para 1/2/4/6/8 cadeias (cresce com o número de cadeias). Pelo critério de microquadro (ESTAVEL, S1, carga 0, passos de 4): D4b6 1/4; D6b6 0/4; D8b6 0/4 — com carga 0, só o D0 é estável em b6 em todos os passos; íntegro e estável não coincidem.
- **H-f2 (o travamento do laço não depende da cadeia): não decidida.** Refutaria: travamentos só com D6/D8. Medido: `vivo_travou` 0 nas 48 chamadas (no #0213 foram 2: D0b6 e D8b12). Sem travamento não há o que comparar; a hipótese segue sem teste. Teste: acumular colheitas e contar `vivo_travou` por degrau.

Falhas do `relatorio.txt` por causa e item (rodada inteira): D4B6 varre_piso_achado × 2; D6B12 varre_piso_achado × 4; D6B6 varre_piso_achado × 4; D8B12 varre_piso_achado × 4; D8B24 varre_piso_achado × 4; D8B6 varre_piso_achado × 4.

### (4) H-46: blocos de ~46 ms

#### 4.1 D8 em bloco 24 no `rig sim`, 2 execuções repetidas (N 20000 blocos)

| execução | média (µs) | p50 (µs) | p99 (µs) | p99,9 (µs) | pior (µs) | pior (% de 500 µs) | blocos > 100 % |
|---|---|---|---|---|---|---|---|
| #0216 execução 1 | 354.0 | 261.1 | 927.8 | 964.4 | 1166.4 | 233 | 4358 |
| #0216 execução 2 | 346.4 | 264.9 | 861.7 | 895.1 | 951.7 | 190 | 4126 |
| #0213 (referência) | 351.0 | 262.6 | 863.4 | 904.8 | 46134.2 | 9227 | 4090 |
| #0216 decomp namir8 b24 | 349.1 | 263.0 | 858.7 | 889.8 | 45989.6 | 9198 | 4078 |

Nas duas execuções dedicadas nenhum bloco passa de 40 ms (pior 1166 e 952 µs). No decomp, porém, 2 de 52 células (todas em b24: nam8, namir8) têm um bloco de ~45 ms.

#### 4.2 Intervalos de 40–50 ms do kernel (`gap_audio`) × gravações do rig no /dados (`gravacoes_dados`)

| resultado (pasta) | instante do intervalo (ms desde o boot) | duração (ms) | janela dos 16 últimos intervalos (ms) | gravações no resultado (N) | janela das gravações (ms) | testável contra as gravações | início do intervalo − fim da gravação mais próxima (ms) |
|---|---|---|---|---|---|---|---|
| decomp/sim_b12 | 52575 | 43.2 | 52513–52693 | 0 | — | não (0 gravações) | — |
| decomp/sim_b24 | 75817 | 43.0 | 75644–75865 | 0 | — | não (0 gravações) | — |
| decomp/sim_b24 | 75865 | 48.4 | 75644–75865 | 0 | — | não (0 gravações) | — |
| fronteira/real/d4b12r02 | 1739543 | 47.0 | 1731668–1739543 | 12 | 1731694–1818393 | sim | 7688 |
| fronteira/real/d4b24r03 | 2565947 | 42.3 | 2565883–2571855 | 12 | 2566242–2651070 | não (o intervalo é anterior à primeira gravação listada) | — |
| fronteira/real/d4b24r03 | 2571855 | 47.0 | 2565883–2571855 | 12 | 2566242–2651070 | sim | 5452 |
| fronteira/real/d4b24r04 | 3585814 | 47.8 | 3584037–3586122 | 12 | 3585997–3672986 | não (o intervalo é anterior à primeira gravação listada) | — |
| fronteira/real/d4b6r04 | 3260756 | 48.3 | 3260558–3260756 | 12 | 3260593–3334760 | sim | 0 |
| fronteira/real/d6b24r03 | 3060643 | 45.7 | 3058873–3078746 | 12 | 3060821–3168431 | não (o intervalo é anterior à primeira gravação listada) | — |
| fronteira/real/d6b24r03 | 3078746 | 47.0 | 3058873–3078746 | 12 | 3060821–3168431 | sim | 17764 |
| fronteira/real/d6b6r04 | 3675735 | 48.3 | 3674115–3675915 | 12 | 3675912–3750381 | não (o intervalo é anterior à primeira gravação listada) | — |
| fronteira/real/d8b6r01 | 485903 | 47.1 | 478124–485903 | 12 | 480280–566000 | sim | 5461 |

12 intervalos de 40–50 ms em 59 resultados (3 em `rig sim`, onde o rig gravou 0 vezes, e 9 no laço vivo); testáveis contra as gravações: 5. O anel de `gap_audio` guarda só os últimos 16 intervalos acima de 5 ms (no `rig sim` o relógio do kernel gera um de ~10 ms a cada 10 ms) e `gravacoes_dados` lista as últimas gravações, então só dá para cruzar quando o intervalo cai depois da primeira gravação listada. Início do intervalo = instante − duração; fim da gravação = `ms` + `duração_ms` (supondo `ms` como o início da gravação, hipótese de leitura do formato). As gravações do rig no vivo duram de 73 a 150 ms (N 12 por resultado).

#### 4.3 Hipóteses

| # | afirmação | sustenta | refutaria | teste |
|---|---|---|---|---|
| H-46 | há um travamento recorrente de 46–47 ms | blocos > 40 ms no `rig sim` do #0216 por bloco (células com bloco > 40 ms de células): b6: 0 de 18; b12: 0 de 13; b24: 2 de 15; b48: 0 de 13; No #0213: 1 de 8 células com bloco > 40 ms (D8b24). 1 passo vivo com máximo > 40 ms (D6b24 45574 µs); 12 intervalos de 40–50 ms do kernel em 59 resultados | só aparecer com cadeias pesadas (todos os casos têm NAM ou ≥ 4 cadeias: nenhum no D0); as 2 execuções dedicadas de D8 b24 sem bloco > 40 ms (ocorreu: 1166 e 952 µs) | contar blocos > 40 ms por colheita, bloco e board; ver H-b24 |
| H-b24 | o bloco de ~45 ms só aparece com bloco de 24 quadros | todos os blocos > 40 ms do `rig sim` (#0213 e #0216) e o passo vivo D6b24 são b24 | bloco > 40 ms em b6, b12 ou b48 (medido: 0 de 44 células) | repetir o decomp só em b24 (3 vezes) e em b20 e b32 |
| H-f3 (gravação) | o travamento acompanha gravação no /dados | dos 5 intervalos testáveis, 1 começa junto ao fim de uma gravação (±2 ms) | travamento com 0 gravações: 3 intervalos de 40–50 ms no `rig sim`, onde o rig gravou 0 vezes; 4 intervalos vivos a mais de 5 s de qualquer gravação | **não decidida**: a gravação não é necessária (há travamento com 0 gravações) e só 1 caso vivo coincide (pode ser acaso); o anel de 16 intervalos e a lista de gravações limitam o teste. Teste: anel maior no `gap_audio` e gravações com instante de fim (Core, proposta escrita) |
| H-f4 | o travamento é do sistema (kernel/hardware), não do plugin | aparece em boards diferentes (nam8, namir8) e como intervalo do `gap_audio` do kernel, que mede a thread de áudio, não o plugin | ocorrer só em um plugin específico | repetir o decomp b24 com o board nam8 sozinho 3 vezes |
| H-nam | o NAM 8× custa mais que 8× o 1× (razão 10.89 em b6, 9.29 em b48) | razão > 8 nos 4 blocos (IR e LOPS ficam em ~8) | razão ≤ 8 em algum bloco | `nam2` e `nam4` no mesmo bloco |

Dados: `docs/resultados_quantum.json`, chave `fronteira_0216` (aditiva).

## #0217 — Escala (escala-1): reprodução, defasagem, NAM 1–8 por bloco e multitaxa A/B/C/D — `20261207-101419`

Fonte: escala; 9 resultado.txt; execuções por célula (máximo): 2. `rig sim` = custo do plugin por bloco, 1 núcleo, em série (medido); percentis por posto mais próximo (`docs/PERCENTIS.md`); violação = bloco acima de 100 % do prazo do item. Medido ≠ calculado (ajuste, razões, sobrecusto) ≠ referência (#0216). Causa é hipótese. `N/D` = sem dado.

### Resumo (medido e calculado; causa é hipótese)

- **Reprodução (b6, 48 kHz, 2 execuções):** 4 de 4 boards reproduzem o #0216 (média ±10 %, p99,9 ±25 %, violações na mesma ordem).
- **Defasagem (namir8def × namir8, calculado):** b6: menos violações e pior menor; b12: menos violações e pior menor; b24: menos violações e pior menor; b48: misto. O sobrecusto de média por execução está na seção 2.
- **NAM por bloco:** custo por amostra b48 ÷ b6 de nam1 0.77, nam2 0.75, nam3 0.76, nam4 0.74, nam6 0.71, nam8 0.63; queda de 23 a 37 % (seção 3).
- **Blocos ≥ 40 ms:** 26 de 80 células (b6 1, b12 6, b24 7, b48 12), nos blocos b6, b12, b24, b48; log das células com evento: 0 gravacoes do rig no /dados durante a medida (seção 7); 26 células com evento em 221.7 s de execução somada (calc.).
- **Hipóteses do #0216 (critérios escritos no report #0216):** H-b24 (evento só em b24): refutada (19 células com evento fora de b24); H-f3 (o evento acompanha gravação no /dados): a gravação não é necessária (eventos com 0 gravações do rig; não prova que gravação nunca cause).

### 1. Reprodução contra o #0216 (bloco 6, 48 kHz)

| board (b6, 48 kHz) | ref. média µs (#0216) | média µs, execuções lado a lado | Δ % vs ref. | diferença entre execuções µs | p99,9 µs: ref. → execuções | violações/20000: ref. → execuções | média ±10% (todas) | p99,9 ±25% (todas) | leitura |
|---|---|---|---|---|---|---|---|---|---|
| nam8 | 91.5 | 89.7 / 97.2 | -2.0 % / +6.2 % | 7.50 | 406.2 → 406.0 / 403.7 | 1028 → 1007 / 1008 | sim | sim | 2 exec.; violações mesma ordem: sim |
| ir8 | 10.3 | 10.2 / 10.2 | -1.0 % / -1.0 % | 0.00 | 149.2 → 149.1 / 149.0 | 469 → 469 / 469 | sim | sim | 2 exec.; violações mesma ordem: sim |
| ir8def | 10.3 | 10.3 / 10.3 | +0.0 % / +0.0 % | 0.00 | 32.6 → 32.5 / 32.6 | 0 → 0 / 0 | sim | sim | 2 exec.; violações mesma ordem: sim |
| namir8 | 118.3 | 117.6 / 117.7 | -0.6 % / -0.5 % | 0.10 | 551.9 → 534.9 / 537.9 | 3204 → 3097 / 3104 | sim | sim | 2 exec.; violações mesma ordem: sim |

Referência: #0216 `rig sim` b6, N 20000. Sustenta a reprodutibilidade (BLOCOS_OITO): média de cada board a ±10 % nas duas execuções e violações na mesma ordem de grandeza (ir8def com 0). Com 1 execução só não há comparação entre execuções (N/D).

### 2. NAMIR8 × NAMIR8DEF (calculado sobre o medido; nada atribuído sem dado)

| bloco | board | pior µs | p99 µs | p99,9 µs | média µs | violações (>100 % do orçamento)/N | sobrecusto da defasagem (média, calculado) | nota |
|---|---|---|---|---|---|---|---|---|
| b6 | namir8 r1 | 561 | 493.3 | 534.9 | 117.6 | 3097/20000 | N/D | N/D |
| b6 | namir8 r2 | 672 | 492.1 | 537.9 | 117.7 | 3104/20000 | N/D | N/D |
| b6 | namir8def r1 | 546 | 500.4 | 524.9 | 114.0 | 2427/20000 | -3.60 µs (-3.1 %) | pareado com a execução de mesmo número |
| b6 | namir8def r2 | 589 | 501.5 | 523.5 | 114.0 | 2440/20000 | -3.70 µs (-3.1 %) | pareado com a execução de mesmo número |
| b12 | namir8 r1 | 919 | 566.7 | 776.8 | 188.6 | 2887/20000 | N/D | N/D |
| b12 | namir8 r2 | 45825 | 567.1 | 782.6 | 198.0 | 2900/20000 | N/D | N/D |
| b12 | namir8def r1 | 776 | 566.4 | 592.4 | 187.7 | 2008/20000 | -0.90 µs (-0.5 %) | pareado com a execução de mesmo número |
| b12 | namir8def r2 | 683 | 566.3 | 594.0 | 187.8 | 2002/20000 | -10.20 µs (-5.2 %) | pareado com a execução de mesmo número |
| b24 | namir8 r1 | 46083 | 841.5 | 877.5 | 354.1 | 4039/20000 | N/D | N/D |
| b24 | namir8 r2 | 46019 | 848.1 | 881.0 | 353.8 | 4057/20000 | N/D | N/D |
| b24 | namir8def r1 | 45930 | 669.0 | 703.6 | 346.3 | 4002/20000 | -7.80 µs (-2.2 %) | pareado com a execução de mesmo número |
| b24 | namir8def r2 | 46016 | 674.9 | 713.3 | 350.3 | 4002/20000 | -3.50 µs (-1.0 %) | pareado com a execução de mesmo número |
| b48 | namir8 r1 | 46020 | 935.1 | 960.9 | 625.0 | 8/20000 | N/D | N/D |
| b48 | namir8 r2 | 46102 | 939.9 | 994.4 | 639.5 | 18/20000 | N/D | N/D |
| b48 | namir8def r1 | 68221 | 846.4 | 934.7 | 658.9 | 11/20000 | +33.90 µs (+5.4 %) | pareado com a execução de mesmo número |
| b48 | namir8def r2 | 46114 | 857.0 | 916.3 | 659.6 | 6/20000 | +20.10 µs (+3.1 %) | pareado com a execução de mesmo número |

Sobrecusto da defasagem = média(namir8def) − média(namir8) da mesma execução. Critério HN2/HN3 da sessão: menos violações e pior bloco menor nas 2 execuções e média até +2 %.

### 3. NAM isolado 1/2/3/4/6/8 por bloco

#### 3.1 Custo por amostra e custo fixo por chamada (ajuste linear custo × bloco, pontos = blocos × execuções)

| board | custo por amostra (média de execuções, µs/amostra) | custo fixo por chamada (ajuste, µs) | custo por amostra (inclinação, µs/amostra) | R² | N (pontos bloco × execução) | custo/amostra b48 ÷ b6 |
|---|---|---|---|---|---|---|
| nam1 | b6: 1.383 / b12: 1.058 / b24: 1.025 / b48: 1.065 | 0.92 | 1.033 | 0.9970 | 8 | 0.77×  (23 % de queda) |
| nam2 | b6: 2.908 / b12: 2.192 / b24: 2.104 / b48: 2.186 | 2.24 | 2.114 | 0.9955 | 8 | 0.75×  (25 % de queda) |
| nam3 | b6: 4.533 / b12: 3.504 / b24: 3.327 / b48: 3.441 | 3.76 | 3.324 | 0.9939 | 8 | 0.76×  (24 % de queda) |
| nam4 | b6: 6.150 / b12: 4.633 / b24: 4.667 / b48: 4.547 | 6.98 | 4.387 | 0.9904 | 8 | 0.74×  (26 % de queda) |
| nam6 | b6: 9.600 / b12: 7.671 / b24: 6.577 / b48: 6.775 | 14.43 | 6.389 | 0.9960 | 8 | 0.71×  (29 % de queda) |
| nam8 | b6: 15.575 / b12: 12.300 / b24: 10.354 / b48: 9.870 | 37.31 | 9.045 | 0.9955 | 8 | 0.63×  (37 % de queda) |
| ir8 | b6: 1.700 / b12: 1.700 / b24: 1.677 / b48: 1.655 | 0.53 | 1.646 | 1.0000 | 8 | 0.97×  (3 % de queda) |

Ajuste: custo(B) = fixo + por_amostra × B (calculado; só 4 blocos, então o R² alto não prova linearidade). Ganho b6→b48 = custo por amostra no bloco 48 ÷ no bloco 6.

#### 3.2 Onde o custo por cadeia deixa de ser linear

| bloco | média por k (razão contra nam1; µs/cadeia) | primeiro k com razão > 1,1 × k (custo por cadeia deixa de ser linear) |
|---|---|---|
| b6 | nam1: 8.3 µs, 1.00× (8.3 µs/cadeia); nam2: 17.4 µs, 2.10× (8.7 µs/cadeia); nam3: 27.2 µs, 3.28× (9.1 µs/cadeia); nam4: 36.9 µs, 4.45× (9.2 µs/cadeia); nam6: 57.6 µs, 6.94× (9.6 µs/cadeia); nam8: 93.5 µs, 11.26× (11.7 µs/cadeia) | k = 4 |
| b12 | nam1: 12.7 µs, 1.00× (12.7 µs/cadeia); nam2: 26.3 µs, 2.07× (13.2 µs/cadeia); nam3: 42.0 µs, 3.31× (14.0 µs/cadeia); nam4: 55.6 µs, 4.38× (13.9 µs/cadeia); nam6: 92.0 µs, 7.25× (15.3 µs/cadeia); nam8: 147.6 µs, 11.62× (18.5 µs/cadeia) | k = 3 |
| b24 | nam1: 24.6 µs, 1.00× (24.6 µs/cadeia); nam2: 50.5 µs, 2.05× (25.2 µs/cadeia); nam3: 79.8 µs, 3.25× (26.6 µs/cadeia); nam4: 112.0 µs, 4.55× (28.0 µs/cadeia); nam6: 157.9 µs, 6.42× (26.3 µs/cadeia); nam8: 248.5 µs, 10.10× (31.1 µs/cadeia) | k = 4 |
| b48 | nam1: 51.1 µs, 1.00× (51.1 µs/cadeia); nam2: 105.0 µs, 2.05× (52.5 µs/cadeia); nam3: 165.2 µs, 3.23× (55.1 µs/cadeia); nam4: 218.2 µs, 4.27× (54.6 µs/cadeia); nam6: 325.2 µs, 6.36× (54.2 µs/cadeia); nam8: 473.8 µs, 9.27× (59.2 µs/cadeia) | k = 8 |

### 4. Multitaxa A/B/C/D (só custo)

sem linhas dos boards fai/fan/fa8/fbi/fci/fdr/fdi/fdn/fd8 nesta colheita (N/D).

### 5. HN1–HN9 (`docs/HN_CRITERIOS.md`)

| HN | hipótese | medido / calculado | status (≥ 2 execuções para decidir) |
|---|---|---|---|
| HN1 | NAM é o principal custo médio | b6: 76 %, b12: 73 %, b24: 71 %, b48: 73 % | inconclusivo (2 execuções; sem sustento nem refutação em todas) |
| HN2 | coincidência das convoluções causa os picos das IRs | razão p99,9 ir8/ir8def: b6: 4.6×, b12: 4.4×, b24: 2.5×, b48: 1.8× | inconclusivo (2 execuções; sem sustento nem refutação em todas) |
| HN3 | defasagem reduz picos sem mudar qualidade nem latência | namir8def vs namir8: b6: menos violações e pior menor, b12: menos violações e pior menor, b24: menos violações e pior menor, b48: misto | inconclusivo (2 execuções; sem sustento nem refutação em todas); só a parte de custo: a equivalência sonora vem do teste do PC (tolerância 1e-4 do pico), não da colheita; latência: ver `INFO latencia` na seção 4 |
| HN4 | distribuição entre núcleos sustenta 8 cadeias no bloco 6 | `INFO nucleo`: 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie); 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie); 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | inconclusivo (sem o mesmo cenário em 1/2/4 núcleos; exige a distribuição medida e 0 violações nas 2 execuções) |
| HN5 | sobrecusto NAM+IR vem de memória/cache/infraestrutura | N/D | inconclusivo (sem variação do comprimento da IR neste pacote) |
| HN6 | ~46 ms têm causa distinta do DSP | 26 de 80 células com pior ≥ 40000 µs (por bloco: b6 1, b12 6, b24 7, b48 12); boards com DSP leve (média ≤ 10 % do prazo) entre elas: ir8def; log nessas células: 0 gravacoes do rig no /dados durante a medida; duração dos picos 45.2–46.1 ms | inconclusivo pelo critério escrito (não há D0 nem board vazio neste pacote e não há contador de interrupções); os picos ocorrem com 0 gravações do rig e em boards de 2 a 16 instâncias, então (ii) não é necessária e (iii) a duração não escala com as cadeias (observação, não veredito) |
| HN7 | NAM ganha mais com bloco maior que a IR | custo/amostra nam8 b48 ÷ b6 = 0.63 (sessão: sustenta ≤ 0,80, refutaria > 0,95); ir8: 0.97 | sustenta (2 execuções) |
| HN8 | bufferizar só o NAM dá menor latência total | N/D | inconclusivo (sem cenário misto; round trip fora deste pacote) |
| HN9 | 8 cadeias completas + 2 salas de reverb sem acumular microframes | namir8def com 0 violações: nenhum bloco | inconclusivo (sem reverb e sem laço real neste pacote; 0 violações em 20000 = candidato, não validado) |

### 6. Colunas novas do Core (`INFO extra`, `INFO nucleo`, `INFO interrupcoes`, `INFO log`)

| board | bloco | taxa | execução | p95 µs | p99,99 µs | violações consecutivas (maior sequência; nº de sequências) | núcleo | interrupções | log (gravações no /dados durante a medida) |
|---|---|---|---|---|---|---|---|---|---|
| ir8 | 6 | 48 kHz | r1 | 35.9 | 149.9 | 1 blocos; 469 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8 | 6 | 48 kHz | r2 | 35.9 | 150.4 | 1 blocos; 469 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8 | 12 | 48 kHz | r1 | 37.3 | 151.1 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8 | 12 | 48 kHz | r2 | 37.2 | 150.6 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8 | 24 | 48 kHz | r1 | 162.2 | 164.1 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8 | 24 | 48 kHz | r2 | 162.8 | 164.9 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8 | 48 | 48 kHz | r1 | 178.3 | 179.1 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8 | 48 | 48 kHz | r2 | 178.6 | 179.4 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 6 | 48 kHz | r1 | 32.4 | 40.7 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 6 | 48 kHz | r2 | 32.4 | 40.7 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 12 | 48 kHz | r1 | 33.7 | 34.2 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 12 | 48 kHz | r2 | 33.6 | 34.2 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 24 | 48 kHz | r1 | 65.9 | 66.5 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 24 | 48 kHz | r2 | 66.1 | 66.7 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 48 | 48 kHz | r1 | 100.6 | 101.2 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| ir8def | 48 | 48 kHz | r2 | 100.7 | 45304.9 | 1 blocos; 6 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 6 | 48 kHz | r1 | 28.7 | 30.1 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 6 | 48 kHz | r2 | 28.7 | 30.4 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 12 | 48 kHz | r1 | 32.1 | 33.4 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 12 | 48 kHz | r2 | 32.1 | 33.4 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 24 | 48 kHz | r1 | 41.8 | 43.1 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 24 | 48 kHz | r2 | 41.8 | 43.2 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 48 | 48 kHz | r1 | 61.9 | 63.1 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam1 | 48 | 48 kHz | r2 | 61.9 | 63.2 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 6 | 48 kHz | r1 | 58.7 | 60.7 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 6 | 48 kHz | r2 | 58.6 | 60.6 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 12 | 48 kHz | r1 | 65.5 | 67.3 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 12 | 48 kHz | r2 | 65.5 | 68.0 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 24 | 48 kHz | r1 | 85.2 | 85.9 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 24 | 48 kHz | r2 | 85.2 | 85.9 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 48 | 48 kHz | r1 | 124.4 | 45283.2 | 1 blocos; 2 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam2 | 48 | 48 kHz | r2 | 124.4 | 126.4 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 6 | 48 kHz | r1 | 89.6 | 91.1 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 6 | 48 kHz | r2 | 89.4 | 97.9 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 12 | 48 kHz | r1 | 100.0 | 109.7 | 1 blocos; 1 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 12 | 48 kHz | r2 | 100.0 | 106.3 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 24 | 48 kHz | r1 | 129.7 | 45236.0 | 1 blocos; 2 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 24 | 48 kHz | r2 | 129.7 | 139.6 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 48 | 48 kHz | r1 | 187.4 | 45309.4 | 1 blocos; 2 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam3 | 48 | 48 kHz | r2 | 187.4 | 45373.2 | 1 blocos; 7 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 6 | 48 kHz | r1 | 119.7 | 132.7 | 1 blocos; 4 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 6 | 48 kHz | r2 | 119.6 | 141.2 | 1 blocos; 5 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 12 | 48 kHz | r1 | 133.9 | 143.6 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 12 | 48 kHz | r2 | 133.9 | 153.8 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 24 | 48 kHz | r1 | 173.3 | 186.9 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 24 | 48 kHz | r2 | 173.3 | 45413.4 | 1 blocos; 7 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 48 | 48 kHz | r1 | 251.5 | 45551.7 | 1 blocos; 9 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam4 | 48 | 48 kHz | r2 | 251.5 | 269.2 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 6 | 48 kHz | r1 | 181.8 | 184.0 | 1 blocos; 1000 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 6 | 48 kHz | r2 | 181.6 | 196.9 | 1 blocos; 1000 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 12 | 48 kHz | r1 | 203.0 | 219.6 | 1 blocos; 1 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 12 | 48 kHz | r2 | 203.0 | 45406.1 | 1 blocos; 5 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 24 | 48 kHz | r1 | 261.9 | 279.2 | 0 blocos; 0 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 24 | 48 kHz | r2 | 261.9 | 284.0 | 0 blocos; 0 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 48 | 48 kHz | r1 | 380.0 | 45577.4 | 1 blocos; 3 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam6 | 48 | 48 kHz | r2 | 380.0 | 45590.2 | 1 blocos; 6 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 6 | 48 kHz | r1 | 371.3 | 442.3 | 2 blocos; 1000 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 6 | 48 kHz | r2 | 353.3 | 45338.6 | 2 blocos; 1003 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 12 | 48 kHz | r1 | 411.9 | 569.9 | 1 blocos; 2000 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 12 | 48 kHz | r2 | 412.2 | 45742.3 | 2 blocos; 2004 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 24 | 48 kHz | r1 | 458.4 | 45800.4 | 1 blocos; 21 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 24 | 48 kHz | r2 | 461.2 | 604.7 | 1 blocos; 28 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 48 | 48 kHz | r1 | 567.7 | 679.6 | 0 blocos; 0 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| nam8 | 48 | 48 kHz | r2 | 569.7 | 45909.8 | 1 blocos; 13 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 6 | 48 kHz | r1 | 445.1 | 560.1 | 4 blocos; 1885 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 6 | 48 kHz | r2 | 434.6 | 608.3 | 4 blocos; 1887 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 12 | 48 kHz | r1 | 515.0 | 811.4 | 3 blocos; 2624 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 12 | 48 kHz | r2 | 515.4 | 45711.1 | 3 blocos; 2627 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 24 | 48 kHz | r1 | 633.7 | 45859.3 | 2 blocos; 4002 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 24 | 48 kHz | r2 | 639.9 | 45578.6 | 2 blocos; 4003 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 48 | 48 kHz | r1 | 919.9 | 1088.6 | 1 blocos; 8 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8 | 48 | 48 kHz | r2 | 925.0 | 46049.2 | 1 blocos; 18 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 6 | 48 kHz | r1 | 458.0 | 543.2 | 3 blocos; 1166 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 6 | 48 kHz | r2 | 462.3 | 568.4 | 3 blocos; 1184 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 12 | 48 kHz | r1 | 523.9 | 704.5 | 2 blocos; 2001 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 12 | 48 kHz | r2 | 526.2 | 646.4 | 2 blocos; 2000 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 24 | 48 kHz | r1 | 640.4 | 45619.4 | 2 blocos; 4001 sequências | 2 no inicio, 2 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 24 | 48 kHz | r2 | 645.9 | 45860.3 | 1 blocos; 4002 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 48 | 48 kHz | r1 | 823.8 | 46204.4 | 1 blocos; 11 sequências | 3 no inicio, 3 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |
| namir8def | 48 | 48 kHz | r2 | 839.2 | 46099.5 | 1 blocos; 6 sequências | 1 no inicio, 1 no fim da medida (1 processo, 1 thread, cadeias em serie) | N/D (o kernel nao expoe contador de interrupcoes ao app) | 0 gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas) |

Interrupções: o kernel não expõe contador (`N/D` quando o Core assim declara); sem ele, o cruzamento dos ~46 ms com interrupções não se faz.

### 7. Blocos ≥ 40 ms por bloco, board, tempo de execução e núcleo (calculado sobre o medido)

Células = (board, bloco, execução), N 20000 blocos cada. Evento = pior bloco ≥ 40000 µs (medido). Duração da célula = N × média (calculada, tempo de execução do `rig sim`); taxa = células com evento por 10 s de execução (calculada).

| bloco | células | com evento | tempo de execução somado (s, calc.) | células com evento por 10 s (calc.) |
|---|---|---|---|---|
| b6 | 20 | 1 | 19.7 | 0.5 |
| b12 | 20 | 6 | 31.9 | 1.9 |
| b24 | 20 | 7 | 58.2 | 1.2 |
| b48 | 20 | 12 | 111.8 | 1.1 |

| board | células | com evento | tempo de execução somado (s, calc.) | células com evento por 10 s (calc.) |
|---|---|---|---|---|
| ir8 | 8 | 0 | 6.0 | 0.0 |
| ir8def | 8 | 1 | 6.3 | 1.6 |
| nam1 | 8 | 0 | 3.9 | 0.0 |
| nam2 | 8 | 1 | 8.0 | 1.3 |
| nam3 | 8 | 4 | 12.6 | 3.2 |
| nam4 | 8 | 2 | 16.9 | 1.2 |
| nam6 | 8 | 4 | 25.3 | 1.6 |
| nam8 | 8 | 5 | 38.5 | 1.3 |
| namir8 | 8 | 5 | 51.9 | 1.0 |
| namir8def | 8 | 4 | 52.4 | 0.8 |

Núcleo informado no início da medida (`INFO nucleo`):

| núcleo | células | com evento | tempo de execução somado (s, calc.) | células com evento por 10 s (calc.) |
|---|---|---|---|---|
| 1 | 40 | 15 | 117.6 | 1.3 |
| 2 | 20 | 4 | 38.8 | 1.0 |
| 3 | 20 | 7 | 65.3 | 1.1 |

Total: 26 células com evento em 221.7 s de execução somada (calc.) = 1.2 por 10 s.

**H-tempo (nova, formulada depois de ver estes dados; hipótese):** o evento de ~45 ms acontece em função do tempo de execução, não do bloco, do board nem do núcleo. Sustentaria: taxa por 10 s parecida entre blocos, boards e núcleos (razão máx./mín. ≤ 4× onde há ≥ 10 s de execução) e 0 gravações do rig em todas. Refutaria: eventos concentrados num bloco ou board com a mesma duração de execução, ou 0 eventos em ≥ 60 s de um board leve. Teste que decide: um board leve (ir8def b6) por 60 s seguidos (N 200000 blocos), contando blocos ≥ 40 ms e anotando o instante de cada um; com ~1 célula por 10 s seriam esperados ~6 eventos. É pedido ao Player para um pacote próximo; sem os instantes o espaçamento entre eventos não se testa.

Dados: `docs/resultados_quantum.json`, chave `escala_0217` (aditiva).

## #0218 — multitaxa A/B/C/D no rig sim (só custo; 1 execução por célula; 48/96/192 kHz)

Colheita `20261207-102928`, pacote #0218, commit dc2980b. Round trip e latência do reamostrador não foram medidos; hipóteses, não vereditos.

### Resumo (multitaxa) (medido e calculado; causa é hipótese)

- **Multitaxa (custo, 1 microquadro de 125 µs, 1 execução por célula):** ir: p50 A 0.2 → D 1.6 µs, violações 0 → 0; nam+ir: p50 A 7.5 → D 8.9 µs, violações 0 → 0; 8 cadeias: p50 A 87.1 → D 91.8 µs, violações 2978 → 3568; reamostrador sozinho (d_resamp): 1.5 µs a bloco 24 (1.2 % do prazo de 125 µs), 2.9 µs a bloco 48 (1.2 % do prazo de 250 µs) (seção 4). Round trip e latência do reamostrador: não medidos neste pacote.
- **Blocos ≥ 40 ms:** 3 de 18 células (b6 0, b12 1, b24 0, b48 2), nos blocos b12, b48; log das células com evento: 0 gravacoes do rig no /dados durante a medida (seção 7); 3 células com evento em 16.5 s de execução somada (calc.).
- **Hipóteses do #0216 (critérios escritos no report #0216):** H-b24 (evento só em b24): refutada (3 células com evento fora de b24); H-f3 (o evento acompanha gravação no /dados): a gravação não é necessária (eventos com 0 gravações do rig; não prova que gravação nunca cause).

### 4. Multitaxa A/B/C/D (só custo)

| cenário | board | item | taxa do fluxo | bloco (amostras do fluxo) | microquadros | prazo µs | execução | média µs | p50 µs | p99 µs | p99,9 µs | pior µs | violações do prazo/N | razão da média contra o A | razão do p50 contra o A | latência |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A | a_ir | ir | 48 kHz | 6 | 1 | 125 | r1 | 1.2 | 0.2 | 18.4 | 18.4 | 19.7 | 0/20000 | — | — | 0 amostras do fluxo (declarada) |
| A | a_ir | ir | 48 kHz | 12 | 2 | 250 | r1 | 2.4 | 1.5 | 18.5 | 18.6 | 19.8 | 0/20000 | — | — | 0 amostras do fluxo (declarada) |
| A | a_namir | nam+ir | 48 kHz | 6 | 1 | 125 | r1 | 9.6 | 7.5 | 29.1 | 29.1 | 32.2 | 0/20000 | — | — | 0 amostras do fluxo (declarada) |
| A | a_namir | nam+ir | 48 kHz | 12 | 2 | 250 | r1 | 15.3 | 12.2 | 36.7 | 51.0 | 51.0 | 0/20000 | — | — | 0 amostras do fluxo (declarada) |
| A | a_oito | 8 cadeias | 48 kHz | 6 | 1 | 125 | r1 | 117.3 | 87.1 | 502.8 | 547.7 | 606.0 | 2978/20000 | — | — | 0 amostras do fluxo (declarada) |
| A | a_oito | 8 cadeias | 48 kHz | 12 | 2 | 250 | r1 | 200.9 | 129.6 | 599.4 | 831.2 | 45997.4 | 2959/20000 | — | — | 0 amostras do fluxo (declarada) |
| B | b_ir | ir | 96 kHz | 12 | 1 | 125 | r1 | 2.5 | 1.6 | 18.7 | 18.8 | 19.0 | 0/20000 | 2.08× | 8.00× | 0 amostras do fluxo (declarada) |
| B | b_ir | ir | 96 kHz | 24 | 2 | 250 | r1 | 5.0 | 3.1 | 20.4 | 20.4 | 21.7 | 0/20000 | 2.08× | 2.07× | 0 amostras do fluxo (declarada) |
| C | c_ir | ir | 192 kHz | 24 | 1 | 125 | r1 | 5.3 | 3.6 | 20.6 | 20.6 | 21.8 | 0/20000 | 4.42× | 18.00× | 0 amostras do fluxo (declarada) |
| C | c_ir | ir | 192 kHz | 48 | 2 | 250 | r1 | 10.5 | 8.6 | 22.5 | 22.6 | 22.8 | 0/20000 | 4.38× | 5.73× | 0 amostras do fluxo (declarada) |
| D | d_ir | ir | 192 kHz | 24 | 1 | 125 | r1 | 2.7 | 1.6 | 19.9 | 19.9 | 20.2 | 0/20000 | 2.25× | 8.00× | 17 amostras do fluxo (declarada) |
| D | d_ir | ir | 192 kHz | 48 | 2 | 250 | r1 | 5.2 | 4.3 | 21.5 | 21.5 | 22.8 | 0/20000 | 2.17× | 2.87× | 17 amostras do fluxo (declarada) |
| D | d_namir | nam+ir | 192 kHz | 24 | 1 | 125 | r1 | 11.0 | 8.9 | 30.5 | 30.5 | 32.3 | 0/20000 | 1.15× | 1.19× | 17 amostras do fluxo (declarada) |
| D | d_namir | nam+ir | 192 kHz | 48 | 2 | 250 | r1 | 52.2 | 15.3 | 39.8 | 54.0 | 45206.3 | 15/20000 | 3.41× | 1.25× | 17 amostras do fluxo (declarada) |
| D | d_oito | 8 cadeias | 192 kHz | 24 | 1 | 125 | r1 | 120.5 | 91.8 | 506.6 | 551.1 | 596.2 | 3568/20000 | 1.03× | 1.05× | 17 amostras do fluxo (declarada) |
| D | d_oito | 8 cadeias | 192 kHz | 48 | 2 | 250 | r1 | 257.6 | 137.2 | 581.8 | 45434.8 | 46028.7 | 2903/20000 | 1.28× | 1.06× | 17 amostras do fluxo (declarada) |
| D | d_resamp | resamp | 192 kHz | 24 | 1 | 125 | r1 | 1.5 | 1.5 | 1.6 | 1.6 | 3.1 | 0/20000 | N/D | N/D | 17 amostras do fluxo (declarada) |
| D | d_resamp | resamp | 192 kHz | 48 | 2 | 250 | r1 | 2.9 | 2.9 | 2.9 | 3.0 | 4.1 | 0/20000 | N/D | N/D | 17 amostras do fluxo (declarada) |

Razão contra o A = mesmo item e mesmos microquadros (prazo igual: 125 µs em 1, 250 µs em 2). A média sofre com blocos de ~45 ms (ver seção 7): a razão do p50 não. **Não medidos neste pacote:** o round trip no laço real e a latência do reamostrador (a latência acima é a *declarada* pelo plugin, em amostras do fluxo; o round trip é o pacote `multitaxa real`, seguinte). O prazo é o do próprio item (bloco ÷ taxa): em 2 microquadros é 250 µs, não 125 µs; violação contada contra 125 µs em 2 microquadros: N/D.

**H-mt2 (o D custa o mesmo que o A mais o reamostrador; hipótese pré-registrada em `os-nam/docs/MULTITAXA.md` §10.3).** Sustenta: D − A ≤ 10 µs no p50 e D sem mais violações do prazo que o A. Refuta: D − A > 10 µs, ou mais violações no D. Decisão exige ≥ 2 execuções; aqui há 1.

| microquadros | item | execução | p50 A µs | p50 D µs | D − A µs | violações A | violações D | critério (literal) |
|---|---|---|---|---|---|---|---|---|
| 1 µq | ir | r1 | 0.2 | 1.6 | +1.4 | 0 | 0 | satisfaz o critério |
| 1 µq | nam+ir | r1 | 7.5 | 8.9 | +1.4 | 0 | 0 | satisfaz o critério |
| 1 µq | 8 cadeias | r1 | 87.1 | 91.8 | +4.7 | 2978 | 3568 | viola o critério (D tem mais violações) |
| 2 µq | ir | r1 | 1.5 | 4.3 | +2.8 | 0 | 0 | satisfaz o critério |
| 2 µq | nam+ir | r1 | 12.2 | 15.3 | +3.1 | 0 | 15 | viola o critério (D tem mais violações) |
| 2 µq | 8 cadeias | r1 | 129.6 | 137.2 | +7.6 | 2959 | 2903 | satisfaz o critério |

Status: inconclusivo (1 execução; o critério exige ≥ 2). O que o custo **não** decide: H-mt0 (ganho de round trip do modelo aditivo), H-mt1 (atraso do reamostrador no Pi) e H-mt3 (sem bufferização adicional): as três pedem o round trip no laço real (`multitaxa real`).

**Hipótese de desacoplar taxa de transporte e taxa de processamento (D: transporte 192 kHz, DSP 48 kHz).** O custo mostra só o que o D acrescenta ao A: o reamostrador sozinho (`d_resamp`) e a diferença D − A acima; não mostra o atraso (a latência acima é a declarada, não medida), o jitter do laço nem o efeito no round trip. Sustenta, do lado do custo: D − A pequeno frente ao prazo. Refutaria, do lado do custo: D − A acima de 10 µs no p50 ou mais violações no D que no A em ≥ 2 execuções. Teste que decide a hipótese: `multitaxa real` com ≥ 2 execuções, comparando o round trip do D com o do A e o do C.

Dados: `docs/resultados_quantum.json`, chave `multitaxa_0218` (aditiva).

## #0219 — longos (H-tempo × H-46b) e decomp_rt (T1..T10, 48/96/192 kHz)

Colheita `20261207-112313`, pacote #0219, commit bc118a3. 1 boot, 1 abertura por taxa; hipóteses, não vereditos.

### Conclusão primeiro (medido e calculado; causa é hipótese)

- **Longos (ir8def, bloco 6, 48 kHz, 60 s, 5820133 blocos):** 4 blocos ≥ 40 ms = 0.67 por 10 s (pior 45.20 ms), 0 gravações do rig. namir8 (60 s, 504249 blocos): 6 eventos = 1.00 por 10 s.
- **decomp_rt (cadeia vazia, 1 microquadro, guarda 0, S1):** round trip p50 1625 µs a 48 kHz e 1624 µs a 192 kHz; dentro do Pi (T10 − T1) 252 e 252 µs; fora do Pi (calculado: round trip − dentro) 1373 µs = 65.9 amostras a 48 kHz e 1372 µs = 263.4 amostras a 192 kHz. Resolução do round trip e de T: 125 µs (microquadro).

Ver as seções 1 e 2 para os critérios e o veredito de cada hipótese (por critério, não “confirmado”).

### 1. Longos: H-tempo × H-46b

| board (b6, 48 kHz) | tempo s (medido) | blocos | eventos ≥ 40 ms | eventos por 10 s (calc.) | pior ms | duração ms (min–máx) | instantes s | intervalos s (calc.) | núcleo ini/fim | gravações do rig |
|---|---|---|---|---|---|---|---|---|---|---|
| ir8def | 60 | 5820133 | 4 | 0.67 | 45.20 | 45.17–45.20 | 9.6, 25.6, 40.7, 55.8 | 16.1, 15.1, 15.1 | 2/2 | 0 |
| namir8 | 60 | 504249 | 6 | 1.00 | 45.85 | 40.25–45.85 | 9.5, 16.5, 32.6, 40.6, 40.7, 47.7 | 7.0, 16.1, 8.0, 0.0, 7.0 | 2/2 | 0 |

Nas 2 células de 20000 blocos: ir8def: 0 eventos em 0.21 s de execução (N 20000); namir8: 0 eventos em 2.36 s de execução (N 20000).

**H-tempo** (Lab, `report #0217` seção 7: eventos ∝ tempo de execução, ~1,2 por 10 s; sustentaria taxa por 10 s parecida entre boards e ≥ 1 evento em 60 s de board leve; refutaria 0 eventos em ≥ 60 s de board leve): ir8def teve 4 eventos em 60 s (esperado ≈ 7); namir8 6. Por este critério: **sustentada** quanto à presença e à ordem de grandeza (≥ 1 evento em 60 s de board leve; 0,7 a 1,0 por 10 s contra ~1,2 esperado). Com 1 execução por board isto é indício, não decisão.

**H-46b** (periodicidade: os eventos seguem um relógio, não o acaso; formulação escrita na pré-gravação da sessão, definição completa fora do meu acesso — uso: espaçamento regular entre eventos): intervalos de ir8def 16.1, 15.1, 15.1 s (dispersão relativa (máx − mín)/média = 0.06). Com 4 eventos só há 3 intervalos: 16,1 / 15,1 / 15,1 s em ir8def (quase regulares, ≈ 15 s) e 7,0 / 16,1 / 8,0 / 7,0 s em namir8 (múltiplos de ~8 s, com um par a 49 ms entre si, 40,25 e 45,85 ms). Sustentaria periodicidade: intervalos iguais a ± 1 s em ≥ 6 eventos e instantes alinhados a um relógio do kernel (ticks de 100 Hz: **N/D**, o app não vê os ticks). Refutaria: intervalos exponenciais (CV ≈ 1). **Não decidida**: n = 4 e 6 eventos; o teste que decide é ≥ 10 min de ir8def b6 com os instantes (e o contador de ticks do kernel, proposta ao Core).

### 2. decomp_rt: round trip da cadeia vazia por etapa (T1..T10)

| guarda | taxa | bloco (amostras) | bloco (tempo) | modo | passos | round trip p50 µs (min–máx dos passos) | p99 µs | dentro do Pi: T10 − T1 µs | fora do Pi µs (calc.) | fora do Pi amostras (calc.) | direto p50 µs |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 µs | 48 kHz | 6 | 125 µs | S1 | 4 | 1625 (1625–1749) | 1750 | 252 | 1373 | 65.9 | 1544 |
| 0 µs | 48 kHz | 6 | 125 µs | S2 | 4 | 1624 (1624–1625) | 1625 | 127 | 1497 | 71.9 | 1512 |
| 0 µs | 48 kHz | 12 | 250 µs | S1 | 4 | 1874 (1874–1874) | 1877 | 377 | 1497 | 71.9 | 1585 |
| 0 µs | 48 kHz | 12 | 250 µs | S2 | 4 | 1625 (1625–1625) | 1750 | 127 | 1498 | 71.9 | 1556 |
| 0 µs | 96 kHz | 12 | 125 µs | S1 | 4 | 1500 (1500–1500) | 1625 | 252 | 1248 | 119.8 | 1400 |
| 0 µs | 96 kHz | 12 | 125 µs | S2 | 4 | 1499 (1375–1499) | 1500 | 127 | 1372 | 131.7 | 1364 |
| 0 µs | 96 kHz | 24 | 250 µs | S1 | 4 | 1625 (1625–1625) | 1750 | 377 | 1248 | 119.8 | 1366 |
| 0 µs | 96 kHz | 24 | 250 µs | S2 | 4 | 1375 (1375–1375) | 1500 | 127 | 1248 | 119.8 | 1346 |
| 0 µs | 192 kHz | 24 | 125 µs | S1 | 4 | 1624 (1499–1625) | 1626 | 252 | 1372 | 263.4 | 1450 |
| 0 µs | 192 kHz | 24 | 125 µs | S2 | 4 | 1500 (1375–1625) | 1563 | 127 | 1373 | 263.6 | 1434 |
| 0 µs | 192 kHz | 48 | 250 µs | S1 | 4 | 1500 (1375–1501) | 1501 | 377 | 1122 | 215.5 | 1189 |
| 0 µs | 192 kHz | 48 | 250 µs | S2 | 4 | 1313 (1249–11001) | 1438 | 190 | 1124 | 215.7 | 1247 |
| 250 µs | 48 kHz | 6 | 125 µs | S1 | 4 | 2124 (2000–2124) | 2125 | 502 | 1622 | 77.9 | 1918 |
| 250 µs | 48 kHz | 6 | 125 µs | S2 | 4 | 2000 (1999–2000) | 2000 | 378 | 1622 | 77.9 | 1888 |
| 250 µs | 48 kHz | 12 | 250 µs | S1 | 4 | 2370 (2250–2374) | 2377 | 627 | 1744 | 83.7 | 2043 |
| 250 µs | 48 kHz | 12 | 250 µs | S2 | 4 | 2124 (2124–2125) | 2125 | 377 | 1748 | 83.9 | 2014 |
| 250 µs | 96 kHz | 12 | 125 µs | S1 | 4 | 1875 (1874–1875) | 1876 | 502 | 1373 | 131.8 | 1705 |
| 250 µs | 96 kHz | 12 | 125 µs | S2 | 4 | 1750 (1750–1750) | 1875 | 377 | 1373 | 131.8 | 1676 |
| 250 µs | 96 kHz | 24 | 250 µs | S1 | 4 | 2124 (2124–2125) | 2250 | 627 | 1498 | 143.8 | 1836 |
| 250 µs | 96 kHz | 24 | 250 µs | S2 | 4 | 1875 (1875–1875) | 2000 | 377 | 1498 | 143.8 | 1824 |
| 250 µs | 192 kHz | 24 | 125 µs | S1 | 4 | 1750 (1625–1875) | 1875 | 502 | 1248 | 239.6 | 1632 |
| 250 µs | 192 kHz | 24 | 125 µs | S2 | 4 | 1688 (1625–1750) | 1688 | 440 | 1248 | 239.6 | 1586 |
| 250 µs | 192 kHz | 48 | 250 µs | S1 | 4 | 1938 (1873–2124) | 2001 | 627 | 1310 | 251.6 | 1670 |
| 250 µs | 192 kHz | 48 | 250 µs | S2 | 4 | 1750 (1750–1875) | 1813 | 377 | 1373 | 263.6 | 1705 |

Dentro do Pi = mediana de T10 − T1 dos traços (≈ 3000 por passo, 1 boot); fora do Pi = round trip p50 − dentro (interface, conversores, cabo; **calculado**, quantizado em 125 µs: ± 125 µs); amostras = fora × taxa. Passo = 10 s; S1 bloco fixo, S2 bloco variável; 4 passos por modo (ordem alternada); aquecimento descartado. 1 boot.

#### Hipóteses (definição do cabeçalho de `decomp_rt/teste.sh`: fixo em amostras entre as taxas = conversor/FIFO da interface (H-conv/H-pacote); o que se move com guarda/bloco = nosso (H-nosso)); operacionalização escrita depois de ver os p50 por passo: indício, não pré-registro

| guarda | modo | bloco | fora do Pi a 48 kHz | a 96 kHz | a 192 kHz | faixa em µs | faixa em amostras |
|---|---|---|---|---|---|---|---|
| 0 µs | S1 | 1 µq | 1373 µs / 65.9 am | 1248 µs / 119.8 am | 1372 µs / 263.4 am | 125 µs | 197.5 am |
| 0 µs | S1 | 2 µq | 1497 µs / 71.9 am | 1248 µs / 119.8 am | 1122 µs / 215.5 am | 374 µs | 143.7 am |
| 0 µs | S2 | 1 µq | 1497 µs / 71.9 am | 1372 µs / 131.7 am | 1373 µs / 263.6 am | 125 µs | 191.8 am |
| 0 µs | S2 | 2 µq | 1498 µs / 71.9 am | 1248 µs / 119.8 am | 1124 µs / 215.7 am | 374 µs | 143.8 am |
| 250 µs | S1 | 1 µq | 1622 µs / 77.9 am | 1373 µs / 131.8 am | 1248 µs / 239.6 am | 374 µs | 161.8 am |
| 250 µs | S1 | 2 µq | 1744 µs / 83.7 am | 1498 µs / 143.8 am | 1310 µs / 251.6 am | 433 µs | 167.9 am |
| 250 µs | S2 | 1 µq | 1622 µs / 77.9 am | 1373 µs / 131.8 am | 1248 µs / 239.6 am | 374 µs | 161.7 am |
| 250 µs | S2 | 2 µq | 1748 µs / 83.9 am | 1498 µs / 143.8 am | 1373 µs / 263.6 am | 375 µs | 179.7 am |

Ajuste calculado fora = a + N · (1e6 / taxa) por mínimos quadrados sobre as 3 taxas (3 pontos quantizados em 125 µs: **indício de forma**, não estimativa precisa):

| guarda | modo | bloco | a (fixo em tempo) | N (fixo em amostras) | resíduo máx. |
|---|---|---|---|---|---|
| 0 µs | S1 | 1 µq | 1310 µs | 1.8 amostras | 80 µs |
| 0 µs | S1 | 2 µq | 998 µs | 24.0 amostras | 0 µs |
| 0 µs | S2 | 1 µq | 1310 µs | 8.5 amostras | 27 µs |
| 0 µs | S2 | 2 µq | 998 µs | 24.0 amostras | 0 µs |
| 250 µs | S1 | 1 µq | 1124 µs | 23.9 amostras | 0 µs |
| 250 µs | S1 | 2 µq | 1188 µs | 27.1 amostras | 27 µs |
| 250 µs | S2 | 1 µq | 1123 µs | 24.0 amostras | 0 µs |
| 250 µs | S2 | 2 µq | 1248 µs | 24.0 amostras | 0 µs |

- **H-conv** (fora fixo em AMOSTRAS entre as taxas; sustentaria: faixa ≤ max(8 amostras, 10 %); refutaria: amostras a 192 kHz ≥ 2× as de 48 kHz): das 8 linhas, sustentada em 0, refutada em 8, intermediária em 0. Por este critério: **refutada** como explicação única (o `fora` em amostras vai de ~66–84 a ~215–264 quando a taxa quadruplica).
- **H-pacote** (fora fixo em TEMPO entre as taxas; sustentaria: faixa ≤ 125 µs; refutaria: faixa > 250 µs): sustentada em 2, refutada em 6, intermediária em 0 das 8 linhas. Por este critério: **não sustentada em geral**; o `fora` diminui com a taxa (até −375 µs de 48 a 192 kHz com bloco de 2 µq).
- **H-mista (observação do Lab, formulada depois do dado):** o `fora` se ajusta a um termo fixo em tempo (coluna a, ~1,0–1,2 ms: pacote/microquadro) mais um termo em amostras (coluna N: conversor/FIFO). Refutaria: N ≈ 0 ou resíduo > 250 µs nas linhas. Teste: mais taxas ou ≥ 5 aberturas por taxa.
- **H-nosso** (o que o Pi controla move com guarda e bloco; sustentaria: `dentro` +250 µs (± 125) com a guarda 0 → 250 µs e +125 µs com 1 → 2 µq, e `fora` sem mudar em ≥ 125 µs com a guarda): `dentro` com a guarda mudou +250 µs (mediana de 12 pares) e com o bloco +94 µs (mediana de 12 pares); `fora` com a guarda mudou +217 µs (mediana), com |Δ| ≥ 125 µs em 10 de 12 pares. Por este critério: **`dentro` sustenta; `fora` não é independente da guarda** (parte pode ser a quantização de 125 µs do round trip e de T10; indício, não decisão).
- **Limites:** 1 boot, 1 abertura por taxa, passos de 10 s (4 por modo); resolução 125 µs; `fora` é calculado (round trip − (T10 − T1)), não medido; T1..T10 vêm do kernel e do rig no mesmo relógio (cntpct).
- **Teste que decide:** ≥ 5 aberturas e ≥ 2 boots por taxa, e um segundo caminho de transporte para separar conversor de pacote.

Dados: `docs/resultados_quantum.json`, chave `longos_decomp_rt_0219` (aditiva).

## #0219 — 2o boot (boot 1 × boot 2 pareado)

Colheita `20261207-115201` (boot 2), pacote #0219; boot 1 = `20261207-112313`. 1 boot por lado; unidade = boot; nada é decidido pelos critérios do Lab; hipóteses, não vereditos.

> **Correção de registro (2026-12-07, 2ª):** uma correção intermediária disse “mesmo cartão”, por afirmação repassada; **o dado medido manda**: o `dmesg_boot.txt` do boot 1 registra `Cartao SD: cartao de 122070 MiB` e o do boot 2 registra `cartao de 30250 MiB`. **Os dois boots foram em cartões DIFERENTES (fato medido).** Segundo a Gestora (relato do 2º boot, não medido pelo Lab), o cartão do boot 2 (30250 MiB) foi zerado e recebeu o #0219 (sd-wipe + sd-install, 11:24–11:26, FAT recriada); o cartão do boot 1 não passou por isso entre os boots.

### Conclusão primeiro (medido; causa é hipótese)

- **Longos (60 s, 48 kHz, bloco 6):** blocos ≥ 40 ms no boot 1: ir8def 4, namir8 6; no boot 2: ir8def 0, namir8 0 (0,67 e 1,00 por 10 s contra 0,00 e 0,00 por 10 s). **H-tempo não reproduziu** entre boots. Núcleo no boot 1 = 2 (início e fim), no boot 2 = 3. Com 1 execução por board e por boot, N = 2 boots: **nada se decide**.
- **decomp_rt (cadeia vazia, guarda 0 e 250 µs, 48/96/192 kHz, 24 células, 4 passos de 10 s por célula e boot):** ΔRT = boot 2 − boot 1 vai de -250 a +249 µs (mediana +1 µs); |ΔRT| ≥ 125 µs (um microquadro) em 10 de 24 células. ΔTI (medido, T10 − T1) de -0 a +62 µs; ΔRN (calculado) de -250 a +186 µs.
- **Pelos critérios do Lab (unidade = boot; exigem ≥ 5 aberturas × ≥ 2 boots): todas as hipóteses de decomposição ficam inconclusivas com 1 boot por lado.** O que dá para dizer é descritivo: os patamares de 125 µs do RT mudaram entre boots (H8, fase).

### 1. Longos por boot (medido)

| board | boot | tempo s | blocos | eventos ≥ 40 ms | eventos por 10 s (calc.) | pior ms | intervalos s (calc.) | núcleo ini/fim | custo médio µs | custo p99 µs |
|---|---|---|---|---|---|---|---|---|---|---|
| ir8def | boot 1 | 60 | 5820133 | 4 | 0.67 | 45.20 | 16.1 / 15.1 / 15.1 | 2/2 | 10.2 | 32.4 |
| ir8def | boot 2 | 60 | 5839112 | 0 | 0.00 | 0.03 | N/D | 3/3 | 10.3 | 32.5 |
| namir8 | boot 1 | 60 | 504249 | 6 | 1.00 | 45.85 | 7.0 / 16.1 / 8.0 / 0.0 / 7.0 | 2/2 | 118.0 | 500.4 |
| namir8 | boot 2 | 60 | 508753 | 0 | 0.00 | 0.71 | N/D | 3/3 | 117.9 | 500.3 |

Intervalo "0.0 s" em namir8 boot 1 = 49 ms entre dois eventos seguidos (40,25 e 45,85 ms). Custo por bloco medido em 20000 blocos por board (`custo`), cada boot: o custo do cálculo **não mudou** entre boots (médias e p99 dentro de 0,1 µs entre boots, em ambas as boards); só os eventos ≥ 40 ms sumiram.

### 2. Hipóteses de longos (hipótese ≠ conclusão)

- **H-tempo** (eventos ∝ tempo de execução, ~1,2 por 10 s): sustentaria ≥ 1 evento em 60 s de board leve em todo boot; refutaria 0 eventos em ≥ 60 s de board leve. Boot 1: 4 e 6 eventos; boot 2: 0 e 0. **Como proposição geral (vale em todo boot): refutada pelo boot 2** (0 eventos em 60 s, 2 boards). Sobra: existe um estado do boot (abaixo) que liga e desliga os eventos.
- **H-nucleo** (os eventos só ocorrem com o app no núcleo 2; no núcleo 3 não): boot 1 = núcleo 2 (início e fim, todos os 10 instantes registrados com núcleo 2), 10 eventos; boot 2 = núcleo 3, 0 eventos. Sustentaria: eventos só com núcleo 2 em ≥ 2 boots em cada núcleo; refutaria: evento com núcleo 3 ou ausência com núcleo 2. **Indício a favor, N = 1 boot por núcleo, confundido com o boot (H-boot): não decide.** Teste: forçar o núcleo do app (afinidade) em ≥ 2 boots por núcleo.
- **H-boot** (algo do estado do boot, não do núcleo, causa os eventos): fato **medido**: os boots foram em cartões diferentes (dmesg: 122070 MiB no boot 1, 30250 MiB no boot 2); segundo a Gestora (não medido pelo Lab), o cartão do boot 2 foi o zerado e regravado com o #0219 (sd-wipe + sd-install). Nenhuma causa é atribuída. **Cartão, boot e núcleo estão confundidos**; não separável de H-nucleo com os dados atuais. O 3º boot, no cartão de 128 GB (122070 MiB), é o que começa a separar cartão de boot e núcleo. Refutaria H-boot: eventos no núcleo 2 em boots de estados distintos e ausência no núcleo 3 em ≥ 2 boots.
- **H-46b** (periodicidade): **sem eventos no boot 2, não há intervalos**; a leitura do boot 1 (≈ 15 s em ir8def, múltiplos de ~8 s em namir8, n = 4 e 6) fica como estava, não decidida. Teste: ≥ 10 min no núcleo que produz eventos.

### 3. decomp_rt: boot 1 × boot 2 por célula (Δ = boot 2 − boot 1; passos de 10 s; N = 4 por célula e boot)

| guarda | taxa | bloco (am.) | modo | RT b1 µs | RT b2 µs | ΔRT µs | TI b1 µs | TI b2 µs | ΔTI µs | RN b1 µs | RN b2 µs | ΔRN µs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 µs | 48 kHz | 6 | S1 | 1625 | 1750 | +125 | 252 | 252 | 0 | 1373 | 1498 | +125 |
| 0 µs | 48 kHz | 6 | S2 | 1624 | 1749 | +125 | 127 | 127 | 0 | 1497 | 1622 | +125 |
| 0 µs | 48 kHz | 12 | S1 | 1874 | 1875 | +1 | 377 | 377 | 0 | 1497 | 1498 | +1 |
| 0 µs | 48 kHz | 12 | S2 | 1625 | 1749 | +124 | 127 | 127 | 0 | 1498 | 1622 | +124 |
| 0 µs | 96 kHz | 12 | S1 | 1500 | 1500 | 0 | 252 | 252 | 0 | 1248 | 1248 | 0 |
| 0 µs | 96 kHz | 12 | S2 | 1499 | 1375 | -124 | 127 | 127 | 0 | 1372 | 1248 | -124 |
| 0 µs | 96 kHz | 24 | S1 | 1625 | 1625 | 0 | 377 | 377 | 0 | 1248 | 1248 | 0 |
| 0 µs | 96 kHz | 24 | S2 | 1375 | 1375 | 0 | 127 | 127 | 0 | 1248 | 1248 | 0 |
| 0 µs | 192 kHz | 24 | S1 | 1624 | 1437 | -187 | 252 | 252 | 0 | 1372 | 1185 | -187 |
| 0 µs | 192 kHz | 24 | S2 | 1500 | 1375 | -125 | 127 | 190 | +62 | 1373 | 1186 | -188 |
| 0 µs | 192 kHz | 48 | S1 | 1500 | 1626 | +126 | 377 | 377 | 0 | 1122 | 1248 | +126 |
| 0 µs | 192 kHz | 48 | S2 | 1313 | 1562 | +249 | 190 | 252 | +62 | 1124 | 1310 | +186 |
| 250 µs | 48 kHz | 6 | S1 | 2124 | 1875 | -249 | 502 | 502 | 0 | 1622 | 1373 | -249 |
| 250 µs | 48 kHz | 6 | S2 | 2000 | 1750 | -250 | 378 | 377 | 0 | 1622 | 1373 | -250 |
| 250 µs | 48 kHz | 12 | S1 | 2370 | 2125 | -246 | 627 | 627 | 0 | 1744 | 1498 | -246 |
| 250 µs | 48 kHz | 12 | S2 | 2124 | 1999 | -126 | 377 | 377 | 0 | 1748 | 1622 | -126 |
| 250 µs | 96 kHz | 12 | S1 | 1875 | 1938 | +62 | 502 | 502 | 0 | 1373 | 1436 | +62 |
| 250 µs | 96 kHz | 12 | S2 | 1750 | 1874 | +124 | 377 | 377 | 0 | 1373 | 1498 | +124 |
| 250 µs | 96 kHz | 24 | S1 | 2124 | 2062 | -62 | 627 | 627 | 0 | 1498 | 1435 | -62 |
| 250 µs | 96 kHz | 24 | S2 | 1875 | 1874 | 0 | 377 | 377 | 0 | 1498 | 1498 | 0 |
| 250 µs | 192 kHz | 24 | S1 | 1750 | 1874 | +124 | 502 | 502 | 0 | 1248 | 1372 | +124 |
| 250 µs | 192 kHz | 24 | S2 | 1688 | 1750 | +62 | 440 | 502 | +62 | 1248 | 1248 | 0 |
| 250 µs | 192 kHz | 48 | S1 | 1938 | 2000 | +62 | 627 | 628 | 0 | 1310 | 1372 | +62 |
| 250 µs | 192 kHz | 48 | S2 | 1750 | 1812 | +62 | 377 | 377 | 0 | 1373 | 1435 | +62 |

RT = round trip p50 (mediana dos 4 passos); TI = T10 − T1 (mediana dos traços; **medido**); RN = RT − TI (**calculado**, resíduo não localizado; quantizado em 125 µs). Cada boot é uma unidade; a variação entre passos dentro de um boot está em `report` do #0219 (colunas min–máx).

### 4. Leitura (hipótese)

- **Descritivo:** em S1, ΔRT por célula vai de -249 a +126 µs; ΔTI é pequeno (-0 a +62 µs), logo a mudança entre boots aparece no RN (calculado), não no trecho instrumentado.
- **H8 (fase do relógio de 125 µs muda entre boots):** este par é compatível (o sinal de ΔRT varia entre células e fica em múltiplos de ~125 µs) mas **não decide**: 2 boots, sem as aberturas de P3. Refutaria: ΔRT estável em sinal e valor nas 24 células em ≥ 2 pares de boots.
- **Efeito do que o Pi controla:** como ΔTI não acompanha ΔRT, o que mudou entre boots não é o carimbo de software medido (T1..T10). Isso **não** atribui o RN ao Pi nem à interface (limitação do instrumento; ver `docs/RTL_INSTRUMENTO_EXTERNO.md` v3).

Limites: 1 boot por lado, 1 abertura por taxa, passos de 10 s; resolução 125 µs; os boots usaram cartões diferentes (dmesg: 122070 MiB × 30250 MiB) e, segundo a Gestora, o cartão do boot 2 foi zerado e regravado com o #0219 (FAT recriada), então a diferença **não** é atribuível a nenhum fator isolado.

Dados: `docs/resultados_quantum.json`, chave `boot2_0219` (aditiva).

## #0224 — nucleo46 (4 boots A–D, cartão de 122070 MiB)

Só o medido pelo rig a 48 kHz (cadeia vazia), 28 execuções de 600 s (24 de matriz = 4 boots × 3 condições × 2 boards; variante sem observadores e volta nos boots A e C), tempos pelo uptime. Blocos ≥ 40 ms: 12, em 4 execuções, só na condição `nao_rt_sem_fluxo` e só nos boots A e C, com durações de 67,5–69,1 ms (1 bloco de 41,9 ms); nos boots B e D, 0. Série de ~10 ms a ~50 Hz (n > 10 ms ≈ 29 936–29 995 por execução) em 7 das 24 execuções de matriz. 0 boots completos pela regra pré-registrada (`rt_com_fluxo` migra de núcleo em todos os boots): nenhuma hipótese decidida; causas são hipóteses (ver `lab/data/derived/colheitas/20261207-230811/report.md`).

Dados: `docs/resultados_quantum.json`, chave `nucleo46_0224` (aditiva).
