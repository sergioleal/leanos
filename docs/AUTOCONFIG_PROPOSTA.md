# AutoConfig: o LeanOS descobre a própria configuração ótima (proposta, 2026-12-05)

**Reenquadramento do usuário (06:25):** "Não queremos mais descobrir a configuração ótima do LeanOS. Queremos ensinar o LeanOS a
descobrir sua própria configuração ótima."

O produto é um **procedimento que roda no LeanOS**, em qualquer setup (interface, frequência, topologia USB). Ele mede por conta própria
e decide sem humano. As campanhas LCPC (#0189) e a Fase 2 viram **dados de validação e de calibração do método**; não são a resposta.

Estado: o app `autoconf` e o `rig ac=1` foram codificados com o ok do usuário de 06:46 (commit 6389dde; app fora das teclas do D6).
A revisão da seção 0 foi **codificada para o próximo pacote do AutoConfig** (1º protótipo) com o ok da gestora de 12:03 (itens a, b, c; nada de Core/kernel/xHCI/sh.rs):
- `rig serie=1` (só com `ac=1`, desligada por padrão): fila do anel/PCM e acúmulo amostrados 1/s em `fila_<passo>.txt`; a linha
  `fila de saída` do passo vira a soma das amostras (mesmo formato). Sem a opção os passos do #0189/#0192 não mudam.
- `autoconf`: fases 1 piso, 2 fronteiras (latência, previsibilidade, agregação, integridade; grade grossa + 3 pontos de refino em cada
  fronteira, até 9 por candidato), 3 recuperação eliminatória (carga 0, sobrecarga = 1ª carga com perda, 3 passos de carga 0 com a série
  da fila), 4 confirmação (3 aberturas × 3 passos de 30 s). Carga de operação = fronteira de agregação − margem; distâncias às 5
  fronteiras no `relatorio.txt` e no `sugestao.cfg`. Fronteira não medida rebaixa a confiança para "baixa" (o `aplica` recusa).
- Padrão do protótipo: S2 e S1 com N = 1, estabilidade por passo de 30 s em todas as fases, ~45 min (`tempo=75` no máximo); `todos=1`
  inclui N = 2 e 4. O plano `autoconf` (sessão `sh` de ~10 s e depois o `autoconf`) é o do autorun desse pacote. Nada é aplicado sozinho.
- Limites declarados: refino em uma rodada (resolução ≈ intervalo/4, ~0,9 µs/mf na fronteira de 120–124, não 0,5); agregação do S1
  pelas leituras da captura (o bloco fixo não agrega por construção); recuperabilidade com uma só sobrecarga (distância é limite
  inferior); amostrar a fila 1/s custa uma leitura do kernel por segundo dentro do laço [limitação]; confiança "média" (sem Core).

Classes: **[proposta]**; **[existe]** já existe no código; **[instrumento]** mudança no `rig` (espaço de usuário); **[Core]** mudança no
kernel (decisão do usuário); **[hipótese]**; **[medido]**.

## Decisão do usuário (2026-12-05 20:25, via gestora): a LATÊNCIA decide entre taxas e configurações

Vale para a escolha entre 48, 96 e 192 kHz e entre configurações (modo, N, guarda) da mesma taxa:
1. **Integridade é eliminatória:** sai quem tiver perda real (perda, perdido na entrada, erro, underrun, sequência ou bit a bit
   falho, clique sem retorno) na carga de operação. A recuperabilidade continua eliminatória (seção 0.2).
2. **Entre as íntegras, vence a menor latência:** cadeia p99 na carga de operação (p99 agrupado com N ≥ 1000 cliques). Abaixo
   disso, ou empatado no p99, vale a cadeia p50.
3. **Folga e consumo de USB só desempatam:** distância à agregação/integridade, carga de operação, chamadas por microquadro e
   largura de banda.

Comparativo por taxa: quando 48, 96 e 192 kHz tiverem veredito (uma busca por taxa: #0200 a 192 kHz, #0201 a 48 kHz, 96 kHz
depois), o Player prepara os dados por taxa com este critério e o Lab monta a tabela. Cada linha leva:
- p50 e p99 da cadeia na carga de operação (µs);
- N de cliques, aberturas e boot;
- validação em camadas;
- configuração escolhida.

Taxa sem veredito ou camada que FALHOU entra como tal, nunca como empate.

**Pré-registro do #0201 (gestora 19:05), correção de defeito, não mudança de critério:**
- a sobrecarga da recuperabilidade é a 1ª carga com perda REAL (fase 2, depois a rampa 125 → 127 → 130 µs/mf até perder), e não a 1ª
  reprovada só por acúmulo de fila;
- nenhuma perdeu = "não medida" com o motivo;
- o controle S1 N=4mf usa a mesma rampa;
- `patamares.txt` registra p50 e patamar de cada passo em todas as aberturas, para testar a hipótese "faixa da camada 3 estreita".

## Referência provisória da Quantum (decisão do usuário, 2026-12-06 09:06, via gestora)

**192 kHz, S2 (bloco variável), guarda 0 µs, carga de operação ≈ 115 µs/mf.** Vem do #0200: 114,95 µs/mf, p99 agrupado 1501 µs.
Nas palavras do usuário, "vamos refinar no futuro".

- **Não validada:**
  - camada 3 FALHOU no #0200: as reservadas deram p50 1250..1500 fora da faixa, e p99 1625;
  - camada 2 (outro boot) não foi medida;
  - é 1 boot só.
- **Uso:** é a linha de base nos comparativos e na varredura de aberturas. Não muda o plano de experimentos.

## Melhor 48 kHz e degraus da cadeia (decisão do usuário, 2026-12-06 09:07: "NAM e depois IR com o melhor 48k")

Dados do #0201 (colheita `os-pkgteste\out\testes\20261205-211941`, carga de operação 116,75 µs/mf). As duas configs ficaram
íntegras e recuperam.

| config | p50 por abertura (µs) | p99 por abertura (µs) | p99 agrupado | camada 3 |
|---|---|---|---|---|
| S2 g0 | 1875, 1874, 1874, 1750, 1750 | 2000, 1876, 1876, 1875, 1875 (mediana 1876) | 2000 | não medida (reservadas foram S1) |
| S1 N=1mf g0 | 1875, 1999, 1875, 1875, 1875 | 2000, 2000, 1875, 2000, 2000 (mediana 2000) | 2000 | OK (6/6) |

- **Pelo critério novo (latência primeiro, por patamar):** S2 g0 fica 1 patamar abaixo no p99 mediano por abertura e tem 2
  aberturas 1 patamar abaixo no p50. O p99 agrupado empata em 2000 µs. O autoconf escolheu S1 pelo desempate, porque o critério
  antigo usava só o agrupado.
- **H-s2 (S2 g0 é a melhor a 48 kHz):**
  - sustenta: a mediana por abertura;
  - refutaria: reservadas de S2 em 2000 µs, ou o pareado S2−S1 com sinal ≥ 0;
  - teste: as duas configs medidas em todo degrau, pareadas na mesma chamada (`bloco=ab ordem=alt`).
- **Limite de hoje:** o S2 só liga com `cadeia=vazia|ganho` (`rig.rs`, `bloco_var`). Com plugins do pacote, só existe S1.

Degraus a 48 kHz, só com blocos alinhados ao USB:

| degrau | cadeia | config | bloco | o que falta |
|---|---|---|---|---|
| D0 | vazia | S1 e S2 pareados | S1 6 amostras; S2 variável | nada (existe) |
| D1 | ganho | S1 e S2 pareados | idem | nada (`cadeia=ganho`) |
| D2a/b | NAM A2 Lite / Full | S1 | 6 | `supports_block` do nam aceitar 6/12/24; autoconf com `cadeia=pacote` |
| D2a/b S2 | NAM | S2 | variável | rig: S2 com cadeia do pacote, para plugins que aceitam bloco variável (o ABI já admite n ≤ max_block) |
| D2c/D3 | IR, NAM+IR | S1 | 6 | IR aceitar bloco alinhado: cabeça direta ou anel (hoje só 16..128 potência de 2) |
| D4 | gate+EQ | S1 | 6 | ver o `supports_block` dos dois |

- **Custo do NAM:** ≈ 68 µs por bloco de 64, cerca de 1,06 µs por amostra. Proporcional, isso daria ≈ 6 µs por microquadro,
  dentro de 125 µs.
  - H-nam6: o custo fixo por chamada cabe. Refutaria: o `nambench` no Pi dar mais que 60 µs em bloco de 6.
  - Teste: `nambench` (já imprime 6/12/24/48) no 1º pacote de NAM.
- **Modelos:** `/rig/models` e `/rig/ir` vêm de `models\` fora do git, só no cartão local, nunca em pacote publicado. NAM só a
  48 kHz.

## 0. Revisão de 2026-12-05 (direção do usuário, 11:47 e 11:50): recuperabilidade e cinco fronteiras

**Por quê [medido, #0192]:**
- Depois do controle de 124 µs/mf, a fila PCM máxima do S2 foi 2375–2458 µs, contra 109–114 µs nos passos de carga 0 iniciais (~21–23×; conferido pela Lab, 91185de: o 104 era de S2 a 120), nas 3 aberturas.
- a1 S2 voltou 125 µs acima do inicial.
- A 123 µs/mf os blocos n > 24 do S2 já estão em 37–39% das chamadas, sem nenhuma perda. As perdas só vêm a 124.

A melhor configuração não é a que aguenta a maior carga sem perdas. É a que, além disso, **fica longe da saturação e recupera o estado
temporal depois de uma perturbação**.

### 0.1 Cinco fronteiras por configuração (N, guarda, modo), medidas na mesma busca [proposta]

| fronteira | onde começa (definição operacional) | métrica (fonte) | hoje |
|---|---|---|---|
| **latência** | 1ª carga em que a cadeia p50 muda de patamar (≥ +62 µs sobre a carga 0) | cadeia p50 por passo (`rig varre`) | **[existe]** |
| **previsibilidade** | 1ª carga em que o jitter dentro do patamar passa de 10 µs, ou aparecem 2 patamares no passo | jitter, transições, p95/p99 (exploratório abaixo de N = 1000) | **[existe]**; p99 agrupado com `ac=1` (cliques brutos) |
| **agregação** | 1ª carga em que os blocos n > N passam de um limiar (proposta: 1% das chamadas) ou as chamadas por microquadro caem > 10% da carga 0 | histograma de quadros por chamada; chamadas × N / processados | **[existe]**; no #0192 começa entre 120 e 123 |
| **integridade** | 1ª carga com perda, perdido na entrada, erro, underrun, sequência/bit a bit falho ou clique sem retorno | integridade do `rig` | **[existe]**; no #0192, 124 |
| **recuperabilidade** | maior carga depois da qual a carga 0 volta ao estado inicial (p50 a ±5 µs, fila no nível inicial) em até T s | fila antes do passo e ao longo do passo; p50 dos passos de recuperação | **[instrumento]**: série temporal da fila (0.3) |

**O AutoConfig reporta, além do ponto escolhido, a DISTÂNCIA dele a cada fronteira** (em µs/mf e em % da janela):
- até a degradação (latência e previsibilidade);
- até a saturação (agregação);
- até a primeira perda (integridade);
- até a incapacidade de recuperar (recuperabilidade).

### 0.2 Critério revisado [proposta]

- **Carga de operação = (fronteira de agregação) − margem**, e não mais "envelope de integridade − margem". O ponto ótimo fica antes da saturação, não só antes da primeira perda (pedido do usuário, H-ônibus).
- **A recuperabilidade é critério eliminatório e independente:** se depois da sobrecarga (controle negativo) a config não volta ao estado inicial, ela sai, mesmo sendo a de maior carga sem perdas.
- **Empate:** menor p99 agrupado, depois maior distância à agregação, depois maior distância à incapacidade de recuperar, depois menor guarda, menor N e S2.
- Com uma fronteira não medida (ex.: recuperação sem a série temporal), a confiança cai e o relatório diz qual faltou. Nada de "não medida = OK".

### 0.3 Pico transitório × ocupação residual (recuperação) [instrumento, sem Core]

- **Antes de cada passo**: o estado da fila (`ac=1` já grava a fila do anel no acomodar e o acúmulo herdado).
- **Ao longo do passo** (novo no `rig`, opção, sem mudar os passos atuais): a fila de saída e o acúmulo amostrados em fatias (ex.: 1 por segundo) num arquivo por passo. Daí saem:
  - o tempo até voltar ao nível inicial;
  - o nível final do passo;
  - a tendência (inclinação).
- **Classificação:** "pico transitório" (volta ao nível inicial em ≤ X s), "ocupação residual" (nível final acima do inicial) ou "não decidido".
- **H-R1 (histerese) [hipótese]:** depois da sobrecarga, a fila de saída do S2 fica com ocupação residual.
  - Teste: sequência sobe/desce/sobe de cargas na mesma abertura, mais de 2 passos de recuperação, série temporal da fila.
  - Refutaria: volta ao nível inicial nos primeiros segundos de todos os passos de recuperação.
  - Alternativa H-R2: só pico transitório.

### 0.4 Prioridades do usuário (P0–P7) nos próximos pacotes [proposta]

A próxima campanha é o **1º protótipo do motor de calibração**, não outra matriz estática.

| prioridade | o que | como, nos próximos pacotes | sem Core? |
|---|---|---|---|
| P0 motor de exploração automática | o `autoconf` decide o próximo passo a partir do anterior (busca adaptativa já codificada) | **1º protótipo = `autoconf` no autorun** (plano `autoconf`; o boot roda sozinho uma vez por pacote, #0193). Na tecla do D6, depois, quando o usuário quiser | sim |
| P1 patamares de latência | fronteira "latência" por config | já sai do `rig varre` (cadeia p50, patamares) | sim |
| P2 fronteira 120–124 µs/mf | refino por bissecção entre a última carga boa e a 1ª que muda qualquer fronteira, até 0,5 µs/mf | `autoconf`: refino por fronteira (hoje só pela integridade) | sim |
| P3 agregação como indicador antecipado | n > N e chamadas por microquadro por passo; traço com mf_T10 − mf_T1 e `s − done` (H-ônibus) | `autoconf` lê o histograma do `rig`; traço nos passos da fronteira | sim |
| P4 recuperação após sobrecarga | controle negativo (1º passo com perda) seguido de 3 passos de carga 0 com série temporal da fila | `rig`: amostragem da fila ao longo do passo (0.3); `autoconf`: critério de recuperabilidade | sim |
| P5 configuração candidata | critério 0.2 com distâncias às 5 fronteiras | `autoconf` (relatorio.txt, sugestao.cfg) | sim |
| P6 finalistas 5 e 30 min | passos longos contínuos | `rig ac=1` já aceita seg até 450 s; 30 min pede passo maior ou passos encadeados sem pausa | 5 min sim; 30 min contínuos pedem mudança no `rig` (userspace) |
| P7 perfil calibrado persistido e reutilizado | `/state/audio.cfg` (+ `audio_ultima_boa.cfg`) lido pelo `rig` e pelos apps | `autoconf aplica` já grava | sim para `rig`/apps; **Core** para o kernel normal ler a config no boot |

**Proposta de pacotes:**
- **1º protótipo:** `autoconf` em modo protótipo, 192 kHz, Quantum na mesma porta.
  - N = 1 microquadro, S1 e S2, guarda 0.
  - Grade grossa 0/60/100/120 µs/mf, refino 120–124 por fronteira, controle negativo + 3 passos de recuperação com série temporal, traço nos passos da fronteira.
  - Limite de ~60 min. Roda pelo autorun.
  - Validação: comparar as fronteiras achadas com o #0189/#0192 (H-AC1).
- **pacote seguinte:** finalistas em 5 min (P6) e repetição do 1º protótipo em outro boot (reprodutibilidade).
- **Depois:** 30 min (P6), 48/96 kHz (H-AC2) e o perfil no boot (P7, Core).

**O que pede Core (decisão do usuário; proposta em docs/CORE_CONTADORES_PROPOSTA.md):**
- contadores de pacotes IN/OUT e quadros por pacote IN (separar o pacote natural N+1 da fusão; integridade por pacote);
- o instante real de transmissão do OUT (hoje o MFINDEX é lido quando a thread trata a conclusão);
- a config lida no boot pelo kernel normal (P7).
- O resto (P0–P6) cabe em espaço de usuário (`rig` + `autoconf`).

## 1. Método de busca

**Variáveis:**
- N (bloco): 1, 2 e 4 microquadros;
- guarda: 500, 250, 125 e 0 µs;
- modo: S2 e S1.
- A taxa e a interface são o setup: fixas durante a busca, escolhidas pelo usuário ou todas as aceitas.
- A **carga sintética C2** (µs por microquadro, aplicada por quadro; P2 do #0189) mede quanto processamento cabe.

**Fases (busca adaptativa, não a grade inteira) [proposta]:**

| fase | o que faz | duração por cenário | parada |
|---|---|---|---|
| 0. Descoberta | lê interface, controlador xHCI, porta e taxas aceitas; mede a **config atual** 60 s sem carga e a grava como "última boa" | 60 s | setup sem áudio = "não decidido" |
| 1. Piso | para cada N e modo, desce a guarda de 500 → 0 sem carga | 30 s | 1ª guarda que falha (com 1 repetição para confirmar) |
| 2. Envelope | para cada (N, guarda, modo) que passou na fase 1, bissecção da carga entre 0 e 100% da janela, até 1% da janela (~7 passos) | 60 s | maior carga que cumpre todos os critérios do item 2 |
| 3. Confirmação | os 3 finalistas na carga de operação (envelope − margem), **contínuos**, em 3 aberturas independentes | 5 min | todos passam, ou o finalista sai |
| 4. Verificação no boot (opcional) | o escolhido, 60 s, no boot seguinte | 60 s | se falhar, a confiança cai e volta a sugestão anterior |

- **Ordem:** S1/S2 alternados, quem começa alterna. O estado das filas é registrado antes de cada passo.
- **Tempo:** limite de 90 min (configurável). Na etapa 1, cada passo de 60 s tem N ≈ 264 cliques e p99 exploratório. Na fase 3, 5 min × 3 aberturas ≈ 4000 cliques, o suficiente para um p99 estável.

## 2. Critério de decisão (explícito e auditável)

Cada regra é gravada no relatório com os números que a decidiram.

1. **Integridade (eliminatória):** 0 perdas, 0 underruns, sequência e bit a bit OK, 0 cliques sem retorno. Com o P5: pacotes IN esperados = recebidos, OUT submetidos = concluídos, 0 duplicados ou inseridos.
2. **Estabilidade das filas (eliminatória):** sem tendência de crescimento na rodada; máximo abaixo de um teto definido (ex.: 2 microquadros); recuperação depois do controle negativo.
3. **Previsibilidade (eliminatória):** o p50 da cadeia não muda de patamar entre aberturas além de 125 µs; jitter dentro do patamar ≤ 10 µs.
4. **Envelope (P6-C) com margem:** carga de operação = envelope − margem (padrão: 1 degrau da bissecção e ≥ 5% da janela). A meta mínima de orçamento é do usuário (padrão: 50% da janela).
5. **Escolha:** entre os que passam em 1–4, o menor **p99 da cadeia na carga de operação**, com N ≥ 1000 (fase 3).
6. **Desempate:** maior envelope, depois menor guarda, depois menor N, depois S2.
7. **"Não decidido"** em vez de chute quando:
   - nenhum cenário passa;
   - os finalistas empatam dentro do erro;
   - o tempo acaba;
   - falta uma métrica obrigatória.

## 3. Métricas que o LeanOS precisa medir sozinho

| métrica | hoje | o que falta |
|---|---|---|
| latência da cadeia (clique: p50, p95, p99, máx) | **[existe]** `rig varre` | **[instrumento]** cliques brutos para percentis agrupados; passos > 30 s |
| jitter, patamares, transições | **[existe]** | — |
| quadros recebidos, processados, escritos, na fila, recusados; perdidos na entrada e na saída | **[existe]** | — |
| sequência e saída = entrada bit a bit | **[existe]** (OK/FALHA) | **[instrumento]** contar descontinuidades, duplicações e inserções |
| erros e underruns do driver | **[existe]** `audio_info` | — |
| **pacotes IN esperados × recebidos; OUT submetidos × concluídos; quadros por pacote IN; overruns** | **não** | **[Core]**: contadores atômicos no driver, sem alocação nem log no caminho crítico. **Pré-requisito**: sem eles o método não decide só pela ausência de cliques perdidos |
| fila do anel e acúmulo durante o passo | **[existe]** | **[instrumento]** estado das filas antes do passo |
| custo por chamada, tamanho dos blocos, traço T1..T10 | **[existe]** | — |
| ocupação do núcleo (ocioso) | parcial (traço [T7e−T3]) | **[instrumento]** tempo fora do bloco no laço do `rig` |

**Estatística:**
- o p99 só conta com N ≥ 1000 na decisão; abaixo disso é exploratório e só orienta a busca;
- o p99,9 pede N ≥ 10 000 (não entra na decisão);
- aberturas com patamares diferentes não são agrupadas antes de comparadas.

## 4. Segurança

- **[proposta]** Nunca aplica sozinho: grava a sugestão, e quem aplica é o usuário (item 5).
- A config atual é salva como "última boa" antes de começar. Ao terminar, por sucesso, falha ou tempo, o fluxo volta a ela.
- Cada cenário tem vigia (passo + 30 s, como o `rig` já faz). Se o áudio morrer, o cenário é marcado "derrubou o fluxo" e não é sugerido.
- Controle negativo sempre seguido de verificação de recuperação. Sem recuperação, a busca para e devolve "não decidido".
- Sem DSP real, sem concorrência USB, sem mexer no xHCI, sem aumentar a guarda automaticamente fora da busca, sem buffering escondido.

## 5. Saída e aplicação

- **Onde grava:** `/dados/autoconfig/<data-hora>/`
  - `relatorio.txt`: setup, matriz planejada × executada × colhida, cada regra com os números, finalistas, a escolha ou "não decidido", e o que não foi medido;
  - `cenarios.csv`: dados brutos, uma linha por passo;
  - `sugestao.cfg`: `rate=`, `block=`, `guarda=`, `modo=`, mais `confianca=`:
    - **alta:** 3 aberturas e verificação no boot;
    - **média:** só 3 aberturas;
    - **baixa:** não é sugerida como padrão.
- **Aplicação:** tecla do app `autoconf` → "aplicar sugestão" → grava `/state/audio.cfg`. O `rig` e os apps de áudio leem na partida **[proposta, sem Core]**. Para valer como padrão do kernel normal no boot: **[Core]**.
- **Na tela:** só `n/N descrição` por passo e o resultado final.

## 6. Como validar o método com os nossos dados

- **192 kHz, Quantum** (usb0 xhci0 porta 2, cadeia vazia), contra o #0189 e a etapa 1 do P4 (#0191).
  - **H-AC1 [hipótese]:** o AutoConfig, sem saber do resultado, chega a S2, N = 24 e guarda 0, com envelope a 122–123 µs/mf e carga de operação ≤ 118 µs/mf com a margem padrão.
  - Refutaria: outro finalista, ou um envelope fora de 120–124, nas mesmas condições.
  - Teste: rodar o AutoConfig 2 vezes (2 boots) e comparar com o #0189 e o #0191.
- **48 e 96 kHz:** não há campanha LCPC equivalente. O método é validado pela reprodutibilidade: 2 boots, mesmo finalista. As medidas conhecidas de 48/96 (#0175 e seguintes, piso sem carga) servem de checagem do piso.
  - **H-AC2 [hipótese]:** o teto por microquadro escala com a duração do microquadro (125 µs nas três taxas), e o envelope em µs/mf é parecido.
  - Refutaria: envelope muito diferente entre taxas na mesma interface.
- **Calibração:** limites de jitter, margem e teto de fila saem do #0189 e da Fase 2, gravados como parâmetros com origem, não como números escondidos.
- **H-AC3 [hipótese]:** o piso (carga 0) e o envelope escolhem configurações diferentes. Por isso o critério usa o envelope.

## 7. O que cabe sem mudar o Core

- **Cabe [proposta + instrumento]:**
  - o app `autoconf` (com ícone) e a busca;
  - o `rig` como medidor, com:
    - passos contínuos > 30 s;
    - estado das filas antes de cada passo;
    - cliques brutos;
    - contagem de duplicações e inserções;
    - tempo fora do bloco;
  - relatório, sugestão e aplicação para o `rig` e os apps.
- **Exige Core:**
  - contadores de pacote IN/OUT e de quadros por pacote, mais overruns: **pré-requisito da decisão sem humano**;
  - a config lida no boot pelo kernel normal.
- Se o usuário não liberar o Core, o AutoConfig roda com a limitação declarada no relatório. Nesse caso a confiança fica no máximo "média", e o motivo é escrito.

### Pacote dos degraus (branch pacote-nam, 2026-12-06 09:30)

- **rig:**
  - `cadeia=pacote` liga o S2 (bloco variável) com os plugins do pacote, até `blk()` quadros por chamada;
  - `pacote=<pasta>` escolhe o pacote no `rig vivo`;
  - plugin de bloco fixo na cadeia faz o passo de S2 sair `bloco s2na`, que o autoconf descarta.
- **Plugins `nam` e `ir`:** saiu o `FLAG_BLOCK_IS_ARG` (decisão da gestora 09:24) e o host aceita n ≤ max_block por chamada.
  - O NAM com n variável é bit a bit igual ao bloco 64 (teste `variable_n_per_call_is_bit_identical`).
  - O IR aceita 6/12/24/48 com o `Hib`: cabeça direta de 16 taps mais a cauda num `LongConvolver` de bloco 16 com FIFO.
    Latência zero e n variável bit a bit igual ao fixo (teste `usb_aligned_blocks_match_direct_convolution`). Em bloco
    potência de 2, n diferente do bloco sai em silêncio.
- **autoconf `degraus=`:** D0 vazia, D1 ganho, D2a NAM Lite, D2b NAM Full, D2c IR de caixa, D3 NAM Full + IR.
  - 8 rodadas com a ordem dos degraus sorteada; S1 N=1mf (bloco 6) e S2 pareados; cargas 0 e 62,5 µs/mf.
  - Saídas: `degraus.txt`, `degraus.csv` (formato do Lab + `degrau`, `custo_p99_9_us`, `custo_max_us`) e `resumo.txt`
    (pareado S2−S1, degrau − D0 na mesma rodada, custo da cadeia por bloco).
- **Sessões e plano:**
  - `testes/nam` com os pacotes `lite`, `full`, `ir` e `namir`; o modelo e a IR vêm de /rig e ficam só no cartão local;
  - plano `nam`: semente, `plugins_custo_bloco` (inscenity 45d8331) e nam (~65 min).
- **H-ir6 (o IR cabe no bloco 6):**
  - sustenta: cabeça de 16 MAC por amostra mais uma FFT de 32 a cada 16 amostras;
  - refutaria: custo P99,9 do D2c acima de 60 µs, ou violação do microquadro;
  - teste: o próprio degrau.

### Pacote das oito cadeias (P0b, branch pacote-nam, plano `oito`)

- **D8:** um board com 8 × (NAM Full `mesa.nbn` + IR de caixa), executado em conjunto no laço de áudio (não é soma de p99).
- **Sessão `testes/oito`:**
  - `rig sim` em bloco 6 de D8 (custo conjunto) e de D3 (1 cadeia), N 20000 cada;
  - autoconf `degraus=D0,D3,D8`, 8 rodadas, S1/S2 pareados, cargas 0 e 62,5 µs/mf.
- **H-d3 revista (Lab 09:35):** o pior bloco do D3 em bloco 6 fica entre ~20 µs (excesso 12 µs com 1 cadeia, c1a) e ~85 µs
  (excesso 76 µs sob 3 processos, c3a). A proporcionalidade 64→6 não vale para custo fixo por bloco (partições da FFT,
  chamada do plugin, cópia).
  - sustenta: o p50 do carga_real (86,0 µs em bloco 64) acima da média (76,0 µs); o octave não escala;
  - refutaria: `custo_d3_b6` com p50 ≈ 8 µs;
  - teste: p50 do `rig sim` de D3 em bloco 6 (acima de ~15 µs indica custo fixo). Pior por TEMPO: `custo_max_us` por
    chamada de 15 s no `degraus.csv` (bloco 6 = 8000 blocos/s, 10,7× o bloco 64).
- **H-d8 (8 cadeias cabem em 125 µs no bloco 6):**
  - sustenta: N/A até medir; a projeção linear (8 × D3) passa de 125 µs se o típico do D3 for > ~15 µs;
  - refutaria: p50 do `custo_oito_b6` acima de 125 µs, ou degrau D8 não íntegro;
  - teste: `custo_oito_b6` e o degrau D8 no laço real.
