# Duas aberturas: $1 = pasta, $2 = Hz, $3 = bloco, $4 = numero. a$4t = com traco (rtl_cliques.csv), a$4c = controle sem instrumento (traco=0).
# Cada uma: aquecimento + 1 par S1/S2 de 10 s, guarda 0 (ini=min=0), cadeia vazia, abertura identificada no csv (abertura=).
test -f $1/sem_retorno.txt && exit 0
tstep "$2 Hz abertura $4 com traco"
mkdir $1/t$2/a${4}t
rig vivo $1/t$2/a${4}t passa malha varre block=$3 seg=10 ini=0 min=0 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab rodadas=1 ordem=alt aquece=1 traco=1 abertura=$4
grep -q "nenhum clique voltou" $1/t$2/a${4}t/resultado.txt && write $1/sem_retorno.txt sem retorno no loopback na abertura $4 a $2 Hz
test -f $1/sem_retorno.txt && exit 0
ck csv_${2}_a${4} "grep -q ,S2, $1/t$2/a${4}t/rtl_cliques.csv"
tinfo cliques_${2}_a${4} "$(grep varre_rtl_cliques $1/t$2/a${4}t/resultado.txt)"
tstep "$2 Hz abertura $4 controle"
mkdir $1/t$2/a${4}c
rig vivo $1/t$2/a${4}c passa malha varre block=$3 seg=10 ini=0 min=0 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab rodadas=1 ordem=alt aquece=1 traco=0 abertura=$4
ck ab_${2}_a${4} "grep varre_ab: $1/t$2/a${4}c/ab.txt"
