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

## Rodadas longas da guarda 0 (P1, #0176, out/testes/20261204-152450/rig_p1)

**Régua:**
- mesma régua da tabela do #0175 (rig de usuário, cadeia vazia, tela=0, sem folgas, N = 1 microquadro);
- mesma Quantum em usb0 xhci0@0x1f00200000 porta 2, kernel normal, 1 boot, `rig taxa` por taxa (ordem 96, 192, 48 kHz);
- em vez da varredura, uma rodada FIXA de 60 s (`rig vivo ... malha`, 297 cliques) por guarda, e a DIAG logo depois.

| taxa / N | guarda | direto p50 / p99 | cadeia p50 / p99 | acréscimo p50 / p99 | erros / underruns / perdas | cliques perdidos | estável? |
|---|---|---|---|---|---|---|---|
| 48 kHz / N=6 | 0 | 1626 / 1731 µs | 1750 / 1875 µs | 124 / 353 µs | 0 / 0 / 0 | 0 | sim |
| 48 kHz / N=6 | 125 µs | 1627 / 1732 µs | 1750 / 1875 µs | 123 / 352 µs | 0 / 0 / 0 | 0 | sim |
| 96 kHz / N=12 | 0 | 1398 / 1505 µs | 1500 / 1625 µs | 112 / 341 µs | 0 / 0 / 0 | 0 | sim |
| 96 kHz / N=12 | 125 µs | 1826 / 1940 µs | 2000 / 2000 µs | 154 / 279 µs | 0 / 0 / 0 | 0 | sim |
| 192 kHz / N=24 | 0 | 1372 / 1476 µs | 1499 / 1624 µs | 122 / 316 µs | 0 / 0 / 0 | 0 | sim |
| 192 kHz / N=24 | 125 µs | 1460 / 1565 µs | 1624 / 1626 µs | 149 / 279 µs | 0 / 0 / 0 | 0 | sim |

**Leitura:**
- **A guarda 0 está confirmada nas três taxas.** Ficou estável em 60 s e 297 cliques, repetindo o #0175 (17 cliques).
  No JSON, os pontos da guarda 0 e 125 µs viram `confirmado`.
- **O valor muda em patamares de 125 µs conforme a abertura do fluxo:**
  - 192k na guarda 0: cadeia 1375 µs no #0175 e 1499 µs aqui (direto 1241 → 1372);
  - 96k na guarda 125: cadeia 1625 µs no #0175 e 2000 µs aqui.
  - A estabilidade se repete; o patamar exato não. O menor valor medido continua sendo o do #0175.
- **Modo tardio:**
  - na guarda 0, 0 pulos da janela nas três taxas, com fila mínima de 1 pacote;
  - na guarda 125, 6/12/24 pulos (= N da taxa; ainda não explicado), com fila mínima de 2.
- **Quadros por pacote IN (DIAG, cerca de 550 mil pacotes por rodada):**

  | Taxa | N (pacotes) | N+1 (pacotes) |
  |---|---|---|
  | 48 kHz | 6: 548284 | 7: 75 |
  | 96 kHz | 12: 550344 | 13: 146 |
  | 192 kHz | 24: 550052 | 25: 298 |

  - Nenhum N−1 (5/11/23). O OUT espelha o IN.
  - O N+1 aparece ~1,1/s, 2,1/s e 4,3/s, o que dá ~22 ppm nas três taxas: é a deriva do relógio da Quantum contra o Pi.
  - O feedback ficou em 6,000/12,000/24,000 (min = média = max, ~8600 leituras); 3 casas decimais não mostram 22 ppm.
- **Leituras da captura (rig):** ~8% das leituras a 48 kHz pegam pacote PARCIAL (1 a 5 quadros). A 192 kHz a leitura raramente coincide
  com o pacote. É aí que o bloco variável (S2, P2) pode diferir do fixo: o S2 processa a parte que chegou, o S1 espera fechar N.
- **Decomposição:** [1a] espera do bloco p50 62–83 µs; software, cadeia e escrita ≤ 1 µs; o resto é [4] (escrita → 2º retorno).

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
