# decomp_rt (usuario 2026-12-07 10:30, gestora 10:36; docs/TAXAS_CONSOLIDADO.md): decompoe o round trip da CADEIA VAZIA por etapa, no mesmo
# relogio (cntpct): traco T1..T10 do kernel + rig (T1 IN tratado, T2 captura lida, T3-T5 laco/cadeia, T7e escrita, T8 posto no OUT, T10 OUT
# concluido) e o "direto" (escrita -> 1o retorno). Fora do Pi = round trip - (T10 - T1): interface + conversores + cabo, em us e em AMOSTRAS.
# Por taxa (48/96/192 kHz, rig taxa) x guarda (0 e 250 us) x bloco (1 e 2 microquadros): A/B S1/S2 com traco, 4 pares de 10 s + 1 aquecimento.
# O que fica fixo em amostras entre as taxas = conversor/FIFO da interface (H-conv/H-pacote); o que se move com guarda/bloco = nosso (H-nosso).
# Rig de espaco de usuario, kernel normal, 1 boot, tela=0. Ordem 48000, 96000, 192000 e volta a 48000. ~20 min. Cabo Main 1 -> entrada 1.
#passos 115
#passo_s 120
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
source /testes/decomp_rt/um.sh $1 48000 6 12
source /testes/decomp_rt/um.sh $1 96000 12 24
source /testes/decomp_rt/um.sh $1 192000 24 48
mkdir $1/t48fim
rig taxa $1/t48fim hz=48000
tend decomp_rt $1/resultado.txt
exit 0
