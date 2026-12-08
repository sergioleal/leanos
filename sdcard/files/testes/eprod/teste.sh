# eprod (gestora 08:08/08:18/08:27, decisao do usuario): matriz do PRODUTO na QUANTUM, cadeia no caminho real do audio (thread de audio
# real, RT, 48 kHz, bloco 6 = 1 microquadro, guarda 0, S1/S2 pareados, carga 0). Celulas (22): vazia (D0, medida por si) + 1, 2 e 8 cadeias
# x {so NAM, so IR, NAM+IR, NAM+IR+n LOPS (n = 1 ganho, 2 +gate, 4 +2 EQ)}, e 8 cadeias DEFASADAS (fase da IR distinta por cadeia, como o
# ir8def) de so IR, NAM+IR e NAM+IR+4 LOPS contra as mesmas ALINHADAS. Pacotes /testes/nam/f*. Ranking: 3 boots (A-C, o Pi reinicia
# sozinho), 1 chamada x 4 passos de 30 s = 120 s por celula por boot, ordem sorteada. Por boot: rig sim de cada celula (custo isolado,
# bloco 6) e info no inicio/fim (Ticks/IRQs por nucleo). Metrica por celula no resumo (linhas METRICA). Sem observador, sem instrumento novo.
# Quantum na pos3 (usb0 p2), pos1 vazia. CSVs em /dados/testes/eprod_hist. Com `curto` (QEMU): rig sim N 300, D0/FN1/FL4C8D com passos de 3 s.
#passos 25
#passo_s 600
tstart
R=/dados/testes/eprod_hist
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_C.txt"
test $B = X && tinfo fim "os 3 boots ja rodaram (fim_C.txt): nada a fazer"
test $B = X && tend eprod $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "boot $B do eprod (pasta $D)"
# RETORNO DO CLIQUE (gestora: aborta cedo e diz qual canal de entrada recebeu o que): a pre-verificacao do rig soak (~6 s, 1 clique
# a cada 100 ms, pico por canal c1..c6). Sem retorno: o boot para aqui (sem fim_$B, sem reboot) e o resultado diz o porque.
tstep "boot $B: retorno do clique (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_manual "$(grep 'MANUAL' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend eprod $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
for p in fn1 fi1 fni1 fl1c1 fl2c1 fl4c1 fn2 fi2 fni2 fl1c2 fl2c2 fl4c2 fn8 fi8 fni8 fl1c8 fl2c8 fl4c8 fi8d fni8d fl4c8d do mkdir /testes/nam/$p/models ; mkdir /testes/nam/$p/ir ; cp /rig/models/mesa.nbn /testes/nam/$p/models/mesa.nbn ; cp $IRF /testes/nam/$p/ir/ir.nbi
ck pacotes "test -f /testes/nam/fl4c8d/ir/ir.nbi"
tinfo ir_usada "$IRF"
unset IRF
tstep "boot $B: taxa 48 kHz e custo isolado (rig sim, bloco 6)"
rig taxa $D/t48 hz=48000
# 2a verificacao DEPOIS do rig taxa (que reseta a porta da Quantum): decide H2 do loopback (#0219 x #0221/#0223: reset cedo deixa a
# saida muda?). Antes ok e aqui sem retorno = H2 sustentada; o boot para aqui.
mkdir $D/retorno2
test x$2 = xcurto && write $D/retorno2_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno2 so=preverif
grep -q 'OK soak_retorno' $D/retorno2/resultado.txt && write $D/retorno2_ok.txt clique voltou depois do rig taxa
tinfo retorno2 "$(grep 'INFO soak_preverif' $D/retorno2/resultado.txt)"
test -f $D/retorno2_ok.txt || ck retorno_clique_pos_taxa "test -f $D/retorno2_ok.txt"
test -f $D/retorno2_ok.txt || tend eprod $1/resultado.txt
test -f $D/retorno2_ok.txt || exit 0
NS=20000
test x$2 = xcurto && NS=300
for p in fn1 fi1 fni1 fl1c1 fl2c1 fl4c1 fn2 fi2 fni2 fl1c2 fl2c2 fl4c2 fn8 fi8 fni8 fl1c8 fl2c8 fl4c8 fi8d fni8d fl4c8d do mkdir $D/sim_$p ; rig sim /testes/nam/$p n=$NS block=6 resultado=$D/sim_$p
for p in fn1 fi1 fni1 fl1c1 fl2c1 fl4c1 fn2 fi2 fni2 fl1c2 fl2c2 fl4c2 fn8 fi8 fni8 fl1c8 fl2c8 fl4c8 fi8d fni8d fl4c8d do ck sim_$p "grep -q 'INFO $p' $D/sim_$p/resultado.txt"
tinfo custo_fni8_b6 "$(grep 'INFO fni8:' $D/sim_fni8/resultado.txt)"
tinfo custo_fni8d_b6 "$(grep 'INFO fni8d' $D/sim_fni8d/resultado.txt)"
test x$2 = xcurto && autoconf $D/real degraus=D0,FN1,FL4C8D chamadas=1 carga=0 rapido=1 historico=$R
test x$2 = xcurto || autoconf $D/real degraus=D0,FN1,FI1,FNI1,FL1C1,FL2C1,FL4C1,FN2,FI2,FNI2,FL1C2,FL2C2,FL4C2,FN8,FI8,FNI8,FL1C8,FL2C8,FL4C8,FI8D,FNI8D,FL4C8D chamadas=1 seg=30 carga=0 historico=$R
ck real_resumo "grep 'degraus da cadeia:' $D/real/resumo.txt"
tinfo real_resumo "$(grep 'degraus da cadeia:' $D/real/resumo.txt)"
info > $D/info_fim.txt
ck contadores "grep -q 'Ticks/nuc : c0=' $D/info_fim.txt"
write $R/fim_$B.txt boot $B feito
unset NS
test $B = C || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
test $B = C || tend eprod $1/resultado.txt
test $B = C || sleep 2
test $B = C || reboot
tinfo fim "boot C feito: os 3 boots rodaram"
tend eprod $1/resultado.txt
exit 0
