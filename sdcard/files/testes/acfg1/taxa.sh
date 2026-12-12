# acfg1: controles de uma taxa (source /testes/acfg1/taxa.sh KHZ HZ xMODO). 2 passadas das celulas fixas com o retorno do clique conferido antes, entre e (depois, no teste.sh).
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
source /testes/acfg1/cel.sh ${1} 1 ${3}
tstep "${1} kHz: retorno do clique entre as passadas (~6 s)"
mkdir $D/retorno${1}_meio
test ${3} = xcurto || rig soak $D/retorno${1}_meio so=preverif
tinfo retorno${1}_meio "$(grep 'INFO soak_preverif' $D/retorno${1}_meio/resultado.txt)"
source /testes/acfg1/cel.sh ${1} 2 ${3}
exit 0
