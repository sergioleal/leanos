# Varredura do ADIANTAMENTO (lead) no modo ATUAL (fila de pacotes; o minimo do kernel e 1,0 ms). Rode: source /lead.sh
# CABO: Main 1 (saida de cima, atras) -> entrada 1 (combo de tras). Ganho no minimo, volume baixo, 48V/Inst desligados.
# Cada passo e uma rodada de 20 cliques; cole as linhas RESUMO. Criterio de aceite do passo: perdas 0/20, erros +0,
# underruns +0 e jitter baixo (nao basta "voltou"). Passos de 125 us = 1 pacote USB.
echo lead.sh: varredura de 2.5 ate 1.0 ms em passos de 0.125 (2 rodadas por passo)
for v in 2.5 2.375 2.25 2.125 2.0 1.875 1.75 1.625 1.5 1.375 1.25 1.125 1.0 do audio lat $v a q ; audio lat $v a q
echo lead.sh: fim
