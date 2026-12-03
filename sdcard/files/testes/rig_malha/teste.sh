# FASE 1 do Player (sessao "Player no Pi"): latencia REAL pela cadeia DSP, blocos 16/32/64/128, passa-direto e /pb, com a malha
# fechada pela cadeia: o clique de medida sai na fila de saida do rig, volta pela captura (1o retorno = round trip direto), o rig o
# processa na cadeia (so ele passa: porta aberta) e escreve a saida, e o clique volta de novo (2o retorno = round trip pela cadeia).
# Por rodada: p50/p99/p99,9/max, acrescimo sobre o direto, custo medio/P99/P99,9/max por bloco, violacoes de deadline, perdas e a linha
# malha_tabela (valores para o site). Jitter com DUAS metricas separadas (dentro do patamar x transicoes entre patamares de 125 us).
# 8 rodadas de ~50 s: limite=600. Argumento `curto` (so o QEMU): secs=10 e so N=64.
tstart
test x$2 = xcurto && source /testes/rig_malha/um.sh $1 64 passa 10
test x$2 = xcurto || for n in 16 32 64 128 do source /testes/rig_malha/um.sh $1 $n passa 40
test x$2 = xcurto || for n in 16 32 64 128 do source /testes/rig_malha/um.sh $1 $n pb 40
tend rig_malha $1/resultado.txt
exit 0
