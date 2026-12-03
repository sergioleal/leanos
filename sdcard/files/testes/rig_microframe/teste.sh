# Bloco = 1 microframe USB (125 us), sem folgas (pedido do usuario, 6 execucoes): por taxa, (a) round trip DIRETO do kernel (S0, clique da thread
# de audio, sem rig) e (b) pelo rig com a CADEIA VAZIA (S1, so a copia do bloco), sem PRIME, fila do tardio minima (fila=1) e a guarda descendo
# de 1,0 ms a 125 us (passos de 125 us, 5 s cada, vigia por passo; `continua`: nao para no 1o instavel, registra onde quebra e o que vem abaixo). 48 kHz / N=6 roda; 96 kHz / N=12 e 192 kHz / N=24 ficam N/A neste pacote:
# o kernel normal so abre o fluxo a 48 kHz (a taxa so e escolhida no kernel-rig, com audio.cfg e reinicio) e o rig/medida assumem 48 kHz.
# A descoberta grava as taxas que o clock da Quantum declara (GET_RANGE) para decidir o proximo pacote. ~8 min. limite=900.
tstart
lsusb > $1/lsusb.txt
audio > $1/audio.txt
tinfo formatos "$(grep 'audio-diag: iface' $1/lsusb.txt)"
tinfo saida_usada "$(grep 'SAIDA usara' $1/lsusb.txt)"
tinfo taxas "$(grep 'taxas aceitas' $1/audio.txt)"
mkdir $1/s0_48k
rig lead $1/s0_48k modo=piso kernel
ck s0_48k "grep 'RESULTADO rig' $1/s0_48k/resultado.txt"
tinfo s0_48k_passos "$(grep RESUMO $1/s0_48k/lead.txt)"
tinfo s0_48k_piso "$(grep menor_lead $1/s0_48k/resultado.txt)"
mkdir $1/s1_48k_n6
rig vivo $1/s1_48k_n6 passa malha varre block=6 seg=5 ini=1000 passo=125 min=125 cadeia=vazia prime=0 fila=1 continua
ck s1_48k_n6_rodou "grep varre_piso: $1/s1_48k_n6/resultado.txt"
tinfo s1_48k_n6_piso "$(grep varre_piso: $1/s1_48k_n6/resultado.txt)"
tinfo s1_48k_n6_quebra "$(grep varre_quebra: $1/s1_48k_n6/resultado.txt)"
tinfo s1_48k_n6_passos "$(grep 'varre:' $1/s1_48k_n6/resultado.txt)"
tinfo s1_48k_n6_decomp "$(grep varre_decomp: $1/s1_48k_n6/resultado.txt)"
tinfo s1_48k_n6_acumulo "$(grep varre_acumulo: $1/s1_48k_n6/resultado.txt)"
tinfo s1_48k_n6_resposta "$(grep varre_resposta: $1/s1_48k_n6/resultado.txt)"
tinfo s1_48k_n6_fase "$(grep fase_bloco_pacote: $1/s1_48k_n6/resultado.txt)"
tinfo s1_48k_n6_travou "$(grep vivo_travou $1/s1_48k_n6/resultado.txt)"
tinfo s0_96k "N/A: o kernel normal abre o fluxo so a 48 kHz (taxa escolhida so no kernel-rig com audio.cfg + reinicio); veja a linha taxas para saber se a Quantum declara 96 kHz"
tinfo s1_96k_n12 "N/A: o rig e a medida assumem 48 kHz; falta rig/kernel parametrizado por taxa"
tinfo s0_192k "N/A: o kernel normal abre o fluxo so a 48 kHz (taxa escolhida so no kernel-rig com audio.cfg + reinicio); veja a linha taxas para saber se a Quantum declara 192 kHz"
tinfo s1_192k_n24 "N/A: o rig e a medida assumem 48 kHz; falta rig/kernel parametrizado por taxa"
tend rig_microframe $1/resultado.txt
exit 0
