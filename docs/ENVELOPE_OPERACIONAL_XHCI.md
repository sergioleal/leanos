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
| P2 | S0 direto × S1 cadeia vazia com bloco fixo × S2 com bloco variável (os quadros que de fato chegaram). O S2 elimina a espera de formação do bloco? Usa a mesma oportunidade de transmissão do direto? Exige integridade e sequência das amostras, N+1 tratado naturalmente, sem perda, duplicação nem inserção, filas controladas, compatível com ~22 ppm. Medir separados a espera, o processamento e a submissão. | `bloco=var\|ab` no rig (feito, commit 6d52681) | nada | #0178 e #0181 rodados e consolidados: dado: [T10−T1] 252 → 127 µs (32/32 passos) e cadeia −125 µs em 23 de 36 pares; hipóteses H1–H5 (S2 economiza 1 microquadro no host), integridade OK; #0182 (atraso sintético): S1 sem perdas a 120 µs e com perdas a 125 µs nas 3 taxas; S2 sem perdas até 250 µs, cadeia subindo em degraus; leitura em H1–H5 (orçamento de DSP pende do atraso proporcional); ver TAXAS_CONSOLIDADO.md |
| P4 | LATE_JUMPS = N exatamente (6/12/24) na guarda 125 µs do #0176: vem da inicialização ou do regime? É causado por N? Tem a ver com a deriva ou com o N+1? É violação real de prazo ou característica do agendador? EXPLICAR antes de mudar qualquer comportamento. | registro por pulo no kernel (instante, done/safe/cursor, quadros esperando, N+1 próximo; início × regime) | nada (vai junto com o P3) | #0179 rodado e consolidado (hipótese sustentada por 6 de 6 rodadas): eventos tardios só nos primeiros 10 s do fluxo, ≈ N por rodada, 0 entre 10 e 60 s; ver TAXAS_CONSOLIDADO.md |
| P3 | Patamar de ~125 µs entre aberturas do fluxo: 30 reaberturas seguidas por taxa e 10 boots independentes por taxa. Identificar os patamares, correlacioná-los com a fase dos microquadros, instrumentar a sequência de inicialização (endpoints, filas, feedback, primeiras transferências) e procurar como escolher o menor patamar de forma determinística. Separar a variação de boot da variação de abertura. | reabertura em laço no rig; fase do microquadro na abertura; reboot automático com estado em /dados (se aprovado) | aprovar o reboot automático, ou ligar e desligar o Pi 10 vezes | #0179 rodado e consolidado (hipótese sustentada por 90 reaberturas + 10 boots): 4–5 patamares de 125 µs entre aberturas, boot igual a reabertura, fase gravada não separa os patamares; ver TAXAS_CONSOLIDADO.md |
| P5 | Estabilidade prolongada (60 s, 5 min, 30 min e 2 h para os finalistas), 3 taxas, guarda 0: p50/p95/p99/p99,9/máx, distribuição completa, jitter, erros USB, under/overruns, perdas e cliques, LATE_JUMPS, violações de prazo, fila mín/média/máx, maior intervalo sem atendimento, deriva, contagem N−1/N/N+1. Janelas de aquecimento, medição e encerramento separadas. Explicar os ~550 mil pacotes IN contra os 480 mil microquadros de 60 s. Checar a consistência dos percentis e contadores. | janelas e contadores no rig/kernel | deixar rodar (~2,5 h) | depois do P2 e do P3 |
| P6 | Topologia: para cada porta do Pi 500, xHCI, porta raiz, velocidade, caminho, interrupter, Event Ring, afinidade de IRQ e hubs (medido, nunca inferido por cor ou posição). A Quantum em cada porta compatível. | mapa completo da topologia | mover a Quantum entre as posições 1, 2 e 3, um pacote por posição | a fazer |
| P7 | Envelope do xHCI: topologias (sozinha, com outro aparelho no mesmo xHCI, em outro xHCI, via hub USB2/USB3 com e sem fonte) e concorrência progressiva, com carga em valores absolutos (MB/s, transações/s, eventos/s, IRQs/s) a 0/10/25/50/75/90/100% da capacidade sustentada medida. Curvas de degradação × carga. Limites medidos, não presumidos. | geradores de carga; drivers que faltam (ver abaixo) | hubs, teclado extra, aparelho MIDI USB, pendrive/SSD | a fazer |
| P8 | Gargalos: quando degradar, achar a camada (barramento, agendamento do xHCI, anéis, IRQ, moderação, DMA, PCIe RP1↔BCM2712, memória, núcleos, locks, filas do áudio). Distinguir saturação física, limite do protocolo, limite do driver e limite da instrumentação. | correlação de eventos | o mesmo do P7 | a fazer |
| P9 | Evolução do driver, uma mudança por vez contra a referência: interrupters e Event Rings por classe, afinidade de IRQ, prioridade isócrona, limite de trabalho não-áudio por ciclo, moderação seletiva, menos locks e cópias, reposição antecipada. Antes, verificar o que o RP1/xHCI suporta. | sim | nada | depois do P8 |

## P4: LATE_JUMPS (estado em 2026-12-04, antes de medir)

**Confirmado no código (não é medida):** com guarda 0, `LATE_JUMPS` não pode contar nada.
- O pulo só é contado quando `done <= cursor < safe`. Com guarda 0, `safe = done`, então essa janela é vazia.
- Um atraso com guarda 0 deixa o cursor num pacote JÁ concluído (`cursor < done`), e esse caso não era contado.
- **Consequência:** o "0 pulos na guarda 0" do #0176 não prova ausência de atraso; só prova que o contador não olhava esse caso.
- Teste no PC: `audiotest/tests/late.rs`, `guarda_0_nunca_conta_pulo_e_o_atraso_vai_para_late_done`.

**Instrumento novo (kernel, só medida, nada muda no comportamento):**
- `LateCursor::late_done` + `usb_audio::LATE_DONE`: atrasos em pacote já concluído.
- Contagem por tipo (na guarda × já concluído) e por instante desde o início do modo tardio (< 1 s, 1–10 s, 10–60 s, ≥ 60 s): separa a inicialização do regime.
- Os 24 primeiros eventos, cada um com instante, pacotes atrás, quadro no pacote / quadros do pacote (mostra pacote parcial e N+1), guarda, quadros esperando e MFINDEX.
- Sai na linha DIAG (`eventos do cursor tardio: ...`).

**Hipóteses ainda não confirmadas:**
- (a) Os 6/12/24 pulos na guarda 125 µs acontecem no início do modo tardio (o número igual a N sugere uma contagem por quadro do 1º pacote, ou um acerto de fase).
- (b) Um pacote preenchido em parte (por exemplo um N+1 de saída com o bloco de N) cruza a guarda e força o pulo.

**Pacote:** `rig_p4` = o roteiro do P1 (60 s na guarda 0 e 60 s na guarda 125 µs por taxa, DIAG depois), com o registro novo.

## P3: o que foi implementado (validado no QEMU)
- **`rig taxa` grava `abertura_fase`.** É o estado de início do fluxo que o kernel registra no `start()` (op 10):
  - MFINDEX das campainhas de captura e saída e dos 1ºs eventos;
  - fila de saída e captura pendente;
  - posição do anel de eventos;
  - feedback inicial e primeiro;
  - estado dos endpoints e dos anéis.
- **`rig_p3`:** 30 aberturas seguidas por taxa (96/192/48 kHz), cada uma com `rig taxa` (reinício completo) e 5 s de `rig vivo ... malha` na guarda 0, cadeia vazia. Pastas `t<Hz>/aNN` e `t<Hz>/mNN`. ~26 min.
- **`rig p3boot <pasta> pacote=NNNN boots=10 max=12 secs=8`**, chamado pelo `/autostart` só no pacote do P3. A cada boot:
  - mede a abertura do BOOT (48 kHz, sem reinício, com `abertura_boot.txt`);
  - reabre a 96, 192 e 48 kHz (`rig taxa` + `rig vivo`), cada um num processo filho;
  - grava em `/dados/testes/p3_boots/bNN` e reinicia o Pi.
- **Proteções (decisão do usuário):**
  - só age se `/pacote.txt` for o pacote do P3; qualquer pacote gravado depois deixa o `/autostart` que sobrar inerte;
  - a contagem é gravada ANTES de medir;
  - para em `boots` (ou no teto `max`) e com a marca `/dados/testes/p3_boots/parar`;
  - sem áudio em 40 s, cria `parar` e não reinicia;
  - ao parar, só termina e o kernel abre o menu (boot normal).
  - No QEMU: o laço de 2 boots rodou inteiro, e a falta de áudio criou `parar` e voltou ao menu.
- **Duração estimada no Pi:** ~1,6 min por boot, ~16 min para 10 boots.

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
