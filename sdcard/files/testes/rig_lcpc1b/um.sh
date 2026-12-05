# um.sh PASTA ABERTURA MODELO PREVISTOS ATRASOS: 1 abertura do fluxo (1 chamada do rig). MODELO = quadro (C2) ou chamada (C1); a lista
# de cargas vem de /testes/rig_lcpc1b/MODELO.txt. Conferencias (FALHA se a rodada encolher, como no #0184 com 83 de 251 passos):
# - passos_: o rig leu ATRASOS cargas e EXECUTOU os PREVISTOS passos (linha "conta=" do atraso.txt);
# - colhidos_: o rig gravou PREVISTOS arquivos de traco (um por passo; linha "tracos=" do atraso.txt).
# A linha do rig vivo expandida tem ~241 bytes (limite do sh: 512; argumentos de programa: 255).
mkdir $1/$2
rig vivo $1/$2 passa malha varre block=24 seg=8 ini=0 min=0 cadeia=vazia prime=0 fila=1 continua bloco=ab ordem=alt aquece=1 traco=1 progresso=1 crit=mf refino=0 atraso_por=$3 atrasos=@/testes/rig_lcpc1b/$3.txt
ck rodou_$2 "grep varre_atraso: $1/$2/atraso.txt"
ck passos_$2 "grep conta=$4/$4/$5 $1/$2/atraso.txt"
ck colhidos_$2 "grep tracos=$4 $1/$2/atraso.txt"
ckeq naotravou_$2 0 "$(grep -c vivo_travou $1/$2/resultado.txt)"
