# nucleo46b (gestora 23:14, analise do #0224 pelo Lab): SO nao_rt_sem_fluxo (nucleos 0-3, como o #0219), onde sairam os 12 blocos >= 40 ms
# do #0224, com os contadores por nucleo do kernel (ticks do timer, IRQs do GIC, espurias; so leitura, syscall 50) no inicio, no fim e a
# cada 1 s de cada execucao (nucleo46_nucleo_1s.csv) e TODOS os blocos >= 10 ms no nucleo46_eventos.csv (os de 1-10 ms ate 4096, o resto
# contado em eventos_1a10ms_cortados). Escalonador intocado. 4 boots (A-D) no MESMO cartao, o Pi reinicia sozinho entre eles. Por boot:
# ir8def e namir8 x 600 s com observadores (A/C ir8def primeiro, B/D namir8 primeiro). ~21 min por boot, ~1,5 h no total.
# Estado e CSVs em /dados/testes/nucleo46b_hist (padrao <sessao>_hist da colheita; fora da pasta da sessao, que vira .ant a cada boot).
#passos 2
#passo_s 640
tstart
R=/dados/testes/nucleo46b_hist
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=D
test -f $R/fim_D.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_D.txt"
test $B = X && tinfo fim "os 4 boots ja rodaram (fim_D.txt): nada a fazer"
test $B = X && tend nucleo46b $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "boot $B do nucleo46b (pasta $D)"
SECS=600
test x$2 = xcurto && SECS=3
mkdir /testes/longos/pk/models
mkdir /testes/longos/pk/ir
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp /rig/models/mesa.nbn /testes/longos/pk/models/mesa.nbn
cp $IRF /testes/longos/pk/ir/ir.nbi
ck pacote "test -f /testes/longos/pk/ir/ir.nbi"
unset IRF
B1=ir8def
B2=namir8
test $B = B && B1=namir8
test $B = B && B2=ir8def
test $B = D && B1=namir8
test $B = D && B2=ir8def
tstep "boot $B: nao_rt_sem_fluxo $B1"
rig n46 $D/$B1 /testes/longos/pk board=$B1 cond=nao_rt_sem_fluxo obs=com secs=$SECS plano=nucleo46b ordem=1 boot=$B csv=$R dmesg=$D/dmesg.txt
ck n46_$B1 "grep -q 'OK n46_rodou' $D/$B1/resultado.txt"
tinfo n46_$B1 "$(grep 'INFO n46:' $D/$B1/resultado.txt)"
tstep "boot $B: nao_rt_sem_fluxo $B2"
rig n46 $D/$B2 /testes/longos/pk board=$B2 cond=nao_rt_sem_fluxo obs=com secs=$SECS plano=nucleo46b ordem=2 boot=$B csv=$R dmesg=$D/dmesg.txt
ck n46_$B2 "grep -q 'OK n46_rodou' $D/$B2/resultado.txt"
tinfo n46_$B2 "$(grep 'INFO n46:' $D/$B2/resultado.txt)"
info > $D/info_fim.txt
ck contadores "grep -q 'Ticks/nuc : c0=' $D/info_fim.txt"
write $R/fim_$B.txt boot $B feito
for X in SECS B1 B2 do unset $X
test $B = D || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
test $B = D || tend nucleo46b $1/resultado.txt
test $B = D || sleep 2
test $B = D || reboot
tinfo fim "boot D feito: os 4 boots rodaram"
tend nucleo46b $1/resultado.txt
exit 0
