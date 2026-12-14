# bloq_g0: piso reproduzivel (cadeia vazia, 48 kHz, bloco 6 e 64, ctrl=thread)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_g0 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 6
#passo_s 75
tstart
DS=60
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
test x$2 = xba || source $S $1 b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 b6-r3 $V 6 thread $DS
test x$2 = xba || source $S $1 b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 b6-r3 $V 6 thread $DS
tend bloq_g0 $1/resultado.txt
exit 0
