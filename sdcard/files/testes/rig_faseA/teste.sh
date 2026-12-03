# Fase A da campanha de frequencia/resolucao/bloco (48 kHz, palavra de 32 bits da Quantum, S0 a S2) + diagnostico de arquitetura (docs/RIG.md 13.6, 13.7).
#  descoberta : lsusb/audio gravados (alternates com bSubslotSize/bBitResolution, taxas do clock) -> nada simulado; o que nao existir fica N/A
#  S0         : transporte direto do kernel (rig lead ... kernel, modo tardio)
#  S1/S2      : cadeia vazia (cadeia=vazia) e ganho unitario (cadeia=ganho) por bloco 6 12 16 18 24 32 48 64 96 128, 20 s, lead 1,0 ms, malha fechada
#  lab        : SEM FOLGAS (opt-in, S1): prime=0, fila minima (fila=1), guarda 0,5 ms, e tudo junto, em N = 6 12 16
#  varre      : guarda reduzida ate falhar (S1, N = 6 12 16, prime=0 e padrao); instavel e resultado, nao e omitido
# Argumento `curto` (so o QEMU): S1 N=12, lab_tudo N=12 e uma varredura N=64. ~22 min estimados. limite=1800.
tstart
test x$2 = xcurto && source /testes/rig_faseA/um.sh $1 s1_n12 12 vazia n=400 n=400
test x$2 = xcurto && source /testes/rig_faseA/um.sh $1 lab_tudo_n12 12 vazia prime=0 fila=1
test x$2 = xcurto && source /testes/rig_faseA/varre.sh $1 varre_prime0_n64 64 prime=0
test x$2 = xcurto && tend rig_faseA $1/resultado.txt
test x$2 = xcurto && exit 0
lsusb > $1/lsusb.txt
audio > $1/audio.txt
tinfo formatos "$(grep 'audio-diag: iface' $1/lsusb.txt)"
tinfo saida_usada "$(grep 'SAIDA usara' $1/lsusb.txt)"
tinfo entrada_usada "$(grep 'ENTRADA usara' $1/lsusb.txt)"
tinfo taxas "$(grep 'taxas aceitas' $1/audio.txt)"
mkdir $1/s0
rig lead $1/s0 modo=tardio kernel
tinfo s0 "$(grep lead: $1/s0/resultado.txt)"
for n in 6 12 16 18 24 32 48 64 96 128 do source /testes/rig_faseA/um.sh $1 s1_n$n $n vazia n=400 n=400
for n in 6 12 16 18 24 32 48 64 96 128 do source /testes/rig_faseA/um.sh $1 s2_n$n $n ganho n=400 n=400
for n in 6 12 16 do source /testes/rig_faseA/um.sh $1 lab_prime0_n$n $n vazia prime=0 n=400
for n in 6 12 16 do source /testes/rig_faseA/um.sh $1 lab_fila1_n$n $n vazia fila=1 n=400
for n in 6 12 16 do source /testes/rig_faseA/um.sh $1 lab_guarda05_n$n $n vazia lat=0.5 n=400
for n in 6 12 16 do source /testes/rig_faseA/um.sh $1 lab_tudo_n$n $n vazia prime=0 fila=1 lat=0.5
for n in 6 12 16 do source /testes/rig_faseA/varre.sh $1 varre_prime0_n$n $n prime=0
for n in 16 do source /testes/rig_faseA/varre.sh $1 varre_padrao_n$n $n n=400
tend rig_faseA $1/resultado.txt
exit 0
