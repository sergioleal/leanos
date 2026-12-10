# mt48x96: uma taxa (source /testes/mt48x96/taxa.sh KHZ HZ xMODO). Bloco = 1 microquadro. A 96 kHz as celulas com NAM rodam a 48 kHz pelo reamostrador do host (taxa_dsp 48000 q2); a 48 kHz e nativo.
tstep "${1} kHz: rig taxa e retorno do clique (pre-verificacao, ~6 s)"
rig taxa $D/t${1} hz=${2}
mkdir $D/retorno${1}
test ${3} = xcurto && write $D/retorno${1}_ok.txt qemu sem audio
test ${3} = xcurto || rig soak $D/retorno${1} so=preverif
grep -q 'OK soak_retorno' $D/retorno${1}/resultado.txt && write $D/retorno${1}_ok.txt clique voltou depois do rig taxa
tinfo retorno${1} "$(grep 'INFO soak_preverif' $D/retorno${1}/resultado.txt)"
test -f $D/retorno${1}_ok.txt || ck retorno_clique_${1} "test -f $D/retorno${1}_ok.txt"
test -f $D/retorno${1}_ok.txt || write $D/parou.txt sem retorno a ${1} kHz
test -f $D/retorno${1}_ok.txt || exit 0
tstep "${1} kHz passada 1: braco processada (7 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1proc degraus=D0,FN,FNI1,FNI4,FL1,FS2X1,FS4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida_db=18 $S
test ${3} = xcurto || ck r${1}p1proc_resumo "grep 'degraus da cadeia:' $D/r${1}p1proc/resumo.txt"
tstep "${1} kHz passada 1: braco original (7 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1orig degraus=D0,FN,FNI1,FNI4,FL1,FS2X1,FS4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1orig_resumo "grep 'degraus da cadeia:' $D/r${1}p1orig/resumo.txt"
tstep "${1} kHz: retorno do clique entre as passadas (~6 s)"
mkdir $D/retorno${1}_meio
test ${3} = xcurto || rig soak $D/retorno${1}_meio so=preverif
tinfo retorno${1}_meio "$(grep 'INFO soak_preverif' $D/retorno${1}_meio/resultado.txt)"
tstep "${1} kHz passada 2: braco processada (7 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2proc degraus=D0,FN,FNI1,FNI4,FL1,FS2X1,FS4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 saida_db=18 $S
test ${3} = xcurto || ck r${1}p2proc_resumo "grep 'degraus da cadeia:' $D/r${1}p2proc/resumo.txt"
tstep "${1} kHz passada 2: braco original (7 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2orig degraus=D0,FN,FNI1,FNI4,FL1,FS2X1,FS4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2orig_resumo "grep 'degraus da cadeia:' $D/r${1}p2orig/resumo.txt"
test ${3} = xcurto && autoconf $D/r${1}q degraus=D0,FN,FNI1,FL1,FS2X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida_db=18 simula=1 $S
test ${3} = xcurto && ck r${1}q_resumo "grep 'degraus da cadeia:' $D/r${1}q/resumo.txt"
exit 0
