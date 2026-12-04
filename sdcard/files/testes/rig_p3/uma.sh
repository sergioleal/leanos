# Uma abertura: $1 = pasta, $2 = Hz, $3 = bloco N, $4 = numero (01..30). O check usa "-" antes da taxa (o sh leria $4_$2 como a variavel "4_").
tstep "$2 Hz: abertura $4/30"
rig taxa $1/t$2/a$4 hz=$2
rig vivo $1/t$2/m$4 passa malha block=$3 secs=5 lat=0t cadeia=vazia prime=0 fila=1
ck a$4-$2 "grep malha_tabela: $1/t$2/m$4/resultado.txt"
