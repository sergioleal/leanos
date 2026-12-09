# Transport: a janela IN→OUT no mesmo microquadro é limite físico ou da nossa implementação?

Relatório da etapa 3 (só pesquisa; nenhum código operacional alterado, nenhum pacote montado, cartão intocado, nada pedido ao Player).
Classes de evidência: **[código]** arquivo:linha lido; **[spec]** texto do PDF (xHCI 1.2 da Intel e datasheet do RP1, lidos nesta sessão); **[dado]** medida já existente;
**[inferido]**; **[hipótese]**; **[ausente]** procurado e não encontrado nas seções lidas.
Frase-guia do usuário: "até agora demonstramos que utilizamos o próximo ônibus; ainda não demonstramos que somos obrigados a utilizá-lo".

> **Nota de numeração (2026-12-09):** as linhas de `xhci.rs` citadas abaixo são do commit anterior ao rebase sobre `pacote-nam`; na branch `claude/transport-exp` as funções estão ≈ +23 linhas depois (`queue_out` 520, `feed` 564, `fill_late` 615, `on_cap` 732). Os testes autorizados estão em `RESEARCH_BACKLOG.md` §7.

## A. Pergunta prioritária (gestora 12:25): existe mecanismo SEGURO para entregar os DADOS do OUT depois do descritor?

### A.1 Resposta direta

**Não encontrei mecanismo documentado e seguro** (nem na xHCI 1.2 nem no datasheet do RP1) para preencher o conteúdo de um buffer OUT **depois** de o TD correspondente ter sido entregue ao xHC (bit de ciclo escrito). A xHCI é **omissa** sobre quando o xHC lê o buffer de dados: nenhuma seção lida (4.10.3.1, 4.11.1, 4.11.2.x, 4.14.2.1, 4.14.2.1.4, 5.3.4) diz que o buffer só é lido "no início da transação", nem que pode ser lido antes, nem proíbe ou permite modificá-lo. O **IST (4.14.2.1.4, 5.3.4) refere-se só a TRBs** ("how the host controller pre-fetches and caches TRB structures").
O RP1 (datasheet cap. 5) declara FIFO de saída HS de **3 pacotes** e "TRB caches" dimensionados, o que torna **plausível** (não documentado) que o xHC leia dados antes da transação. O instante efetivo da leitura DMA no RP1 é **desconhecido**.
Consequência (a regra do usuário): **se** o controlador exigir as amostras OUT prontas antes do início do mf em que são transmitidas, o ciclo IN → DSP → OUT no mesmo mf **não é viável pelo mecanismo convencional**, independentemente de o DSP levar 30, 10 ou 1 µs. **Isso não está estabelecido para o RP1: está em aberto.**

### A.2 Mecanismos candidatos na xHCI (examinados no texto)

| Mecanismo | O que a spec diz | Serve para entregar dados depois? |
|---|---|---|
| Bit de ciclo / Enqueue (4.9, 4.11.1) | O TRB passa ao xHC quando o ciclo muda; Parâmetro e Status "shall be initialized prior to writing the Control component", senão "undefined xHC behavior" (4.11.1). Fala do **TRB**, não do buffer. | Só entrega o TRB. "Dados prontos antes do ciclo" é a única leitura segura. |
| Campainha (doorbell) | Coloca o endpoint na agenda; não "libera" dados. | Não. |
| IST (4.14.2.1.4, 5.3.4) | Antecedência mínima para TRBs; "undefined behavior" se um TD isoch parcial for encontrado porque o IST não foi respeitado. | Não; reforça que o **TD** deve estar pronto cedo. |
| Immediate Data (IDT) | Dado **dentro do TRB** (poucos bytes); o TRB ainda precisa estar pronto antes do ciclo. 6 quadros × 4 canais × 4 B = 96 B. | Não (limite de bytes e a mesma regra). |
| TD de vários TRBs / Chain / ENT | ENT só vale se o xHC não faz prefetch; TD parcial = "undefined behavior". | Não. |
| Frame ID / SIA=0 | Escolhe o **quadro (1 ms)**; não dá hora de leitura do buffer. | Não. |
| Stop Endpoint / Set TR Dequeue | Permite editar o anel com o endpoint parado. | Não em tempo real (parar o endpoint a cada mf destrói o fluxo). |
| No Snoop (4.18) | Atributo PCIe da leitura; relevante para coerência, não para o instante. | Não. |

Logo, **nenhum mecanismo documentado**. O que existe é comportamento **não especificado**: escrever no buffer depois de entregue; depende do hardware.

### A.3 Tabela por elemento: precisa estar pronto antecipadamente?

| Elemento | Pronto antes? | Base |
|---|---|---|
| Descritor (TRB) do OUT | **Sim** | [spec] 4.14.2.1.4 (IST); Ring Underrun se o anel estiver vazio (4.14.2.1) |
| Endereço do buffer (Data Buffer Pointer) | **Sim** (faz parte do TRB) | [spec] 4.11.1 |
| Tamanho (Transfer Length) | **Sim** (parte do TRB) | [spec] 6.4.1.3; [código] `xhci.rs:531-535` (`status = off`) |
| Conteúdo definitivo do buffer | **Deve estar pronto antes de ir ao DMA, salvo mecanismo seguro documentado** (não existe, §A.2) | [spec] omissa; regra do usuário |
| Instante efetivo da leitura DMA | **Desconhecido no RP1**: sem documentação e sem medida direta; só indícios (§A.4) | [?] |

### A.4 O que o código faz HOJE (modo tardio) e a correção de um erro meu

**Sim: hoje já preenchemos o buffer depois de entregar o TD, por projeto.** Pontos exatos:

1. **Entrega do TD com silêncio e ciclo válido:** `queue_out` (`xhci.rs:497-538`). No modo tardio `late = usb_audio::late()` pula `pcm_take` e escreve silêncio (`:509-511`); `Ring::push` escreve Parâmetro, Status e **por último** Control com o bit de ciclo (`:174-181`, `dmb oshst`): o TD passa a ser do xHC. Depois `feed` toca a campainha (`:581`). O anel mantém até **32 TDs** (`LATE_DEPTH`, `:283`, `:568`) = 4 ms.
2. **Escrita do PCM por cima do buffer já entregue:** `fill_late` (`xhci.rs:592-651`), callback `put`: `write_volatile((base + o) as *mut i32, v << 8)` (`:616-624`). O cursor (`LateCursor::fill`, `usb_audio.rs:378-415`) escreve em pacotes `slot ≥ safe = done + lead_max` (`xhci.rs:594`). Com **guarda 0** (`set_latency`, `usb_audio.rs:798-817`) `safe == done`: o PCM entra no **primeiro pacote ainda não concluído**, que o xHC talvez já esteja lendo (comentário do próprio código, `usb_audio.rs:808`).
3. **Quando:** o laço de `audio_thread` (core 3) chama `service()` → `feed()` → `fill_late()` a cada volta (`usb.rs:228`; `xhci.rs:408-424,541-587`). Fase típica: T8 ≈ T1 + 4,3 µs (`USB_MICROFRAME_ARCHITECTURE.md` §3).
4. **Ponto de segurança:** a spec só garante a posse do **TRB** (ciclo + campainha). O código **não tem ponto de segurança para o conteúdo do buffer**: usa o contador `done` (conclusão tratada) como proxy. Cursor em pacote já concluído (`slot < done`) → `LATE_DONE`; na janela `done ≤ slot < safe` → `LATE_JUMPS` (`usb_audio.rs:390-396`). Com guarda 0 só `late_done` registra atraso (`ENVELOPE_OPERACIONAL_XHCI.md`, P4). Isso **detecta atraso depois do fato**; um pacote **em transmissão** (ainda não concluído) pode já ter sido lido e sair como silêncio ou parcial sem nenhum contador reagir, a não ser o clique ausente no rig.
5. **Instante mais tardio testado sem perda (o que realmente existe):**
   - `AUDIO.md` §12 (linhas 438-445): com fila fixa de 32 TDs a guarda desceu a **0,5 ms (4 pacotes)** sem perder nada; o dado é lido "a ≤ 3 pacotes do envio" (**inferido**, "não provada por medida direta").
   - Guarda **0** (#0176–#0192): clique íntegro em todos os passos de carga 0–123 µs/mf, 3 aberturas, 3 taxas; 124 µs/mf inválido (`ORCAMENTO_TEMPORAL_DSP.md`).
   - O instante da escrita **não foi varrido** nesses testes (varia com a carga); `late_done` só existe desde o P4 e não aparece por passo (`TAXAS_CONSOLIDADO.md:1174`).
   - **Correção de erro meu (etapa 1 e este relatório):** li o "teto de carga 123 µs válido, 124 inválido" como **prazo de busca do xHC**. O `ORCAMENTO_TEMPORAL_DSP.md` o descreve como limite de **vazão** ("125 µs de CPU por 125 µs de áudio", H5). Portanto **o 123 µs não é evidência do instante de leitura DMA**. A evidência real é: guarda 0 com escrita ≈ T1 + 4,3 µs em regime, íntegra. O instante mais tardio **varrido** é **nenhum** (era o que o T2/`fase=` mediria; está suspenso). As linhas do relatório marcadas com ⚠ citam o 123 µs como prazo e devem ser lidas com esta correção.
6. **Leitura honesta:** a integridade em guarda 0 é fato empírico do RP1 neste regime (o xHC leu o dado escrito ≈ 4 µs depois do evento IN). **Não prova** que a escrita possa ser adiada para ≈ 100 µs depois (isso é o que o R2 variaria) e **não é mecanismo seguro** no sentido da spec: violação de posse tolerada pelo hardware, sem garantia contra condição de corrida nem coerência.

### A.5 O que isto muda no restante do relatório

- O limite de busca do OUT **não está medido**. As contas do §5 e do §12 que usam "123 µs" como prazo (⚠) ficam **condicionais** a **f** (antecedência de leitura do xHC), que é **a** incógnita.
- Prioridade: **R2a** (TD completo submetido a distâncias variadas, sem escrever em buffer entregue) dá o **piso conforme**; se o piso for ≥ 1–2 mf, o ciclo no mesmo mf é inviável pelo mecanismo convencional. R1b segue útil (dado IN antes do evento). **Não** fazer, sem garantia documentada: varrer o instante de escrita em buffer entregue (o antigo T2).
- Um mecanismo **seguro** de dados tardios só existiria com garantia do fabricante (dwc_usb3 v3.30b) sobre a janela de leitura do buffer; nenhuma documentação pública a oferece (datasheet do RP1 parcial).


**Correção de formulação.** Os documentos anteriores diziam que o retorno no mesmo microquadro era "contra" os dados (Ho1/Ho2). Isso era forte demais. O que existe é:
o **evento** de conclusão do OUT chega ≈ 1 mf depois do evento do IN. Quando a transação OUT ocorre no barramento, e quando o xHC lê os dados do OUT, **não são observados**.
Os eventos de conclusão não são instantes físicos (§3). O retorno no mesmo mf **não está demonstrado nem refutado**.

## 0. Conclusão em 6 linhas

1. A **especificação xHCI não obriga** o OUT a sair depois do IN, nem a sair em outro mf; ela é **omissa** quanto à ordem entre endpoints no mf e ao instante da leitura dos dados do OUT ([spec]/[ausente], §4).
2. O nosso driver **não toma nenhuma decisão explícita** que escolha o mf seguinte: usa SIA=1 (quando "o mais cedo possível"), Frame ID nunca; o "+1 mf" é consequência observada, não escolha de código ([código], §2).
3. O que **decide** a posição do OUT no mf é o agendador do xHC do RP1 (Synopsys dwc_usb3 v3.30b, xHCI 1.2, FIFO de saída de 3 pacotes HS e "tolerância a alta latência do sistema" [spec datasheet cap. 5]). A ordem e o instante da leitura dos dados são **desconhecidos** (nenhuma documentação pública, nenhuma instrumentação nossa).
4. Existe um **limite medido**: dado escrito até ≈ 123 µs depois do evento IN sai no mf seguinte; depois disso, +125 µs ([dado] teto de carga). Isso mostra que a leitura dos dados do OUT (ou a sua prefetch) acontece **antes** do próximo evento IN. Não mostra se o OUT poderia sair no mesmo mf do IN. ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**
5. Os experimentos preparados antes (T2/R2 `fase=`) **escrevem em buffers já entregues ao xHC** (o modo tardio faz isso por projeto): **não devem rodar** sob as regras desta etapa; §6 propõe substitutos conformes (R2a, R2b) e uma medida nova, só de leitura, que pode dar ganho imediato (R1b).
6. Recomendação (§10): **investigar experimentalmente**, em ordem R4 → R1b → R2a → R2b → R3; **sem** implementar alteração antes de R1b/R2a. Nenhuma execução sem autorização do usuário.

## 1. Premissas (as do usuário, mais o que já era dado)

| Item | Valor | Fonte |
|---|---|---|
| Microquadro | 125 µs; 48 kHz → 6 amostras nominais por mf (5–7) | [dado] |
| Cadeia NAM Full + IR curta + LOPS | p99,9 ≈ 30 µs (F1) | usuário |
| NAM + IR longa + LOPS | ≈ 56 µs (percentil observado, não limite) | usuário |
| Round trip observado | ≈ 1 mf adicional entre eventos IN e OUT; patamares de 125 µs | [dado] P3 |
| T10 − T1 no #0192 | +2,4 µs **de fase** dentro do mf; distância 127 µs (S2) = 1 mf + 2,4 µs | [dado] `USB_MICROFRAME_ARCHITECTURE.md` §3 |
| IST do xHC | 1 microquadro (log de init, campo HCSPARAMS2[3:0] = 1, bit 3 = 0) | [dado] `docs/AUDIO.md` linhas 158 e 177; valor bruto completo só com R4 |
| Ordem física IN/OUT e instante da leitura DMA do OUT | desconhecidos | — |

## 2. O código atual (arquivo, função, trecho)

Todos os caminhos são relativos a `src/drivers/`. Linhas do commit desta branch.

| # | Pergunta do usuário | Resposta | Onde |
|---|---|---|---|
| 2.1 | Como IN e OUT são configurados | Três endpoints isócronos (OUT de dados, IN de feedback, IN de captura) entram **no mesmo comando Configure Endpoint** (`add |= 1 << dci` para cada um; um só `TRB_CONFIGURE_EP`). Contexto de cada um: `Interval = bInterval − 1` (→ 0 = 125 µs nos de dados), `CErr = 0`, `MaxBurst = 0`, `MPS` do descritor, **Average TRB Length = MPS** (não o tamanho real do pacote), Max ESIT Payload = MPS. | `xhci.rs:1649-1670` (`setup_audio`, laço `for (dci, ty, mps, ival, ring_bus) in eps`, `w(ep + 16, mps \| (mps << 16))`) |
| 2.2 | Ordem de configuração/ativação | Configuração: OUT, feedback, IN, **simultâneos** num comando. Ativação (campainhas, em `start()`): **feedback → IN (captura) → OUT**; o OUT só toca a campainha na 1ª passada de `feed()` depois de `start()`. Cada campainha é separada por µs de CPU e MMIO sobre PCIe. | `xhci.rs:472-483` (`start`: `ring_doorbell(fb_dci)`, `ring_doorbell(c.dci)`), `:581` (`feed`: `ring_doorbell(out_dci)`) |
| 2.3 | Como os TDs são preparados | Um TD = **um** TRB Isoch (sem encadeamento): `control = (TRB_ISOCH << 10) \| TRB_SIA \| IOC?`, `status = comprimento \| (AUDIO_IR << 22)`; TBC = TLBPC = TD Size = 0; Frame ID = 0 (ignorado com SIA=1). O ciclo é escrito por último (`Ring::push`, `dmb oshst`). | `xhci.rs:343-347` (`CapStream::queue`), `:489-493` (`queue_fb`), `:531-535` (`queue_out`), `:174-181` (`Ring::push`) |
| 2.4 | Frame ID / Schedule Immediately | `TRB_SIA = 1 << 31` em **todos** os TDs; Frame ID nunca é escrito. Logo o xHC ignora o Frame ID e agenda "o mais cedo possível" ([spec] 6.4.1.3: "Frame ID is ignored and the Isoch TD is scheduled as soon as possible"). Nada no driver escolhe um microquadro. | `xhci.rs:32` (`const TRB_SIA`); usos acima |
| 2.5 | Quando as campainhas tocam | Feedback: no `start()` e a cada 8 eventos de feedback; IN: no `start()` (depois nunca mais, o anel é circular e repõe TDs em `on_cap`, que toca a campainha ao repor); OUT: **a cada `feed()` que enfileirou algo** (no modo tardio, praticamente a cada mf). | `xhci.rs:475,480,581,702`; `on_cap` repõe e toca (`xhci.rs:709-760`) |
| 2.6 | Quantas transferências ficam antecipadamente enfileiradas | **OUT**: modo normal `AUDIO_LEAD_MAX` = 464 pacotes (58 ms) (`xhci.rs:278`); modo baixa latência/tardio: `target = LATE_DEPTH_RT.max(lead_max+2).min(LATE_DEPTH)` com `LATE_DEPTH` = 32 (4 ms) (`xhci.rs:283,568`); anel de 512 TRBs. **IN**: `CAP_FILL` = 240 TDs pré-enfileirados (`xhci.rs:324,477`). **Feedback**: 120 TDs. | idem |
| 2.7 | Quando as amostras IN ficam disponíveis ao DSP | `on_cap` (tratamento do evento IN = **T1**) lê o buffer e chama `usb_audio::cap_push`; o app lê depois. O driver **só vê** o dado quando o laço de `audio_thread` (core 3 exclusivo, laço ocupado) tira o evento do anel: `service()` → `ev.pop()` → `on_event`. Interrupter 1 **sem IRQ** (só `ERSTSZ/ERDP/ERSTBA` programados; polling). | `usb.rs:228-235` (`audio_service`), `xhci.rs:408-424` (`service`), `:1691-1693` (registradores do interrupter) |
| 2.8 | Quando as amostras OUT são entregues ao xHC | Normal: `queue_out` escreve o PCM **antes** de `push` (o ciclo é o último). **Modo tardio**: o TD é enfileirado com **silêncio** (ciclo já válido, TD já do xHC) e `fill_late` **escreve o PCM por cima do buffer** depois, a partir de `done + lead_max` (guarda 0 nos testes) — **escrita num buffer cuja posse já foi passada ao controlador**. | `xhci.rs:509-511` (`late` → pcm não vai no `queue_out`), `:592-651` (`fill_late`) |
| 2.9 | Como T1 e T10 são registrados | T1 = `traco::rec(1, mfindex(), …)` em `on_cap` (evento IN **tratado**); T10 = `traco::rec(2, mfindex(), …)` em `on_event` (evento OUT **tratado**); T8 = `traco::rec(3, …)` em `fill_late`. Todos carregam o `cntpct` do **tratamento** pela CPU e o `MFINDEX` lido nesse instante (MMIO por PCIe, ≈ 1–2 µs). | `xhci.rs:680`, `:741`, `:614`; `traco.rs:1-12` |
| 2.10 | Existe decisão explícita do nosso driver que escolha o mf seguinte? | **Não encontrada.** Nenhum código calcula "mf alvo" para o OUT: SIA=1; o TD escrito é o primeiro ainda não concluído (`s − done = 0` em ≥ 96 % dos blocos S2). A diferença de 1 mf entre eventos IN e OUT **emerge** da combinação (a) instante em que o PCM chega ao TD, (b) quando o xHC lê o TD/dados, (c) quando posta os eventos. Cada um desses está só parcialmente observado. | busca em `xhci.rs`: nenhum uso de Frame ID, nenhuma leitura de `MFINDEX` para decidir submissão |

Comportamento observado ≠ obrigatório: nada do que está acima fixa o mf; é **a combinação** acima que ainda não foi decomposta.

## 3. A linha temporal real: 12 eventos

Convenção: **D** = diretamente mensurável com a instrumentação atual; **I** = inferível com margem; **N** = não observável hoje (**N\*** = observável com instrumento novo simples, ver §6).

| # | Evento | Classe | Como / margem | Instrumento existente |
|---|---|---|---|---|
| 1 | início físico da transação IN no barramento | **N** | só analisador USB; limite superior: IN ≤ ~11 µs a 192 kHz (cálculo) | — |
| 2 | conclusão física do IN | **N** | idem | — |
| 3 | escrita DMA das amostras IN na RAM | **N\*** | **sentinela**: preencher o buffer IN com valor impossível e ler em laço ocupado no core 3; resolução ≈ 0,1–1 µs. **[hipótese, não verificada no texto]**: o xHC escreve os dados antes de postar o evento (ordem normal de uma transferência por DMA), logo (3) ≤ (5); a sentinela decide. | nenhum hoje |
| 4 | amostras disponíveis ao DSP | **N\*** | = (3), pode ser **anterior** ao evento. Hoje o DSP só começa em (5)→(6). | — |
| 5 | notificação do IN ao driver (evento IN no anel) | **D/I** | a CPU vê o evento no polling; instante real do `write` do xHC fica entre a volta anterior e a atual do laço (resolução do laço, alguns µs) | T1 |
| 6 | início do DSP | **D** | T2/leitura pelo app | traço tipo 4 |
| 7 | término do DSP | **D** | escrita do app na fila PCM | traço tipo 5 (T7) |
| 8 | dados OUT disponíveis na RAM | **D** | `fill_late` escreve o PCM no TD (modo tardio) | T8 (traço tipo 3) |
| 9 | leitura DMA dos dados OUT pelo xHC | **N** | **sem instrumento**. Só **inferível** de forma indireta: o limite ≈ 123 µs (clique escrito depois dele sai 1 mf mais tarde) mostra que (9) ocorre antes de ≈ T1 do mf seguinte; o grau de antecedência é desconhecido. | teto de carga | ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**
| 10 | início físico da transação OUT | **N** | só analisador | — |
| 11 | conclusão física do OUT | **N** | idem | — |
| 12 | notificação do OUT ao driver (evento OUT no anel) | **D/I** | idem 5 | T10 |

Observação: T1 ≈ evento 5 e T10 ≈ evento 12 são **instantes de tratamento**, não físicos. `T10 − T1 = +2,4 µs` de fase compara dois instantes de tratamento. É compatível com (i) IN e OUT próximos no barramento, (ii) eventos postados em rajada pelo xHC independentemente da posição física (Ho2), (iii) o laço de polling alinhando os dois tratamentos. A diferença **não diz nada** sobre a ordem física.

## 4. O que podemos controlar (spec, hardware, driver, desconhecido)

Fontes lidas: xHCI 1.2 (Intel, texto extraído do PDF, seções 4.10.3.1, 4.11.2.5, 4.11.2.5.1, 4.14.2.1, 4.14.2.1.4, 5.3.4), RP1 Peripherals datasheet (cap. 5 USB; a Raspberry Pi publicou só parte da documentação). **Não** li o USB 2.0 nem o manual do dwc_usb3 (não público).

### 4.1 Restrições, por origem

| Origem | O que está estabelecido |
|---|---|
| **xHCI** | Um endpoint isócrono ativo processa **um TD por ESIT**; ESIT de `Interval = 0` = 1 mf. "The xHC may schedule multiple Service Opportunities per ESIT." (4.14.2.1). Fronteira de ESIT = bits baixos de `MFINDEX` indo a 0. |
| **xHCI** | **SIA=1**: Frame ID ignorado, TD agendado "as soon as possible" (6.4.1.3). **SIA=0**: o xHC agenda o TD "within one Service Interval of the next match" do Frame ID com o Frame Index (MFINDEX[13:3]) (descrição do Isoch TD, perto da Figura 4-21). O **Frame ID só tem granularidade de 1 ms (quadro)**; para ESIT < 1 ms todos os TDs do mesmo quadro têm o mesmo Frame ID e "starting an IN or OUT Isoch data transfer at an ESIT that is not the first ESIT of a Frame period is currently not supported" (4.11.2.5.1). **Não há como pedir "o mf 5 do quadro" pelo Frame ID.** |
| **xHCI** | Janela válida: `Start Frame ID = (Frame Index atual + IST + 1) mod 2048`, com IST arredondado para quadro se em microquadros (4.11.2.5); `End Frame ID` = Frame Index + 895 ms. |
| **xHCI** | **IST** é "an indicator to system software as to how the host controller pre-fetches and caches **TRB structures**"; o valor é a distância mínima de antecedência com que o software tem de pôr o **TRB**; software soma 1 mf à leitura do MFINDEX. IST=2 → no mais tarde 2 mf antes (4.14.2.1.4). Se o IST não for respeitado: "**undefined behavior** … partially formed Isoch TD" ou Missed Service Error; "the xHC may encounter system latencies that cause it to skip a scheduled Isoch TD even if software has met the IST". |
| **xHCI** | Anel vazio na hora do serviço: Underrun (OUT) / Overrun (IN), endpoint sai da agenda até nova campainha; **SIA=1 + atraso → TD e todos os seguintes saem um ESIT atrasados** (4.10.3). Missed Service Error: o TD perdido é descartado e o xHC ressincroniza. |
| **xHCI** | Contexto do endpoint: o xHC pode usar TBC/TLBPC e Average TRB Length "para gerenciar melhor suas agendas periódicas" (descrição do Isoch TD). |
| **xHCI** | **Ordem entre endpoints dentro do mf e instante de leitura dos dados do OUT: [ausente]** nas seções lidas. O IST fala só de TRBs. A única regra de posse é o bit de ciclo do TRB; **nenhum texto garante ou proíbe** modificar o buffer de dados de um TD já entregue. Logo escrever por cima é **comportamento não especificado**, não proibido nem permitido. |
| **xHCI** | CFC (Contiguous Frame ID Capability) é **obrigatório em xHCI 1.1/1.2** (4.11.2.5); com CFC=1 o xHC confere o Frame ID de todo TD com SIA=0. O datasheet declara conformidade com a 1.2. **HCCPARAMS1 real não lido ainda** (R4). |
| **RP1 (hardware)** | `dwc_usb3 v3.30b`, 2 controladores xHCI 1.2, **dois barramentos USB 2.0 independentes** por controlador, "configured for high system latency tolerance; … High Speed FIFO sizes … three packets, and TRB caches are sized accordingly" (cap. 5). Ligado por PCIe 2.0 x4. Endereços: `usbhost0` 0x40200000 e `usbhost1` 0x40300000 (datasheet tabela 85; o kernel vê `0x1f00200000`/`0x1f00300000` pela janela PCIe). **Nada sobre registradores de agenda, ordem ou antecedência de busca de dados.** |
| **Implementação atual** | SIA=1 sempre; Frame ID nunca; Average TRB Length = MPS (não o real); campainhas FB→IN→OUT; OUT tardio por escrita sobre TD entregue; anel de OUT com até 32 TDs. |
| **Desconhecido** | Ordem física IN/OUT no mf; instante da leitura DMA do OUT; se a posição no mf muda com SIA/Frame ID/Average TRB Length/ordem de campainhas; origem dos patamares de 125 µs. |

### 4.2 As nove capacidades pedidas

| Podemos… | Resposta | Grau |
|---|---|---|
| alterar a ordem de atendimento dos endpoints | **Nenhum mecanismo na xHCI**; o que o driver tem é ordem de campainhas, SIA/Frame ID e contexto; o efeito sobre a ordem física é **desconhecido** (R3) | desconhecido |
| antecipar o IN | só em quadro (Frame ID, 1 ms) e só com SIA=0; efeito intra-mf não especificado | desconhecido |
| postergar o OUT dentro do mf | **não há** parâmetro de posição intra-mf; o que se pode é **postergar a disponibilização dos dados** (e do TD) até o limite de busca do xHC, que é o que o R2 mede | só por R2 |
| influenciar a posição relativa | hipótese Hp3: depende do estado de partida; **testável só indiretamente** (patamar do round trip) ou com analisador | hipótese |
| ordem de ativação dos endpoints | **é decisão do driver** (hoje FB→IN→OUT); a spec não garante que mude algo | testável (R3a) |
| antecedência das submissões | **sim**, é nossa; spec: ≥ IST+1 mf para **TRB**; para **dados** não há regra | R2 |
| reduzir TDs enfileirados antecipadamente | **sim** (`LATE_DEPTH`, `lead_max`); o limite inferior seguro é o IST (+1 mf); abaixo disso, comportamento indefinido/Underrun | testável |
| programar o mf desejado para o OUT | **não** com Frame ID (granularidade 1 ms); **sim, por ordem de TDs** (um TD de comprimento zero consome um ESIT e desloca o OUT em 1 mf: [spec] 4.14.2.1 "zero-length Isoch OUT TD … consuming the Isoch TD for the Service Interval") | spec |
| separar o agendamento do descritor OUT da disponibilização das amostras | **é o que o modo tardio faz hoje**, mas **por escrita sobre TD já entregue**. A separação **conforme** (TRB sem dados prontos) não é permitida/segura sem garantia da spec sobre quando o xHC lê o buffer | ver §6 |

Não assumimos que limitações de drivers convencionais (Linux, que ignora IST/ordem e usa 1–2 mf de folga por segurança) sejam limitações do Inscenity OS: o nosso driver já opera com TD tardio de 32 mf e `s − done = 0`; as folgas do Linux não se aplicam.

## 5. O objetivo temporal: a janela necessária

Esquema: IN no começo do mf → CPU vê o dado → DSP → dados OUT na RAM antes da leitura do xHC → OUT no mesmo mf.

| Parcela | Valor | Classe |
|---|---|---|
| duração do IN no barramento (6 canais, 192 kHz) | ≈ 10,6 µs (cálculo, `USB_MICROFRAME_ARCHITECTURE.md` §2) | [inferido] |
| latência dado→CPU (DMA + evento + laço) | ≤ alguns µs; **N\*** com a sentinela (R1b) | [hipótese] |
| tratamento do driver (leitura, cap_push, app, escrita do PCM) | ≈ 4–7 µs medido (T1→T8) | [dado] |
| DSP, cadeia vazia | **a medir** | — |
| DSP, NAM + IR curta + LOPS | ≈ 30 µs (p99,9 F1) | usuário |
| DSP, NAM + IR longa + LOPS | ≈ 56 µs | usuário |
| sincronização/escrita visível ao xHC (uncached; `dsb`) | ≈ 1 µs [hipótese]; o pool é não-cacheado, sem manutenção de cache ([código] `dma.rs`) | — |
| antecedência de busca do xHC (instante 9 antes do 10) | **desconhecida** | R2 |
| margem de segurança | a decidir; **≥ 1 desvio-padrão de jitter** (2–6 µs medido) mais p99,9 | — |

**Janela necessária** (soma das parcelas acima, em µs, estimativa): cadeia vazia ≈ 10–15; NAM+IR curta+LOPS ≈ **45–55**; NAM+IR longa+LOPS ≈ **70–80**. O IN ocupa ≤ 11 µs do mf; se o OUT pudesse ser **lido** ≥ ~105 µs depois do fim do IN, as três cargas caberiam **fisicamente** no mesmo mf (125 − 11 − antecedência de busca). Isso **não está demonstrado**; é só a conta do espaço disponível. O limite medido (≈ 123 µs entre evento IN e último dado que sai no mf seguinte) diz que a leitura do OUT do mf seguinte ocorre ≈ 2 µs antes do T1 do mf seguinte, **não** quando o OUT do mf atual é lido. ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**

## 6. Experimentos R2 e R3 revisados

### 6.1 R2 original (T2 já commitado): **suspenso**

O T2 (`transport_r2`, `fase=`) varia o instante da escrita do PCM em um TD **já entregue** ao xHC (modo tardio, guarda 0). Pelas regras desta etapa ("NÃO permita escritas em buffers cuja propriedade já foi transferida ao controlador"), **T2 e a variante `fase=` não devem ser executados** como estão. O código e o plano permanecem no commit `65620c7`, congelados; substituir por R2a/R2b.

### 6.2 R2a: antecedência mínima efetiva de submissão (conforme à spec)

| Campo | Conteúdo |
|---|---|
| Pergunta | Com que antecedência (µs, em passos de 125 µs ou menos) o xHC do RP1 ainda executa um TD OUT **completo** (dados prontos antes do ciclo)? Isto é o **IST efetivo**. |
| Variável modificada | O instante da submissão (ciclo + campainha) do TD de índice n, em µs após a fronteira de mf de referência, e a distância-alvo (n mf à frente do `done`). |
| Constantes | Taxa (48/96/192), dispositivo, porta (xHCI0 porta 2), cadeia vazia, SIA=1, TD completo (dados escritos **antes** de `push`), IOC em todos, core 3. **Sem escrita em TD entregue.** |
| Instrumentação mínima | Já existente: eventos OUT com CC (Missed Service = 23, Underrun = 14), `traco` T10, MFINDEX no `push`. Acrescentar só o `MFINDEX`+`cntpct` do `push` do TD marcado. |
| Resultado esperado | Taxa de TDs executados vs distância de submissão: degrau onde começa Missed Service/Underrun. Se o degrau estiver ≥ 2 mf (IST 1 + 1): a distância mínima conforme é 250 µs e a "janela do OUT" não pode ser maior que isso. Se menor, o xHC é mais tolerante que o IST declarado ("usually pessimistic"). |
| Sustenta | CC=Success com distância < IST+1 mf em ≥ 99,9 % de ≥ 10⁴ TDs, estável entre 3 aberturas. |
| Refuta | Missed Service/Underrun sempre que a distância < IST+1. O limite é então **o do xHC** (hardware/spec), não nosso. |
| Benefício | Define o menor atraso **seguro** entre decisão de submissão e transmissão; é o limite sem violar posse. Sem isso, qualquer redução de latência por antecipação do OUT é especulativa. |
| Encerramento | Curva distância × taxa de Missed Service com N e configuração; encerra quando o degrau for estável em ≥ 3 aberturas (dispersão ≤ 1 passo) ou for declarado instável. |

### 6.3 R2b: qual versão do bloco foi transmitida (identificação)

| Campo | Conteúdo |
|---|---|
| Pergunta | Se dois TDs consecutivos tiverem versões diferentes (A e B), qual chega ao aparelho quando o TD B é submetido x µs antes do TD A ser lido? |
| Variável | A diferença (µs) entre submissão e leitura estimada. Sem reescrever buffers: B é **outro TD** (conforme à posse). |
| Dado identificável | O clique carrega **código de amplitude** (por ex. A = 0,25 FS, B = 0,5 FS, em 24 bits) ou **posição** (pulso no 1º ou no 4º quadro do pacote); o loopback analógico do Quantum preserva amplitude relativa, não bits. |
| Constantes/instrumentos | idem R2a; o detector do rig lê a amplitude do clique retornado. |
| Sustenta/refuta | Sustenta: a versão que chega é a do TD submetido antes do limite estimado de R2a; refuta: chega a de um TD anterior (descartado/duplicado). |
| Benefício | Prova que a "versão" transmitida é a esperada; elimina condição de corrida do modo tardio como fonte de erro. |
| Encerramento | N ≥ 10³ cliques por ponto, 3 aberturas. |

### 6.4 R1b: sentinela do IN (novo; só leitura; sem posse envolvida)

| Campo | Conteúdo |
|---|---|
| Pergunta | Em que fase do mf o dado IN aparece na RAM, e quanto antes do evento IN? |
| Variável | Nenhuma (só observa). |
| Instrumento | Preencher o próximo buffer IN com padrão impossível (por ex. `0xDEAD_BEEF`) já recebido; no laço do core 3, ler o 1º e o último word do buffer em cada volta: o primeiro valor diferente fixa o instante (3); comparar com o evento (5) e o MFINDEX (resolução do laço). O pool é não-cacheado: leitura direta. |
| Resultado esperado | Se (3) ≪ (5) em dezenas de µs, o DSP pode começar mais cedo **sem tocar no xHC** (ganho direto; 0 risco de posse). Se (3) ≈ (5), o evento já é pontual e o ganho é zero. |
| Sustenta | Δ(5)−(3) > 5 µs estável. Refuta: Δ ≤ 1 µs. |
| Benefício | Até Δ µs por bloco, **sem** mudar ordem nem protocolo. |
| Encerramento | Distribuição de Δ (µs) por taxa, N ≥ 10⁴, 3 aberturas. |

### 6.5 R3: ordem e fase das transferências

| Campo | Conteúdo |
|---|---|
| Pergunta | Algo que o driver faz (ordem das campainhas, SIA=0 + Frame ID, Average TRB Length real, TBC/TLBPC, desligar o feedback) muda a posição relativa IN/OUT ou o patamar? |
| Variável | **Uma** de cada vez: (a) ordem das campainhas (OUT→IN→FB, IN→OUT→FB…); (b) SIA=0 com Frame ID (só se R4 mostrar CFC=1); (c) Average TRB Length = tamanho real; (d) feedback desligado/mais lento. |
| Constantes | taxa, dispositivo, porta, TDs completos, sem escrita sobre TDs. |
| Instrumentação | R1b (fase do IN na RAM) + fase do evento OUT (T10) + patamar do round trip por abertura (já existente). |
| Só por software | Constância/variação da fase **dos dados na RAM** e dos eventos, e do patamar. **Não** distingue: se OUT e IN trocaram de ordem no cabo. |
| Exige analisador | A ordem física e o instante de cada transação. Um analisador USB 2.0 HS (hardware) resolve. **Recomendação:** só depois de R1b/R2a mostrarem que há algo a ganhar. |
| Sustenta | Mudança ≥ 1 passo de 125 µs na distribuição do patamar, ou mudança da fase ≥ 5 µs entre eventos, ligada a UMA variável. |
| Refuta | Nenhuma variável muda fase nem patamar em ≥ 3 aberturas × 3 taxas. |
| Benefício | Se (a)/(b) mudar a ordem, abre a hipótese de OUT depois do IN no mesmo mf (benefício até 125 µs); senão, trata-se o patamar como propriedade do aparelho/xHC. |
| Encerramento | Cada variante com distribuição de patamar e fase; N ≥ 30 aberturas por variante (como P3). |

## 7. Metodologia incremental (se autorizada)

0. R4 (log único, leitura) e R1b (sentinela), **cadeia vazia**, `saida=original`: o sinal original sai **depois** de a carga computacional ser integralmente executada, para a detecção do clique não depender dos plugins; o atraso algorítmico dos plugins é medido à parte.
1. Carga controlada **sintética**, só tempo de CPU (não DSP real): 0, 10, 20, 30, 60 µs por mf (mesma C2 do LCPC), 48/96/192 kHz.
2. Subir a carga **só enquanto houver benefício investigativo**; registrar a maior carga com retorno dentro do mesmo mf **sem perda** (underrun, Missed Service, tardios).
3. Só então a cadeia real (NAM + IR + LOPS).

## 8. Critérios de sucesso

Três desfechos válidos: (i) eliminar até 1 mf; (ii) aumentar a janela de processamento; (iii) demonstrar que o limite é do hardware e **arquivar**.
Não é sucesso: perdas, mais jitter, bufferização adicional, instabilidade entre boots, condição de corrida, complexidade desproporcional. Uma redução obtida por escrita em TD entregue **não** conta enquanto não houver mecanismo documentado.

## 9. Tabela de entrega

| Pergunta | Resposta | Evidência | Grau de certeza |
|---|---|---|---|
| O que determina a ordem IN/OUT no mf? | O agendador do xHC do RP1 (dwc_usb3 v3.30b). A xHCI não define a ordem entre endpoints; o driver só controla ordem de campainhas, SIA/Frame ID e contextos | [spec] 4.14.2.1 (nada sobre ordem), datasheet cap. 5 (nada sobre agenda), [código] `xhci.rs:472-483` | **Baixa**: omissão de documentação, não prova |
| Podemos alterar essa ordem? | **Desconhecido.** Há 4 variáveis do driver candidatas (R3a–d); nunca foram variadas. Frame ID não escolhe mf (granularidade 1 ms) | [spec] 4.11.2.5.1; [código] nunca variado | Baixa |
| Podemos postergar o OUT dentro do mf? | Não existe parâmetro de posição; só se pode postergar **a submissão/os dados** até o limite de busca. Esse limite é desconhecido | [spec] ausente; [dado] teto de ≈ 123 µs | Média para "não há parâmetro"; baixa para o resto | ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**
| Quando o controlador lê os dados OUT? | **Antes** de ≈ T1 do mf seguinte (≈ 2 µs). Antecedência real em relação ao início da transação: desconhecida | [dado] teto de carga 123 µs (124 inválido), 48/96/192 kHz | **Média** (o limite medido); baixa para a causa | ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**
| Existe uma janela segura para DSP no mesmo mf? | **Não demonstrada.** O que é medido: janela de ≈ 123 µs para o OUT do mf **seguinte**. A conta de espaço (§5) mostra que 45–80 µs caberiam fisicamente | [dado] + [inferido] §5 | Baixa |
| Qual seria sua duração? | Necessária: ≈ 10–15 (vazia), ≈ 45–55 (30 µs), ≈ 70–80 µs (56 µs). Máxima física teórica: ≈ 105 µs (125 − IN − antecedência) | §5 (soma de parcelas; estimativa) | Baixa a média |
| Qual mecanismo limita essa janela? | Hoje o **instante de leitura dos dados do OUT pelo xHC** e a posição do OUT no mf; ambos internos ao RP1 | [dado] teto; [spec] ausente | Baixa |
| O limite é de software ou hardware? | **Nenhum dos dois está demonstrado.** Software não escolhe o mf (SIA=1; §2.10) e gasta ≈ 4–7 µs de 127 µs; o resto está no xHC/RP1 ou na interação com ele | [código], [dado] | Média: "o nosso software não é a causa dominante"; baixa: "o limite é do hardware" |
| Qual o benefício potencial? | Até **1 mf = 125 µs** por retorno (≈ 9–10 % de 1250–1375 µs) se o OUT puder sair no mf do IN; Δ µs (R1b) sem mudar o xHC, se o dado IN aparecer antes do evento | [dado] round trip; R1b | Baixa |
| Qual o menor experimento que o demonstra? | **R1b** (sentinela, só leitura, 0 risco de posse) e depois **R2a** (IST efetivo, TDs completos). Ambos em cadeia vazia, 48/96/192 kHz | §6 | — |

## 10. Recomendação

**Investigar experimentalmente**, nesta ordem, cada passo só com autorização:

1. **R4**: ler HCSPARAMS1/2/3, HCCPARAMS1/2 reais (já preparado, 1 linha de log). Define se existe CFC e o IST bruto.
2. **R1b**: sentinela do IN (novo; instrumento só de leitura, sem posse). Pode dar ganho imediato (Δ de evento vs dado) sem mexer no protocolo.
3. **R2a**: antecedência mínima efetiva (IST efetivo) com TDs completos; **substitui o T2**.
4. **R2b**, se R2a abrir folga: identificação de versão.
5. **R3a–d**, só se 2–3 mostrarem que há algo a ganhar; ordem física só com analisador.

Não implementar nenhuma alteração operacional antes de R1b/R2a. **Arquivar por ausência de benefício** só se R1b mostrar Δ ≈ 0 e R2a mostrar que a antecedência mínima ≥ 2 mf (IST+1): aí o limite é do xHC e a pesquisa encerra com o limite declarado.
Aguardar instrumentação externa é a saída **só** para a ordem física (R3); R1b e R2a não precisam dela.

## 11. Fontes e limites

- xHCI 1.2: PDF da Intel (`extensible-host-controler-interface-usb-xhci.pdf`), texto extraído localmente; seções citadas: 4.10.3, 4.11.2.5, 4.11.2.5.1, 4.14.2.1, 4.14.2.1.4, 5.3.4 (HCSPARAMS2).
- RP1 Peripherals datasheet (Raspberry Pi Ltd, 2023), cap. 5 (USB). **Parcial**: sem registradores de agenda.
- USB 2.0 (cap. 5 e 11): **não lido**; a ordem de periódicos no mf é política do host controller (não verificada).
- Mensagens de lista do kernel Linux (discussão da janela de Frame ID) conferem o texto do 4.11.2.5; são fontes secundárias.
- Código: `src/drivers/xhci.rs`, `usb.rs`, `traco.rs`, `usb_audio.rs`, `audio_soak.rs`, `src/syscall.rs`.

## 12. Complemento (gestora, 2026-12-09 11:50): o ciclo IN → DSP → OUT dentro de um microquadro

Objetivo do usuário: o "ônibus de saída" (OUT) esperar o "passageiro" (bloco processado) **dentro do mesmo mf**, eliminando 125 µs sem bufferização nem perda de capacidade. Ainda **não demonstrado** que o xHC do RP1 permita (§3, §4).

### 12.1 Carga de DSP (lb1 #0228, 48 kHz, passada 1, 1 boot: **provisório**)

| Cadeia (célula lb1) | DSP p99,9 (µs) | Folga nominal 125 − p99,9 (µs) | DSP máximo (µs) | Observação |
|---|---|---|---|---|
| NAM Full (2.1) | 29,2 | 95,8 | não informado | — |
| NAM + IR curta + LOPS (5.1/5.5) | 30,5 | 94,5 | não informado | — |
| NAM + IR longa + LOPS (5.6) | 56,2 | 68,8 | **126,8** (48 kHz) | acima de 125 µs; **a folga por p99,9 não é folga de pior caso** |

Um bloco de 126,8 µs **não cabe sequer na arquitetura atual** (limite medido de ≈ 123 µs, §0): hoje esses blocos custam +125 µs; no desenho "mesmo mf" a janela é **menor**, portanto os blocos extremos falhariam mais cedo. O desenho exige tratar o pior caso (tarefa para a cadeia, fora do transporte) **ou** aceitar o fallback "OUT no mf seguinte" para o bloco atrasado, **sem** escrever em TD entregue. ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**

### 12.2 Arquitetura atual (OUT no mf seguinte), 48 kHz, S2 + modo tardio

Legenda: **[M]** medido; **[I]** inferido/estimado; **[?]** desconhecido hoje.

```
 mf k                                              mf k+1
 |<------------------ 125 µs ------------------->|<------------------ 125 µs ----->
 t=0                                              t=125                      t=250
 |  IN k   |                                      | OUT k+? na rede |
 | ~3,4 µs |                                      |                 |
 | [I]     |
      T1 (evento IN visto)  [M]  fase ≈ +x µs do mf
        \__ tratamento do driver  4–7 µs [M] (T1→T8: leitura, cap_push, app, escrita do PCM)
              \__ DSP 30 (p99,9) / 56 (p99,9) µs [M, lb1 provisória]; máx 126,8 [M]
                    \__ dados OUT escritos no TD (T8) [M]
                          \_ limite de busca do xHC do OUT do mf k+1: ≈ T1(k+1) − 2 µs  [M] (teto 123 µs) ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**
                                                |--- leitura DMA do OUT (≈ aqui, antes do T1 do mf k+1) [?] ---|
                                                | OUT sai no mf k+1 (transação) [?], evento T10 ≈ T1(k+1) + 2,4 µs [M]
 distância total host IN→OUT = 127 µs = 1 mf + 2,4 µs [M]
```

Orçamento atual por etapa (µs, nominal): IN no cabo ≈ 3,4 [I] + latência DMA/evento até o driver [?] + driver 4–7 [M] + DSP 30 / 56 [M] + sobra até o limite de busca (123 − 7 − DSP − ...) = **margem ≈ 123 − 7 − 56 = 60 µs (cadeia longa) / 86 µs (curta)** [I, diferença de medidas]. O OUT sai ≈ 1 mf depois **apesar** dessa margem: a janela "sobra", mas é gasta em esperar o mf seguinte. ⚠ **[ver Seção A.4: o 123 µs/mf é teto de VAZÃO de CPU, não prazo de busca do xHC; esta linha não prova o instante da leitura DMA]**

### 12.3 Arquitetura desejada (IN → DSP → OUT no mesmo mf)

```
 mf k (125 µs)
 |  IN   |<- DMA ->|<- driver ->|<----- DSP ----->|<- margem ->|<- busca/DMA do OUT ->| OUT |
 | 3,4   | ≤1–2 [?]|   4–7 [M]  | 30 / 56 [M]      |  ≥ ? [I]   |  antecedência f [?]  | ≤ 3 |
 0       3,4       ~6           ~12               42 / 68        ...                     ~125
        (IN visto)  (T1)        (T8 ≈ dados prontos)              ^ último instante em que
                                                                    o xHC ainda lê o OUT [?]
```

Orçamento desejado, p99,9, 48 kHz (µs; **soma das parcelas [I]**):

| Etapa | Cadeia curta (30,5) | Cadeia longa (56,2) | Classe |
|---|---|---|---|
| IN no cabo (3,4; 192 kHz: 10,6) | 3,4 | 3,4 | [I] cálculo |
| DMA do IN → RAM → evento visto | 1–2 | 1–2 | [?] (R1b mede) |
| Driver (T1→T8) | 4–7 | 4–7 | [M] |
| DSP | 30,5 | 56,2 | [M] provisório |
| **Subtotal até os dados OUT prontos** | **≈ 39–43** | **≈ 65–69** | [I] |
| Escrita visível ao xHC (`dsb`, pool não-cacheado) | ~1 | ~1 | [I] |
| Antecedência de busca do xHC antes da transação OUT | **desconhecida (f)** | **desconhecida (f)** | [?] (R2a mede) |
| Transação OUT (3,4; 192 kHz: 7,3) | 2,5–3,4 | 2,5–3,4 | [I] |
| Margem de segurança (jitter 2–6 µs + folga p99,9→máx) | 6–10 | 6–10 | [I] |
| **Total necessário** | **≈ 50–58 + f** | **≈ 75–83 + f** | [I] |
| **Cabe em 125 µs se f ≤** | **≈ 67–75** | **≈ 42–50** | [I] |

Leitura: para a cadeia **longa**, o desenho só funciona se o xHC buscar os dados do OUT **no máximo ≈ 42–50 µs antes** da transação, **e** se o OUT puder ser posicionado nos ≈ 40 µs finais do mf. O limite medido hoje (dado lido ≈ 2 µs antes do T1 do mf seguinte) não diz qual é f. Com DSP no pior caso medido (126,8 µs), **não cabe** em nenhuma hipótese: precisa de política de pior caso.

### 12.4 O que descontar da folga nominal (95,8 / 94,5 / 68,8 µs)

| Desconto | Valor (µs) | Classe |
|---|---|---|
| IN no cabo até o dado na RAM (3,4 + DMA 1–2) | 4–6 | [I] |
| Driver T1→T8 | 4–7 | [M] |
| Escrita visível ao xHC + busca antecipada f | 1 + f | [I]/[?] |
| Transação OUT | 3 | [I] |
| Margem | 6–10 | [I] |
| **Folga útil** (nominal − descontos) cadeia curta / longa | **≈ 62 − f ... 74 − f** / **≈ 36 − f ... 50 − f** | [I] |

Ou seja: **o espaço existe no papel** (folga útil ≥ 36 µs mesmo na cadeia longa se f ≈ 0). O que decide é **f** e a **posição do OUT dentro do mf** (hoje desconhecidos): é o que R1b/R2a/R3 medem, sem escrita sobre TD entregue.

### 12.5 Implicações para a recomendação (§10)

- A ordem R4 → R1b → R2a → R2b → R3 **se mantém**. A questão do usuário é exatamente "qual é f e onde fica o OUT"; R1b dá o início real do DSP (o ganho "sem mudar o protocolo"); R2a dá o menor f seguro **conforme**.
- Antes de falar em ganho, registrar **p99,9 e máximo** por cadeia e taxa na mesma tabela (regra da gestora). Os valores 29,2/30,5/56,2 µs (p99,9) e 126,8 µs (máx 5.6, 48 kHz) são **provisórios** (1 boot, passada 1).
- Sem bufferização: qualquer variante que compense a falta de folga atrasando o OUT por mais um mf **é** o desenho atual; só conta como ganho o que mantém o OUT no mesmo mf **sem perdas**.
