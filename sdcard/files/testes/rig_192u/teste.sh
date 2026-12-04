# 192 kHz no rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot so (sem trocar config.txt): `rig taxa` pede a taxa ao kernel e reinicia o fluxo
# por inteiro (reset da porta + enumeracao, como no boot); um boot novo sempre volta a 48 kHz. Mesma regua do #0169: cadeia vazia, tela=0,
# N = 1 microquadro, sem folgas, varredura S1 da guarda 1,0 -> 0,125 ms. Ordem: 96000/N=12 (controle), 192000/N=24, 176400/N=22,
# 88200/N=11; no fim volta a 48 kHz. DIAG (GET_CUR, CS_CLOCK_VALID, pacotes IN/OUT, feedback, erros, underruns, pico c1..c6) na abertura
# de cada taxa e depois da varredura, para explicar se nada voltar. Instavel e resultado. ~6 min.
tstart
lsusb > $1/lsusb.txt
audio > $1/audio.txt
tinfo formatos "$(grep 'audio-diag: iface' $1/lsusb.txt)"
tinfo taxas "$(grep 'taxas aceitas' $1/audio.txt)"
source /testes/rig_192u/um.sh $1 96000 12
source /testes/rig_192u/um.sh $1 192000 24
source /testes/rig_192u/um.sh $1 176400 22
source /testes/rig_192u/um.sh $1 88200 11
mkdir $1/t48000
rig taxa $1/t48000 hz=48000
ck volta_48k "grep 'OK taxa:' $1/t48000/resultado.txt"
tinfo volta_48k "$(grep 'taxa_ativa:' $1/t48000/resultado.txt)"
lsusb > $1/lsusb_fim.txt
tinfo clock_log "$(grep CS_CLOCK_VALID $1/lsusb_fim.txt)"
tinfo taxa_log "$(grep 'audio: taxa' $1/lsusb_fim.txt)"
tend rig_192u $1/resultado.txt
exit 0
