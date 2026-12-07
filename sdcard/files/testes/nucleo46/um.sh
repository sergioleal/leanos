# Uma condicao, as 2 boards com observadores: $1 = pasta do boot, $2 = boot (A-D), $3 = condicao, $4/$5 = boards na ordem, $6 = ordem no boot da 1a board (a 2a e a seguinte).
tstep "boot $2: $3 $4"
rig n46 $1/${3}_$4 /testes/longos/pk board=$4 cond=$3 obs=com secs=$SECS plano=matriz ordem=$6 boot=$2 csv=/dados/testes/nucleo46_hist dmesg=$1/dmesg.txt
ck n46_${3}_$4 "grep -q 'OK n46_rodou' $1/${3}_$4/resultado.txt"
tinfo n46_${3}_$4 "$(grep 'INFO n46:' $1/${3}_$4/resultado.txt)"
P=2
test $6 = 3 && P=4
test $6 = 5 && P=6
test $6 = 7 && P=8
tstep "boot $2: $3 $5"
rig n46 $1/${3}_$5 /testes/longos/pk board=$5 cond=$3 obs=com secs=$SECS plano=matriz ordem=$P boot=$2 csv=/dados/testes/nucleo46_hist dmesg=$1/dmesg.txt
ck n46_${3}_$5 "grep -q 'OK n46_rodou' $1/${3}_$5/resultado.txt"
tinfo n46_${3}_$5 "$(grep 'INFO n46:' $1/${3}_$5/resultado.txt)"
