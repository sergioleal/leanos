# Patamar do round trip tardio: por que a menor latência já é possível e como torná-la determinística

Etapa 2 da ordem do usuário (14:22, via gestora): só dados e código existentes, **0 Pi**. Nada implementado. Convenção: **[medido]** dado em arquivo; **[código]** arquivo:linha; **[hipótese]**; **[conclusão]**.
Cartão/driver/agendador intocados. Quantum usb0 porta 2 (xHCI0), cadeia vazia, 48/96/192 kHz.

## 1. Fatos medidos

### 1.1 Não são "dois patamares": são degraus de 125 µs, 4 a 5 por taxa, sorteados a cada abertura

Fonte: `out\testes\20261204-174617\p3_boots` (10 boots × 3 taxas, `assentar:` de cada abertura; nenhum boot descartado) + transport_h (#0241, 13 reinícios leves por taxa, mesmo boot).

| taxa | degraus vistos (µs) | boots em cada degrau (p3, N=10, 1 abertura por boot e taxa) | observação |
|---|---|---|---|
| 48 kHz | 1389, 1514, 1639, 1764 | 1389:2, 1514:2, 1639:6 (4 desses 6 depois de 1–2 reinícios do settle, pois a 1ª abertura deu >1700) | settle só reinicia acima de 1700 µs |
| 96 kHz | 1146, 1271, 1396, 1521, 1646 | 1146:1, 1271:3, 1396:3, 1521:2, 1646:1 | 0 reinícios em todos |
| 192 kHz | 1160, 1285, 1410, 1535 | 1160:2, 1285:3, 1410:4, 1535:1 | 0 reinícios em todos |

- A distância entre degraus vizinhos é **125 µs (±1) nas três taxas** (6, 12 e 24 amostras). Quantum de **tempo**, não de amostras: é 1 microquadro/pacote por degrau [medido].
- A forma é de sino/triangular (poucos nos extremos), não "baixo ou alto". Amplitude: 96 kHz 500 µs (4 microquadros), 192 kHz 375 µs, 48 kHz ≥375 µs [medido].
- Dentro de cada execução o patamar não muda (jitter 1–6 µs; AUDIO.md §25.1, §26.6; transport_h: jitter 1–2 µs em 14×8 s por taxa) [medido].
- Reinício leve (mesmo boot) re-sorteia o degrau: transport_h 96 kHz 1272×7/1397×7, 192 kHz 1161×6/1286×7/1411×1, 48 kHz 1640×11/1765×2/1515×1 [medido].
- O "baixo" do transport_h não é o menor já visto: 96 kHz já deu 1146 (−250 µs vs 1397) e 48 kHz 1389 (−250 µs vs 1640) [medido, p3].

### 1.2 Onde os 125 µs NÃO entram (host/xHC no instante do início)

transport_h, carimbos de contador (µs) em 13 reinícios por taxa [medido]:

| taxa | campainha OUT − campainha IN | 1º evento OUT − 1º evento IN | varia com o degrau? |
|---|---|---|---|
| 48 kHz | 7,1–7,7 µs | 6,7–7,5 µs | não |
| 96 kHz | 8,1–8,4 µs | 11,3–12,0 µs | não |
| 192 kHz | 10,4–10,7 µs | 20,4–21,1 µs | não |

- Os dois primeiros TDs (IN e OUT) são servidos praticamente no mesmo instante (≤21 µs) em todos os 39 reinícios, qualquer que seja o degrau [medido]. Fase de cada carimbo dentro do microquadro: faixas totalmente sobrepostas entre degraus [medido, ±1,5 µs].
- Antes (backlog 7.8): o delta em microquadros inteiros entre campainhas/1ºs eventos (4890 linhas, 504 pastas) também aparece com vários degraus no mesmo delta [medido, contagem inflada por repetição].
- Estado de partida da fila (464 pacotes em modo normal ou 32 em tardio) não muda o degrau (início 1 vs 2–14 em AUDIO.md/`rig_inicios_atual`: 1638 com ambos) [medido].
- Experimentos de §26.6 que NÃO recuperam o degrau baixo: reinício normal (fila 464), endpoints Running por campainha vazia, anel de eventos 1 do zero [medido]; D (xHCI completo), E (re-enumeração), F (Quantum religada) NÃO foram feitos.

### 1.3 O que o código faz no início [código]

`xhci.rs start()` (472–): doorbell do feedback (fila de 8 TDs a menos que o anel), depois enfileira CAP_FILL=240 TDs de captura e dá doorbell, e só depois, no primeiro `feed()` (564), o OUT (32 TDs de silêncio no tardio; 464 no normal) e seu doorbell. Todos com SIA=1 (começar no próximo microquadro possível). O IOC é 1 por TD no tardio (captura: `CAP_IOC_EVERY=1`), portanto o 1º evento de cada fluxo é o do TD 0. Nenhum ponto do código escolhe um microquadro nem o Frame ID; o xHC decide.

## 2. Hipóteses sobre onde entram os 125 µs

| H | afirma | sustenta | refuta | teste (mínimo) |
|---|---|---|---|---|
| H2 (dispositivo) | a Quantum sorteia, a cada início do fluxo, em que pacote do seu pipeline interno o OUT vira DAC e o ADC vira IN (fila interna de N pacotes, N variável) | degrau muda sem nenhuma variável do host mudar (medido, §1.2); degrau = 1 pacote (125 µs independentemente da taxa, §1.1) | uma variável do host que prediga o degrau | atraso controlado do início de um fluxo em relação ao outro (T2 abaixo) |
| H3 (xHC por endpoint) | o RP1 coloca o 1º transfer de cada endpoint em microquadros distintos escolhidos por ele (FIFO de saída de 3 pacotes HS, datasheet RP1) e o IN/OUT iniciais ficam separados por k mf que o host não vê | k seria o 'dEv' em microquadros; nos dados, dEv=0 na maioria e ainda degraus diferentes | degrau previsto pelo mf em que o 1º dado IN/OUT realmente trafega | gravar MFINDEX do 1º dado IN/OUT por início (R1b já dá a fase do IN) |
| H4 (nossa escrita no cursor tardio) | o clique cai k pacotes antes/depois do instante ideal porque `done` (por eventos) tem defasagem inicial diferente | `late_done`/pulos nos contadores variam com o degrau | nenhuma relação | cruzar `LATE_*` (AUDIO.md §22) com degrau no mesmo início |

[conclusão provisória] H2 é a explicação que concilia: os 39 reinícios têm o mesmo início do host no nível de microquadro e ainda assim 2–5 degraus de 1 pacote. Não está provada: H3 e H4 não foram testadas diretamente.

## 3. O que o patamar baixo representa (item 5 da ordem)

| leitura | situação |
|---|---|
| (a) fim de espera desnecessária na inicialização | **não demonstrado**; não há espera medida |
| (b) fila interna menor | **compatível** com H2 (fila de pacotes no dispositivo) |
| (c) mudança de fase das transferências | refutada ao nível de 1 mf pelos carimbos (§1.2); fase fina também sobreposta |
| (d) OUT no microquadro seguinte ao IN | **não afirmado nem refutado** por estes dados |
| (e) OUT no mesmo microquadro do IN | **não demonstrado**; o degrau de 125 µs no round trip não prova IN→DSP→OUT no mesmo mf |

## 4. Plano de teste mínimo proposto (nada montado)

| id | pergunta | experimento | Pi | muda driver? |
|---|---|---|---|---|
| T1 | os degraus são reproduzíveis e o boot importa (itens 1, 4 da ordem)? | usa o `rig inicios` existente (N=30 inícios por taxa, `settle=0`) em 3 boots, tabela Boot/Taxa/P50/P99/P99,9/Máx/Perdas/Degrau; todos os boots registrados, nenhum descartado; estabilidade: 1 execução de `soak` 10 min com 3 spins no degrau obtido | ~25 min por boot | não |
| T2 | o início do OUT em relação ao IN decide o degrau (H2 vs controle do host)? | flag opt-in só para experimento: atrasar a campainha do OUT por d ∈ {0, 62, 125, 250} µs depois da do IN (ou o inverso), N=14 por d e taxa. Se o degrau acompanha d (deslocamento determinístico), há alavanca de alinhamento; se continua sorteado, é do dispositivo | ~12 min | não no fluxo de regime; flag de experimento no start() (decisão do usuário) |
| T3 | separar reabertura de reinicialização (item 3) | só se T2 não explicar: reinício leve (feito) × reset de porta × xHCI completo; começar pelo menos invasivo | a definir | não |
| T4 | cruzar H3/H4 sem novo instrumento | análise do transport_h + traço (`traco`) já existente | 0 | não |

Ordem proposta: T4 (0 Pi) → T1 → T2. T3 só se necessário.

## 5. Respostas provisórias (relatório final no fim da etapa)

| Questão | Resposta | Evidência | Certeza |
|---|---|---|---|
| (1) Os patamares são reproduzíveis? | Existem degraus de 125 µs, 4–5 por taxa, sorteados; o conjunto de degraus é reproduzível, o degrau de cada abertura não | p3_boots (10 boots), transport_h (13 reinícios ×3 taxas) | alta (fato) |
| (2) A diferença é de 125 µs? | Sim, 125 µs (±1) por degrau nas três taxas | mesmos | alta |
| (3) Onde ocorre a espera adicional? | Não no início do host/xHC ao nível de 1 microquadro e fase; provável no dispositivo (H2) | §1.2 | média-baixa |
| (4) Depende do boot? | Sim, mas um reinício leve no mesmo boot também re-sorteia: depende do início do fluxo, não só do boot | p3 vs transport_h | alta |
| (5) A reabertura do fluxo basta? | Reabrir re-sorteia, não escolhe; basta só com tentativa e erro (rejeitado como objetivo) | transport_h | alta |
| (6) O patamar baixo é estável? | Dentro da execução sim (jitter 1–6 µs); estabilidade sob carga normal e longa NÃO re-medida nesta etapa (T1) | AUDIO.md §25–26, transport_h | média |
| (7) Dá para obter deterministicamente? | Ainda não: depende de T2 | — | — |
| (8) Qual a alteração mínima? | Só definível depois de T2 (alinhar início dos fluxos, se H2 for sensível ao atraso relativo); nenhuma proposta agora | — | — |
| (9) O benefício justifica? | Ganho observado até 250–500 µs (degrau mais alto → mais baixo já visto), 8–35% do round trip; justifica T4+T1+T2 (~40 min de Pi); decisão posterior | p3 | média |

---

# Atualização 2026-12-10 16:50: T1 (#0242), P0 (o 1036 µs é comparável?) e P1 (origem dos degraus)

Dados: `out\testes\20261210-163210\transport_i` (1 boot; 60 inícios, 20 por taxa, todos registrados; soak de 10 min a 192 kHz). Fonte: arquivos do #0242 e leitura de `rig.rs`/`xhci.rs`/`usb_audio.rs` (0 Pi novo).

## P0: o soak (1036 µs) e os inícios medem a mesma coisa?

| Item | Inícios (`medir_inicio`) | Soak (`soak`) | Igual? | Evidência |
|---|---|---|---|---|
| Motor de medida | clique alinhado ao microquadro, thread de áudio (núcleo 3), `audio_soak_ctl(7,1)` | idem (`alinhar` padrão) | sim | rig.rs:6044-6053, 5663 |
| Definição de round trip | escrita do clique → 1º cruzamento do limiar, `p50` da op 3 | idem | sim | mesma op 3 |
| Limiar | 60000 (-42,9 dBFS) | 60000 (-42,9 dBFS) | sim | rig.rs:6050, resultado do soak |
| Período do clique | 200 ms | 200 ms (pré-verificação 100 ms, 6 s) | sim (medida) | rig.rs:6052, 5772 |
| Modo e adiantamento | `audio_latency(125 \| LATE)` | `audio_latency(125 \| LATE)` | **sim** (corrige minha mensagem das 16:36) | rig.rs:6048, soak: "TARDIA (adiantamento 125 us)" |
| Caminho físico | Quantum usb0 xHCI0 porta 2, mesmo cabo | idem | sim | topologia nos dois resultado.txt |
| Fila de saída | 32 TDs (inícios 2-20), 464 (início 1) | "adiantamento 32 pacotes" | sim | inicios.txt, audio-info.txt |
| Carga | `carga=off` (sem spins) | 3 spins | **não** | taxa.sh; rig.rs:5756 |
| Como o fluxo chega ao teste | reinício leve entre inícios (modo tardio mantido) | processo novo: `owner_gone` volta ao normal, o soak liga o tardio ao vivo, **sem reiniciar o fluxo** | **não** | usb_audio.rs:903-909, rig.rs:5668-5669 |
| Duração / amostras | 10 s, ~50 cliques | 600 s, 3001 cliques | não | |
| Nível do clique | não registrado por início | pico 414897 (pré-verif.), mínimo 129291 (-36,2 dBFS), margem 6,6-16,8 dB sobre o limiar | desconhecido nos inícios | soak/resultado.txt |
| Rótulos do `rig inicios` | texto fixo "carga 3 spins" e "10 s de contínuo" mesmo com `carga=off`/`cont=off` | n/a | só rótulo | rig.rs:6126; os dados de contínuo do início 1 existem e concordam com o clique |

Conclusão P0 (do que li): método, motor, limiar, definição e caminho físico são os mesmos; **as diferenças são a carga, a entrada do soak (sem reinício) e a duração**. Portanto o 1036 µs não é artefato óbvio de método, e também não está provado comparável (o nível do clique nos inícios não foi registrado). **Não assumo 4 patamares (1036/1161/1286/1411) a 192 kHz**: o 1036 tem 1 observação (1 soak, 10 minutos estáveis); os outros três têm 20 inícios.

Outro fato do soak, sem interpretação: `fila minima do tardio` foi 15 pacotes antes da pré-verificação e **0 pacotes** no fim dos 10 min (contador `LATE_MIN_DEPTH`, xhci.rs:596: menor `pushed - done` visto a cada volta da thread antes de reabastecer). Erros 0, underruns 0. É profundidade da fila do host, não prova nada sobre o degrau; só mostra que a fila OUT do modo tardio varia entre rodadas.

## P1: origem dos degraus (carimbos do #0242; analisador `scripts/transport_fase_fina.py`)

Medido (mediana [mín..máx], µs; início 1 de cada taxa à parte, porque nasce em modo normal com 464 TDs):

| Taxa | N inícios 2-20 | Degraus (µs) | OUT−IN doorbell | 1º evento OUT−IN | Fase do doorbell IN no microquadro | Faixas se separam por degrau? |
|---|---|---|---|---|---|---|
| 48 kHz | 19 | 1640 ×18, 1766 ×1 | 7,2 [7,1..7,3] | 7,0 [6,9..7,4] | 3,9..104,2 (ambos degraus) | não |
| 96 kHz | 19 | 1272 ×9, 1397 ×10, (1522 só no início 1) | 8,2 [8,1..8,6] | 11,7 [11,4..12,1] | 0,0..129,0 | não |
| 192 kHz | 19 | 1161 ×6, 1286 ×11, 1411 ×2 | 10,4 [10,4..10,7] | 20,6 [20,3..21,2] | 7,3..123,6 | não |

- Início 1 (normal, doorbell OUT 88/103/140 µs depois do IN, 1º evento OUT 233/371/682 µs depois): caiu em 1640, 1522 e 1286, níveis que os inícios leves também alcançam. Uma observação por taxa: diferença de 1 microquadro no doorbell OUT não separa degrau.
- Feedback (fb_db−cap_db) idêntico em todos os inícios: −16,0 a −16,4 µs.
- Dentro de cada início, p50→p99 varia 1-5 µs (uma exceção: 48 kHz início 1, p99 1766 com p50 1640).
- Resultado do T4 anterior (resíduo do MFINDEX mod 2/4/8) segue valendo: sem relação com o degrau.

Medido / inferido / desconhecido:

| Categoria | Conteúdo |
|---|---|
| Medido | degraus de 125 µs idênticos em 3 taxas; distribuição por taxa acima; intervalos do host no início iguais entre degraus (acima); estabilidade dentro de cada início e do soak de 10 min (jitter 2-6 µs, 0 perdas, 0 underruns); 1036 = 1161 − 125 exatamente |
| Inferido (hipótese) | H2: o degrau é decidido fora dos carimbos do host (pipeline interno do dispositivo ou fase de uma etapa que não carimbamos), sorteado a cada início. H4: o nível depende de uma variável do host não carimbada (por exemplo posição do cursor de escrita do tardio). H5 (nova, do P0): o degrau depende do **caminho de entrada** (reinício leve x entrada ao vivo do soak), e o 1036 é isso, não um novo sorteio |
| Desconhecido | por que o soak ficou 125 µs abaixo; o nível do clique nos inícios; se a Quantum ou o host decide (os carimbos disponíveis não separam); se o IN e o OUT ocupam o mesmo microquadro (−125 µs não prova isso) |

Não atribuo à Quantum: o que os carimbos mostram é que **os intervalos do host no início são iguais entre degraus**, o que sustenta H2 mas só por exclusão; H4/H5 são variáveis do host que ainda não foram carimbadas.

## As 9 questões (estado em 16:50)

| Questão | Resposta | Evidência | Certeza |
|---|---|---|---|
| 1. O 1036 é comparável ao T1? | Mesmo motor, limiar, definição, modo/adiantamento e porta; difere em carga, entrada sem reinício e duração | tabela P0, rig.rs | média-alta no método; nível do clique nos inícios desconhecido |
| 2. Há 4 patamares a 192 kHz? | 3 medidos em 20 inícios (1161/1286/1411) + 1 observação isolada (1036) em outra condição | T1 | 3 patamares: alta; o 4º: baixa (n=1) |
| 3. O que determina cada patamar? | Não determinado. O host no início é igual entre degraus | P1 | alta de que não é o doorbell/1º evento; sem causa |
| 4. Correlação com carimbos de fase? | Nenhuma nas 8 variáveis (3 intervalos, fase no microquadro, mod do MFINDEX); início 1 (+1 microquadro) não separa | P1 + T4 | média (carimbos coletados só no início) |
| 5. Host ou Quantum? | Indeterminado; sem evidência para atribuir à Quantum, e H4/H5 (host) ainda abertas | P1 | baixa |
| 6. Dá para controlar o patamar inferior? | Sem fator controlável demonstrado. Candidatos: H5 (como o fluxo chega ao teste) e carga | só leitura de código | baixa |
| 7. Menor alteração necessária? | Nenhuma ainda; reinícios até acertar está proibido | diretiva | n/a |
| 8. Preservar sob carga real? | 10 min com 3 spins a 192 kHz: 0 perdas/underruns, p50 1036, p99,9 1038, max 1041; carga incremental (NAM etc.) ainda não medida | soak #0242 | alta no soak; sem dado para cadeia |
| 9. Menor próximo experimento? | `transport_j` (commit 425c91b), ver abaixo | | |

## Por que os dados existentes não decidem, e o próximo experimento mínimo

Os dados existentes variam três coisas ao mesmo tempo entre o soak e os inícios (carga, entrada sem reinício, duração) e há uma única observação do 1036. Não há carimbos de fase do soak (ele não reinicia o fluxo, então não há "início" carimbado).

**transport_j** (já pronto, `sdcard/planos/transport_j.txt`, ~20 min, limite 4800 s, 192 kHz, 1 boot, nada descartado, nenhum código novo):
A) 20 inícios sem carga (controle: o mesmo boot repete 1161/1286/1411?); B) 3 soaks de 1 min na entrada do T1; C) 20 inícios com carga; D) 2 soaks de 1 min.

| Hipótese | Sustenta | Refuta |
|---|---|---|
| H1: a carga muda o degrau | C num degrau abaixo de A | A e C com a mesma distribuição |
| H2: degrau 1036 raro, sorteio do dispositivo | 1036 volta em algum início/soak sem relação com a carga | 1036 nunca aparece em 40 inícios + 5 soaks |
| H5: a entrada do soak (sem reinício) escolhe o degrau | os 5 soaks dão 1036 e os inícios nunca | os soaks variam entre si |

Critério de encerramento: se os 5 soaks derem o mesmo nível e ele diferir dos inícios, a causa fica em "como o fluxo chega ao teste" (candidata a variável de host a carimbar, e sem reinício há determinismo por construção); se variarem, H2; se A≠C, H1. Qualquer decisão sobre o driver fica para depois do resultado e da decisão do usuário.

---

# Atualização 2026-12-10 17:45: transport_j (#0243), o 1036 µs do soak longo

Dados: `out\testes\20261210-172715\transport_j` (OK 3/3; 1 boot; 192 kHz; adiantamento 125 µs tardio; Quantum usb0 porta 2; todos os inícios e soaks registrados). A pasta não segue o layout `t<hz>/i` do analisador; os valores abaixo vêm de `transport_fase_fina.le()` sobre `A_off` e `C_on`, e do `soak_total` de cada soak curto.

## Medido

| Bloco | N | Níveis p50 (µs), em ordem | Contagem | Perdas | p99−p50 máx |
|---|---|---|---|---|---|
| A: 20 inícios, sem carga (controle) | 20 | 1286 1411 1286 1286 1161 1286 1286 1411 1286 1161 1286 1286 1161 1161 1161 1161 1286 1161 1161 1161 | 1161 ×9, 1286 ×9, 1411 ×2 | 0 | 8 µs |
| B: soaks de 1 min (entrada do T1), sem reinício entre eles | 3 | 1161, 1161, 1161 | 1161 ×3 | 0 | 5 µs |
| C: 20 inícios, 3 spins | 20 | 1411 1161 1286 1286 1286 1286 1286 1411 1161 1286 1161 1286 1286 1161 1286 1161 1161 1286 1286 1161 | 1161 ×7, 1286 ×11, 1411 ×2 | 0 | 2 µs |
| D: soaks de 1 min, sem reinício entre eles | 2 | 1286, 1411 | | 0 | 2 µs |

Intervalos do host nos inícios 2-20 (A e C): OUT−IN doorbell 10,4 [10,4..10,7] µs; 1º evento OUT−IN 20,7 [20,3..21,2] µs, iguais nos dois blocos (e iguais ao T1).

Totais a 192 kHz com adiantamento 125 µs e inícios leves: T1 + A + C = 60 inícios: 1161 ×22, 1286 ×32, 1411 ×6, **nenhum em 1036**. Soaks: 1036 (10 min, T1), 1161 ×3, 1286, 1411.

Soak de 10 min do T1: p50 1036 em **cada um dos 10 minutos** (m01..m10), de modo que o nível já estava fixo no 1º minuto; não há evolução com a duração nem com o minuto.

## Hipóteses após os dados

| Hipótese | Resultado | Por quê |
|---|---|---|
| H1: a carga (3 spins) muda o degrau | **sem sustentação** neste boot (N=20 vs 20) | A e C: 9/9/2 vs 7/11/2; mesmos 3 degraus, mesmas faixas de host; teste de proporção não separa. Refutaria com mais boots se aparecesse diferença; não refuta em outros boots |
| H2: sorteio do dispositivo por início, com degraus raros (1036) | **segue aberta** | Os degraus mudam entre inícios sem variável do host; o 1036 não voltou em 60 inícios + 5 soaks (fica <~2% por observação se existir; não provado) |
| H5: a entrada do soak decide o degrau | **não sustentada como "o soak sempre cai num degrau próprio"**: B deu 1161 (igual ao último início de A, 1161), mas D1 = 1286 com o último início de C em 1161 e D2 = 1411 depois de D1 = 1286, sem reinício explícito entre eles | Há **mudança de degrau entre soaks consecutivos** (D1→D2) em que o código do soak não reinicia o fluxo. Fato novo; não explicado. Hipótese H6: a mudança normal→tardio ao vivo (a cada soak: `owner_gone` volta ao normal, o soak liga o tardio) re-sorteia ou re-fase o degrau como um novo início. Sustenta: D1/D2 e D1≠último de C; refuta: B1=B2=B3=1161 (3 iguais) e coincidir com o último de A |

## Resposta direta

1. O 1036 µs do soak de 10 min **não é reprodutível** com estes dados: não apareceu em 40 inícios novos nem em 5 soaks novos, e apareceu uma vez em 1 soak.
2. A duração e o minuto **não explicam**: o 1036 já estava no minuto 1. A entrada do soak (sem reinício) pode mudar o degrau (D1→D2), mas esse mecanismo só gerou 1161/1286/1411.
3. Candidatos remanescentes: H2 (degrau raro do dispositivo) e H6 (a troca de modo ao vivo re-sorteia). Nenhum fator controlável demonstrado; P2 fica fechado.

## As 9 questões (estado em 17:45)

| Questão | Resposta | Evidência | Certeza |
|---|---|---|---|
| 1. O 1036 é comparável ao T1? | Método igual; diferenças: carga, entrada sem reinício, duração. A carga não muda a distribuição; o nível não evolui no tempo | tabela P0 + A×C + 10 minutos idênticos | média-alta |
| 2. Há 4 patamares a 192 kHz? | 3 patamares robustos (1161/1286/1411: 60 inícios + 5 soaks); 1036 visto 1 vez | 22/32/6 de 60 | 3: alta; 1036: baixa (n=1, não reproduzido) |
| 3. O que determina cada patamar? | Não determinado | intervalos do host iguais entre degraus (A, C, T1) | alta de que não é doorbell/1º evento; sem causa |
| 4. Correlação com carimbos de fase? | Nenhuma nas 8 variáveis | P1 + T4 + A/C | média (carimbos só no início) |
| 5. Host ou Quantum? | Indeterminado; sem atribuição à Quantum | | baixa |
| 6. Dá para controlar o patamar inferior? | Nenhum fator controlável demonstrado (nem carga nem duração nem entrada) | A=C; D1→D2 | média-baixa |
| 7. Menor alteração necessária? | Nenhuma justificada | | n/a |
| 8. Preservar sob carga real? | Soak 10 min a 192 kHz e 5 soaks de 1 min: 0 perdas/underruns, jitter 2-6 µs; 20 inícios com 3 spins: 0 perdas; cadeia ainda não medida | #0242, #0243 | alta (cadeia vazia) |
| 9. Próximo experimento mínimo? | Só se o usuário quiser o fator "mudança de modo ao vivo" (H6): carimbar o início do soak (um `rig` que registre os carimbos de fase também na entrada do soak, sem tocar no driver) e repetir D (soaks de 1 min) N≥10 com o nível medido antes e depois; ~15 min. Sem pacote agora | | |
