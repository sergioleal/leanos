# bloq_gh11: bloqueio14 (A/B minimo, UMA variavel: espera por polling H x SEV+WFE HW; ambos com GUARDA ZERO e a mesma sincronia de partida; loopback; 48 kHz, bloco 6, cadeia vazia, G1+G2; N=20 por braco)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh11 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 20 repeticoes por braco, 20 s por rodada; so o ramo ab. Argumentos INLINE (o shell nao separa palavras de variavel). `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 41
#passo_s 35
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/rd.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
tstep "retorno do clique ANTES (taxa >= 9,0/s, 0 perdidos, margem >= 6 dB)"
mkdir $1/preverif_antes
test x$QU = x1 && write $1/preverif_antes/ok.txt qemu
test x$QU = x1 || rig soak $1/preverif_antes so=preverif minimo=33
grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/preverif_antes/ok.txt loopback ok
tinfo preverif_antes "$(grep 'soak_preverif\|soak_taxa\|soak_nivel' $1/preverif_antes/resultado.txt)"
test -f $1/preverif_antes/ok.txt || ck loopback_preverif "test -f $1/preverif_antes/ok.txt"
test -f $1/preverif_antes/ok.txt || tend bloq_gh11 $1/resultado.txt
test -f $1/preverif_antes/ok.txt || exit 0
test -f $1/PARADA.txt || source $S $1 H0-r1 $V 6 off $DS 0 sync=67
test -f $1/PARADA.txt || source $S $1 HW0-r1 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r2 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r2 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r3 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r3 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r4 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r4 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r5 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r5 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r6 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r6 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r7 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r7 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r8 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r8 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r9 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r9 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r10 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r10 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r11 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r11 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r12 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r12 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r13 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r13 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r14 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r14 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r15 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r15 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r16 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r16 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r17 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r17 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r18 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r18 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r19 $V 6 off $DS 0 sync=67
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r19 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 HW0-r20 $V 6 off $DS 0 sync=199
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 H0-r20 $V 6 off $DS 0 sync=67
test -f $1/PARADA.txt && tinfo PARADA "integridade perdida na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"
test -f $1/PARADA.txt && ck integridade_guarda_zero "false"
tend bloq_gh11 $1/resultado.txt
exit 0
