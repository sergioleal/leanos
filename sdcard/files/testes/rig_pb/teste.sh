# Etapa 1 do player (sessao "Player no Pi"): o pacote do PluginBoard (/pb, modo LOPS) tocando de verdade.
# fonte=teste: o rig injeta um sinal de teste (-20 dBFS) na cadeia NAM+IR (no loopback ninguem injeta sinal) e deixa a saida MUDA,
# entao nao ha ruido nem realimentacao. Mede o custo do DSP COM sinal e prova que a cadeia produziu som (vivo_pico_cadeia).
# Termina sozinho em 20 s e grava o resultado.txt. Os modelos e IRs sao os do proprio usuario (nao vao ao git).
source /testes/rig/teste.sh $1 vivo pb fonte=teste secs=20
exit 0
