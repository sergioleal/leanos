# Uma rodada: $1 = pasta, $2 = lat (ms), $3 = passa|pb.
mkdir $1/$3$2
rig vivo $1/$3$2 $3 malha block=32 lat=$2 secs=30
ck lead_$3$2 "grep 'RESULTADO rig OK' $1/$3$2/resultado.txt"
tinfo tabela_$3$2 "$(grep malha_tabela: $1/$3$2/resultado.txt)"
tinfo direto_$3$2 "$(grep malha_direto: $1/$3$2/resultado.txt)"
tinfo perdas_$3$2 "$(grep vivo_sem_perdas $1/$3$2/resultado.txt)"
