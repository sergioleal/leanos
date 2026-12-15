# bloq_gh9: bloqueio12 (validacao fisica da sincronia nucleo 3<->2): C x E x H x H1 x H2 com loopback; Quantum ES 2, 48 kHz, bloco 6, cadeia vazia (v0), G1+G2; N = 20 por braco, rodadas de 20 s
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh9 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 20 repeticoes por braco (5 bracos), 20 s por rodada; so o ramo ab (limite de 12 KB do script). `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 108
#passo_s 43
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/rm.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
tstep "retorno do clique ANTES (pre-verificacao do loopback, ~6 s; >= 33 e 0 perdidos)"
mkdir $1/preverif_antes
test x$3 = xcurto && write $1/preverif_antes/ok.txt qemu sem aparelho
test x$3 = xcurto || rig soak $1/preverif_antes so=preverif minimo=33
grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/preverif_antes/ok.txt loopback ok
tinfo preverif_antes "$(grep 'INFO soak_preverif' $1/preverif_antes/resultado.txt)"
test -f $1/preverif_antes/ok.txt || tinfo preverif_falha "$(grep 'FALHA\|MANUAL' $1/preverif_antes/resultado.txt)"
test -f $1/preverif_antes/ok.txt || ck loopback_preverif "test -f $1/preverif_antes/ok.txt"
test -f $1/preverif_antes/ok.txt || tend bloq_gh9 $1/resultado.txt
test -f $1/preverif_antes/ok.txt || exit 0
source $S $1 E-r1 $V 6 thread $DS 1 recupera=1 partida=espera
source $S $1 H-r1 $V 6 thread $DS 1 recupera=1 sync=3
source $S $1 H1-r1 $V 6 thread $DS 1 recupera=1 sync=1
source $S $1 H2-r1 $V 6 thread $DS 1 recupera=1 sync=2
source $S $1 C-r1 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r2 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r2 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r2 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r2 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r2 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r3 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r3 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r3 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r3 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r3 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r4 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r4 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r4 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r4 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r4 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r5 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r5 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r5 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r5 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r5 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r6 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r6 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r6 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r6 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r6 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r7 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r7 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r7 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r7 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r7 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r8 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r8 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r8 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r8 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r8 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r9 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r9 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r9 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r9 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r9 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r10 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r10 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r10 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r10 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r10 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r11 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r11 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r11 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r11 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r11 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r12 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r12 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r12 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r12 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r12 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r13 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r13 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r13 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r13 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r13 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r14 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r14 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r14 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r14 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r14 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r15 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r15 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r15 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r15 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r15 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r16 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r16 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r16 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r16 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r16 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r17 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r17 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r17 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r17 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r17 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r18 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r18 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r18 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 H2-r18 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r18 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r19 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 C-r19 $V 6 thread $DS 1 recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r19 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r19 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 H1-r19 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H2-r20 $V 6 thread $DS 1 recupera=1 sync=2
test x$3 = xcurto || source $S $1 H1-r20 $V 6 thread $DS 1 recupera=1 sync=1
test x$3 = xcurto || source $S $1 H-r20 $V 6 thread $DS 1 recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r20 $V 6 thread $DS 1 recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r20 $V 6 thread $DS 1 recupera=1 x=0
tstep "retorno do clique DEPOIS (pre-verificacao do loopback)"
mkdir $1/preverif_depois
test x$3 = xcurto || rig soak $1/preverif_depois so=preverif minimo=33
tinfo preverif_depois "$(grep 'INFO soak_preverif\|FALHA' $1/preverif_depois/resultado.txt)"
tstep "ping entre nucleos (custo e jitter de acordar a thread USB)"
mkdir $1/ping
test x$3 = xcurto || rig ping $1/ping pings=2000
tinfo ping "$(grep 'ping_' $1/ping/resultado.txt)"
tend bloq_gh9 $1/resultado.txt
exit 0
