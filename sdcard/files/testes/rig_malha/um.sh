# Uma rodada da malha: $1 = pasta de resultados, $2 = bloco N, $3 = passa|pb, $4 = segundos.
mkdir $1/n$2_$3
rig vivo $1/n$2_$3 $3 malha block=$2 secs=$4
ck malha_n$2_$3 "grep 'RESULTADO rig OK' $1/n$2_$3/resultado.txt"
tinfo tabela_n$2_$3 "$(grep malha_tabela: $1/n$2_$3/resultado.txt)"
tinfo cadeia_n$2_$3 "$(grep malha_cadeia: $1/n$2_$3/resultado.txt)"
tinfo travou_n$2_$3 "$(grep vivo_travou $1/n$2_$3/resultado.txt)"
