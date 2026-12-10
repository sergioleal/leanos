# taxa.sh PASTA HZ: reabre a HZ e roda 20 inicios (reinicio leve), todos registrados.
mkdir $1/t$2
mkdir $1/t$2/a
mkdir $1/t$2/i
tstep "$2 Hz: reabertura"
rig taxa $1/t$2/a hz=$2
ckeq reabre:$2 0 "$(grep -c FALHA $1/t$2/a/resultado.txt)"
tstep "$2 Hz: 20 inicios"
rig inicios $1/t$2/i inicios=20 seg=10 settle=0 cont=off carga=off
ckeq fase:$2 20 "$(grep -c 'fase_fina' $1/t$2/i/resultado.txt)"
