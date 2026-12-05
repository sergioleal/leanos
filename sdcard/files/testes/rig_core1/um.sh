# um.sh (rig_core1, copia do rig_lcpc2) PASTA ABERTURA LISTA PREVISTOS ATRASOS SEG: 1 abertura do fluxo (1 chamada do rig), carga C2 (atraso_por=quadro), lista de cargas
# em /testes/rig_core1/LISTA.txt, passos de SEG segundos. Mesmas conferencias do rig_lcpc1b (FALHA se a rodada encolher):
# - passos_: o rig leu ATRASOS cargas e EXECUTOU os PREVISTOS passos (linha "conta=" do atraso.txt);
# - colhidos_: o rig gravou PREVISTOS arquivos de traco (um por passo; linha "tracos=" do atraso.txt).
# - vigia_: em todo passo o vigia usava o prazo do passo (seg + 30 s). No #0191 original o vigia lia o prazo uma vez so (20 s do vivo)
#   e cortou o 1o passo de 30 s em 28 s nas 3 aberturas (vivo_travou, sem dado de carga): corrigido no rig, conferido aqui.
# A linha do rig vivo expandida tem ~246 bytes com a pasta do Pi (limite do sh: 512; argumentos de programa: 255; o sh da ERRO se passar):
# por isso os nomes curtos (aberturas a1..a3, lista a.txt).
mkdir $1/$2
rig vivo $1/$2 passa malha varre block=24 seg=$6 ini=0 min=0 cadeia=vazia prime=0 fila=1 continua bloco=ab ordem=alt aquece=1 traco=1 progresso=1 crit=mf refino=0 atraso_por=quadro atrasos=@/testes/rig_core1/$3.txt
ck rodou_$2 "grep varre_atraso: $1/$2/atraso.txt"
ck passos_$2 "grep conta=$4/$4/$5 $1/$2/atraso.txt"
ck colhidos_$2 "grep tracos=$4 $1/$2/atraso.txt"
ck vigia_$2 "grep vigia=OK $1/$2/atraso.txt"
ckeq naotravou_$2 0 "$(grep -c vivo_travou $1/$2/resultado.txt)"
# Core fase 1: a linha varre_pacotes (delta dos contadores IN/OUT do kernel por passo) em todos os passos, nunca N/A (kernel com a op 22)
ck pacotes_$2 "grep varre_pacotes: $1/$2/resultado.txt"
ckeq pacotes_na_$2 0 "$(grep -c 'varre_pacotes: .*N/A' $1/$2/resultado.txt)"
ck custo_$2 "grep custo_contadores: $1/$2/resultado.txt"
