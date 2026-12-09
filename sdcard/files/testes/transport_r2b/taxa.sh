# taxa.sh PASTA HZ: uma abertura; 5 leads conformes em modo continuo (1 min cada).
mkdir $1/t$2
mkdir $1/t$2/a1
tstep "$2 Hz: troca de taxa"
rig taxa $1/t$2/a1 hz=$2
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/a1/resultado.txt)"
for L in 3000 2500 2250 2125 2000 do source /testes/transport_r2b/ponto.sh $1 $2 $L
