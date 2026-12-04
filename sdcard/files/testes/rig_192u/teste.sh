# 48, 96 e 192 kHz no rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot so (sem trocar config.txt): `rig taxa` pede a taxa ao kernel e
# reinicia o fluxo por inteiro (reset da porta + enumeracao, como no boot). Mesma regua do #0169: cadeia vazia, tela=0, N = 1 microquadro,
# sem folgas, varredura S1 da guarda 1,0 -> 0,125 ms E guarda 0 (modo tardio com 0 pacote de guarda). Ordem 96000/N=12, 192000/N=24,
# 48000/N=6 (48 por ultimo: e a taxa de boot, o cartao termina nela). DIAG (GET_CUR, CS_CLOCK_VALID, pacotes IN/OUT, feedback, erros,
# underruns, pico c1..c6) na abertura de cada taxa e depois da varredura. Instavel e resultado. ~5,5 min.
tstart
lsusb > $1/lsusb.txt
audio > $1/audio.txt
tinfo formatos "$(grep 'audio-diag: iface' $1/lsusb.txt)"
tinfo taxas "$(grep 'taxas aceitas' $1/audio.txt)"
source /testes/rig_192u/um.sh $1 96000 12
source /testes/rig_192u/um.sh $1 192000 24
source /testes/rig_192u/um.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tinfo clock_log "$(grep CS_CLOCK_VALID $1/lsusb_fim.txt)"
tinfo taxa_log "$(grep 'audio: taxa' $1/lsusb_fim.txt)"
tend rig_192u $1/resultado.txt
exit 0
