# bloq_gh7: P0 (nivel de partida e residuos): kernel G1, recupera=1; L livre x G guarda; v0, 48 kHz, bloco 6; N = 20 por braco, rodadas de 20 s
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh7 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 40
#passo_s 43
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
test x$2 = xba || source $S $1 G-r1 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r1 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r1 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r1 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r2 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r2 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r2 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r2 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r3 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r3 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r3 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r3 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r4 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r4 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r4 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r4 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r5 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r5 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r5 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r5 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r6 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r6 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r6 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r6 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r7 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r7 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r7 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r7 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r8 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r8 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r8 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r8 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r9 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r9 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r9 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r9 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r10 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r10 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r10 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r10 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r11 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r11 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r11 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r11 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r12 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r12 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r12 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r12 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r13 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r13 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r13 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r13 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r14 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r14 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r14 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r14 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r15 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r15 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r15 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r15 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r16 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r16 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r16 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r16 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r17 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r17 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r17 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r17 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r18 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r18 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r18 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r18 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r19 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r19 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 L-r19 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba && source $S $1 G-r19 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba || source $S $1 L-r20 $V 6 thread $DS 1 nucleo=livre recupera=1
test x$2 = xba || source $S $1 G-r20 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 G-r20 $V 6 thread $DS 1 nucleo=guarda recupera=1
test x$2 = xba && source $S $1 L-r20 $V 6 thread $DS 1 nucleo=livre recupera=1
tend bloq_gh7 $1/resultado.txt
exit 0
