# taxa.sh PASTA HZ ABERTURA: UMA abertura do fluxo (rig taxa reinicia) e os 8 leads conformes (1 min cada). ABERTURA = a ou b (rotulo; a abertura b e outro pacote/boot).
mkdir $1/t$2
mkdir $1/t$2/$3
tstep "$2 Hz $3: troca de taxa"
rig taxa $1/t$2/$3 hz=$2
ckeq taxa:$2:$3 0 "$(grep -c FALHA $1/t$2/$3/resultado.txt)"
for L in 3000 2500 2250 2125 2000 1750 1500 1000 do source /testes/transport_r2a/ponto.sh $1 $2 $3 $L
