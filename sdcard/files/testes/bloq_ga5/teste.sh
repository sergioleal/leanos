# bloq_ga5: H-DSP: DSP pre-aquecido (aquece_dsp=5) x sem aquecimento; 2 e 4 cadeias NAM+IR, bloco 6 e 64, 48 kHz
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_ga5 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 24
#passo_s 80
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
for p in n2 n4 do mkdir /testes/bloqueio/pk/$p/models ; mkdir /testes/bloqueio/pk/$p/ir ; cp /rig/models/mesa.nbn /testes/bloqueio/pk/$p/models/mesa.nbn ; cp $IRF /testes/bloqueio/pk/$p/ir/ir.nbi
unset IRF
test x$2 = xba || source $S $1 w0-n2-b6-r1 /testes/bloqueio/pk/n2 6 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n2-b6-r1 /testes/bloqueio/pk/n2 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n2-b64-r1 /testes/bloqueio/pk/n2 64 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n2-b64-r1 /testes/bloqueio/pk/n2 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n4-b6-r1 /testes/bloqueio/pk/n4 6 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n4-b6-r1 /testes/bloqueio/pk/n4 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n4-b64-r1 /testes/bloqueio/pk/n4 64 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n4-b64-r1 /testes/bloqueio/pk/n4 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w5-n4-b64-r1 /testes/bloqueio/pk/n4 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n4-b64-r1 /testes/bloqueio/pk/n4 64 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n4-b6-r1 /testes/bloqueio/pk/n4 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n4-b6-r1 /testes/bloqueio/pk/n4 6 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n2-b64-r1 /testes/bloqueio/pk/n2 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n2-b64-r1 /testes/bloqueio/pk/n2 64 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n2-b6-r1 /testes/bloqueio/pk/n2 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n2-b6-r1 /testes/bloqueio/pk/n2 6 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n4-b64-r2 /testes/bloqueio/pk/n4 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n4-b64-r2 /testes/bloqueio/pk/n4 64 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n4-b6-r2 /testes/bloqueio/pk/n4 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n4-b6-r2 /testes/bloqueio/pk/n4 6 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n2-b64-r2 /testes/bloqueio/pk/n2 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n2-b64-r2 /testes/bloqueio/pk/n2 64 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n2-b6-r2 /testes/bloqueio/pk/n2 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n2-b6-r2 /testes/bloqueio/pk/n2 6 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w0-n2-b6-r2 /testes/bloqueio/pk/n2 6 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n2-b6-r2 /testes/bloqueio/pk/n2 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n2-b64-r2 /testes/bloqueio/pk/n2 64 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n2-b64-r2 /testes/bloqueio/pk/n2 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n4-b6-r2 /testes/bloqueio/pk/n4 6 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n4-b6-r2 /testes/bloqueio/pk/n4 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n4-b64-r2 /testes/bloqueio/pk/n4 64 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n4-b64-r2 /testes/bloqueio/pk/n4 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n2-b6-r3 /testes/bloqueio/pk/n2 6 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n2-b6-r3 /testes/bloqueio/pk/n2 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n2-b64-r3 /testes/bloqueio/pk/n2 64 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n2-b64-r3 /testes/bloqueio/pk/n2 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n4-b6-r3 /testes/bloqueio/pk/n4 6 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n4-b6-r3 /testes/bloqueio/pk/n4 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba || source $S $1 w0-n4-b64-r3 /testes/bloqueio/pk/n4 64 thread $DS 1 x=0 x=0
test x$2 = xba || source $S $1 w5-n4-b64-r3 /testes/bloqueio/pk/n4 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w5-n4-b64-r3 /testes/bloqueio/pk/n4 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n4-b64-r3 /testes/bloqueio/pk/n4 64 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n4-b6-r3 /testes/bloqueio/pk/n4 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n4-b6-r3 /testes/bloqueio/pk/n4 6 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n2-b64-r3 /testes/bloqueio/pk/n2 64 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n2-b64-r3 /testes/bloqueio/pk/n2 64 thread $DS 1 x=0 x=0
test x$2 = xba && source $S $1 w5-n2-b6-r3 /testes/bloqueio/pk/n2 6 thread $DS 1 aquece_dsp=5 x=0
test x$2 = xba && source $S $1 w0-n2-b6-r3 /testes/bloqueio/pk/n2 6 thread $DS 1 x=0 x=0
tend bloq_ga5 $1/resultado.txt
exit 0
