# lb1r: uma taxa (chamado pelo teste.sh: source /testes/lb1r/taxa.sh KHZ HZ xMODO). Bloco = 1 microquadro (6/12/24).
# rig taxa, preverif do retorno, 2 passadas dos blocos R1, preverif entre as passadas.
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
tstep "${1} kHz passada 1: bloco R1 (celulas da taxa)"
test ${3} = xcurto || autoconf $D/r${1}p1r1 degraus=$C chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 porta_ms=25 $S
test ${3} = xcurto || ck r${1}p1r1_resumo "grep 'degraus da cadeia:' $D/r${1}p1r1/resumo.txt"
test ${3} = xcurto && autoconf $D/r${1}p1q degraus=D0,D0G,FNG,FI3 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 porta_ms=25 simula=1 $S
test ${3} = xcurto && ck r${1}p1q_resumo "grep 'degraus da cadeia:' $D/r${1}p1q/resumo.txt"
tstep "${1} kHz passada 2: retorno do clique entre as passadas (~6 s)"
mkdir $D/retorno${1}_meio
test ${3} = xcurto || rig soak $D/retorno${1}_meio so=preverif
tinfo retorno${1}_meio "$(grep 'INFO soak_preverif' $D/retorno${1}_meio/resultado.txt)"
tstep "${1} kHz passada 2: bloco R1 (celulas da taxa)"
test ${3} = xcurto || autoconf $D/r${1}p2r1 degraus=$C chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 porta_ms=25 $S
test ${3} = xcurto || ck r${1}p2r1_resumo "grep 'degraus da cadeia:' $D/r${1}p2r1/resumo.txt"
test ${3} = xcurto && autoconf $D/r${1}p2q degraus=D0,D0G,FNG,FI3 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 porta_ms=25 simula=1 $S
test ${3} = xcurto && ck r${1}p2q_resumo "grep 'degraus da cadeia:' $D/r${1}p2q/resumo.txt"
exit 0
