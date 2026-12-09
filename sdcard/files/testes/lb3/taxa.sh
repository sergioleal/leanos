# lb3: uma taxa (chamado pelo teste.sh: source /testes/lb3/taxa.sh KHZ HZ xMODO). Bloco = 1 microquadro (6/12/24).
# rig taxa, preverif do retorno, 2 passadas dos blocos A5,A6,B1,B2,A7,B3, preverif entre as passadas.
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
tstep "${1} kHz passada 1: bloco A5 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1a5 degraus=FS2X1,FS2X2,FS2X3,FS2X4,FS2X5,FS2X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1a5_resumo "grep 'degraus da cadeia:' $D/r${1}p1a5/resumo.txt"
tstep "${1} kHz passada 1: bloco A6 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1a6 degraus=FS4X1,FS4X2,FS4X3,FS4X4,FS4X5,FS4X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1a6_resumo "grep 'degraus da cadeia:' $D/r${1}p1a6/resumo.txt"
tstep "${1} kHz passada 1: bloco B1 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1b1 degraus=FP2X1,FP2X2,FP2X3,FP2X4,FP2X5,FP2X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1b1_resumo "grep 'degraus da cadeia:' $D/r${1}p1b1/resumo.txt"
tstep "${1} kHz passada 1: bloco B2 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1b2 degraus=FP4X1,FP4X2,FP4X3,FP4X4,FP4X5,FP4X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1b2_resumo "grep 'degraus da cadeia:' $D/r${1}p1b2/resumo.txt"
tstep "${1} kHz passada 1: bloco A7 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1a7 degraus=FS8X1,FS8X2,FS8X3,FS8X4,FS8X5,FS8X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1a7_resumo "grep 'degraus da cadeia:' $D/r${1}p1a7/resumo.txt"
tstep "${1} kHz passada 1: bloco B3 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p1b3 degraus=FP8X1,FP8X2,FP8X3,FP8X4,FP8X5,FP8X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=1 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p1b3_resumo "grep 'degraus da cadeia:' $D/r${1}p1b3/resumo.txt"
test ${3} = xcurto && autoconf $D/r${1}p1q degraus=FS2X3,FP2X1,FS8X6,FP8X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=1 saida=original saida_db=18 simula=1 $S
test ${3} = xcurto && ck r${1}p1q_resumo "grep 'degraus da cadeia:' $D/r${1}p1q/resumo.txt"
tstep "${1} kHz passada 2: retorno do clique entre as passadas (~6 s)"
mkdir $D/retorno${1}_meio
test ${3} = xcurto || rig soak $D/retorno${1}_meio so=preverif
tinfo retorno${1}_meio "$(grep 'INFO soak_preverif' $D/retorno${1}_meio/resultado.txt)"
tstep "${1} kHz passada 2: bloco A5 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2a5 degraus=FS2X1,FS2X2,FS2X3,FS2X4,FS2X5,FS2X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2a5_resumo "grep 'degraus da cadeia:' $D/r${1}p2a5/resumo.txt"
tstep "${1} kHz passada 2: bloco A6 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2a6 degraus=FS4X1,FS4X2,FS4X3,FS4X4,FS4X5,FS4X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2a6_resumo "grep 'degraus da cadeia:' $D/r${1}p2a6/resumo.txt"
tstep "${1} kHz passada 2: bloco B1 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2b1 degraus=FP2X1,FP2X2,FP2X3,FP2X4,FP2X5,FP2X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2b1_resumo "grep 'degraus da cadeia:' $D/r${1}p2b1/resumo.txt"
tstep "${1} kHz passada 2: bloco B2 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2b2 degraus=FP4X1,FP4X2,FP4X3,FP4X4,FP4X5,FP4X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2b2_resumo "grep 'degraus da cadeia:' $D/r${1}p2b2/resumo.txt"
tstep "${1} kHz passada 2: bloco A7 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2a7 degraus=FS8X1,FS8X2,FS8X3,FS8X4,FS8X5,FS8X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2a7_resumo "grep 'degraus da cadeia:' $D/r${1}p2a7/resumo.txt"
tstep "${1} kHz passada 2: bloco B3 (6 celulas)"
test ${3} = xcurto || autoconf $D/r${1}p2b3 degraus=FP8X1,FP8X2,FP8X3,FP8X4,FP8X5,FP8X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=2 saida=original saida_db=18 $S
test ${3} = xcurto || ck r${1}p2b3_resumo "grep 'degraus da cadeia:' $D/r${1}p2b3/resumo.txt"
test ${3} = xcurto && autoconf $D/r${1}p2q degraus=FS2X3,FP2X1,FS8X6,FP8X6 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=2 saida=original saida_db=18 simula=1 $S
test ${3} = xcurto && ck r${1}p2q_resumo "grep 'degraus da cadeia:' $D/r${1}p2q/resumo.txt"
exit 0
