# AutoConfig: o LeanOS descobre a própria configuração ótima (proposta, 2026-12-05)

**Reenquadramento do usuário (06:25):** "Não queremos mais descobrir a configuração ótima do LeanOS. Queremos ensinar o LeanOS a
descobrir sua própria configuração ótima."

O produto é um **procedimento que roda no LeanOS**, em qualquer setup (interface, frequência, topologia USB). Ele mede por conta própria
e decide sem humano. As campanhas LCPC (#0189) e a Fase 2 viram **dados de validação e de calibração do método**; não são a resposta.

Esta é **só a proposta**: nada será codificado antes do ok do usuário. Na fila, vem logo depois do #0191.

Classes: **[proposta]**; **[existe]** já existe no código; **[instrumento]** mudança no `rig` (espaço de usuário); **[Core]** mudança no
kernel (decisão do usuário); **[hipótese]**.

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
