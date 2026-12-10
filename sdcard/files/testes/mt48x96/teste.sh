# mt48x96: MULTITAXA, 48 kHz NATIVO x 96 kHz com a cadeia a 48 kHz pelo reamostrador do host (taxa_dsp 48000 q2). Plano do Lab (PLANO_MULTITAXA_48X96.md), aprovado pela gestora 2026-12-10.
# QUANTUM (pos3 usb0 p2, pos1 vazia), S1, guarda 0, carga 0, 30 s por celula. Celulas: D0,FN,FNI1,FNI4,FL1,FS2X1,FS4X1 (1/2/4 cadeias; grupo 8 fora).
# Por taxa (48 e 96 kHz): 2 passadas x 2 bracos (saida PROCESSADA = padrao do codigo, e saida=original no mesmo boot). 3 boots (A: 48,96 proc primeiro; B: 96,48 orig primeiro; C: como A). Preverif do retorno antes, entre e depois.
#passos 14
#passo_s 900
tstart
R=/dados/testes/mtb
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_C.txt"
test $B = X && tinfo fim "a mt48x96 ja rodou os 3 boots (fim_C.txt): nada a fazer"
test $B = X && tend mt48x96 $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "mt48x96 boot $B (pasta $D)"
tstep "retorno do clique antes (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
tinfo retorno_nivel "$(grep 'INFO soak_nivel' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend mt48x96 $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
ck modelo "test -f /mesa.nbn"
ck ir_6 "test -f /lb36.nbi"
for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do mkdir /testes/lbpk/$p/models ; cp /mesa.nbn /testes/lbpk/$p/models/mesa.nbn
for p in fni1 fni4 fl1 fs2x1 fs4x1 do mkdir /testes/lbpk/$p/ir
cp /lb31.nbi /testes/lbpk/fni1/ir/ir.nbi ; cp /lb34.nbi /testes/lbpk/fni4/ir/ir.nbi ; cp /lb31.nbi /testes/lbpk/fl1/ir/ir.nbi ; cp /lb31.nbi /testes/lbpk/fs2x1/ir/ir.nbi ; cp /lb31.nbi /testes/lbpk/fs4x1/ir/ir.nbi
ck pacotes "test -f /testes/lbpk/fs4x1/ir/ir.nbi"
S=seg=30
test x$2 = xcurto && S=rapido=1
test x$2 = xcurto && for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do mkdir $D/sim48_$p ; rig sim /testes/lbpk/$p n=300 block=6 hz=48000 resultado=$D/sim48_$p
test x$2 = xcurto && for p in fn fni1 fni4 fl1 fs2x1 fs4x1 do ck sim48_$p "grep -q 'INFO $p' $D/sim48_$p/resultado.txt"
# ordem das taxas alterna por boot (A: 48,96; B: 96,48; C: 48,96) para separar taxa de efeito de corrida
O=po
test $B = B && O=op
T1=48
H1=48000
T2=96
H2=96000
test $B = B && T1=96
test $B = B && H1=96000
test $B = B && T2=48
test $B = B && H2=48000
source /testes/mt48x96/taxa.sh $T1 $H1 x$2 $O
test -f $D/parou.txt && tend mt48x96 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/mt48x96/taxa.sh $T2 $H2 x$2 $O
test -f $D/parou.txt && tend mt48x96 $1/resultado.txt
test -f $D/parou.txt && exit 0
tstep "retorno do clique depois (pre-verificacao, ~6 s)"
mkdir $D/retorno_fim
test x$2 = xcurto || rig soak $D/retorno_fim so=preverif
tinfo retorno_depois "$(grep 'INFO soak_preverif' $D/retorno_fim/resultado.txt)"
tinfo retorno_depois_nivel "$(grep 'INFO soak_nivel' $D/retorno_fim/resultado.txt)"
info > $D/info_fim.txt
write $R/fim_$B.txt boot $B feito
unset S
test $B = C && tinfo fim "boot C feito: os 3 boots da mt48x96 rodaram (48 e 96 kHz, 2 passadas x 2 bracos das 7 celulas em cada)"
test $B = C || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
tend mt48x96 $1/resultado.txt
test $B = C || test x$2 = xcurto || sleep 2
test $B = C || test x$2 = xcurto || reboot
exit 0
