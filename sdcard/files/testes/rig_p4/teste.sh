# P4 (docs/ENVELOPE_OPERACIONAL_XHCI.md): o mesmo roteiro do P1 (60 s na guarda 0 e 60 s na guarda 125 us por taxa, DIAG depois), agora com o REGISTRO de
# cada evento do cursor tardio na DIAG: pulos na guarda e atrasos em pacote ja concluido (este nao era contado), por faixa de tempo, e os 24 primeiros.
# Rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot: `rig taxa` troca a taxa (reinicio completo do fluxo). Cadeia vazia, tela=0, sem folgas,
# bloco fixo N = 1 microquadro. Por taxa: rodada fixa de 60 s na guarda 0 e 60 s na guarda 125 us (modo tardio), cada uma seguida de DIAG
# (histograma IN/OUT, feedback min/media/max, fila minima e pulos da janela do tardio). Ordem 96000/N=12, 192000/N=24, 48000/N=6
# (48 por ultimo: e a taxa de boot). Instavel e resultado. ~8,5 min.
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
source /testes/rig_p4/um.sh $1 96000 12
source /testes/rig_p4/um.sh $1 192000 24
source /testes/rig_p4/um.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tend rig_p4 $1/resultado.txt
exit 0
