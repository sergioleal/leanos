# soak1.sh PASTA NOME: entrada do soak COMO NO T1 (processo novo, audio_latency(125) ao vivo, sem reiniciar o fluxo), 1 min, 3 spins do proprio soak
mkdir $1/$2
tstep "soak curto de 1 min ($2)"
rig soak $1/$2 min=1 limite=300
tinfo $2 "$(grep soak_total $1/$2/resultado.txt)"
