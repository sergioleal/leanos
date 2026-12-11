# mt96x192: uma taxa (source /testes/mt96x192/taxa.sh KHZ HZ xMODO ORDEM). ORDEM = po (processada primeiro) ou op (original primeiro). Bloco = 1 microquadro.
# A 96 e 192 kHz as celulas com NAM rodam a 48 kHz pelo reamostrador do host (taxa_dsp 48000 q2; 2:1 e 4:1); o D0 (vazia) nao tem reamostrador.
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
F=proc
G=orig
test ${4} = op && F=orig
test ${4} = op && G=proc
source /testes/mt96x192/arm.sh ${1} 1 $F ${3}
source /testes/mt96x192/arm.sh ${1} 1 $G ${3}
tstep "${1} kHz: retorno do clique entre as passadas (~6 s)"
mkdir $D/retorno${1}_meio
test ${3} = xcurto || rig soak $D/retorno${1}_meio so=preverif
tinfo retorno${1}_meio "$(grep 'INFO soak_preverif' $D/retorno${1}_meio/resultado.txt)"
source /testes/mt96x192/arm.sh ${1} 2 $F ${3}
source /testes/mt96x192/arm.sh ${1} 2 $G ${3}
test ${3} = xcurto && autoconf $D/q${1} degraus=D0,FN,FNI1,FL1,FS2X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida_db=18 simula=1 $S
test ${3} = xcurto && ck q${1}_resumo "grep 'degraus da cadeia:' $D/q${1}/resumo.txt"
exit 0
