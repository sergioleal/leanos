# bloq_g1: efeito de teclado/D6 no laco (ctrl=off|thread|laco; 4 pares taxa x bloco; cadeia vazia)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_g1 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 40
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
test x$2 = xba || source $S $1 k48-b6-off-r1 $V 6 off $DS
test x$2 = xba || source $S $1 k48-b6-thread-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 k48-b6-laco-r1 $V 6 laco $DS
test x$2 = xba || source $S $1 k48-b64-off-r1 $V 64 off $DS
test x$2 = xba || source $S $1 k48-b64-thread-r1 $V 64 thread $DS
test x$2 = xba || source $S $1 k48-b64-laco-r1 $V 64 laco $DS
test x$2 = xba && source $S $1 k48-b6-laco-r1 $V 6 laco $DS
test x$2 = xba && source $S $1 k48-b6-thread-r1 $V 6 thread $DS
test x$2 = xba && source $S $1 k48-b6-off-r1 $V 6 off $DS
test x$2 = xba && source $S $1 k48-b64-laco-r1 $V 64 laco $DS
test x$2 = xba && source $S $1 k48-b64-thread-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 k48-b64-off-r1 $V 64 off $DS
test x$2 = xba || source $S $1 k48-b6-laco-r2 $V 6 laco $DS
test x$2 = xba || source $S $1 k48-b6-thread-r2 $V 6 thread $DS
test x$2 = xba || source $S $1 k48-b6-off-r2 $V 6 off $DS
test x$2 = xba || source $S $1 k48-b64-laco-r2 $V 64 laco $DS
test x$2 = xba || source $S $1 k48-b64-thread-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 k48-b64-off-r2 $V 64 off $DS
test x$2 = xba && source $S $1 k48-b6-off-r2 $V 6 off $DS
test x$2 = xba && source $S $1 k48-b6-thread-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 k48-b6-laco-r2 $V 6 laco $DS
test x$2 = xba && source $S $1 k48-b64-off-r2 $V 64 off $DS
test x$2 = xba && source $S $1 k48-b64-thread-r2 $V 64 thread $DS
test x$2 = xba && source $S $1 k48-b64-laco-r2 $V 64 laco $DS
test x$2 = xba || source $S $1 k48-b6-off-r3 $V 6 off $DS
test x$2 = xba || source $S $1 k48-b6-thread-r3 $V 6 thread $DS
test x$2 = xba || source $S $1 k48-b6-laco-r3 $V 6 laco $DS
test x$2 = xba || source $S $1 k48-b64-off-r3 $V 64 off $DS
test x$2 = xba || source $S $1 k48-b64-thread-r3 $V 64 thread $DS
test x$2 = xba || source $S $1 k48-b64-laco-r3 $V 64 laco $DS
test x$2 = xba && source $S $1 k48-b6-laco-r3 $V 6 laco $DS
test x$2 = xba && source $S $1 k48-b6-thread-r3 $V 6 thread $DS
test x$2 = xba && source $S $1 k48-b6-off-r3 $V 6 off $DS
test x$2 = xba && source $S $1 k48-b64-laco-r3 $V 64 laco $DS
test x$2 = xba && source $S $1 k48-b64-thread-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 k48-b64-off-r3 $V 64 off $DS
tstep "rig taxa 96000 Hz"
rig taxa $1/taxa96 hz=96000
test x$2 = xba || source $S $1 k96-b32-off-r1 $V 32 off $DS
test x$2 = xba || source $S $1 k96-b32-thread-r1 $V 32 thread $DS
test x$2 = xba || source $S $1 k96-b32-laco-r1 $V 32 laco $DS
test x$2 = xba && source $S $1 k96-b32-laco-r1 $V 32 laco $DS
test x$2 = xba && source $S $1 k96-b32-thread-r1 $V 32 thread $DS
test x$2 = xba && source $S $1 k96-b32-off-r1 $V 32 off $DS
test x$2 = xba || source $S $1 k96-b32-laco-r2 $V 32 laco $DS
test x$2 = xba || source $S $1 k96-b32-thread-r2 $V 32 thread $DS
test x$2 = xba || source $S $1 k96-b32-off-r2 $V 32 off $DS
test x$2 = xba && source $S $1 k96-b32-off-r2 $V 32 off $DS
test x$2 = xba && source $S $1 k96-b32-thread-r2 $V 32 thread $DS
test x$2 = xba && source $S $1 k96-b32-laco-r2 $V 32 laco $DS
test x$2 = xba || source $S $1 k96-b32-off-r3 $V 32 off $DS
test x$2 = xba || source $S $1 k96-b32-thread-r3 $V 32 thread $DS
test x$2 = xba || source $S $1 k96-b32-laco-r3 $V 32 laco $DS
test x$2 = xba && source $S $1 k96-b32-laco-r3 $V 32 laco $DS
test x$2 = xba && source $S $1 k96-b32-thread-r3 $V 32 thread $DS
test x$2 = xba && source $S $1 k96-b32-off-r3 $V 32 off $DS
tstep "rig taxa 192000 Hz"
rig taxa $1/taxa192 hz=192000
test x$2 = xba || source $S $1 k192-b64-off-r1 $V 64 off $DS
test x$2 = xba || source $S $1 k192-b64-thread-r1 $V 64 thread $DS
test x$2 = xba || source $S $1 k192-b64-laco-r1 $V 64 laco $DS
test x$2 = xba && source $S $1 k192-b64-laco-r1 $V 64 laco $DS
test x$2 = xba && source $S $1 k192-b64-thread-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 k192-b64-off-r1 $V 64 off $DS
test x$2 = xba || source $S $1 k192-b64-laco-r2 $V 64 laco $DS
test x$2 = xba || source $S $1 k192-b64-thread-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 k192-b64-off-r2 $V 64 off $DS
test x$2 = xba && source $S $1 k192-b64-off-r2 $V 64 off $DS
test x$2 = xba && source $S $1 k192-b64-thread-r2 $V 64 thread $DS
test x$2 = xba && source $S $1 k192-b64-laco-r2 $V 64 laco $DS
test x$2 = xba || source $S $1 k192-b64-off-r3 $V 64 off $DS
test x$2 = xba || source $S $1 k192-b64-thread-r3 $V 64 thread $DS
test x$2 = xba || source $S $1 k192-b64-laco-r3 $V 64 laco $DS
test x$2 = xba && source $S $1 k192-b64-laco-r3 $V 64 laco $DS
test x$2 = xba && source $S $1 k192-b64-thread-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 k192-b64-off-r3 $V 64 off $DS
tstep "rig taxa 48000 Hz (volta ao padrao)"
rig taxa $1/taxa48fim hz=48000
tend bloq_g1 $1/resultado.txt
exit 0
