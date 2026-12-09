# ponto.sh PASTA HZ LEAD: reabre o fluxo e roda 1 min de soak CONTINUO (PRBS) com TDs conformes e antecedencia LEAD us.
mkdir $1/t$2/c_l$3
mkdir $1/t$2/c_l$3/a
tstep "$2 Hz: reabertura antes do lead $3 us"
rig taxa $1/t$2/c_l$3/a hz=$2
ckeq reabre:$2:$3 0 "$(grep -c FALHA $1/t$2/c_l$3/a/resultado.txt)"
tstep "$2 Hz: continuo, lead conforme $3 us (1 min)"
rig soak $1/t$2/c_l$3 min=1 conforme=$3 modo=continuo limite=130
ck r2b:$2:$3 "grep GLOBAL $1/t$2/c_l$3/soak.txt"
tinfo r2b:$2:$3 "$(grep GLOBAL $1/t$2/c_l$3/soak.txt)"
tinfo saida:$2:$3 "$(grep 'saida_fluxo' $1/t$2/c_l$3/resultado.txt)"
test x$3 = x3000 && ckeq r2b:det:$2 0 "$(grep -c 'GLOBAL: n=0 ' $1/t$2/c_l$3/soak.txt)"
test x$3 = x3000 && ckeq saida:3000:$2 0 "$(grep -c 'FALHA saida_' $1/t$2/c_l$3/resultado.txt)"
