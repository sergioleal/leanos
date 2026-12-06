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
