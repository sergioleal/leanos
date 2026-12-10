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
