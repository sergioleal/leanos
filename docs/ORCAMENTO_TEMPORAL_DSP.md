# Orçamento temporal para DSP: S1 (bloco fixo) × S2 (bloco variável) a 192 kHz

Pergunta do usuário: qual arquitetura oferece **mais tempo de processamento para o mesmo limite de latência total**, sem sacrificar
integridade nem previsibilidade? Textos de origem: `lab/experimentos/LCPC_S1_S2_orcamento_absoluto.md` e
`lab/experimentos/LCPC_reexecucao_0184.md`. Os dados detalhados de cada pacote ficam em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md);
este documento junta as conclusões e responde às questões da seção 11 do texto de reexecução.

Regra de leitura: dado medido é dado. Toda interpretação é hipótese, com o que a sustenta, o que a refutaria e o teste que decide.

## Situação (2026-12-05, 12h)

| pacote | roteiro | estado | passos planejados / executados / colhidos | uso |
|---|---|---|---|---|
| #0184 | rig_lcpc1 | **dado parcial**: o `sh` cortou a lista de cargas | 251 / 83 / 83 (78 de dados) | registro; não decide H1/H2 |
| #0189 | rig_lcpc1b | **colhido e analisado** (out/testes/20261204-222549/rig_lcpc1b) | 287 / 287 / 287 (282 de dados; traços 91/91/91/13) | resultado da fase 1 |
| #0191 | rig_lcpc2 | **FALHA do instrumento, sem dado de carga** (out/testes/20261205-100120/rig_lcpc2): o vigia do `rig` cortou o 1º passo de 30 s em 28 s nas 3 aberturas (`vivo_travou`) | 64 / 1 (troca de taxa) / 0 | não é resultado S1/S2; corrigido no `rig` e repetido no pacote seguinte |
| #0192 | rig_lcpc2 | **colhido e analisado** (out/testes/20261205-113525/rig_lcpc2; OK 17/17) | 64 / 64 / 64 (60 de dados; 21 traços por abertura) | etapa 1 do P4: 24 variantes íntegras a 0–123 µs/mf; 124 inválido 6/6; recuperação 5/6 (TAXAS_CONSOLIDADO, seção #0192) |

## Conclusão (#0189, fase 1 completa)

Configuração de todos os números: Quantum ES 2 em usb0 xhci0@0x1f00200000 porta 2, 192 kHz, N = 24, cadeia vazia, guarda 0,
8,4 s e ~37 cliques por passo, 3 aberturas × 3 repetições por carga. Detalhes e tabelas: seção do #0189 no [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md).

- **Dado:** o S2 não espera para começar o bloco ([T3−T2] p50 = 0 µs em 114 de 114 passos válidos); o S1 espera 125–126 µs (113 de 113).
- **Dado:** na cadeia medida, 108 pares válidos: S2 abaixo em 57, igual em 38, acima em 13. Mediana −125 µs, média −69 µs.
- **Dado:** o teto é o mesmo: 123 µs/mf válido e 124 inválido nos dois modos e nas 3 aberturas.
- **Veredito pré-registrado** (regra: cada um dos 3 passos válido e com p50 ≤ L + 5 µs): S2 dominante em 1250, 1375, 1500, 1625 e 2000 µs. Indeciso em 1750 µs (c2a: S1 123 × S2 122 µs/mf).
  - Pela mediana dos 3 passos, 1750 µs vira S2 ≥ S1, e a c2a S2 atende 1250 µs no limite exato (mediana 1250).
  - A regra ambígua e as 12 células que mudam estão nas correções de 2026-12-05 do TAXAS.
- **Correções de 2026-12-05** (detalhe no TAXAS):
  - host: S1 maior em 48, igual em 59, S2 maior em 1 (108). É um critério diferente da cadeia (57/38/13);
  - fusão efetiva (n ≥ 26) a 123 µs/mf: 27,9%, contra 0,91% de n = 25, que é ambíguo;
  - o p99 de 37 cliques por passo é EXPLORATÓRIO;
  - integridade por pacote: não instrumentada (limitação).
- **Leitura (hipótese):** o S2 dá latência menor ou igual, quase nunca maior, abaixo de ~120 µs/mf. Não dá mais carga no teto.
  - A escolha do S2 é sustentada para latência, não para capacidade máxima.
  - Ela ainda depende de validação prolongada (fim deste documento).

## Respostas às 10 questões (seção 11)

1. **O S2 elimina sistematicamente a espera inicial?**
   - Dado: sim no traço. [T3−T2] p50 = 0 µs em 114 de 114 passos válidos do S2, contra 125–126 µs em 113 de 113 do S1, nas 3 aberturas e em todas as cargas de 0 a 123 µs/mf.
   - Limitação: [T3−T2] é inferido pelo host, não medido na ponta.
2. **Em que condições isso reduz a latência total?**
   - Dado: host S1 +125 µs em 48 de 108 pares (igual em 59; S2 +125 em 1, c2a 123 r1). Por faixa: 0–40 µs/mf em 12 de 27; 60–100 em 2 de 27; 110–120 em 29 de 36; 122–123 em 5 de 18.
   - Hipótese H1′: reduz quando o bloco do S2 termina antes do pacote OUT de um microquadro antes. Isso acontece com carga leve, e a 110–120 µs/mf, onde o S1 sobe para 375 µs no host e o S2 fica em 250.
   - Refutaria: redução sem relação com o [T10−T8]. Teste: D (microquadro de saída por quadro).
3. **Quando a espera do S1 é absorvida?**
   - Dado: host igual em 59 de 108 pares. Nesses, o [T10−T8] do S2 fica +125 µs em 58 e o [T8−T7e] fica igual em 57: o quadro do S2 é posto antes e espera o mesmo pacote OUT.
   - Por faixa: 0–40: 15 de 27; 60–100: 25 de 27; 110–120: 7 de 36; 122–123: 12 de 18.
   - Nos 12 empates do #0184 o desenho foi o mesmo.
   - Hipótese H10: com 60–100 µs/mf a absorção é quase total. Ela também ocorre sem carga, por patamar (H6).
4. **No empate, o S2 dá mais orçamento?**
   - Dado: nos 24 empates de cadeia com host igual, o S2 deixa ~125 µs entre "posto" e "conclusão do OUT".
   - Dado: a capacidade medida no teto é a mesma (123 µs/mf).
   - Hipótese: essa folga não vira carga extra acima de 123 µs/mf, porque o limite é a vazão (125 µs de CPU por 125 µs de áudio, H5). Ela vira orçamento só nos limites apertados, onde o S1 sai do patamar antes: c2c a 1375 µs (S1 0, S2 80 µs/mf) e c2b a 1625 µs (S1 —, S2 80).
   - Teste: C3 (DSP real) com custo variável. Só com liberação.
5. **Qual o ganho absoluto em µs?**
   - Latência na cadeia (108 pares): mediana −125 µs, média −69 µs. Por par: −375 (1), −250 (14), −125 (42), 0 (38), +125 (13).
   - Host: média −54 µs.
   - Orçamento de carga (p50, mesmo limite):
     - 0 a +80 µs/mf abaixo do teto;
     - −1 ponto da grade em c2a a 1750 µs (−1 µs/mf);
     - 0 no teto.
6. **Depende da abertura?**
   - Dado: sim no nível. Sem carga, a c2b ficou 1625–1750 µs (S1) e 1375–1624 (S2); a c2a e a c2c ficaram em 1250–1500. As capacidades por limite mudam com isso (c2b não atende 1500 µs em nenhum modo).
   - O sentido da diferença é o mesmo nas 3 aberturas: S2 abaixo em 15, 20 e 22 pares; acima em 6, 3 e 4 (c2a, c2b, c2c).
   - Hipótese H6/H9: o patamar é sorteado na abertura e também entre repetições (H6 sustentada: 83% e 89% dos pontos).
   - Teste: H9 em 10 aberturas. Só com liberação.
7. **O S2 tem desvantagem de estabilidade, integridade ou previsibilidade?**
   - Integridade: nenhuma até 123 µs/mf (216 de 216 passos válidos). A 124 µs/mf o S2 perde menos (0,01% contra 0,59%), mas acumula mais fila (cadeia ~9–12,5 ms contra ~9,4–9,6 ms).
   - Estabilidade: jitter dentro do patamar 2–5 µs no S2 e 2–6 µs no S1.
   - Previsibilidade:
     - o S2 tem 0–3 violações de chamada curta (critério antigo) de 115 a 122 µs/mf, sem perda;
     - o custo máximo por chamada do S2 cresce com o bloco (até ~225 µs a 120);
     - a 123 µs/mf o S2 funde blocos (n até 49; 27,9% com n ≥ 26, mais 0,91% com n = 25, ambíguo) e o p99,9 do custo por chamada vai a 246 µs.
   - Hipótese H11: perto do teto, o S2 perde regularidade de bloco antes do S1.
8. **Há condições em que o S1 é superior?**
   - Dado: em 13 de 108 pares a cadeia do S1 fica 125 µs abaixo. 7 deles estão a 122–123 µs/mf.
   - Dado: a 120 µs/mf a mediana do S1 (1500) ficou abaixo da do S2 (1625).
   - Dado: na c2a a 1750 µs, S1 123 × S2 122 µs/mf.
   - Pelo critério pré-registrado (S1 > S2 nas 3 aberturas por mais de 1 ponto) o S1 não é superior em nenhum limite.
   - Hipótese: perto do teto (122–123 µs/mf) a vantagem do S2 some (H11).
9. **Já há evidência para escolher o S2?**
   - Hipótese sustentada por 282 passos em 3 aberturas: o S2 é preferível para latência abaixo de ~120 µs/mf, sem custo de integridade.
   - Não decide para capacidade máxima (empate no teto) nem para o p99: com 37 cliques por passo o p99 é EXPLORATÓRIO. O p99 pede N ≥ 100 e o p99,9 pede N ≥ 1000; uma estimativa estável pede 10 vezes isso.
   - Refutaria: o p99 agrupado (≥ 100 cliques por ponto) ou uma abertura longa com o S2 acima do S1.
10. **O que precisa de validação prolongada?**
    - p99/p99,9 com ≥ 1000 cliques por ponto (~200 s por passo) a 0, 60, 100, 118 e 122 µs/mf;
    - a fronteira 120–123,5 µs/mf em passos finos, com mais repetições (H11);
    - D: microquadro de saída usado × pretendido por quadro (H1′, H10);
    - H9: 10 aberturas (origem do patamar, H6);
    - LATE_DONE do diag por passo, porque o LATE_JUMPS é vazio com guarda 0;
    - 48/96 kHz e C3 (DSP real). Só com liberação do usuário.

## LCPC Fase 2 (texto: `lab/experimentos/LCPC_fase2.md`)

**P1 e P2: reanálise do #0189, sem pacote novo.** Detalhes e tabelas: seção "LCPC Fase 2" do [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md).

- **[código + medido] P2:** a carga sintética é aplicada por quadro (espera = carga × n / 24 em cada chamada).
  - O tempo pedido por segundo é o mesmo no S1 e no S2, com ou sem fusão. O consumido fica a +0,2 a +0,4 µs por microquadro do pedido, nos dois modos.
  - A fusão concentra a espera (bloco de 48 quadros = 2 × carga numa chamada), mas não a reduz.
  - Não houve renormalização. Os resultados do #0189 seguem comparáveis entre S1 e S2.
- **[medido] P1:** em 12 dos 13 pares favoráveis ao S1, o degrau de 125 µs está fora da janela do host (do fim do OUT ao DAC, e do ADC ao IN), não no processamento.
  - Na c2b, os 375 µs = 125 µs da espera inicial do S1 + 250 µs fora do host.
- **[hipótese] H-P1a/H-P1b:** a parte fora do host tem nível por abertura e degraus de 125 µs entre passos. No S2, uma fila de saída mais cheia faz o quadro esperar mais um pacote OUT.
  - Teste: estado das filas antes de cada rodada (instrumento no `rig`) e D.
- **[limitação]** Sem estado das filas antes do passo, sem tamanho de pacote IN/OUT por bloco e sem contador de ocioso do núcleo.

**#0191 = FALHA do instrumento (2026-12-05 10:01, sem dado de carga):**
- **[medido]** Nas 3 aberturas o `rig vivo` parou no 1º passo (aquecimento, 30 s) com `vivo_travou` "o laço não terminou em 68 s", fase 3, blocos 224 163, perdas 0, última volta do laço há 0 ms. Kernel: erros 0, underruns 0. A troca de taxa (192 kHz, 24 amostras/microquadro) e o diag passaram: FALHA 2/14.
- **[medido]** Causa no código (`rig.rs`, desde o 64b9d50): a thread vigia lia o prazo uma vez ao nascer (`secs=` do vivo, padrão 20 s → corte em 28 s) e não via o prazo por passo (seg + 30 s) que o varre arma. 224 163 blocos de 1 microquadro = 28,0 s: o laço estava vivo. No #0189 (seg = 8) o passo terminava antes.
- **Correção (só `rig`):** o vigia relê o prazo a cada volta; o prazo do passo usa o seg do passo; o varre confere o prazo usado em cada passo (`vigia=OK` no atraso.txt, `ck vigia_aN`).
- **[hipótese] H-Q1:** o QEMU não pegou porque lá a thread vigia rodou pela 1ª vez depois de o varre gravar o prazo total da varredura. Refutaria: o vigia não rodar no QEMU. Teste: `vigia=OK` no QEMU com o `rig` corrigido.

**Resultado da etapa 1 do P4 (#0192, colhido 11:35; análise completa em TAXAS_CONSOLIDADO, seção #0192):**
- **[medido]** Estabilidade por passo de 30 s (não são 60 s contínuos): as 24 variantes de 0, 100, 120 e 123 µs/mf (3 aberturas × 2 modos) são íntegras. O teto de integridade observado continua em 123 µs/mf.
- **[medido]** 124 µs/mf: inválido em 6 de 6, com perdas. Recuperação pelo critério pré-registrado: 5 de 6. a1 S2 voltou 125 µs acima. A fila PCM máxima do S2 na recuperação foi ~21–23× a dos passos de 0 iniciais (H-R1/H-R2).
- **[medido]** Pares válidos: 27. Cadeia: S2 menor 13, igual 12, maior 2. Host: S2 maior em 0.
- **[medido]** A 123, os dois modos usam o mesmo microquadro OUT (mf_T10 − mf_T1 = 4) e têm o host p50 = 502 µs. Os blocos n > 24 do S2 sobem de ≤ 0,008% (até 120) para 37–39% (H-ônibus e alternativas).
- **Próximo [proposta]:** grade fina 120–123,5 com traço e `ac=1` (H-ônibus, H2–H4); recuperação com série temporal da fila (H-R1); 5 min nas variantes íntegras (P6).

**P4, etapa 1 = #0192 (`rig_lcpc2`, repetição do #0191 com o `rig` corrigido), como foi planejada:**
- **Escopo:** 192 kHz; cargas 0, 100, 120 e 123 µs/mf; 60 s por variante (2 passos de 30 s); ordem S1/S2 alternada; mesma abertura nos pares; 3 aberturas.
- **Controle negativo:** 124 µs/mf, 30 s por variante, seguido de carga 0 para verificar a recuperação.
- **Tamanho:** 64 passos de tela, 60 de dados; ~35 min; limite 3000 s.
- **Critérios pré-registrados:** no `teste.sh`.
- **[limitação]**
  - o passo do `rig` vai até 30 s: as etapas de 5 e 30 min contínuos exigem mudar esse limite (instrumento; decisão do usuário);
  - o estado das filas antes de cada rodada não é registrado.
- **Fora (próximas etapas, depois do resultado da etapa 1):** 5 min e 30 min; fronteira fina 120–123,5; boots independentes.

## Conclusão provisória anterior (só #0184, parcial; mantida como registro)

- **Espera inicial do bloco** ([T3−T2], p50 por passo, ~9600 blocos por passo):
  - S1: 125 µs em 38 de 38 passos válidos;
  - S2: 0 µs em 39 de 39.
- **Latência no host** ([T10−T1]), 33 pares em C2: o S1 fica 125 µs acima do S2 em 21 pares e igual em 12; em nenhum par o S1 fica abaixo.
- **Cadeia medida no aparelho** (clique, p50), mesmos 33 pares: o S2 fica abaixo em 17 (−125 µs em 13, −250 µs em 4), igual em 10 e acima em 6 (+125 µs).
- Com 1 passo por ponto e sem 122–126 µs/mf, o #0184 não decide H1 nem H2. Ele sugere duas coisas distintas, como hipóteses:
  - o S2 elimina a espera inicial;
  - essa eliminação nem sempre chega à latência total.

## O que o #0189 (rig_lcpc1b) mede

- **Condições do #0184, sem mudança:**
  - Quantum ES 2 em usb0 xhci0@0x1f00200000, porta 2 (posição 3 com a posição 1 vazia);
  - 192 kHz (N = 24), cadeia vazia, guarda 0, modo tardio, prime=0, fila=1, tela=0;
  - S1/S2 alternados na mesma abertura, aquecimento S1 descartado;
  - traço T0–T10 e integridade em todos os passos.
- **Sem mudança no caminho de áudio, nos algoritmos S1/S2, no agendamento nem no xHCI.**
  - O que mudou foi o `sh`: buffer maior e erro explícito, em vez de corte calado.
  - E o `rig`: lista de cargas lida de arquivo (`atrasos=@arquivo`) e contagem de passos para o roteiro conferir.
- **Carga C2** (espera proporcional aos quadros da chamada, em µs por microquadro de áudio):
  - 15 cargas: 0, 20, 40, 60, 80, 100, 110, 115, 118, 120, 122, 123, 124, 125 e 126;
  - na ordem subindo, descendo, subindo, ou seja, 3 repetições por ponto na mesma abertura;
  - 3 aberturas.
- **Carga C1** (espera fixa por chamada) em 1 abertura (0, 20, 40, 60, 120 e 124 µs), para ligar ao #0182.
- **Passos:**
  - planejados 287 (282 de dados), executados 287, colhidos 287;
  - 8,4 s e ~37 cliques por passo;
  - ~51 min, com limite de 3600 s.
- **Conferência** (FALHA se encolher):
  - cargas lidas e passos executados (`conta=` no `atraso.txt`);
  - arquivos de traço colhidos.
- **Atraso efetivamente consumido:** o rig mede o custo de cada chamada (`custo por bloco` p99,9/máx na linha `varre`) e o tamanho de cada bloco (`varre_blocos`).

## Leitura planejada (fixada antes de medir)

- **Limites absolutos:** L0..L4 = 1250, 1375, 1500, 1625 e 1750 µs. Também se informam os pré-registrados do rig_lcpc1 (1250, 1375, 1500, 1750 e 2000 µs).
- **Por limite, abertura e modo, separadamente:** a maior carga que respeita o limite
  - na mediana dos 3 passos;
  - no p99 dos cliques juntos (N ≥ 100);
  - em todas as observações (máximo);
  - e sem perdas, underruns nem violações do microquadro.
- **"Não atendido"** (nem na carga 0) é diferente de orçamento zero. Atender o topo da grade (126 µs/mf) dá um **limite inferior** do orçamento, não o máximo.
- **Orçamento relativo:** a maior carga sem mudar o patamar da carga 0 do mesmo modo e abertura (degrau = +62 µs ou mais).
- **Fronteira 122–126:** primeira mudança de patamar, jitter, percentis, transições entre patamares, violação, underrun, perda, acúmulo. Não se presume monotonia.
- **Empates:** em cada par com cadeia igual, decompor [T3−T2], [T8−T7e] e [T10−T8] para ver onde o S2 perdeu o microquadro que ganhou na entrada.
- **Tabela por abertura** (seção 8 do texto), sem agregar aberturas antes.

## Hipóteses do #0184 (registro; a situação no #0189 está nas respostas acima e no TAXAS)

- **H1 (latência total):** o S2 usa uma oportunidade de saída anterior.
  - Sustenta: [T10−T1] do S1 +125 µs em 21 de 33 pares.
  - Contra: igual em 12 de 33 pares.
  - Teste: as repetições do #0189; depois D (MFINDEX por quadro).
- **H2 (orçamento):** com a mesma latência, o S2 sustenta mais carga antes de mudar de patamar.
  - Sustenta: nos limites apertados (1250/1375 µs), o S2 atendeu onde o S1 não atendeu (#0184, 1 passo por ponto).
  - Refutaria: no #0189, o S1 com capacidade maior que a do S2 nas 3 aberturas em algum limite.
  - Teste: #0189.
- **H10:** sob carga de 60–100 µs/mf, o S2 perde na saída ([T10−T8] +125 µs) o microquadro que ganhou na entrada. Teste: #0189.
- **H9/H6:** o patamar de entrada é sorteado por passo ou abertura, fora do host. Teste: as repetições dentro da abertura (#0189).

## O que o #0189 não cobre (instrumentação futura)

- **Microquadro de saída usado × pretendido, por quadro (D):**
  - o traço tem MFINDEX nos eventos do kernel, mas não casa cada quadro com o microquadro em que saiu;
  - falta o índice do quadro na conclusão do OUT.
- **Ocupação das filas por quadro:**
  - hoje só a fila de saída na escrita (`varre_decomp`, µs) e o acúmulo na entrada (`varre_acumulo`), resumidos por passo.
- **Integridade:**
  - a sequência e o bit a bit (hash por posição) cobrem a saída da cadeia;
  - não há contagem de duplicações ou inserções por pacote N+1, nem amostras em fila no fim do passo.
  - Ausência de cliques perdidos não prova integridade integral; a limitação fica declarada.
- **LATE_JUMP:** desde o #0189 o rig imprime LATE_JUMPS por passo, mas com guarda 0 ele é vazio por construção (0 nos 282 passos). O contador que importa, LATE_DONE, só sai no diag do kernel.
- **p99,9:** precisa de ≥ 1000 cliques por ponto (~200 s). Não cabe nesta grade.
- **C3 (DSP real), 48/96 kHz, H9 em 10 aberturas:** só com liberação, depois de consolidar 192 kHz.

## Siglas

- **S1:** bloco fixo de 1 microquadro (N = 24 quadros a 192 kHz).
- **S2:** bloco variável.
- **C1:** espera fixa por chamada.
- **C2:** espera proporcional aos quadros da chamada (µs por microquadro de 125 µs).
- **µs/mf:** µs de espera por microquadro de áudio.
- **T1..T10:** eventos do traço do host:
  - T1: IN tratado;
  - T2: app leu;
  - T3: bloco começa;
  - T7e: escrita;
  - T8: quadro posto no OUT;
  - T10: conclusão do OUT.
- **Cadeia:** clique medido na Quantum pela passagem (latência medida, não estimada).
