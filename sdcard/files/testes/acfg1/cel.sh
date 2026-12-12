# acfg1: controles de UMA passada, na taxa ativa (source /testes/acfg1/cel.sh KHZ PASSADA xMODO). Configuracoes FIXAS (processada, saida_db=18, S1, 1 microquadro, 30 s): a 192 kHz D0, FN, FL1 (poda de 192 kHz em A, B, D) e FP2X1/FP4X1 com threads 1 (lbpk) e 2 (lbpk2); a 96 kHz so FP2X1/FP4X1 (t1 e t2). O AutoCfg NAO le estes resultados.
tstep "controle ${1} kHz passada ${2}: celulas fixas"
test ${3} = x && test ${1} = 192 && autoconf $D/k${1}p${2}a degraus=D0,FN,FL1,FP2X1,FP4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=${2} saida_db=18 $S
test ${3} = x && test ${1} = 96 && autoconf $D/k${1}p${2}a degraus=FP2X1,FP4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=${2} saida_db=18 $S
test ${3} = x && autoconf $D/k${1}p${2}b degraus=FP2X1,FP4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=${2} saida_db=18 $S
test ${3} = xcurto && autoconf $D/k${1}p${2}a degraus=D0,FN,FL1,FP2X1,FP4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=${2} saida_db=18 simula=1 $S
test ${3} = xcurto && autoconf $D/k${1}p${2}b degraus=FP2X1,FP4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk2 passada=${2} saida_db=18 simula=1 $S
ck k${1}p${2}a_resumo "grep 'degraus da cadeia:' $D/k${1}p${2}a/resumo.txt"
ck k${1}p${2}b_resumo "grep 'degraus da cadeia:' $D/k${1}p${2}b/resumo.txt"
exit 0
