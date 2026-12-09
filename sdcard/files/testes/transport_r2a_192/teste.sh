# transport_r2a_192: R2a a 192 kHz (ver /testes/transport_r2a/teste.sh): 2 aberturas x 8 leads conformes x 1 min = 18 passos; ~19 min; limite da linha do plano 4600 s (>=4x).
#passos 18
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r2a/taxa.sh $1 192000
lsusb > $1/lsusb_fim.txt
tend transport_r2a_192 $1/resultado.txt
exit 0
