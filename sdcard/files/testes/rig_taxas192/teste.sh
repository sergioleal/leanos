# 192 kHz: por que nada volta (#0167) e o padrao nas taxas altas. BOOT 1 (kernel normal, 48 kHz): grava a descoberta (lsusb/audio) e o
# PLANO do kernel-rig na ordem 96000 (controle, ja deu certo no #0167), 88200, 176400, 192000 (192k por ultimo: se travar, o resto ja foi).
# BOOT 2 (kernel-rig, config-rig.txt): por taxa, DIAG na abertura (2 s sem clique) e depois de cada passo: pacotes IN (tamanho min/max em B
# e em quadros, vazios), quadros por pacote OUT, feedback, GET_CUR e CS_CLOCK_VALID, erros/ultimo codigo, underruns, pico por canal c1..c6
# (em que canal o clique volta); S0 e S1 inline, guarda 1,0/0,5/0,25/0,125 ms. Reinicia por taxa; no FIM fica parado (sem ciclos v0).
tstart
lsusb > $1/lsusb.txt
audio > $1/audio.txt
tinfo formatos "$(grep 'audio-diag: iface' $1/lsusb.txt)"
tinfo clock "$(grep 'CS_CLOCK_VALID' $1/lsusb.txt)"
tinfo taxas "$(grep 'taxas aceitas' $1/audio.txt)"
rig taxas limpa
rig taxas lista=96000,88200,176400,192000
ck plano "grep 'pendentes: 96000' /dados/testes/rig/taxas.go"
tinfo plano_kernel_rig "$(grep pendentes /dados/testes/rig/taxas.go)"
tinfo taxa_inicial "$(grep rate= /dados/testes/rig/audio.cfg)"
tinfo boot2 "copie config-rig.txt por cima de config.txt e ligue: o kernel-rig mede 96000, 88200, 176400 e 192000 Hz (um boot cada, reinicia sozinho, ~2 min por taxa) e no fim mostra 'TAXAS: FIM' a cada 10 s; resultado em /dados/testes/rig/taxas.txt"
tend rig_taxas192 $1/resultado.txt
exit 0
