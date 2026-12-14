# Plano de medida: impacto das operações bloqueantes na thread de áudio (Pi real)

Status: **PLANO, nada montado, nada rodado**. O usuário aprova antes; só a gestora monta (`sd-stage`) e grava. Base: branch `claude/rig-minimo`
(commit `b8910ff`); dados anteriores: `docs/MEMORIA_RIG.md` seções 9 e 10 (colheita #0268). Kernel, driver, escalonador, afinidade e resampler **não mudam**.
Redigido em 2026-12-14 (hora do PC no relatório da gestora). Duração e custos abaixo são **estimativas**, não medidas.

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
| **G4 K1** | a 1ª `audio_write` **do boot** aloca o buffer PCM (o kernel só aloca se estiver vazio): só dá para ver **1 vez por boot** (N=1 por boot, N=2 no plano). Por isso o G4 é a **1ª sessão do boot 1** (`primeira-b6`, 10 s) e depois 24 aberturas do fluxo (`rig taxa` 96→192→48 ×4, bloco 6 e 64) para ver que as escritas após reabrir **não** pagam a alocação; lê M5. No boot 2 a 1ª rodada do G3 também registra a 1ª escrita desse boot. | custo da alocação de 150 KiB sob o spinlock | 1 + 24 curtas (10 s e 8 s) | 12 min |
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
