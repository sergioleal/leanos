# bloq_gh1: H1 do #0276: sem guarda (nucleo=livre) x guarda do nucleo 2 (nucleo=guarda) x audio_latency antes de rt(true) (ordem=lat_antes); v0, 48 kHz, bloco 6; N = 20 por condicao
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh1 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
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
test x$2 = xba || source $S $1 guarda-r1 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r1 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r1 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 livre-r1 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r1 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r1 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r2 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r2 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r2 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 guarda-r2 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r2 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r2 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r3 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r3 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r3 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 latantes-r3 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r3 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r3 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r4 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r4 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r4 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 livre-r4 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r4 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r4 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r5 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r5 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r5 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 guarda-r5 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r5 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r5 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r6 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r6 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r6 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 latantes-r6 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r6 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r6 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r7 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r7 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r7 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 livre-r7 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r7 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r7 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r8 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r8 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r8 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 guarda-r8 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r8 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r8 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r9 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r9 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r9 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 latantes-r9 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r9 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r9 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r10 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r10 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r10 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 livre-r10 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r10 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r10 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r11 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r11 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r11 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 guarda-r11 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r11 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r11 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r12 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r12 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r12 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 latantes-r12 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r12 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r12 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r13 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r13 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r13 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 livre-r13 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r13 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r13 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r14 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r14 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r14 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 guarda-r14 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r14 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r14 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r15 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r15 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r15 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 latantes-r15 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r15 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r15 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r16 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r16 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r16 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 livre-r16 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r16 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r16 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r17 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r17 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r17 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 guarda-r17 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r17 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r17 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r18 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r18 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r18 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 latantes-r18 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r18 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r18 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r19 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r19 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r19 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 livre-r19 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r19 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba && source $S $1 guarda-r19 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba || source $S $1 latantes-r20 $V 6 thread $DS 1 ordem=lat_antes x=0
test x$2 = xba || source $S $1 livre-r20 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba || source $S $1 guarda-r20 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 guarda-r20 $V 6 thread $DS 1 nucleo=guarda x=0
test x$2 = xba && source $S $1 livre-r20 $V 6 thread $DS 1 nucleo=livre x=0
test x$2 = xba && source $S $1 latantes-r20 $V 6 thread $DS 1 ordem=lat_antes x=0
tend bloq_gh1 $1/resultado.txt
exit 0
