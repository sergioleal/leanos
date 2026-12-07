# longos (item 7 da diretriz do usuario 09:40; Lab/gestora 10:44): blocos >= 40 ms no rig sim. H-tempo: o evento e proporcional ao tempo
# de execucao (~1,2 por 10 s no #0217) -> ~6 em 60 s; 0 em >= 60 s refuta. Cada bloco longo sai datado em cntpct (o relogio do kernel)
# com duracao e nucleo. ir8def e namir8 a 48 kHz bloco 6: N 200000 + 60 s so contando/datando (tempo=60). ~3 min. `curto` (QEMU): N 300, 2 s.
#passos 3
#passo_s 200
tstart
mkdir /testes/longos/pk/models
mkdir /testes/longos/pk/ir
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp /rig/models/mesa.nbn /testes/longos/pk/models/mesa.nbn
cp $IRF /testes/longos/pk/ir/ir.nbi
ck pacote_longos "test -f /testes/longos/pk/ir/ir.nbi"
tinfo ir_usada "$IRF"
NS=200000
TS=60
test x$2 = xcurto && NS=300
test x$2 = xcurto && TS=2
tstep "longos: ir8def e namir8 bloco 6, N $NS + $TS s cada"
mkdir $1/sim_b6
rig sim /testes/longos/pk n=$NS block=6 tempo=$TS resultado=$1/sim_b6
ck rodou_longos "grep 'INFO tempo namir8:' $1/sim_b6/resultado.txt"
tinfo ir8def "$(grep 'INFO ir8def: media' $1/sim_b6/resultado.txt)"
tinfo namir8 "$(grep 'INFO namir8: media' $1/sim_b6/resultado.txt)"
tinfo longos_ir8def "$(grep 'INFO longos ir8def:' $1/sim_b6/resultado.txt)"
tinfo longos_namir8 "$(grep 'INFO longos namir8:' $1/sim_b6/resultado.txt)"
tinfo tempo_ir8def "$(grep 'INFO tempo ir8def:' $1/sim_b6/resultado.txt)"
tinfo tempo_namir8 "$(grep 'INFO tempo namir8:' $1/sim_b6/resultado.txt)"
tend longos $1/resultado.txt
exit 0
