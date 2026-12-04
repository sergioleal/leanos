# P2 de docs/DSP_BLOCO_VARIAVEL.md: S1 (cadeia vazia, bloco FIXO de N = 1 microquadro) x S2 (cadeia vazia, bloco VARIAVEL = o que a captura
# entregou), alternados A/B/A/B DENTRO da mesma abertura do fluxo (`rig vivo ... varre bloco=ab`). Mesmo motor do rig, so o tamanho muda.
# Rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot, tela=0, sem folgas. Por taxa: guarda 0 primeiro (4 pares de 6 s), depois guarda 125 us
# (4 pares). Ordem 96000/N=12, 192000/N=24, 48000/N=6 (48 por ultimo: e a taxa de boot). Instavel e resultado. ~8 min (cerca de 65 s por A/B).
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
source /testes/rig_p2/um.sh $1 96000 12
source /testes/rig_p2/um.sh $1 192000 24
source /testes/rig_p2/um.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tend rig_p2 $1/resultado.txt
exit 0
