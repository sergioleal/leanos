# Uma rodada do Player (rig vivo no /pb com sinal de teste) em processo proprio. $1 = pasta de resultados, $2 = numero da rodada.
mkdir $1/r$2
rig vivo $1/r$2 pb fonte=teste secs=12
ck rodada_$2 "grep 'RESULTADO rig OK' $1/r$2/resultado.txt"
tinfo custo_$2 "$(grep vivo_custo: $1/r$2/resultado.txt)"
tinfo travou_$2 "$(grep vivo_travou $1/r$2/resultado.txt)"
