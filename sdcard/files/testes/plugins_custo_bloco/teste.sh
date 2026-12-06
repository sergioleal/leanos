# Custo por tamanho de bloco (docs/MULTITAXA.md §7): os 12 boards do plugins_custo + NAM Full e NAM Lite sozinhos, com `rig sim block=N`
# em N = 6, 12, 24, 48 e 64 amostras (1/2/4/8 microquadros de 125 us a 48 kHz; 64 e a referencia ja medida). 20000 blocos por board
# (curto: 3000). Cada tamanho grava $1/b<N>/resultado.txt (media, p50, p99, p99,9, pior por board; orcamento = N/48 ms). O IR nao entra:
# so aceita blocos potencia de 2 de 16 a 128. O modelo vem de /rig (models/mesa.nbn, copiado pelo sd-stage).
# Modelo a ajustar na analise: custo(N) = fixo + por_amostra x N. Duracao esperada no Pi: < 5 min; limite=900.
#passos 5
tstart
NB=20000
test x$2 = xcurto && NB=3000
mkdir /testes/plugins_custo_bloco/models
cp /rig/models/mesa.nbn /testes/plugins_custo_bloco/models/mesa.nbn
ck pacote_modelo "test -f /testes/plugins_custo_bloco/models/mesa.nbn"
tinfo config "rig sim N $NB chamadas por board e por tamanho de bloco; 48 kHz; blocos 6 12 24 48 64"
for b in 6 12 24 48 64 do tstep "bloco $b amostras" ; mkdir $1/b$b ; rig sim /testes/plugins_custo_bloco n=$NB block=$b resultado=$1/b$b rotulo=plugins_custo_bloco
for b in 6 12 24 48 64 do ck bloco_$b "grep -q 'INFO nam Full' $1/b$b/resultado.txt"
for b in 6 12 24 48 64 do tinfo nam_full_b$b "$(grep 'INFO nam Full' $1/b$b/resultado.txt)"
for b in 6 12 24 48 64 do tinfo octave12_b$b "$(grep 'octave +12' $1/b$b/resultado.txt)"
tend plugins_custo_bloco $1/resultado.txt
exit 0
