# Etapa 1 do player (sessao "Player no Pi"): o pacote do PluginBoard (/pb, modo LOPS) ao vivo no loopback Main 1 -> entrada 1.
# Conta perdas, erros, underruns e gaps com NAM e IR de verdade. Os modelos e IRs sao os do proprio usuario (nao vao ao git).
source /testes/rig/teste.sh $1 vivo pb secs=20
exit 0
