# scarlett_diag (P5 so software, usuario via gestora 2026-12-07): a Focusrite Scarlett como 2a interface. Sem kernel novo: so registra o que o
# LeanOS ve dela (descritores, alternativas, por que o driver aceita ou recusa cada uma; docs/SCARLETT.md). Scarlett na MESMA porta da
# Quantum (pos3, usb0 p2; o lsusb registra controlador e porta), Quantum fora, pos1 vazia, SEM o Easy Start (segurar 48V ao ligar o cabo). Se ela nao estiver ligada, a sessao so registra e sai (nao e falha). ~1 min.
#passos 1
#passo_s 30
tstart
tstep "lsusb e diagnostico de audio"
lsusb > $1/lsusb.txt
klog $1/dmesg.txt
grep audio-diag $1/dmesg.txt > $1/audio_diag.txt
tinfo focusrite "$(grep -c 1235 $1/lsusb.txt) linha(s) com o VID 0x1235 no lsusb"
tinfo porta "$(grep 1235 $1/lsusb.txt)"
tinfo diag "$(grep -c audio-diag $1/audio_diag.txt) linha(s) audio-diag no dmesg"
ck lsusb_gravado "test -f $1/lsusb.txt"
tend scarlett_diag $1/resultado.txt
exit 0
