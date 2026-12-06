# resamp_q2_pi (docs/MULTITAXA.md §8.1): custo por bloco do reamostrador de FASE MINIMA (qualidade 2, 129 taps a 192 kHz, 64 a 96 kHz) no Pi, 4 boards
# (bypass, 192k q1 como referencia, 192k q2, 96k q2), `rig sim` N = 20000 blocos de 64 amostras da taxa alta. O rig grava $1/resultado.txt (media, p50, p99, p99,9, pior).
# H1 pre-registrada: media da q2 a 192 kHz ~3,6 us (7,7 us da q1 x 129/277); criterio: media <= ~6 us (8 cadeias a 192 kHz, docs/MULTITAXA.md §2).
# Refutaria: media medida acima de 6 us. A latencia de ida e volta (~99 us pelo filtro; plugin no PC: pico 104 us, centroide 144 us) NAO e medida aqui:
# o `rig sim` nao devolve o audio (ver MULTITAXA §8.1). Duracao esperada no Pi: < 1 min; limite=300.
#passos 1
tstep custo do reamostrador q2 (4 boards)
rig sim /testes/resamp_q2_pi n=20000 resultado=$1 rotulo=resamp_q2_pi
exit 0
