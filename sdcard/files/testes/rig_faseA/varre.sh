# Varredura da guarda ate falhar (S1): $1 = pasta, $2 = nome, $3 = bloco N, $4 = opcao (n=400 = nenhuma).
mkdir $1/$2
rig vivo $1/$2 passa malha varre block=$3 seg=4 ini=1500 passo=125 min=125 cadeia=vazia $4
ck $2 "grep 'RESULTADO rig OK' $1/$2/resultado.txt"
tinfo piso_$2 "$(grep varre_piso: $1/$2/resultado.txt)"
tinfo tabela_$2 "$(grep varre_tabela: $1/$2/resultado.txt)"
tinfo resposta_$2 "$(grep varre_resposta: $1/$2/resultado.txt)"
tinfo passos_$2 "$(grep 'varre:' $1/$2/resultado.txt)"
tinfo travou_$2 "$(grep vivo_travou $1/$2/resultado.txt)"
