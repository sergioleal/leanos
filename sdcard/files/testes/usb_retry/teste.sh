# usb_retry (gestora 14:57, usuario "1 e 2 ok"): (1) nova tentativa de enumeracao da Scarlett no driver USB: na falha o slot e liberado
# (Disable Slot), a porta e resetada de novo e as tentativas pares usam o esquema antigo (BSR=1, 8 bytes no endereco 0); (2) ticks e
# IRQs por nucleo, SO LEITURA (linhas Ticks/nuc, IRQs/nuc, Espurias do info). Escalonador intocado. Scarlett na pos3 (usb0 p2),
# Quantum fora, pos1 vazia, sem o Easy Start. Sem a Scarlett a parte (1) so registra; com a Quantum ligada, usb_midi.txt mostra se ela reenumerou (MIDI #0/#1). ~2 min.
#passos 2
#passo_s 60
tstart
tstep "1/2 enumeracao da Scarlett"
lsusb > $1/lsusb.txt
klog $1/dmesg.txt
grep tentativa $1/dmesg.txt > $1/usb_tentativas.txt
grep "enumeracao falhou" $1/dmesg.txt > $1/usb_slots.txt
tinfo focusrite "$(grep -c 1235 $1/lsusb.txt) linha(s) com o VID 0x1235 no lsusb"
tinfo porta "$(grep 1235 $1/lsusb.txt)"
tinfo tentativas "$(grep -c tentativa $1/usb_tentativas.txt) linha(s) de tentativa; $(grep -c enumerou $1/usb_tentativas.txt) enumerou depois de falhar; $(grep -c liberado $1/usb_slots.txt) slot(s) liberado(s)"
grep MIDI $1/dmesg.txt > $1/usb_midi.txt
tinfo midi "$(grep -c MIDI $1/usb_midi.txt) linha(s) MIDI no dmesg (2 ms apos SET_ADDRESS em todos; Quantum reenumerada = MIDI #1): $(grep MIDI $1/usb_midi.txt)"
ck lsusb_gravado "test -f $1/lsusb.txt"
tstep "2/2 ticks e IRQs por nucleo (30 s parado)"
info > $1/info_0.txt
sleep 30
info > $1/info_30.txt
tinfo ticks_0 "$(grep Ticks/nuc $1/info_0.txt)"
tinfo ticks_30 "$(grep Ticks/nuc $1/info_30.txt)"
tinfo irqs_30 "$(grep IRQs/nuc $1/info_30.txt)"
tinfo espurias_30 "$(grep Espurias $1/info_30.txt)"
ck contadores "grep -q 'Ticks/nuc : c0=' $1/info_30.txt"
tend usb_retry $1/resultado.txt
exit 0
