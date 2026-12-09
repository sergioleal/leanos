# ponto.sh PASTA HZ ABERTURA LEAD: 1 min de soak com TDs conformes (dados antes da entrega) e antecedencia LEAD us.
tstep "$2 Hz $3: lead conforme $4 us (1 min)"
mkdir $1/t$2/$3_l$4
rig soak $1/t$2/$3_l$4 min=1 conforme=$4 limite=130
ck r2a_$2_$3_$4 "grep GLOBAL $1/t$2/$3_l$4/soak.txt"
tinfo r2a_$2_$3_$4 "$(grep GLOBAL $1/t$2/$3_l$4/soak.txt)"
