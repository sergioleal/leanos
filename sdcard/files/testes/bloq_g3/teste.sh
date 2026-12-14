# bloq_g3: carga de DSP: 0/1/2/4 cadeias NAM+IR (2 e 4 em `ramo` paralelo) x threads 1|2 (fork-join), 48 kHz, bloco 6 e 64
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_g3 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 36
#passo_s 75
tstart
DS=60
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
for p in n1 n2 n2t n4 n4t do mkdir /testes/bloqueio/pk/$p/models ; mkdir /testes/bloqueio/pk/$p/ir ; cp /rig/models/mesa.nbn /testes/bloqueio/pk/$p/models/mesa.nbn ; cp $IRF /testes/bloqueio/pk/$p/ir/ir.nbi
ck pacotes_nam_ir "test -f /testes/bloqueio/pk/n4t/ir/ir.nbi"
tinfo ir_usada "$IRF"
unset IRF
test x$2 = xba || source $S $1 d-b6-v0-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n1-r1 /testes/bloqueio/pk/n1 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n2-r1 /testes/bloqueio/pk/n2 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n2t-r1 /testes/bloqueio/pk/n2t 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n4-r1 /testes/bloqueio/pk/n4 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n4t-r1 /testes/bloqueio/pk/n4t 6 thread $DS
test x$2 = xba || source $S $1 d-b64-v0-r1 $V 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n1-r1 /testes/bloqueio/pk/n1 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n2-r1 /testes/bloqueio/pk/n2 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n2t-r1 /testes/bloqueio/pk/n2t 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n4-r1 /testes/bloqueio/pk/n4 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n4t-r1 /testes/bloqueio/pk/n4t 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n4t-r1 /testes/bloqueio/pk/n4t 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n4-r1 /testes/bloqueio/pk/n4 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n2t-r1 /testes/bloqueio/pk/n2t 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n2-r1 /testes/bloqueio/pk/n2 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n1-r1 /testes/bloqueio/pk/n1 64 thread $DS
test x$2 = xba && source $S $1 d-b64-v0-r1 $V 64 thread $DS
test x$2 = xba && source $S $1 d-b6-n4t-r1 /testes/bloqueio/pk/n4t 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n4-r1 /testes/bloqueio/pk/n4 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n2t-r1 /testes/bloqueio/pk/n2t 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n2-r1 /testes/bloqueio/pk/n2 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n1-r1 /testes/bloqueio/pk/n1 6 thread $DS
test x$2 = xba && source $S $1 d-b6-v0-r1 $V 6 thread $DS
test x$2 = xba || source $S $1 d-b64-n4t-r2 /testes/bloqueio/pk/n4t 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n4-r2 /testes/bloqueio/pk/n4 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n2t-r2 /testes/bloqueio/pk/n2t 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n2-r2 /testes/bloqueio/pk/n2 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n1-r2 /testes/bloqueio/pk/n1 64 thread $DS
test x$2 = xba || source $S $1 d-b64-v0-r2 $V 64 thread $DS
test x$2 = xba || source $S $1 d-b6-n4t-r2 /testes/bloqueio/pk/n4t 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n4-r2 /testes/bloqueio/pk/n4 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n2t-r2 /testes/bloqueio/pk/n2t 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n2-r2 /testes/bloqueio/pk/n2 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n1-r2 /testes/bloqueio/pk/n1 6 thread $DS
test x$2 = xba || source $S $1 d-b6-v0-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 d-b6-v0-r2 $V 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n1-r2 /testes/bloqueio/pk/n1 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n2-r2 /testes/bloqueio/pk/n2 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n2t-r2 /testes/bloqueio/pk/n2t 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n4-r2 /testes/bloqueio/pk/n4 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n4t-r2 /testes/bloqueio/pk/n4t 6 thread $DS
test x$2 = xba && source $S $1 d-b64-v0-r2 $V 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n1-r2 /testes/bloqueio/pk/n1 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n2-r2 /testes/bloqueio/pk/n2 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n2t-r2 /testes/bloqueio/pk/n2t 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n4-r2 /testes/bloqueio/pk/n4 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n4t-r2 /testes/bloqueio/pk/n4t 64 thread $DS
test x$2 = xba || source $S $1 d-b6-v0-r3 $V 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n1-r3 /testes/bloqueio/pk/n1 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n2-r3 /testes/bloqueio/pk/n2 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n2t-r3 /testes/bloqueio/pk/n2t 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n4-r3 /testes/bloqueio/pk/n4 6 thread $DS
test x$2 = xba || source $S $1 d-b6-n4t-r3 /testes/bloqueio/pk/n4t 6 thread $DS
test x$2 = xba || source $S $1 d-b64-v0-r3 $V 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n1-r3 /testes/bloqueio/pk/n1 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n2-r3 /testes/bloqueio/pk/n2 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n2t-r3 /testes/bloqueio/pk/n2t 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n4-r3 /testes/bloqueio/pk/n4 64 thread $DS
test x$2 = xba || source $S $1 d-b64-n4t-r3 /testes/bloqueio/pk/n4t 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n4t-r3 /testes/bloqueio/pk/n4t 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n4-r3 /testes/bloqueio/pk/n4 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n2t-r3 /testes/bloqueio/pk/n2t 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n2-r3 /testes/bloqueio/pk/n2 64 thread $DS
test x$2 = xba && source $S $1 d-b64-n1-r3 /testes/bloqueio/pk/n1 64 thread $DS
test x$2 = xba && source $S $1 d-b64-v0-r3 $V 64 thread $DS
test x$2 = xba && source $S $1 d-b6-n4t-r3 /testes/bloqueio/pk/n4t 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n4-r3 /testes/bloqueio/pk/n4 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n2t-r3 /testes/bloqueio/pk/n2t 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n2-r3 /testes/bloqueio/pk/n2 6 thread $DS
test x$2 = xba && source $S $1 d-b6-n1-r3 /testes/bloqueio/pk/n1 6 thread $DS
test x$2 = xba && source $S $1 d-b6-v0-r3 $V 6 thread $DS
tend bloq_g3 $1/resultado.txt
exit 0
