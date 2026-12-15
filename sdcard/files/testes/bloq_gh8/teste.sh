# bloq_gh8: P0 bloqueio11 (marcos de kernel da partida; H-S1): C controle x E partida=espera; kernel G1+marcos, recupera=1; v0, 48 kHz, bloco 6; N = 20 por braco, rodadas de 20 s
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh8 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 60
#passo_s 43
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
test x$2 = xba || source $S $1 E-r1 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r1 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r1 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 C-r1 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r1 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r1 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r2 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r2 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r2 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 E-r2 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r2 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r2 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r3 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r3 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r3 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 T-r3 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r3 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r3 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r4 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r4 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r4 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 C-r4 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r4 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r4 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r5 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r5 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r5 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 E-r5 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r5 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r5 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r6 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r6 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r6 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 T-r6 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r6 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r6 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r7 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r7 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r7 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 C-r7 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r7 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r7 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r8 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r8 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r8 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 E-r8 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r8 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r8 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r9 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r9 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r9 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 T-r9 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r9 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r9 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r10 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r10 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r10 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 C-r10 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r10 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r10 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r11 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r11 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r11 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 E-r11 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r11 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r11 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r12 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r12 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r12 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 T-r12 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r12 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r12 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r13 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r13 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r13 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 C-r13 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r13 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r13 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r14 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r14 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r14 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 E-r14 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r14 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r14 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r15 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r15 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r15 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 T-r15 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r15 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r15 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r16 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r16 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r16 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 C-r16 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r16 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r16 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r17 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r17 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r17 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 E-r17 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r17 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r17 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r18 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r18 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r18 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 T-r18 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r18 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r18 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r19 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r19 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r19 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 C-r19 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r19 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba && source $S $1 E-r19 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba || source $S $1 T-r20 $V 6 thread $DS 1 recupera=1 trava=mede
test x$2 = xba || source $S $1 C-r20 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba || source $S $1 E-r20 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 E-r20 $V 6 thread $DS 1 recupera=1 partida=espera
test x$2 = xba && source $S $1 C-r20 $V 6 thread $DS 1 recupera=1 x=0
test x$2 = xba && source $S $1 T-r20 $V 6 thread $DS 1 recupera=1 trava=mede
tend bloq_gh8 $1/resultado.txt
exit 0
