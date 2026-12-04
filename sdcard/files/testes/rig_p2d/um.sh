# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco N do S1. Troca a taxa; chamada 1 (atraso fixo por chamada, crit=mf) em $1/a$2; chamada 2
# (atraso proporcional aos quadros) em $1/p$2; DIAG em $1/d$2. `continua`: passo instavel nao interrompe os outros. refino=0: lista fixa.
mkdir $1/t$2
tstep "$2 Hz: troca de taxa"
rig taxa $1/t$2 hz=$2
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
mkdir $1/a$2
rig vivo $1/a$2 passa malha varre block=$3 seg=6 ini=0 min=0 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab ordem=alt aquece=1 traco=1 progresso=1 crit=mf refino=0 atrasos=0,2.5,5,7.5,10,15,20,60,75,90,100,110,115,118,120,122,124,124,122,120,118,115,110,100,90,75,60
ck rodou_$2 "grep varre_atraso: $1/a$2/atraso.txt"
tinfo travou_$2 "$(grep vivo_travou $1/a$2/resultado.txt)"
mkdir $1/p$2
rig vivo $1/p$2 passa malha varre block=$3 seg=6 ini=0 min=0 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab ordem=alt aquece=1 traco=1 progresso=1 crit=mf refino=0 atraso_por=quadro atrasos=40,80,110,120,125,150
ck prop_$2 "grep varre_atraso: $1/p$2/atraso.txt"
tinfo travou_p$2 "$(grep vivo_travou $1/p$2/resultado.txt)"
mkdir $1/d$2
rig diag $1/d$2 secs=1
tinfo diag_$2 "$(grep 'diag:' $1/d$2/resultado.txt)"
