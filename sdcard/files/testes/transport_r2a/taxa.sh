# taxa.sh PASTA HZ: duas aberturas; em cada uma, os 8 leads conformes (1 min cada).
mkdir $1/t$2
mkdir $1/t$2/a1
mkdir $1/t$2/a2
tstep "$2 Hz: troca de taxa (abertura 1)"
rig taxa $1/t$2/a1 hz=$2
ckeq taxa_$2_a1 0 "$(grep -c FALHA $1/t$2/a1/resultado.txt)"
for L in 3000 2500 2250 2125 2000 1750 1500 1000 do source /testes/transport_r2a/ponto.sh $1 $2 a1 $L
tstep "$2 Hz: reabertura (abertura 2)"
rig taxa $1/t$2/a2 hz=$2
ckeq taxa_$2_a2 0 "$(grep -c FALHA $1/t$2/a2/resultado.txt)"
for L in 3000 2500 2250 2125 2000 1750 1500 1000 do source /testes/transport_r2a/ponto.sh $1 $2 a2 $L
