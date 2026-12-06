# fronteira (#0214; diagnostico do #0213, gestora 2026-12-06 19:53): quantas cadeias completas (NAM A2 Full + IR de caixa) cabem
# por bloco, com round trip. 1) rig sim em bloco 6 (1 microquadro, 125 us) com 1, 2, 4, 6 e 8 cadeias na mesma chamada, N 20000
# (custo isolado); 2) autoconf degraus D0/D4/D6/D8 x blocos 6/12/24 quadros, 4 rodadas com a ordem sorteada, S1/S2 pareados, cargas
# 0 e 62,5 us/mf, toda chamada assentada e com ac=1. O b48 (todo integro no #0213) e o D3 (medido) ficam de fora. A 1a linha do
# resumo conta as chamadas travadas (vivo_travou) e sem retorno no loopback. Conferencias so em linhas dos primeiros 16 KB do
# arquivo (o grep do sh le 16 KB; foi o real_pareado do #0213). ~65 min. Modelo e IR de /rig (so cartao local).
# H-46: rig sim D8 em bloco 24 repetido 2x (o pior de 46134 us repete?). Com `curto` (QEMU): rig sim N 300 e 1 rodada de D0/D4/D8 nos blocos 6 e 24, passos de 3 s.
#passos 61
#passo_s 90
tstart
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
for p in namir dois quatro seis oito do mkdir /testes/nam/$p/models ; mkdir /testes/nam/$p/ir ; cp /rig/models/mesa.nbn /testes/nam/$p/models/mesa.nbn ; cp $IRF /testes/nam/$p/ir/ir.nbi
ck pacote_fronteira "test -f /testes/nam/seis/ir/ir.nbi"
tinfo ir_usada "$IRF"
NS=20000
test x$2 = xcurto && NS=300
for p in namir dois quatro seis oito do tstep "custo rig sim bloco 6: $p" ; mkdir $1/sim_$p ; rig sim /testes/nam/$p n=$NS block=6 resultado=$1/sim_$p
tinfo custo_1_b6 "$(grep 'INFO nam full' $1/sim_namir/resultado.txt)"
tinfo custo_dois_b6 "$(grep 'INFO dois: media' $1/sim_dois/resultado.txt)"
tinfo custo_quatro_b6 "$(grep 'INFO quatro: media' $1/sim_quatro/resultado.txt)"
tinfo custo_seis_b6 "$(grep 'INFO seis: media' $1/sim_seis/resultado.txt)"
tinfo custo_oito_b6 "$(grep 'INFO oito: media' $1/sim_oito/resultado.txt)"
# H-46 (Lab, gestora 21:12): o bloco de 46134 us do rig sim D8 em bloco 24 do #0213 repete? 2 execucoes, N 20000
for r in 1 2 do tstep "H-46 rig sim D8 bloco 24 execucao $r" ; mkdir $1/sim_d8_b24_$r ; rig sim /testes/nam/oito n=$NS block=24 resultado=$1/sim_d8_b24_$r ; tinfo custo_d8_b24_$r "$(grep 'INFO oito: media' $1/sim_d8_b24_$r/resultado.txt)"
test x$2 = xcurto && autoconf $1/real degraus=D0,D4,D8 blocos=6,24 chamadas=1 rapido=1 historico=/dados/testes/fronteira_hist
test x$2 = xcurto || autoconf $1/real $2 $3 $4 $5 degraus=D0,D4,D6,D8 blocos=6,12,24 chamadas=4 historico=/dados/testes/fronteira_hist
ck real_resumo "grep 'degraus da cadeia:' $1/real/resumo.txt"
ck real_pareado "grep 'D0b6 carga 0.00 PAREADO' $1/real/resumo.txt"
tinfo real_resumo "$(grep 'degraus da cadeia:' $1/real/resumo.txt)"
tend fronteira $1/resultado.txt
exit 0
