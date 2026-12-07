# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco de 1 microquadro, $4 = de 2 microquadros. Troca a taxa e roda guarda 0 e 250 us x os 2 blocos.
mkdir $1/t$2
tstep "$2 Hz: troca de taxa"
rig taxa $1/t$2 hz=$2
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
source /testes/decomp_rt/ab.sh $1 $2 $3 g0_${2}_b${3} 0
source /testes/decomp_rt/ab.sh $1 $2 $4 g0_${2}_b${4} 0
source /testes/decomp_rt/ab.sh $1 $2 $3 g250_${2}_b${3} 250
source /testes/decomp_rt/ab.sh $1 $2 $4 g250_${2}_b${4} 250
