# taxa.sh PASTA HZ ABERTURA: 6 leads conformes (1 min cada), cada um DEPOIS de reabrir o fluxo (rig taxa): so assim a queda do lead nao e uma transicao ao vivo (transport_d, H1).
mkdir $1/t$2
for L in 3000 2250 2125 2000 1750 1500 do source /testes/transport_r2a/ponto.sh $1 $2 $3 $L
