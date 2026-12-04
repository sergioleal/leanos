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

## Etapas 4 e 5 (pacote rig_p2b): integridade e traço T0–T10 (2026-12-04, validado só no QEMU)

**Integridade da sequência (etapa 4), no rig, em todo passo da varredura (`varre_integridade`):**
- **Contagens:** quadros recebidos, processados, ainda na fila de entrada e escritos (aceitos pela fila de saída). Também os recusados pela saída e os perdidos na entrada (fila cheia).
- **Hash por posição:** cada quadro ganha um índice na ordem de chegada, e o hash é a SOMA de `mistura(índice, bits da amostra)`.
  - Na hora do relatório, o que ainda está na fila é descontado.
  - `hash(entrou) − hash(na fila) = hash(saiu da fila)` só vale sem perda, duplicação, inversão nem inserção.
- **Saída da cadeia = entrada, bit a bit:** com `cadeia=vazia` (passa-direto, ganhos de 0 dB), o hash do que a cadeia devolveu tem de ser igual ao do que entrou. Com outra cadeia, fica N/A.
- **Na janela:** a janela começa no rearme do passo. O enchimento (prime) e o descarte do rearme ficam fora.
- **Contadores novos no kernel:**
  - `cap_pulo`: quadros que o `cap_read` pulou porque o app ficou para trás. Antes era uma perda invisível.
  - `pcm_silencio`: quadros de silêncio inventados na saída por falta de dados, ou seja, enchimento artificial.
  - Os dois saem no traço.
- **Deriva:** quadros recebidos por segundo contra a taxa nominal, em ppm. É estimativa: a borda da janela vale cerca de 1 pacote, ±31 ppm em 4 s.
- **Passo ESTÁVEL agora exige sequência OK** e, com a cadeia vazia, a saída igual à entrada.
- **Não coberto aqui:** o conteúdo pelo loopback ANALÓGICO (DAC → cabo → ADC não é bit a bit). Isso pede um sinal determinístico próprio, que fica para depois.

**Traço T0–T10 (etapa 5), com `traco=1`:**
- **Kernel (`src/drivers/traco.rs`):**
  - anel pré-alocado de 65.536 eventos (2 MiB, cerca de 1,2–1,5 s);
  - instante do contador da CPU (`cntpct`, o mesmo `ticks()` do rig) e MFINDEX;
  - só grava armado e para quando enche;
  - desarmado, cada ponto custa uma leitura atômica.
- **Eventos do kernel:**

  | Evento | O que marca |
  |---|---|
  | T1 | pacote IN tratado |
  | T2 | o app leu a captura (só leituras com dados) |
  | T7e | fim da escrita do app |
  | T8 | quadros postos num pacote OUT já entregue ao controlador |
  | T10 | conclusão do pacote OUT tratada |

- **Rig, por bloco:**

  | Instante | O que marca |
  |---|---|
  | T3 | início do bloco |
  | T4 | início da cadeia |
  | T5 | fim da cadeia, com os ganhos |
  | T6 | saída pronta |
  | T7 | início da escrita |

  Os índices dos quadros (processados e escritos) vão junto.
- **Casamento:** pelo ÍNDICE DO QUADRO. O 1º quadro de cada bloco é seguido do pacote IN que o trouxe até o pacote OUT que o levou.
  - As bases de alinhamento (posição de leitura da captura e da fila PCM) são lidas no rearme do passo.
- **Resumo por passo (`varre_traco`) e arquivo `traco_<guarda>_<passo>.txt`:**
  - os 3.000 primeiros blocos, um por linha;
  - p50/p99/p99,9/máx de cada intervalo: T2−T1, T3−T2, T5−T4, T7−T5, T7e−T7, T8−T7e, T10−T8, T10−T1;
  - microquadros entre o posto (T8) e a conclusão vista (T10);
  - pacotes à frente do último concluído no T8;
  - fase de T1, T7 e T8 dentro do microquadro, em faixas de 25 µs.
- **OBSERVADO × INFERIDO:**
  - Observados: os instantes e os MFINDEX lidos.
  - Inferido: o início de cada microquadro. É ajustado nos pares instante × MFINDEX, tirando a deriva entre os relógios por mínimos quadrados.
    - A fase é o menor resto.
    - A "largura dos restos" mede a qualidade do ajuste: no Pi deve ficar perto de 125 µs; muito acima disso, a fase não vale.
  - T0 (fim da transferência IN no barramento) e T9 (serviço do pacote OUT) NÃO são observáveis.
- **Com e sem instrumento:** o `rig_p2b` roda, por taxa, um A/B com traço (8 pares) e um A/B de controle sem traço (4 pares).
- **QEMU:** o aparelho falso (`rigk_fake`) não passa pelo xHCI. Ele ganhou eventos simulados (MFINDEX = número do pacote) só para exercitar o casamento.
  - Foram casados 9.579–9.765 de 9.599–9.791 blocos.
  - A largura dos restos ficou entre 208 e 2.690 µs, por causa do jitter do QEMU.

**Ordem e aquecimento (A/B):**
- `ordem=alt` alterna a ordem dentro dos pares: S1 S2, S2 S1, …
- `aquece=1` põe um passo de aquecimento antes do 1º par. Ele fica fora do resumo e das diferenças.
- O `varre_ab` agora traz também as diferenças PAREADAS S2 − S1 por par, com a ordem do par.

**Tela (docs/TESTES.md, "Tela"):**
- O `rig_p2b` declara `#passos 81`. Por taxa são 27 passos: a troca de taxa (`tstep`) e 26 passos de 10 s publicados pelo próprio rig (`progresso=1`, `ulib::passo`).
  - O A/B continua numa chamada só, na mesma abertura do fluxo.
- O `p3boot` deixa os filhos mudos e mostra `n/40 boot b de 10: <taxa>`, mais uma linha final RESULTADO.
- **Memória:** o alocador do rig nunca libera. Por isso a análise do traço usa uma área de trabalho alocada uma vez por varredura, cerca de 9 MiB.
  - Alocando por passo, 17 passos esgotavam os 56 MiB (achado no QEMU).

**Pacote `rig_p2b`:**
- Taxas 96, 192 e 48 kHz; só guarda 0; cadeia vazia; 10 s por passo.
- Por taxa:
  - `rig taxa`;
  - A/B com traço: aquecimento + 8 pares;
  - A/B de controle: aquecimento + 4 pares;
  - DIAG.
- Duração: ~16 min.

## P2c no Pi (#0182): atraso sintético

Consolidado em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md), seção "P2c".
- **Dado:** o S1 não perde quadros com 120 µs de atraso por bloco e perde a 125 µs, nas 3 taxas (4706 / 15557 / 1634 quadros a 96 / 192 / 48 kHz). O teto inferido pelo traço era p1 123 / 123 / 124 µs.
- **Dado:** o S2 não perde quadros até 250 µs por chamada; a cadeia sobe em degraus de 125 µs (96 kHz: +124 µs a 60 µs, +249 a 120, +499 a 250).
- **Dado:** a "janela" de 10 / 1,8 / 21 µs do S2 na linha `varre_orcamento` vem de passos INSTAVEL só por violações, com a cadeia igual à do atraso 0. Violação = custo da chamada > n / taxa, e o S2 faz chamadas de 1 quadro.
- **Leitura:** hipóteses H1–H5 da seção P2c. Nenhuma decidida. O orçamento de DSP depende de H3 (atraso proporcional aos quadros, instrumento novo) e de H4 (repetições de 60 a 125 µs).

## P2b no Pi (#0181): resultado

Consolidado em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md), seção "P2b consolidado".
- **Dado (traço, 32 de 32 passos):** do IN da captura à conclusão do OUT, o host leva 252 µs no S1 e 127 µs no S2. A diferença está em [T3−T2] (125 µs no S1, 0 no S2). Leitura, hipótese H1 de TAXAS_CONSOLIDADO: o bloco fixo espera o pacote seguinte.
- **Dado (36 pares):** o round trip pela cadeia baixa 125 µs em 23 pares, 250 µs em 2 e fica igual em 11; nenhum piora. A cadeia p99 do S2 fica 1 patamar abaixo nas 6 rodadas. Leitura: hipótese H2.
- **Integridade:** 61 de 61 passos com sequência OK e saída da cadeia igual à entrada, bit a bit.
- **No modo tardio o FILL acontece na própria escrita** (~4 µs depois) e o pacote sai no microquadro seguinte. Por isso o orçamento do rig_p2c passou a ser a folga até o fim desse microquadro (um teto inferido), não até o FILL.
- **Arquivos acima de 60 KiB** (o resultado.txt do g0_192000 e os traco_*.txt) não eram gravados: o rig agora grava em etapas.

## Itens 6 e 7 (pacote rig_p2c): orçamento de tempo e atraso sintético (2026-12-04, validado só no QEMU)

**Orçamento (item 6): o último envio seguro é medido, não suposto.**
- Não se supõe "orçamento = microquadro − incremento". O traço dá, para cada bloco, o FILL que de fato levou o 1º quadro do bloco para um pacote OUT (T8).
- O último envio seguro do bloco é o instante desse FILL: se a escrita terminasse depois dele, o bloco iria para o FILL seguinte, 125 µs depois. Então:
  - **folga** = T8 − T7e (escrita concluída → FILL que levou o bloco);
  - **orçamento da cadeia** = [T5−T4] + [T8−T7e], o máximo que a cadeia poderia ter gasto sem o bloco perder esse FILL;
  - **prazo** = T8 − T3, desde o início do bloco no rig.
- Como o que importa é o lado de baixo, a linha `ORCAMENTO` do `varre_traco` traz min, p0,1, p1 e p50 (µs, n blocos).
- **Correção depois do #0181:** o FILL acontece na própria escrita (~4 µs depois), então ele não é prazo. A folga passou a ser até o FIM do microquadro em que o quadro foi posto: (T8 − T7e) + (125 − fase de T8). É um teto inferido (não desconta a antecipação do xHCI).
- O orçamento previsto no atraso 0 (folga mínima e p1) é comparado com a transição medida pela varredura do item 7.

**Atraso sintético (item 7).**
- `atraso=D` (µs por chamada, aceita decimais) ou `atrasos=a,b,c` (lista de µs) no `rig vivo … varre`.
- É uma espera ocupada no contador (`spin_loop`) dentro do `process_block`:
  - sem syscall, sem desligar interrupções, só no núcleo do áudio;
  - entra no custo por bloco (histograma, violações) e no [T5−T4] do traço;
  - custo **fixo por chamada**; no S2 uma chamada pode juntar mais de um pacote.
  - Um DSP real tem custo por quadro além do fixo: isso fica fora deste passo.
- Com `atrasos=` e `bloco=ab`, na mesma abertura do fluxo:
  - 1 passo de aquecimento descartado;
  - para cada atraso, 1 passo S1 e 1 passo S2, com a ordem alternada de um atraso para o outro;
  - depois, `refino=R` (padrão 3) passos por modo na **1ª transição**, por bissecção. A referência é o passo do atraso 0 do mesmo modo.
  - "Muda" quando:
    - a cadeia p50 sobe ≥ 62 µs (meio microquadro);
    - o passo fica instável, se o atraso 0 era estável;
    - o passo fica sem cliques pela cadeia.
  - O número de passos é fixo, por causa do `#passos`: sem transição, o refino só publica as linhas.
- Saída:
  - `varre_atraso`: tabela por modo com atraso, estado, cadeia p50/p99, direto p50, folga mín/p1 e orçamento p1;
  - `varre_orcamento`: último atraso no patamar do atraso 0 e primeiro que muda, contra o previsto pelo traço no atraso 0.
  - As duas linhas vão também em `<pasta>/atraso.txt`.
- **No QEMU** (aparelho falso), a lógica roda de ponta a ponta. Mas as latências do aparelho falso variam centenas de µs entre passos e quase todo passo tem uma violação isolada. Por isso a transição achada no QEMU não tem significado físico: é só teste do mecanismo.

**Pacote `rig_p2c`:**
- Taxas 96, 192 e 48 kHz; só guarda 0; cadeia vazia; 6 s por passo, todos com traço.
- Atrasos: 0, 5, 10, 20, 30, 40, 50, 60, 75, 90, 100, 110, 120, 125, 150 e 250 µs, mais 3 passos de refino por modo.
- `#passos 120`: por taxa, 1 troca + 1 aquecimento + 32 + 6.
- Duração: ~17 min.

## P2 no Pi (#0178): resultado

Consolidado por par em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md) (seção "P2 consolidado"). Resumo (hipótese, sustentada por 1 pacote):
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
- **Os N do S1 ficam 6/12/24, hipótese sustentada pelo P1 (#0176):**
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
