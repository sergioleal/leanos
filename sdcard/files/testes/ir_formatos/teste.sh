# ir_formatos (docs/IR_FORMATOS.md; pedido do usuario 2026-12-06 09:56): 1 IR de cada celula NAO fracionaria da matriz de formatos
# (int16/int24/f32, 48/96/192 kHz, mono/estereo; 44,1/88,2 fora a pedido do usuario 15:52), convertidas no PC pelo ir2nbi e copiadas so
# para o cartao local como /irf07.nbi .. /irf18.nbi (nunca em repo nem pacote publicado). 1) rig sim em bloco 6 das 9 (custo por IR,
# H-len); 2) autoconf degraus D0 + F07..F11,F15,F16 (F17 = 1 s e F18 = 7 s so no rig sim), 2 rodadas, S1 N=1mf e S2 pareados, cargas 0 e 62,5 us/mf.
# Com `curto` (QEMU): 1 rodada de D0,F07,F15, passos de 3 s, rig sim N 300.
#passos 19
#passo_s 90
tstart
mkdir /testes/irf/todas/ir
for i in 07 08 09 10 11 15 16 17 18 do mkdir /testes/irf/f$i/ir ; cp /irf$i.nbi /testes/irf/f$i/ir/ir.nbi ; cp /irf$i.nbi /testes/irf/todas/ir/f$i.nbi
ck pacote_irf "test -f /testes/irf/todas/ir/f18.nbi"
tinfo mapa_f07 "48k i16 mono 53 ms"
tinfo mapa_f08 "48k i16 est 249 ms"
tinfo mapa_f09 "48k i24 mono"
tinfo mapa_f10 "48k i24 est"
tinfo mapa_f11 "48k f32 mono 105 ms"
tinfo mapa_f15 "96k i24 mono"
tinfo mapa_f16 "96k i24 est"
tinfo mapa_f17 "96k f32 mono 1000 ms"
tinfo mapa_f18 "192k i16 est 7067 ms balao tunel"
NS=20000
test x$2 = xcurto && NS=300
tstep custo das 9 IRs (rig sim, bloco 6)
mkdir $1/sim_b6
rig sim /testes/irf/todas n=$NS block=6 resultado=$1/sim_b6
tinfo custo_f07 "$(grep 'INFO f07:' $1/sim_b6/resultado.txt)"
tinfo custo_f08 "$(grep 'INFO f08:' $1/sim_b6/resultado.txt)"
tinfo custo_f09 "$(grep 'INFO f09:' $1/sim_b6/resultado.txt)"
tinfo custo_f10 "$(grep 'INFO f10:' $1/sim_b6/resultado.txt)"
tinfo custo_f11 "$(grep 'INFO f11:' $1/sim_b6/resultado.txt)"
tinfo custo_f15 "$(grep 'INFO f15:' $1/sim_b6/resultado.txt)"
tinfo custo_f16 "$(grep 'INFO f16:' $1/sim_b6/resultado.txt)"
tinfo custo_f17 "$(grep 'INFO f17:' $1/sim_b6/resultado.txt)"
tinfo custo_f18 "$(grep 'INFO f18:' $1/sim_b6/resultado.txt)"
test x$2 = xcurto && autoconf $1/real degraus=D0,F07,F15 nam=/testes/irf chamadas=1 rapido=1 historico=/dados/testes/irf_hist
test x$2 = xcurto || autoconf $1/real $2 $3 $4 $5 degraus=D0,F07,F08,F09,F10,F11,F15,F16 nam=/testes/irf chamadas=2 historico=/dados/testes/irf_hist
ck real_resumo "grep 'degraus da cadeia:' $1/real/resumo.txt"
ck real_pareado "grep 'F07 carga 0.00 PAREADO' $1/real/resumo.txt"
tinfo real_resumo "$(grep 'degraus da cadeia:' $1/real/resumo.txt)"
tinfo real_avisos "$(grep -c AVISO $1/real/relatorio.txt) avisos, $(grep -c ERRO $1/real/relatorio.txt) erros"
tend ir_formatos $1/resultado.txt
exit 0
