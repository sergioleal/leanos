# blocos (P0 do usuario, gestora 2026-12-06 17:58): cadeia completa (D3 = NAM A2 Full + IR de caixa) e OITO cadeias completas
# simultaneas (D8, execucao CONJUNTA na mesma chamada do laco de audio, nao soma de projecoes) nos blocos de 6, 12, 24 e 48 quadros
# (1, 2, 4 e 8 microquadros a 48 kHz; o NAM so roda a 48 kHz), COM round trip. 1) rig sim de D3 e D8 em cada bloco (custo isolado);
# 2) autoconf degraus D0/D3/D8 x blocos 6/12/24/48, 4 rodadas com a ordem sorteada, S1/S2 pareados, cargas 0 e 62,5 us/mf, toda
# chamada assentada e com ac=1 (8267de2): round trip, custo da cadeia por bloco no laco real (P99,9 e max) e p50 do aquecimento (H6).
# ~65 min. Modelo e IR de /rig (so cartao local). Com `curto` (QEMU): 1 rodada de D0/D3/D8 nos blocos 6 e 48, passos de 3 s, rig sim N 300.
#passos 58
#passo_s 90
tstart
mkdir /testes/nam/namir/models
mkdir /testes/nam/namir/ir
mkdir /testes/nam/oito/models
mkdir /testes/nam/oito/ir
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp /rig/models/mesa.nbn /testes/nam/namir/models/mesa.nbn
cp $IRF /testes/nam/namir/ir/ir.nbi
cp /rig/models/mesa.nbn /testes/nam/oito/models/mesa.nbn
cp $IRF /testes/nam/oito/ir/ir.nbi
ck pacote_blocos "test -f /testes/nam/oito/ir/ir.nbi"
tinfo ir_usada "$IRF"
NS=20000
test x$2 = xcurto && NS=300
for b in 6 12 24 48 do tstep "custo D3 e D8 rig sim bloco $b" ; mkdir $1/sim_d3_b$b ; rig sim /testes/nam/namir n=$NS block=$b resultado=$1/sim_d3_b$b ; mkdir $1/sim_d8_b$b ; rig sim /testes/nam/oito n=$NS block=$b resultado=$1/sim_d8_b$b
for b in 6 12 24 48 do tinfo custo_d3_b$b "$(grep 'INFO nam full' $1/sim_d3_b$b/resultado.txt)" ; tinfo custo_d8_b$b "$(grep 'INFO oito' $1/sim_d8_b$b/resultado.txt)"
test x$2 = xcurto && autoconf $1/real degraus=D0,D3,D8 blocos=6,48 chamadas=1 rapido=1 historico=/dados/testes/blocos_hist
test x$2 = xcurto || autoconf $1/real $2 $3 $4 $5 degraus=D0,D3,D8 blocos=6,12,24,48 chamadas=4 historico=/dados/testes/blocos_hist
ck real_resumo "grep 'degraus da cadeia:' $1/real/resumo.txt"
ck real_pareado "grep 'D8b48 carga 0.00 PAREADO' $1/real/resumo.txt"
tinfo real_resumo "$(grep 'degraus da cadeia:' $1/real/resumo.txt)"
tinfo real_avisos "$(grep -c AVISO $1/real/relatorio.txt) avisos, $(grep -c ERRO $1/real/relatorio.txt) erros"
tend blocos $1/resultado.txt
exit 0
