# transport_e (docs/transport/RESEARCH_BACKLOG.md 7.6): o travamento do lead <= 2000 us e deadlock da queda ao vivo (H1') ou profundidade (H2)?
# Pergunta (1): com o fluxo ABERTO ja no lead (sem a queda ao vivo 464->lead), o lead de 2000 us (16 pacotes) toca? E 1500 e 1000 us?
# Variavel: lead e modo de entrada (d = aberto direto no lead; v = queda ao vivo a partir do modo normal). Constantes: 48 kHz, Quantum usb0 porta 2, cadeia vazia, conforme, soak por clique 1 min.
# H1' (deadlock da queda: sobram 16 TDs sem IOC no modo normal; xhci.rs feed/queue_out): d2000 TOCA e v2125 TOCA e v2000 TRAVA.
# H2 (profundidade <= 16 para o endpoint): d2000 TRAVA (eventos OUT 0). H3 (exigencia do xHC): so se H1' e H2 falharem.
# Controles: d3000 tem que tocar; v2125 (17 pacotes) e v2000 repetem o que a queda ao vivo ja deu (#0237/#0240: 2250 toca, 2000 trava).
# Beneficio: decide se leads de 1000 a 2000 us existem e se o conserto e simplificar (IOC no ultimo TD enfileirado) em vez de mecanismo novo. So propor driver depois.
# Funil: afeta IO->cadeia->IO? sim (latencia minima conforme); controlavel? sim; custo ~0 (opt-in reabrir=1 no rig). ~10 min esperados (6 x ~100 s); limite 2800 s (>=4x).
#passos 6
tstart
lsusb > $1/lsusb.txt
source /testes/transport_e/ponto.sh $1 3000 d reabrir=1
source /testes/transport_e/ponto.sh $1 2000 d reabrir=1
source /testes/transport_e/ponto.sh $1 1500 d reabrir=1
source /testes/transport_e/ponto.sh $1 1000 d reabrir=1
source /testes/transport_e/ponto.sh $1 2125 v aovivo=1
source /testes/transport_e/ponto.sh $1 2000 v aovivo=1
lsusb > $1/lsusb_fim.txt
tend transport_e $1/resultado.txt
exit 0
