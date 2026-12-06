# oito (P0b do usuario, gestora 2026-12-06): OITO cadeias completas (NAM Full + IR) simultaneas, execucao CONJUNTA medida no laco de
# audio. 1) rig sim do pacote /testes/nam/oito em bloco 6 (custo conjunto isolado, prova que as 8 instancias carregam); 2) autoconf
# degraus D0 (vazia), D3 (1 cadeia) e D8 (8 cadeias), 8 rodadas com a ordem sorteada, S1 N=1mf e S2 pareados, cargas 0 e 62,5 us/mf
# (~25 min): round trip com a cadeia completa e com as oito. Unidade = chamada. Modelo e IR de /rig (so cartao local).
# Com `curto` (QEMU): 1 rodada, passos de 3 s, rig sim N 300.
#passos 28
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
ck pacote_oito "test -f /testes/nam/oito/ir/ir.nbi"
tinfo ir_usada "$IRF (Mesa 4x12 Gods Cab 48k SM57 TS 1in cap pres 2, 23,2 ms, se /mesa412.nbi)"
NS=20000
test x$2 = xcurto && NS=300
tstep custo conjunto das 8 cadeias (rig sim, bloco 6)
mkdir $1/sim_b6
rig sim /testes/nam/oito n=$NS block=6 resultado=$1/sim_b6
tinfo custo_oito_b6 "$(grep 'INFO oito' $1/sim_b6/resultado.txt)"
# Lab 09:35 (H-d3): custo TIPICO de 1 cadeia (D3) em bloco 6; p50 > ~15 us indica custo fixo por bloco
tstep custo de 1 cadeia nam full + ir (rig sim, bloco 6)
mkdir $1/sim_d3_b6
rig sim /testes/nam/namir n=$NS block=6 resultado=$1/sim_d3_b6
tinfo custo_d3_b6 "$(grep 'INFO nam full' $1/sim_d3_b6/resultado.txt)"
test x$2 = xcurto && autoconf $1/real degraus=D0,D3,D8 chamadas=1 rapido=1 historico=/dados/testes/oito_hist
test x$2 = xcurto || autoconf $1/real $2 $3 $4 $5 degraus=D0,D3,D8 chamadas=8 historico=/dados/testes/oito_hist
ck real_resumo "grep 'degraus da cadeia:' $1/real/resumo.txt"
ck real_pareado "grep 'D8 carga 0.00 PAREADO' $1/real/resumo.txt"
tinfo real_resumo "$(grep 'degraus da cadeia:' $1/real/resumo.txt)"
tinfo real_avisos "$(grep -c AVISO $1/real/relatorio.txt) avisos, $(grep -c ERRO $1/real/relatorio.txt) erros"
tend oito $1/resultado.txt
exit 0
