# escada01 (gestora 23:36/23:41/23:44/23:50; funil do usuario): degraus E0 e E1 da escada, em RT com o fluxo aberto (rt_com_fluxo: passagem
# inline, a thread de audio REAL fixada no nucleo 3 sem tick), metrica = o PRODUTO: nucleo da thread de audio lido por ela mesma, trocas de
# nucleo, pulos da janela do tardio (prazo perdido), pacotes ja concluidos e ticks/IRQs do nucleo 3 na janela (so leitura, syscall 50).
# E0 = laco do rig vazio (sem DSP), sem observadores; E1 = E0 + 1 observador. Controle (1 execucao, fecha H-fatia): nao_rt_sem_fluxo
# namir8 com 2 observadores (onde o #0224 teve os eventos). Escalonador intocado; sem anel de trocas (o nucleo 3 ja e exclusivo por projeto:
# o que se verifica aqui e que o controle vale). 1 boot, ~31 min. Quantum na pos3 (usb0 p2), pos1 vazia. CSVs em /dados/testes/escada01_hist.
#passos 3
#passo_s 640
tstart
R=/dados/testes/escada01_hist
mkdir $R
klog $R/dmesg.txt
lsusb > $R/lsusb.txt
info > $R/info_ini.txt
SECS=600
test x$2 = xcurto && SECS=3
mkdir /testes/longos/pk/models
mkdir /testes/longos/pk/ir
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp /rig/models/mesa.nbn /testes/longos/pk/models/mesa.nbn
cp $IRF /testes/longos/pk/ir/ir.nbi
unset IRF
tstep "E0: RT com fluxo, laco vazio, sem observadores"
rig n46 $R/e0 /testes/longos/pk laco=vazio cond=rt_com_fluxo obs=sem secs=$SECS plano=E0 ordem=1 boot=1 csv=$R dmesg=$R/dmesg.txt
ck e0 "grep -q 'OK n46_rodou' $R/e0/resultado.txt"
ck e0_fluxo "grep -q 'OK n46_fluxo' $R/e0/resultado.txt"
tinfo e0 "$(grep 'INFO n46_produto:' $R/e0/resultado.txt)"
tstep "E1: RT com fluxo, laco vazio, 1 observador"
rig n46 $R/e1 /testes/longos/pk laco=vazio cond=rt_com_fluxo obs=1 secs=$SECS plano=E1 ordem=2 boot=1 csv=$R dmesg=$R/dmesg.txt
ck e1 "grep -q 'OK n46_rodou' $R/e1/resultado.txt"
ck e1_fluxo "grep -q 'OK n46_fluxo' $R/e1/resultado.txt"
tinfo e1 "$(grep 'INFO n46_produto:' $R/e1/resultado.txt)"
tstep "controle: nao_rt_sem_fluxo namir8 com observadores"
rig n46 $R/controle /testes/longos/pk board=namir8 cond=nao_rt_sem_fluxo obs=com secs=$SECS plano=controle ordem=3 boot=1 csv=$R dmesg=$R/dmesg.txt
ck controle "grep -q 'OK n46_rodou' $R/controle/resultado.txt"
tinfo controle "$(grep 'INFO n46:' $R/controle/resultado.txt)"
info > $R/info_fim.txt
unset SECS
tend escada01 $1/resultado.txt
exit 0
