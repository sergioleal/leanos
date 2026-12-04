# LeanOS: processamento DSP com blocos variáveis, orientados ao transporte USB

Diretiva do usuário, recebida em 2026-12-04 pela sessão gestora. **Escopo ajustado pelo usuário no mesmo dia:** "mantenha a cadeia
vazia, erro meu". A matriz fica só com S0, S1 e S2: sem plugin de ganho, sem NAM, sem IR e sem FP novo (os itens 7, 8 e 13 que falam de
plugins ficam para depois da cadeia vazia). Vem DEPOIS da campanha da guarda 0 em 48/96/192 kHz (#0175,
[TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md)), que é a base.

## 1. Objetivo
Uma arquitetura DSP com blocos de tamanho VARIÁVEL: o bloco é a quantidade efetiva de amostras de cada pacote USB de captura.

O que se quer eliminar:
- a espera artificial até formar um bloco fixo;
- a latência adicional que o motor DSP acrescenta.

## 2. Fundamento
- O microquadro USB dura 125 µs (8000 por segundo).
- A Quantum é áudio USB assíncrono: o número de amostras por pacote varia.
- N possíveis por pacote (teóricos):

| Taxa | N possíveis |
|---|---|
| 44,1 kHz (fora do escopo, §6) | 5 ou 6 |
| 48 kHz | 5, 6 ou 7 |
| 88,2 kHz (fora do escopo, §6) | 11 ou 12 |
| 96 kHz | 11, 12 ou 13 |
| 176,4 kHz (fora do escopo, §6) | 22 ou 23 |
| 192 kHz | 23, 24 ou 25 |

- É preciso identificar os tamanhos EFETIVOS que a Quantum manda.
- No #0172 e no #0175, a DIAG só registrou o mínimo e o máximo de quadros por pacote IN:
  - 48 kHz: 6 a 7;
  - 96 kHz: 12 a 13;
  - 192 kHz: 24 a 25.
- Ainda não há a distribuição.

## 3. Arquitetura
1. O driver recebe o pacote de captura.
2. Identifica quantos quadros PCM efetivos ele traz.
3. Entrega esses quadros IMEDIATAMENTE ao motor DSP.
4. O DSP processa exatamente essa quantidade.
5. A saída vai para o primeiro pacote de reprodução cujo deadline ainda dá.

Nada espera um bloco de tamanho predeterminado.

Exemplo, com um pacote de 25 amostras:
- bloco fixo N=24: processa 24 e retém 1;
- bloco variável: processa as 25.

Ordem, continuidade e integridade do PCM têm de ser preservadas.

## 4. Configuração
**Hardware e software:**
- Pi 500 e Quantum ES 2, com a mesma porta USB em toda a campanha (registrar o xHCI e a porta);
- kernel normal, com o rig em espaço de usuário e a tela desligada.

**Áudio:**
- PCM de 24 bits em palavra de 32;
- interno FP32 (a conversão que o rig já faz);
- 6 canais de entrada e 4 de saída.

**Guardas:**
- guarda adicional de 0 µs;
- nenhuma proteção temporal artificial além das obrigatórias.

## 5. Matriz (escopo ajustado: só cadeia vazia)
Taxas e blocos fixos de referência:
- 48 kHz, fixo N=6;
- 96 kHz, fixo N=12;
- 192 kHz, fixo N=24.

Cada taxa roda contra o N efetivo recebido, nos três cenários:
- **S0:** transporte direto (o clique escrito → 1º retorno);
- **S1:** cadeia vazia com bloco fixo;
- **S2:** cadeia vazia com bloco variável.

Só muda o cenário; as demais variáveis ficam constantes.

Ordem das rodadas:
1. Rodar primeiro SEM guarda.
2. Se falhar, registrar a falha.
3. Só então repetir com guarda de 125 µs.

(S3 e S4, com plugin de ganho unitário, saíram do escopo por decisão do usuário.)

## 6. Taxas fracionárias: fora do escopo por decisão do usuário (2026-12-04)
"Sem taxas fracionárias": 44,1, 88,2 e 176,4 kHz saíram da campanha do bloco variável. Não há pacote, código nem análise para elas.
A campanha fica em 48, 96 e 192 kHz.

## 7. Compatibilidade (adiada: só depois da cadeia vazia)
**Componentes a cobrir:**
- motor DSP e PluginBoard;
- ganho e EQ;
- NAM A2 Lite e Full;
- IR e convolução;
- delay, reverb e os demais.

**Requisitos:**
- preservar o estado interno entre chamadas;
- não reinicializar modelos, filtros, redes ou convolução quando N varia;
- não fazer padding artificial, nem duplicar ou descartar amostras.

Se um algoritmo exigir bloco fixo, identificá-lo explicitamente e medir o custo da adaptação.

## 8. Eficiência (na cadeia vazia, só o que se aplica)
**O que investigar:**
- NEON, registradores e alinhamento;
- cache e overhead de chamada;
- tempo por amostra e previsibilidade;
- distribuição entre os cores.

**Regra:** nada de alocação dinâmica no caminho crítico. Pré-alocar para o maior bloco e processar só o que foi recebido.

## 9. Sincronização entre entrada e saída
Não presumir que as amostras do pacote de captura sejam as que o próximo pacote de reprodução exige.

**O que investigar:**
- o feedback assíncrono da Quantum;
- a correspondência temporal entre entrada e saída;
- quantas amostras a saída pede;
- a ocupação das filas PCM;
- a distância entre os ponteiros de leitura e de escrita;
- se há acúmulo progressivo;
- o deadline efetivo de submissão ao xHCI.

**Regra:** manter só o buffering estritamente necessário. Eliminar o buffer de formação de bloco do DSP não é eliminar todos os buffers do transporte.

## 10. Métricas
**Latência:**
- round trip: mínimo, p50, p95, p99 e máximo;
- acréscimo sobre o direto;
- jitter dentro do patamar.

**Tamanhos e tempos:**
- distribuição dos tamanhos de pacote USB recebidos;
- distribuição dos blocos DSP executados;
- tempo de espera de formação de bloco;
- tempo de processamento: médio, p99 e máximo.

**Filas e margens:**
- ocupação das filas, máxima e média;
- margem até o deadline;
- crescimento progressivo das filas num teste prolongado.

**Falhas e consistência:**
- underruns, overruns, perdas e violações;
- consistência da contagem de amostras entre entrada, processamento e saída;
- CPU por núcleo.

## 11. Hipóteses
- **H1:** o bloco variável dá latência menor.
- **H2:** (fora do escopo: era o benefício em 44,1, 88,2 e 176,4 kHz; ver o §6.)
- **H3:** há menos acúmulo nas filas se a entrada e a saída estiverem sincronizadas.
- **H4:** a eficiência computacional pode variar (NEON).
- **H5:** o bloco variável pode permitir reduzir as margens temporais (precisa ser demonstrado).

## 12. Restrições
**Do código:**
- manter o bloco fixo como referência e alternativa;
- NÃO criar duas implementações independentes do motor DSP;
- não modificar outros componentes ao mesmo tempo.

**Da medição:**
- não interromper a campanha da guarda 0;
- não mascarar falhas com proteções automáticas;
- não comprometer a integridade do PCM;
- não presumir que o variável seja melhor.

## 13. Sucesso
Determinar experimentalmente se processar pela quantidade efetiva dá menor latência, menos jitter ou mais previsibilidade que o
bloco fixo.

**Meta experimental (não é garantia):** cadeia vazia com acréscimo sobre o direto de no máximo 1 microquadro USB, investigando a
eliminação do microquadro adicional de buffering.

**Depois disso:**
- validar com NAM Full + IR e com várias cadeias simultâneas (fora do escopo atual);
- decidir entre fixo e variável com base nas medições.

## 14. Princípio
O DSP adapta a granularidade ao fluxo real: processa as amostras quando chegam, não quando o buffer enche.

## Notas de implementação (estado em 2026-12-04, antes de qualquer código)

**O que o rig faz hoje (`user/src/bin/rig.rs`):**
- `pump()` lê a captura (`ulib::capture::read`, que devolve o que já chegou e pode ser mais de um pacote) e põe as amostras em `inq`.
- Processa só blocos completos: `while inq.len() >= blk()`.
- Faz um `Vec` por bloco (`drain(..blk()).collect()`). É alocação dinâmica no caminho crítico (item 8).

**Indício de H1 no #0175:**
- Na decomposição, o trecho [1] "1º retorno → rig inicia o bloco" tem p50 de 0 ou de ~121 µs, conforme a taxa e a guarda.
- Hipótese, ainda não confirmada: quando o pacote traz o clique perto do fim e o bloco fixo não fecha, o bloco só fecha no pacote
  seguinte. Isso seria um microquadro inteiro de espera de formação de bloco.
- Se a hipótese se confirmar, é exatamente o que o bloco variável removeria. Já o trecho [1a], a posição do clique dentro do pacote, não muda: o pacote chega inteiro.

**O kernel hoje:**
- A DIAG tem só o mínimo e o máximo de quadros por pacote IN e OUT, mais o último feedback.
- Falta o histograma (item 10).
- O `ulib::capture::read` não marca fronteira de pacote. O S2 processa "o que chegou desde a última leitura". Para ter o pacote exato, a
  captura precisaria devolver os tamanhos de pacote, o que é código novo no kernel.

## P2 no Pi (#0178): resultado

Consolidado por par em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md) (seção "P2 consolidado"). Resumo (indício):
- o S2 reduz a cadeia em 0 ou 125 µs por par (quantizado no microquadro), em 13 de 18 pares válidos;
- o acúmulo máximo na entrada cai de 244–250 µs (S1) para 125–145 µs (S2) em 24 de 24 pares;
- o S2 processou exatamente os quadros lidos em 24 de 24 passos; continuidade e conteúdo das amostras ainda não medidos;
- o 1º passo de cada A/B (sempre S1) é aquecimento e não entra na comparação.

## P2: o que foi implementado (2026-12-04, validado só no QEMU)

**No rig (`user/src/bin/rig.rs`):**
- `bloco=fixo|var|ab`.
  - `fixo` é o S1 de sempre: espera `blk()` quadros.
  - `var` é o S2: a cada volta processa tudo o que já está na fila de entrada, até `VMAX` = 512 quadros por chamada.
    Na prática é o N da leitura, um pacote ou mais se o laço atrasou.
  - `ab` vale só na varredura (`rig vivo ... varre`): cada guarda roda `rodadas=` pares S1, S2, S1, S2... na MESMA abertura do fluxo.
- **Um motor só.** O laço do `pump` é o mesmo; só o tamanho `n` do bloco muda.
  - A porta da malha conta em quadros, não em blocos. No fixo dá o mesmo número de blocos de antes.
  - O clique e a escrita (`audio_write(&wr[..2n])`) usam `n`.
- **Sem alocação no caminho crítico, nos dois modos.**
  - O `Vec` por bloco virou um buffer pré-alocado (`xb`).
  - A fila de entrada nasce com a capacidade do teto.
  - Isso também muda o S1 em relação ao #0175 (tirou um malloc por bloco). Por isso a comparação vale só dentro do A/B.
- **S2 só com `cadeia=vazia|ganho`.** Os plugins da cadeia do pacote ainda são de bloco fixo (item 7, adiado). Fora disso o `bloco=var` fica no fixo e o relatório diz "fixo (S1)".
- **Medidas novas:**
  - `blocos_dist` (vivo) e `varre_blocos` (por passo): quadros por bloco executado. É a "distribuição dos blocos DSP executados" do item 10.
  - `varre_ab`: por guarda, a mediana dos p50 dos passos ESTÁVEIS de cada modo (cadeia, acréscimo, direto), estáveis/total e S2 − S1.
    Sem passo estável fica N/A, nunca 0.
- **A decomposição agora guarda, por clique, os quadros do clique até o fim do bloco em que ele entrou.**
  - No S1 é a espera de formação de bloco.
  - No S2 é só a posição dentro do que foi lido, ou seja, a granularidade de chegada do pacote.

**Teste `sdcard/files/testes/rig_p2`** (não está no `lista.txt`; só entra num pacote com o ok da gestora, depois do P1):
- Taxas 96, 192 e 48 kHz. Por taxa:
  - `rig taxa`;
  - A/B na guarda 0 (4 pares de 6 s);
  - A/B na guarda 125 µs (4 pares);
  - DIAG depois de cada A/B.
- **Os N do S1 ficam 6/12/24, confirmados pelo P1 (#0176):**
  - os pacotes IN trazem só N e N+1 (cerca de 1 N+1 por segundo a 48 kHz, ~22 ppm), nunca N−1;
  - o `VMAX` de 512 cobre tudo;
  - onde o S2 pode diferir é nas leituras de pacote parcial (~8% das leituras a 48 kHz trazem de 1 a 5 quadros).

- O resumo A/B também vai para `<pasta>/ab.txt`: o `resultado.txt` da varredura A/B passa dos 16 KB que o `grep` do sh lê.
- Com `ini=0 min=0`, a varredura roda só a guarda 0 (antes o início tinha piso de 125 µs).
- **Duração:** cerca de 65 s por A/B (8 passos de 6 s + acomodação); por taxa, 2 A/B + `rig taxa` + DIAG. Total ~8 min.

**QEMU** (aparelho de áudio falso; não mede latência real):
- `rig_p2` completo e o A/B a 48 kHz rodaram até o fim (`rodou_*` OK). No QEMU todo passo sai instável e o resumo dá N/A,
  porque o aparelho falso perde cliques; o `rig taxa` também falha lá, porque o aparelho falso não troca de taxa.
- O S2 executa exatamente o que foi lido: a distribuição dos blocos executados é igual à das leituras, de 1 a 60 quadros. O S1 executa só 6.
- Sem `cadeia=vazia`, o `bloco=var` cai no fixo.
- Numa rodada com a cadeia do pacote, 0 de 37 cliques voltaram pela cadeia. Não se repetiu em três rodadas seguidas, nem no código antigo:
  é ruído do aparelho falso (que também perde cliques à toa nas outras rodadas).

**Comparação justa entre S1 e S2:**
- O patamar de 125 µs depende da fase em que o fluxo abriu: o 192k mudou um patamar entre o #0172 e o #0175.
- Por isso S1 e S2 se alternam DENTRO da mesma abertura de fluxo (A/B/A/B), nunca em boots ou aberturas diferentes.
