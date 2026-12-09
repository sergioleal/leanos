# transport_f (docs/transport/RESEARCH_BACKLOG.md 7.6): varredura da QUEDA AO VIVO (reabre em modo normal, depois conforme=L) com 19/17/15 pacotes.
# Pergunta (1): o limiar da queda ao vivo e exatamente 16 pacotes (H1', previsao deterministica: 15 trava, 17 e 19 tocam)? Variavel: lead 2375/2125/1875 us. Controle: 3000.
# Constantes: 48 kHz, Quantum usb0 porta 2, cadeia vazia, conforme, soak por clique 1 min, cada ponto precedido de reabertura (rig taxa).
# H1' sustentada se 2375 e 2125 tocam e 1875 trava (eventos OUT 0); refutada se 2125 travar ou 1875 tocar. Ordem: o ponto que deve travar vai por ultimo.
# Funil: afeta IO->cadeia->IO? sim; controlavel? sim; custo ~0. ~8 min esperados; limite 2400 s (>=4x).
#passos 8
tstart
lsusb > $1/lsusb.txt
for L in 3000 2375 2125 1875 do source /testes/transport_f/ponto.sh $1 $L
lsusb > $1/lsusb_fim.txt
tend transport_f $1/resultado.txt
exit 0
