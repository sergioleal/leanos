# escala (diretriz do usuario 2026-12-07 09:40, itens 2, 3 e 5; gestora 09:46): rig sim (so CPU; 1 processo, 1 thread, as cadeias em
# serie no mesmo nucleo), 48 kHz, blocos 6/12/24/48, N 20000, DUAS execucoes independentes (r1, r2) de cada bloco: reproducao do #0216
# (nam8/ir8/ir8def/namir8), namir8def (convolucoes defasadas no tempo) e NAM isolado 1/2/3/4/6/8. ~6 min. `curto` (QEMU): N 300, 2 execucoes.
#passos 8
#passo_s 150
tstart
mkdir /testes/escala/pk/models
mkdir /testes/escala/pk/ir
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp /rig/models/mesa.nbn /testes/escala/pk/models/mesa.nbn
cp $IRF /testes/escala/pk/ir/ir.nbi
ck pacote_escala "test -f /testes/escala/pk/ir/ir.nbi"
tinfo ir_usada "$IRF"
NS=20000
test x$2 = xcurto && NS=300
for b in 6 12 24 48 do tstep "escala rig sim execucao 1 bloco $b" ; mkdir $1/sim_r1_b$b ; rig sim /testes/escala/pk n=$NS block=$b resultado=$1/sim_r1_b$b
for b in 6 12 24 48 do tstep "escala rig sim execucao 2 bloco $b" ; mkdir $1/sim_r2_b$b ; rig sim /testes/escala/pk n=$NS block=$b resultado=$1/sim_r2_b$b
tinfo nam1_r1_b6 "$(grep 'INFO nam1: media' $1/sim_r1_b6/resultado.txt)"
tinfo nam2_r1_b6 "$(grep 'INFO nam2: media' $1/sim_r1_b6/resultado.txt)"
tinfo nam3_r1_b6 "$(grep 'INFO nam3: media' $1/sim_r1_b6/resultado.txt)"
tinfo nam4_r1_b6 "$(grep 'INFO nam4: media' $1/sim_r1_b6/resultado.txt)"
tinfo nam6_r1_b6 "$(grep 'INFO nam6: media' $1/sim_r1_b6/resultado.txt)"
tinfo nam8_r1_b6 "$(grep 'INFO nam8: media' $1/sim_r1_b6/resultado.txt)"
tinfo ir8_r1_b6 "$(grep 'INFO ir8: media' $1/sim_r1_b6/resultado.txt)"
tinfo ir8def_r1_b6 "$(grep 'INFO ir8def: media' $1/sim_r1_b6/resultado.txt)"
tinfo namir8_r1_b6 "$(grep 'INFO namir8: media' $1/sim_r1_b6/resultado.txt)"
tinfo namir8def_r1_b6 "$(grep 'INFO namir8def: media' $1/sim_r1_b6/resultado.txt)"
tinfo nam1_r1_b24 "$(grep 'INFO nam1: media' $1/sim_r1_b24/resultado.txt)"
tinfo nam2_r1_b24 "$(grep 'INFO nam2: media' $1/sim_r1_b24/resultado.txt)"
tinfo nam3_r1_b24 "$(grep 'INFO nam3: media' $1/sim_r1_b24/resultado.txt)"
tinfo nam4_r1_b24 "$(grep 'INFO nam4: media' $1/sim_r1_b24/resultado.txt)"
tinfo nam6_r1_b24 "$(grep 'INFO nam6: media' $1/sim_r1_b24/resultado.txt)"
tinfo nam8_r1_b24 "$(grep 'INFO nam8: media' $1/sim_r1_b24/resultado.txt)"
tinfo ir8_r1_b24 "$(grep 'INFO ir8: media' $1/sim_r1_b24/resultado.txt)"
tinfo ir8def_r1_b24 "$(grep 'INFO ir8def: media' $1/sim_r1_b24/resultado.txt)"
tinfo namir8_r1_b24 "$(grep 'INFO namir8: media' $1/sim_r1_b24/resultado.txt)"
tinfo namir8def_r1_b24 "$(grep 'INFO namir8def: media' $1/sim_r1_b24/resultado.txt)"
tend escala $1/resultado.txt
exit 0
