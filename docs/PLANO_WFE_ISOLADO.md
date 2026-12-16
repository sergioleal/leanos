# Plano: resolver o WFE isoladamente (microbenchmark núcleo 3 → núcleo 2)

Escopo (pedido do usuário via gestora, 2026-12-16): entender e tornar utilizável o WFE **fora do rig**: sem USB, DSP, filas de áudio, guarda, G2, prazos periódicos nem atômicos no laço. O rig só é tocado depois (item 8). Dado = número medido; o resto é hipótese (H) com o que sustenta, o que refutaria e o teste que decide. Nada aqui foi medido no Pi ainda.

## 1. Código e assembly atuais (branch `claude/sincronia-3-2`, disassembly do `leanos` Pi, `llvm-objdump`)

`esp_espera` (`src/drivers/usb_audio.rs:1729`), variante A (a do #0299/#0300), laço entre dois `wfe` (endereços do binário medido):

| Endereço | Instrução | Papel |
|---|---|---|
| a1d1c / a1d24 | `ldaxr w18,[CAP_WR]` (modo 2) ou `ldar` | lê o contador de publicação |
| a1d28–a1d30 | `ldr`, `cmp`, `b.ne` | compara com CAP_RD |
| a1d34–a1d44 | `isb; mrs CNTPCT_EL0; sub; cmp; b.hi` | confere o prazo de 50 µs |
| **a1d48** | **`wfe`** | espera |
| a1d4c–a1d5c | `isb; mrs CNTPCT_EL0; sub; mul; udiv` | mede o intervalo entre acordadas (divisão de 64 bits) |
| a1d60–a1dac | `sub/cmp/csel` | escolhe a faixa do histograma |
| **a1db8–a1dc4** | **`ldxr w3,[ESP_W+faixa]; add; stxr w4; cbnz`** | **`fetch_add` atômico por volta (LL/SC; o alvo não tem `+lse`)** |

Variantes B/C (`esp_espera_enxuta`, a2f94): entre dois `wfe` só `ldar`, `ldr`, `add`, `cmp` e (a cada volta) `isb; mrs; sub; cmp`; **sem LL/SC** dentro do laço; os `ldxr/stxr` só aparecem ao sair (contadores de saída). Publicação (`esp_pub_fim`, usb_audio.rs:1717): `dsb ish; sev` uma vez por pacote de captura. Dado do #0299: 287 783 876 WFE em 479 972 chamadas = 599,6 WFE/chamada, 83 ns por volta (≈ 12 M WFE/s), intervalos entre acordadas todos < 1 µs.
**Fato do assembly:** a volta de 83 ns contém um par `ldxr/stxr` **depois de cada WFE**. O resto do kernel e o rig não entram no laço.

## 2. Inventário de fontes de evento (o que pode fazer o WFE retornar)

Do ARM ARM (A-profile), eventos que acordam/impedem o WFE: (E1) registrador de evento já setado (binário, não acumula; setado por SEV/SEVL, por evento do timer, pela **limpeza do monitor exclusivo global** deste PE); (E2) SEV de outro PE (broadcast Inner Shareable); (E3) IRQ/FIQ/SError que seria tomado, **mesmo mascarado por PSTATE.I/F** (WFE acorda por interrupção pendente independentemente do mascaramento); (E4) evento de debug; (E5) event stream do timer (`CNTKCTL_EL1.EVNTEN`, `EVNTI`, `EVNTDIR`); (E6) trap do WFE: `SCTLR_EL1.nTWE` (EL0), `HCR_EL2.TWE`, `SCR_EL3.TWE` — se a instrução é interceptada ela não suspende; (E7) wake por escrita no endereço monitorado (`LDAXR`+`WFE`); (E8) implementação (A76 pode retornar espuriamente: ARM permite).
No kernel LeanOS (por leitura): só um `sev` no caminho (`esp_pub_fim`); `rig ping` emite outros (fora das rodadas); `CNTKCTL_EL1 = 0x3` no núcleo 2 (EVNTEN = 0); boot.s não liga `nTWE` (WFE em EL0 interceptado; o microbenchmark roda em EL1); tick de 10 ms por núcleo; núcleo 3 sem tick (G1); EL de execução do kernel = EL1, EL2 usado só no boot (não li `HCR_EL2.TWE`/`MDCR_EL2` do firmware do Pi — **a conferir pelo teste**, não por leitura).

## 3. Desenho do microbenchmark (módulo `src/drivers/wfe_iso.rs`, app `wfeiso`)

Dois threads de kernel fixados (`SYS_RT` modo 2+núcleo): **produtor no núcleo 3**, **consumidor no núcleo 2**; tick (`timer::tick_off`) desligado e IRQ mascaradas (`daifset`) nos dois durante a rodada (opção `irq=1` deixa como estão, para o item de eventos residuais). Nenhum outro componente: sem USB ativo, sem `rig`.
- Dados em linhas de cache separadas (128 B): `SEQ` (u64, fonte da verdade), `PAYLOAD` (carimbo do produtor), `STOP`, `PRONTO`.
- **Produtor:** espera o intervalo por espera ativa em instantes absolutos (`t_k = t_0 + k·T`, sem deriva); escreve `PAYLOAD = cntpct`, `stlr SEQ = k`, `dsb ish`, `sev` (braço E: sem `sev`, só a escrita acorda via monitor); guarda `t_pub` (antes da escrita) e `t_sev` (antes do `sev`). Último evento marca FIM; se o consumidor não confirmar em 50 ms, repete `sev` a cada 1 ms até 1 s (registra `deadlock_resgatado`).
- **Consumidor:** lê `SEQ` (Acquire); se igual ao último vistos, `wfe` e **relê** (o evento é só dica; a verdade é `SEQ`); ao ver `SEQ` novo lê `cntpct` (`isb; mrs`) → `t_ret`. Perda de notificação = latência ≥ 90 % do intervalo (acordou só no evento seguinte); coalescência (SEQ avançou > 1 entre duas leituras) contada à parte.
- **Cenário sem sinalização:** produtor não publica nada por T = 10 s e termina com um único `sev` externo; consumidor em espera conta WFE (esperado ≈ 1–3 se dorme, milhões/s se retorna na hora).
- **Intervalos:** 10 µs (50 000 eventos), 125 µs (16 000), 1 ms (3 000), 10 ms (500), 100 ms (60).

Braços (consumidor): 

| Braço | Laço entre dois WFE | Escrito em |
|---|---|---|
| A | `ldar SEQ; cmp; b.ne; wfe; b` (sem contador) | `asm!` único (sequência exata) |
| B | A + contador **local não atômico** (`ldr/add/str` de uma variável estática, sem `ldxr`) | Rust + `volatile` |
| C | A + `fetch_add` **atômico** (`ldxr/add/stxr`) | `AtomicU64::fetch_add` |
| D | polling mínimo: `ldar SEQ; cmp; b.eq` (sem WFE) | `asm!` |
| E | `sevl; 1: wfe; ldaxr SEQ; cmp; b.eq 1b` (produtor sem `sev`) | `asm!` único |

Duas **medições** por braço: **M0 (mecanismo)** — só `t_ret` por evento, nada por WFE; **M1 (instrumentada)** — `isb; mrs` antes e depois de cada WFE (tempo dentro do WFE em 7 faixas de ns: <100 ns, <1 µs, <10 µs, <100 µs, <1 ms, <10 ms, ≥10 ms; soma e máximo), contagem de WFE, acordadas **com** e **sem** trabalho, tempo ativo × espera. O custo da própria medida = M1 − M0 no mesmo braço/intervalo. PMU (instruções no ocioso): opção `pmu=1`, rodada **por último**, só se `ID_AA64DFR0_EL1.PMUVer ≠ 0`; contadores `PMCCNTR` e INST_RETIRED (0x08), lidos antes/depois da espera sem sinalização.

Resultado por (braço, medição, intervalo): N, P50/P99/P99,9/máx (ns) de **publicação→consumo** e de **SEV→retorno**; WFE totais, WFE por sinalização, WFE/s, acordadas com/sem trabalho, perdas de notificação, coalescências, `deadlock_resgatado`, tempo ativo × em WFE (µs e %), cntpct (resolução 18,5 ns a 54 MHz — nota: abaixo de ~100 ns os números são limitados por ela).

## 4. Hipóteses e critérios de refutação

| H | Enunciado | Sustenta | Refuta | Teste que decide |
|---|---|---|---|---|
| H-WFE-I1 | O WFE **mínimo** (A) dorme: sem sinalização faz ≈ 1–3 WFE em 10 s | sem-sinal A: WFE ≤ 10 e tempo em WFE ≈ 10 s | WFE > 1 000/s sem produtor | cenário sem sinalização, braços B e M1 (A só tem contagem na M1) |
| H-WFE-I2 | O `ldxr/stxr` dentro do laço (H-WFE-07) é o que degenera o WFE em polling | C retorna na hora (≥ 100 000 WFE/s sem sinal) e B/A não | C dorme como B | sem-sinal: B × C (M1) |
| H-WFE-I3 | Com SEV, o despertar publicação→consumo é < 10 µs (P99 < 125 µs) e igual entre A, B | P99 < 125 µs, A≈B | P99 ≥ 125 µs ou cauda por intervalo | 5 intervalos × N, M0 |
| H-WFE-I4 | E (LDAXR+WFE, sem SEV) acorda pela escrita | latência E ≈ A | E só acorda por outro evento (latência ≈ intervalo) | E × A, M0 |
| H-WFE-I5 | Se o WFE mínimo retornar na hora, a causa é evento residual (IRQ pendente mascarada, SEV de outro PE, event stream, trap) | sem-sinal com `irq=0`: WFE ≈ 1; com `irq=1`: retornos ≈ taxa de IRQ | WFE imediato mesmo com tick off, IRQ mascarada e sem outro SEV | sem-sinal em A/B com tick off ± IRQ; ler `CNTKCTL_EL1`, `SCTLR_EL1.nTWE`, `CurrentEL`, `MIDR` |
| H-WFE-I6 | A medida (M1) altera o resultado | P99(M1) − P99(M0) > 1 contagem do contador | igual | M0 × M1 |
| H-WFE-I7 | Reprodutível entre boots e ordem dos braços | CV < 10 % e sem efeito de ordem | efeito de ordem | N = 5 rodadas × ordem em quadrado latino |

## 5. Metodologia sem interferência

Núcleos 2 e 3 só com as duas threads (idle em WFI, tick off, IRQ mascaradas; núcleos 0/1 fazem o resto); uma variável por vez (braço, depois medição, depois intervalo; `irq`/`pmu` só em rodadas próprias); instrumento M0 sem acesso a memória compartilhada além de `SEQ`/`PAYLOAD`; contadores do consumidor só escritos pelo consumidor (sem atômico), do produtor só pelo produtor; leitura e cálculo (ordenação, percentis) depois da rodada, fora dos núcleos medidos; ordem dos braços em quadrado latino de Williams por rodada; semente fixa; **preflight** no início do plano (AMBIENTE PRONTO/NÃO PRONTO: 4 núcleos online, `/dados` gravável, `CurrentEL`=1, sem rig/áudio ativo, núcleo 3 livre: uma rodada de 200 ms de A com 100 eventos de 1 ms, esperado 100/100 sem perda); falha do preflight não gasta o pacote.

## 6. Matriz

5 braços × 2 medições × 5 intervalos = 50 células por repetição (D só M0: 45); mais sem-sinal 5 braços × M1 (B, C, A, E; D só M0) × 10 s; mais `irq=1` (A e C sem-sinal, M1), mais PMU. Tempo por repetição ≈ 4–5 min; **N = 5 repetições** (≈ 25 min) com ordem rotacionada. Se o tempo do pacote estourar, ordem de corte: PMU → `irq=1` → repetições 4–5.

## 7. Critérios de aprovação / interrupção

Aprovação (para tentar no rig): sem sinal, espera efetiva (WFE por 10 s ≤ 100 e tempo em WFE ≥ 99 % de 10 s); despertar após SEV com publicação→consumo P99 < 125 µs em todos os intervalos; 0 perdas de notificação; 0 `deadlock_resgatado`; WFE/s médio ≤ 2 × taxa de eventos (nada de milhões/s); reprodutível (item I7). Interrupção: qualquer deadlock sem resgate, > 1 000 000 WFE/s sem sinal no braço B (WFE mínimo): aí **parar e inventariar** (item 2) em vez de integrar: `irq=1`/`pmu=1`, leitura de `CNTKCTL_EL1`/`SCTLR_EL1`/`CurrentEL`/`MIDR`, documentação ARM contra o observado; sem culpar o hardware sem evidência.

## 8. Integração progressiva (só depois do isolado passar)

1ª etapa: WFE só no núcleo 2 (`esp_espera` no braço B/E aprovado), **sem prazo periódico** (nada de saída por prazo de 50 µs), núcleo 3 segue em polling sincronizado; critério: mesmas métricas do rig (patamar, P50/P99, integridade 0 perdas) iguais ao baseline polling (guarda 0). 2ª etapa: avaliar WFE no núcleo 3 (a saída tem prioridade; prazos USB têm que interromper a espera), só com medição do atraso adicional na 1ª ação depois do evento. Preserva baseline polling, guarda 0, filas, USB; nenhuma salvaguarda nova.
