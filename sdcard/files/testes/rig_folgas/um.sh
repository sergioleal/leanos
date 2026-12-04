# Uma rodada: $1 = pasta, $2 = nome, $3 = bloco N, $4 $5 $6 = opcoes (prime/fila/dreno). Guarda 125 us tardio, cadeia vazia, 15 s.
mkdir $1/$2
rig vivo $1/$2 passa malha block=$3 secs=15 lat=0.125t cadeia=vazia $4 $5 $6
ck rodou_$2 "grep malha_tabela: $1/$2/resultado.txt"
tinfo tabela_$2 "$(grep malha_tabela: $1/$2/resultado.txt)"
tinfo direto_$2 "$(grep malha_direto: $1/$2/resultado.txt)"
tinfo acrescimo_$2 "$(grep malha_acrescimo: $1/$2/resultado.txt)"
tinfo decomp_$2 "$(grep malha_decomposicao: $1/$2/resultado.txt)"
tinfo acumulo_$2 "$(grep acumulo_entrada: $1/$2/resultado.txt)"
tinfo degraus_$2 "$(grep acumulo_degraus: $1/$2/resultado.txt)"
tinfo voltas_$2 "$(grep laco_voltas_longas: $1/$2/resultado.txt)"
tinfo fila_saida_$2 "$(grep fila_saida: $1/$2/resultado.txt)"
tinfo custo_$2 "$(grep vivo_custo_dist: $1/$2/resultado.txt)"
tinfo perdas_$2 "$(grep vivo_sem_perdas $1/$2/resultado.txt)"
tinfo gap_$2 "$(grep vivo_gap_audio: $1/$2/resultado.txt)"
tinfo travou_$2 "$(grep vivo_travou $1/$2/resultado.txt)"
