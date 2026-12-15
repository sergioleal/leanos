# Plano: isolamento dos núcleos (G1) e recuperação da baixa latência (G2)

Autoria: sessão do rig (branch `claude/rig-minimo`). Data: 2026-12-15. Decisão do usuário (2026-12-15): duas garantias, **G2 primeiro** (funciona mesmo se G1 falhar).
Texto de hipótese: dado medido é dado; interpretação = H com sustenta/refutaria. Nada aqui foi rodado no Pi nem montado em pacote.

## 0. Funil (as 4 perguntas)
| Pergunta | Resposta |
|---|---|
| Afeta IO → cadeia → IO? | Sim: o laço `capture::read` → cadeia → `audio_write` e o núcleo onde ele roda e onde roda a thread de áudio USB. |
| É controlável por projeto? | Sim. G2 é só do rig (fila de entrada). G1 é só colocação de núcleos no escalonador (exceção explícita do usuário, 2026-12-15: nada de afinidade do USB, tick nem drivers). |
| Benefício medido? | Medida de partida abaixo; cada passo tem critério numérico (seção 4). |
| Custo? | G2: ~40 linhas no rig. G1: 6 linhas em `eligible()` (patch `docs/patches/g1-isolamento-nucleos.diff`, não aplicado). Pi: 2 boots de ~35 min (seção 3). |

## 1. Medida de partida (GH2 / #0285, `out\testes\20261215-090232`, b6 = 125 µs, 48 kHz, 60 rodadas de 20 s; e G3/G6 do #0280, `20261214-175137`)
| Dado | Valor |
|---|---|
| Rodadas com perda de entrada | 24 de 60 (A 9/20, B 6/20, C 9/20) |
| Laço que começou no núcleo 3 | 26 de 60; perda em 23 dessas (88%); fora do 3: 1 de 34 (e é a classe de voltas de 45 ms) |
| Troca de núcleo 3 → x no log de 100 ms | 22 de 24 com perda; 2 de 36 sem perda |
| Acúmulo de entrada nas rodadas com perda | fila cheia (8000 µs, 64 blocos) + 96 a 552 quadros perdidos = ≥ 10 ms, em 1 a 3 voltas, 6 a 16 ms depois do início |
| b64 (1 bloco = 1333 µs), acúmulo máximo de entrada | laço que caiu no 3 depois de `rt(true)`: mediana **19 375 µs** (N=25, máx 49 041); no 2: mediana 1458 µs (N=17). Sem perda (a fila de b64 é maior), mas o excesso é o mesmo fenômeno |
| Excesso da volta longa × acúmulo | volta longa − 500 µs normais = 0,66 a 6,2 ms; acúmulo ≥ 10 ms: a volta longa não explica o acúmulo (captura chegou em rajada) |
| Thread de áudio USB | maior intervalo entre voltas ≤ 68 µs em 59 de 60 rodadas (C-r14: 8701 µs) |
| Latência depois do evento | o rig escreve "nao ha recuperacao"; o usuário relata latência elevada que só some reiniciando. Os agregados de rodada **não** mostram o deslocamento (fila PCM média: 3,8 ms com perda × 10,3 ms sem perda, medianas): faltava medir segundo a segundo. `vivo_atraso_por_s` (novo) mede. |

## 2. Causas e hipóteses
**Colocação (por que o laço cai no 3 e sai 6–16 ms depois), lido em `src/task/mod.rs`:** (1) antes de a thread de áudio se fixar, `eligible()` deixa threads `rt` rodarem nos núcleos 2 e 3, e o rig cai num deles (~43% no 3); (2) `kpin_audio(true)` fixa a thread de áudio no 3 e `pin_live` passa a valer, mas a elegibilidade só é reavaliada num `switch` daquele núcleo; (3) o rig fica no 3 até o próximo tick (6–16 ms) e a thread de áudio, fixada no 3, espera o núcleo; (4) a captura acumula e chega em rajada; (5) depois, com `pin_live`, o rig migra para 0/1 e se mistura ao resto. `ordem=lat_antes` só reduz a chance (5/20 × 10/20 e 11/20).
**H6 (por que o atraso não some): o rig não "avança um bloco por volta": ele esvazia TODO o acúmulo de entrada na mesma volta (cada bloco custa ~0,1 µs) e escreve o resultado de uma vez na fila de saída; o hardware esvazia essa fila em tempo real, e depois a escrita volta ao ritmo da entrada (mesma taxa).** O áudio escrito a mais (≥ 10 ms) fica à frente do DAC para sempre: o deslocamento é conservado. Para recuperar é preciso descartar áudio (os mais velhos) ou escrever menos que o hardware toca; não há folga nenhuma para "alcançar".
- Sustenta H6: `vivo_atraso_por_s` num evento no Pi sobe de uma vez ~8–19 ms e fica (±0,5 ms) até o fim da rodada; e com `recupera=1` volta a ≤ 2 ms depois do evento.
- Refutaria H6: o atraso sobe e depois cai sozinho; ou sobe só nas rodadas de b6 e não no b64 (a mediana de 19 ms de acúmulo no b64 diz o contrário); ou com `recupera=1` fica alto (então o atraso está em outro ponto: anel do kernel, não na fila do rig).
**H5 (rajada):** a captura chega em rajada na troca; a thread de áudio, esperando o núcleo, não entrega. Contra H1 (disputa contínua) e H2 (laço atrasado em qualquer núcleo).

## 3. Passos, em ordem
| # | Passo | Prova | Estado |
|---|---|---|---|
| 1 | **G2 sozinha** (`recupera=1`: depois de ler a captura, se há > 2 ms (mín. 2 blocos) de entrada acumulada, descarta a mais velha e fica com 1 bloco; contagem e instante dos eventos em `vivo_atraso_por_s`), kernel SEM G1 | QEMU, 12 rodadas (6 com o laço no núcleo 3): sem `recupera`, atraso da saída fixo em +7,4 a +13,0 ms durante 5 s em 12 de 12; com `recupera=1`, +0,1 a +2,1 ms em 12 de 12 | **feito (QEMU)** |
| 2 | **G1** (patch `docs/patches/g1-isolamento-nucleos.diff`: com thread `rt` viva, núcleo 3 só da thread fixada, núcleo 2 só de `rt` não fixada, o resto só em 0/1) | QEMU `qemu-nucleo3-test -Rodadas 20 -Exclusivo`: laço no núcleo 2 em todos os segundos de 20 de 20 rodadas, 0 no 3, 0 travadas, thread de controle só em 0b0011 (núcleos 0 e 1) em 20 de 20 | **feito (QEMU)** |
| 3 | **Pacote Pi com os dois braços, antes/depois**, N ≥ 20 por braço, b6 a 48 kHz (depois 96 e 192 kHz): ANTES = kernel atual + `nucleo=livre`; DEPOIS-G2 = kernel atual + `recupera=1`; DEPOIS-G1 = kernel com o patch; DEPOIS-G1+G2. 20 s por rodada, alternados | Pi (usuário) | a montar (gestora) |
Observação de QEMU (limite): o aparelho falso entrega captura em rajadas contínuas, então `recupera=1` disparou 2 a 392 eventos por rodada (até ~1 s de áudio descartado em 5 s) e o deslocamento de +8 a +12 ms aparece também com o laço no núcleo 2 e com G1. O QEMU prova o **mecanismo** (a fila volta a ≤ 2 ms; o laço fica no 2), não a taxa de eventos nem o deslocamento reais; isso só o Pi diz.

## 4. Critérios (sustenta / refutaria), Pi
| Resultado | Sustenta | Refutaria |
|---|---|---|
| G2: nas rodadas que tiveram evento (acúmulo de entrada ≥ 8 blocos), `vivo_atraso_por_s` depois do evento ≤ 2 ms acima do início em ≥ 90% (N ≥ 10 rodadas com evento), com ≤ 2 eventos de recuperação por rodada | G2 recupera a baixa latência | G2 (o atraso é em outro ponto) |
| G2: ≥ 10 eventos de recuperação por rodada, ou eventos em rodadas sem perda no ANTES | - | o limiar (2 ms/2 blocos) está mal calibrado: não adotar |
| G1: laço no núcleo 2 em todos os segundos em 20 de 20 rodadas (`vivo_nucleo_por_s`), ctrl/aux só em 0/1 (`vivo_ctrl`), perda de entrada 0 de 20 | G1 elimina o evento por colocação | H3/H5 como causa (se ainda houver perda) |
| G1+G2 × ANTES: tardios, custo e `maior intervalo entre voltas` iguais (tolerância: mesma ordem do ANTES) | G1/G2 não custam | G1 se o laço ficar sem núcleo livre e piorar o custo |
Fora dessas faixas: registrar o número e não concluir.

## 5. Limites e duração
Por sessão: limite ≥ 4× o esperado (35 min esperados por boot de 60 rodadas de 20 s → 4200 s por sessão de 30 rodadas, como `bloqueio5`/`bloqueio6`); nenhum teste com limite menor que 4× a duração estimada.

## 6. O que NÃO muda
Afinidade e driver USB; o tick (`tick_off` da thread de áudio); `kpin_audio`; o ramo `Some(pin)` de `eligible()`; qualquer plugin/NAM/IR; as sessões GH2/GH3 já montadas (só ganham o log por segundo). Fora da reserva (nenhuma thread `rt` viva) o escalonador é o de sempre. Risco conhecido do G1: com `rt` vivo e sem thread de áudio fixada, o núcleo 3 fica ocioso e as threads `rt` ficam só no 2 (usos de `rt` sem áudio, ex. `rig spin` com carga `rt`); decidir antes do merge.

## 7. Pacotes entregues (2026-12-15) e decisoes do G1
| Pacote | Branch / commit | Plano | Braços (N=20 cada, 48 kHz, b6, v0, 20 s, alternados) |
|---|---|---|---|
| G2 (kernel PADRAO, so o rig) | `claude/rig-minimo` | `bloqueio7` (`bloq_gh4` + `bloq_gh4b`, 556 B, limite 2800 s por sessao, ~23 min no boot) | A antes (padrao) x R `recupera=1` |
| G1 (kernel com o patch) | `claude/g1-isolamento` (rig-minimo + o patch aplicado em `src/task/mod.rs`) | `bloqueio8` (`bloq_gh5` + `bloq_gh5b`, 565 B, mesmos limites) | A so G1 x R G1+G2 (`recupera=1`) |
Decisoes de G1 (padrao mais conservador, pedido pela gestora): (1) a thread auxiliar do fork-join e nao-`rt`, portanto roda so em 0/1; so o laco principal (`rt`) vai para o 2; (2) com thread `rt` viva e sem thread de audio fixada, o nucleo 3 fica ocioso e as `rt` ficam so no 2; (3) sem thread `rt` viva nada muda. As sessoes de bloqueio sem `rt` no laco (nenhuma) nao existem; o G3 (cadeias com `threads 2`) NAO esta nestes planos: o efeito do isolamento sobre o fork-join so sera medido depois, num plano proprio.
