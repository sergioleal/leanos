# P3 (docs/ENVELOPE_OPERACIONAL_XHCI.md): patamar de ~125 us entre ABERTURAS do fluxo, sem reiniciar o Pi. Por taxa, 30 aberturas seguidas:
# cada uma e um `rig taxa` (reinicio completo do fluxo, com o estado de inicio do kernel: MFINDEX das campainhas e dos 1os eventos, filas,
# feedback) seguido de 5 s de `rig vivo ... malha` na guarda 0, cadeia vazia, bloco fixo N = 1 microquadro. Ordem 96/192/48 kHz.
# Os boots independentes sao a outra metade do P3 (rig p3boot via /autostart, em /dados/testes/p3_boots). ~26 min.
#passos 90
tstart
lsusb > $1/lsusb.txt
source /testes/rig_p3/taxa.sh $1 96000 12
source /testes/rig_p3/taxa.sh $1 192000 24
source /testes/rig_p3/taxa.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tend rig_p3 $1/resultado.txt
exit 0
