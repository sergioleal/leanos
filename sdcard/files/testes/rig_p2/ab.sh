# Um A/B: $1 = pasta, $2 = Hz, $3 = bloco N, $4 = nome (g0_<Hz> ou g125_<Hz>), $5 = guarda em us (0 ou 125). 4 pares S1/S2 de 6 s cada,
# na mesma abertura do fluxo; cada passo e estavel ou instavel por si (`continua`: um passo instavel nao interrompe os outros).
# O resumo A/B vai em $1/$4/ab.txt (o resultado.txt da varredura passa dos 16 KB que o grep le); os passos ficam no resultado.txt da pasta.
mkdir $1/$4
rig vivo $1/$4 passa malha varre block=$3 seg=6 ini=$5 min=$5 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab rodadas=4
ck rodou_$4 "grep varre_ab: $1/$4/ab.txt"
tinfo ab_$4 "$(grep varre_ab: $1/$4/ab.txt)"
tinfo travou_$4 "$(grep vivo_travou $1/$4/resultado.txt)"
mkdir $1/d$4
rig diag $1/d$4 secs=1
tinfo diag_$4 "$(grep 'diag:' $1/d$4/resultado.txt)"
