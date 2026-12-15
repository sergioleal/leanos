# Plano de medida: impacto das operações bloqueantes na thread de áudio (Pi real)

Status: **PLANO, nada montado, nada rodado** (atualizado 2026-12-14 com a FASE 2, medir sem os bloqueios). O usuário aprova antes; só a gestora monta (`sd-stage`) e grava. Base: branch `claude/rig-minimo`
(commit `b8910ff`); dados anteriores: `docs/MEMORIA_RIG.md` seções 9 e 10 (colheita #0268). Kernel, driver, escalonador, afinidade e resampler **não mudam**.
Redigido em 2026-12-14 (hora do PC no relatório da gestora). Duração e custos abaixo são **estimativas**, não medidas.

## Fases e boots (decisão do usuário, 2026-12-14): primeiro MEDIR COM os bloqueios, depois MEDIR SEM eles
"Para rodar os testes bloqueantes, não precisa de uma solução completa, apenas remover elas da thread pra ver o resultado": a fase 2 usa **remoções provisórias** (ablações), marcadas como experimentais, pareadas com a linha de base, e **não depende** de a solução definitiva estar pronta.

| Fase | Boot / pacote | Kernel | Grupos | Tempo esperado |
|---|---|---|---|---|
| **1 (medir COM)** | boot 1 `bloqueio` | padrão | G4 (1ª escrita do boot), G0, G5, G1, G2 | 103 min |
| **1** | boot 2 `bloqueio2` | padrão | **GH1 (H1 do #0276, kernel corrigido)**, G3, G7, G6 | **135 min** (GH1 23 + 112) |
| **2a (medir SEM, variantes só do rig)** | boot 3 `bloqueio3` | **padrão** | GA1 (K1 aquecido), GA5 (DSP aquecido) | 32 min |
| **2b (medir SEM, variantes de kernel)** | boot 4 `bloqueio4` | **EXPERIMENTAL** (`exp_ablacao`) | GB0 (K1), GB1 (K2), GB2 (PCM sem trava), GB3 (melhor caso) | 79 min |
| **Total** | 4 boots | | | **349 min (5 h 49 min)**: fase 1 = 238 min (3 h 58 min), fase 2 = 111 min (1 h 51 min) |
Os limites de cada linha são 4× o esperado (ver os planos); cada rodada tem pasta própria `/dados/testes/bloq_<grupo>/<id>/`; logs com hh:mm:ss. As 4 exigências da seção 6.2 valem nas duas fases (`instr=2` é o padrão dos roteiros de fase 1; na fase 2 as rodadas pareadas usam `instr=1`, e o melhor caso tem uma condição com `instr=0`).

### Mapa das ablações (fase 2): o que se remove, como, onde e contra o quê
| Bloqueio | Variante experimental | Como remove | Par (mesmo boot, 3 repetições, ordem alternada) | Quando o kernel é o padrão |
|---|---|---|---|---|
| K1 1ª escrita (alocação de 150 KiB sob o lock) | `aquece=1` (rig) | escreve 1 bloco de silêncio **antes** do laço: a alocação sai da 1ª volta. Custo do experimento: +1 bloco de latência fixa. | **limite:** só a 1ª escrita do boot paga a alocação, logo só 1 rodada por boot: GA1 (boot 3) e GB0 (boot 4) x a 1ª rodada sem aquecimento dos boots 1 (G4) e 2 (G3). N = 2 contra 2, fraco, mas é o que o kernel permite | sim (rig) |
| K2 `q_probe` | `kexp=1` (kernel) | `q_probe` retorna na 1ª linha (nenhuma das 7 operações atômicas) | GB1: `kexp=0` x `kexp=1` em v0 bloco 6, v0 bloco 64, 2 cadeias NAM+IR bloco 6 | não: kernel experimental |
| H-PCM lock | `kexp=2` (kernel) | `pcm_write/take/frames/free` usam uma fila SPSC sem trava e sem alocação (memória estática) no lugar da fila com `SpinLock` + buffer alocado; tira a espera pelo lock **e** a alocação da 1ª escrita | GB2: `kexp=0` x `kexp=2`, mesma matriz do GB1 | não |
| H-ctrl teclado/D6 | `ctrl=off` x `thread` x `laco` | já é ablação na fase 1 (G1) | G1 | sim |
| H-FJ fork-join | `threads 1` x `threads 2` | já é ablação na fase 1 (G3: `n2`/`n4` x `n2t`/`n4t`) | G3 | sim |
| H-DSP picos NAM/IR | `aquece_dsp=5` (rig) e "sem NAM/IR" | 5 s de laço antes de medir (caches, páginas, NAM/IR aquecidos); e o `v0` do G3 é o plano sem NAM/IR | GA5: `aquece_dsp` 0 x 5 em 2 e 4 cadeias, bloco 6 e 64; G3 para o "sem NAM/IR" | sim |
| Instrumentação | `instr=0\|1\|2` | já é ablação na fase 1 (G7) | G7 | sim |
| HT1 núcleo 3 | **sem variante**: só registrar (`vivo_nucleo_por_s`, `vigia_nucleos`) | afinidade e escalonador não mudam | G6 | sim |
| **Melhor caso** (teto) | `ctrl=off` + `kexp=3` (q_probe off **e** fila SPSC) + `aquece=1` | tudo removido junto | GB3: B (base) x T1 (tudo removido, `instr=1`) x T0 (tudo removido, `instr=0`), v0/2/4 cadeias, bloco 6 | não |

### Variantes de kernel (EXPERIMENTAIS): diffs mínimos
Tudo atrás da feature de Cargo `exp_ablacao` (**nunca** no kernel padrão; o kernel padrão não compila nenhuma destas linhas). O pacote do boot 4 a liga por `sdcard/planos/bloqueio4.features.txt`, lido pelo `sd-stage.ps1 -Plano bloqueio4` (aviso "KERNEL EXPERIMENTAL" no console; sem o arquivo nada muda). Interruptores em tempo de execução, zerados no boot e ao fim de cada rodada (`kexp=0`).
| Arquivo | Linhas (do diff) | O que faz | Risco | Como reverter |
|---|---|---|---|---|
| `Cargo.toml` | +1 (linha 10) | declara `exp_ablacao = []` | nenhum | apagar a linha |
| `src/drivers/mod.rs` | +2 (21-22) | `#[cfg(feature)] pub mod pcm_spsc;` | nenhum | apagar |
| `src/drivers/pcm_spsc.rs` (novo, 55 linhas) | arquivo novo | fila SPSC: `write`, `take`, `fill`, `reset`, memória estática, índices monotônicos (Release/Acquire) | uma fila SPSC só vale com **um** produtor (o `audio_write` do rig) e **um** consumidor (thread de áudio); outro programa escrevendo áudio ao mesmo tempo quebraria a hipótese | apagar o arquivo |
| `src/drivers/usb_audio.rs` | +85: `q_probe` (+4, ~759), `pcm_write` (+6, ~956), bloco de estáticas/`exp_set`/`exp_selftest`/`exp_text` (~978-1035), `pcm_take` (+9, ~1045), `pcm_frames` (+4), `pcm_free` (+4) | `q_probe` com retorno antecipado; cada função PCM desvia para a SPSC quando o interruptor está ligado | trocar a fila com o fluxo andando perde o que está na fila antiga: o `kexp` só muda **entre rodadas** (o rig parado) e `exp_set` esvazia as duas filas | `git revert` do commit ou não compilar a feature |
| `src/syscall.rs` | +19: ops 40 (`exp_set`) e 41 (`exp_selftest`) na `SYS_AUDIO_SOAK` (~171-181) e `SYS_AUDIO_INFO` com a linha `exp_ablacao` (~345) | liga/desliga as variantes e mostra o estado; o `SYS_AUDIO_INFO` original continua, só com `#[cfg(not(feature))]` | nenhum no padrão | idem |
| `scripts/sd-stage.ps1` | +12 | lê `sdcard\planos\<plano>.features.txt` e passa `-Features` ao `build.ps1` | altera um script compartilhado, mas só age se o arquivo existir (só o `bloqueio4`) | apagar o bloco `$featHash` |
Escalonador, afinidade e driver USB (xHCI) **não** foram tocados; `q_probe` está em `usb_audio.rs` (o arquivo de áudio), mas só ganhou o retorno antecipado atrás da feature.

### Hipóteses de ablação e critério
| H | Enunciado | Sustenta | Refuta | Teste |
|---|---|---|---|---|
| HA-K1 | A alocação da 1ª escrita causa o pico/perda do início | 1ª `audio_write` sem aquecimento ≥ 10× a P99 das demais e com aquecimento dentro de P99,9 | igual com e sem | GA1/GB0 x G4/G3 (N = 2 x 2) |
| HA-K2 | A sonda `q_probe` custa prazo | maior intervalo, tardios ou P99,9 de `audio_write` menores com `kexp=1` em ≥ 2 de 3 repetições, em ≥ 2 das 3 condições | iguais | GB1 |
| HA-PCM | A espera pelo lock do PCM causa tardios | idem com `kexp=2`; o excesso da `audio_write` (`vivo_escrita_espera`) cai | iguais ou pior | GB2 |
| HA-teto | Removido tudo, o laço fica dentro do orçamento | T1/T0 sem blocos tardios, perdas nem underruns | tardios persistem com tudo removido (a causa está em outro lugar: DSP, núcleo 3, USB) | GB3 |
"Melhora" = diferença mediana pareada maior que 2× a dispersão entre as repetições do mesmo braço; o relatório diz N e deixa "inconclusivo" quando não passa.
**O que a fase 2 decide:** quais bloqueios valem uma solução definitiva (a variante melhora o laço), quais ficam só documentados (sem efeito) e se o teto sem bloqueios já cumpre o orçamento; se **persistirem** tardios no melhor caso, o problema não está nos bloqueios removidos.

## Achado do boot 1 (#0276) e a guarda do núcleo 2 (2026-12-14)
No boot 1, o laço do rig travou em 43 das 54 rodadas em que ficou no **núcleo 3** (0 de 40 no núcleo 2). Hipótese H1 (do código, não provada no Pi): o rig chama `rt(true)` e só depois `audio_latency`; se cai no núcleo 3, a thread de áudio se fixa ali e desliga o tick, e a marca `leaving[3]` do rig nunca é limpa (nenhum `switch` novo no núcleo 3), então nenhum outro núcleo o escolhe. Corrigir o escalonador não é escopo do rig; a decisão é do usuário.
Mudanças só no rig (sem escalonador, afinidade nem kernel):
| Argumento do `rig vivo` | O que faz | Onde aparece |
|---|---|---|
| `nucleo=guarda` | repete `rt(false)`/`rt(true)` até cair no núcleo 2 (máx. 40 tentativas) **antes** de ligar a baixa latência | `INFO vivo_guarda` (tentativas, núcleo visto a cada uma) e `vivo_guarda_nucleo2` (falha se esgotou) |
| `nucleo=livre` | o de sempre, sem guarda (reproduz o achado) | idem |
| `ordem=lat_antes` | variante guardada para o caso de precisar: `audio_latency` antes de `rt(true)` (não usada no GH1) | idem |
`r.sh` passa `nucleo=guarda` em TODAS as rodadas (exceto quando o grupo pede `nucleo=livre`). O boot 1 (#0276) rodou sem guarda: só vale nas rodadas de núcleo 2; se for repetir, já sai com guarda.
**Correção do escalonador (autorizada pelo usuário em 2026-12-14, só esta): `src/task/mod.rs`, +14 linhas.** `kpin_audio(true)` (a thread de áudio se fixando no núcleo 3) agora, ao voltar do `svc` (já rodando no núcleo 3, na pilha dela), chama `libera_leaving_deste_core()`: `leaving[núcleo] = MAX` sob a trava do escalonador. Sem isso, a thread que estava no núcleo 3 (o rig) ficava em `leaving[3]` para sempre, porque o `tick_off` impede um `switch` novo ali. Afinidade, política de escolha e USB não mudaram; reverter = apagar essas 14 linhas.
**Prova no QEMU** (kernel com aparelho de áudio falso `rigk_fake`; `scripts/qemu-nucleo3-test.ps1`, rig sem guarda): kernel **sem** a correção, 3 rodadas: 2 travaram (`vivo_travou`, local 10, o mesmo do Pi) e 1 passou (núcleo 2). Kernel **com** a correção, 20 rodadas: 10 caíram no núcleo 3, 0 travadas, 20 de 20 terminaram; as do núcleo 2 inalteradas (9 de 20 ficaram no núcleo 2). O rig que cai no núcleo 3 migra para outro núcleo no 1º segundo (no QEMU, para 0, 1 ou 2).
**Atenção (hipótese):** pela política atual (`pin_live`: com o núcleo 3 exclusivo da thread de áudio, o resto roda em qualquer núcleo de 0 a 2), o rig que migra pode acabar nos núcleos 0 ou 1, não no 2, junto com as threads do sistema. Isso é a política, não a correção. Por isso as rodadas dos grupos de medida usam a guarda (núcleo 2), e o GH1 compara as duas.
Grupo **GH1** (primeiro do boot 2, kernel CORRIGIDO): v0, 48 kHz, bloco 6, 20 s por rodada, **N = 20 por condição**, ordem alternada: `nucleo=livre` (o mesmo rig do #0276, sem guarda: **a rodada decisiva**) e `nucleo=guarda`. Sustenta H1: `livre` com 0 travadas, mesmo nas rodadas em que o laço começou no núcleo 3 (no #0276: 43 de 54). Refuta H1: `livre` travar no núcleo 3. Anotar também em que núcleo o laço termina (`vivo_nucleo_por_s`) e comparar custo e tardios entre `livre` e `guarda`. Duração ~23 min.
**QEMU (guarda):** só prova o mecanismo (`rig guarda n=10` termina; o QEMU sincroniza os ticks e o 3 ganha sempre). A convergência só se vê no Pi.

## 0. Funil (as 4 perguntas)
| Pergunta | Resposta |
|---|---|
| Afeta IO → cadeia → IO? | Sim: todos os itens estão no caminho `capture::read` → cadeia → `audio_write` ou no núcleo onde esse laço roda. |
| É controlável por projeto? | Sim: laço, controle, fork-join e carga de DSP são do rig. PCM spinlock, `q_probe` e núcleo 3 são do kernel: só **medimos**; qualquer mudança é decisão futura. |
| Benefício medido? | Cada decisão da seção 5 tem critério numérico (seção 4). Sem efeito medido, o bloqueio fica documentado e **não** é removido. |
| Custo? | ~3 h 15 min de Pi (2 boots) + 5 mudanças pequenas só no rig (seção 6). Sem instrumento externo. |

## 1. O que medir
| # | Métrica (nome no resultado) | Já existe? | Onde |
|---|---|---|---|
| M1 | `vivo_syscalls_dist`: `audio_write` por bloco (inclui spinlock do PCM) e `capture::read` por chamada: média, P99, P99,9, máx, N, em µs | sim (`b8910ff`) | `rig vivo` |
| M2 | Laço: maior intervalo (`vivo_gap_audio`), voltas >700 µs (`laco_voltas_longas`), custo por bloco (`vivo_custo_dist`), blocos tardios/violações de prazo | sim | `rig vivo` |
| M3 | Perdas de entrada/saída, erros USB, underruns (`vivo_sem_perdas`), acúmulo de entrada | sim | `rig vivo` |
| M4 | Núcleo do laço **por segundo** e em 3 pontos (antes de `rt(true)`, depois, fim da rodada): `ulib::cpu()`; máscara `vivo_nucleos` já existe mas só amostra no vigia | parcial → mudança C2 | `rig vivo` |
| M5 | K1: duração da **1ª** `audio_write` da rodada (aloca ~150 KiB, 19 200 i32, dentro do spinlock) separada das demais; também a 1ª após reabrir o fluxo | não → C3 | `rig vivo` |
| M6 | K2: custo de `q_probe` (7 operações atômicas por volta do xHCI). Sem mexer no kernel: microbench no usuário, `rig atomicos`: 7 RMW atômicos (fetch_min/max/add) numa linha de cache, (a) sozinha, (b) disputada por uma thread em outro núcleo lendo/escrevendo a mesma linha (imita o núcleo 3). Resultado = ordem de grandeza em ns, comparada a 125 µs | não → C4 | novo |
| M7 | Trava `vivo_travou`: fase, "local" (10 ler captura … 22) e núcleo a cada 1 s, com hh:mm:ss e uptime | parcial → C2 | `rig vivo` |
| M8 | Controle (teclado + D6): custo e núcleo da thread de controle e o efeito dele no laço (`ctrl=off|thread|laco`, ver C1) | não → C1 | `rig vivo` |

Cada linha de log começa com `hh:mm:ss` (uptime do Pi) e a tela do Pi mostra só `n/N descrição` + resultado final + erros; o resto vai para arquivo.

## 2. Condições A/B pareadas
Regras comuns: mesma abertura do fluxo e mesmo boot dentro de um par (`assentar=off`, sem reabrir); ordem alternada por repetição (`ab` rep ímpar, `ba` rep par; o 2º boot inverte); **3 repetições** por condição; 60 s por rodada (+15 s de abertura/fechamento = 75 s); **limite por linha ≥ 4× o esperado** (esperado = rodadas × 75 s); registrar xHCI/porta (Quantum = usb0 porta 2, posição 3; ver mapa físico) e o pacote (#). **Pasta por condição** (corrige o bug do `draw_ab`: as duas linhas `draw_ab 6` e `draw_ab 64` dividiam o mesmo `$1`, o 2º bloco movia a sessão para `.ant` e `resultado.txt` era sobrescrito; agora `$1/<grupo>/<cond>-r<n>/`, `ck pasta_nova` (`test ! -d`) antes de cada rodada e um `resultado.txt` por pasta).

| Grupo | Fatores (variando só o que está na coluna "A/B") | A/B | Rodadas | Tempo est. |
|---|---|---|---|---|
| **G0 Piso** | cadeia vazia, 48 kHz, bloco 6 e 64, `ctrl=thread` | só piso reproduzível (referência para todos) | 2 blocos × 3 reps = 6 | 8 min |
| **G1 Controle** (teclado/D6) | cadeia vazia; `ctrl=off` × `thread` (o rig enxuto) × `laco` (reproduz o comportamento antigo: `try_getchar`+`deck.tick` por volta, só neste teste); pares (48k,6), (48k,64), (96k,32), (192k,64) | efeito do bloqueio do teclado/D6 | 4 × 3 × 3 = 36 | 45 min |
| **G2 Taxa × bloco** | cadeia vazia, `ctrl=thread`; 48/96/192 kHz × bloco 6/32/64 (9 combinações) | não é A/B de bloqueio: dá a base de K1/K2/PCM por taxa | 9 × 3 = 27 | 34 min |
| **G3 Carga de DSP** | 48 kHz (NAM/IR só rodam a 48 kHz); bloco 6 e 64; 0 (vazia) / 1 / 2 / 4 cadeias NAM A2 Full + IR (modelos do usuário no cartão, nada no repo; 2 e 4 em `ramo` paralelo); `threads 1` × `threads 2` (fork-join) só com 2 e 4 cadeias (com 0/1 o `threads 2` é ignorado pelo rig) | picos de NAM/IR e fork-join como bloqueio | 2 blocos × 6 configurações × 3 = 36 | 46 min |
| **G4 K1** | a 1ª `audio_write` **do boot** aloca o buffer PCM (o kernel só aloca se estiver vazio): só dá para ver **1 vez por boot** (N=1 por boot, N=2 no plano). Por isso o G4 é a **1ª sessão do boot 1** (`primeira-b6`, 10 s) e depois 24 aberturas do fluxo (`rig taxa` 96→192→48 ×4, bloco 6 e 64) para ver que as escritas após reabrir **não** pagam a alocação; lê M5. No boot 2 a 1ª rodada (agora do GH1, depois do G3) também registra a 1ª escrita desse boot. | custo da alocação de 150 KiB sob o spinlock | 1 + 24 curtas (10 s e 8 s) | 12 min |
| **G5 K2** | `rig atomicos` 3 × 10 s (a) sozinha, (b) disputada; e `rig vivo` do G0 com a mesma leitura de M1 | ordem de grandeza de `q_probe` | 3 + 0 extra | 2 min |
| **G6 Trava** | passa-direto, bloco 6 e 64, 48 kHz, **30 s por rodada** (a trava aparece na abertura do laço, não no fim; o vigia dispara em 38 s); par A: intervalo de 1 s antes da rodada, par B: 10 s (HT2); 12 rodadas por intervalo e bloco; núcleo antes/depois de `rt(true)` e por segundo | investigação do `vivo_travou` (núcleo 3?) | 2 × 2 × 12 = 48 curtas | 44 min |

Total esperado (somando rodadas × (segundos + abertura), calculado pelo gerador): **boot 1 = 103 min** (G4, G0, G5, G1, G2, ordem `ab`) e **boot 2 = 112 min** (G3, G7, G6, ordem `ba`) = **3 h 35 min** (com o G7 novo, a estimativa volta para perto dos 3 h 40 min aprovados; o G3 não repete `threads 2` onde ele não tem efeito e o G6 usa rodadas de 30 s). O limite de cada linha do plano é 4× o esperado. Se o usuário preferir cortar: G2 e metade de G6 saem e restam ~2 h 15 min (o que fica sem medida está marcado no resultado, não omitido).

## 3. Hipóteses (dado medido é dado; isto é interpretação)
| H | Enunciado | Sustenta | Refutaria | Teste |
|---|---|---|---|---|
| H-K1 | A 1ª `audio_write` (alocação de 150 KiB sob o spinlock) é um pico fora do normal | 1ª escrita ≥ 10× a P99 das demais em ≥ 10 das 12 aberturas e perda/underrun no mesmo bloco | 1ª escrita dentro de P99,9 das demais | G4 (M5) |
| H-K2 | `q_probe` custa < 1 µs por volta e não afeta o prazo de 125 µs | microbench (b) ≤ 1 µs (7 RMW) e G0 sem diferença | (b) ≥ 5 µs ou diferença do máx em G0 | G5 (M6) |
| H-PCM | O spinlock do PCM faz o rig esperar de forma que apareça no P99,9 de `audio_write` | `audio_write` P99,9 ≥ 20 µs com o bloco 6 (n ≥ 100 000) ou correlação com perda | P99,9 dentro de 5 µs e sem perdas | G0/G2 (M1) |
| H-ctrl | Teclado/D6 no laço atrapalham; na thread de controle não | `laco` com máx/P99,9/voltas longas piores que `off` e `thread` ≈ `off` (3 de 4 pares) | `laco` ≈ `off` (então a retirada do laço foi neutra, só custa o código) | G1 (M2, M8) |
| H-ctrl2 | A thread de controle (não-RT, núcleos 0–2) divide o núcleo 2 com o laço e causa picos | `thread` pior que `off` e voltas longas coincidem com o núcleo 2 | `thread` ≈ `off` | G1 |
| H-DSP | Picos de NAM/IR (tardios) superam o prazo antes de qualquer bloqueio de syscall | tardios crescem com nº de cadeias; `audio_write` igual entre 0 e 4 cadeias | tardios iguais; `audio_write` cresce | G3 |
| H-FJ | `threads 2` (fork-join) adiciona espera ativa que piora o P99,9 em blocos pequenos | `threads 2` pior que `threads 1` com 2/4 cadeias no bloco 6, ou as 2 threads no mesmo núcleo | igual ou melhor | G3 |
| HT1 | A trava é o laço cair no núcleo 3, que a thread de áudio ocupa (17–18 voltas em 68 s observadas) | núcleo 3 no início/depois de `rt(true)` em todas as rodadas travadas e nunca nas boas | travadas com o laço fora do 3 | G6 (M4, M7) |
| HT2 | A trava depende de a rodada começar antes de o aparelho/fluxo da anterior ser liberado | taxa de trava maior com 1 s que com 10 s (Fisher, 12 + 12) | mesma taxa | G6 |

## 4. Critério de pronto
1. Todas as rodadas dos grupos aprovados com `FIM-TESTE`, `hh:mm:ss`, N e configuração em cada tabela; cada pasta de condição única (`ck pasta_nova`).
2. Rodada sem as métricas M1–M3 = rodada **inválida** e repetida uma vez; segunda falha fica listada como falha (não sumida).
3. Relatório gerado na colheita, pela pasta datada (nunca "ultimo"): por condição média, P99, P99,9, máx, N de M1/M2; pares A/B com a diferença e o intervalo (mediana das 3 reps); cada hipótese com o veredicto "sustenta / refuta / inconclusivo (N)".
4. Limites de tempo ≥ 4× o esperado, e o tempo real vai no resultado.

## 5. O que o resultado decide
| Resultado | Decisão (do usuário) |
|---|---|
| H-ctrl sustenta | manter a thread de controle (já feita); considerar remover D6/teclado enquanto roda |
| H-ctrl refuta | manter (custo zero de reverter) e fechar o item; sem pressa em otimizar |
| H-ctrl2 sustenta | opção: controle dorme mais (40–100 ms) ou só acorda por evento; afinidade fica como está |
| H-K1 sustenta | **proposta** (não implementada): aquecer a alocação antes do 1º bloco (pré-escrita de silêncio fora do laço) no rig, ou aloca fora do spinlock (kernel, decisão sua) |
| H-PCM sustenta | **proposta**: fila SPSC sem lock (opção B da MEMORIA_RIG 10.8); só com o seu OK |
| H-K2 sustenta | documentar e manter; refuta: pedir interruptor da sonda ao kernel (decisão sua) |
| H-DSP/H-FJ sustentam | tardios por DSP não são bloqueio: vão para o plano de DSP; fork-join deixa de ser recomendado em bloco 6 |
| HT1 sustenta | levar a investigação ao dono do escalonador com os dados de G6; no rig não há como fixar o núcleo sem mexer na afinidade (fora de escopo) |
| tudo refutado | remover os bloqueios restantes é desnecessário: fica documentado, nada mais é mudado |

## 6. Mudanças só no rig (a fazer **depois** da aprovação, ainda sem montar)
| # | Mudança | Arquivo |
|---|---|---|
| C1 | `ctrl=off|thread|laco` em `rig vivo` e `rig memlaco` (**padrão `off`**, para não mudar o que os outros planos já fazem; os roteiros do bloqueio passam `ctrl=` explicitamente; `laco` só no teste, reproduz o antigo) | `rig.rs` |
| C2 | amostra `ulib::cpu()` por segundo e em 3 pontos; log com hh:mm:ss/uptime; novos códigos de "local" (os de MIDI/tela, 20/21, saem) | `rig.rs` |
| C3 | `primeira_escrita_us` e `escrita_apos_reabrir_us` (M5) | `rig.rs` |
| C4 | `rig atomicos` (M6, microbench no usuário) | `rig.rs` |
| C5 | plano `bloqueio.txt` (lista < 1024 B), `teste.sh`/`um.sh` com pasta por condição, `scripts\qemu-bloqueio-test.ps1` (QEMU: sintaxe e 5 s por rodada) | `sdcard/` e `scripts/` |
Sem mudança no kernel, driver, escalonador, afinidade ou resampler; `rigpkg` e `cadeia` ficam como estão.

## 6.1 Implementado (2026-12-14, branch `claude/rig-minimo`)
| Item | Onde |
|---|---|
| C1 `ctrl=`; C2 `vivo_nucleo_por_s` (antes/depois de `rt(true)`, fim e por segundo) e `vigia_nucleos` no `vivo_travou`; C3 `vivo_primeira_escrita` (8 primeiras `audio_write`); C4 `rig atomicos` | `user/src/bin/rig.rs` |
| Sessões `bloq_g0`..`bloq_g6`, `r.sh` compartilhado (pasta nova por rodada, `ckeq pasta_nova_*`), pacotes `v0 n1 n2 n2t n4 n4t` | `sdcard/files/testes/bloq_g*/`, `sdcard/files/testes/bloqueio/` (gerados por `scripts/gen-bloqueio.py`) |
| Planos `bloqueio` (boot 1) e `bloqueio2` (boot 2) | `sdcard/planos/bloqueio.txt`, `bloqueio2.txt` (< 1024 B) |
| Testes: `cargo test` do `rigpkg` (pacotes), `scripts/check-bloqueio.py` (plano, limites, ids únicos, ordem alternada), `scripts/qemu-bloqueio-test.ps1` (encanamento + `ctrl=` + atômicos) | `rigpkg/tests/rigpkg.rs`, `scripts/` |
Cada rodada grava `/dados/testes/bloq_gN/<id>/resultado.txt`; o resumo da sessão traz as linhas `INFO <id>-custo/-syscalls/-gap/-voltas/-nucleos/-ctrl/-primeira/-perdas/-acumulo/-threads` (e `-travou` se o vigia disparou), todas com `hh:mm:ss`/`date`.

## 6.2 Exigências do usuário (2026-12-14, 12:0x) e o que cada uma exige de código
Ordem de suspeitas do usuário (é **ordem de investigação, não resultado**): 1 `audio_write` (lock; separar a inicialização de 150 KiB da contenção recorrente: aquecer a 1ª escrita pode resolver só a 1ª), 2 núcleo 3, 3 fork-join, 4 picos do DSP, 5 teclado/D6, 6 `q_probe`. Não se propõe restringir as threads ao núcleo 2 de forma permanente sem entender a causa no núcleo 3; fila SPSC sem lock só como proposta depois de medir contenção **recorrente** e se a topologia produtor/consumidor permitir. Princípio: a thread de áudio sem alocação, disco, espera indeterminada nem interface gráfica.

| # | Exigência | Dá para fazer só pelo lado do usuário? | O que foi feito (código) | Linha de resultado |
|---|---|---|---|---|
| 1 | Separar a **espera pelo lock** do tempo **dentro da região crítica** | **Não separa.** `audio_write` é uma syscall só; do lado do usuário só se vê o total. Dá para separar o **piso** (chamada + cópia, sem espera: menor valor visto) do **excesso** sobre o piso (espera pelo lock, interrupção, preempção: não se distinguem entre si). Também separa a **1ª escrita do boot** (alocação) das recorrentes e dá a **fase** do excesso no tick de 10 ms. | `Fase.w_floor`, `hist_wx` (histograma do excesso), contadores >2/5/20/100 µs, faixa do tick | `vivo_escrita_espera`, `vivo_primeira_escrita` |
| 2 | Tempo **efetivo** x **decorrido** | **Em parte.** O kernel não exporta tempo de CPU por thread, então só há relógio de parede. O efetivo é **estimado** pela mediana de cada operação (N × mediana) e o decorrido é a soma medida; a diferença é tempo sem trabalho proporcional. Também: blocos **processados** x **entregues por inteiro** (escritas parciais, perdas), e leituras da captura acima de 10 µs (a thread ficou fora da CPU). | `acima()` em `instr_linhas`, `hic_*` | `vivo_efetivo_decorrido`, `vivo_escrita_espera` (leituras >10 µs) |
| 3 | **Fase** dos picos | **Sim**, com limite: a fase em relação ao **microquadro USB** exata precisaria do slot do kernel; o que existe é `n % 6` da última leitura (posição no pacote de 6 quadros) e o índice do bloco módulo K = 3, 6, 8, 16, 32, 64, 128 (periodicidade do DSP: partições da IR, rebase do NAM). Mais: faixa no tick de 10 ms do escalonador, faixa na volta de 0,5 ms e histograma do intervalo entre picos. Pico = custo > 4× a média móvel (mínimo 5 µs). | `Fase.pico_*`, `KS` | `vivo_picos` |
| 4 | Interferência da **própria instrumentação** | **Sim.** Níveis `instr=0` (mínima), `1` (padrão, a de sempre), `2` (completa); custo do contador medido pelo próprio rig (100 000 leituras) e leituras por rodada estimadas; **G7**: rodadas pareadas 0 x 1 x 2 (cadeia vazia e 2 cadeias NAM+IR, bloco 6) comparando as métricas **de fora** (`vivo_gap_audio` do kernel, perdas, underruns, acúmulo, voltas >700 µs), que não dependem da instrumentação do rig. | `INSTR`, `calibra_ticks`, G7 | `vivo_instr`, G7 |

**Opção de kernel para o item 1 (NÃO implementada; só se a medida simples deixar o problema sem explicação):** 3 leituras do contador em `pcm_write`/`pcm_take` (antes do lock, depois de adquirir, depois de liberar), acumuladas em atomics lidos por `audio_info`. Custo: 3 leituras (dezenas de ns) + 3 gravações relaxadas por chamada. Risco: acrescenta tempo dentro da própria região crítica que se quer medir, e mexe no kernel (fora do escopo atual). Decisão do usuário.
**Opção de kernel para o item 2 (NÃO implementada):** contador de CPU por thread (ticks acumulados quando a thread está no núcleo) no escalonador. Risco: escalonador (fora do escopo).

### Hipóteses acrescentadas
| H | Enunciado | Sustenta | Refutaria | Teste |
|---|---|---|---|---|
| H-fase10 | Os picos do custo coincidem com o tick de 10 ms do escalonador (preempção/IRQ) | ≥ 40% dos picos numa faixa do tick que tem ≤ 10% dos blocos (16 faixas, N ≥ 100 picos) | picos espalhados como os blocos | G0/G3 (`vivo_picos`) |
| H-ciclo | Os picos se repetem num ciclo de blocos (partição da IR, rebase do NAM, microquadro) | para algum K, um bin com ≥ 3× a fração uniforme e o mesmo bin em 3 repetições | todos os bins ≈ uniformes ou bin diferente a cada repetição | G3 (cadeias NAM+IR) |
| H-espera | O custo médio baixo com tardios altos vem de **tempo decorrido sem trabalho** (espera/preempção), não de custo de processamento | `acima da mediana` ≥ 30% do decorrido com a mediana ≪ orçamento, e excesso da escrita/leitura coincide em fase com os picos | acima da mediana < 5% e picos sem fase | G0..G3 (`vivo_efetivo_decorrido`) |
| H-instr | A instrumentação completa muda o laço | `vivo_gap_audio`, perdas ou voltas >700 µs piores em `instr=2` que em `instr=0` em ≥ 2 das 3 repetições | iguais | G7 |

### Sobre os números do #0257 citados (FS4X1 a 96 kHz, custo médio 46,4 µs, tardios 0,97%; a 192 kHz, 47,0 µs, 4,81%)
**Não conferi na fonte**: nesta árvore não há `historico\HISTORICO.md` nem a pasta do #0257 em `out\testes` que eu consiga identificar (varri `20261210-*` a `20261212-*` atrás de `FS4X1` com esses valores e não achei a linha). Ficam aqui como **citação da gestora, não verificada**; o G3 e o relatório novo (`vivo_efetivo_decorrido`) são o teste para essa pergunta, mas com cadeias NAM+IR a 48 kHz, não FS4X1 a 96/192 kHz.

## 7. Limites do que este plano prova
Mede o efeito sobre o laço **neste Pi, com esta Quantum**; não mede a causa dentro do kernel (K1–K3 só pelo efeito); QEMU só valida sintaxe e custo relativo. Teclado/D6 reais só existem no Pi.

## 8. Boot 5 (#0280 colhido): GH2, H1 x H2 da perda de entrada do b6 (2026-12-15, aprovado pelo usuario)
**Dado (colhido `20261214-175137`, b6 = 125 us)**: com o laco no nucleo 3 depois de `rt(true)` houve perda de entrada em 48 de 51 rodadas; com o laco no nucleo 2, em 5 de 49 (4 delas com o mesmo degrau nos primeiros 4 a 33 ms; 1 so aos 47 s). Nas 48 o padrao e um evento unico no inicio: uma volta longa do laco (2,4 a 6,5 ms sem ler a captura) 6 a 46 ms depois do inicio, o acumulo sobe a 8000 us (a fila toda: 64 blocos x 125 us) e a fila de entrada transborda; depois o laco sai do nucleo 3 e o resto da rodada (20 a 60 s) fica limpo. Em b64 nao houve perda de entrada (0 de 42). O rotulo "acumulo >= 1 bloco" NAO compara b6 com b64 (o bloco vale 125 us em b6 e 1333 us em b64).

**Hipoteses.** H1: a thread de audio USB, ao se fixar no nucleo 3, tira o laco dali (ou disputa o nucleo com ele) nos primeiros ms, e a parada e a troca de nucleo. H2: o laco perde o prazo dos primeiros blocos por atraso de inicio, qualquer que seja o nucleo.

**Teste GH2** (so o rig; escalonador, afinidade e USB intactos; kernel padrao com a correcao `leaving[core]`): sessoes `bloq_gh2` (repeticoes 1 a 10) e `bloq_gh2b` (11 a 20; duas sessoes porque o script do sh tem teto de 12 288 B), plano `bloqueio5` (611 B, limite 4200 s por sessao = 4x os 17,5 min esperados; boot esperado 35 min). Rodada: v0, 48 kHz, bloco 6, ctrl=thread, 20 s, instr=2. Tres bracos, N = 20 cada, a ordem dos bracos gira a cada repeticao:

| Braco | Argumentos do `rig vivo` | O que isola |
|---|---|---|
| A | padrao (`rt(true)` e depois `audio_latency`), `nucleo=livre` | referencia: o laco nasce no nucleo 2 ou 3 (~50/50) |
| B | `ordem=lat_antes`, `nucleo=livre` | a thread de audio ja esta fixada no nucleo 3 quando o laco sobe: o laco nao nasce no nucleo 3 |
| C | padrao com `nucleo=guarda` | guarda do nucleo 2 (no #0280 caiu no 3 em 10 de 20) |

**Medicao nova (rig, em toda rodada)**: `vivo_log100ms` no `resultado.txt` de cada rodada: voltas do laco nos primeiros 100 ms; entram so as voltas em que algo muda (nucleo, volta > 300 us, maior acumulo, perda de entrada); cada entrada e `us desde o inicio:nucleo:volta us:maior acumulo us:perdas de entrada` (ate 48), mais o numero de voltas e de trocas de nucleo. Custo: uma leitura do nucleo por volta so nos 100 ms iniciais.

**Criterios (sustenta / refutaria):**
| Resultado | Sustenta | Refutaria |
|---|---|---|
| B com perda de entrada em <= 2 de 20 rodadas e A com >= 15 de 20 (A no nucleo 3 depois de `rt(true)`: contar so as rodadas em que caiu no 3) | H1 | H2 |
| B com perda em >= 10 de 20 rodadas, com degrau nos primeiros 60 ms | H2 | H1 |
| Em A, a volta longa seguida de troca de nucleo 3 -> x em >= 90% das rodadas com perda | H1 | H2 (parada sem troca de nucleo) |
| Em A e B, perda sem volta longa do laco no `vivo_log100ms` | nenhuma das duas: investigar a fila de entrada | H1 e H2 |
Se B ficar entre 3 e 9 de 20, nao decide: so se registra o numero, e o log de 100 ms diz de qual das duas e cada rodada. Cada rodada e contada pelo nucleo visto no log (e em `vivo_nucleo_por_s`), nao pelo braco.

**Prova em QEMU (sem Pi)**: so o encanamento e o formato do log (`qemu-bloqueio-test.ps1` com gh2 e gh2b; `qemu-nucleo3-test.ps1 -Mais "nucleo=livre ordem=lat_antes"`). Os numeros do QEMU nao dizem nada sobre o Pi.

## 9. GH2 colhido (#0285, `out\testes\20261215-090232`) e o proximo teste, GH3 (2026-12-15)
**Dados (60 rodadas, b6, 48 kHz, v0, 20 s):** perda de entrada em 24 de 60 (A 9/20, B 6/20, C 9/20). Rodadas que comecaram no nucleo 3 (1a entrada do log): A 10/20, B 5/20, C 11/20; com perda quando comecam no 3: A 9/10, B 5/5, C 9/11 (23/26); fora do 3: 1/34 (B-r20: volta de 45,6 ms sem troca de nucleo, 7152 perdas). Troca de nucleo 3 -> x no log em 22 de 24 rodadas com perda (as 2 sem: B-r20, e C-r20 cuja troca veio depois dos ~24 ms que o log de 48 entradas cobria); em 2 de 36 sem perda (A-r10, C-r13). Perdas tipicas (21 rodadas): 96 a 1272 quadros (mediana 372); 3 rodadas grandes (7152, 16383, 28508) sao outra coisa: voltas de ~45,5 ms (A-r13 e A-r17 no meio da rodada, B-r20 desde o inicio). Kernel: `maior intervalo entre voltas` da thread de audio USB <= 68 us em 59 de 60 rodadas (C-r14: 8701 us).
**Criterios da secao 8, literalmente:** (1) B com perda em 6 de 20 (nao <= 2) e A com 9 de 20 (nao >= 15; so nas rodadas que cairam no 3: 9 de 10): linha 1 NAO atendida; (2) B nao tem >= 10: linha 2 NAO atendida; B ficou entre 3 e 9: classificada pelo log: as 5 rodadas de B que comecaram no 3 perderam (5/5, todas com troca 3 -> x) e das 15 que nao comecaram no 3 so B-r20 perdeu (45,6 ms); (3) em A, troca 3 -> x em 9 de 9 rodadas com perda (100%); com volta longa coincidente (<= 3 ms da troca) 7 de 9 (78%) com limiar 700 us (o do `laco_voltas_longas`) ou 1 ms, e 4 de 9 (44%) com limiar 2 ms: o criterio de >= 90% com "volta longa" NAO e atendido; so a troca sozinha o atende. O plano nao fixou o limiar de "volta longa": fica registrado que o resultado depende dele.
**Dado que muda a leitura (corrijo o que eu disse antes, que a volta longa causava a perda):** nas 20 rodadas com perda e troca coincidente, o acumulo de entrada (>= 8000 us, a fila cheia, mais 96 a 552 quadros perdidos = >= 10 ms) e maior que o excesso da volta longa (volta menos 500 us normais: 0,66 a 6,2 ms). A volta longa sozinha nao explica o acumulo; a captura chegou em rajada. Em A-r5 as voltas sao consecutivas (5511 us, 6012 us, 7176 us): o laco nao ficou 8 ms sem ler.
**Hipoteses.** H3 (colocacao): o laco nasce no nucleo 3 por acaso da politica de colocacao (cerca de 43% das 60 rodadas) e `ordem=lat_antes` so muda a chance (B 5/20 contra A 10/20 e C 11/20; com N=20 isso nao e significativo, p ~ 0,2). H5 (rajada de captura): na troca 3 -> x a captura chega em rajada (>= 10 ms de uma vez), por atraso de quem entrega a captura (thread de audio ou xHCI) ou por visao velha do anel na troca de nucleo; o laco nao e quem atrasou. H1 como foi escrita (disputa continua do nucleo) fica contra os dados: depois da troca o resto da rodada e limpo e a thread de audio nao tem intervalo > 5 ms. H2 como foi escrita (o laco perde o prazo dos primeiros blocos em qualquer nucleo) fica contra: 1 de 34 rodadas fora do 3 (e essa e a classe das voltas de 45 ms).
**Teste GH3** (so o rig; escalonador, afinidade e USB intactos; plano `bloqueio6`, 581 B, `bloq_gh3` + `bloq_gh3b`, 35 min, limite 4200 s por sessao): 3 bracos, N = 20 cada: A padrao/`nucleo=livre` (referencia), D `ordem=lat_antes` + `nucleo=fora3`, E padrao + `nucleo=fora3`. `nucleo=fora3` (rig): depois de ligar `rt` e a baixa latencia, se o laco esta no nucleo 3, repete `rt(false)`, 1 ms de sono, `rt(true)` ate sair do 3 (<= 40 tentativas); `vivo_guarda` registra tentativas e nucleo visto. Log de 100 ms agora cobre os 100 ms inteiros (so entram voltas com mudanca; limiar de volta 700 us; ate 96 entradas) e ganhou o campo `quadros lidos na volta` (normal ~24); `laco_voltas_longas` ganhou `[nucleo N]` em cada volta.
| Resultado | Sustenta | Refutaria |
|---|---|---|
| D e E (as rodadas em que o laco comecou a medir fora do 3): perda de entrada em <= 1 de N_fora3 (N_fora3 = rodadas de D e E cujo 1o nucleo do log != 3), e A com perda em >= 70% das que cairam no 3 | H3 (comecar no 3 e o que gera a perda) | H5 independente do nucleo de partida |
| Perda em >= 3 das rodadas de D+E que comecaram fora do 3, com a volta do nucleo e a rajada | - | H3 como causa unica |
| `nucleo=fora3` esgota as 40 tentativas (`vivo_guarda` = ESGOTOU) em >= metade das rodadas que cairam no 3 | o rig sozinho nao consegue sair do 3: o remedio exige escalonador | - |
| Em A com perda: na 1a volta apos a troca 3 -> x, `quadros lidos` >= 400 (>= 8 ms de captura numa leitura) em >= 90% | H5 (rajada) | - |
| Idem com `quadros lidos` normal (<= 100) e acumulo crescendo em varias voltas | - | H5; sobra a volta do laco |
Fora desses: registrar o numero; nao se conclui. As voltas de ~45,5 ms (3 de 60 no GH2) sao medidas a parte: `[nucleo N]` em `laco_voltas_longas` diz em que nucleo cada uma caiu.
