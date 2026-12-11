# mt96x192: MULTITAXA 96 x 192 kHz: transporte USB a 96 kHz (12 quadros/microquadro, reamostragem 2:1 e 1:2) x 192 kHz (24 quadros, 4:1 e 1:4), DSP NAM/IR a 48 kHz (6 quadros, taxa_dsp 48000 q2 do host). Plano do Lab (PLANO_MULTITAXA_96X192.md); RASCUNHO, a montar pela Gestora.
# QUANTUM (pos3 usb0 p2, pos1 vazia), S1, guarda 0, carga 0, 30 s por celula, 1 thread (rig), mesmos pacotes lbpk/modelo/IR do #0247. Celulas: D0 (sem reamostragem, controle), FN, FNI1, FNI4, FL1, FS2X1, FS4X1 (serie). Sem 48 kHz no pacote (o 48 nativo e historico do #0247).
# Por taxa: 2 passadas x 2 bracos (processada = padrao do codigo, e saida=original). 3 boots: taxas A: 96,192; B: 192,96; C: 96,192 (bracos A: proc primeiro; B: orig primeiro; C: proc primeiro). 56 celulas por boot, ~46-52 min.
#passos 12
#passo_s 900
tstart
R=/dados/testes/mx
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_C.txt"
test $B = X && tinfo fim "a mt96x192 ja rodou os 3 boots (fim_C.txt): nada a fazer"
test $B = X && tend mt96x192 $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "mt96x192 boot $B (pasta $D)"
tstep "retorno do clique antes (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
tinfo retorno_nivel "$(grep 'INFO soak_nivel' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend mt96x192 $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
ck modelo "test -f /mesa.nbn"
ck ir_6 "test -f /lb36.nbi"
for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do mkdir /testes/lbpk/$p/models ; cp /mesa.nbn /testes/lbpk/$p/models/mesa.nbn
for p in fni1 fni4 fl1 fs2x1 fs4x1 do mkdir /testes/lbpk/$p/ir
cp /lb31.nbi /testes/lbpk/fni1/ir/ir.nbi ; cp /lb34.nbi /testes/lbpk/fni4/ir/ir.nbi ; cp /lb31.nbi /testes/lbpk/fl1/ir/ir.nbi ; cp /lb31.nbi /testes/lbpk/fs2x1/ir/ir.nbi ; cp /lb31.nbi /testes/lbpk/fs4x1/ir/ir.nbi
ck pacotes "test -f /testes/lbpk/fs4x1/ir/ir.nbi"
S=seg=30
test x$2 = xcurto && S=rapido=1
test x$2 = xcurto && for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do mkdir $D/sim96_$p ; rig sim /testes/lbpk/$p n=300 block=12 hz=96000 resultado=$D/sim96_$p
test x$2 = xcurto && for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do mkdir $D/sim192_$p ; rig sim /testes/lbpk/$p n=300 block=24 hz=192000 resultado=$D/sim192_$p
test x$2 = xcurto && for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do ck sim96_$p "grep -q 'INFO $p' $D/sim96_$p/resultado.txt"
test x$2 = xcurto && for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do ck sim192_$p "grep -q 'INFO $p' $D/sim192_$p/resultado.txt"
# ordem das taxas e dos bracos por boot (A: 96,192 po; B: 192,96 op; C: 96,192 po)
O=po
T1=96
H1=96000
T2=192
H2=192000
test $B = B && O=op
test $B = B && T1=192
test $B = B && H1=192000
test $B = B && T2=96
test $B = B && H2=96000
source /testes/mt96x192/taxa.sh $T1 $H1 x$2 $O
test -f $D/parou.txt && tend mt96x192 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/mt96x192/taxa.sh $T2 $H2 x$2 $O
test -f $D/parou.txt && tend mt96x192 $1/resultado.txt
test -f $D/parou.txt && exit 0
tstep "retorno do clique depois (pre-verificacao, ~6 s)"
mkdir $D/retorno_fim
test x$2 = xcurto || rig soak $D/retorno_fim so=preverif
tinfo retorno_depois "$(grep 'INFO soak_preverif' $D/retorno_fim/resultado.txt)"
tinfo retorno_depois_nivel "$(grep 'INFO soak_nivel' $D/retorno_fim/resultado.txt)"
info > $D/info_fim.txt
write $R/fim_$B.txt boot $B feito
unset S
test $B = C && tinfo fim "boot C feito: os 3 boots da mt96x192 rodaram (96 e 192 kHz, 2 passadas x 2 bracos das 7 celulas em cada)"
test $B = C || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
tend mt96x192 $1/resultado.txt
test $B = C || test x$2 = xcurto || sleep 2
test $B = C || test x$2 = xcurto || reboot
exit 0
