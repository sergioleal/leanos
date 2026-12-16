# WFE efetivo e arquitetura mínima de sincronização — análise e plano (ANTES de implementar)

Escopo: **só leitura de código e de assembly + dados já colhidos (#0299, #0300)**. Nada foi implementado, montado ou gravado; o plano abaixo espera a aprovação do usuário.
Convenção: **F** = fato (lido no código/assembly ou medido); **I** = inferência (decorre de fatos, não medida); **H** = hipótese (com o teste que decide). Nada é “confirmado”.
Baseline preservado (#0300): Quantum ES 2, 48 kHz, bloco 6, guarda 0, G1, sem G2, `ctrl=off`, `instr=0`, cadeia vazia, mesma posição USB e loopback; RTL direto H0 1 710 µs / HW0 1 699,5 µs (diferença −10,5 µs, IC95% [−53; +63,5]); despertar médio 505 / 808 ns; nível 125 / 124 µs; integridade 20/20 e 20/20. Nenhuma salvaguarda é reintroduzida.
Complementa `docs/INVESTIGACAO_WFE_CODIGO.md` e `docs/RELATORIO_0300_WFE.md` (este doc os unifica na parte de ação).

## 1. Código e assembly do laço de espera atual (entregável 1)

Binário analisado: `target/aarch64-unknown-none-softfloat/release/leanos` (build do kernel desta branch, `esp_espera` @`0xa0ce8`; desmontado com `llvm-objdump`). Fonte: `src/drivers/usb_audio.rs:1722-1766`.

**F — o que roda entre dois `wfe` (HW0)**, na ordem do assembly (`a0de4`–`a0e9c`):

| # | Instrução(ões) | Quem é | Produz evento? |
|---|---|---|---|
| 1 | `ldar w4,[CAP_WR]` | carga-acquire de CAP_WR (modo 1) | não |
| 2 | `ldr w6,[CAP_RD]` ; `cmp` ; `b.ne` | confere o contador (fonte de verdade) | não |
| 3 | `isb` ; `mrs x4, CNTPCT_EL0` ; `sub` ; `cmp` ; `b.hi` | verificação do prazo de 50 µs | não |
| 4 | **`wfe`** (`a0e18`) | espera | — |
| 5 | `isb` ; `mrs CNTPCT_EL0` ; `sub` ; `mul` ; `udiv` | cálculo do intervalo (ESP_W) | não |
| 6 | escada de `cmp/csel` | escolhe a faixa (8 faixas) | não |
| 7 | **`ldxr w6,[bin]` ; `add` ; `stxr w7,w6,[bin]` ; `cbnz`** (`a0e88`–`a0e94`) | **`ESP_W[faixa].fetch_add(1)`** | **hipótese H-WFE-07** |
| 8 | `add x10,x10,#1` (contador `wfes` em registrador) | local | não |

**F** — `grep` no binário: **0 instruções LSE** (`cas*`, `ldadd`, `swp`, `ldset`, `stadd`) ⇒ toda atômica do kernel é `ldxr/stxr` (LL/SC); `.cargo/config.toml` não liga `+lse`.
**F** — fora do laço: `ldxr/stxr` ao entrar (`ESP_N[0]`, `a0d90`), ao sair (`ESP_N[3] += wfes`, `a0eb8`; `ESP_N[1|2] += 1`, `a0ec8`) e uma vez por núcleo (`ESP_EVT`, `a0d58`). Mais `msr CNTKCTL_EL1`+`isb` só na 1ª chamada por núcleo e só se `ESP_SEM_EVT=0` (no HW0 ele é 1: `a0d14 cbnz` pula).
**F** — o modo 2 (HL) troca o passo 1 por `ldaxr w4,[CAP_WR]` (arma o monitor); HW (modo 1) não usa `ldaxr`.
**F** — nenhum `sevl`, nenhum `dmb/dsb` dentro do laço; `dsb ish` só no produtor.

### Todos os produtores de evento (para o registrador de evento do núcleo 2) — F do código, I do efeito

| Produtor | Onde | Taxa esperada | Veredito |
|---|---|---|---|
| `sev` do produtor | `xhci.rs:795-797` → `esp_pub_fim` (`AudioStream::service`, `usb_audio.rs:1710`); único `sev` do caminho | 1 por pacote com dado ≈ 8 000/s | F: único SEV no caminho; I: no máximo 8 000 retornos/s |
| outros `sev` | `board.rs:148` (boot), `smp.rs start_secondaries` (boot), `ping_roda` (só `rig ping`, fora do plano) | 0 durante a rodada | F |
| `wfe` de outros lugares | `_start`/`arch::idle` (núcleo parado), `rust_begin_unwind`, `fatal`, `reboot`, `audio_thread` (só `ping`) | 0 na rodada | F |
| event stream do timer | `evento_timer(true)` | **desligado no HW0** (`ESP_SEM_EVT=1`; `cntkctl_el1=0x3` EVNTEN=0 no `vivo_espera`) | F |
| limpeza do monitor exclusivo global | (a) o próprio `stxr` do laço (passo 7); (b) escrita de **outro** núcleo no **mesmo granule de reserva** de um endereço que o núcleo 2 acabou de marcar com `ldxr` | (a) 1 por volta ≈ 12 M/s; (b) depende do tamanho do granule (ERG) | **H-WFE-07 / H-WFE-08** |
| interrupções | tick de 10 ms no núcleo 2 (o 3 tem o tick desligado: G1) | ~100/s | F/I: 5 ordens abaixo da taxa observada |
| exceções/`eret` | cada chamada do rig é uma syscall (SVC → `eret`) | 3 por pacote (~24 k/s) | I: sem relação conhecida com o registrador de evento (**a verificar no ARM ARM do A76**) |
| outros núcleos 0/1 | GIC/tarefas fora do rig | desconhecido | H: contar IRQs/retornos por núcleo (§9) |

**I — por que SEV não explica os 598 WFE/chamada:** o registrador de evento é **binário** (não acumula). N SEVs deixam no máximo 1 retorno imediato. Para ~600 retornos em 50 µs (um a cada ~84 ns) é preciso uma **fonte própria do laço** (ou uma interrupção/evento contínuo).

**H-WFE-08 (nova):** os dados que o núcleo 3 escreve (CAP_WR, `ESP_T_PUSH`, contadores do xHCI) e `ESP_W/ESP_N` estão em `.bss` próximos (`ESP_N` @0x…440, `ESP_W` @0x…470, CAP_RD/CAP_WR @0x…4d8/4dc). Se o ERG do A76 for maior que 64 B, escritas do núcleo 3 nesses endereços limpam o monitor do núcleo 2 e geram eventos. **Sustenta**: ERG lido de `CTR_EL0[23:20]` > 64 B. **Refuta**: ERG ≤ 64 B e os endereços em linhas distintas. **Teste**: ler `CTR_EL0` (grátis) e alinhar/afastar `ESP_*` em 128/2048 B (braço isolado).

## 2. Explicação dos ~598 WFE por chamada (entregável 2)

**F (#0300, soma de 20 rodadas HW0):** 9 599 502 chamadas, 3 199 850 com dado, 6 399 652 por prazo, 5,743 × 10⁹ WFE ⇒ **598,3 WFE por chamada** (dp 0,3), 100,000 % dos intervalos entre acordadas < 1 µs.
**F:** `prazo = f/20 000 = 50 µs` (`usb_audio.rs:1735`); 6,4 M chamadas × 50 µs ≈ 320 s de 400 s de rodada ⇒ o laço gira ~80 % do tempo.
**I (conta):** 598,3 WFE ÷ 50 µs = **83,6 ns por volta** ≈ o custo do corpo do laço (duas leituras do contador + `mul/udiv` + LL/SC): cada `wfe` **retorna sem esperar**. Se dormisse, as acordadas seriam ≤ 8 000/s (SEV) e as chamadas por prazo teriam ~1–2 WFE (o relógio de 4,7 µs só existe com o stream ligado).
**I:** logo o regime medido é “polling com um `wfe` que retorna na hora e um atômico a cada volta”, e o despertar pior (808 × 505 ns) é compatível com o custo extra por chamada (syscall, laço instrumentado).
**H:** causa de cada retorno imediato = H-WFE-07 (evento do próprio LL/SC) **ou** H-WFE-08 (evento do granule) **ou** outra fonte ainda não vista. O A/B da §4 decide entre elas.

## 3. Por que ~2/3 das chamadas terminam por prazo sem dado (entregável 4)

**F — quem define o prazo:** o **prazo de 50 µs é uma salvaguarda que EU (esta sessão) acrescentei** em `esp_espera` no bloqueio12 (“nunca dorme indefinidamente”); o comentário está em `usb_audio.rs:1643-1646`. Não vem de requisito do transporte USB. O evento do timer (4,7 µs) é uma segunda rede de segurança, **desligada no HW0** (bit 7 do `sync=`).
**F — quem chama e por quê há retorno periódico:** `Rig::on_tick` (`rig.rs:1612-1631`) roda um laço de ~0,5 ms (`spin = f/2000`): `pump()`; se não há dado, chama a espera; ao fim dos 0,5 ms **volta ao framework** (D6, teclado, tela, fim de `secs`, vigia). A espera só é “por prazo” porque a rodada de espera tem de terminar para o laço reavaliar `ticks()-t0 > spin`.
**I (geometria):** pacote a cada 125 µs; prazo 50 µs ⇒ por pacote: 1 chamada que acorda com dado + 2 chamadas que expiram sem dado (50+50 µs) ⇒ **1 de 3 com dado, 2 de 3 por prazo** (medido: 3 199 850 / 9 599 502 = 33,3 %; 6 399 652 = 66,7 %). Ou seja, os 2/3 são **consequência do prazo escolhido**, não de comportamento do USB.
**F — que núcleo precisa:** só o 2 (o rig); o 3 não usa essa espera.
**I — o núcleo 2 precisa despertar periodicamente?** Não para o áudio: o dado chega por `CAP_WR`/SEV. Precisa, no máximo, **a cada ~0,5 ms ou menos** para o framework (encerramento por `secs`, vigia) e para eventos de controle. Com `ctrl=off`/`instr=0` o único consumidor dessa periodicidade no plano é o fim da rodada e o vigia.
**I — dá para eliminar o prazo sem perder integridade?** Em princípio sim se existir **outra fonte de despertar** para controle/encerramento (hipótese de projeto, §6): (i) o tick de 10 ms do núcleo 2 (IRQ **acorda** o WFE mesmo mascarada, mas se a IRQ ficar **pendente com I mascarada dentro da SVC**, `wfe` retorna imediatamente em laço até a SVC terminar — **a verificar** se a SVC desmascara IRQ); (ii) um evento de controle por SEV (quem encerra a rodada envia SEV). **Não remover** nada que o USB exija; os prazos USB estão no núcleo 3 (fora desta espera).
**F — dependência do escalonador/ctrl:** a espera roda dentro da SVC do rig (thread `rt` fixada no núcleo 2); sem `ctrl` e sem troca de contexto neste plano.

## 5. Inventário das salvaguardas ainda existentes (entregável 5)

| Salvaguarda | Onde | Necessária ao USB/áudio? | Estado no plano | Ação proposta |
|---|---|---|---|---|
| prazo de 50 µs da espera | `esp_espera` (`usb_audio.rs:1735`) | **não** (mina própria) | ligado (HW) | **questionar**; candidato a retirada no braço dedicado (§6) |
| evento do timer 4,7 µs | `evento_timer` | não | **desligado** no HW0 (`sync` bit 7) | manter desligado |
| recheck de `CAP_WR != CAP_RD` após cada WFE | `usb_audio.rs:1744-1746` | **sim** (correção: contador é a fonte de verdade) | ligado | manter |
| `dsb ish` antes do `sev` | `esp_pub_fim` | sim (publicar antes de sinalizar) | ligado | manter |
| `CAP_WR.store(Release)` / `ldar` | `cap_push`/`esp_espera` | sim | ligado | manter |
| guarda de saída (lead) | `LEAD_PACKETS`, `lead_max` | exigência de entrega no xHC | **0** no #0299/#0300 | manter 0, sem aumentar |
| `sync` de partida 3→2→3 (PRONTO_OUT/IN/PRIME) | `usb_audio.rs`, `rig.rs` | partida determinística | ligado | manter (A/B com/sem ainda não existe) |
| guarda-corpo de 500 ms só detecta falha da sincronia | `vivo_sincronia` | falha de partida | ligado | manter |
| vigia do laço do rig (`vigia_laco`) | `rig.rs` | segurança do teste | ligado | manter (fora da espera) |
| parada fail-fast por config/integridade | `rd.sh` | validade do teste | ligado | manter |
| G2 (recuperação), ctrl, instr, tick no 3 | — | — | G2/ctrl/instr **desligados**; tick do 3 desligado pelo G1 | manter |
| carimbo/histograma de despertar (`esp_leitura`) | AUDIO_READ | só medida | ligado (custo 1 store + 1 leitura do contador por lote; LL/SC **fora** do laço de espera) | medir seu custo à parte (§4) |
| histograma `ESP_W` dentro do laço de espera | `usb_audio.rs:1759` | só medida | ligado | **suspeito de H-WFE-07** |

## 4. H-WFE-07: demonstrar ou refutar (entregável 3) — 4 braços isolados

**F:** o assembly do braço atual tem LL/SC entre os `wfe` (§1, passo 7). **I:** isso é *necessário mas não suficiente* para a hipótese. Um único fator por braço; mesmo kernel, mesmo clique, mesma posição USB; `sync` e guarda iguais ao #0300.

| Braço | Espera | O que fica entre dois WFE (alvo do assembly) | Contagem de WFE |
|---|---|---|---|
| **A** (atual) | WFE+SEV | `ldar`, `ldr`, `isb/mrs/sub/cmp`, `wfe`, `isb/mrs/sub/mul/udiv`, **`ldxr/stxr`** | atômica por volta |
| **B** | WFE+SEV | só `ldar`, `ldr`, `isb/mrs/sub/cmp`, `wfe` (**sem** histograma, **sem** `mul/udiv`, **sem** LL/SC); duração total medida por fora (entrada/saída da chamada) | nenhuma no laço; WFEs inferidos de tempo/volta ou PMU |
| **C** | WFE+SEV | idem B + `add x,x,#1` em **registrador** (contador local, sem memória), publicado por `str` simples **após** a espera | local, não atômico, 1 `str` ao sair |
| **D** | polling (controle, `sync=67`) | — | — |

**Critério de assembly (por braço, verificar com `llvm-objdump` antes de rodar):** entre dois `wfe` **nenhum** `ldxr/stxr/ldaxr/stlxr/cas*`; o contador do C é `add` em registrador (o compilador não pode eliminá-lo nem transformá-lo em atômico: a escrita final é `store` volátil do valor local); nenhuma operação nova (`dmb`, `sevl`).
**Resultados e leitura:**
- **A → B/C: `wfes/chamada` cai de ~598 para ~1–3** e o intervalo entre acordadas passa a ~125 µs (ou ao prazo) ⇒ H-WFE-07 **sustentada** (o próprio LL/SC gera o evento).
- **A, B, C continuam em centenas de WFE por chamada** ⇒ H-WFE-07 **refutada**; passar a H-WFE-08 (granule) e à PMU.
- **Efeito do alinhamento/afastamento** de `ESP_*` (128/2048 B) isola H-WFE-08 sem tocar no laço.
**Custo da instrumentação, à parte:** diferença A−C (e de C−B) nas métricas de despertar e do tempo por volta, com N=20; não atribuir ao WFE.

## 6. Arquitetura assimétrica proposta (entregável 7)

**F (estado atual):** núcleo 3 = thread de áudio fixada (USB IN `on_cap` → CAP_RING, USB OUT `fill_late`), sem tick, espera **ativa** sobre o anel de eventos do xHCI. Núcleo 2 = rig (DSP), poll por syscall.

| Núcleo | Papel | Espera | Notificações |
|---|---|---|---|
| **2 (Process)** | verifica a fila de entrada; **sem áudio** espera evento legítimo; **com áudio** processa na hora, publica na saída (fila PCM), sinaliza o 3, volta a verificar | WFE **sem prazo periódico** se H-WFE-07/08 forem resolvidas e houver outra fonte de despertar para controle/encerramento (SEV de quem encerra; IRQ do tick) | recebe SEV do 3 por lote de captura |
| **3 (Receive/Deliver)** | recebe lotes e publica na entrada, sinaliza o 2; entrega a saída processada **na hora** quando o USB permite; cumpre prazos USB independente do áudio processado | **espera ativa** enquanto houver obrigação temporal USB (tarefas do xHCI a cada 125 µs); só poderia esperar sem trabalho executável **e** sem obrigação temporal | recebe SEV do 2 quando há PCM novo (opcional) |

**I — viabilidade do WFE no núcleo 3:** o núcleo 3 precisa **observar o anel de eventos do xHCI** e **depositar o próximo pacote** dentro da janela de 125 µs; o xHCI aqui é *polling* (sem IRQ roteada ao 3, **a confirmar no código do GIC**). Dormir com WFE exige uma fonte de despertar com prazo USB: ou IRQ do xHCI no núcleo 3 (não lida/provada) ou o event stream do timer (4,7 µs, que na prática vira um polling com relógio parado entre acordadas). Logo H-PW/H-WW só são viáveis **condicionalmente** (§7).

## 7. Combinações (entregável 7/8 do pedido) e justificativa das exclusões

| Combinação | Núcleo 2 | Núcleo 3 | Viável? | Por quê |
|---|---|---|---|---|
| **H-PP** (referência) | polling | polling | **sim** | #0300 braço H0 |
| **H-WP** | WFE | polling | **sim** | muda só a espera do 2; o 3 mantém os prazos USB; o #0300 HW0 é uma versão degradada |
| **H-PW** | polling | WFE | **condicional** | exige fonte de despertar com prazo USB no 3 (IRQ do xHCI ou event stream); **sem** isso compromete entrada/saída/deadlines; fora do plano inicial |
| **H-WW** | WFE | WFE | **condicional** | idem H-PW, e o 3 passaria a depender do 2 para progredir se mal projetado (serializaria o fluxo) |

Excluídas por ora: H-PW e H-WW até haver IRQ/GIC lido (**H**: viabilidade depende do roteamento) — não por serem inúteis, mas por não terem hoje uma fonte de despertar com garantia de prazo USB.

## 8. Correção do protocolo (formal e experimental) (entregável do item 8)

**Formal (I, do código):**
1. *Publicar antes de sinalizar:* `CAP_RING` ← dados; `CAP_WR.store(Release)`; `dsb ish`; `sev` (`xhci.rs:790-797`, `usb_audio.rs:1634,1712`).
2. *Sem notificação perdida:* o consumidor faz `ldar CAP_WR` → compara com `CAP_RD` → `wfe`. Um `sev` que ocorra entre a comparação e o `wfe` deixa o **registrador de evento** setado ⇒ o `wfe` retorna na hora (a espera não dorme com dado pendente). SEV antes da comparação é coberto pela comparação.
3. *Eventos espúrios:* sempre reconferidos pelo contador (CAP_WR/CAP_RD são a única fonte de verdade; SEV/WFE só notificam).
4. *Sem deadlock:* hoje garantido pelo prazo de 50 µs. **Sem prazo**, a garantia passa a depender de existir outro produtor de evento (SEV de controle, IRQ do tick). Esse é o ponto que **deve ser demonstrado** antes de remover o prazo.
5. *Sem corrida/contenção:* fila SPSC (um produtor, um consumidor); contadores monotônicos; nenhum lock no caminho.
6. *Sem subsistema genérico de semáforos:* as estruturas existentes (CAP_WR/CAP_RD, fila PCM) bastam; o sinal é só `sev`/`wfe`.
**Experimental:** (a) injetar atrasos de 0–50 µs entre publicação e SEV em QEMU (só encanamento); (b) no Pi: 0 perdas/underruns/gaps em N=20 × 20 s por braço, mais rodada longa; (c) *teste de notificação perdida*: desligar o prazo **só** num braço de bancada com um SEV de controle a cada 1 ms para encerrar, e verificar que nenhuma chamada excede 1 ms.

## 9. Medições por núcleo (item 9) — proposta (a implementar só depois da aprovação)

| Medida | Núcleo | Como (sem log síncrono/alloc/LL-SC no caminho) | Observação |
|---|---|---|---|
| lotes publicados / consumidos | 3 / 2 | `u64` por núcleo em linha própria (alinhada a 64 B), `load+store` simples | derivado: conferir |
| sinalizações (SEV) emitidas | 3 (e 2 se houver 2→3) | idem | esperado ≈ 160 000/rodada |
| WFEs | 2 | registrador local, 1 `str` ao sair | |
| retornos do WFE: com trabalho / sem trabalho / por prazo | 2 | 3 contadores locais | separa espúrio de legítimo |
| tempo efetivo dentro do WFE | 2 | `cntpct` imediatamente antes/depois de cada WFE (2 leituras) | só no braço de medida; custo estimado ≈ 20–50 ns/volta |
| tempo de espera ativa / processamento / ocioso | 2 e 3 | `cntpct` nas entradas/saídas dos blocos; soma local | |
| latência publicação→consumo | 3→2 | já existe (despertar); P50/P99/P99,9/max por rodada | |
| utilização por núcleo | 2 e 3 | (tempo − ocioso)/tempo | |
| **PMU** (distinguir espera efetiva de execução ativa) | 2 | `PMCCNTR_EL0` (ciclos) e `INST_RETIRED` antes/depois de uma janela de WFE: **se ciclos ≪ tempo × frequência e instruções ≈ 0, o núcleo parou; se ciclos ≈ tempo × f e instruções ~ volta × N, executou** | exige habilitar `PMCR_EL0/PMCNTENSET` no kernel (**hoje não usado**, `grep` vazio); a validade de PMCCNTR durante WFE com clock gating é **dependente da implementação (a verificar)** |
| IRQs por núcleo | 2 | contador na entrada de exceção | decide H-WFE-04 |
| **economia de energia** | — | **não inferir** só pela existência de WFE; só medir com PMU/telemetria de consumo, se houver | |

## 10. Deriva do despertar do H0 (Spearman 0,74) (item 10)

**F:** despertar médio por rodada: 504, 487, 503, 482, 482, 492, 493 | 505, 506, 502, 499, 507, 510, 508, 507, 505, 505, 506, 508, 508 (ns): um **degrau de ~+15 ns (3 %)** após a 7ª rodada, depois patamar; o HW0 intercalado não mostra o degrau (rho 0,09). Passo do contador = 18,5 ns.
**H1** temperatura/frequência (sustenta: degrau também no HW0 e correlação com uma leitura de temperatura/frequência; refuta: HW0 plano — **dado atual refuta como causa comum**). **H2** estado de cache/predição/layout após aquecimento (sustenta: degrau no mesmo ponto em outros boots; refuta: ponto diferente por boot). **H3** fase relativa entre o laço de polling e a publicação (sustenta: degrau muda de lugar com a fase). **H4** efeito da instrumentação (histograma acumulando, tamanho dos contadores). **H5** ordem/tempo acumulado.
**Teste:** nos próximos experimentos, **balancear a ordem entre braços (ABBA e blocos aleatorizados com semente registrada)**, registrar por rodada temperatura SoC e frequência dos núcleos (leitura do firmware antes/depois da rodada, **não** no laço), tempo desde o boot e índice da rodada; repetir em 3 boots. Não atribuir causa só pela correlação.

## 11. Cadeia completa: falha do 2º retorno com `saida_db=20` (item 11 / entregável 6)

**F (dados #0296/#0300):** primeiro retorno (direto) detectado em todas as rodadas; **2º retorno (pela cadeia) 0 de 96 por rodada**; `malha_cadeia/acrescimo/decomposicao: N/A (nenhum clique válido)`; `vivo_clip`: pico da cadeia 0,054 (−25,3 dBFS), 0 amostras saturadas; limiar do detector −42,9 dBFS (0,0072); a malha física perde ~23 dB (docs).
**I (conta):** 2º retorno ≈ 0,054 × 10^(−23/20) = 0,0038 = **−48,4 dBFS**, abaixo do limiar em 5,5 dB.
**Distinção pedida (cada causa com o dado que a sustenta/refuta):**

| Causa | Sustenta | Refuta | Teste |
|---|---|---|---|
| **amplitude** (nível abaixo do limiar) | conta acima (−48,4 < −42,9); 1º retorno detectado, então detector e percurso físico funcionam | 2º retorno visível no `varre_pico` com ganho maior | **X1**: `saida_db=38` (margem ≈ +13 dB) |
| **detector** (regra de 0,5 ms de silêncio / janela armada) | 2º retorno acima do limiar e ainda não detectado | detecção com ganho maior | com `saida_db=38`, ver `ret2_max_dbfs` e `ret2_cruza_us` (CSV do `varre_pico`) |
| **metodologia** (ganho de medida no ponto errado) | pico saturado ou acima do teto (−3,1 dBFS) | pico ≤ −3,1 dBFS | checar `vivo_clip` (0 saturadas) |
| **roteamento/percurso** (áudio da cadeia não chega à saída/entrada) | nenhum clique da cadeia na saída física | clique visível no loopback com ganho maior | com `saida_db=38`, `saida_pico_dbfs` e `ret2_*` |

**Validação física Receive→Process→Deliver e ausência de acúmulo deslocado para a entrada (proposta):** (a) **o round-trip direto sozinho não prova a arquitetura completa** (concordo): precisa do 2º retorno; (b) com X1, medir `T_cadeia − T_direto` por clique e decompor `[1a] espera do bloco + [1b] software do laço + [2] cadeia+ganhos + [3] escrita + [4] fila de saída+USB+hardware` (já existe em `malha_decomposicao`); (c) **acúmulo**: **F (dados do #0300)**: `acumulo_entrada` máximo 250 µs (2 blocos de 125 µs), `acumulo_degraus: nenhuma`, `fila_saida` anel média 168 µs (max 250), fila PCM média 0 (max 125) em 37 M amostras, `vivo_atraso_por_s` +0 µs no fim ⇒ **sem acúmulo progressivo medido**; **H**: acúmulo “deslocado” para a entrada seria visível como `acumulo_entrada` crescente e/ou `T_cap→T_rig` crescente entre H0 e HW0; comparar cada termo com IC e **não só a soma**.

## 12. Princípio de trabalho por problema (item 12)

Para cada problema: reproduzir → medir → compreender → corrigir a causa → salvaguarda só se indispensável → medir benefício e custo. **Não aumentar buffer/guarda/priming** para mascarar; nenhum descarte artificial.

## 13. Critérios de aprovação e interrupção (entregável 9; item 13)

| | Critério |
|---|---|
| **Aprovação do WFE** | 0 perdas/underruns/deadlines/gaps >5 ms em N=20 por braço **e** em 3 boots; 0 descartes artificiais; nível ≤ referência sem acúmulo progressivo; **espera efetiva demonstrada** (tempo dentro do WFE por chamada e PMU: ciclos ≪ tempo×f); **benefício mensurável**: latência (RTL), jitter (cauda) ou despertar melhor que o polling com IC95% que exclua 0, ou menor utilização do núcleo **medida**; complexidade ≤ a do polling + o custo justificado |
| **Se o WFE penalizar latência/jitter** | manter polling |
| **Se só ajudar o núcleo 2** | arquitetura híbrida H-WP (sem exigir simetria) |
| **Interrupção** | qualquer perda/underrun/gap >5 ms/deadline; piora de RTL > 1 microquadro (125 µs) com IC95% fora de 0; nível acima da referência; falha de configuração (fail-fast) |
| **Referência** | RTL direto #0300 (H0 1 710 µs; nível 125 µs); latência física ≤ referência; menor complexidade |
| **Validação definitiva** | 3 boots, depois carga DSP progressiva (cadeia mais pesada) |

## 8 (plano). Experimental incremental (entregável 8)

Sempre um fator por vez, N=20 por braço, ordem balanceada, mesma posição USB, 1 boot por experimento (3 boots só na validação). Duração estimada ≈ 30 s por rodada (medido).

| Passo | O quê | Mudança de código | Decide | Duração |
|---|---|---|---|---|
| P0 | Ler `CTR_EL0` (ERG) e IRQs/núcleo; checar GIC/IRQ do xHCI (leitura de código) | nenhuma (leitura) | H-WFE-08 parcial, viabilidade H-PW | 0 |
| P1 | **X1 cadeia**: `saida_db=38`, 1 rodada CHK por pacote | só parâmetro | causa da falha do 2º retorno (amplitude × detector × percurso) | ~1 min + inicialização |
| P2 | **H-WFE-07**: braços A, B, C, D (§4) com **verificação de assembly** | 2 variantes de `esp_espera` (só medida), compilação dedicada | H-WFE-07 | 4 braços × 20 × 30 s ≈ 40 min |
| P3 | Se P2 refuta H-WFE-07: **H-WFE-08** (alinhar/afastar `ESP_*`) | layout `.bss` | H-WFE-08 | 20 min |
| P4 | Instrumentação mínima por núcleo + PMU (§9) | contadores locais por núcleo | espera efetiva × execução ativa | 1 pacote ≈ 25 min |
| P5 | Se o WFE dormir: **sem prazo periódico** com SEV de controle (§6/§8) | remoção do prazo de 50 µs só no braço | integridade/encerramento | 2 braços × 20 × 30 s ≈ 21 min |
| P6 | **A/B de folga** 125 µs × 0 (polling) | só parâmetro | causalidade da guarda (H-GUARDA0, H-9) | 21 min |
| P7 | Combinações viáveis (H-PP, H-WP) em 3 boots | nenhuma nova | decisão H-PP × H-WP | 3 × 21 min |
| P8 | Carga DSP progressiva | cadeia | robustez | a definir |

Ordem recomendada (H): P0 → P1 → P2 → (P3) → P4 → P5/P6 → P7 → P8.

## Limites do que foi feito
- Assembly lido do binário `release` da branch no dia 2026-12-16 (06:46); as mudanças de plano posteriores (`gen-bloqueio.py`, scripts) não alteram o kernel.
- **Não verificado**: roteamento de IRQ/GIC para o núcleo 2/3; tamanho do ERG do A76; comportamento do registrador de evento em `eret`/SVC; validade do PMCCNTR com clock gating durante WFE.
