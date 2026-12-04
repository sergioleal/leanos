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
