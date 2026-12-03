# Uma varredura: $1 = pasta, $2 = bloco N, $3 = passa|pb, $4 = passo do lead (us).
mkdir $1/$3$2
rig vivo $1/$3$2 $3 malha varre block=$2 seg=5 ini=2500 passo=$4 min=500
ck varre_$3$2 "grep 'RESULTADO rig OK' $1/$3$2/resultado.txt"
tinfo piso_$3$2 "$(grep varre_piso: $1/$3$2/resultado.txt)"
tinfo tabela_$3$2 "$(grep varre_tabela: $1/$3$2/resultado.txt)"
tinfo na_$3$2 "$(grep malha_tabela: $1/$3$2/resultado.txt)"
tinfo resposta_$3$2 "$(grep varre_resposta: $1/$3$2/resultado.txt)"
tinfo evitavel_$3$2 "$(grep varre_evitavel: $1/$3$2/resultado.txt)"
tinfo travou_$3$2 "$(grep vivo_travou $1/$3$2/resultado.txt)"
