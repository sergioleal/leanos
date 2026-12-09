# ponto.sh PASTA HZ ABERTURA LEAD: reabre o fluxo e roda 1 min de soak com TDs conformes (dados antes da entrega) e antecedencia LEAD us.
mkdir $1/t$2/$3_l$4
mkdir $1/t$2/$3_l$4/a
tstep "$2 Hz $3: reabertura antes do lead $4 us"
rig taxa $1/t$2/$3_l$4/a hz=$2
ckeq reabre:$2:$3:$4 0 "$(grep -c FALHA $1/t$2/$3_l$4/a/resultado.txt)"
tstep "$2 Hz $3: lead conforme $4 us (1 min)"
rig soak $1/t$2/$3_l$4 min=1 conforme=$4 limite=130
ck r2a:$2:$3:$4 "grep GLOBAL $1/t$2/$3_l$4/soak.txt"
tinfo r2a:$2:$3:$4 "$(grep GLOBAL $1/t$2/$3_l$4/soak.txt)"
tinfo saida:$2:$3:$4 "$(grep 'saida_fluxo' $1/t$2/$3_l$4/resultado.txt)"
test x$4 = x3000 && ckeq r2a:det:$2:$3 0 "$(grep -c 'GLOBAL: n=0 ' $1/t$2/$3_l$4/soak.txt)"
test x$4 = x3000 && ckeq saida:3000:$2:$3 0 "$(grep -c 'FALHA saida_' $1/t$2/$3_l$4/resultado.txt)"
