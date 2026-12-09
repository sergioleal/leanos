# ponto.sh PASTA LEAD MODO EXTRA: 1 min de soak conforme neste lead; MODO d = aberto direto (reabrir=1), v = queda ao vivo.
mkdir $1/$3$2
tstep "lead conforme $2 us modo $3 (1 min)"
rig soak $1/$3$2 min=1 conforme=$2 $4 limite=160
ckeq saida:$3$2 0 "$(grep -c 'FALHA saida_' $1/$3$2/resultado.txt)"
tinfo saida:$3$2 "$(grep 'saida_fluxo' $1/$3$2/resultado.txt)"
tinfo global:$3$2 "$(grep GLOBAL $1/$3$2/soak.txt)"
