# transport_r2a_192_b: R2a a 192 kHz, abertura b (pergunta e criterios em /testes/transport_r2a/teste.sh): 6 leads conformes (3000, 2250, 2125, 2000, 1750, 1500 us), cada um com reabertura, x 1 min = 12 passos; ~11 min; limite da linha do plano 2800 s (>=4x).
# O pacote 'a' e o 'b' de uma taxa sao aberturas independentes (rig taxa reinicia o fluxo); rodar em boots/momentos separados.
#passos 12
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r2a/taxa.sh $1 192000 b
lsusb > $1/lsusb_fim.txt
tend transport_r2a_192_b $1/resultado.txt
exit 0
