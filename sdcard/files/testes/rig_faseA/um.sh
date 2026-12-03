# Uma rodada S1/S2: $1 = pasta, $2 = nome, $3 = bloco N, $4 = vazia|ganho, $5 $6 = opcoes (n=400 = nenhuma).
mkdir $1/$2
rig vivo $1/$2 passa malha block=$3 secs=20 cadeia=$4 $5 $6
ck $2 "grep 'RESULTADO rig OK' $1/$2/resultado.txt"
tinfo direto_$2 "$(grep malha_direto: $1/$2/resultado.txt)"
tinfo cadeia_$2 "$(grep malha_cadeia: $1/$2/resultado.txt)"
tinfo acrescimo_$2 "$(grep malha_acrescimo: $1/$2/resultado.txt)"
tinfo decomp_$2 "$(grep malha_decomposicao: $1/$2/resultado.txt)"
tinfo custo_$2 "$(grep vivo_custo_dist: $1/$2/resultado.txt)"
tinfo fase_$2 "$(grep fase_bloco_pacote: $1/$2/resultado.txt)"
tinfo perdas_$2 "$(grep vivo_sem_perdas $1/$2/resultado.txt)"
tinfo travou_$2 "$(grep vivo_travou $1/$2/resultado.txt)"
