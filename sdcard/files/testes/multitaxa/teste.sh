# multitaxa (proposta do usuario 2026-12-07, gestora 07:40; docs/MULTITAXA.md secao 10): a MESMA IR de 48 kHz em 4 cenarios.
# A: USB 48 kHz, IR 48 kHz (referencia). B: USB 96 kHz, IR reamostrada no carregamento. C: USB 192 kHz, idem. D: USB 192 kHz,
# processamento a 48 kHz (o host desce/sobe a taxa em tempo real, q2 = fase minima). Ordem: reamostrador sozinho, + IR, + NAM, 8 cadeias
# (NAM so a 48 kHz: B/C so com a IR). 1) rig sim (custo, p50/p99/p99,9/pior, blocos acima do prazo de 1 microquadro = 125 us),
# N 20000, em 1 e 2 microquadros por taxa. 2) round trip: autoconf degraus a 48 kHz (D0/FAI/FAN/FA8 x blocos 6,12), rig taxa 96 kHz
# (D0/FBI x 12,24), rig taxa 192 kHz (D0/FCI/FDR/FDI/FDN/FD8 x 24,48), 3 rodadas, S1/S2 pareados, cargas 0 e 62,5; volta a 48 kHz.
# Fidelidade: no PC (nam/tests/multitaxa.rs, mesmo codigo). ~105 min. Modelo e IR de /rig (so cartao local). Com `curto` (QEMU): N 300,
# 1 rodada so na taxa ativa (o QEMU nao troca de taxa), passos de 3 s. Com `sim`: so o rig sim (custo); `real`: custo + round trip.
#passos 100
#passo_s 150
tstart
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
for p in fai fan fa8 fbi fci fdr fdi fdn fd8 do mkdir /testes/nam/$p/models ; mkdir /testes/nam/$p/ir ; cp /rig/models/mesa.nbn /testes/nam/$p/models/mesa.nbn ; cp $IRF /testes/nam/$p/ir/ir.nbi
ck pacote_multitaxa "test -f /testes/nam/fd8/ir/ir.nbi"
tinfo ir_usada "$IRF"
NS=20000
test x$2 = xcurto && NS=300
for p in fai fan fa8 do tstep "custo rig sim 48000 Hz bloco 6: $p" ; mkdir $1/sim_${p}_b6 ; rig sim /testes/nam/$p n=$NS block=6 hz=48000 resultado=$1/sim_${p}_b6
for p in fai fan fa8 do tstep "custo rig sim 48000 Hz bloco 12: $p" ; mkdir $1/sim_${p}_b12 ; rig sim /testes/nam/$p n=$NS block=12 hz=48000 resultado=$1/sim_${p}_b12
for p in fbi do tstep "custo rig sim 96000 Hz bloco 12: $p" ; mkdir $1/sim_${p}_b12 ; rig sim /testes/nam/$p n=$NS block=12 hz=96000 resultado=$1/sim_${p}_b12
for p in fbi do tstep "custo rig sim 96000 Hz bloco 24: $p" ; mkdir $1/sim_${p}_b24 ; rig sim /testes/nam/$p n=$NS block=24 hz=96000 resultado=$1/sim_${p}_b24
for p in fci fdr fdi fdn fd8 do tstep "custo rig sim 192000 Hz bloco 24: $p" ; mkdir $1/sim_${p}_b24 ; rig sim /testes/nam/$p n=$NS block=24 hz=192000 resultado=$1/sim_${p}_b24
for p in fci fdr fdi fdn fd8 do tstep "custo rig sim 192000 Hz bloco 48: $p" ; mkdir $1/sim_${p}_b48 ; rig sim /testes/nam/$p n=$NS block=48 hz=192000 resultado=$1/sim_${p}_b48
tinfo custo_fai_b6 "$(grep 'INFO a_ir: media' $1/sim_fai_b6/resultado.txt)"
tinfo custo_fan_b6 "$(grep 'INFO a_namir: media' $1/sim_fan_b6/resultado.txt)"
tinfo custo_fa8_b6 "$(grep 'INFO a_oito: media' $1/sim_fa8_b6/resultado.txt)"
tinfo custo_fai_b12 "$(grep 'INFO a_ir: media' $1/sim_fai_b12/resultado.txt)"
tinfo custo_fan_b12 "$(grep 'INFO a_namir: media' $1/sim_fan_b12/resultado.txt)"
tinfo custo_fa8_b12 "$(grep 'INFO a_oito: media' $1/sim_fa8_b12/resultado.txt)"
tinfo custo_fbi_b12 "$(grep 'INFO b_ir: media' $1/sim_fbi_b12/resultado.txt)"
tinfo custo_fbi_b24 "$(grep 'INFO b_ir: media' $1/sim_fbi_b24/resultado.txt)"
tinfo custo_fci_b24 "$(grep 'INFO c_ir: media' $1/sim_fci_b24/resultado.txt)"
tinfo custo_fdr_b24 "$(grep 'INFO d_resamp: media' $1/sim_fdr_b24/resultado.txt)"
tinfo custo_fdi_b24 "$(grep 'INFO d_ir: media' $1/sim_fdi_b24/resultado.txt)"
tinfo custo_fdn_b24 "$(grep 'INFO d_namir: media' $1/sim_fdn_b24/resultado.txt)"
tinfo custo_fd8_b24 "$(grep 'INFO d_oito: media' $1/sim_fd8_b24/resultado.txt)"
tinfo custo_fci_b48 "$(grep 'INFO c_ir: media' $1/sim_fci_b48/resultado.txt)"
tinfo custo_fdr_b48 "$(grep 'INFO d_resamp: media' $1/sim_fdr_b48/resultado.txt)"
tinfo custo_fdi_b48 "$(grep 'INFO d_ir: media' $1/sim_fdi_b48/resultado.txt)"
tinfo custo_fdn_b48 "$(grep 'INFO d_namir: media' $1/sim_fdn_b48/resultado.txt)"
tinfo custo_fd8_b48 "$(grep 'INFO d_oito: media' $1/sim_fd8_b48/resultado.txt)"
tinfo dsp_d "$(grep 'INFO dsp d_ir' $1/sim_fdi_b24/resultado.txt)"
tinfo dsp_c "$(grep 'INFO dsp c_ir' $1/sim_fci_b24/resultado.txt)"
tinfo lat_d "$(grep 'INFO latencia d_oito' $1/sim_fd8_b24/resultado.txt)"
test x$2 = xcurto && autoconf $1/a degraus=D0,FAI blocos=6 chamadas=1 rapido=1 historico=/dados/testes/multitaxa_hist
test x$2 = xcurto && autoconf $1/cd degraus=D0,FDR,FDI blocos=24 chamadas=1 rapido=1 historico=/dados/testes/multitaxa_hist
test x$2 = xreal && autoconf $1/a degraus=D0,FAI,FAN,FA8 blocos=6,12 chamadas=3 historico=/dados/testes/multitaxa_hist
test x$2 = xreal && rig taxa $1/t96 hz=96000
test x$2 = xreal && autoconf $1/b degraus=D0,FBI blocos=12,24 chamadas=3 historico=/dados/testes/multitaxa_hist
test x$2 = xreal && rig taxa $1/t192 hz=192000
test x$2 = xreal && autoconf $1/cd degraus=D0,FCI,FDR,FDI,FDN,FD8 blocos=24,48 chamadas=3 historico=/dados/testes/multitaxa_hist
test x$2 = xreal && rig taxa $1/t48 hz=48000
test x$2 = xreal && tinfo taxa96 "$(grep 'taxa_ativa' $1/t96/resultado.txt)"
test x$2 = xreal && tinfo taxa192 "$(grep 'taxa_ativa' $1/t192/resultado.txt)"
test x$2 = xreal && tinfo taxa48 "$(grep 'taxa_ativa' $1/t48/resultado.txt)"
test x$2 = xsim || ck a_resumo "grep 'degraus da cadeia:' $1/a/resumo.txt"
test x$2 = xsim || ck cd_resumo "grep 'degraus da cadeia:' $1/cd/resumo.txt"
test x$2 = xreal && ck b_resumo "grep 'degraus da cadeia:' $1/b/resumo.txt"
test x$2 = xsim || tinfo a_resumo "$(grep 'degraus da cadeia:' $1/a/resumo.txt)"
test x$2 = xreal && tinfo b_resumo "$(grep 'degraus da cadeia:' $1/b/resumo.txt)"
test x$2 = xsim || tinfo cd_resumo "$(grep 'degraus da cadeia:' $1/cd/resumo.txt)"
tend multitaxa $1/resultado.txt
exit 0
