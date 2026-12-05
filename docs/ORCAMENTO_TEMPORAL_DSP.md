# Orçamento temporal para DSP: S1 (bloco fixo) × S2 (bloco variável) a 192 kHz

Pergunta do usuário: qual arquitetura oferece **mais tempo de processamento para o mesmo limite de latência total**, sem sacrificar
integridade nem previsibilidade? Textos de origem: `lab/experimentos/LCPC_S1_S2_orcamento_absoluto.md` e
`lab/experimentos/LCPC_reexecucao_0184.md`. Os dados detalhados de cada pacote ficam em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md);
este documento junta as conclusões e responde às questões da seção 11 do texto de reexecução.

Regra de leitura: dado medido é dado. Toda interpretação é hipótese, com o que a sustenta, o que a refutaria e o teste que decide.

## Situação (2026-12-04)

| pacote | roteiro | estado | passos planejados / executados / colhidos | uso |
|---|---|---|---|---|
| #0184 | rig_lcpc1 | **dado parcial**: o `sh` cortou a lista de cargas | 251 / 83 / 83 (78 de dados) | registro; não decide H1/H2 |
| #0189 | rig_lcpc1b | pronto (roteiro + QEMU + commit), montagem depois de "gravado #0188" | 287 / — / — | reexecução completa do #0184 |

## Conclusão até agora (só #0184, parcial)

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
  - planejados 287 (276 de dados);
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

## Hipóteses em aberto (do #0184)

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

## O que não cabe no #0189 (instrumentação futura)

- **Microquadro de saída usado × pretendido, por quadro (D):**
  - o traço tem MFINDEX nos eventos do kernel, mas não casa cada quadro com o microquadro em que saiu;
  - falta o índice do quadro na conclusão do OUT.
- **Ocupação das filas por quadro:**
  - hoje só a fila de saída na escrita (`varre_decomp`, µs) e o acúmulo na entrada (`varre_acumulo`), resumidos por passo.
- **Integridade:**
  - a sequência e o bit a bit (hash por posição) cobrem a saída da cadeia;
  - não há contagem de duplicações ou inserções por pacote N+1, nem amostras em fila no fim do passo.
  - Ausência de cliques perdidos não prova integridade integral; a limitação fica declarada.
- **LATE_JUMP:** o rig não tem esse contador. O mais próximo é `transicoes_entre_patamares` por passo.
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
