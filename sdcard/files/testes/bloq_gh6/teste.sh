# bloq_gh6: validacao integrada G1+G2 (recupera=1) com kernel G1; v0, 48 kHz, bloco 6; N = 20 rodadas de 60 s
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh6 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 20
#passo_s 83
tstart
DS=60
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
test x$2 = xba || source $S $1 R-r1 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r1 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r2 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r2 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r3 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r3 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r4 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r4 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r5 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r5 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r6 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r6 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r7 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r7 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r8 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r8 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r9 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r9 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r10 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r10 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r11 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r11 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r12 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r12 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r13 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r13 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r14 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r14 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r15 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r15 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r16 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r16 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r17 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r17 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r18 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r18 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r19 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r19 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 R-r20 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 R-r20 $V 6 thread $DS 1 nucleo=livre recupera=1
tend bloq_gh6 $1/resultado.txt
exit 0
