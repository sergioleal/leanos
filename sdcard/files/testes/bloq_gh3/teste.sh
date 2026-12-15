# bloq_gh3: GH3 (#0285): sair do nucleo 3 antes de medir; A padrao/livre, D lat_antes+fora3, E padrao+fora3; v0, 48 kHz, bloco 6; N = 10 por braco nesta sessao (20 com gh3 + gh3b); log por volta com quadros lidos
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh3 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 30
#passo_s 43
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
test x$2 = xba || source $S $1 D-r1 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r1 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r1 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 A-r1 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 E-r1 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 D-r1 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r2 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r2 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r2 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 D-r2 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 A-r2 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 E-r2 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r3 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r3 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r3 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 E-r3 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 D-r3 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 A-r3 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r4 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r4 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r4 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 A-r4 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 E-r4 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 D-r4 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r5 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r5 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r5 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 D-r5 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 A-r5 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 E-r5 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r6 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r6 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r6 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 E-r6 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 D-r6 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 A-r6 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r7 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r7 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r7 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 A-r7 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 E-r7 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 D-r7 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r8 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r8 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r8 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 D-r8 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 A-r8 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 E-r8 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r9 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r9 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r9 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 E-r9 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 D-r9 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba && source $S $1 A-r9 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 D-r10 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
test x$2 = xba || source $S $1 E-r10 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba || source $S $1 A-r10 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 A-r10 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 E-r10 $V 6 thread $DS 1 nucleo=fora3 x=0
test x$2 = xba && source $S $1 D-r10 $V 6 thread $DS 1 nucleo=fora3 ordem=lat_antes
tend bloq_gh3 $1/resultado.txt
exit 0
