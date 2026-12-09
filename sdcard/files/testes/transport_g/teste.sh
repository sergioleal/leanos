# transport_g (docs/transport/RESEARCH_BACKLOG.md 7.7): QUANTOS pacotes de antecedencia sao necessarios na faixa pratica (8 a 14 pacotes)?
# Pergunta (1): qual o menor lead conforme (aberto DIRETO no lead, sem a queda ao vivo) que toca, com 0 perdidos e integridade? Variavel: lead 2250(18, controle)/1750(14)/1500(12)/1250(10)/1125(9)/1000(8, minimo do codigo) us.
# Constantes: 48 kHz, Quantum usb0 porta 2 (xHCI0), cadeia vazia, conforme (dados no TD antes da entrega), soak por clique 1 min, cada ponto reabre o fluxo ja no lead (rig soak reabrir=1).
# Medidas por lead: saida_fluxo (tocados e eventos OUT crescem?), GLOBAL (n, perdidos, p50/p99, underruns, erros, gaps). Criterio: menor lead com perdidos=0, erros=0, underruns=0 e os 2 checks saida_ OK; depois repetir em outro boot.
# Falha do ponto e DADO (nao aborta o plano); o travamento em 16 pacotes na queda ao vivo fica no backlog (7.6), sem perseguir.
# Funil: afeta IO->cadeia->IO? sim (latencia minima); controlavel? sim; custo ~0. ~10 min esperados (6 x ~100 s); limite 2800 s (>=4x).
#passos 6
tstart
lsusb > $1/lsusb.txt
source /testes/transport_g/ponto.sh $1 2250 d reabrir=1
source /testes/transport_g/ponto.sh $1 1750 d reabrir=1
source /testes/transport_g/ponto.sh $1 1500 d reabrir=1
source /testes/transport_g/ponto.sh $1 1250 d reabrir=1
source /testes/transport_g/ponto.sh $1 1125 d reabrir=1
source /testes/transport_g/ponto.sh $1 1000 d reabrir=1
lsusb > $1/lsusb_fim.txt
tend transport_g $1/resultado.txt
exit 0
