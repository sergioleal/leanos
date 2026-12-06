# Latência: há um componente de 32 amostras? (hipóteses, 2026-12-06)

**Conclusão primeiro:** no código do LeanOS não há buffer de áudio com profundidade de 32 amostras (quadros). Toda
profundidade do caminho host (anel OUT/IN, lead, modo tardio, IOC, captura) é contada em pacotes de 125 µs, ou seja, é
um tempo fixo que não muda com a taxa. A detecção do clique mede no relógio arquitetural, não por índice de amostra. Por
isso a hipótese mais forte para um termo proporcional a 1/fs é o dispositivo (filtros do conversor da Quantum). Isso é
hipótese; quem decide é o 96 kHz.

## Dados (medidos)

| taxa | pacote | config escolhida | cadeia p50 (µs) | cadeia p99 (µs) | validação camada 3 |
|---|---|---|---|---|---|
| 192 kHz | #0200 | S2 | 1375..1500 | 1501 | FALHOU (1 passo em 1250) |
| 48 kHz | #0201 | S1 N=1mf guarda 0 | 1875..1999 | 2000 | OK |

As faixas de p50 são o mín..máx das 5 aberturas da confirmação. N por abertura e config completa estão nos relatórios dos pacotes.

## Modelo (aritmética com 2 pontos, não ajuste)

latência = a + n/fs. Diferença entre 48 e 192 kHz: n × (1/48000 − 1/192000) = n × 15,625 µs.

- Pelo centro das faixas (~500 µs): n ≈ 32 amostras; a ≈ 1210..1330 µs.
- Pelas pontas das faixas (375..624 µs): n entre 24 e 40. Com 2 pontos e patamares de 125 µs, "32" não é exato.
- **Previsão para 96 kHz:** p50 ≈ a + 32/96000 = a + 333 µs ≈ **1540..1670 µs**.

## Varredura do código (constantes com 32 e profundidades do caminho)

| arquivo:linha | constante | unidade | entra em n/fs? |
|---|---|---|---|
| src/drivers/xhci.rs:275 | AUDIO_OUT_RING 512 TRBs (64 ms) | pacotes | não (tempo fixo) |
| src/drivers/xhci.rs:278 | AUDIO_LEAD_MAX 464 | pacotes | não |
| src/drivers/xhci.rs:283 | LATE_DEPTH 32 (fila de silêncio do modo tardio) | **pacotes**, não amostras | não |
| src/drivers/xhci.rs:321 | OUT_IOC_EVERY 32 | pacotes (interrupção a cada 4 ms) | não |
| src/drivers/xhci.rs:322 | FB_IOC_EVERY 8 | pacotes | não |
| src/drivers/xhci.rs:323 | AUDIO_CAP_RING 256 (32 ms), CAP_FILL 240 | pacotes | não |
| src/drivers/xhci.rs:1600 | `per_packet <= 32` | amostras por pacote (teto de taxa, 256 kHz) | não: é limite, não fila |
| src/drivers/usb_audio.rs:792 | `lead_packets_for`: lead_us/125 | pacotes | não |
| src/drivers/audio_soak.rs:188/192 | TOPN 32, BIGN 16 | contagem de cliques no relatório | não |
| src/drivers/audio_soak.rs:578-585 | detecção: 1º quadro com \|v\| > 60 000 (−43 dBFS); latência = contador no instante da leitura − t0 | relógio (µs) | não por índice; a leitura é por pacote |
| src/rigk.rs:37 | THRESHOLD 60 000 | nível | ver H2 |
| user/src/bin/rig.rs:614 | clique de 48 quadros | quadros (duração do clique, não atraso) | não (a borda de subida é o que conta) |

Descritores UAC2: o driver não lê `bLockDelay` nem atraso de conversor; nenhum campo de atraso entra na conta.

## Hipóteses

**H1: atraso fixo em amostras no dispositivo** (filtros de decimação do ADC + interpolação do DAC da Quantum, ou FIFO
interna em quadros).
- Sustenta: o código do host não tem profundidade em amostras; filtros de fase linear têm atraso de grupo em amostras.
- Refutaria: 96 kHz fora de ~1540..1670 µs; ou o termo não escalar com 1/fs (ex.: 96 kHz igual a 192 kHz).
- Teste: o p50 do 96 kHz (próximo pacote). Com 3 taxas, ajustar a + n/fs e ver o resíduo (< 1 patamar de 125 µs).

**H2: artefato da medida** (a borda do clique filtrada pelo conversor cruza o limiar de −43 dBFS alguns quadros antes
ou depois; o pré-eco de filtro de fase linear também é em amostras).
- Sustenta: limiar fixo em nível, borda filtrada em amostras.
- Refutaria: o tempo de subida (quadros entre o 1º acima do limiar e o pico) muito menor que 32 quadros nas duas taxas.
- Teste: nos dados já gravados, quadros entre detecção e pico por taxa (sem build; se o log não tiver, vira instrumento).
  H2 mexe em poucos quadros; sozinha não explica ~500 µs.

**H3: buffer do host em quadros** (alguma fila da cadeia ou do rig contada em amostras).
- Sustenta: nada encontrado na varredura acima.
- Refutaria: já refutada no código do kernel; falta só o bloco do rig no modo escolhido (S2 vs S1 N=1).
- Teste: comparar a mesma config (mesmo modo, N, guarda) nas 3 taxas.

**H4: a diferença vem da configuração, não da taxa** (192 kHz escolheu S2, 48 kHz escolheu S1 N=1mf guarda 0).
- Sustenta: as configs diferem; o modelo a + n/fs supõe o mesmo a.
- Refutaria: a mesma config nas duas taxas mostrar a mesma diferença de ~500 µs.
- Teste: o piso (fase 1, mesma config em todas as taxas) do #0200, #0201 e 96 kHz; esse é o par justo para o ajuste.

## O que decide

1. p50 do piso, na mesma config, a 96 kHz: dentro de 1540..1670 µs sustenta H1 (+H2 pequena); fora disso refuta o modelo.
2. Ajuste com 3 pontos (Player, quando o 96 kHz chegar): n e a com resíduo, por config.

## Mesma config nas duas taxas (dados já colhidos, 2026-12-06)

Cada busca do autoconf já mede S2 e S1 N=1mf (guarda 0) na mesma taxa: piso (carga 0), fronteiras e 5 aberturas na carga de
operação. Então o par justo da H4 já existe para 48 e 192 kHz. Fontes: #0200 (192 kHz, os\out\testes\ultimo\autoconf\real) e
#0201 (48 kHz, os-pkgteste\out\testes\ultimo\autoconf\real), relatório e resumo de cada um.

| medida | config | 192 kHz | 48 kHz | Δ (µs) | n = Δ/15,625 µs |
|---|---|---|---|---|---|
| piso p50 (carga 0) | S2 | 1500 | 1749 | 249 | ≈16 |
| piso p50 (carga 0) | S1 N=1 | 1624 | 1750 | 126 | ≈8 |
| p50 mediana das 5 aberturas (carga de operação) | S2 | 1375 | 1874 | ≈500 | ≈32 |
| p50 mediana das 5 aberturas (carga de operação) | S1 N=1 | 1499 | 1875 | ≈376 | ≈24 |
| p99 agrupado (≈2200 cliques, carga de operação) | S2 | 1501 | 2000 | 499 | ≈32 |
| p99 agrupado (≈2200 cliques, carga de operação) | S1 N=1 | 1625 | 2000 | 375 | ≈24 |

Cargas de operação: S2 114,95 (192) e 116,75 (48) µs/mf. S1 71,85 (192) e 116,75 (48) µs/mf, ou seja, cargas diferentes.
Tudo em patamares de 125 µs (resolução de n ≈ ±8 amostras com 2 taxas).

**Correção do que escrevi acima:** "n ≈ 32" só aparece com S2 na carga de operação. No piso (carga 0) e no S1, n fica entre 8 e
24. Hipóteses:
- H4' (o termo em 1/fs depende da carga e do modo, não só do conversor): sustenta = piso com n 8–16 e carga de operação com n 24–32.
  Refutaria = 96 kHz com o mesmo n no piso e na carga. Teste = piso e carga de operação por config a 96 kHz (#0202).
- H1 continua possível com n pequeno (8–16 amostras no conversor) mais um termo da carga.
- Previsões a 96 kHz ficam por medida e por config: S2 piso ≈ 1500 + n·(1/96k − 1/192k) = 1500 + 5,2·n µs, ou seja 1583 µs
  (n=16) ou 1667 µs (n=32). Um patamar de diferença: só o 3º ponto e o 2º boot decidem.

## 96 kHz chegou (#0202, colheita 20261206-084913), ajuste com 3 pontos (2026-12-06 08:59)

**Conclusão primeiro:** o modelo a + n/fs cabe nos 3 pontos com resíduo de no máximo 1 patamar (≤ 134 µs) em toda medida. Mas
o n não é constante: fica em ≈15 amostras no piso de S2 (o ajuste mais limpo, resíduos ≤ 26 µs) e entre 22 e 31 na carga de
operação. O "n = 32 fixo do conversor" (H1 pura) não se sustenta. A dispersão entre chamadas a 96 kHz é de 3 patamares
(1500..1750), maior que o efeito da taxa entre taxas vizinhas. Previsões: p50 de 1540..1670 µs ACERTOU no piso S2 (1624) e na
mediana das aberturas S2 (1625); ERROU nas reservadas (1500 µs nas 6) e no p99 (agrupado 1875, previsto 1667).

Dados (µs; carga de operação 114,9–116,7 µs/mf, menos S1 a 192 kHz em 71,8):

| medida | 192 kHz | 96 kHz | 48 kHz | n (amostras) | a (µs) | resíduos (µs) |
|---|---|---|---|---|---|---|
| S2 piso p50 | 1500 | 1624 | 1749 | 15,4 | 1438 | −18, +26, −9 |
| S1 piso p50 | 1624 | 1500 | 1750 | 10,3 | 1499 | +71, −107, +36 |
| S2 p50 mediana das 5 aberturas | 1375 | 1625 | 1874 | 30,8 | 1250 | −36, +54, −18 |
| S1 p50 mediana das 5 aberturas | 1499 | 1750 | 1875 | 22,3 | 1436 | −54, +81, −27 |
| S2 p99 mediana por abertura | 1501 | 1750 | 1876 | 22,3 | 1438 | −53, +80, −27 |
| S1 p99 mediana por abertura | 1501 | 1750 | 2000 | 30,8 | 1376 | −35, +53, −18 |
| S2 p99 agrupado | 1501 | 1875 | 2000 | 29,1 | 1438 | −89, +134, −44 |
| reservadas p50 (config escolhida: S2, S2, S1) | 1500 | 1500 | 1876 | 25,8 | 1312 | +54, −81, +27 |

Ajuste por mínimos quadrados em x = 1/fs (µs por amostra: 5,21; 10,42; 20,83). Com 3 pontos e 2 parâmetros sobra 1 grau
de liberdade, e todo valor é quantizado em patamares de 125 µs.

O "abertura" do #0202 também não reabre o USB: 0 reinícios em 26 chamadas, e o round trip direto do assentar espalhou em 5
patamares (1147, 1272, 1397, 1522, 1647 µs).

Hipóteses:
- **H1 (atraso fixo do conversor, n ≈ 32):** não se sustenta como única causa.
  - Refuta: n = 15 no piso S2 e n = 10 no S1, com o mesmo aparelho.
  - Continua possível: H1 com n ≈ 10–16 (o termo comum ao piso) mais um termo que depende da carga.
  - Teste: a varredura dá o piso (carga 0) por chamada nas 3 taxas, com N = 20 por config. n da carga 0 com IC.
- **H4 (diferença da config, não da taxa):** sustentada como ruído, não como efeito fixo.
  - Sustenta: a ordem S1/S2 no piso se inverte entre as taxas (192: S2 < S1; 96: S1 < S2; 48: empate).
  - Teste: pareado S1−S2 na mesma chamada (varredura).
- **H4' (o termo em 1/fs depende da carga):** sustentada com N pequeno.
  - Sustenta: S2 n ≈ 15 no piso e ≈ 31 na carga de operação.
  - Refutaria: n igual nas cargas 0 / 62,5 / 110 da varredura.
  - Teste: n por carga na varredura.
- **H-g (patamar sorteado ao rearmar o modo tardio, por chamada):** reforçada.
  - Sustenta: 3 taxas, 72 chamadas, 0 a 1 reinício por chamada, e o direto variando 4–5 patamares dentro da mesma abertura USB.
  - Teste: componentes reabertura × chamada na varredura (com o direto por chamada).
- **Ajuste da varredura:** o aberturas.csv/aberturas.txt passa a levar `direto_p50_us`, o round trip direto por chamada, para
  separar o patamar do caminho USB do patamar da cadeia. O resto do desenho fica.

### p99 entre taxas: o que é quantização e o que não é (2026-12-06 09:03, pedido da gestora 09:00)

O p99 agrupado de S2 caiu 125 µs de 48 para 96 kHz, 374 µs de 96 para 192 kHz e 499 µs de 48 para 192 kHz. São ≈ 1, 3 e
4 patamares de 125 µs. Diferenças em múltiplos de 125 µs são esperadas pelo método: todo valor cai num patamar, e cada
ponta erra até 1 patamar. O modelo de 32 amostras prevê ganhos de 333, 167 e 500 µs.

- **Pode ser só quantização:**
  - o ganho de 48 para 192 kHz, 499 µs medido contra 500 µs do modelo;
  - o p99 mediano por abertura a 96 kHz, 1750 µs. É o patamar logo acima dos 1667 µs do modelo.
- **Não é só quantização:**
  - O p99 agrupado a 96 kHz ficou em 1875 µs, 208 µs acima do modelo (1667 µs). O patamar alcançável mais próximo, 1750
    µs, já cobre o arredondamento; o 1875 é 1 patamar além dele.
    - H-a (o agrupado é a pior abertura) explica isso. Teste: p99 por chamada na varredura.
  - A divisão do ganho entre as taxas ficou invertida. O modelo põe mais ganho em 48→96 (333 µs) que em 96→192 (167 µs);
    a medida deu 125 e 374 µs. A causa é o mesmo excesso do 96 kHz.
  - A dispersão entre chamadas na mesma taxa (3 patamares a 96 kHz, de 1500 a 1750 µs) tem a mesma ordem do efeito da taxa.
    - H-g diz que isso é um estado sorteado por chamada, não arredondamento. Teste: o componente chamada × reabertura na
      varredura.
