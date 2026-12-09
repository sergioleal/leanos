# transport_r2a_192_b: R2a a 192 kHz, abertura b (pergunta e criterios em /testes/transport_r2a/teste.sh): 1 troca de taxa + 5 leads conformes (3000, 2500, 2250, 2125, 2000 us) x 1 min = 6 passos; ~7 min; limite da linha do plano 1800 s (>=4x).
# O pacote 'a' e o 'b' de uma taxa sao aberturas independentes (rig taxa reinicia o fluxo); rodar em boots/momentos separados.
#passos 6
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r2a/taxa.sh $1 192000 b
lsusb > $1/lsusb_fim.txt
tend transport_r2a_192_b $1/resultado.txt
exit 0
