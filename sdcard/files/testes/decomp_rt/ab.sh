# Um A/B com traco: $1 = pasta, $2 = Hz, $3 = bloco N, $4 = nome, $5 = guarda em us (ini=min=guarda: so essa guarda). 1 aquecimento + 4 pares
# S1/S2 de 10 s, ordem alternada, traco T0-T10 (1,2 s por passo), cadeia vazia. Resumo e pares em $1/$4/ab.txt; traco em traco_*.txt.
mkdir $1/$4
rig vivo $1/$4 passa malha varre block=$3 seg=10 ini=$5 min=$5 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab rodadas=4 ordem=alt aquece=1 traco=1 progresso=1
ck rodou_$4 "grep varre_ab: $1/$4/ab.txt"
tinfo ab_$4 "$(grep varre_ab: $1/$4/ab.txt)"
tinfo travou_$4 "$(grep vivo_travou $1/$4/resultado.txt)"
