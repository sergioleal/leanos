# acfg1: AutoCfg, bloco 1 (lab/docs/PLANO_AUTOCFG_BLOCO1.md, congelado e aprovado pelo usuario em 2026-12-12). Por boot (A, B, C; o Pi reinicia sozinho entre eles): o AutoCfg escolhe taxa/modo/threads para A (vazia), B (NAM Full), D (cadeia musical), F (2 independentes) e G (4 independentes) (`autoconf bloco1=`), e os CONTROLES fixos (cel.sh) medem as alternativas que a poda deixou de fora. Boots A e C: AutoCfg primeiro; boot B: controles primeiro. threads 2 = pacote lbpk2 (mesmas celulas + `threads 2`). Argumento 2 = curto: prova do encanamento no QEMU (sem audio; nada do QEMU decide).
#passos 11
#passo_s 1800
tstart
R=/dados/testes/ax
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_C.txt"
test $B = X && tinfo fim "a acfg1 ja rodou os 3 boots (fim_C.txt): nada a fazer"
test $B = X && tend acfg1 $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "acfg1 boot $B (pasta $D)"
tstep "retorno do clique antes (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
tinfo retorno_nivel "$(grep 'INFO soak_nivel' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend acfg1 $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
ck modelo "test -f /mesa.nbn"
ck ir_1 "test -f /lb31.nbi"
for p in fn fl1 fp2x1 fp4x1 do mkdir /testes/lbpk/$p/models ; cp /mesa.nbn /testes/lbpk/$p/models/mesa.nbn
for p in fl1 fp2x1 fp4x1 do mkdir /testes/lbpk/$p/ir ; cp /lb31.nbi /testes/lbpk/$p/ir/ir.nbi
for p in fp2x1 fp4x1 do mkdir /testes/lbpk2/$p/models ; cp /mesa.nbn /testes/lbpk2/$p/models/mesa.nbn
for p in fp2x1 fp4x1 do mkdir /testes/lbpk2/$p/ir ; cp /lb31.nbi /testes/lbpk2/$p/ir/ir.nbi
ck pacotes "test -f /testes/lbpk2/fp4x1/ir/ir.nbi"
S=seg=30
test x$2 = xcurto && S=rapido=1
SEM=1101
test $B = B && SEM=2202
test $B = C && SEM=3303
test x$2 = xcurto && for p in fn fl1 fp2x1 fp4x1 do mkdir $D/sim96_$p ; rig sim /testes/lbpk/$p n=300 block=12 hz=96000 resultado=$D/sim96_$p
test x$2 = xcurto && for p in fp2x1 fp4x1 do mkdir $D/sim96t2_$p ; rig sim /testes/lbpk2/$p n=300 block=12 hz=96000 resultado=$D/sim96t2_$p
test x$2 = xcurto && for p in fn fl1 fp2x1 fp4x1 do mkdir $D/sim192_$p ; rig sim /testes/lbpk/$p n=300 block=24 hz=192000 resultado=$D/sim192_$p
test x$2 = xcurto && for p in fp2x1 fp4x1 do mkdir $D/sim192t2_$p ; rig sim /testes/lbpk2/$p n=300 block=24 hz=192000 resultado=$D/sim192t2_$p
test x$2 = xcurto && for p in fn fl1 fp2x1 fp4x1 do ck sim96_$p "grep -q 'INFO $p' $D/sim96_$p/resultado.txt"
test x$2 = xcurto && for p in fp2x1 fp4x1 do ck sim96t2_$p "grep -q 'INFO $p' $D/sim96t2_$p/resultado.txt"
test x$2 = xcurto && for p in fn fl1 fp2x1 fp4x1 do ck sim192_$p "grep -q 'INFO $p' $D/sim192_$p/resultado.txt"
test x$2 = xcurto && for p in fp2x1 fp4x1 do ck sim192t2_$p "grep -q 'INFO $p' $D/sim192t2_$p/resultado.txt"
# AutoCfg primeiro (A e C) ou depois dos controles (B)
test $B = B || source /testes/acfg1/ac.sh x$2
test -f $D/parou.txt && tend acfg1 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/acfg1/taxa.sh 192 192000 x$2
test -f $D/parou.txt && tend acfg1 $1/resultado.txt
test -f $D/parou.txt && exit 0
source /testes/acfg1/taxa.sh 96 96000 x$2
test -f $D/parou.txt && tend acfg1 $1/resultado.txt
test -f $D/parou.txt && exit 0
test $B = B && source /testes/acfg1/ac.sh x$2
tstep "retorno do clique depois (pre-verificacao, ~6 s)"
mkdir $D/retorno_fim
test x$2 = xcurto || rig soak $D/retorno_fim so=preverif
tinfo retorno_depois "$(grep 'INFO soak_preverif' $D/retorno_fim/resultado.txt)"
tinfo retorno_depois_nivel "$(grep 'INFO soak_nivel' $D/retorno_fim/resultado.txt)"
info > $D/info_fim.txt
write $R/fim_$B.txt boot $B feito
unset S
test $B = C && tinfo fim "boot C feito: os 3 boots da acfg1 rodaram (AutoCfg bloco 1 e controles em cada)"
test $B = C || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
tend acfg1 $1/resultado.txt
test $B = C || test x$2 = xcurto || sleep 2
test $B = C || test x$2 = xcurto || reboot
exit 0
