# Transport: visão geral (sessão Transport, 1ª etapa)

**Missão:** descobrir até onde o Inscenity OS pode adaptar o **próprio transporte USB** às necessidades do processamento: receber, processar, entregar,
explorando a posição relativa das transações isócronas IN e OUT dentro do microquadro de 125 µs. Não se assume possível nem impossível.
**Etapa 1 (esta):** só leitura de código, documentação técnica e dados já existentes. Nenhum código, pacote, cartão ou experimento; a bateria lb1/lb2/lb3
segue sem pedido ao Player. Qualquer intervenção depende de aprovação explícita do usuário, pedida pela gestora.
Escopo exclusivo (`CLAUDE.md`): IO → cadeia LOPS → IO, mínima latência e determinismo; nada além.

Plataforma: Pi 5/500, xHCI do RP1 (atrás do PCIe), PreSonus Quantum ES 2, USB alta velocidade, UAC2, driver próprio, 48/96/192 kHz, blocos 6/12/24.

## Documentos (sem duplicação)

| Arquivo | Conteúdo |
|---|---|
| `CURRENT_IMPLEMENTATION.md` | auditoria do código: init, endpoints, anéis, submissão, eventos, DMA, threads, esperas (obrigatória / consequência / desconhecida) |
| `USB_MICROFRAME_ARCHITECTURE.md` | 5.1: organização física, ordem, constância, distância IN–OUT, feedback, patamares; estado de H1–H9 |
| `XHCI_CONTROL_MAP.md` | 5.2: cada mecanismo xHCI, o que é do driver e o que é do controlador, alavanca e risco; referências |
| `USB_TIMING_MODEL.md` | modelo de 12 etapas, 5.3 (DMA, disponibilidade, antecedência de descritor × dado, corrida), economia em µs |
| `RESEARCH_BACKLOG.md` | itens R0–R9 com funil, método, indicadores, critérios; **experimento mínimo** |

Classes de evidência usadas em todos: **[código]** lido; **[dado]** medido (com N); **[inferido]** derivado com premissa; **[hipótese]** com sustenta / refutaria / teste;
**[especificação]** texto de USB 2.0/xHCI/UAC2 (seções citadas por fontes secundárias, **a conferir**). Nada está "confirmado".

## As seis perguntas, em resumo

**1. O que já controlamos?**
- **TDs e anéis:** 1 TD por mf em cada anel; IN 240 TDs à frente (≈ 30 ms), OUT 32 TDs de silêncio (≈ 4 ms, modo tardio); feedback a cada 8 mf; IOC por pacote.
- **Descritor antes, dados depois — já implementado** (modo tardio, guarda 0): o descritor tem ≈ 4 ms de antecedência, os dados ≈ 123 µs (H5 é o projeto atual).
- **Sem espera de bloco:** o S2 processa o que chegou: [T3−T2] = 0 µs (S1: 125 µs). Software do host (T1→OUT no TRB) ≈ 4–7 µs.
- **Core 3 exclusivo**, polling do event ring, interrupter próprio, pool de DMA sem cache (sem manutenção de cache), alinhamento de escrita ao `MFINDEX` (medida).
- **Não controlamos** (delegado ao xHC): em qual mf cada TD roda (`SIA=1`, Frame ID não usado), a ordem IN/OUT/feedback dentro do mf, o instante de busca do OUT.

**2. O que podemos passar a controlar?** (hipóteses, nada testado)
- O **microquadro de cada TD** (`SIA=0` + Frame ID; semântica em HS a conferir); a **fase e a ordem de partida** (campainhas em fases controladas); o *Average TRB Length*
  real; a **profundidade de descritores**; o instante da escrita dos dados (até o "último instante seguro", ainda desconhecido).

**3. O que é do hardware?**
- 480 Mb/s e o microquadro de 125 µs; IN+OUT ocupam ≤ 18 µs do mf a 192 kHz (≤ 14 %), logo **a banda não obriga nenhuma ordem**; o agendamento dentro do mf é do xHC;
  ADC/DAC/FIFO do aparelho ≈ 1,0 ms ± 0,3 ms (estimativa, não medida); latência xHC→RAM→CPU (não separada).

**4. O que ainda desconhecemos?**
- A **ordem física** IN/OUT e se ela é configurável; o **instante de busca** dos dados do OUT (último instante seguro); a **origem dos patamares** de 125 µs entre aberturas
  (375–500 µs de espalhamento); a semântica real de Frame ID/SIA em HS no xHC do RP1; HCCPARAMS2/IST reais; a profundidade mínima de descritores em regime.

**5. Qual a economia potencial de latência?** (limites superiores, não metas)
| Origem | Máx. | Condição |
|---|---|---|
| Software do host | ≲ 7 µs | cadeia vazia, S2; benefício irrisório |
| **IN→OUT no mesmo mf** (H7) | **≤ 125 µs** (≈ 9–10 % de 1250–1375 µs) | o xHC servir o OUT **depois** do IN com margem para o DSP; a ordem física e a leitura DMA do OUT são desconhecidas (Ho1/Ho2/Ho3 abertas; ver `RELATORIO_JANELA_IN_OUT.md`) |
| Janela de DSP (H8) | de ≈ 123 µs para 123 µs + Δ | o instante de busca do OUT ser adiável; Δ medido por R2 |
| **Patamar de partida** | até **250–500 µs** | a origem ser do driver e não do aparelho; B e C já foram negativos |

**6. Qual o experimento mínimo para demonstrá-la?** **R2** (`RESEARCH_BACKLOG.md`): varredura da **fase de escrita do OUT** no soak alinhado, com φ ∈ {0 … 124} µs depois do início do mf,
por taxa e abertura. O degrau de +125 µs no round trip marca o prazo φ\* de busca dos dados (µs depois do mf). Combinada com a fase do IN (R1) separa Ho1 de Ho3 e diz se a janela de DSP pode crescer.
Só software; ≈ 10 linhas no motor de medida; ≈ 8 min por abertura e taxa. Zero custo antes dele: **R0** (reanálise dos traços) e **R4** (leitura de registradores).

## Achados desta sessão (dados já existentes; reanálise de `#0192`, 21 passos × 3000 blocos, 192 kHz, 3 aberturas, carga 0)

- **[dado]** A **fase relativa** entre os eventos é fixa: T10 = T1 + 2,4 µs e T8 = T1 + 4,3 µs (±1 µs), **igual nas 3 aberturas** e em S1 e S2, mesmo quando o round trip muda de patamar (1250 → 1375 µs).
  Hipótese H-fase-1: os patamares de 125 µs **não** estão na fase IN/OUT dos eventos vista pelo host.
- **[dado]** O host leva **127 µs de IN a OUT** em S2 (1 mf + 2 µs) e 252 µs em S1. O software não é o grosso: **H9 não é sustentada no regime**; permanece aberta para a **partida** do fluxo.
- **[dado]** O feedback (1 em 8 mf) não desloca a fase de IN/OUT além de 0,1 µs.
- **[inferido]** O prazo de carga do DSP (123 µs válido, 124 inválido, a 48/96/192 kHz) sugere que o OUT é buscado ≈ 1–2 µs **antes** do tratamento do IN do mf seguinte, independente do tamanho do IN: aponta Ho1/Ho2 (ordem OUT-antes-de-IN, ou eventos em rajada). Não prova a ordem física.
- **[código]** O modo tardio **já viola por projeto a posse do buffer** do xHCI (escreve em TD válido); o comportamento depende do instante de busca do RP1, sem margem medida. Ver `USB_TIMING_MODEL.md` §4.3.

## Estado das hipóteses (detalhe em `USB_MICROFRAME_ARCHITECTURE.md` §9)

| H | Estado |
|---|---|
| H1 ordem IN/OUT constante e do hardware | constância sustentada; "do hardware" é hipótese |
| H2 / H3 (configuração / submissão) | sem teste |
| H4 janela utilizável | sustentada em ordem de grandeza (≈ 123 µs); ponto de consumo desconhecido |
| H5 / H6 descritor antes, dados depois | já é o projeto; margem não medida |
| H7 IN→DSP→OUT no mesmo mf | não demonstrada nem refutada; depende de R1b/R2a/R3 (ver `RELATORIO_JANELA_IN_OUT.md`) |
| H8 ampliar a janela de DSP | sem teste (R2) |
| H9 latência do nosso driver | não sustentada no regime; aberta para a partida |

## Funil (aplicado a cada item do backlog)

Benefício real? µs economizáveis? aumenta a janela de DSP? controlável pelo nosso driver? muda uma decisão arquitetural? existe solução mais simples? custo? critério de encerramento?
Resultado: **R0, R4, R8a** (sem custo) primeiro; **R1 → R2** (instrumento mínimo) depois; **R3** só se R0/R1 não fecharem a questão; **R5 e R6** só se pedidos pelos anteriores.

## Pendências desta etapa (declaradas)

- Seções do xHCI 1.2b, USB 2.0 §5.11.3 e datasheet do RP1: **não lidos** (só resumos secundários); números de seção e a sobrecarga de 38 B **a conferir**.
- O IP do xHC do RP1 (uma fonte secundária cita `snps,dwc3`) **não foi verificado**.
- A reanálise do `#0192` é uma **primeira passada** (21 passos, 1 taxa); o R0 completo (#0181–#0192, 3 taxas) é do Lab.
- Nada foi medido, gravado ou executado nesta sessão; os traços brutos foram só lidos.
