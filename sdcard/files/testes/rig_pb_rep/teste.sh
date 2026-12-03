# Cenario B da trava do Player (sessao "Player no Pi"): o Player (rig vivo no /pb, sinal de teste interno, saida muda) 10 vezes SEGUIDAS em
# processos separados, a partir de boot novo. A 1a rodada ja e o cenario A (isolado); as outras mostram se o estado residual trava.
# Cada rodada grava $1/rN/resultado.txt (com a vigia: fase, local do laco, heartbeat e estado do kernel se travar). ~4 min; limite=420.
# Argumento `curto` (so para o QEMU): 3 rodadas.
tstart
test x$2 = xcurto && for i in 1 2 3 do source /testes/rig_pb_rep/um.sh $1 $i
test x$2 = xcurto || for i in 1 2 3 4 5 6 7 8 9 10 do source /testes/rig_pb_rep/um.sh $1 $i
tend rig_pb_rep $1/resultado.txt
exit 0
