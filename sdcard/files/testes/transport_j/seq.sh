# seq.sh PASTA NOME CARGA: 20 inicios a 192 kHz (reinicio leve, adiantamento 125 us tardio, todos registrados); CARGA = on|off (3 spins durante os inicios)
mkdir $1/$2
tstep "192 kHz: 20 inicios, carga $3 ($2)"
rig inicios $1/$2 inicios=20 seg=10 settle=0 cont=off carga=$3
ckeq fase:$2 20 "$(grep -c 'fase_fina' $1/$2/resultado.txt)"
