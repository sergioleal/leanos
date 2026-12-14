# OBSOLETO (2026-12-14): o rig nao tem mais draw/tela, save_presets nem grava_s (decisao do usuario); `tela=` e `grava_s=` sao aceitos e IGNORADOS. Dado da colheita #0268: docs/MEMORIA_RIG.md secoes 9 e 10.
# draw_ab (pedido do usuario via gestora, 2026-12-13): o `draw()` do rig no mesmo laco do `pump()` (e o `save_presets`, que grava no
# cartao) piora o pior bloco, P99, P99,9, perdas e underruns? H-draw (docs/MEMORIA_RIG.md). A/B com a MESMA cadeia (passa-direto), mesmo
# bloco e taxa (48 kHz do boot), no MESMO boot e na mesma abertura do fluxo: c0 tela=0 | c1 tela=1 (draw a cada 500 ms, como o app) |
# c2 tela=0 + grava a cada 5 s | c3 tela=1 + grava a cada 5 s. 4 repeticoes por condicao, ordem c0 c1 c2 c3 nas reps impares e c3 c2 c1 c0 nas pares
# (`ba` inverte), 60 s por rodada. Uso: draw_ab <bloco 6|64> [ab|ba] [curto]. 16 rodadas, ~75 s cada = ~20 min por bloco. Com `curto` (QEMU,
# sem aparelho de audio): 5 s por rodada e, para ter numeros, o A/B simulado `rig memmidi ab` (so indicativo). Metricas: as que o `rig vivo` ja mede
# (custo por bloco P99/P99,9/maximo, violacoes de prazo, acumulo de entrada, degraus, gap da thread de audio, perdas/erros/underruns).
#passos 16
#passo_s 75
tstart
DS=60
GS=5
test x$4 = xcurto && DS=5
QU=0
test x$4 = xcurto && QU=1
test x$4 = xcurto && GS=2
mkdir $1/pk
ck pacote_draw_ab "test -f /testes/draw_ab/pk/rig.txt"
tinfo config "bloco $2, ordem $3, $DS s por rodada, grava a cada $GS s, 48 kHz (boot), pacote passa-direto /testes/draw_ab/pk, mesma abertura do fluxo"
test x$4 = xcurto && mkdir $1/sim
test x$4 = xcurto && rig memmidi /testes/draw_ab/pk ab seg=$DS eventos=200 block=$2 arq=$1/sim/memmidi.txt
test x$4 = xcurto && tinfo sim_memmidi_ab "$(grep 'MEM ab' $1/sim/memmidi.txt)"
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c0 1 0 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c1 1 1 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c2 1 0 $GS
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c3 1 1 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c3 1 1 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c2 1 0 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c1 1 1 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c0 1 0 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c3 2 1 $GS
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c2 2 0 $GS
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c1 2 1 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c0 2 0 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c0 2 0 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c1 2 1 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c2 2 0 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c3 2 1 $GS
test x$4 = xcurto && tend draw_ab $1/resultado.txt
test x$4 = xcurto && exit 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c0 3 0 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c1 3 1 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c2 3 0 $GS
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c3 3 1 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c3 3 1 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c2 3 0 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c1 3 1 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c0 3 0 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c3 4 1 $GS
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c2 4 0 $GS
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c1 4 1 0
test x$3 = xba || source /testes/draw_ab/um.sh $1 $2 c0 4 0 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c0 4 0 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c1 4 1 0
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c2 4 0 $GS
test x$3 = xba && source /testes/draw_ab/um.sh $1 $2 c3 4 1 $GS
tend draw_ab $1/resultado.txt
exit 0
