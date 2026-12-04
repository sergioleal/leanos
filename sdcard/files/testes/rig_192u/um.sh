# Uma taxa: $1 = pasta, $2 = Hz, $3 = bloco N (1 microquadro). Troca a taxa no kernel NORMAL (rig taxa: reinicio completo do fluxo), DIAG,
# varredura S1 (rig de usuario, cadeia vazia, sem folgas, sem tela, guarda 1,0 -> 0,125 ms e guarda 0, 4 s por passo) e DIAG depois.
mkdir $1/t$2
rig taxa $1/t$2 hz=$2
# o grep do sh e TEXTO simples (sem ^ nem aspas): o check e "nenhuma linha FALHA no resultado do rig taxa" (arquivo ausente tambem falha)
ckeq taxa_$2 0 "$(grep -c FALHA $1/t$2/resultado.txt)"
tinfo taxa_$2 "$(grep 'taxa_ativa:' $1/t$2/resultado.txt)"
tinfo reinicio_$2 "$(grep 'reinicio:' $1/t$2/resultado.txt)"
tinfo diag_abertura_$2 "$(grep 'diag_abertura:' $1/t$2/resultado.txt)"
mkdir $1/v$2
rig vivo $1/v$2 passa malha varre block=$3 seg=4 ini=1000 passo=125 min=0 cadeia=vazia prime=0 fila=1 continua
ck varre_rodou_$2 "grep varre_piso: $1/v$2/resultado.txt"
tinfo varre_taxa_$2 "$(grep varre_taxa: $1/v$2/resultado.txt)"
tinfo varre_passos_$2 "$(grep 'varre:' $1/v$2/resultado.txt)"
tinfo varre_piso_$2 "$(grep varre_piso: $1/v$2/resultado.txt)"
tinfo varre_quebra_$2 "$(grep varre_quebra: $1/v$2/resultado.txt)"
tinfo varre_travou_$2 "$(grep vivo_travou $1/v$2/resultado.txt)"
mkdir $1/d$2
rig diag $1/d$2
tinfo diag_depois_$2 "$(grep 'diag:' $1/d$2/resultado.txt)"
