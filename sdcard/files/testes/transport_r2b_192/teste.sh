# transport_r2b_192: R2b a 192 kHz (pergunta e criterios em /testes/transport_r2b/teste.sh): 1 troca de taxa + 5 leads conformes em modo continuo x 1 min = 6 passos; ~7 min; limite da linha do plano 1800 s (>=4x).
#passos 6
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r2b/taxa.sh $1 192000
lsusb > $1/lsusb_fim.txt
tend transport_r2b_192 $1/resultado.txt
exit 0
