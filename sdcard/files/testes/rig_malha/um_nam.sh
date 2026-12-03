# Uma rodada so com o NAM (sem IR) no /pb: $1 = pasta, $2 = bloco N, $3 = segundos.
mkdir $1/nam$2
rig vivo $1/nam$2 pb estagio=1 malha block=$2 secs=$3
ck malha_nam$2 "grep 'RESULTADO rig OK' $1/nam$2/resultado.txt"
tinfo tabela_nam$2 "$(grep malha_tabela: $1/nam$2/resultado.txt)"
tinfo acrescimo_nam$2 "$(grep malha_acrescimo: $1/nam$2/resultado.txt)"
tinfo decomp_nam$2 "$(grep malha_decomposicao: $1/nam$2/resultado.txt)"
tinfo travou_nam$2 "$(grep vivo_travou $1/nam$2/resultado.txt)"
