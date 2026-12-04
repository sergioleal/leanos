# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco N do S1. Troca a taxa (rig taxa), depois o A/B com traco e o A/B de controle, ambos na guarda 0.
mkdir $1/t$2
tstep "$2 Hz: troca de taxa"
rig taxa $1/t$2 hz=$2
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
source /testes/rig_p2b/ab.sh $1 $2 $3 g0_$2 8 1
source /testes/rig_p2b/ab.sh $1 $2 $3 c0_$2 4 0
