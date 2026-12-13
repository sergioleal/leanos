# Uma rodada do draw_ab: $1 = pasta, $2 = bloco (6 ou 64), $3 = condicao (c0..c3), $4 = repeticao, $5 = tela (0|1), $6 = grava_s (0|N).
# QU = 1 no QEMU (sem aparelho de audio: nao exige as metricas do vivo). DS = segundos por rodada (global, definido no teste.sh). Mesma abertura do fluxo em todas as rodadas (assentar=off, sem reabre).
tstep "bloco $2 $3 rep $4 tela=$5 grava_s=$6"
mkdir $1/b$2-$3-r$4
rig vivo $1/b$2-$3-r$4 pacote=/testes/draw_ab/pk assentar=off block=$2 secs=$DS tela=$5 grava_s=$6
test x$QU = x1 || ck rodou-$2-$3-r$4 "grep vivo_custo_dist $1/b$2-$3-r$4/resultado.txt"
tinfo b$2-$3-r$4-config "tela=$5 grava_s=$6 secs=$DS"
test x$QU = x1 || tinfo b$2-$3-r$4-custo "$(grep vivo_custo_dist $1/b$2-$3-r$4/resultado.txt)"
test x$QU = x1 || tinfo b$2-$3-r$4-acumulo "$(grep acumulo_entrada $1/b$2-$3-r$4/resultado.txt)"
test x$QU = x1 || tinfo b$2-$3-r$4-gap "$(grep vivo_gap_audio $1/b$2-$3-r$4/resultado.txt)"
test x$QU = x1 || tinfo b$2-$3-r$4-perdas "$(grep vivo_sem_perdas $1/b$2-$3-r$4/resultado.txt)"
test x$QU = x1 || tinfo b$2-$3-r$4-save "$(grep vivo_save $1/b$2-$3-r$4/resultado.txt)"
