# $1 = pasta do boot, $2 = boot, $3 = board, $4 = ordem da variante (a volta e a seguinte): sem observadores e a volta do padrao com observadores (nao_rt_sem_fluxo).
tstep "boot $2: nao_rt_sem_fluxo $3 SEM observadores"
rig n46 $1/sem_$3 /testes/longos/pk board=$3 cond=nao_rt_sem_fluxo obs=sem secs=$SECS plano=variante ordem=$4 boot=$2 csv=/dados/testes/nucleo46_hist dmesg=$1/dmesg.txt
ck n46_sem_$3 "grep -q 'OK n46_rodou' $1/sem_$3/resultado.txt"
tinfo n46_sem_$3 "$(grep 'INFO n46:' $1/sem_$3/resultado.txt)"
P=4
test $4 = 7 && P=8
tstep "boot $2: nao_rt_sem_fluxo $3 volta do padrao"
rig n46 $1/volta_$3 /testes/longos/pk board=$3 cond=nao_rt_sem_fluxo obs=com secs=$SECS plano=volta ordem=$P boot=$2 csv=/dados/testes/nucleo46_hist dmesg=$1/dmesg.txt
ck n46_volta_$3 "grep -q 'OK n46_rodou' $1/volta_$3/resultado.txt"
tinfo n46_volta_$3 "$(grep 'INFO n46:' $1/volta_$3/resultado.txt)"
