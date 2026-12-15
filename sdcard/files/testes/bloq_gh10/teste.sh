# bloq_gh10: bloqueio13 (cadeia medida com saida_db=38; carimbo da 1a leitura em todos os bracos; cliques por CSV; guarda 1000/500/250/125 us no H): E, H, HW, HL, C(4), G500, G250, G125; loopback; 48 kHz, bloco 6, v0, G1+G2
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh10 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 20 repeticoes por braco (HL 10, C 4), 20 s por rodada; so o ramo ab (limite de 12 KB do script). `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 138
#passo_s 35
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/rm.sh
V=/testes/bloqueio/pk/v0
P="$V 6 thread $DS 1"
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
tstep "retorno do clique ANTES (taxa >= 9,0/s, 0 perdidos, margem >= 6 dB)"
mkdir $1/preverif_antes
test x$QU = x1 && write $1/preverif_antes/ok.txt qemu
test x$QU = x1 || rig soak $1/preverif_antes so=preverif minimo=33
grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/preverif_antes/ok.txt loopback ok
tinfo preverif_antes "$(grep 'soak_preverif\|soak_taxa\|soak_nivel' $1/preverif_antes/resultado.txt)"
test -f $1/preverif_antes/ok.txt || ck loopback_preverif "test -f $1/preverif_antes/ok.txt"
test -f $1/preverif_antes/ok.txt || tend bloq_gh10 $1/resultado.txt
test -f $1/preverif_antes/ok.txt || exit 0
tstep "CHK: malha PELA CADEIA com saida_db=38 (H-GANHO)"
source $S $1 CHK-r0 $P recupera=1 sync=3
tinfo chk "$(grep 'malha_cliques\|vivo_clip\|malha_tabela' $1/CHK-r0/resultado.txt)"
test x$QU = x1 && write $1/chk_ok.txt qemu
test x$QU = x1 || grep -q 'FALHA malha_cliques' $1/CHK-r0/resultado.txt || write $1/chk_ok.txt cadeia mediu
test -f $1/chk_ok.txt || ck malha_cadeia_mediu "test -f $1/chk_ok.txt"
test -f $1/chk_ok.txt || tend bloq_gh10 $1/resultado.txt
test -f $1/chk_ok.txt || exit 0
source $S $1 E-r1 $P recupera=1 partida=espera
source $S $1 H-r1 $P recupera=1 sync=3
source $S $1 HW-r1 $P recupera=1 sync=7
source $S $1 HL-r1 $P recupera=1 sync=11
source $S $1 G500-r1 $P recupera=1 sync=19
source $S $1 G250-r1 $P recupera=1 sync=35
source $S $1 G125-r1 $P recupera=1 sync=51
source $S $1 C-r1 $P recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r2 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r2 $P recupera=1 x=0
test x$3 = xcurto || source $S $1 G125-r2 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r2 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r2 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HL-r2 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 HW-r2 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r2 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r3 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 HL-r3 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 G500-r3 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r3 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r3 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 C-r3 $P recupera=1 x=0
test x$3 = xcurto || source $S $1 E-r3 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r3 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r4 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r4 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r4 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 C-r4 $P recupera=1 x=0
test x$3 = xcurto || source $S $1 G125-r4 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r4 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r4 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HL-r4 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 G250-r5 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r5 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r5 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r5 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r5 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 HL-r5 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 G500-r5 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r6 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r6 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HL-r6 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 HW-r6 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r6 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r6 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 G125-r6 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r7 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r7 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r7 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 HL-r7 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 G500-r7 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r7 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r7 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r8 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 G125-r8 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r8 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r8 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HL-r8 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 HW-r8 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r8 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r9 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 HL-r9 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 G500-r9 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r9 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r9 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r9 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r9 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r10 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r10 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r10 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 G125-r10 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r10 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r10 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HL-r10 $P recupera=1 sync=11
test x$3 = xcurto || source $S $1 G125-r11 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r11 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r11 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r11 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 G500-r11 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r11 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r12 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r12 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r12 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HW-r12 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r12 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r12 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r13 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r13 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 G500-r13 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r13 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r13 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r13 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r14 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r14 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 G125-r14 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r14 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r14 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HW-r14 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 G500-r15 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r15 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r15 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r15 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r15 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r15 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 G500-r16 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HW-r16 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r16 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r16 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 G125-r16 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r16 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r17 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r17 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r17 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r17 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 G500-r17 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r17 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r18 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r18 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r18 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HW-r18 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 H-r18 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r18 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r19 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 HW-r19 $P recupera=1 sync=7
test x$3 = xcurto || source $S $1 G500-r19 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 G250-r19 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G125-r19 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 E-r19 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 H-r20 $P recupera=1 sync=3
test x$3 = xcurto || source $S $1 E-r20 $P recupera=1 partida=espera
test x$3 = xcurto || source $S $1 G125-r20 $P recupera=1 sync=51
test x$3 = xcurto || source $S $1 G250-r20 $P recupera=1 sync=35
test x$3 = xcurto || source $S $1 G500-r20 $P recupera=1 sync=19
test x$3 = xcurto || source $S $1 HW-r20 $P recupera=1 sync=7
tstep "retorno do clique DEPOIS"
mkdir $1/preverif_depois
test x$QU = x1 || rig soak $1/preverif_depois so=preverif minimo=33
tinfo preverif_depois "$(grep 'soak_preverif\|soak_taxa\|FALHA' $1/preverif_depois/resultado.txt)"
tstep "ping entre nucleos"
mkdir $1/ping
test x$QU = x1 || rig ping $1/ping pings=2000
tinfo ping "$(grep 'ping_' $1/ping/resultado.txt)"
tend bloq_gh10 $1/resultado.txt
exit 0
