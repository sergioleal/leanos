# resamp_pi (docs/MULTITAXA.md §2): custo por bloco do reamostrador FIR polifasico (prototipo lops-plugins/resamp) no Pi, 5 boards
# (bypass, 192 kHz e 96 kHz, qualidades 1 e 0), `rig sim` N = 20000 blocos de 64 amostras da taxa alta, orcamento de referencia 1333 us
# (48 kHz; a 192 kHz o bloco de 64 amostras vale 333 us e a 96 kHz 667 us). O rig grava $1/resultado.txt (media, p50, p99, p99,9, pior).
# Estimativa pre-registrada (H, nada aprovado aqui): ~4 a 15 us por bloco. Criterio: 8 cadeias a 192 kHz (3 por nucleo, pior caso x2, <= 50% de 333 us)
# exigem media <= ~6 us por reamostrador (3 x (21,5 + R) x 2 <= 166 us); acima disso a conta de 8 cadeias multitaxa a 192 kHz so cabe sem folga de pior caso.
# Duracao esperada no Pi: < 1 min; limite=300.
#passos 1
tstep custo do reamostrador (5 boards)
rig sim /testes/resamp_pi n=20000 resultado=$1 rotulo=resamp_pi
exit 0
