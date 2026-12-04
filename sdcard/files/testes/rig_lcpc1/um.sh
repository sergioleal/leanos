# Uma abertura do fluxo a 192 kHz: $1 = pasta, $2 = nome da abertura, $3 = modelo de carga (atraso_por=quadro ou chamada), $4 = lista de
# cargas (us). Uma chamada do rig = uma abertura; aquecimento descartado; S1/S2 alternados; `continua`: passo instavel nao interrompe.
mkdir $1/$2
rig vivo $1/$2 passa malha varre block=24 seg=8 ini=0 min=0 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab ordem=alt aquece=1 traco=1 progresso=1 crit=mf refino=0 $3 atrasos=$4
ck rodou_$2 "grep varre_atraso: $1/$2/atraso.txt"
tinfo travou_$2 "$(grep vivo_travou $1/$2/resultado.txt)"
