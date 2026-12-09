# ponto.sh PASTA HZ LEAD: 1 min de soak CONTINUO (PRBS) com TDs conformes e antecedencia LEAD us.
tstep "$2 Hz: continuo, lead conforme $3 us (1 min)"
mkdir $1/t$2/c_l$3
rig soak $1/t$2/c_l$3 min=1 conforme=$3 modo=continuo limite=130
ck r2b_$2_$3 "grep GLOBAL $1/t$2/c_l$3/soak.txt"
tinfo r2b_$2_$3 "$(grep GLOBAL $1/t$2/c_l$3/soak.txt)"
test x$3 = x3000 && ckeq r2b:det:$2 0 "$(grep -c 'GLOBAL: n=0 ' $1/t$2/c_l$3/soak.txt)"
