# Cadeia completa e oito cadeias por bloco, com round trip (sessão `blocos`)

Pedido: P0 do usuário, repassado pela gestora em 2026-12-06 17:58. Medir a cadeia completa e as OITO cadeias completas simultâneas nos blocos de
6, 12, 24 e 48 quadros, COM round trip. A medição é conjunta no laço de áudio, não uma soma de projeções.

## O que roda

- **Taxa:** 48 kHz. O NAM só roda a 48 kHz. 96 e 192 kHz ficam N/A para cadeias com NAM; nenhuma taxa fracionária.
- **Blocos:** 6, 12, 24 e 48 quadros, isto é, 1, 2, 4 e 8 microquadros de 125 µs.
- **Degraus:**
  - D0: cadeia vazia (passa-direto), a referência do mesmo bloco.
  - D3: cadeia completa, NAM A2 Full + IR de caixa.
  - D8: oito cadeias D3 na mesma chamada do laço (pacote `/testes/nam/oito`, 8 instâncias com estado próprio).
- **Passo 1, `rig sim`:** D3 e D8 em cada bloco, N 20000 blocos. É o custo isolado, só CPU.
- **Passo 2, `autoconf degraus=D0,D3,D8 blocos=6,12,24,48 chamadas=4`:**
  - 12 itens (degrau × bloco), sorteados juntos em cada uma das 4 rodadas.
  - S1 e S2 pareados na mesma chamada, guarda 0, cargas sintéticas 0 e 62,5 µs/mf.
  - Toda chamada assenta e usa `ac=1` (correção 8267de2 do #0206).
  - Nomes dos itens: `D0b6` … `D8b48`.
  - "Degrau − D0" compara com o D0 do MESMO bloco e da mesma rodada.
  - Com NAM/IR o S2 vira `s2na`: a cadeia tem plugin de bloco fixo, o rig roda fixo e o passo é descartado. Para D3/D8 só sai S1.
- **Saídas:** `real/resumo.txt`, `real/degraus.csv`, `real/progresso.txt` e o histórico em `/dados/testes/blocos_hist`.
  - O `degraus.csv` ganha duas colunas no fim, `bloco_quadros` e `aquec_p50_us`. A segunda é o p50 do passo de aquecimento da chamada (H6 do Lab).
  - O resumo traz por item: o round trip (p50 e p99 por chamada), o custo da cadeia por bloco no laço real (P99,9 e máximo), "degrau − D0" e a LATENCIA declarada.
- **Tempo:** cerca de 79 s por chamada (#0212), então 48 chamadas dão cerca de 65 min. O #0210 teve chamadas de cerca de 220 s; com elas, cerca de 90 min.
  - Limite: 21600 s, que é 4× 90 min.
- **Plano:** `sdcard/planos/blocos.txt`. Prova de encanamento: `scripts/qemu-blocos-test.ps1`.

## Hipóteses (pré-registro)

- **H-b1: D8 em bloco 6 não cabe no microquadro.**
  - Sustenta: `rig sim` do #0208, oito cadeias em bloco 6: p50 82,4 µs, p99 508,3 µs, pior 594,2 µs para um orçamento de 125 µs; 2603 de 20000 blocos acima de 100%.
  - Refutaria: chamadas D8b6 íntegras com custo P99,9 no laço abaixo de 125 µs.
  - Teste: integridade e custo do D8b6 nos degraus.
- **H-b2: o round trip cresce com o bloco em cerca de (bloco/6 − 1) × 125 µs.**
  - Sustenta: o laço junta o bloco inteiro antes de processar.
  - Refutaria: D0b48 − D0b6 (p50) perto de 0 ou muito acima de 875 µs.
  - Teste: p50 do D0 em cada bloco, na mesma rodada.
- **H-b3: o menor bloco em que D8 é íntegro é 24 ou 48 quadros.**
  - Sustenta: custo por bloco do D8 no `rig sim` contra o orçamento de bloco/6 × 125 µs.
  - Refutaria: D8b12 íntegro, ou D8b48 não íntegro.
  - Teste: integridade do D8 por bloco e `custo_d8_bX`.
- **H6 (Lab): o round trip tem excursões de milissegundos no aquecimento que não dependem do reinício do `assentar`.**
  - Sustenta: #0210/#0212, aquecimento com p50 acima de 3000 µs em 11 de 16 rodadas.
  - Refutaria: `aquec_p50_us` perto do p50 dos passos de dados nas novas chamadas.
  - Teste: a coluna `aquec_p50_us` do `degraus.csv`, por item e rodada.

## f18len: a f18 cortada (H-cache/H-len do Lab, gestora 19:40)

- Sessão `f18len`, no mesmo plano, antes do `blocos`: a MESMA f18 (balão, 192 kHz nativa, convertida a 48 kHz) cortada no PC em 1000, 2000
  e 4000 ms (`player-tmp/f18len.py` → `models/ir/irtNNNN.nbi`, só cartão local, nunca em repo, site ou pacote publicado) e inteira (7067 ms).
- `rig sim` em bloco 6, N 20000, duas execuções. Só CPU, cerca de 1 min, limite 600 s.
- Previsão do Lab, linear em partições: cerca de 1,7 / 1,9 / 2,3 µs de média.
  - H-len sustenta se t1000 ficar entre 1,4 e 2,0 µs; refuta se passar de 3 µs.
  - H-cache: média acima da linear a partir de 2000 ms (espectro passa do L2/L3). Detalhes em `lab/data/derived/ir_perfil/F18_balao_nota.md`.
