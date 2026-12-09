# lb1: uma taxa (chamado pelo teste.sh: source /testes/lb1/taxa.sh KHZ HZ xMODO). Bloco = 1 microquadro (6/12/24).
# rig taxa, preverif do retorno, 2 passadas dos blocos A1,A2,A3,A4, preverif entre as passadas.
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
tstep "${1} kHz passada 1: bloco A1 (2 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1a1 degraus=D0,FN chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1a1_resumo "grep 'degraus da cadeia:' $D/r${1}p1a1/resumo.txt"
tstep "${1} kHz passada 1: bloco A2 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1a2 degraus=FI1,FI2,FI3,FI4,FI5,FI6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1a2_resumo "grep 'degraus da cadeia:' $D/r${1}p1a2/resumo.txt"
tstep "${1} kHz passada 1: bloco A3 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1a3 degraus=FNI1,FNI2,FNI3,FNI4,FNI5,FNI6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1a3_resumo "grep 'degraus da cadeia:' $D/r${1}p1a3/resumo.txt"
tstep "${1} kHz passada 1: bloco A4 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1a4 degraus=FL1,FL2,FL3,FL4,FL5,FL6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1a4_resumo "grep 'degraus da cadeia:' $D/r${1}p1a4/resumo.txt"
test ${3} = xcurto && autoconf $D/r${1}p1q degraus=D0,FN,FI6,FNI6,FL1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=1 saida=original saida_db=18 simula=1 $S
test ${3} = xcurto && ck r${1}p1q_resumo "grep 'degraus da cadeia:' $D/r${1}p1q/resumo.txt"
tstep "${1} kHz passada 2: retorno do clique entre as passadas (~6 s)"
mkdir $D/retorno${1}_meio
test ${3} = xcurto || rig soak $D/retorno${1}_meio so=preverif
tinfo retorno${1}_meio "$(grep 'INFO soak_preverif' $D/retorno${1}_meio/resultado.txt)"
tstep "${1} kHz passada 2: bloco A1 (2 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2a1 degraus=D0,FN chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2a1_resumo "grep 'degraus da cadeia:' $D/r${1}p2a1/resumo.txt"
tstep "${1} kHz passada 2: bloco A2 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2a2 degraus=FI1,FI2,FI3,FI4,FI5,FI6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2a2_resumo "grep 'degraus da cadeia:' $D/r${1}p2a2/resumo.txt"
tstep "${1} kHz passada 2: bloco A3 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2a3 degraus=FNI1,FNI2,FNI3,FNI4,FNI5,FNI6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2a3_resumo "grep 'degraus da cadeia:' $D/r${1}p2a3/resumo.txt"
tstep "${1} kHz passada 2: bloco A4 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2a4 degraus=FL1,FL2,FL3,FL4,FL5,FL6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2a4_resumo "grep 'degraus da cadeia:' $D/r${1}p2a4/resumo.txt"
test ${3} = xcurto && autoconf $D/r${1}p2q degraus=D0,FN,FI6,FNI6,FL1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=2 saida=original saida_db=18 simula=1 $S
test ${3} = xcurto && ck r${1}p2q_resumo "grep 'degraus da cadeia:' $D/r${1}p2q/resumo.txt"
exit 0
