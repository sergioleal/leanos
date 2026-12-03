# Bloco = 1 microframe USB (125 us), sem folgas (pedido do usuario, 6 execucoes): por taxa, (a) round trip DIRETO do kernel (S0, clique da thread
# de audio, sem rig) e (b) pelo rig com a CADEIA VAZIA (S1, so a copia do bloco), sem PRIME, fila do tardio minima (fila=1) e a guarda descendo
# de 1,0 ms a 125 us (passos de 125 us, 5 s cada, vigia por passo; `continua`: nao para no 1o instavel, registra onde quebra e o que vem abaixo),
# e (b') a cadeia vazia INLINE na thread de audio (`rig inline`: bloco = 1 pacote, sem app/PRIME/syscall). 96 kHz/N=12 e 192 kHz/N=24 rodam
# no BOOT 2, no kernel-rig (o kernel normal so abre 48 kHz): este teste grava o plano (`rig taxas micro`, so as taxas que a Quantum declara);
# no kernel-rig cada taxa mede S0 (guarda 1,0/0,5/0,25/0,125 ms) e S1 inline, grava /dados/testes/rig/taxas.txt e reinicia na proxima. ~9 min.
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
mkdir $1/s1i_48k_n6
rig inline $1/s1i_48k_n6 secs=5
ck s1i_48k_n6_rodou "grep 'INFO inline' $1/s1i_48k_n6/resultado.txt"
tinfo s1i_48k_n6 "$(grep 'INFO inline' $1/s1i_48k_n6/resultado.txt)"
rig taxas limpa
rig taxas micro
tinfo plano_kernel_rig "$(grep pendentes /dados/testes/rig/taxas.go)"
tinfo s0_s1_96k_192k "medidos no BOOT 2 pelo kernel-rig (config-rig.txt) so as taxas da linha plano_kernel_rig; resultado em /dados/testes/rig/taxas.txt. Taxa fora do plano = N/A: a Quantum nao a declara (linha taxas)"
tend rig_microframe $1/resultado.txt
exit 0
