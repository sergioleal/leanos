# Custo por bloco dos plugins LOPS gate, eq, octave, delay, mute, meter, metronome e tuner (docs/medicao-pi/LEIAME.md): `rig sim` com o rig.txt desta pasta
# (12 boards), N = 6000 blocos de 64 amostras, 48 kHz, orcamento 1333 us. O proprio rig grava $1/resultado.txt (media, p50, p99,
# pior, blocos acima de 50% e de 100%). Octave: pior bloco > 50% do orcamento OU qualquer bloco > 100% = FALHA (criterio
# pre-registrado, 2026-12-05); falha e registrada, o roteiro termina com exit 0.
#passos 1
tstep custo dos plugins LOPS
rig sim /testes/plugins_custo n=6000 resultado=$1
exit 0
