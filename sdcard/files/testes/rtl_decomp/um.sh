# Uma taxa: $1 = pasta do boot, $2 = Hz, $3 = bloco de 1 microquadro. Troca a taxa e roda 10 aberturas (5 com traco, 5 de controle), alternadas.
test -f $1/sem_retorno.txt && exit 0
mkdir $1/t$2
tstep "$2 Hz: troca de taxa"
rig taxa $1/t$2 hz=$2
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
for A in 1 2 3 4 5 do source /testes/rtl_decomp/ab.sh $1 $2 $3 $A
