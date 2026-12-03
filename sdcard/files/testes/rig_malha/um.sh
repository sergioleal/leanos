# Uma rodada da malha: $1 = pasta de resultados, $2 = bloco N, $3 = passa|pb, $4 = segundos.
mkdir $1/$3$2
rig vivo $1/$3$2 $3 malha block=$2 secs=$4
ck malha_$3$2 "grep 'RESULTADO rig OK' $1/$3$2/resultado.txt"
tinfo tabela_$3$2 "$(grep malha_tabela: $1/$3$2/resultado.txt)"
tinfo cadeia_$3$2 "$(grep malha_cadeia: $1/$3$2/resultado.txt)"
tinfo travou_$3$2 "$(grep vivo_travou $1/$3$2/resultado.txt)"
tinfo acrescimo_$3$2 "$(grep malha_acrescimo: $1/$3$2/resultado.txt)"
tinfo limite_$3$2 "$(grep malha_limite: $1/$3$2/resultado.txt)"
tinfo decomp_$3$2 "$(grep malha_decomposicao: $1/$3$2/resultado.txt)"
