# nam (gestora 2026-12-06 09:08; docs/AUTOCONFIG_PROPOSTA.md): degraus da cadeia a 48 kHz, so blocos alinhados ao USB.
# O custo do NAM por bloco (6/12/24/48/64) e da sessao plugins_custo_bloco. 1) simula=1 (so exercita o codigo); 2) autoconf degraus: D0 vazia, D1 ganho, D2a NAM Lite, D2b NAM Full, D2c IR, D3 NAM+IR; 8 rodadas, ordem dos degraus sorteada; cada chamada mede
# S1 N=1mf e S2 PAREADOS, guarda 0, cargas 0 e 62,5 us/mf (~60 min). Unidade = chamada. Modelo e IR de /rig (so cartao local).
# Com `curto` (QEMU): 1 rodada, passos de 3 s (nada disso decide).
#passos 63
tstart
mkdir /testes/nam/lite/models
mkdir /testes/nam/full/models
cp /rig/models/mesa.nbn /testes/nam/lite/models/mesa.nbn
cp /rig/models/mesa.nbn /testes/nam/full/models/mesa.nbn
mkdir /testes/nam/ir/ir
mkdir /testes/nam/namir/models
mkdir /testes/nam/namir/ir
cp /rig/models/mesa.nbn /testes/nam/namir/models/mesa.nbn
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp $IRF /testes/nam/ir/ir/ir.nbi
cp $IRF /testes/nam/namir/ir/ir.nbi
ck pacote_ir "test -f /testes/nam/namir/ir/ir.nbi"
tinfo ir_usada "$IRF (D2c/D3; Mesa 4x12 Gods Cab 48k SM57 TS 1in cap pres 2, 23,2 ms, se /mesa412.nbi)"
ck pacote_modelo "test -f /testes/nam/full/models/mesa.nbn"
autoconf $1/simula degraus=D0,D1,D2a,D2b,D2c,D3 chamadas=2 simula=1 semente=7
ck simula_resumo "grep 'degraus da cadeia:' $1/simula/resumo.txt"
ck simula_passos "grep '48 passos de dados de 48 previstos' $1/simula/resumo.txt"
ck simula_pareado "grep 'D3 carga 62.50 PAREADO' $1/simula/resumo.txt"
ck simula_vs_d0 "grep 'D2b - D0 carga 0.00 S2' $1/simula/resumo.txt"
ck simula_csv "grep taxa_hz,config,nivel,carga_us_mf,boot,abertura,chamada,n_cliques,p50_us,p99_us,integro,direto_p50_us,degrau $1/simula/degraus.csv"
test x$2 = xcurto && autoconf $1/real degraus=D0,D1,D2a,D2b,D2c,D3 chamadas=1 rapido=1 historico=/dados/testes/nam_hist
test x$2 = xcurto || autoconf $1/real $2 $3 $4 $5 degraus=D0,D1,D2a,D2b,D2c,D3 chamadas=8 historico=/dados/testes/nam_hist
ck real_resumo "grep 'degraus da cadeia:' $1/real/resumo.txt"
ck real_pareado "grep PAREADO $1/real/resumo.txt"
tinfo real_resumo "$(grep 'degraus da cadeia:' $1/real/resumo.txt)"
tinfo real_avisos "$(grep -c AVISO $1/real/relatorio.txt) avisos, $(grep -c ERRO $1/real/relatorio.txt) erros"
tend nam $1/resultado.txt
exit 0
