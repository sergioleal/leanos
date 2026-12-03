# Uma varredura: $1 = pasta, $2 = bloco N, $3 = passa|pb.
mkdir $1/$3$2
rig vivo $1/$3$2 $3 malha varre block=$2 seg=6
ck varre_$3$2 "grep 'RESULTADO rig OK' $1/$3$2/resultado.txt"
tinfo piso_$3$2 "$(grep varre_piso: $1/$3$2/resultado.txt)"
tinfo tabela_$3$2 "$(grep varre_tabela: $1/$3$2/resultado.txt)"
tinfo travou_$3$2 "$(grep vivo_travou $1/$3$2/resultado.txt)"
