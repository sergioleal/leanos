# lb1r: LINHA DE BASE, repeticao das celulas da fase 1 sem round trip valido na #0228 (lab/docs/PLANO_LINHA_DE_BASE.md e ROTEIRO_LINHA_DE_BASE.md, aprovados pelo usuario
# 2026-12-08 20:19/20:40; divisao em 2 fases 2026-12-09 06:08). 13 celulas na QUANTUM (pos3 usb0 p2, pos1 vazia), S1, guarda 0,
# carga 0, 30 s por celula (+ ~5 s de aquecimento), cadeia no rig (1 thread do processo rig, nucleos 0-2, sem afinidade; escalonador
# intocado). Celulas: 1 vazia (D0), 2.1 NAM (FN), 3.x IR (FIx), 4.x NAM+IR (FNIx), 5.x gate>gain>NAM>IR>eq>delay (FLx), 6/8/10.x =
# 2/4/8 x 5.x em PARALELO somado (FPkXx), 7/9/11.x = 2/4/8 x 5.x em SERIE (FSkXx). Blocos R1 nessa ordem,
# ordem sorteada DENTRO do bloco (semente no degraus.csv). Registro por celula no degraus.csv (pacote, commit, semente, passada,
# topologia, .nbn/.nbi com bytes e SHA-256, taxa_dsp). 1 boot: 48, 96 e 192 kHz nessa ordem (bloco 6/12/24 = 1 microquadro), 2 PASSADAS
# em cada taxa. 96/192: celulas com NAM = cadeia inteira a 48 kHz pelo reamostrador do host (taxa_dsp 48000 q2); so IR = na taxa do
# fluxo. Preverif do retorno antes, a cada taxa, entre as passadas e depois. CSVs em /dados/testes/lb1r_hist. `curto` = QEMU.
#passos 98
#passo_s 900
tstart
R=/dados/testes/lb1r_hist
mkdir $R
B=A
test -f $R/fim_A.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_A.txt"
test $B = X && tinfo fim "a lb1r ja rodou (fim_A.txt): nada a fazer"
test $B = X && tend lb1r $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "lb1r boot $B (pasta $D)"
tstep "retorno do clique antes (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
tinfo retorno_nivel "$(grep 'INFO soak_nivel' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend lb1r $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
ck modelo "test -f /mesa.nbn"
ck ir_6 "test -f /lb36.nbi"
for p in fn fi1 fi2 fi3 fi4 fi5 fi6 fni3 fl3 fl5 do mkdir /testes/lbpk/$p/models ; cp /mesa.nbn /testes/lbpk/$p/models/mesa.nbn
for p in fi1 fi2 fi3 fi4 fi5 fi6 fl1 fl2 fl3 fl4 fl5 fl6 fni1 fni2 fni3 fni4 fni5 fni6 do mkdir /testes/lbpk/$p/ir
for i in 1 2 3 4 5 6 do cp /lb3$i.nbi /testes/lbpk/fi$i/ir/ir.nbi ; cp /lb3$i.nbi /testes/lbpk/fl$i/ir/ir.nbi ; cp /lb3$i.nbi /testes/lbpk/fni$i/ir/ir.nbi
ck pacotes "test -f /testes/lbpk/fl5/ir/ir.nbi"
S=seg=30
test x$2 = xcurto && S=rapido=1
test x$2 = xcurto && for p in fn fi1 fi2 fi3 fi4 fi5 fi6 fni3 fl3 fl5 do mkdir $D/sim48_$p ; rig sim /testes/lbpk/$p n=300 block=6 hz=48000 resultado=$D/sim48_$p
test x$2 = xcurto && for p in fn fi1 fi2 fi3 fi4 fi5 fi6 fni3 fl3 fl5 do ck sim48_$p "grep -q 'INFO $p' $D/sim48_$p/resultado.txt"
test x$2 = xcurto && for p in fn fi6 do mkdir $D/sim96_$p ; rig sim /testes/lbpk/$p n=300 block=12 hz=96000 resultado=$D/sim96_$p
test x$2 = xcurto && for p in fn fi6 do ck sim96_$p "grep -q 'INFO $p' $D/sim96_$p/resultado.txt"
test x$2 = xcurto && for p in fn fi6 do mkdir $D/sim192_$p ; rig sim /testes/lbpk/$p n=300 block=24 hz=192000 resultado=$D/sim192_$p
test x$2 = xcurto && for p in fn fi6 do ck sim192_$p "grep -q 'INFO $p' $D/sim192_$p/resultado.txt"
C=D0,D0G,FN,FNG,FI1,FI2,FI3,FI4,FI5,FI6,FNI3,FL3,FL5
source /testes/lb1r/taxa.sh 48 48000 x$2
test -f $D/parou.txt && tend lb1r $1/resultado.txt
test -f $D/parou.txt && exit 0
C=D0,D0G,FN,FNG,FI1,FI2,FI3,FI4,FI5,FI6,FNI3,FL3,FL5
source /testes/lb1r/taxa.sh 96 96000 x$2
test -f $D/parou.txt && tend lb1r $1/resultado.txt
test -f $D/parou.txt && exit 0
C=D0,D0G,FN,FNG,FI1,FI2,FI3,FI4,FI5,FI6,FNI3,FL3,FL5
source /testes/lb1r/taxa.sh 192 192000 x$2
test -f $D/parou.txt && tend lb1r $1/resultado.txt
test -f $D/parou.txt && exit 0
tstep "retorno do clique depois (pre-verificacao, ~6 s)"
mkdir $D/retorno_fim
test x$2 = xcurto || rig soak $D/retorno_fim so=preverif
tinfo retorno_depois "$(grep 'INFO soak_preverif' $D/retorno_fim/resultado.txt)"
tinfo retorno_depois_nivel "$(grep 'INFO soak_nivel' $D/retorno_fim/resultado.txt)"
info > $D/info_fim.txt
write $R/fim_$B.txt boot $B feito
unset S
tinfo fim "lb1r feita: 48, 96 e 192 kHz, 2 passadas das 13 celulas em cada"
tend lb1r $1/resultado.txt
exit 0
