# Transport: modelo temporal (12 etapas) e disponibilidade de dados (DMA)

Respostas às questões 5.3 e ao modelo temporal da missão. Base: `CURRENT_IMPLEMENTATION.md` (código) e dados já colhidos
(`docs/TAXAS_CONSOLIDADO.md`, `docs/AUDIO.md`, traços brutos `out/testes/…/traco_*.txt`, só leitura).
Classes: **[código]**, **[dado]** (medido), **[inferido]** (derivado de dados com premissa explícita), **[hipótese]** (sustenta / refutaria / teste),
**[especificação]** (texto do USB 2.0 / xHCI / UAC2; números de seção vindos de citações secundárias, **a conferir no PDF**).
Nada aqui foi executado nesta etapa.

## 1. As 12 etapas de um bloco

Quatro regras de leitura: (i) *conclusão reportada pelo xHC não é o instante físico* (o evento é escrito depois, e lido por nós depois);
(ii) todo instante que o software lê é **observado**; todo instante de barramento ou de conversor é **inferido** ou **não observável**;
(iii) a unidade de tempo do transporte é o microquadro (125 µs); (iv) valores de S2, 192 kHz, cadeia vazia, guarda 0, Quantum em usb0 porta 2
(`#0192`, 3 aberturas × 3000 blocos por passo) salvo indicação.

| # | Etapa | Quem manda | Instante no traço | Classe do instante | Valor conhecido |
|---|---|---|---|---|---|
| 1 | Produção da amostra pela interface (ADC → FIFO do aparelho → pacote) | aparelho (hardware) | — | não observável | parte do hardware ≈ 1,0 ms ± 0,3 ms em round trip (estimativa, não medida: `AUDIO.md` §5) |
| 2 | Solicitação IN: xHC emite o token IN no mf | xHC (agenda), nós só fornecemos TDs | MFINDEX da campainha (`ST_MF_CAP_DB`) só no início | não observável em regime | — |
| 3 | Transferência física IN no barramento | barramento 480 Mb/s | — | não observável (exigiria analisador) | duração ≈ 3,4 / 5,8 / 10,6 µs a 48 / 96 / 192 kHz [inferido de bytes, ver `USB_MICROFRAME_ARCHITECTURE.md` §2] |
| 4 | Escrita DMA do pacote e do evento na RAM (xHC → PCIe → BCM2712 → RAM) | xHC + PCIe | — | não observável | embutida em T1 |
| 5 | Disponibilidade à CPU: evento visível e dados legíveis | polling em `audio_thread` | **T1** (evento IN tratado) | observado (instante de **tratamento**, não de chegada) | fase T1 estável ±1 µs frente ao MFINDEX [dado] |
| 6 | Início do DSP | rig | T2 (app leu), T3 (bloco começa) | observado | [T2−T1] ≈ −1 µs; [T3−T2] = 0 µs (S2) ou 125 µs (S1) |
| 7 | Término do DSP | rig | T4, T5, T6 | observado | cadeia vazia ≈ 0–1 µs |
| 8 | Disponibilização OUT: quadro escrito no TRB já visível ao xHC | `fill_late` | T7, T7e, **T8** (FILL) | observado | [T8−T7e] = 4 µs (p50); T8 − T1 = +4,3 µs (média) [dado] |
| 9 | Consumo pelo controlador: o xHC busca TRB e dados do OUT | xHC | — | **não observável**; só um limite superior inferido (§4) | desconhecido |
| 10 | Transferência física OUT | barramento | — | não observável | duração ≈ 2,5 / 4,1 / 7,3 µs a 48 / 96 / 192 kHz [inferido] |
| 11 | Recepção pela interface e FIFO de saída | aparelho | — | não observável | parte do hardware |
| 12 | Reprodução pelo DAC | aparelho | clique de loopback (medida de round trip) | observado só pelo round trip inteiro | cadeia p50 1250–1375 µs (192 kHz, S2), 1375–1500 (96), 1624–1875 (48) [dado] |
| — | Conclusão do OUT reportada | xHC → evento | **T10** (evento OUT tratado) | observado (instante de tratamento) | T10−T8 = 123 µs (p50; 1 mf em 99,9 %); T10−T1 = **127 µs** (S2) / 252 µs (S1) |

**O que se mede só por software** (já existe): T1–T10, MFINDEX nesses instantes, round trip pelo clique, contadores de erro/missed/underrun, fases relativas.
**O que exigiria analisador USB** (o usuário não mede eletrônica; **não perseguir**): ordem real das transações no barramento, instante real
de busca dos dados pelo xHC, instante físico do IN e do OUT. A estratégia da pesquisa é **substituir o analisador por inferência
em software** (ver `RESEARCH_BACKLOG.md`: R1 e R2), declarando o que fica sem prova.

## 2. O que os dados já dizem sobre o transporte (reanálise desta sessão, só leitura)

Reanálise dos traços brutos do `#0192` (`out/testes/20261205-113525/rig_lcpc2`, 192 kHz, 3 aberturas × [S1, S2] × carga 0; 3000 blocos por passo;
fase = `T − 125·MFINDEX` com tendência linear retirada; resolução de ±1 µs):

| Medida | S1 | S2 | N |
|---|---|---|---|
| fase de T10 relativa à de T1 (média) | **+2,4 µs** | **+2,4 µs** | 21 passos de 3000 blocos, 3 aberturas |
| fase de T8 relativa à de T1 (média) | +4,3 µs | +4,3 µs | idem |
| dispersão da fase de cada evento (p1–p99) | ±1 µs | ±1 µs | idem |
| T10 − T1 (p50) | 252 µs (= 2 mf + 2 µs) | **127 µs** (= 1 mf + 2 µs) | idem |
| `mf_T10 − mf_T1` | 2 em ≥ 99,9 % (passos de dados) | 1 em 96–100 % (2 em até 4 %) | idem |
| fase de T1 e T10 por (MFINDEX mod 8) | — | variação ≤ 0,1 µs | 2 passos de S2 (testa o microquadro do feedback) |
| cadeia p50 do passo, por abertura (carga 0) | 1375–1500 µs | 1250–1375 µs | 3 aberturas |

- **[dado]** A relação de fase IN→OUT (+2,4 µs) e FILL (+4,3 µs) é **igual nas três aberturas**, embora o round trip mude de patamar entre elas
  (S2: 1250 → 1375 µs). **[hipótese H-fase-1]** O patamar de 125 µs entre aberturas **não está** na fase entre os eventos IN e OUT vistos pelo host.
  Sustenta: o dado acima e o `P3` (a fase gravada na abertura não separa os patamares, `TAXAS_CONSOLIDADO.md` P3).
  Refutaria: uma abertura com a diferença T10−T1 fora de 127 ± 3 µs *e* patamar diferente. Teste: R0 (reanalisar todos os traços de #0181 a #0192).
- **[dado]** Os eventos de feedback (1 de cada 8 mf) **não** deslocam a fase de IN nem de OUT acima de 0,1 µs. **[hipótese]** O TD de feedback
  não interfere no agendamento IN/OUT no nível dos eventos (sustenta: dado; refutaria: efeito em T1 do mf que carrega o feedback, a 48/96 kHz ou com carga).
- **[dado]** Teto de carga de 123 µs/mf (válido) e 124 (inválido) nas 3 taxas (S1 p1 123/123/124 µs a 96/192/48 kHz; `ORCAMENTO_TEMPORAL_DSP.md`), apesar de
  a transação IN durar 3,4 µs a 48 kHz e 10,6 µs a 192 kHz [inferido]. **[hipótese]** O prazo de busca dos dados do OUT cai ≈ 1–2 µs antes do tratamento do
  evento IN do mf seguinte, independente do tamanho do IN. Refutaria: um prazo que varie ≥ 5 µs com a taxa. Teste: R2.

## 3. Janela de DSP, hoje

- **[inferido]** O DSP (S2) começa em T1 + ~0 e o pacote OUT do mf seguinte é fechado ≈ **123 µs** depois (o teto de carga). A janela de DSP útil sem aumentar a latência é
  **≈ 123 µs a qualquer taxa** (microquadro − ~2 µs de margem nominal). O orçamento 1 mf de cada cadeia depende de caber nela.
- **[dado]** A 123 µs/mf o S2 funde blocos (37–39 % das chamadas com n > 24 a 192 kHz) e o OUT usa o mf seguinte (`mf_T10−mf_T1` 4); perdas só a 124 µs/mf.
- **H8 (ampliar a janela sem retorno no mesmo mf)** vira a pergunta: o instante de busca do OUT dentro do mf é fixo ou pode ser **adiado**? Ver §4 e R2/R3.

## 4. Disponibilidade e antecedência (questão 5.3)

### 4.1 Quando cada coisa acontece

| Pergunta | Resposta hoje | Classe |
|---|---|---|
| Quando as amostras IN chegam ao controlador? | ao fim da transação IN no mf; dentro do aparelho já estavam prontas | inferido / não observável |
| Quando são escritas na RAM? | por DMA do xHC antes do evento (ordem dos writes do PCIe: dados antes do TRB de evento) | **[especificação]** a conferir no xHCI (o evento de transferência só é postado depois de concluída a transferência de dados); **[hipótese]** ordenação PCIe "posted" preserva a ordem |
| Quando ficam disponíveis à CPU? | com o TRB de evento (ciclo = nosso `cycle`); o `on_cap` lê os dados logo depois | **[código]** |
| Quando o controlador informa a conclusão? | evento no event ring 1 (IOC em todo pacote IN e, no tardio, em todo pacote OUT) | **[código]** |
| Quando o DSP pode começar? | no mesmo µs em que a CPU trata o evento (S2); S1 espera o pacote seguinte | **[dado]** |
| Quando o controlador consulta os descritores OUT? | desconhecido; os TDs estão válidos com ≥ 31 pacotes de antecedência no tardio | **[hipótese]** busca antecipada de TRBs |
| Quando lê as amostras OUT? | desconhecido; limite superior: a escrita a **T1 + 123 µs** ainda é lida; a **T1 + 124 µs** não (perda) | **[inferido]** do teto 123/124 µs/mf |
| Último instante seguro? | **desconhecido**: sabemos que 123 µs após T1 é seguro; o valor exato e se ele depende de taxa, tamanho ou carga não foi medido | desconhecido |

### 4.2 Antecedência do descritor × antecedência dos dados

- **Já implementado (modo tardio):** descritor com **~4 ms** de antecedência (32 TDs de silêncio), dados com **≈ 1 mf (≈ 123 µs)** de antecedência.
  Portanto **H5 (antecedência dos descritores OUT > dos dados) já é o projeto atual**, e **H6 (explorar isso com segurança)** está **parcialmente** provada:
  integridade bit a bit com a cadeia vazia (61/61 passos, `DSP_BLOCO_VARIAVEL.md`), mas **sem margem definida**.
- **A profundidade mínima de descritores é desconhecida em regime.** No modo normal (IOC a cada 2) o limite era 18–19 TDs (`AUDIO.md` §12.1, hipótese de fila mínima do xHC);
  no tardio ele funciona com 32 e a profundidade mínima observada foi 1–2 (provavelmente na partida: **hipótese**; `LATE_MIN_DEPTH`, P4). O tardio **nunca** foi
  rodado com `LATE_DEPTH_RT` < 32 de forma sistemática (R4).
- **Dados com menos antecedência:** limitada pelo "último instante seguro" (desconhecido). Cada µs ganho nesse limite vira µs de janela de DSP (H8) sem custo de latência.

### 4.3 Posse da memória, coerência, ordenação, corrida

- **[especificação, a conferir]** O xHCI dá ao xHC a posse dos TDs e dos buffers a partir do bit de ciclo válido / campainha, até o evento de conclusão.
  O modo tardio **viola essa posse por projeto**: escreve o buffer de um TD já válido. O que garante o comportamento é o **instante de busca do xHC**
  (implementação do RP1), não o texto do xHCI. Isso é fato de engenharia a declarar, não defeito: o resultado é medido (integridade OK), a margem não.
- **Corrida possível (hipótese de pior caso):** a CPU escreve 100–400 B de dados enquanto o DMA do xHC lê o mesmo buffer → pacote *rasgado* (parte antiga, parte nova).
  O tamanho do TD **não muda** (fixado no `queue_out`), então não há risco de protocolo, só de conteúdo. O instante da corrida é a fronteira "último instante seguro".
- **Coerência de cache:** não existe problema (pool NC, `[código]`). Resta o *write buffer* da CPU: nada garante que os stores NC tenham saído do core quando o
  `fill_late` retorna (sem `dsb`). Efeito presumido: dezenas de ns **[hipótese, não medida]**.
- **Ordenação do TRB:** o bit de ciclo é escrito por último com `dmb oshst` (correto, usado só ao enfileirar).
- **Sincronização entre o rig e a `audio_thread`:** fila PCM sob `SpinLock` sem fila; custo ≈ 4 µs ([T8−T7e]); sem corrida de dados, risco de inversão de prioridade já
  mitigado pelo core 3 exclusivo e `audio_hold` no reinício.

### 4.4 Desenho sem corrida para "descritores antes, dados depois" (proposta, não implementada)

Em ordem crescente de mudança. Todas dependem de aprovação e de R2 (o instante de busca).

1. **Manter o desenho atual, medir a margem** (R2). Custo: zero em código de produção. Resultado: o "último instante seguro" por taxa e a margem real da guarda 0.
2. **`dsb st` depois do `fill_late`** (Core, uma linha) para limitar o *write buffer*; só se R2 mostrar sensibilidade de dezenas de ns. Custo: ≈ 0.
3. **Publicar por troca de ponteiro:** manter o TD válido apontando a um buffer de silêncio e, quando o bloco estiver completo no buffer de dados,
   trocar o `param` (64 bits, store alinhado) do TRB para o buffer pronto. O resultado do race vira **binário** (silêncio ou pacote inteiro), nunca rasgado.
   **Risco:** modifica um TRB válido (também fora da letra do xHCI); o xHC pode ter o TRB em cache (então sai silêncio, igual hoje). Só vale se R2 mostrar pacotes rasgados.
4. **Frame ID com SIA=0** (`XHCI_CONTROL_MAP.md` §M2): amarra cada TD a um mf explícito; mudança de arquitetura; só se a ordem IN/OUT for controlável por aí.

## 5. Economia potencial (µs) por etapa, com o que sustenta cada limite

| Origem | Limite superior hoje | Premissa | O que decide |
|---|---|---|---|
| Software do host (E4+E5+E8) | ≤ ~7 µs (2,4 + ~1 + 4) | cadeia vazia, S2 | trocar fila PCM por anel sem trava e reordenar `on_cap` (R6); **benefício irrisório** |
| IN→OUT no host (T10−T1) | ≤ **125 µs** (127 → ~2 µs se IN e OUT coubessem no mesmo mf) | o xHC serve o OUT depois do IN no mesmo mf e o DSP cabe entre eles | R3 (ordem física IN/OUT) |
| Janela de DSP | de ≈ 123 µs para ≈ 123 µs + Δ | o xHC busca o OUT mais tarde no mf; Δ = quanto mais tarde | R2 (curva de fase de escrita) |
| Patamar do round trip entre aberturas | até **250–500 µs** (mediana → mínimo da distribuição; P3) | a origem do patamar é controlável pelo driver (partida), não do aparelho | **desconhecida**: R0/R5; os experimentos B e C de `AUDIO.md` §26.5 foram negativos |
| Aparelho (DAC+ADC+FIFO) | 0 | hardware | fora do controle |

**Hierarquia:** o maior item *potencial* (patamar de partida, ≤ 500 µs) tem causa **desconhecida e talvez do aparelho**; o item pedido pela hipótese central
(ordem IN/OUT no mf) vale **no máximo 125 µs (≈ 9–10 % de um round trip de 1250–1375 µs)** e só se o hardware permitir.
