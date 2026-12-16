# Investigação e redução da regressão de latência pós-sincronização

Estado: **PROPOSTA para aprovação do usuário. Nada novo foi implementado, montado ou gravado por causa deste documento.** (O que já estava
na branch `claude/sincronia-3-2` antes da diretriz — sincronia de partida, WFE/SEV, plano `bloqueio13` — está só em commits; nenhum pacote foi montado.)
Convenção: **FATO** = lido no código/dado medido (com origem); **INFERÊNCIA** = aritmética ou dedução a partir de fatos; **HIPÓTESE** = com
o que sustenta, o que refuta e o teste que decide. Nada é "confirmado". Todo número com unidade; N e configuração nas tabelas.

## 0. Resumo (conclusão primeiro)

| # | Pergunta | Resposta curta | Tipo |
|---|---|---|---|
| 1 | Por que o H fica em 9 microquadros (1,125 ms)? | `lead_max` = 8 pacotes (guarda de 1000 µs / 125) + 1 pacote do próprio bloco já depositado no anel quando o nível é lido; a PCM fica em 0 µs, tudo está no anel OUT | FATO (código + `vivo_fila_abs`) |
| 2 | Quem define? | A guarda DEFAULT de 1000 µs do `rig vivo` (`rig.rs:7873`) → `usb_audio.rs:963` → `xhci.rs:420/636`. A sincronia não escolheu 9; ela só **estabilizou** o nível que a guarda já impunha | FATO |
| 3 | Mínimo necessário? | Pelo hardware declarado (IST = 1 µframe) e pelas campanhas de guarda 0/125 µs, 1 a 2 µframes de guarda; com sincronia + G1 + G2 + cadeia isso **ainda não foi medido** | FATO (histórico) + HIPÓTESE (hoje) |
| 4 | Referência 1,710 ms? | #0066: `rig lead`, laço de usuário, tardio com lead 125 µs (1 pacote), core 3 exclusivo, sem G2, sem sincronia, tick ligado | FATO |
| 5 | 770 µs de regressão? | ≈ guarda 1000 − 125 = 875 µs, menos ~105 µs de diferença de fase/método (1 µframe) | INFERÊNCIA (precisa do sweep para virar dado) |

## 1. Comparação detalhada: referência histórica x #0296

| Item | Referência #0066 (`rig_piso`, docs/AUDIO.md §15.1) | #0296 (bloqueio12, `bq_gh9`, H/HW/HL) | Igual? |
|---|---|---|---|
| Mediana RTL direto | **1,710 ms** (lead 125 µs); 1,81 (250), 1,95 (375), 2,07 (500); mínimo 1,52 | **2,480 ms** melhor p50 de rodada; mediana dos p50 de rodada 2,689 ms (N=60 rodadas H/HW/HL, min 2,480, max 2,960) | — |
| Guarda configurada | **125 µs** = `LEAD_PACKETS` 1 | **1000 µs** = `LEAD_PACKETS` 8 (default do `rig vivo`) | **NÃO** |
| Nível (anel+PCM, ~100 ms) | não medido (sonda é posterior) | **1,125 ms** em 60/60 rodadas H/HW/HL | — |
| Método do clique | laço de usuário: `audio_write` por syscall, leitura por syscall; **não** alinhado ao µframe (soma 0 a 125 µs aleatórios) | clique do kernel/malha (`malha_direto`), 1 a cada 200 ms; alinhamento ao MFINDEX **não verificado** para a malha do rig | **a demonstrar** |
| Taxa, bloco, transporte | 48 kHz, tardio | 48 kHz, bloco 6, tardio | sim |
| Core 3 / tick | core 3 exclusivo; tick LIGADO (o tick desligado é do #0079 em diante) | G1 (core 3 só a thread USB), tick desligado no core 3 | **NÃO** |
| G2 (`recupera=1`) / sincronia (H) | não existiam | ligados | **NÃO** |
| Integridade | 0 perdas, gap de 88 a 222 µs, `>5 ms: 0` | 0 perdas nas rodadas H/HW/HL; sem underruns reportados | sim (por rodada) |
| Cadeia | nenhuma (laço fecha direto) | v0 vazia, malha direta | — |

**Referências intermediárias (FATO):** soak 30 min com lead 125 µs, 3 `rig spin`, medida dentro da thread (docs/AUDIO.md §22.1): p50 1,687 a 1,812 ms, 0 perdas, gap máx 49 µs (#0082, #0085); alinhado ao µframe: 1,510 a 1,635 ms, jitter 2 a 6 µs (§22.5, §25.1; #0102/#0105). Campanhas "guarda 0" a 48 kHz (`docs/LATENCIA_32_AMOSTRAS.md`): piso direto p50 1,500 a 1,750 ms (S1 N=1 guarda 0: 1,624), cadeia p50 1,875 a 1,999 ms na validação do #0201.

**Todas as alterações potencialmente responsáveis (lista):** (a) guarda default 1000 µs vs 125/0 µs; (b) método do clique (usuário não alinhado vs malha); (c) G1 (core 3 exclusivo, tick desligado); (d) G2 (recuperação); (e) sincronia H (aplicação do pedido pela thread, portão da PCM até o PRIME, rig só começa em PRONTO_IN); (f) priming/folga de silêncio e dreno antes do laço; (g) bloco 6 vs bloco usado em 2026-12-01; (h) a fase USB do início do fluxo (patamar muda em degraus de 125 µs entre inícios, §22.3/§25); (i) instrumentos (sonda, marcos) no caminho crítico.

## 2. Diagrama temporal dos dois percursos

```
REFERÊNCIA #0066 (lead 125 µs = 1 pacote; laço de usuário)
 usuário: audio_write(clique) ─syscall→ PCM ─(próx. volta da thread, ≤ 1 µframe)→ slot done+1
 slot done+1 ──[ guarda 1 pacote = 125 µs ]── consumido pelo xHC ── USB OUT ── DAC ── malha ── ADC ── USB IN ──┐
 usuário: audio_read ←syscall── CAP_RING ←── on_cap ─────────────────────────────────────────────────────────────┘
 RTL 1,71 ms = 0,125 (guarda) + ~1,59 (USB OUT/IN + conversores + fase)           [medida: 0,125 + 1,585]

#0296 (H/HW/HL; guarda 1000 µs = 8 pacotes)
 rig(núcleo 2): bloco de 6 quadros ─audio_write→ PCM ─(núcleo 3, mesma volta)→ slot done+8 (cursor) → nível = 8+1 = 9 pacotes = 1,125 ms
 slot done+8 ──[ 8 pacotes = 1000 µs ]── consumido pelo xHC ── USB OUT ── DAC ── malha ── ADC ── USB IN ── CAP_RING ── rig
 RTL 2,48–2,96 ms = 1,125 (nível) + 1,36–1,84 (constante, mediana 1,52–1,59)
```
A constante (RTL − nível) do #0296 (mediana 1,48 a 1,59 ms por braço, min 1,36, max 1,84; N=79 rodadas com nível baixo) é a mesma ordem da do histórico (RTL − lead = 1,585; RTL − (lead+1 pacote) = 1,46). **INFERÊNCIA:** o que mudou foi o termo de adiantamento, não a constante.

## 3. Decomposição dos 770 µs (2,480 − 1,710)

| Parcela | µs | Tipo | Origem |
|---|---|---|---|
| Guarda: 1000 − 125 | **+875** | FATO (parâmetros) | `rig.rs:7873` vs lead 125 do #0066 |
| Diferença residual (fase USB do início do fluxo, 1 µframe; método do clique) | **−105** | INFERÊNCIA (resto da subtração) | patamares entre inícios variam em passos de 125 µs (§22.3, §25.1); melhor p50 do #0296 é a rodada mais baixa de 60 |
| Total | **+770** | | |
Se compararmos a **mediana** dos p50 (2,689 ms) o resto é **+104 µs**: o resíduo muda de sinal conforme o estatístico, e vale ≈ 1 µframe, dentro da faixa de quantização de fase. **H-REGRESSÃO-É-GUARDA (HIPÓTESE principal):** os ~770 a ~980 µs são a diferença de guarda (875 µs) mais ±1 µframe de fase. Sustenta: RTL ≈ nível + constante (ok nos dois conjuntos); a inclinação histórica por guarda é ~1 (0,125→1,71; 0,25→1,81; 0,375→1,95; 0,5→2,07). Refuta: o sweep da §8 mostrar RTL − nível que cresce com o nível ou RTL que não cai ~125 µs por µframe retirado. Teste que decide: sweep de guarda 9→1 (§8).

## 4. Origem dos 9 microquadros (resposta ao pedido 4 e à pergunta 1-2 do gestor)

**FATOS (código)**
1. `rig vivo` usa guarda default 1000 µs: `user/src/bin/rig.rs:7873` (`let mut lat_us = 1000u32 | LATE_FLAG`; `lat=` do argumento muda).
2. `set_latency_aplica`: `LEAD_PACKETS = lead_us / 125` = **8** (`src/drivers/usb_audio.rs:963`).
3. A thread USB lê `lead_max = lead_packets()` no topo de `service()` (`xhci.rs:420`) e define `safe = done + lead_max` (`xhci.rs:636`).
4. `LateCursor::fill`: se `slot < safe` o cursor PULA para `safe` (`usb_audio.rs:387`); o áudio é escrito a partir dali, por cima do silêncio já enfileirado. Depois de depositar um bloco de 6 quadros (= 1 pacote a 48 kHz) o cursor está em `safe + 1`.
5. A sonda mede `anel = (cur.slot − done) × 125 µs` **depois** do depósito (`xhci.rs`, bloco "sonda"): 8 + 1 = **9 pacotes = 1125 µs**.
6. Dado (H-r3): `vivo_fila_abs`: anel **1125 µs** e PCM **0 µs** em todas as janelas de 10 ms a partir de 40 ms; `vivo_evolucao`: `ek 0 er 0` (a entrada não acumula; `lidos == esc`); nos primeiros 30 ms o anel fica em 2871 a 3011 µs (H-TRANSIENTE, `done` obsoleto por IOC do modo normal).
7. O anel OUT tem 511 pacotes (64 ms) e a pré-carga tardia é `LATE_DEPTH = 32` pacotes de silêncio (`xhci.rs:275, 283`): **capacidade alocada** (511) ≠ **fila de silêncio** (32 pacotes, 4 ms) ≠ **áudio à frente do `done`** (9 pacotes, 1,125 ms).

**INFERÊNCIAS**
- Os 9 microquadros são **explícitos** (guarda default 8) + 1 pacote de definição do instrumento; não são emergentes nem da sincronia. A sincronia fez o nível cair sempre nesse valor (60/60) em vez de variar entre 1,12 e 20 ms (regime C, §13).
- Dos 1,125 ms, **0 µs estão na PCM** e **1,125 ms no anel OUT**; todos são áudio válido (o consumo da PCM é na primeira oportunidade: pcm = 0 µs); o "preenchimento inicial desnecessário" é a diferença entre a guarda 1000 e a necessária, não silêncio extra.

**HIPÓTESES**
- **H-DEF-NIVEL:** o "+1 pacote" é artefato da definição de nível (medido depois do depósito); a idade real do áudio no consumo é ≈ guarda (8 µframes) menos a fração de fase. Sustenta: RTL por guarda tem inclinação ~1 e intercepto igual ao histórico. Refuta: sweep com inclinação ≠ 1. Teste: sweep (§8).
- **H-RESTRIÇÃO-USB:** existe um mínimo exigido pelo controlador. FATO: o xHCI declara **IST = 1 µframe** (`xhci.rs:984` imprime; docs/AUDIO.md linhas 158/177: "IST do xHCI é 1 microquadro, não é isso"). **INFERÊNCIA:** a guarda mínima segura é 1 a 2 µframes (o xHC pode já ter lido o TD do pacote em curso e o seguinte). Refuta: perdas/underruns com guarda 2 µframes em bloco 6.

**Mínimo tecnicamente necessário (pergunta 3).** Dados: lead 125 µs (1 pacote) estável 30 min x2 com 3 spins, 0 perdas, gap 47–49 µs (§22.1); campanhas "guarda 0" a 48/96/192 kHz com integridade OK (`LATENCIA_32_AMOSTRAS.md`, #0175 a #0201). **O que NÃO foi medido:** guarda 0 a 125 µs com sincronia H + G1 + G2 + malha ponta a ponta. Esse é o experimento da §8.

## 5. Diagnóstico da falha da medição pela cadeia (pedido 5/7)

**FATO:** 100/100 rodadas PARCIAL por `malha_cliques: pela cadeia 0 de 97` (1º retorno 97/97). Pico da cadeia 0,054 (−25,3 dBFS); clique que voltou −25,3 dBFS; limiar do kernel −42,9 dBFS; `rm.sh` passou `saida_db=20` com o volume −20 dB do v0 (ganho líquido 0 dB). Em campanhas anteriores a cadeia vazia usa `saida_db=18` com volume 0.
**INFERÊNCIA:** 2º retorno ≈ −25,3 − 22,4 = **−47,7 dBFS < −42,9 dBFS**: não detectável. **H-GANHO:** com `saida_db=38` (líquido +18 dB) o pico da cadeia fica ~0,43 (−7,3 dBFS, abaixo do teto de −3,1) e o 2º retorno ~−29,7 dBFS (margem ~13 dB). Refuta: 0/97 com pico da cadeia ≥ 0,3. Teste: rodada CHK antes de qualquer conclusão (já no plano `bloqueio13`; **a validação da medição vem antes de qualquer melhoria**). A medida completa (RTL direto, RTL IN→DSP→OUT, idade das filas, ocupação, perdas, underruns, deadlines, G2) sai por rodada; "reduzir a fila de saída não deslocou latência para a entrada" é demonstrado por `er`/`ek` (entrada) e pela idade T0→T2 (§6).

## 6. Instrumentar o percurso por lote (T0 a T7), sem custo no caminho crítico

Referência temporal comum: **CNTPCT** (54 MHz), lido no EL1 e no EL0 (CNTKCTL preserva o acesso). Chave de junção: **índice cumulativo de quadros** (não relógios diferentes). Cada ponto grava 1 `store` atômico relaxado numa tabela estática pré-alocada (anel de 4096 lotes x 8 carimbos, 256 KB), escritor único por coluna; nada de alocação, trava, log síncrono nem formatação no caminho crítico; a leitura é depois da rodada (syscall que serializa em texto/CSV fora do núcleo 3).

| Carimbo | Onde (arquivo) | Hoje |
|---|---|---|
| T0 conclusão da captura USB IN | evento de transferência IN no `xhci.rs` (`on_event`) | `CAP_LAST_PUSH` (aproximação); **novo** por pacote |
| T1 publicação na CAP_RING | `cap_push`/`esp_pub_inicio` | existe `ESP_T_PUSH` (último lote) |
| T2 consumo pelo núcleo 2 | `esp_leitura` (1ª leitura com dado) | existe (bloqueio13) |
| T3 fim do processamento | `process_block` do rig (fim) | custo por bloco existe; **carimbo novo** |
| T4 publicação na PCM | fim do `audio_write` | **novo** |
| T5 consumo pelo núcleo 3 | `pcm_take` em `fill_late` (por índice de quadro) | **novo** (= item 1 do §14.2) |
| T6 submissão USB OUT (escrita no slot) | `fill_late` | `traco` T8 |
| T7 conclusão da transferência OUT | `on_event` OUT (`done` avança) | existe como `done`; **novo** carimbo por slot |

Componentes derivados: residência na entrada = T2−T1; comunicação 3→2 = T2−T1 (inclui espera do rig); processamento = T3−T2; residência na saída = T5−T4; comunicação 2→3 = T5−T4; espera pela submissão = T6−T5; submissão→conclusão = T7−T6. **Conclusão USB (T7) ≠ conversão no DAC**: o que sobra entre T7 e o retorno físico é a constante hardware (hipótese H-CONSTANTE-USB). Correlação com o RTL físico por clique: `cliques.csv` (tw/ts/tc/td; já implementado) + a tabela T0–T7 pela chave de quadros. Casamento entrada→saída: bloco k da entrada ↔ bloco k da saída (cadeia v0 1:1) com deslocamento constante = quadros de folga escritos no PRIME.

## 7. Arquitetura de consumo a preservar (pedido 6)

| Regra | Estado hoje | Tipo |
|---|---|---|
| Núcleo 2 só processa: consome o lote na hora, processa, publica, sinaliza o 3, espera só sem trabalho | o rig gira lendo a captura (polling, leitura de 0,48 µs, ~224 leituras por bloco); WFE/SEV só em experimento; despertar do polling a medir (`esp_leitura`) | FATO |
| Núcleo 3 só IO USB: prioriza saída, recebe e publica a captura na hora, sinaliza o 2 | gira sobre o anel de eventos; a ordem entrada x saída dentro de `audio_service`/`service()` **ainda não foi lida em detalhe para esta análise** | INCONCLUSIVO — a conferir antes do desenho |
| Nenhum núcleo atrasa deliberadamente um lote | a guarda ATRASA deliberadamente a saída em 8 pacotes (é a diferença do §3); o bloqueio de partida (portão da PCM até o PRIME) é só na partida | FATO |
| Preservar paralelismo entre lotes | 1 lote por pacote, pipeline por anel/PCM; nada serializa | FATO (por leitura) |
**Proposta mínima (hipótese):** o desenho não precisa mudar; muda o **parâmetro** (guarda) e, se o sweep mostrar que o "+1" é só definição, a própria sonda de nível. Nenhuma mudança de escalonador, buffer maior ou descarte.

## 8. Plano experimental de redução (9 → 1 microquadros)

Guarda de 8 a 0 pacotes (`lead` 1000, 875, 750, 625, 500, 375, 250, 125, 0 µs) = nível 9 a 1 µframes. **Só reduz**; para ao primeiro sinal de inviabilidade; integridade eliminatória (0 perdas, 0 underruns, 0 deadlines, 0 G2, 0 gaps > 5 ms, 0 descartes), sem mascarar com guarda/buffer/silêncio.
- Etapa 0: CHK da malha pela cadeia (H-GANHO) + pré-verificação do loopback por taxa (≥ 9,0 cliques/s, 0 perdidos, margem ≥ 6 dB).
- Etapa 1: descida em ordem decrescente, N = 10 rodadas de 20 s por degrau, braço H (sincronia, polling) e, em paralelo na análise, a constante RTL − nível por degrau (a "constante residual" não é assumida: é medida em cada nível). Regra de parada no próprio script: se uma rodada do degrau tiver perda/underrun/deadline/G2/gap > 5 ms, os degraus abaixo não rodam.
- Etapa 2: o degrau mais baixo íntegro roda N = 20 (E, H) e depois **3 boots independentes**.
- Etapa 3 (só depois): H x HW x HL em condições equivalentes (P50, P99, P99,9, max, jitter, RTL físico, integridade, comportamento entre partidas, uso dos núcleos). **Não priorizar nanossegundos de comunicação entre núcleos enquanto houver centenas de µs sem explicação.**
Duração estimada: 9 degraus x 10 rodadas x ~35 s ≈ 52 min (+ CHK, pré/pós, ping) para a etapa 1; as etapas 2 e 3 dependem do resultado.

## 9. Hipóteses (sustentadas / refutadas / inconclusivas)

| Hipótese | Estado | Sustenta | Refuta | Teste |
|---|---|---|---|---|
| H-REGRESSÃO-É-GUARDA | sustentada por aritmética (inferência), **não testada** | RTL ≈ nível + const; hist. inclinação ~1 | sweep: inclinação ≠ 1 ou const crescendo com o nível | §8 etapa 1 |
| H-9 = guarda 8 + 1 do depósito | sustentada por código e por dado (anel 1125 µs, PCM 0) | `usb_audio.rs:387`, `xhci.rs:636`, `vivo_fila_abs` | nível ≠ guarda+1 pacote em algum degrau | §8 etapa 1 |
| H-DEF-NIVEL (+1 é do instrumento) | inconclusiva | ver §4 | | sweep + T5/T6 |
| H-RESTRIÇÃO-USB (mínimo 1–2 µframes) | inconclusiva; IST=1 é FATO | IST 1; lead 125 estável | perdas com guarda 2 | §8 etapa 1 |
| H-GANHO (medição pela cadeia) | sustentada por aritmética, **não testada** | níveis medidos | 0/97 com pico ≥ 0,3 | CHK |
| H-CORRIDA (E 1/20 a 40 ms) | sustentada por marcos (E-r15) | 1º fill_late no núcleo 0 antes do kpin | 1º fill_late no núcleo 3 com nível 40 ms | marcos por rodada |
| H-CONSTANTE-USB (~1,5 ms) | inconclusiva | const histórica 1,46 a 1,585 ms | `ts→tc` ≪ const | `cliques.csv` + T0–T7 |
| H-WFE-SEM-GANHO | sustentada por leitura (0,48 µs/leitura; despertar 255 ns) | | despertar do polling > 10 µs | `esp_leitura` em todos os braços |
| H-EVSTREAM-HW | em aberto; causa provável no código corrigida | 1 acordada/lote no HW | intervalos ~4,7 µs após a correção | `vivo_espera` |

## 10. Critérios de aprovação e de interrupção

**Aprovação (por degrau):** malha pela cadeia válida (CHK ok, `malha_cliques` 97/97); 0 perdas, 0 underruns, 0 deadlines, 0 descartes artificiais, 0 G2, 0 gaps > 5 ms; sem acúmulo progressivo (anel e PCM estáveis em ±1 µframe após 100 ms); sem regimes de dezenas de ms; partida determinística (nível = guarda + 1 pacote em N/N rodadas); constante RTL − nível dentro de ±1 µframe do histórico; RTL ≤ 1,710 ms em condições equivalentes (clique alinhado e não alinhado declarados). **Sucesso final:** recuperar/superar 1,710 ms com a mesma definição, em 3 boots independentes.
**Interrupção:** primeira perda/underrun/deadline/G2/gap > 5 ms num degrau → parar a descida, manter o degrau anterior; qualquer deslocamento de fila para a entrada (`er`/`ek` > 0 sustentado) → parar e reavaliar; falha do CHK → nenhuma conclusão de latência.

## 11. O que depende de aprovação do usuário

1. Rodar o sweep da §8 (nenhum código novo além do já na branch, exceto a tabela T0–T7 e o carimbo T3/T4/T5/T7 se aprovados).
2. Manter ou não o WFE/SEV no pacote (HW só se barato).
3. A definição do "nível" (H-DEF-NIVEL) — mudar a sonda só depois do sweep.

## Registro do #0299 (bloqueio14, N=1 por braco; nao e comparacao) — hipoteses a investigar com os dados do N=20

Dado (colheita da gestora): config certa (bloco 6, adiantamento 0.000 ms tardio, ctrl off, instr 0, sync=67/199, sem G2); H0-r1 RTL direto p50 1648 us (min 1522, max 1752), nivel ~124 us, despertar media 499 ns; HW0-r1 RTL p50 1605 us (min 1481, max 1710), nivel 124 us, despertar media 812 ns, chamadas_espera=479972, por_prazo=319979, wfes=287783876 (~600 por chamada), intervalos entre acordadas todos < 1 us; 0 perdas, 0 gaps > 5 ms nas duas.

Causa da PARADA (dado do codigo, `user/src/bin/sh.rs:2246`): o `grep` do LeanOS e busca de TEXTO LITERAL (`line.contains`), nao regex. H-GREP (metacaracteres de 'modo=1 (WFE+SEV)') foi REFUTADA: esse padrao casa no resultado.txt do HW. O que falhou foi o padrao `wfes=[1-9]`, que o grep procura literalmente. Corrigido: HW exige 'modo=1 (WFE+SEV)' e NAO 'wfes=0 '. Conferido sobre os resultado.txt reais (H0-r1/HW0-r1) com a mesma semantica literal.

- H-WFE-NAO-DORME: ~600 wfes por chamada com todos os intervalos < 1 us = cada WFE retorna na hora (registrador de evento sempre rearmado, SEV do nucleo 3 em volta rapida, ou outro evento), logo o WFE degenera em polling com overhead (despertar medio 812 ns x 499 ns). Sustenta: wfes/chamada, intervalos < 1 us, media maior. Refutaria: intervalos entre acordadas de microsegundos a dezenas de us no N=20. Teste que decide: contar SEVs enviados por lote x wfes por lote; WFE sem SEV (modo 2) como controle.
- H-GUARDA0-OK: guarda 0 funcionou nas 2 rodadas (nivel 124 us, RTL ~1,6 ms, melhor que o 1,71 ms historico, 0 perdas). Sustenta: 2 rodadas; falta N=20 e integridade em 20 s repetidos.
