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
Decisoes de G1 (padrao mais conservador, pedido pela gestora): (1) a thread auxiliar do fork-join e nao-`rt`, portanto roda so em 0/1; so o laco principal (`rt`) vai para o 2; (2) com thread `rt` viva e sem thread de audio fixada, o nucleo 3 fica ocioso e as `rt` ficam so no 2; (3) sem thread `rt` viva nada muda. Nenhuma sessao destes dois planos usa `threads 2`: o efeito do isolamento sobre o fork-join (cadeias n2t/n4t) NAO esta provado nem medido aqui e fica para um plano proprio.
## 8. Diretriz "Determinismo primeiro" (usuario, 2026-12-15) e o resultado do G2 (#0287, `out\testes\20261215-104717`)
**Classificacao.** G2 (`recupera=1`) e um **mecanismo de recuperacao excepcional**, nao a solucao: o objetivo e **prevenir** o evento (G1). Quem decide G1 e o **braco A (so G1) do #0288** (`bloqueio8`, commit `4438a4c`); o braco R (G1+G2) do mesmo boot so e registrado. Nenhum buffer, guarda ou folga e aumentado para esconder uma ocorrencia; o escopo experimental nao cresce antes do resultado do G1.
**#0287 (kernel padrao, b6, 48 kHz, N=20 por braco, 20 s):**
| Item | A antes | R `recupera=1` |
|---|---|---|
| Rodadas com perda de entrada | 13/20 | 10/20 |
| Comecaram no nucleo 3 / perda quando comecam no 3 | 14 / 13 | 10 / 10 |
| Perda quando comecam fora do 3 | 0/6 | 0/10 |
| Eventos de recuperacao por rodada | - | 0 em 10 de 10 que comecaram no 2; 1 a 2 nas 10 que comecaram no 3 (7x1, 3x2) |
| Atraso da saida no fim, relativo ao inicio (rodadas do 3) | +1,1 a +4,7 ms (12 de 14; 2 casos de +50 ms abaixo) | -0,125 ms em 9 de 10 (voltou ao inicio); R-r19: +4,0 ms com 1 evento |
G2 nao evitou a perda (R: 10 de 10 rodadas do nucleo 3 ainda perderam 54 a 546 quadros) e nao acionou sem necessidade (0 eventos em 10 rodadas sem o evento do nucleo 3): so recuperou o atraso. Criterios do #0287 atendidos (recupera sem acionar a toa).
**Ocorrencias NAO EXPLICADAS (registradas como tais; nao ha causa assumida):**
| Ocorrencia | Dado | Estado |
|---|---|---|
| ~50 ms fixos de atraso da saida | A-r6 (+50,4 ms desde o 1o ponto, 156 quadros perdidos, volta de 2058 us a 9 ms, laco no 3 -> 2) e A-r7 (+51,1 ms desde 0,05 s, 0 perdas); o G2 nao as tocou (so estao no braco A); GH2 (#0285) teve 3 voltas de ~45,5 ms em 60 rodadas (A-r13, A-r17, B-r20) | NAO EXPLICADA. Magnitude parecida (45 a 51 ms), relacao nao testada |
| ~4 ms residuais | A-r4 e A-r12-like (+4,5 ms ate o fim, A-r12 com laco no 2 e sem perda), R-r19 (+4,0 ms depois de 1 evento) | NAO EXPLICADA |
| Nivel absoluto do atraso | rodadas SEM evento (laco no 2) acabam entre +4,5 e +14,4 ms (A, N=6) e +3,2 e +16,4 ms (R, N=10) em relacao ao inicio | Limite do instrumento: `vivo_atraso_por_s` e relativo a t0 (escrito - tocado desde t0; o silencio de partida escrito antes de t0 nao entra) e nao e a latencia absoluta. So variacoes dentro da rodada valem (salto, recuperacao). A latencia absoluta (fila PCM + anel) tem que ser medida a parte antes de se afirmar um valor |

## 9. A MENOR validacao integrada G1+G2 (preparada, NAO montada; so depois do #0288)
**Pre-condicao:** braco A do #0288 sustenta G1 (secao 4: laco no 2 em todos os segundos, ctrl so em 0/1, perda de entrada 0 de 20). Se refutar, esta validacao nao roda: volta-se ao G1.
**Pacote:** kernel da branch do G1 (apos trazer para ela o commit desta validacao), plano `bloqueio9` (559 B, 1 linha `bloq_gh6`, limite 6000 s = 4 x 1500 s esperados), 1 sessao, so o braco G1+G2: 20 rodadas de 60 s (mais longas que as de 20 s para ver crescimento), b6, 48 kHz, v0, `recupera=1`. Nao adiciona braco, kernel nem argumento novo. Provada no encanamento (QEMU).
**Metas (todas por rodada, em 20 de 20):**
| Meta | Como se le | Sustenta (G1+G2 integrado) | Refutaria |
|---|---|---|---|
| Zero perdas | `vivo_sem_perdas`: perdas entrada 0, saida 0, erros 0, underruns 0 | 20 de 20 sem perda | qualquer perda: investigar sem tocar em G2 |
| Zero migracoes inesperadas | `vivo_nucleo_por_s` = `2` em todos os segundos; `vivo_ctrl` com mascara so 0b0011; `vivo_guarda` nao usada | 20 de 20 | laco fora do 2 em algum segundo |
| Zero crescimento persistente das filas | `vivo_atraso_por_s`: variacao do atraso entre 1 s e o fim <= 0,5 ms; `acumulo_entrada` <= 2 blocos (250 us) | 20 de 20 | atraso subindo > 0,5 ms ou acumulo > 2 blocos |
| Zero acionamentos desnecessarios da recuperacao | `vivo_atraso_por_s`: 0 eventos | 20 de 20 com 0 eventos | 1 evento ja e achado (o G1 devia ter prevenido): registrar quando e em que nucleo |
| Menor latencia sustentavel | do mesmo log: `fila_saida` (anel e fila PCM, minimo e media) e underruns, com a folga de partida de hoje (nao se muda) | 0 underruns e o minimo da fila PCM > 0 em 20 de 20, valores registrados como a referencia para uma futura reducao | underrun ou minimo = 0: a folga atual ja nao sustenta |
**Resultado:** so sustenta o integrado se todas as metas passam; qualquer falha e dado, nao motivo para alargar limiar, buffer ou guarda. Fora do que esta escrito: registrar o numero e nao concluir. Nada disto e rodado no Pi pela sessao.
