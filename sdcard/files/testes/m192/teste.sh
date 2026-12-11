# m192: 48 / 96 / 192 kHz com a cadeia a 48 kHz (taxa_dsp 48000 q2 do host a 96 e 192 kHz; 48 kHz nativo). Plano do Lab (PLANO_192KHZ_108CELULAS.md); RASCUNHO do Lab, a montar pela Gestora.
# QUANTUM (pos3 usb0 p2, pos1 vazia), S1, guarda 0, carga 0, 30 s por celula. Celulas: D0, FN, FL1 (os pacotes lbpk do #0247). Por taxa: 2 passadas x 2 bracos (processada e saida=original).
# 3 boots: taxas em quadrado latino (A: 48,96,192; B: 96,192,48; C: 192,48,96); bracos (A: proc primeiro; B: orig primeiro; C: proc primeiro). 36 celulas por boot, ~32-38 min.
#passos 18
#passo_s 900
tstart
R=/dados/testes/m19
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_C.txt"
test $B = X && tinfo fim "a m192 ja rodou os 3 boots (fim_C.txt): nada a fazer"
test $B = X && tend m192 $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "m192 boot $B (pasta $D)"
tstep "retorno do clique antes (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
tinfo retorno_nivel "$(grep 'INFO soak_nivel' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend m192 $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
ck modelo "test -f /mesa.nbn"
ck ir_1 "test -f /lb31.nbi"
for p in fn fl1 do mkdir /testes/lbpk/$p/models ; cp /mesa.nbn /testes/lbpk/$p/models/mesa.nbn
mkdir /testes/lbpk/fl1/ir
cp /lb31.nbi /testes/lbpk/fl1/ir/ir.nbi
ck pacotes "test -f /testes/lbpk/fl1/ir/ir.nbi"
S=seg=30
test x$2 = xcurto && S=rapido=1
test x$2 = xcurto && for p in fn fl1 do mkdir $D/sim48_$p ; rig sim /testes/lbpk/$p n=300 block=6 hz=48000 resultado=$D/sim48_$p
test x$2 = xcurto && for p in fn fl1 do mkdir $D/sim96_$p ; rig sim /testes/lbpk/$p n=300 block=12 hz=96000 resultado=$D/sim96_$p
test x$2 = xcurto && for p in fn fl1 do mkdir $D/sim192_$p ; rig sim /testes/lbpk/$p n=300 block=24 hz=192000 resultado=$D/sim192_$p
test x$2 = xcurto && for p in fn fl1 do ck sim48_$p "grep -q 'INFO $p' $D/sim48_$p/resultado.txt"
test x$2 = xcurto && for p in fn fl1 do ck sim96_$p "grep -q 'INFO $p' $D/sim96_$p/resultado.txt"
test x$2 = xcurto && for p in fn fl1 do ck sim192_$p "grep -q 'INFO $p' $D/sim192_$p/resultado.txt"
# quadrado latino das taxas e ordem dos bracos por boot (A: 48,96,192 po; B: 96,192,48 op; C: 192,48,96 po)
O=po
T1=48
H1=48000
T2=96
H2=96000
T3=192
H3=192000
test $B = B && O=op
test $B = B && T1=96
test $B = B && H1=96000
test $B = B && T2=192
test $B = B && H2=192000
test $B = B && T3=48
test $B = B && H3=48000
test $B = C && T1=192
test $B = C && H1=192000
test $B = C && T2=48
test $B = C && H2=48000
test $B = C && T3=96
test $B = C && H3=96000
source /testes/m192/taxa.sh $T1 $H1 x$2 $O
test -f $D/parou.txt && tend m192 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/m192/taxa.sh $T2 $H2 x$2 $O
test -f $D/parou.txt && tend m192 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/m192/taxa.sh $T3 $H3 x$2 $O
test -f $D/parou.txt && tend m192 $1/resultado.txt
test -f $D/parou.txt && exit 0
tstep "retorno do clique depois (pre-verificacao, ~6 s)"
mkdir $D/retorno_fim
test x$2 = xcurto || rig soak $D/retorno_fim so=preverif
tinfo retorno_depois "$(grep 'INFO soak_preverif' $D/retorno_fim/resultado.txt)"
tinfo retorno_depois_nivel "$(grep 'INFO soak_nivel' $D/retorno_fim/resultado.txt)"
info > $D/info_fim.txt
write $R/fim_$B.txt boot $B feito
unset S
test $B = C && tinfo fim "boot C feito: os 3 boots da m192 rodaram (48, 96 e 192 kHz, 2 passadas x 2 bracos das 3 celulas em cada)"
test $B = C || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
tend m192 $1/resultado.txt
test $B = C || test x$2 = xcurto || sleep 2
test $B = C || test x$2 = xcurto || reboot
exit 0
