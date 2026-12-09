# transport_r1b_48: R1b (sentinela do IN, so leitura; pergunta e criterios em /testes/transport_r1b/taxa.sh e RESEARCH_BACKLOG 7) a 48 kHz: 2 aberturas x (troca de taxa + sentinela ~25 s) = 4 passos; ~2,5 min; limite da linha do plano 600 s (>=4x).
#passos 4
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r1b/taxa.sh $1 48000
lsusb > $1/lsusb_fim.txt
tend transport_r1b_48 $1/resultado.txt
exit 0
