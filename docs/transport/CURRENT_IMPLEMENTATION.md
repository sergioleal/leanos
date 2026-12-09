# Transport: o que o código faz hoje (auditoria do caminho das amostras)

Sessão Transport, 1ª etapa (só leitura de código, documentação e dados existentes; nenhum código, pacote, cartão ou experimento).
Fonte: worktree `claude/transport-docs-7aa16e`, base `7c39914`. Todo item abaixo é **[código]** (lido) salvo marca em contrário.
Interpretações são hipóteses (sustenta / refutaria / teste) e vivem em `USB_TIMING_MODEL.md` e `RESEARCH_BACKLOG.md`.
Leitura de contexto: `TRANSPORT_OVERVIEW.md`. Siglas: TD = transfer descriptor (um pacote isócrono aqui); TRB = transfer request block;
xHC = controlador; ESIT = intervalo de serviço isócrono; mf = microquadro (125 µs); NC = memória "normal sem cache".

## 1. Mapa de arquivos

| Arquivo | Papel no transporte |
|---|---|
| `src/drivers/xhci.rs` (2086 linhas) | reset e init do xHC, anéis, enumeração, `setup_audio`, `AudioStream` (OUT, feedback, captura IN), eventos, reinício do fluxo |
| `src/drivers/usb_audio.rs` (1409) | parser UAC2, escolha de alternate, `LateCursor` (modo tardio), fila PCM, anel de captura, contadores/DIAG, `mfindex()` |
| `src/drivers/usb.rs:202` | `audio_thread`: laço do serviço de áudio (core 3, sem tick) |
| `src/drivers/dma.rs` | pool de DMA de 2 MiB, NC, alocação "bump" com dono e reuso adiado de uma geração |
| `src/drivers/traco.rs` | traço T1–T10 (anel de 65 536 eventos, cntpct + MFINDEX); só mede |
| `src/drivers/audio_soak.rs` | motor de medida do round trip dentro da thread de áudio (clique alinhado ao MFINDEX) |
| `src/syscall.rs:154/284` | `audio_write` (26) e `audio_read` (43): fronteira usuário ↔ kernel |
| `user/src/bin/rig.rs` | rig de usuário: lê a captura, roda a cadeia, escreve a saída (S1 bloco fixo, S2 variável) |
| `src/main.rs:91`, `src/arch/mmu.rs` | o pool de DMA é mapeado **sem cache** |

## 2. Inicialização do xHC (`Xhci::new`, xhci.rs:807)

- Sanidade dos registradores (0xDEADDEAD = bloco desligado), espera `CNR=0`, para (`HCH`), `HCRST`, espera.
- `CONFIG` = min(MaxSlots, 32); DCBAA (+ scratchpad se pedido); command ring de 64 TRBs; event ring 0 de 1024 TRBs (1 segmento, ERST de 1 entrada).
- `USBCMD.RUN`; teste de DMA com um No-Op (a controladora tem de ler nosso comando e escrever o evento).
- `PP` ligado em todas as portas e **espera fixa de 1,5 s**.
- Log de uma linha: `... interrupters, contexto 32/64 B, DMA +0x10_0000_0000 ok, IST n microquadros|quadros`. No Pi 500 o `dma_off`
  é `0x10_0000_0000` (janela de entrada do PCIe → RAM física 0, `pcie_brcm.rs:73`). O RP1 enxerga a RAM através do BCM2712 por PCIe.
- **[código] Não lido nem usado:** HCCPARAMS2 (capacidades como CFC), IMOD (moderação de interrupter), IMAN.IE (as interrupções do
  xHC **não são ligadas**: o áudio é servido por *polling* do event ring), `HCSPARAMS2` além do log do IST.
- **[documento] IST:** `docs/AUDIO.md` §6.1 registra "o IST do xHCI é 1 microquadro" (lido do log). Esse valor é só informado; o driver
  não calcula nada a partir dele.

## 3. Configuração dos endpoints de áudio (`setup_audio`, xhci.rs:1548)

Pré-condições: alta velocidade (`SPEED_HIGH`, senão recusa), interrupter 1 existente (`max_intrs > 1`), nenhum outro fluxo ativo.

| Item | Valor no código | Linha |
|---|---|---|
| Taxa | `GET_RANGE`, `SET_CUR` de `CS_SAM_FREQ` e conferência por `GET_CUR`; padrão 48 kHz, 96/192 kHz por pedido (`WANT_RATE`) | 1567–1627 |
| Endpoints | 3: OUT de dados (`EP_ISOCH_OUT`=1), IN de feedback (`EP_ISOCH_IN`=5), IN de captura (`EP_ISOCH_IN`=5), num único *Configure Endpoint* | 1639–1660 |
| Interval (EP ctx dw0) | `min(bInterval−1, 15)`: dados bInterval 1 → 0 (125 µs); feedback bInterval 4 → 3 (1 ms) | 1638, 1651 |
| EP type / MaxPacketSize (dw1) | `tipo<<3 \| mps<<16`; `CErr=0`; `MaxBurst=0`, `Mult=0` | 1652 |
| TR Dequeue (dw2/3) | base do anel `\| DCS=1` | 1653–1654 |
| Average TRB Length / Max ESIT Payload (dw4) | **ambos = mps** (o declarado: 400 B saída, 600 B captura na Quantum), não o tamanho médio real (24–25 quadros × canais × 4 B) | 1655 |
| Anéis | OUT 512 TRBs, feedback 128, captura 256 (`AUDIO_OUT_RING`, `AUDIO_FB_RING`, `AUDIO_CAP_RING`); `Ring::new` põe TRB *Link* com TC no último | 275–284, 323 |
| Event ring próprio | interrupter 1, 1024 TRBs; `ERSTSZ`, `ERDP`, por último `ERSTBA` | 1672–1682 |
| Ordem do setup | Configure Endpoint → `SET_INTERFACE` (saída) → `SET_INTERFACE` (captura) → alocar buffers/anéis de eventos | 1660–1666 |

**[código] Não usados em nenhum TRB isócrono:** `Frame ID`, `TBC`, `TLBPC`, `BEI`, `ISP` (o IN trata o pacote curto por `CC_SHORT_PACKET`).
**Todos** os TDs de áudio levam `SIA=1` (`TRB_SIA`, xhci.rs:32), um TRB por TD, sem encadeamento.

## 4. Submissão (como os TDs entram)

| Fluxo | Quem enfileira | Quando | Profundidade | IOC |
|---|---|---|---|---|
| Captura IN | `CapStream::queue` (xhci.rs:341) | `start()`: 240 TDs; depois **1 TD novo por evento IN** (`on_cap`, 744) com campainha a cada um | 240 TDs ≈ 30 ms | **todo pacote** (`CAP_IOC_EVERY=1`) |
| Feedback IN | `queue_fb` (487) | `start()`: 120 TDs; reposição de 8 TDs por evento de feedback | 128 TDs | a cada 8 (`FB_IOC_EVERY`) |
| Saída OUT | `queue_out` (497), chamado por `feed()` (541) | até `pushed − done = target`; **modo tardio**: `target = clamp(LATE_DEPTH_RT, lead+2, 32)` = **32 TDs de silêncio sempre à frente (4 ms)**; modo normal: 464 TDs (58 ms) | 32 (tardio) ou 464 | tardio: **todo pacote**; baixa latência: 1 a cada 2; normal: 1 a cada 32 |

- `Ring::push` (174): escreve `param`, `status`, `dmb oshst`, e por último `control` com o bit de ciclo: o TD só vira válido para o xHC nesse último store.
- `ring_doorbell` (127): `dsb sy` e um `write32` no registrador de campainha (MMIO atravessando o PCIe; *posted*).
- **Tamanho do pacote de saída:** `queue_out` acumula o feedback do aparelho (16.16 amostras/mf) e emite `n = acc>>16` quadros (5–7 a 48 kHz, 11–13 a 96, 23–25 a 192).
  Os quadros vêm de `pcm_take` (fila PCM), exceto no modo tardio, em que o pacote nasce **de silêncio** e o áudio é escrito por cima depois.
- **Canais:** a saída replica L/R nos 4 canais (`c & 1`); a captura entrega à fila só os canais 0/1 (`on_cap`, 735–739), embora o IN traga 6.
  Isso não afeta o tempo (o pacote tem o mesmo tamanho), só o custo de CPU.

## 5. Modo tardio: descritor antes, dados depois (já implementado)

- **Descritor com antecedência:** 32 TDs de silêncio já visíveis ao xHC (ciclo válido) à frente do último concluído.
- **Dados tarde:** `fill_late` (592) escreve o áudio **por cima** dos pacotes ainda não concluídos, a partir de `safe = done + lead_max`
  (`lead_max = guarda/125 µs`, **guarda 0 = o 1º pacote ainda não concluído**, que o xHC pode já estar lendo; `set_latency`, usb_audio.rs:806).
- **Lógica pura testada no PC:** `LateCursor::fill` (usb_audio.rs:378), `audiotest/tests/late.rs`.
- **Contadores de atraso:** `jumps` (áudio chegou depois da guarda), `late_done` (áudio chegou para um pacote já concluído; P4).
- **Nenhum handshake de posse por buffer:** o TD já está com o ciclo válido; **não existe** "buffer pronto". A segurança é só temporal
  (a distância entre a escrita e o instante em que o xHC lê os dados). Ver `USB_TIMING_MODEL.md` §5.3.

## 6. Eventos de conclusão (`on_event`, xhci.rs:654)

- `audio_thread` (`usb.rs:202`): quando há fluxo e baixa latência, a thread é **fixada no core 3 (`kpin_audio`)**, `tick_off()` (sem
  IRQ de timer), laço ocupado `audio_service()` → `service()`: `ev.pop()` (event ring 1) → `on_event` → `ERDP` com `EHB` →
  `feed()` → `soak.tick()`. Sem sono; `spin_loop()` quando não há evento.
- **OUT:** o `param` do evento aponta o TRB; `done = max(done, last − back + 1)`, ou seja, conta pacotes concluídos pela **posição do
  ponteiro do evento**, não por contagem de eventos (IOC a cada pacote no tardio, então `done` anda 1 por evento).
- **IN:** `on_cap` (709) calcula `got = mps − resíduo`, atualiza histogramas, lê as palavras do buffer (NC), empurra L/R ao anel
  de captura (`cap_push`, `Release`), **re-enfileira o TD e toca a campainha**.
- **Feedback:** aceita só ±12 % do nominal; atualiza `fb` (usado pelo próximo `queue_out`).
- Códigos tratados: sucesso (1) e pacote curto (13) como normais; os demais contam `ERRORS`; 14 (ring underrun) conta `UNDERRUN`;
  15 (ring overrun) e 23 (missed service) entram em `pk_in`/`pk_out` (`usb_audio.rs:1129/1149`).

## 7. DMA, coerência e ordenação

- **[código]** Anéis, buffers de áudio (OUT/IN/feedback), DCBAA, contextos e event rings estão todos no **pool de 2 MiB mapeado NC**
  (`dma.rs`, `main.rs:91`). A CPU escreve direto na RAM; o xHC lê/escreve a mesma RAM. **Não há manutenção de cache** em nenhum ponto.
- **Ordenação:** TRB com `dmb oshst` antes do `control`; campainha com `dsb sy`; escrita dos dados do `fill_late` com `write_volatile`
  sem barreira depois (o armazenamento NC sai do *write buffer* em tempo curto, **não medido**).
- Leitura de evento: `read_volatile` do TRB e teste do bit de ciclo (sem barreira de leitura explícita; o mapeamento NC dispensa cache,
  a ordem entre leituras do mesmo dispositivo é dada pelo `volatile`/acessos NC; ponto a revisar pelo Core, sem indício de defeito).
- **Caminho das escritas do xHC:** xHC (RP1) → PCIe → BCM2712 → RAM; a CPU lê da RAM. A latência dessa escrita até ficar visível à CPU
  **não é medida separadamente** (aparece embutida em T1).

## 8. Caminho usuário ↔ kernel (rig)

1. `audio_thread` (core 3) trata o evento IN e escreve `CAP_RING` (`cap_push`).
2. `rig` (processo de usuário, núcleos 0–2) chama `audio_read` (syscall 43): `cap_read` copia do anel; **aloca um `Vec` por chamada** (`syscall.rs:290`) e devolve `n` quadros. O rig faz *polling* (laço sem dormir).
3. A cadeia roda (vazia nos testes de transporte). **S1:** só blocos completos de N quadros (N = quadros por mf); **S2:** processa o que chegou (1 pacote por vez).
4. `audio_write` (syscall 26): `pcm_write` na fila PCM (`SpinLock`, que desliga IRQ no núcleo e **não tem fila**).
5. `audio_thread` (`fill_late`) tira da fila PCM (`pcm_take`, mesma trava) e escreve no TRB de saída.

## 9. Esperas no caminho: obrigatória, consequência da implementação ou desconhecida

| # | Espera | Valor medido ou estimado | Classe | Observação |
|---|---|---|---|---|
| E1 | o IN só existe depois de transmitido no barramento (duração da transação + microquadro) | ≤ 1 mf | **obrigatória** (física) | a amostra mais velha do pacote espera até 125 µs pela amostragem do pacote (≈ 6 quadros a 48 kHz) |
| E2 | xHC → RAM → evento visível à CPU | não separada; dentro de T1 | **desconhecida** | candidata a medida via MFINDEX em laço (R1) |
| E3 | polling do event ring na `audio_thread` | < 1 volta de laço (sub-µs a poucos µs) | consequência da implementação | laço ocupado já é o mínimo prático |
| E4 | `on_cap` completo (cópia, histogramas, `queue`, campainha) antes de o app ver os quadros | ~2,4 µs entre T1 e T10 (relativo), inclui trabalho que **não** precisa ficar antes da entrega | consequência (reordenável) | `cap_push` por quadro com `Release`; ver Backlog R6 |
| E5 | app lê a captura (`audio_read`, syscall + `Vec`) | [T2−T1] ≈ −1 µs (p50; limite da resolução) | consequência | polling; o app já espera ocupado |
| E6 | S1: bloco só fecha com o pacote IN seguinte | **125 µs** em 113/113 passos (p50) | consequência da escolha S1; **eliminada no S2** (0 µs em 114/114) | `DSP_BLOCO_VARIAVEL.md`, `ORCAMENTO_TEMPORAL_DSP.md` |
| E7 | cadeia (vazia nos testes) | 0 µs na cadeia vazia | — | é o objeto do DSP |
| E8 | `audio_write` + `pcm_write` + `fill_late` até o quadro estar no TRB | [T8−T7e] **4 µs** (p50) | consequência | duas travas SpinLock e uma syscall |
| E9 | do FILL (T8) até o evento de conclusão do OUT (T10) | **123 µs** (S2, p50; 1 mf em 99,9 % dos blocos) | **obrigatória por hipótese** (o xHC transmite o pacote no mf seguinte) | núcleo do estudo: quanto é físico e quanto é agendamento |
| E10 | o xHC só lê os dados do OUT no seu instante de busca | desconhecido (distância mínima segura entre escrita e busca) | **desconhecida** | "último instante seguro" |
| E11 | transmissão OUT → recepção pela interface → DAC | parte do ~1,0 ms ± 0,3 ms de hardware (estimativa, não medido) | **hardware** | `AUDIO.md` §5 |
| E12 | patamares do round trip em degraus de 125 µs entre aberturas | 375–500 µs de espalhamento entre aberturas (P3) | **desconhecida** (origem) | ver `USB_MICROFRAME_ARCHITECTURE.md` §6 |

## 10. Estratégias S1 e S2 e guarda temporal (como o código as define)

- **S1** = bloco fixo de N quadros (N = 1 mf; 6/12/24). **S2** = bloco variável: o rig processa os quadros que chegaram, sem esperar completar N
  (`rig.rs:1153`). O S2 acaba com a espera E6 e **não muda o transporte**.
- **Guarda** (usb_audio.rs, `set_latency`): quantos pacotes à frente do último concluído o áudio pode entrar no modo tardio; resolução de 125 µs (`lead_us/125`).
  A guarda 0 é o piso do mecanismo. "Sem concessão para caber em 125 µs" (plano atual): nada de aumentar a guarda ou bufferizar para esconder problema.

## 11. Instrumentação existente (já no código)

| Instrumento | O que dá | Resolução |
|---|---|---|
| `traco` T1/T2/T8/T10 + T3–T7 do rig | instantes de `cntpct` e MFINDEX por bloco (casados por índice de quadro) | ~1 µs nos instantes; fase de T1/T8/T10 com ±1 µs pela regressão cntpct×MFINDEX |
| `START_INFO` / `DIAG` | MFINDEX das campainhas e dos 1ºs eventos, ocupação das filas, feedback inicial, estado dos endpoints no contexto de saída | por abertura |
| `pk_in/pk_out` | IN ok/erro/missed/overrun e microquadros esperados (MFINDEX com volta de 14 bits) | por pacote |
| `late_ev`/`jlog` | pulos do cursor tardio com MFINDEX, guarda, quadros esperando | por evento (24 primeiros) |
| soak alinhado | escrita do clique logo depois da mudança do MFINDEX | ~1 µs (a leitura do MFINDEX é um acesso MMIO por PCIe) |

**Lacunas (sem código novo não se mede):** fase **absoluta** do evento dentro do microquadro (a regressão só dá fase relativa);
microquadro de transmissão por quadro; ponto de busca dos dados pelo xHC; HCCPARAMS2/IST bruto.
