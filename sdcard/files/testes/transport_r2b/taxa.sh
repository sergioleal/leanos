# taxa.sh PASTA HZ: 6 leads conformes em modo continuo (1 min cada), cada um DEPOIS de reabrir o fluxo (transport_d, H1).
mkdir $1/t$2
for L in 3000 2250 2125 2000 1750 1500 do source /testes/transport_r2b/ponto.sh $1 $2 $L
