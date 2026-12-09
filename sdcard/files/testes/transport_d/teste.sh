# transport_d (docs/transport/RESEARCH_BACKLOG.md 7.5): o travamento da fila OUT com lead <= 2000 us e H1 (transicao ao vivo) ou H2 (profundidade)?
# Pergunta (1): com o fluxo REABERTO (rig taxa) antes de cada lead, o lead conforme de 2000 us (16 pacotes) toca? Variavel: lead 3000/2250/2000 us, cada um precedido de reabertura.
# Constantes: 48 kHz, Quantum usb0 porta 2 (xHCI0), cadeia vazia, modo atual conforme (dados no TD antes da entrega), soak por clique 1 min. Controles: 3000 e 2250 (funcionaram no #0237).
# Instrumentacao: a do soak + 2 checagens novas do rig quando ha conforme= (saida_tocados_cresceu: quadros tocados+silencio cresceu; saida_eventos_out: eventos - entrada - feedback > 0).
# H1 (transicao ao vivo) SUSTENTADA se 2000 us passar as duas checagens reaberto; REFUTADA se travar reaberto (entao vale H2: profundidade) ; H3 so se H1 e H2 refutadas.
# Controles: se 3000 ou 2250 falharem reabertos, a reabertura muda o que funcionava (resultado invalido para H1).
# Beneficio: decide se os leads <= 2000 us existem e se o driver precisa de simplificacao (IOC por TD / done por MFINDEX; so propor depois). Encerra: 3 linhas saida_fluxo.
# Funil: afeta IO->cadeia->IO? sim (latencia minima conforme); controlavel? sim; custo ~0 (so um check do rig, opt-in por conforme=). ~6 min esperados (3 x (reabertura ~15 s + soak ~100 s)); limite 1800 s (>=4x).
#passos 6
tstart
lsusb > $1/lsusb.txt
for L in 3000 2250 2000 do source /testes/transport_d/ponto.sh $1 $L
lsusb > $1/lsusb_fim.txt
tend transport_d $1/resultado.txt
exit 0
