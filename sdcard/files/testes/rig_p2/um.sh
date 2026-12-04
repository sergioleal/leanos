# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco N do S1. Troca a taxa (rig taxa), depois A/B S1/S2 na guarda 0 e na guarda 125 us.
mkdir $1/t$2
rig taxa $1/t$2 hz=$2
# o grep do sh e TEXTO simples (sem ^ nem aspas): o check e "nenhuma linha FALHA no resultado do rig taxa" (arquivo ausente tambem falha)
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
source /testes/rig_p2/ab.sh $1 $2 $3 g0_$2 0
source /testes/rig_p2/ab.sh $1 $2 $3 g125_$2 125
