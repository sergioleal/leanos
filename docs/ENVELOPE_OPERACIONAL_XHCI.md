# LeanOS: piso de latência reproduzível e envelope operacional do xHCI (Quantum ES 2)

Diretiva do usuário, recebida em 2026-12-04 pela sessão gestora.

## Objetivo
- Um piso de latência REPRODUZÍVEL com a cadeia vazia.
- As condições em que ele se sustenta sob carga concorrente crescente.
- Um driver que preserve a previsibilidade num ambiente USB compartilhado.

## Escopo
- Só a cadeia vazia: sem NAM, IR, efeitos nem DSP.
- Taxas de 48, 96 e 192 kHz; as fracionárias ficam fora por decisão do usuário.
- Guarda 0.
- As implementações anteriores ficam como referência.

## Etapas (ordem proposta: P2 → P4 → P3 → P5 → P6 → P7/P8 → P9)

| Etapa | O que | Código novo | Do usuário | Estado |
|---|---|---|---|---|
| P2 | S0 direto × S1 cadeia vazia com bloco fixo × S2 com bloco variável (os quadros que de fato chegaram). O S2 elimina a espera de formação do bloco? Usa a mesma oportunidade de transmissão do direto? Exige integridade e sequência das amostras, N+1 tratado naturalmente, sem perda, duplicação nem inserção, filas controladas, compatível com ~22 ppm. Medir separados a espera, o processamento e a submissão. | `bloco=var\|ab` no rig (feito, commit 6d52681) | gravar e rodar o #0178 | #0178 montado e não gravado |
| P4 | LATE_JUMPS = N exatamente (6/12/24) na guarda 125 µs do #0176: vem da inicialização ou do regime? É causado por N? Tem a ver com a deriva ou com o N+1? É violação real de prazo ou característica do agendador? EXPLICAR antes de mudar qualquer comportamento. | registro por pulo no kernel (instante, done/safe/cursor, quadros esperando, N+1 próximo; início × regime) | nada (vai junto com o P3) | a fazer |
| P3 | Patamar de ~125 µs entre aberturas do fluxo: 30 reaberturas seguidas por taxa e 10 boots independentes por taxa. Identificar os patamares, correlacioná-los com a fase dos microquadros, instrumentar a sequência de inicialização (endpoints, filas, feedback, primeiras transferências) e procurar como escolher o menor patamar de forma determinística. Separar a variação de boot da variação de abertura. | reabertura em laço no rig; fase do microquadro na abertura; reboot automático com estado em /dados (se aprovado) | aprovar o reboot automático, ou ligar e desligar o Pi 10 vezes | pergunta ao usuário |
| P5 | Estabilidade prolongada (60 s, 5 min, 30 min e 2 h para os finalistas), 3 taxas, guarda 0: p50/p95/p99/p99,9/máx, distribuição completa, jitter, erros USB, under/overruns, perdas e cliques, LATE_JUMPS, violações de prazo, fila mín/média/máx, maior intervalo sem atendimento, deriva, contagem N−1/N/N+1. Janelas de aquecimento, medição e encerramento separadas. Explicar os ~550 mil pacotes IN contra os 480 mil microquadros de 60 s. Checar a consistência dos percentis e contadores. | janelas e contadores no rig/kernel | deixar rodar (~2,5 h) | depois do P2 e do P3 |
| P6 | Topologia: para cada porta do Pi 500, xHCI, porta raiz, velocidade, caminho, interrupter, Event Ring, afinidade de IRQ e hubs (medido, nunca inferido por cor ou posição). A Quantum em cada porta compatível. | mapa completo da topologia | mover a Quantum entre as posições 1, 2 e 3, um pacote por posição | a fazer |
| P7 | Envelope do xHCI: topologias (sozinha, com outro aparelho no mesmo xHCI, em outro xHCI, via hub USB2/USB3 com e sem fonte) e concorrência progressiva, com carga em valores absolutos (MB/s, transações/s, eventos/s, IRQs/s) a 0/10/25/50/75/90/100% da capacidade sustentada medida. Curvas de degradação × carga. Limites medidos, não presumidos. | geradores de carga; drivers que faltam (ver abaixo) | hubs, teclado extra, aparelho MIDI USB, pendrive/SSD | a fazer |
| P8 | Gargalos: quando degradar, achar a camada (barramento, agendamento do xHCI, anéis, IRQ, moderação, DMA, PCIe RP1↔BCM2712, memória, núcleos, locks, filas do áudio). Distinguir saturação física, limite do protocolo, limite do driver e limite da instrumentação. | correlação de eventos | o mesmo do P7 | a fazer |
| P9 | Evolução do driver, uma mudança por vez contra a referência: interrupters e Event Rings por classe, afinidade de IRQ, prioridade isócrona, limite de trabalho não-áudio por ciclo, moderação seletiva, menos locks e cópias, reposição antecipada. Antes, verificar o que o RP1/xHCI suporta. | sim | nada | depois do P8 |

## O que o driver suporta hoje (2026-12-04)
- **Suporta:** hubs (classe 9, até 5 níveis, com Transaction Translator), teclado HID boot, MIDI (classe 1/3) e áudio USB (a Quantum).
- **O áudio já tem um interrupter próprio:** o interrupter 1, com Event Ring próprio, lido só pela thread de áudio.
- **Não suporta:** mouse, armazenamento USB (mass storage), webcam (UVC), touchscreen, nem uma 2ª interface de áudio junto com a Quantum.
- **Consequência:** o P7 começa pelo que já tem driver (hub, teclado, MIDI). Armazenamento e 2ª interface de áudio são código novo grande, a decidir com o usuário.

## Princípios
- Não aumentar a guarda para esconder um problema.
- Não reservar o controlador inteiro como solução sem provar que é necessário.
- Banda não é previsibilidade.
- Atraso eletrônico não é espera por oportunidade de transmissão.
- Uma variável por vez.
- Ausência de underrun não prova ausência de degradação.
- Melhor resultado observado não é resultado reproduzível.
- Não mascarar falha de script nem exit code.
- Não montar nem gravar mídia sem autorização (coordenar com a gestora).

## Reports
- **Formato:** conclusão; o que rodou (pacote e commit); configuração exata; resultados; comparação com a referência (diferença em µs); interpretação; hipóteses não confirmadas; siglas; não medido/pendente.
- **Classificação explícita:** confirmado × indício × hipótese × proposta.
- **Resultados por taxa:** vão em [TAXAS_CONSOLIDADO.md](TAXAS_CONSOLIDADO.md) e em [resultados_quantum.json](resultados_quantum.json).
- **Bloco variável:** [DSP_BLOCO_VARIAVEL.md](DSP_BLOCO_VARIAVEL.md).
