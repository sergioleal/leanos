# nucleo46 (Lab lab/docs/NUCLEO46_CRITERIOS.md v6; gestora 2026-12-07): blocos longos (~46 ms) x CONDICAO de escalonamento, sem mudar o
# escalonador. 4 boots (A-D) no MESMO cartao (128 GB), o Pi reinicia sozinho entre eles. Por boot: longos0219 (o mesmo rig sim do #0219,
# so descritivo) e a matriz: 3 condicoes (nao_rt_sem_fluxo = nucleos 0-3 como o #0219; rt_sem_fluxo = 2-3; rt_com_fluxo = 0-2 com a
# passagem so no kernel) x ir8def/namir8 x 600 s, com observadores; logo depois do par nao_rt_sem_fluxo, a variante SEM observadores na
# board com mais eventos dele e a volta do padrao (Lab v7). Ordem: A/C = nao_rt, rt_sem, rt_com e ir8def->namir8; B/D = o inverso
# (rt_com, rt_sem, nao_rt e namir8->ir8def). Ordem no boot: A/C 1-2 nao_rt, 3-4 variante/volta, 5-6 rt_sem, 7-8 rt_com; B/D 1-2 rt_com,
# 3-4 rt_sem, 5-6 nao_rt, 7-8 variante/volta. ~85 min por boot.
# Estado e CSVs em /dados/testes/nucleo46_hist (padrao <sessao>_hist da colheita; FORA da pasta da sessao: o app move a pasta da sessao para .ant a cada boot).
#passos 9
#passo_s 640
tstart
R=/dados/testes/nucleo46_hist
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=D
test -f $R/fim_D.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_D.txt"
test $B = X && tinfo fim "os 4 boots ja rodaram (fim_D.txt): nada a fazer"
test $B = X && tend nucleo46 $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
tinfo boot "boot $B do nucleo46 (pasta $D)"
SECS=600
NS=200000
TS=60
test x$2 = xcurto && SECS=3
test x$2 = xcurto && NS=300
test x$2 = xcurto && TS=2
mkdir /testes/longos/pk/models
mkdir /testes/longos/pk/ir
IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
cp /rig/models/mesa.nbn /testes/longos/pk/models/mesa.nbn
cp $IRF /testes/longos/pk/ir/ir.nbi
ck pacote "test -f /testes/longos/pk/ir/ir.nbi"
unset IRF
tstep "boot $B: longos0219 (o mesmo rig sim do #0219)"
mkdir $D/longos0219
rig sim /testes/longos/pk n=$NS block=6 tempo=$TS resultado=$D/longos0219
ck longos0219 "grep 'INFO tempo namir8:' $D/longos0219/resultado.txt"
tinfo longos0219_ir8def "$(grep 'INFO tempo ir8def:' $D/longos0219/resultado.txt)"
tinfo longos0219_namir8 "$(grep 'INFO tempo namir8:' $D/longos0219/resultado.txt)"
unset NS
unset TS
C1=nao_rt_sem_fluxo
C3=rt_com_fluxo
B1=ir8def
B2=namir8
test $B = B && C1=rt_com_fluxo
test $B = B && C3=nao_rt_sem_fluxo
test $B = B && B1=namir8
test $B = B && B2=ir8def
test $B = D && C1=rt_com_fluxo
test $B = D && C3=nao_rt_sem_fluxo
test $B = D && B1=namir8
test $B = D && B2=ir8def
# a tabela do sh tem 28 variaveis (com as do runner): o roteiro usa poucas e reaproveita O; um.sh/var.sh recebem so a 1a ordem
source /testes/nucleo46/um.sh $D $B $C1 $B1 $B2 1
test $C1 = nao_rt_sem_fluxo && source /testes/nucleo46/var.sh $D $B 3
O=5
test $C1 = nao_rt_sem_fluxo || O=3
source /testes/nucleo46/um.sh $D $B rt_sem_fluxo $B1 $B2 $O
O=7
test $C3 = nao_rt_sem_fluxo && O=5
source /testes/nucleo46/um.sh $D $B $C3 $B1 $B2 $O
test $C3 = nao_rt_sem_fluxo && source /testes/nucleo46/var.sh $D $B 7
write $R/fim_$B.txt boot $B feito
for X in SECS C1 C3 B1 B2 O P N1 N2 V do unset $X
test $B = D || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
test $B = D || tend nucleo46 $1/resultado.txt
test $B = D || sleep 2
test $B = D || reboot
tinfo fim "boot D feito: os 4 boots rodaram"
tend nucleo46 $1/resultado.txt
exit 0
