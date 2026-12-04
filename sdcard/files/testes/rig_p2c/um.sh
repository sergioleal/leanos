# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco N do S1. Troca a taxa (rig taxa), depois a varredura do atraso (uma chamada do rig; ele publica
# na tela 1 passo por passo, `progresso=1`). `continua`: um passo instavel nao interrompe os outros. Resumo em $1/a$2/atraso.txt.
mkdir $1/t$2
tstep "$2 Hz: troca de taxa"
rig taxa $1/t$2 hz=$2
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
mkdir $1/a$2
rig vivo $1/a$2 passa malha varre block=$3 seg=6 ini=0 min=0 passo=125 cadeia=vazia prime=0 fila=1 continua bloco=ab ordem=alt aquece=1 traco=1 progresso=1 atrasos=0,5,10,20,30,40,50,60,75,90,100,110,120,125,150,250 refino=3
ck rodou_$2 "grep varre_orcamento: $1/a$2/atraso.txt"
tinfo orcamento_$2 "$(grep varre_orcamento: $1/a$2/atraso.txt)"
tinfo travou_$2 "$(grep vivo_travou $1/a$2/resultado.txt)"
mkdir $1/d$2
rig diag $1/d$2 secs=1
tinfo diag_$2 "$(grep 'diag:' $1/d$2/resultado.txt)"
