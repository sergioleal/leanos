# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco N. 30 aberturas (pastas t<Hz>/aNN = rig taxa, t<Hz>/mNN = medida).
mkdir $1/t$2
for K in 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30  do source /testes/rig_p3/uma.sh $1 $2 $3 $K
