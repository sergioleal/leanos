# Transport: organização física das transações isócronas em um microquadro (questão 5.1)

> **Correção (etapa 3, `RELATORIO_JANELA_IN_OUT.md`):** onde este documento disse que os dados são "contra" o retorno IN→OUT no mesmo microquadro, leia: **não demonstrado nem refutado**. Os eventos de conclusão não são instantes físicos; a ordem física e o instante da leitura DMA do OUT são desconhecidos.

Responde: quantas transações IN/OUT por microquadro, endpoints, periodicidade, ordem física, constância, posição, distância IN–OUT,
interferência do feedback. Base: `CURRENT_IMPLEMENTATION.md` (código), `USB_TIMING_MODEL.md` (instantes e dados).
Classes: **[código]**, **[dado]**, **[inferido]**, **[hipótese]**, **[especificação]** (a conferir no PDF).
Nenhuma conclusão sobre a ordem física: ela **não é observável por software**; abaixo está o que os dados permitem inferir e o que ainda não.

## 1. Parâmetros do fluxo (PreSonus Quantum ES 2, alta velocidade)

| Item | Valor | Classe |
|---|---|---|
| Microquadro | 125 µs, 8000 por segundo; o xHC conta em `MFINDEX` (14 bits, +1 a cada 125 µs) | [especificação] |
| Taxas | 48 / 96 / 192 kHz → 6 / 12 / 24 quadros por mf (variam ±1: 5–7, 11–13, 23–25) | [dado] `DSP_BLOCO_VARIAVEL.md` §2 |
| Canais | 6 entrada, 4 saída; PCM 24 bits em palavra de 32 (4 B) | [código] |
| Endpoint de dados OUT | isócrono OUT, `bInterval` 1 → `Interval` 0 (125 µs), `MaxPacketSize` 400 B | [código], `UAC.md` |
| Endpoint de dados IN | isócrono IN, `bInterval` 1, `MaxPacketSize` 600 B | idem |
| Endpoint de feedback | isócrono IN, `bInterval` 4 → `Interval` 3 (1 ms = 8 mf), 4 B; assíncrono explícito | idem |
| Transações por mf | **1 OUT + 1 IN** em todo mf; **+1 IN de feedback a cada 8 mf** | [código] (1 TD por mf em cada anel) |
| Burst / mult | `MaxBurst` 0, `Mult` 0 (1 transação por mf por endpoint) | [código] |
| Controlador | xHC do RP1 (Pi 5/500) atrás do PCIe; 2 controladores independentes (usb0/xhci0 `0x1f00200000`, usb1/xhci1 `0x1f00300000`); a Quantum fica em usb0 porta 2 nas campanhas | [dado] `AUDIO.md` §14 |
| Observação de IP | uma fonte secundária (device tree do Linux) associa o RP1 a `snps,dwc3`; **não verificado no datasheet** | [hipótese] |

## 2. Quanto tempo de barramento cabe em um mf (cálculo, não medida)

Premissas: 480 Mb/s → 16,7 ns por byte; sobrecarga de protocolo de uma transação isócrona HS ≈ 38 B (SYNC, PID, token, CRC, EOP, intervalos; **valor a conferir no USB 2.0 §5.11.3**); sem *bit stuffing* (pior caso +17 %).

| Taxa | OUT máx (4 canais) | tempo OUT | IN máx (6 canais) | tempo IN | OUT + IN | ocupação do mf |
|---|---|---|---|---|---|---|
| 48 kHz | 7 × 16 B = 112 B | ≈ 2,5 µs | 7 × 24 B = 168 B | ≈ 3,4 µs | ≈ 5,9 µs | ≈ 5 % |
| 96 kHz | 13 × 16 = 208 B | ≈ 4,1 µs | 13 × 24 = 312 B | ≈ 5,8 µs | ≈ 9,9 µs | ≈ 8 % |
| 192 kHz | 25 × 16 = 400 B | ≈ 7,3 µs | 25 × 24 = 600 B | ≈ 10,6 µs | ≈ 17,9 µs | ≈ 14 % |
| feedback (4 B) | — | — | 4 B | ≈ 0,7 µs | a cada 8 mf | ≈ 0,1 % |

- **[inferido]** Os três fluxos cabem folgadamente: ≥ 86 % do mf fica livre. **Não há limite de banda** que force a ordem; a ordem é decisão de agendamento.
- **[inferido]** O intervalo útil do mf para as transações isócronas desse aparelho é pequeno (≤ ~18 µs de ocupação). Isso é compatível com os eventos IN/OUT caírem
  na faixa de fase de 0–24 µs do mf (`DSP_BLOCO_VARIAVEL.md`, T1/T8 "0–24 µs"). Compatível não é prova.

## 3. Posição e ordem: o que os dados dizem

Dados (traços brutos `#0192`, 21 passos de 3000 blocos, 3 aberturas, carga 0; reanálise desta sessão):

- **Fases relativas (instantes de tratamento dos eventos):** T10 está **+2,4 µs** depois de T1 e T8 **+4,3 µs**, com dispersão ±1 µs, em **todas** as aberturas e nos dois modos. Os instantes de tratamento
  de IN, de FILL e de conclusão do OUT têm **fase fixa e igual** entre si dentro do microquadro.
- **Distância host:** T10−T1 = 127 µs (S2) e 252 µs (S1); `mf_T10 − mf_T1` = 1 (S2; 96–100 % dos blocos) e 2 (S1; ≥ 99,9 %). O OUT carrega o bloco no **mf seguinte** ao do IN.
- **Fila no FILL:** `s − done` = 0 em ≥ 96 % dos blocos de S2 sem carga (1 nos demais): o quadro entra no **primeiro pacote ainda não concluído**.
- **Teto de carga:** 123 µs/mf válido, 124 inválido, em 48/96/192 kHz.

### 3.1 O que isso não resolve: ordem física, por hipótese

Três descrições compatíveis com os dados (todas **hipóteses**; o evento é o instante de *tratamento*, não de barramento):

| Hipótese | Descrição | Sustenta | Refutaria |
|---|---|---|---|
| **Ho1** | Em cada mf o xHC busca/transmite o **OUT antes** (ou junto) do IN; o evento do OUT concluído do mf *k* e o evento do IN do mf *k* chegam juntos no início do mf *k* | prazo de escrita do OUT ≈ T1 do mf seguinte −1…2 µs; T10 − T1 = +2,4 µs | um prazo que cresça com o tamanho do IN (teria de variar ≈ 7 µs entre 48 e 192 kHz) |
| **Ho2** | O xHC posta os **eventos em rajada** no início do mf, qualquer que seja a posição física das transações; a ordem física não aparece no evento | T1, T8, T10 com fase fixa ±1 µs mesmo variando a carga | fase dos eventos que varie com o tamanho do pacote |
| **Ho3** | IN **antes** do OUT no mf, com o OUT servido logo após o IN (gap de poucos µs) | — (nenhum dado sustenta; só não está refutada) | prazo de escrita do OUT que acompanhe o fim do IN |

- **Indício indireto e fraco (não refuta Ho3):** o prazo do OUT é independente da taxa (123–124 µs a 48/96/192 kHz) apesar de o IN durar 3,4 vs 10,6 µs.
  Em Ho3 o OUT seguiria o IN e o prazo variaria ≈ 7 µs entre taxas. **Não medido diretamente**: o teto usa uma grade de 1 µs/mf em carga sintética.
- **[implicação, sob Ho1/Ho2]** "IN → DSP → OUT no mesmo mf" exigiria que o xHC servisse o OUT *depois* do IN **e** com margem para o DSP. Hoje o **evento** do OUT chega ≈ 1 mf depois do do IN; se a *transação* também sai 1 mf depois, ou só o evento, é desconhecido (não demonstrado nem refutado).
- **Teste que separa:** R1 (fase absoluta dos eventos IN/OUT/feedback por rastreio do MFINDEX em laço) e R2 (curva da fase de escrita do OUT contra o patamar do round trip). Ver `RESEARCH_BACKLOG.md`.

## 4. Constância

| Eixo | O que se sabe | Classe |
|---|---|---|
| Entre mf (regime) | fase de T1, T8, T10 constante ±1 µs; feedback a cada 8 mf sem efeito ≥ 0,1 µs | [dado] |
| Entre aberturas do fluxo | a relação de fase IN→OUT é a mesma; o round trip muda em degraus de 125 µs (4–5 patamares; espalhamento 375–500 µs) | [dado] P3 |
| Entre boots | reiniciar o Pi **não fixa** o patamar (a abertura do boot cai nos mesmos patamares das reaberturas) | [dado] P3 |
| Entre taxas | patamar mais frequente: 1500 / 1375 / 1750 µs a 96 / 192 / 48 kHz | [dado] P3 |
| Determinismo da posição | **dentro de uma abertura**, determinístico (jitter 2–6 µs); **entre aberturas**, 125 µs de quantização aleatória | [dado] |

## 5. Distância IN–OUT

- **No host (eventos):** 127 µs (S2), ou 1 mf + 2,4 µs. **[dado]**
- **No barramento:** desconhecida; **limite**: o IN e o OUT ocupam ≤ 18 µs combinados; qualquer ordem cabe dentro do mf. **[inferido]**
- **No aparelho:** IN e OUT atravessam o aparelho (ADC → pacote, pacote → DAC) em tempos que somam ≈ 1,0 ms (estimativa; `AUDIO.md` §5). **Não medido separadamente.**

## 6. O que explica os patamares de 125 µs entre aberturas (desconhecido)

Fatos: o patamar **não** acompanha a relação de fase IN→OUT dos eventos (§3) nem a diferença de MFINDEX das campainhas (P3); **não** muda com a ordem
de partida testada (B, C de `AUDIO.md` §26.5); **não** muda com `fb` (constante); **muda** em degraus de exatamente 125 µs, dentro de uma abertura de 5 s (2–3 patamares).
Hipóteses abertas (não excludentes): **Hp1** ocupação inicial do FIFO de saída do aparelho em número inteiro de pacotes; **Hp2** fase sub-microquadro entre o relógio de
amostras do aparelho e o quadro USB; **Hp3** ordem/offset de serviço dentro do mf no xHC, que muda com o estado da partida e **não aparece** nos eventos.
Hp3 é a única que o **nosso driver** poderia mudar; Hp1 e Hp2 são do aparelho. Nenhuma está decidida.

## 7. Interferência dos endpoints de feedback

- Código: 1 TD de feedback a cada 8 mf, IOC a cada 8 TDs (um evento a cada 8 ms), reposição de 8 TDs por evento e uma campainha (`on_event`, xhci.rs:682).
- Dado: sem diferença de fase de T1/T10 entre os mf que carregam o feedback e os demais (≤ 0,1 µs; 2 passos). `fb` constante (6,00012–6,00024 quadros/mf).
- Não medido: o efeito do feedback a 48 e 96 kHz e sob carga, e o custo de CPU do evento de feedback no mf em que ocorre.

## 8. Separação: software × hardware × desconhecido

| Item | Software (nosso driver) | Hardware | Desconhecido |
|---|---|---|---|
| Espera do bloco (S1) | 125 µs, eliminada pelo S2 | — | — |
| Tratamento IN→app→OUT | ≈ 4–7 µs | — | — |
| IN→OUT no mf (transporte) | SIA=1 hoje; Frame ID não usado | agenda dentro do mf (xHC) | a ordem física e se é configurável |
| Busca dos dados OUT | escrevemos ≈ 123 µs antes (guarda 0) | instante de busca do xHC (RP1) | o "último instante seguro" |
| Patamar entre aberturas | partida do fluxo (ordem das campainhas, estado dos anéis) | FIFOs e clocks do aparelho | a origem; B e C negativos |
| DAC/ADC/FIFO | — | ≈ 1,0 ms ± 0,3 ms (estimativa) | a divisão exata |

## 9. Estado das hipóteses da missão

| H | Enunciado resumido | Evidência hoje | Estado |
|---|---|---|---|
| H1 | ordem IN/OUT constante e do hardware | fase relativa de eventos constante (§3); ordem física não observável | **parcialmente sustentada** (constância); a parte "do hardware" é hipótese |
| H2 | influenciável pela configuração de endpoints | nenhuma variação de configuração foi testada para a ordem; B e C mexeram no estado de partida, não na ordem | **sem teste** |
| H3 | influenciável pela submissão | idem (SIA/Frame ID nunca variados; a ordem das campainhas é fixa: FB, IN, OUT) | **sem teste** |
| H4 | existe janela utilizável entre dados IN e consumo OUT | janela ≈ 123 µs observada como teto de carga; o **ponto** de consumo desconhecido | **sustentada em ordem de grandeza** |
| H5 | antecedência do descritor OUT > a dos dados | já é o projeto do modo tardio (4 ms × ≈ 123 µs) | **já implementada**; a margem não medida |
| H6 | o controlador permite explorar com segurança | integridade bit a bit; sem margem nem varredura; posse viola o xHCI por projeto | **sustentada operacionalmente; sem margem medida** |
| H7 | IN → DSP → OUT no mesmo mf | hoje mf_T10 − mf_T1 ≥ 1 (eventos); a ordem física e a leitura DMA do OUT são desconhecidas; Ho1/Ho2/Ho3 abertas | **não demonstrada nem refutada; depende de R1b/R2a/R3** |
| H8 | ampliar a janela de DSP sem retorno no mesmo mf | depende do instante de busca do OUT | **sem teste (R2)** |
| H9 | parte da latência vem do nosso driver, não do USB | software do host ≈ 4–7 µs; o resto do host é 1 mf; o patamar é de origem desconhecida | **não sustentada no regime** (software ≈ 7 µs de 127 µs no host); **aberta para a partida do fluxo** |
