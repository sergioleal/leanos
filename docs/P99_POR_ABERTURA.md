# p99 por abertura (#0200 a 192 kHz, #0201 a 48 kHz), 2026-12-06

**Conclusão primeiro:** H-a sustentada em 3 de 4 combinações taxa × config. Nessas três, o p99 agrupado é o p99 da pior abertura,
1 patamar (125 µs) acima da abertura mediana. A exceção é S2 a 192 kHz: as 5 aberturas da confirmação ficaram no mesmo patamar,
mas as 2 reservadas ficaram 1 patamar acima. Pela abertura mediana, a escolha a 48 kHz se inverte: S2 fica 1 patamar abaixo
de S1 (1876 contra 2000 µs). O agrupado tinha empatado em 2000 e o desempate escolheu S1. Isso é hipótese, não confirmação:
são 5 aberturas e 1 boot por taxa.

Pré-registro (gestora 08:02): o veredito da varredura de aberturas usa a abertura e o boot como unidade, não o clique.

## Método

- Fonte: cliques brutos do autoconf, `m<NN>/cliques_*.txt`, coluna 2 = cadeia em µs, sem o passo de aquecimento.
  - Por abertura: 3 passos de 30 s, cerca de 441 cliques.
  - Medidas "confirma ... abertura k" (fase 4) e "validacao 3: abertura reservada k".
- Percentil: posto mais próximo, ceil(n·p), igual ao rig e ao autoconf. O patamar é o p99 arredondado a 125 µs.
- Conferência: o p50 de cada arquivo de passo bate com o `cenarios.csv` em todos os passos usados.
- Pastas usadas:
  - #0200: `os\out\testes\20261205-185735\autoconf\real`;
  - #0201: `os-pkgteste\out\testes\ultimo\autoconf\real`.
- **Aviso:** `os\out\testes\ultimo\autoconf\real` está MISTURADA. O m09/l.txt diz 116,75 µs/mf (carga do 48 kHz), e 4 arquivos de
  cliques do m09/m10 não batem com o cenarios.csv daquela pasta. Não use essa cópia para o #0200. Causa (Lab, medido 08:18): o testes-colher.ps1 espelha em ultimo com robocopy /MIR, que pula arquivo de mesmo tamanho e data (o mtime do cartão é fixo); 43 arquivos de colheitas anteriores ficaram. Use sempre a pasta datada.
- Script: `scripts/p99_por_abertura.py <rótulo> <pasta> [...]`. Ele imprime a tabela e a conferência.

## Tabela (gerada pelo script)

| taxa/pacote | config | abertura | carga (us/mf) | N cliques | p50 (us) | p99 (us) | max (us) | patamar do p99 (us) |
|---|---|---|---|---|---|---|---|---|
| 192k #0200 | S2 (bloco variavel) | confirma 1 | 114.90 | 441 | 1375 | 1500 | 1501 | 1500 |
| 192k #0200 | S2 (bloco variavel) | confirma 2 | 114.90 | 441 | 1375 | 1501 | 1501 | 1500 |
| 192k #0200 | S2 (bloco variavel) | confirma 3 | 114.90 | 441 | 1499 | 1501 | 1501 | 1500 |
| 192k #0200 | S2 (bloco variavel) | confirma 4 | 114.90 | 441 | 1375 | 1501 | 1501 | 1500 |
| 192k #0200 | S2 (bloco variavel) | confirma 5 | 114.90 | 441 | 1375 | 1501 | 1501 | 1500 |
| 192k #0200 | S1 N=1mf | confirma 1 | 71.80 | 441 | 1374 | 1376 | 1376 | 1375 |
| 192k #0200 | S1 N=1mf | confirma 2 | 71.80 | 416 | 1499 | 1625 | 1626 | 1625 |
| 192k #0200 | S1 N=1mf | confirma 3 | 71.80 | 441 | 1500 | 1501 | 1625 | 1500 |
| 192k #0200 | S1 N=1mf | confirma 4 | 71.80 | 441 | 1375 | 1501 | 1501 | 1500 |
| 192k #0200 | S1 N=1mf | confirma 5 | 71.80 | 441 | 1499 | 1501 | 1502 | 1500 |
| 192k #0200 | s2 (reservada) | reservada reservada 1 | 114.90 | 441 | 1499 | 1625 | 1625 | 1625 |
| 192k #0200 | s2 (reservada) | reservada reservada 2 | 114.90 | 441 | 1500 | 1626 | 1627 | 1625 |
| 48k #0201 | S2 (bloco variavel) | confirma 1 | 116.70 | 441 | 1875 | 2000 | 2000 | 2000 |
| 48k #0201 | S2 (bloco variavel) | confirma 2 | 116.70 | 441 | 1874 | 1876 | 1876 | 1875 |
| 48k #0201 | S2 (bloco variavel) | confirma 3 | 116.70 | 441 | 1874 | 1876 | 1876 | 1875 |
| 48k #0201 | S2 (bloco variavel) | confirma 4 | 116.70 | 441 | 1750 | 1875 | 1876 | 1875 |
| 48k #0201 | S2 (bloco variavel) | confirma 5 | 116.70 | 441 | 1750 | 1875 | 1876 | 1875 |
| 48k #0201 | S1 N=1mf | confirma 1 | 116.70 | 441 | 1875 | 2000 | 2001 | 2000 |
| 48k #0201 | S1 N=1mf | confirma 2 | 116.70 | 441 | 1999 | 2000 | 2000 | 2000 |
| 48k #0201 | S1 N=1mf | confirma 3 | 116.70 | 441 | 1874 | 1875 | 1876 | 1875 |
| 48k #0201 | S1 N=1mf | confirma 4 | 116.70 | 441 | 1875 | 2000 | 2000 | 2000 |
| 48k #0201 | S1 N=1mf | confirma 5 | 116.70 | 441 | 1875 | 2000 | 2001 | 2000 |
| 48k #0201 | s1n1 (reservada) | reservada reservada 1 | 116.70 | 441 | 1876 | 2000 | 2001 | 2000 |
| 48k #0201 | s1n1 (reservada) | reservada reservada 2 | 116.70 | 441 | 1875 | 2000 | 2002 | 2000 |

- 192k #0200 s2 confirma: 5 aberturas; p99 por abertura min..mediana..max 1500..1501..1501 us; p99 agrupado 1501 us (N=2205)
- 192k #0200 s1n1 confirma: 5 aberturas; p99 por abertura min..mediana..max 1376..1501..1625 us; p99 agrupado 1625 us (N=2180)
- 192k #0200 s2 reservada: 2 aberturas; p99 por abertura min..mediana..max 1625..1626..1626 us; p99 agrupado 1625 us (N=882)
- 48k #0201 s2 confirma: 5 aberturas; p99 por abertura min..mediana..max 1875..1876..2000 us; p99 agrupado 2000 us (N=2205)
- 48k #0201 s1n1 confirma: 5 aberturas; p99 por abertura min..mediana..max 1875..2000..2000 us; p99 agrupado 2000 us (N=2205)
- 48k #0201 s1n1 reservada: 2 aberturas; p99 por abertura min..mediana..max 2000..2000..2000 us; p99 agrupado 2000 us (N=882)

conferencia arquivo x cenarios.csv (p50 por passo): OK em todos os passos

## Leitura (dados acima; interpretação como hipótese)

| taxa | config | p99 por abertura (confirmação) | mediana | agrupado | reservadas |
|---|---|---|---|---|---|
| 192 kHz | S2 | 1500, 1501, 1501, 1501, 1501 | 1501 | 1501 | 1625, 1626 |
| 192 kHz | S1 N=1 (carga 71,8) | 1376, 1625, 1501, 1501, 1501 | 1501 | 1625 | — |
| 48 kHz | S2 | 2000, 1876, 1876, 1875, 1875 | 1876 | 2000 | — |
| 48 kHz | S1 N=1 | 2000, 2000, 1875, 2000, 2000 | 2000 | 2000 | 2000, 2000 |

- **H-a (o agrupado = o pior patamar de alguma abertura).**
  - Sustenta: S1 a 192 kHz (1625, da abertura 2) e S2 a 48 kHz (2000, da abertura 1).
  - Refutaria: S2 a 192 kHz, onde todas as 5 aberturas da confirmação deram o mesmo valor. Mesmo assim as reservadas subiram 1 patamar.
  - Teste: a varredura com 20 aberturas por config.
- **H-a2 (pela abertura mediana, a 48 kHz S2 vence S1 por 1 patamar).**
  - Sustenta: medianas 1876 contra 2000 µs.
  - Refutaria: o mesmo par S1/S2 alternado na mesma abertura (desenho pareado) sem diferença.
  - Teste: a varredura pareada.
- **Observação:** S1 a 192 kHz, abertura 2, teve 416 cliques em vez de 441. O autoconf a contou íntegra.
  - Teste: conferir os sem-retorno daquele passo no resultado.txt antes de usar a abertura na varredura.
- **Dispersão entre aberturas na mesma config:** 0 a 2 patamares (0 a 250 µs). Tem o mesmo tamanho do efeito da taxa no piso
  (126 a 249 µs, docs/LATENCIA_32_AMOSTRAS.md). Isso sustenta H-b; o teste é a varredura.

## O que é uma "abertura" no autoconf (achado de 2026-12-06 08:10)

Cada medida do autoconf é uma chamada `rig vivo`. O fluxo USB só é reaberto quando o `assentar` do começo da chamada
reinicia: ele faz isso se o round trip direto passar de 1700 µs. Linha `INFO assentar` de cada `m<NN>/resultado.txt`:
- **#0200 (192 kHz):** 0 reinícios nas 22 chamadas. Toda a busca rodou numa ÚNICA abertura USB, a do `rig taxa`.
  O round trip direto do assentar variou mesmo assim entre chamadas: 1161, 1286, 1411 e 1536 µs, ou seja, 4 patamares.
- **#0201 (48 kHz):** 10 das 24 chamadas reiniciaram 1 vez. O direto ficou em 1640 µs em 21 chamadas e em 1515 µs em 3.

Hipóteses:
- **H-g:** o patamar é sorteado ao (re)armar o modo tardio no começo de cada chamada (e talvez de cada passo), não só na
  abertura USB.
  - Sustenta: 4 patamares do direto a 192 kHz sem nenhum reinício; os p50 por passo mudam dentro da mesma chamada.
  - Refutaria: chamadas seguidas sem reinício com o mesmo patamar, enquanto o reinício USB muda o patamar.
  - Teste: a varredura com dois níveis, reabertura USB × chamada dentro da mesma abertura.
- **Consequência para a H-a:** a dispersão "entre aberturas" acima é, a 192 kHz, dispersão entre chamadas na mesma abertura
  USB. A unidade de réplica precisa separar os dois níveis.
