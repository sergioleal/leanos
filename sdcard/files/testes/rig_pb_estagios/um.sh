# Um estagio: $1 = pasta de resultados, $2 = 1|2|3.
mkdir $1/e$2
rig vivo $1/e$2 pb fonte=teste estagio=$2 secs=20
ck estagio_$2 "grep 'RESULTADO rig OK' $1/e$2/resultado.txt"
tinfo pico_$2 "$(grep vivo_pico_cadeia: $1/e$2/resultado.txt)"
tinfo clip_$2 "$(grep vivo_clip: $1/e$2/resultado.txt)"
