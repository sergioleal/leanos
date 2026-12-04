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
- Classificação: **indício** (1 boot, 1 abertura por taxa, 27 cliques por passo).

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

**Mecanismo (indício):**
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
perdido. Ela passa de indício a **confirmado**.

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
- os LATE_JUMPS = N na guarda 125 µs ainda não têm explicação;
- só 1 boot por taxa: a distribuição dos patamares entre aberturas não foi medida;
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
