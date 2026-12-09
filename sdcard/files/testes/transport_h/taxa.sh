# taxa.sh PASTA HZ: reabre a HZ e roda 14 inicios (reinicio leve) com o carimbo de fase fina.
mkdir $1/t$2
mkdir $1/t$2/a
mkdir $1/t$2/i
tstep "$2 Hz: reabertura"
rig taxa $1/t$2/a hz=$2
ckeq reabre:$2 0 "$(grep -c FALHA $1/t$2/a/resultado.txt)"
tstep "$2 Hz: 14 inicios com fase fina"
rig inicios $1/t$2/i inicios=14 seg=8 settle=0 cont=off carga=off
ckeq fase:$2 14 "$(grep -c 'fase_fina' $1/t$2/i/resultado.txt)"
