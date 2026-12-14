# bloq_g4: K1: custo da 1a escrita PCM (aloca ~150 KiB sob o spinlock; 1x por BOOT) e das escritas apos reabrir o fluxo (taxa 96/192/48 x4)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_g4 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 27
#passo_s 40
tstart
DS=60
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
# a 1a escrita do boot: tem que ser a PRIMEIRA rodada do 1o boot (nada tocou audio antes)
source $S $1 primeira-b6 $V 6 thread 10
tstep "reabrir a 96 kHz (bloco 6, ciclo 1)"
rig taxa $1/ta-b6-1-96 hz=96000
source $S $1 ab-b6-c1-96k $V 6 thread 8
tstep "reabrir a 192 kHz (bloco 6, ciclo 1)"
rig taxa $1/ta-b6-1-192 hz=192000
source $S $1 ab-b6-c1-192k $V 6 thread 8
tstep "reabrir a 48 kHz (bloco 6, ciclo 1)"
rig taxa $1/ta-b6-1-48 hz=48000
source $S $1 ab-b6-c1-48k $V 6 thread 8
tstep "reabrir a 96 kHz (bloco 6, ciclo 2)"
rig taxa $1/ta-b6-2-96 hz=96000
source $S $1 ab-b6-c2-96k $V 6 thread 8
tstep "reabrir a 192 kHz (bloco 6, ciclo 2)"
rig taxa $1/ta-b6-2-192 hz=192000
source $S $1 ab-b6-c2-192k $V 6 thread 8
tstep "reabrir a 48 kHz (bloco 6, ciclo 2)"
rig taxa $1/ta-b6-2-48 hz=48000
source $S $1 ab-b6-c2-48k $V 6 thread 8
tstep "reabrir a 96 kHz (bloco 6, ciclo 3)"
rig taxa $1/ta-b6-3-96 hz=96000
source $S $1 ab-b6-c3-96k $V 6 thread 8
tstep "reabrir a 192 kHz (bloco 6, ciclo 3)"
rig taxa $1/ta-b6-3-192 hz=192000
source $S $1 ab-b6-c3-192k $V 6 thread 8
tstep "reabrir a 48 kHz (bloco 6, ciclo 3)"
rig taxa $1/ta-b6-3-48 hz=48000
source $S $1 ab-b6-c3-48k $V 6 thread 8
tstep "reabrir a 96 kHz (bloco 6, ciclo 4)"
rig taxa $1/ta-b6-4-96 hz=96000
source $S $1 ab-b6-c4-96k $V 6 thread 8
tstep "reabrir a 192 kHz (bloco 6, ciclo 4)"
rig taxa $1/ta-b6-4-192 hz=192000
source $S $1 ab-b6-c4-192k $V 6 thread 8
tstep "reabrir a 48 kHz (bloco 6, ciclo 4)"
rig taxa $1/ta-b6-4-48 hz=48000
source $S $1 ab-b6-c4-48k $V 6 thread 8
tstep "reabrir a 96 kHz (bloco 64, ciclo 1)"
rig taxa $1/ta-b64-1-96 hz=96000
source $S $1 ab-b64-c1-96k $V 64 thread 8
tstep "reabrir a 192 kHz (bloco 64, ciclo 1)"
rig taxa $1/ta-b64-1-192 hz=192000
source $S $1 ab-b64-c1-192k $V 64 thread 8
tstep "reabrir a 48 kHz (bloco 64, ciclo 1)"
rig taxa $1/ta-b64-1-48 hz=48000
source $S $1 ab-b64-c1-48k $V 64 thread 8
tstep "reabrir a 96 kHz (bloco 64, ciclo 2)"
rig taxa $1/ta-b64-2-96 hz=96000
source $S $1 ab-b64-c2-96k $V 64 thread 8
tstep "reabrir a 192 kHz (bloco 64, ciclo 2)"
rig taxa $1/ta-b64-2-192 hz=192000
source $S $1 ab-b64-c2-192k $V 64 thread 8
tstep "reabrir a 48 kHz (bloco 64, ciclo 2)"
rig taxa $1/ta-b64-2-48 hz=48000
source $S $1 ab-b64-c2-48k $V 64 thread 8
tstep "reabrir a 96 kHz (bloco 64, ciclo 3)"
rig taxa $1/ta-b64-3-96 hz=96000
source $S $1 ab-b64-c3-96k $V 64 thread 8
tstep "reabrir a 192 kHz (bloco 64, ciclo 3)"
rig taxa $1/ta-b64-3-192 hz=192000
source $S $1 ab-b64-c3-192k $V 64 thread 8
tstep "reabrir a 48 kHz (bloco 64, ciclo 3)"
rig taxa $1/ta-b64-3-48 hz=48000
source $S $1 ab-b64-c3-48k $V 64 thread 8
tstep "reabrir a 96 kHz (bloco 64, ciclo 4)"
rig taxa $1/ta-b64-4-96 hz=96000
source $S $1 ab-b64-c4-96k $V 64 thread 8
tstep "reabrir a 192 kHz (bloco 64, ciclo 4)"
rig taxa $1/ta-b64-4-192 hz=192000
source $S $1 ab-b64-c4-192k $V 64 thread 8
tstep "reabrir a 48 kHz (bloco 64, ciclo 4)"
rig taxa $1/ta-b64-4-48 hz=48000
source $S $1 ab-b64-c4-48k $V 64 thread 8
tend bloq_g4 $1/resultado.txt
exit 0
