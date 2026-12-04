# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco N. Troca a taxa (rig taxa), depois guarda 0 e guarda 125 us por 60 s cada, com DIAG depois de cada.
mkdir $1/t$2
rig taxa $1/t$2 hz=$2
# o grep do sh e TEXTO simples (sem ^ nem aspas): o check e "nenhuma linha FALHA no resultado do rig taxa" (arquivo ausente tambem falha)
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
tinfo diag_abertura_$2 "$(grep 'diag_abertura:' $1/t$2/resultado.txt)"
source /testes/rig_p4/guarda.sh $1 $2 $3 g0_$2 0t
source /testes/rig_p4/guarda.sh $1 $2 $3 g125_$2 0.125t
