# decomp (#0215; proposta do usuario, gestora 2026-12-06 20:25): decompor o D8 (8 cadeias NAM Full + IR) nos componentes para achar a
# origem do sobrecusto, antes de promover um bloco maior como referencia. rig sim (so CPU, mesmo metodo do #0213), 48 kHz, blocos
# 6/12/24/48, N 20000, um board por cenario (pk/rig.txt): 1x e 8x de LOPS (gate+eq+delay), octave, tuner, NAM Full, IR, IR defasada
# (H2) e NAM+IR (repetido no mesmo boot, H3). Por board o rig sim da media/p50/p99/p99,9/pior, blocos acima de 50%/100% e a latencia
# declarada; a razao 8x/1x e o custo por amostra saem na analise. Hipoteses em docs/BLOCOS_OITO.md. ~3 min. `curto` (QEMU): N 300.
#passos 4
#passo_s 120
tstart
mkdir /testes/decomp/pk/models
mkdir /testes/decomp/pk/ir
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp /rig/models/mesa.nbn /testes/decomp/pk/models/mesa.nbn
cp $IRF /testes/decomp/pk/ir/ir.nbi
ck pacote_decomp "test -f /testes/decomp/pk/ir/ir.nbi"
tinfo ir_usada "$IRF"
NS=20000
test x$2 = xcurto && NS=300
for b in 6 12 24 48 do tstep "decomposicao rig sim bloco $b" ; mkdir $1/sim_b$b ; rig sim /testes/decomp/pk n=$NS block=$b resultado=$1/sim_b$b
tinfo nam8_b6 "$(grep 'INFO nam8: media' $1/sim_b6/resultado.txt)"
tinfo ir8_b6 "$(grep 'INFO ir8: media' $1/sim_b6/resultado.txt)"
tinfo ir8def_b6 "$(grep 'INFO ir8def: media' $1/sim_b6/resultado.txt)"
tinfo namir8_b6 "$(grep 'INFO namir8: media' $1/sim_b6/resultado.txt)"
tinfo nam8_b12 "$(grep 'INFO nam8: media' $1/sim_b12/resultado.txt)"
tinfo ir8_b12 "$(grep 'INFO ir8: media' $1/sim_b12/resultado.txt)"
tinfo ir8def_b12 "$(grep 'INFO ir8def: media' $1/sim_b12/resultado.txt)"
tinfo namir8_b12 "$(grep 'INFO namir8: media' $1/sim_b12/resultado.txt)"
tinfo nam8_b24 "$(grep 'INFO nam8: media' $1/sim_b24/resultado.txt)"
tinfo ir8_b24 "$(grep 'INFO ir8: media' $1/sim_b24/resultado.txt)"
tinfo ir8def_b24 "$(grep 'INFO ir8def: media' $1/sim_b24/resultado.txt)"
tinfo namir8_b24 "$(grep 'INFO namir8: media' $1/sim_b24/resultado.txt)"
tinfo nam8_b48 "$(grep 'INFO nam8: media' $1/sim_b48/resultado.txt)"
tinfo ir8_b48 "$(grep 'INFO ir8: media' $1/sim_b48/resultado.txt)"
tinfo ir8def_b48 "$(grep 'INFO ir8def: media' $1/sim_b48/resultado.txt)"
tinfo namir8_b48 "$(grep 'INFO namir8: media' $1/sim_b48/resultado.txt)"
tend decomp $1/resultado.txt
exit 0
