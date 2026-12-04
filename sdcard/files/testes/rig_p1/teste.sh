# P1 de docs/DSP_BLOCO_VARIAVEL.md: distribuicao REAL de quadros por pacote IN/OUT, feedback e a guarda 0 numa rodada longa.
# Rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot: `rig taxa` troca a taxa (reinicio completo do fluxo). Cadeia vazia, tela=0, sem folgas,
# bloco fixo N = 1 microquadro. Por taxa: rodada fixa de 60 s na guarda 0 e 60 s na guarda 125 us (modo tardio), cada uma seguida de DIAG
# (histograma IN/OUT, feedback min/media/max, fila minima e pulos da janela do tardio). Ordem 96000/N=12, 192000/N=24, 48000/N=6
# (48 por ultimo: e a taxa de boot). Instavel e resultado. ~8,5 min.
#passos 9
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
source /testes/rig_p1/um.sh $1 96000 12
source /testes/rig_p1/um.sh $1 192000 24
source /testes/rig_p1/um.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tend rig_p1 $1/resultado.txt
exit 0
