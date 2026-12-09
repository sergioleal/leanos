# transport_r2b_192: R2b a 192 kHz (pergunta e criterios em /testes/transport_r2b/teste.sh): 6 leads conformes em modo continuo (3000, 2250, 2125, 2000, 1750, 1500 us), cada um com reabertura, x 1 min = 12 passos; ~11 min; limite da linha do plano 2800 s (>=4x).
#passos 12
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r2b/taxa.sh $1 192000
lsusb > $1/lsusb_fim.txt
tend transport_r2b_192 $1/resultado.txt
exit 0
