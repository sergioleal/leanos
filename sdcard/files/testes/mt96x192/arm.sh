# mt96x192: um braco (source /testes/mt96x192/arm.sh KHZ PASSADA ARM xMODO). ARM = proc (saida processada, padrao do codigo) ou orig (saida=original). Pastas curtas p../o..: o rig recusa args > 255 bytes.
tstep "${1} kHz passada ${2}: braco ${3} (7 celulas)"
test ${4} = x && test ${3} = proc && autoconf $D/p${1}p${2} degraus=D0,FN,FNI1,FNI4,FL1,FS2X1,FS4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=${2} saida_db=18 $S
test ${4} = x && test ${3} = orig && autoconf $D/o${1}p${2} degraus=D0,FN,FNI1,FNI4,FL1,FS2X1,FS4X1 chamadas=1 carga=0 s1=1 nam=/testes/lbpk passada=${2} saida=original saida_db=18 $S
test ${4} = x && test ${3} = proc && ck p${1}p${2}_resumo "grep 'degraus da cadeia:' $D/p${1}p${2}/resumo.txt"
test ${4} = x && test ${3} = orig && ck o${1}p${2}_resumo "grep 'degraus da cadeia:' $D/o${1}p${2}/resumo.txt"
exit 0
