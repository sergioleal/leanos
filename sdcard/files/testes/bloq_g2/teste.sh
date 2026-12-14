# bloq_g2: taxa x bloco (48/96/192 kHz x bloco 6/32/64, cadeia vazia, ctrl=thread)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_g2 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 31
#passo_s 75
tstart
DS=60
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
tstep "rig taxa 48000 Hz"
rig taxa $1/taxa48 hz=48000
test x$2 = xba || source $S $1 x48-b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 x48-b32-r1 $V 32 thread $DS
test x$2 = xba || source $S $1 x48-b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 x48-b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 x48-b32-r1 $V 32 thread $DS
test x$2 = xba && source $S $1 x48-b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 x48-b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 x48-b32-r2 $V 32 thread $DS
test x$2 = xba || source $S $1 x48-b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 x48-b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 x48-b32-r2 $V 32 thread $DS
test x$2 = xba && source $S $1 x48-b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 x48-b6-r3 $V 6 thread $DS
test x$2 = xba || source $S $1 x48-b32-r3 $V 32 thread $DS
test x$2 = xba || source $S $1 x48-b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 x48-b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 x48-b32-r3 $V 32 thread $DS
test x$2 = xba && source $S $1 x48-b6-r3 $V 6 thread $DS
tstep "rig taxa 96000 Hz"
rig taxa $1/taxa96 hz=96000
test x$2 = xba || source $S $1 x96-b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 x96-b32-r1 $V 32 thread $DS
test x$2 = xba || source $S $1 x96-b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 x96-b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 x96-b32-r1 $V 32 thread $DS
test x$2 = xba && source $S $1 x96-b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 x96-b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 x96-b32-r2 $V 32 thread $DS
test x$2 = xba || source $S $1 x96-b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 x96-b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 x96-b32-r2 $V 32 thread $DS
test x$2 = xba && source $S $1 x96-b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 x96-b6-r3 $V 6 thread $DS
test x$2 = xba || source $S $1 x96-b32-r3 $V 32 thread $DS
test x$2 = xba || source $S $1 x96-b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 x96-b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 x96-b32-r3 $V 32 thread $DS
test x$2 = xba && source $S $1 x96-b6-r3 $V 6 thread $DS
tstep "rig taxa 192000 Hz"
rig taxa $1/taxa192 hz=192000
test x$2 = xba || source $S $1 x192-b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 x192-b32-r1 $V 32 thread $DS
test x$2 = xba || source $S $1 x192-b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 x192-b64-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 x192-b32-r1 $V 32 thread $DS
test x$2 = xba && source $S $1 x192-b6-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 x192-b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 x192-b32-r2 $V 32 thread $DS
test x$2 = xba || source $S $1 x192-b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 x192-b6-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 x192-b32-r2 $V 32 thread $DS
test x$2 = xba && source $S $1 x192-b64-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 x192-b6-r3 $V 6 thread $DS
test x$2 = xba || source $S $1 x192-b32-r3 $V 32 thread $DS
test x$2 = xba || source $S $1 x192-b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 x192-b64-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 x192-b32-r3 $V 32 thread $DS
test x$2 = xba && source $S $1 x192-b6-r3 $V 6 thread $DS
tstep "rig taxa 48000 Hz (volta ao padrao)"
rig taxa $1/taxa48fim hz=48000
tend bloq_g2 $1/resultado.txt
exit 0
