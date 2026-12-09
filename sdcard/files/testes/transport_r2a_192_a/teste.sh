# transport_r2a_192_a: R2a a 192 kHz, abertura a (pergunta e criterios em /testes/transport_r2a/teste.sh): 1 troca de taxa + 8 leads conformes x 1 min = 9 passos; ~11,5 min; limite da linha do plano 2800 s (>=4x).
# O pacote 'a' e o 'b' de uma taxa sao aberturas independentes (rig taxa reinicia o fluxo); rodar em boots/momentos separados.
#passos 9
tstart
lsusb > $1/lsusb.txt
source /testes/transport_r2a/taxa.sh $1 192000 a
lsusb > $1/lsusb_fim.txt
tend transport_r2a_192_a $1/resultado.txt
exit 0
