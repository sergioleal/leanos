# reverb_custo_bloco (docs/MULTITAXA.md §8.4): custo por chamada de 1, 2 e 8 salas de 2 s (IR modo 1) a block = 6, 12, 24, 48 e 64 amostras (1/2/4/8 microquadros de 125 us a 48 kHz; 64 = referencia,
# 9 us por sala medido no Pi). `rig sim block=N`, 20000 chamadas por board (curto: 3000). O barramento compartilhado (as 8 cadeias somadas e so 2 salas) e o board "2 salas"; o desenho sem
# barramento (uma sala por cadeia) e o board "8 salas". Precisa do `Hib` do IR (commit 7148859 da branch pacote-nam); a IR vem de /rig/ir/room.nbi (models/ir/room.nbi, fora do git).
# H1: media das 2 salas < 2% do orcamento em qualquer bloco; H2: o pior bloco (FFT na fronteira de periodo, picos coincidindo) limita a 6 amostras (refuta: pior < 2 us acima da media).
# Duracao esperada no Pi: < 3 min; limite=600.
#passos 5
tstart
NB=20000
test x$2 = xcurto && NB=3000
mkdir /testes/reverb_custo_bloco/ir
RF=/rig/ir/room.nbi
test -f $RF || RF=/pb/ir/room.nbi
cp $RF /testes/reverb_custo_bloco/ir/room.nbi
ck pacote_ir "test -f /testes/reverb_custo_bloco/ir/room.nbi"
tinfo config "rig sim N $NB chamadas por board e por tamanho de bloco; 48 kHz; blocos 6 12 24 48 64; IR de 2 s modo sala"
for b in 6 12 24 48 64 do tstep "bloco $b amostras" ; mkdir $1/b$b ; rig sim /testes/reverb_custo_bloco n=$NB block=$b resultado=$1/b$b rotulo=reverb_custo_bloco
for b in 6 12 24 48 64 do ck bloco_$b "grep -q 'INFO 2 salas' $1/b$b/resultado.txt"
for b in 6 12 24 48 64 do tinfo duas_salas_b$b "$(grep 'INFO 2 salas' $1/b$b/resultado.txt)"
for b in 6 12 24 48 64 do tinfo oito_salas_b$b "$(grep 'INFO 8 salas' $1/b$b/resultado.txt)"
tend reverb_custo_bloco $1/resultado.txt
exit 0
