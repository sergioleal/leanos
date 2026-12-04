# Backlog: mapeamento dos canais USB da Quantum ES 2

Registrado em 2026-12-03, a pedido do usuário. **Só registro: não iniciar, não mexer no driver, não interromper as campanhas em andamento.**
A prioridade atual continua: 96/192 kHz (#0167), a anomalia do rig (~8 ms, docs/RIG.md §13.10) e o DSP no kernel-rig.

O que já se sabe pelos descritores lidos:
- entrada: 6 canais (EP 0x83);
- saída: 4 canais (EP 0x03);
- formato único 4 B/24 bits;
- o GET_RANGE do clock aceita 44100, 48000, 88200, 96000, 176400 e 192000 Hz.

## 1) Mapeamento
- Origem de cada um dos 6 canais de entrada e destino de cada um dos 4 de saída.
- Quais canais são conexões físicas e quais são virtuais (loopback).
- Se as saídas principais e os fones recebem sinais independentes.
- Comandos proprietários de configuração/roteamento da PreSonus.

## 2) Por frequência (44,1 / 48 / 88,2 / 96 / 176,4 / 192 kHz)
- Disponibilidade e comportamento de cada canal.
- Investigar a desativação dos canais de loopback digital em 176,4 e 192 kHz. Pergunta em aberto: isso reduz de fato os canais
  transportados no USB, ou eles só ficam inoperantes?

## 3) Latência pelo loopback digital
- Usar os canais virtuais como instrumento de medida.
- Comparar:
  - loopback analógico;
  - loopback digital;
  - transporte USB;
  - caminhos internos da interface;
  - contribuição estimada de ADC/DAC.
- **Não** atribuir toda a diferença aos conversores: os caminhos internos podem ter buffers e roteamento distintos.

## 4) Exploração funcional futura
- Guitarra e voz independentes.
- Mixagens separadas para a saída principal e os fones.
- Monitoramento.
- Gravação/reamp.
- Roteamento interno.
- Instrumentação de latência.
- Integração com o DSP e o PluginBoard.

## 5) Abstração multicanal genérica
- Não restrita à Quantum: identificação e roteamento de canais para outras interfaces UAC2 e I²S.

## Entregáveis
- Mapa validado dos canais físicos e virtuais.
- Matriz de disponibilidade por frequência.
- Documentação do roteamento.
- Comparativos de latência (só LeanOS; terceiros só por valores publicados).
- Proposta de integração com a arquitetura multicanal do LeanOS.

Regras que valem aqui: anotar o controlador e a porta xHCI de cada medida; medida ausente = N/A; sem guitarra/teste audível até
combinar (hoje só o loopback Main 1 → entrada 1).

## 6) 192 kHz: nada volta (pacote #0167, boot 2 do kernel-rig) - BACKLOG por decisão do usuário (2026-12-03)
"deixe o teste do 192 no backlog": não trabalhar nisso agora nem montar pacote. O cartão voltou ao kernel normal (config-normal.txt).
Dados (out\testes\20261203-211013\rig\taxas.txt e kernel-rig.txt):
- **96 kHz/N=12 (resultado válido):**
  - S1 inline estável nos 4 leads. Lead 125 us: direto 1374 us, pela passagem 1500 us (p99 1500), jitter 5 us. O acréscimo varia
    entre 0, 126 e 250 us conforme a fase, quantizado em 125 us.
  - S0 (clique da thread de medida): 2,8–3,1 ms, com picos de 200–300 ms e erros +1/+2 nos leads 1,0/0,5/0,125. Não é comparável
    ao inline (método diferente).
- **192 kHz/N=24:**
  - S0 lead 1,0 ms: 11,085 ms (perdas 1/20, erros +3).
  - Leads 0,5/0,25/0,125: NADA VOLTOU (20/20).
  - S1 inline: 0 cliques nos 4 leads.
  - Os ciclos v0 seguintes, ainda em 192k, também: NADA VOLTOU.
  - A Quantum ficou com as luzes apagadas a 192k.

Hipóteses:
- feedback a 24 amostras/microframe (formato 10.14);
- pacote de 24 quadros × 24 B = 576 B (≤ 600 B?);
- contagem/ordem de canais mudando a 176,4/192 kHz: a Quantum desativa os canais de loopback digital nessas taxas, então a
  entrada 1 pode mudar de posição, ou os 6 canais virarem menos;
- clock lock da Quantum após o reinício;
- tempo de assentamento;
- PRIME/fila.

Pacote de diagnóstico proposto (quando sair do backlog), em 192k e também em 88,2/176,4 para ver o padrão:
- bytes por pacote IN e OUT, e contagem de pacotes;
- canais ativos (alternate/descritor na taxa);
- valor do feedback;
- GET_CUR do clock e o estado de validade do clock;
- primeiro quadro não nulo da captura por canal.

**Atualização (2026-12-03): o item 6 saiu do backlog por decisão do usuário ("próximo teste 192k").** Pacote `rig_taxas192`:
- **Boot 1 (kernel normal):** grava o plano `rig taxas lista=96000,88200,176400,192000` (ordem dada; 192k por último).
- **Boot 2 (kernel-rig):** cada taxa registra em `taxas.txt` linhas `DIAG` (abertura com 2 s sem clique, e depois de cada passo S0/S1) com:
  - pacotes IN: tamanho min/max em B e em quadros, e quantos vazios;
  - quadros por pacote OUT;
  - feedback;
  - GET_CUR e CS_CLOCK_VALID lidos ao abrir o fluxo;
  - erros e último código, underruns;
  - pico por canal c1..c6.
- No fim do plano o kernel-rig fica parado mostrando "TAXAS: FIM" a cada 10 s (sem os ciclos v0, que no #0167 seguiam na última taxa e
  pareciam laço).

**Resultado (2026-12-04, #0172, kernel normal + rig de usuário, 1 boot):** 192 kHz/N=24 FUNCIONA.
- Varredura S1 estável em todos os passos até 125 µs: direto 1444 µs, cadeia 1625 µs, acréscimo 181/238 µs.
- 0 erros e 0 underruns. GET_CUR 192000, clock válido, IN 24–25 quadros, OUT 24–25, feedback 24,000.
- Usb0 xhci0@0x1f00200000, porta 2.

Por que o kernel-rig (#0167) não devolveu nada a 192 kHz e o user space sim? Hipóteses, NÃO verificadas:
- **H1 (assentamento):** o kernel-rig começa a medir logo que o fluxo fica ativo. O user space espera ~3 s (`rig taxa`) mais ~7 s
  (assentar do `rig vivo`). Contra: no #0167 o 192k continuou mudo por minutos (ciclos v0).
- **H2 (transição de taxa sem reset):** no kernel-rig o Pi reinicia a partir de 96 kHz (boot anterior), e a Quantum, alimentada
  pelo USB, pode não ser religada. No user space há um RESET EXPLÍCITO da porta antes de abrir em 192k (`rig taxa`, reinício
  completo), partindo de 48k. Se a Quantum precisa do reset de barramento para trocar de família de taxa ou para travar a 192k, isso
  explica "nada acende na Quantum".
- **H3 (erros no início):** o S0 a 1,0 ms do kernel-rig voltou com 11 ms, perdas 1/20 e erros +3; depois, nada. O código do erro
  não foi registrado (não havia DIAG no #0167). Erros de transação logo na abertura podem ter deixado o endpoint parado.

Para separar: o #0170 (kernel-rig com DIAG) mostraria GET_CUR, CS_CLOCK_VALID, IN/OUT e o código do erro a 192k. Hoje está em espera.
