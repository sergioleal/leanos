# Uma rodada: $1 = pasta, $2 = Hz, $3 = bloco N, $4 = nome (g0_<Hz> ou g125_<Hz>; o sh leria $4_$2 como a variavel "4_"), $5 = lat (0t = guarda 0, 0.125t = 125 us). 60 s, cadeia vazia, sem folgas.
mkdir $1/$4
rig vivo $1/$4 passa malha block=$3 secs=60 lat=$5 cadeia=vazia prime=0 fila=1
ck rodou_$4 "grep malha_tabela: $1/$4/resultado.txt"
tinfo tabela_$4 "$(grep malha_tabela: $1/$4/resultado.txt)"
tinfo direto_$4 "$(grep malha_direto: $1/$4/resultado.txt)"
tinfo acrescimo_$4 "$(grep malha_acrescimo: $1/$4/resultado.txt)"
tinfo decomp_$4 "$(grep malha_decomposicao: $1/$4/resultado.txt)"
tinfo leituras_$4 "$(grep leituras_dist: $1/$4/resultado.txt)"
tinfo acumulo_$4 "$(grep acumulo_entrada: $1/$4/resultado.txt)"
tinfo fila_saida_$4 "$(grep fila_saida: $1/$4/resultado.txt)"
tinfo perdas_$4 "$(grep vivo_sem_perdas $1/$4/resultado.txt)"
tinfo travou_$4 "$(grep vivo_travou $1/$4/resultado.txt)"
mkdir $1/d$4
rig diag $1/d$4 secs=1
tinfo diag_$4 "$(grep 'diag:' $1/d$4/resultado.txt)"
