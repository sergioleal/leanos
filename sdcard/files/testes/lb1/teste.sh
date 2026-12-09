# lb1: LINHA DE BASE, fase 1 (no maximo 1 NAM) (lab/docs/PLANO_LINHA_DE_BASE.md e ROTEIRO_LINHA_DE_BASE.md, aprovados pelo usuario
# 2026-12-08 20:19/20:40; divisao em 2 fases 2026-12-09 06:08). 20 celulas na QUANTUM (pos3 usb0 p2, pos1 vazia), S1, guarda 0,
# carga 0, 30 s por celula (+ ~5 s de aquecimento), cadeia no rig (1 thread do processo rig, nucleos 0-2, sem afinidade; escalonador
# intocado). Celulas: 1 vazia (D0), 2.1 NAM (FN), 3.x IR (FIx), 4.x NAM+IR (FNIx), 5.x gate>gain>NAM>IR>eq>delay (FLx), 6/8/10.x =
# 2/4/8 x 5.x em PARALELO somado (FPkXx), 7/9/11.x = 2/4/8 x 5.x em SERIE (FSkXx). Blocos A1,A2,A3,A4 nessa ordem,
# ordem sorteada DENTRO do bloco (semente no degraus.csv). Registro por celula no degraus.csv (pacote, commit, semente, passada,
# topologia, .nbn/.nbi com bytes e SHA-256, taxa_dsp). 1 boot: 48, 96 e 192 kHz nessa ordem (bloco 6/12/24 = 1 microquadro), 2 PASSADAS
# em cada taxa. 96/192: celulas com NAM = cadeia inteira a 48 kHz pelo reamostrador do host (taxa_dsp 48000 q2); so IR = na taxa do
# fluxo. Preverif do retorno antes, a cada taxa, entre as passadas e depois. CSVs em /dados/testes/lb1_hist. `curto` = QEMU.
#passos 176
#passo_s 900
tstart
R=/dados/testes/lb1_hist
mkdir $R
B=A
test -f $R/fim_A.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_A.txt"
test $B = X && tinfo fim "a lb1 ja rodou (fim_A.txt): nada a fazer"
test $B = X && tend lb1 $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "lb1 boot $B (pasta $D)"
tstep "retorno do clique antes (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
tinfo retorno_nivel "$(grep 'INFO soak_nivel' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend lb1 $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
ck modelo "test -f /mesa.nbn"
ck ir_6 "test -f /lb36.nbi"
for p in fn fi1 fi2 fi3 fi4 fi5 fi6 fni1 fni2 fni3 fni4 fni5 fni6 fl1 fl2 fl3 fl4 fl5 fl6 do mkdir /testes/lbpk/$p/models ; cp /mesa.nbn /testes/lbpk/$p/models/mesa.nbn
for p in fi1 fi2 fi3 fi4 fi5 fi6 fni1 fni2 fni3 fni4 fni5 fni6 fl1 fl2 fl3 fl4 fl5 fl6 do mkdir /testes/lbpk/$p/ir
for i in 1 2 3 4 5 6 do cp /lb3$i.nbi /testes/lbpk/fi$i/ir/ir.nbi ; cp /lb3$i.nbi /testes/lbpk/fl$i/ir/ir.nbi ; cp /lb3$i.nbi /testes/lbpk/fni$i/ir/ir.nbi
ck pacotes "test -f /testes/lbpk/fl6/ir/ir.nbi"
S=seg=30
test x$2 = xcurto && S=rapido=1
test x$2 = xcurto && for p in fn fi1 fi2 fi3 fi4 fi5 fi6 fni1 fni2 fni3 fni4 fni5 fni6 fl1 fl2 fl3 fl4 fl5 fl6 do mkdir $D/sim48_$p ; rig sim /testes/lbpk/$p n=300 block=6 hz=48000 resultado=$D/sim48_$p
test x$2 = xcurto && for p in fn fi1 fi2 fi3 fi4 fi5 fi6 fni1 fni2 fni3 fni4 fni5 fni6 fl1 fl2 fl3 fl4 fl5 fl6 do ck sim48_$p "grep -q 'INFO $p' $D/sim48_$p/resultado.txt"
test x$2 = xcurto && for p in fn fi6 fni6 fl1 do mkdir $D/sim96_$p ; rig sim /testes/lbpk/$p n=300 block=12 hz=96000 resultado=$D/sim96_$p
test x$2 = xcurto && for p in fn fi6 fni6 fl1 do ck sim96_$p "grep -q 'INFO $p' $D/sim96_$p/resultado.txt"
test x$2 = xcurto && for p in fn fi6 fni6 fl1 do mkdir $D/sim192_$p ; rig sim /testes/lbpk/$p n=300 block=24 hz=192000 resultado=$D/sim192_$p
test x$2 = xcurto && for p in fn fi6 fni6 fl1 do ck sim192_$p "grep -q 'INFO $p' $D/sim192_$p/resultado.txt"
source /testes/lb1/taxa.sh 48 48000 x$2
test -f $D/parou.txt && tend lb1 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/lb1/taxa.sh 96 96000 x$2
test -f $D/parou.txt && tend lb1 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/lb1/taxa.sh 192 192000 x$2
test -f $D/parou.txt && tend lb1 $1/resultado.txt
test -f $D/parou.txt && exit 0
tstep "retorno do clique depois (pre-verificacao, ~6 s)"
mkdir $D/retorno_fim
test x$2 = xcurto || rig soak $D/retorno_fim so=preverif
tinfo retorno_depois "$(grep 'INFO soak_preverif' $D/retorno_fim/resultado.txt)"
tinfo retorno_depois_nivel "$(grep 'INFO soak_nivel' $D/retorno_fim/resultado.txt)"
info > $D/info_fim.txt
write $R/fim_$B.txt boot $B feito
unset S
tinfo fim "lb1 feita: 48, 96 e 192 kHz, 2 passadas das 20 celulas em cada"
tend lb1 $1/resultado.txt
exit 0
