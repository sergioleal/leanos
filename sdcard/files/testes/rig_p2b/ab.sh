# Um A/B na guarda 0 (uma chamada do rig; ele publica na tela 1 passo por passo de 10 s: aquecimento + 2 x $5, `progresso=1`): $1 = pasta, $2 = Hz, $3 = bloco N, $4 = nome, $5 = pares, $6 = traco (1 com, 0 controle). 1 passo de aquecimento + $5 pares
# S1/S2 de 10 s com a ordem alternada; `continua`: um passo instavel nao interrompe os outros. Resumo e pares em $1/$4/ab.txt; traco em traco_*.txt.
mkdir $1/$4
rig vivo $1/$4 passa malha varre block=$3 seg=10 ini=0 min=0 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab rodadas=$5 ordem=alt aquece=1 traco=$6 progresso=1
ck rodou_$4 "grep varre_ab: $1/$4/ab.txt"
tinfo ab_$4 "$(grep varre_ab: $1/$4/ab.txt)"
tinfo travou_$4 "$(grep vivo_travou $1/$4/resultado.txt)"
mkdir $1/d$4
rig diag $1/d$4 secs=1
tinfo diag_$4 "$(grep 'diag:' $1/d$4/resultado.txt)"
