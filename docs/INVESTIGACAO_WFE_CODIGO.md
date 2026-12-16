# Investigação do WFE por leitura de código (bloqueio14, #0299/#0300)

Escopo: **só leitura de código e dados já colhidos**; nenhum kernel/rig foi alterado, nada foi montado, nenhuma contramedida proposta para implementar agora.
Branch `claude/sincronia-3-2` @`647c2c0`. Dado = número medido (#0299, N=1 por braço, **não é comparação**); tudo mais é hipótese com o teste que decide.

Dados de partida (#0299, `out\testes\20261216-101141\bloq_gh11`, HW0-r1, 20 s): `chamadas_espera`=479 972, `com_dado`=159 993, `por_prazo`=319 979, `wfes`=287 783 876,
intervalos entre acordadas 287 783 876/287 783 876 < 1 µs, despertar médio 812 ns (H0-r1: 499 ns), `cntkctl_el1`=0x3 (EVNTEN=0 no núcleo 2).
Contas: 287 783 876 / 479 972 = **599,6 WFE por chamada**; 319 979 chamadas por prazo × 50 µs = 16,0 s dos 20 s; 600 WFE em 50 µs = **83 ns por volta** (≈ 12 M WFE/s;
14,39 M/s na média de 20 s); `com_dado` = 159 993 = 8 000/s × 20 s = **1 por pacote de 125 µs**; chamadas = 3 por pacote (1 com dado + 2 por prazo).

## B. Tabela hipótese × código

| Hipótese | O que o código mostra (arquivo:linha) | Veredito | Teste que decide |
|---|---|---|---|
| **H-WFE-01** SEV sem lote novo (muitos SEV por lote) | O `sev` está só em `esp_pub_fim` (`src/drivers/usb_audio.rs:1710-1714`), chamado em `xhci.rs:795-797` **uma vez por pacote de captura com `got > 0`**, depois do laço `cap_push` (`xhci.rs:790-794`) e do `CAP_WR.store(Release)` (`usb_audio.rs:1634`). Não está em laço rápido: 1 SEV por pacote = 8 000/s. No QEMU/tick de teste, `rigk.rs:386-390` idem (1 por tick). | **REFUTA** como causa dos 14 M WFE/s: 8 000 SEV/s no máximo geram 8 000 retornos imediatos/s (0,06 % de 12 M/s). | Contar SEV emitidos por rodada (contador por núcleo escrito só pelo núcleo 3): deve dar ≈160 000 em 20 s; se for muito maior, H-WFE-01 volta. |
| **H-WFE-02** registrador de evento já armado por outros eventos/núcleos (SEV é broadcast no inner-shareable) | O único `sev` do caminho é o acima. Os outros `sev` do kernel são do `rig ping` (`usb_audio.rs:1945`, só roda em `rig ping`, removido do #0299). A thread do núcleo 3 **não** usa WFE (`usb_audio.rs:1643-1644`, espera ativa no anel de eventos). Outros eventos que setam o registrador de evento: SEV de qualquer núcleo (nenhum outro emite), *limpeza do monitor exclusivo global*, e o *event stream* do timer (desligado no HW0: `ESP_SEM_EVT`=1, `cntkctl_el1`=0x3, EVNTEN=0, `usb_audio.rs:1663,1730`). | **INCONCLUSIVO** para “outros núcleos”, mas sem fonte no código além da H-WFE-07. | Contar retornos do WFE com `CAP_WR==CAP_RD` (retorno sem trabalho) por faixa de 1 µs vs. SEVs recebidos. |
| **H-WFE-03** protocolo de espera gera retornos desnecessários | Ordem em `esp_espera` (`usb_audio.rs:1722-1766`): lê `CAP_WR` (Acquire) → compara com `CAP_RD` → confere prazo (`counter`) → `wfe` → **`wfes += 1`, `counter`, `faixa_us` (divisão 64-bit), `ESP_W[..].fetch_add(1)`** → volta ao topo. A ordem verificar→WFE→reverificar é correta (um SEV entre a verificação e o WFE fica *sticky* e o WFE retorna na hora). A chamada vem por syscall `AUDIO_SOAK` op 33 (`syscall.rs:279`) a cada `on_tick` do rig (`rig.rs:1619`), 3 chamadas por pacote. O prazo de 50 µs é em ticks do contador (`prazo = f/20000`, `usb_audio.rs:1740`). O protocolo em si não força retorno; o que está **dentro do laço, entre dois WFE**, é a instrumentação (ver H-WFE-07). | **SUSTENTA parcialmente**: o protocolo é correto; o laço contém um `fetch_add` atômico a cada volta. | Variante só de medida: tirar `ESP_W` do laço (guardar `agora` numa variável local e fazer um único `fetch_add` ao sair) e comparar `wfes/chamada`. |
| **H-WFE-04** eventos externos (IRQ do tick de 10 ms do núcleo 2, outras IRQs, USB) | Retorno de WFE por IRQ é ~100/s (tick de 10 ms no núcleo 2; núcleo 3 sem tick pelo G1: `task/mod.rs:281-286`) ⇒ ≤ 0,001 % dos 12 M/s. A IRQ do xHCI está no polling da thread do núcleo 3 (`usb.rs:210`, “roda sem dormir num core reservado”); não se mostrou IRQ roteada ao núcleo 2 (**não li o roteamento do GIC**). | **REFUTA** em ordem de grandeza (taxa observada é 5 ordens acima). | Contar IRQs recebidas pelo núcleo 2 na rodada (contador por núcleo na entrada de exceção). |
| **H-WFE-05** o A76 realmente suspende ou retorna na hora (registrador de evento *sticky*) | O dado mostra retorno imediato: intervalos entre acordadas **todos < 1 µs** (287 783 876/287 783 876) e 83 ns por volta, que é o tempo do corpo do laço (leitura do contador + divisão + atômico + 2 cargas). Um WFE que dormisse até o próximo SEV daria no máximo ~8 000 acordadas/s (125 µs entre acordadas), não 14 M/s. O registrador de evento é binário (não acumula SEVs), logo SEV prévio explica **no máximo 1** retorno imediato por SEV (H-WFE-01), não 600 por chamada. | **SUSTENTA** que o WFE **não suspende** neste regime; a causa de cada retorno imediato **não** está esclarecida (ver H-WFE-07). | Medir tempo *dentro* do WFE (contador antes/depois, histograma) com a instrumentação mínima da seção C: se ~83 ns (volta inteira), não dorme. |
| **H-WFE-06** instrumentação: o que conta `wfes`, é plausível? | `wfes` = `ESP_N[3]` (`usb_audio.rs:1652` array global de `AtomicU64`), somado **uma vez por chamada** (`ESP_N[3].fetch_add(wfes)`, `usb_audio.rs:1762`) com o `wfes` local (`wfes += 1` por WFE executado, `1757`): conta cada instrução WFE executada, **só do núcleo 2** (única chamadora), não agregado de núcleos. 287 783 876/20 s = 14,39 M/s = 1 a cada 69,5 ns; mas o laço só roda ~16 s dos 20 s (por prazo) ⇒ 83 ns por volta, que **bate** com o custo do corpo do laço (mrs cntpct + mul/div + LL/SC + cargas). | **SUSTENTA** que o contador é coerente (fonte plausível: volta de 83 ns); **não** mostra que seja 1 acordada por lote (~1 799 por lote de 125 µs é só 125 µs ÷ 69,5 ns). | Cálculo cruzado: `wfes × 83 ns ≈ por_prazo × 50 µs`; já fecha (600 × 83 ns = 50 µs). |
| **H-WFE-07 (nova)** o laço gera o próprio evento: `ESP_W[..].fetch_add` compila para LL/SC (`ldxr/stxr`) e o *clear* do monitor exclusivo global seta o registrador de evento | `.cargo/config.toml:11` só liga `-strict-align`; **não há `+lse`** no alvo `aarch64` ⇒ `fetch_add/fetch_or/fetch_max` são LL/SC. `ESP_W` é atualizado **a cada volta, logo depois do `wfe`** (`usb_audio.rs:1758`). O ARM ARM lista “limpeza do monitor exclusivo global do PE” entre as causas de evento: se o `stxr` bem-sucedido/limpeza do próprio núcleo setar o evento, o próximo `wfe` retorna na hora ⇒ laço de ~83 ns (**explicação compatível com o dado; não demonstrada**). Também explica por que o braço `ldaxr`-HL (#0296) teve ~11 WFE/chamada (outra estrutura). | **HIPÓTESE principal, INCONCLUSIVA** | A/B só de medida no kernel: (a) `ESP_W` fora do laço; (b) mesma rodada com `wfes` contado em variável local. Se `wfes/chamada` cair de ~600 para ~1–3 por pacote, é o próprio laço. |

Implicação (hipótese): se H-WFE-07 vale, o #0299/#0300 mede um **“WFE que degenera em polling com atômicos no laço”**, e a diferença de despertar (812 vs 499 ns) seria custo da instrumentação/syscall, não propriedade do WFE. O N=20 do #0300 mede esse regime como está; **nenhuma mudança antes do N=20.**

## C. Proposta (só proposta): instrumentação mínima por núcleo

Princípios: cada núcleo escreve **só nas suas células** (array `[Cell<u64>; 4]` alinhada a 64 B por núcleo, `load+store` simples, **sem LL/SC**, sem log síncrono, sem alocação, sem lock), lida só depois da rodada. Custo estimado (não medido): `store` ≈ 1–2 ns; leitura do contador `cntpct` ≈ 10–25 ns (a medir no A76 do Pi).

| Contador | Núcleo que escreve | Onde | Custo/evento (est.) | Separa |
|---|---|---|---|---|
| publicações de lote | 3 | `esp_pub_fim` (1 por pacote) | 1 store | 3→2 |
| SEVs emitidos | 3 | `esp_pub_fim` | 1 store | 3→2 |
| WFEs executados | 2 | por volta do laço (variável local, 1 store ao sair) | ~0 no laço | 3→2 |
| retornos do WFE **com** trabalho (`CAP_WR != CAP_RD`) e **sem** trabalho | 2 | ao sair do WFE | 1 comparação + 1 store | 3→2 |
| tempo dentro do WFE (soma e histograma de 8 faixas em ns) | 2 | `cntpct` antes/depois **de cada WFE** (2 leituras) | ≈ 20–50 ns/volta (só no braço de medida) | 3→2 |
| tempo publicação→consumo (já existe: despertar) | 3/2 | `esp_leitura` | existente | 3→2 |
| tempo ocioso/espera ativa vs. trabalho útil por núcleo | 2 e 3 | `cntpct` ao entrar/sair da espera, e ao fim de cada volta | 2 leituras/volta (~40 ns) | 3→2, 2→3 |
| utilização do núcleo = (tempo – ocioso)/tempo | 2 e 3 | derivado | 0 | ambos |
| lote 2→3: escrita na fila PCM → slot consumido pelo xHC | 2 (carimbo) / 3 (`done`) | no `fill_late` | 1 store por pacote | 2→3 |

Observação: separar “uso de CPU” só tem sentido para o WFE se ele dormir; no regime atual (H-WFE-05) a utilização do núcleo 2 será ~100 % nos dois braços (dado a medir).

## D. Medição pela cadeia (bloqueador independente): `saida_db`

**O que é** (código): `saida_db=N` (`user/src/bin/rig.rs:101-103`, parse em `rig.rs:7989`) é um **ganho de medida em dB inteiros aplicado depois da cadeia e do volume** (`SAIDA_G`, não é plugin, custo ~0); a integridade compara antes dele. Existe porque, com a cadeia vazia, a malha física perde ~23 dB e o 2º retorno ficaria abaixo do limiar do kernel (−42,9 dBFS). O primeiro retorno (direto) é o clique do kernel e **não passa pela cadeia**; o 2º é o clique que volta **depois** de captura→cadeia→saída→malha.

**Por que o 2º retorno não foi visto com `saida_db=20`** (dado do #0296 + código): pico da cadeia 0,054 (−25,3 dBFS) e o volume −20 dB do v0 anulam os +20 dB do `saida_db` (ganho líquido ≈ 0 dB, `docs/PLANO_DETERMINISMO_PROXIMO_CICLO.md` §16 item 1); passando de novo pela malha (−23 dB) o 2º retorno fica em ≈ −48 dBFS < −42,9 dBFS (hipótese H-GANHO, coerente com 0/97 em 100/100 rodadas e 1º retorno 97/97).

**Proposta de valor e de medida (não implementar agora):**
1. `saida_db=38` (já no `rm.sh` do bloqueio13): 2º retorno ≈ −48 + 18 = **−30 dBFS** (margem ≈ 13 dB sobre −42,9); pico da cadeia ≈ −25,3 + 18 = **−7,3 dBFS**, abaixo do teto de −3,1 dBFS (`varre_pico`). Uma rodada CHK curta antes do pacote (`malha_cliques` falhando = parar o plano).
2. **Decomposição Receive→Process→Deliver**: usar os instantes que o kernel já exporta (`malha_cadeia`, `rig.rs:3606-3706`: 1º retorno → clique que voltou depois de captura, cadeia, saída e malha) e, por clique, T_cap (publicação na `CAP_RING`, núcleo 3), T_rig (leitura pelo rig), T_pcm (escrita na fila de saída), T_xhc (slot consumido). **RTL_cadeia − RTL_direto = (T_rig − T_cap) + processamento + (T_xhc − T_pcm)**; mostrar que, entre H0 e HW0 (ou entre guardas), a soma não muda e **nenhum termo cresce quando outro diminui** (“não há deslocamento de latência da saída para a entrada”) — critério: cada termo comparado entre braços com IC, não só a soma.
3. Como o RTL é quantizado em 125 µs, usar também o despertar (já medido) e o nível (anel+pcm) como termos separados, não só a soma.

## E. Referência 1,710 ms (#0066) × #0299 lado a lado

| Item | #0066 (referência 1,710 ms) | #0299 (HW0-r1 / H0-r1) | Efeito sobre a comparação |
|---|---|---|---|
| Folga (lead/guarda) | 125 µs (`rig lead`, instante não alinhado, espaço de usuário) | **0** (`LEAD_PACKETS=0`, `lead_max=0`, `safe=done`) | -125 µs do termo de folga esperado |
| RTL medido | 1,710 ms (varredura: 0,125/0,25/0,375/0,5 ms → 1,71/1,81/1,95/2,07 ms; RTL ≈ lead + 1,585 ms) | **1 605 µs (HW0-r1, p50), 1 648 µs (H0-r1, p50)**; mín 1 481/1 522 | |
| Extrapolação da própria reta do #0066 para lead 0 | 1,710 − 0,125 ≈ **1,585 ms** | medido 1,605–1,648 ms | **Os dados do #0299 já caem sobre a reta histórica** (diferença +20 a +63 µs, menor que 1 microquadro de 125 µs). |
| Sincronia/isolamento | sem sincronia 3↔2 explícita; G1 não existia/não igual | sync 3↔2 (H, bit 0–1), G1 (`nucleo=guarda`), ctrl off, instr 0, G2 off | muda partida, não o termo de folga |
| Alinhamento | “não alinhado”; soaks alinhados 1,51–1,635 ms (lead 125 µs) | alinhamento de fase USB por boot (quantiza em 125 µs; `AUDIO.md` §22/25) | o patamar de fase por boot pode mover ±1 µframe |
| Bloco/taxa | a confirmar no #0066 (não reli) | 48 kHz, bloco 6 | **não atribuir** sem conferir |
| Instrumento | clique do `rig lead` em espaço de usuário | clique do kernel (malha direta) | métricas diferentes |
| N | soaks 30 min ×2 | N=1 por braço (96 cliques) | #0300 N=20 |

**Conclusão (hipótese):** a redução frente aos 1,710 ms é **compatível** com o termo de folga (125 µs → 0) sozinho, já que a reta histórica extrapolada dá ~1,585 ms; **não há dado no #0299 que atribua parte dela ao WFE, à sincronia ou ao G1** — isso só se demonstraria com o mesmo método (clique do kernel) variando só a folga (125 µs vs 0) em N≥20, com o sync fixo. Não atribuir à guarda zero sem esse A/B; o #0300 **não** o faz (os dois braços têm folga 0).
