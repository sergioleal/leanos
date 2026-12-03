# Varredura so com o NAM (sem IR) no /pb: $1 = pasta, $2 = bloco N, $3 = passo do lead (us).
mkdir $1/nam$2
rig vivo $1/nam$2 pb estagio=1 malha varre block=$2 seg=5 ini=2500 passo=$3 min=500
ck varre_nam$2 "grep 'RESULTADO rig OK' $1/nam$2/resultado.txt"
tinfo piso_nam$2 "$(grep varre_piso: $1/nam$2/resultado.txt)"
tinfo tabela_nam$2 "$(grep varre_tabela: $1/nam$2/resultado.txt)"
tinfo na_nam$2 "$(grep malha_tabela: $1/nam$2/resultado.txt)"
tinfo resposta_nam$2 "$(grep varre_resposta: $1/nam$2/resultado.txt)"
tinfo evitavel_nam$2 "$(grep varre_evitavel: $1/nam$2/resultado.txt)"
tinfo travou_nam$2 "$(grep vivo_travou $1/nam$2/resultado.txt)"
