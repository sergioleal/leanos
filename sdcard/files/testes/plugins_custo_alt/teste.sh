# Mede os plugins ALTERNATIVOS octavesp (busca do SOLA espalhada) e tunerlite (afinador leve), ambos com o mesmo id do original, lado a lado
# com os originais (docs/medicao-pi/LEIAME.md): `rig sim` duas vezes, N = 6000 blocos de 64 amostras, 48 kHz, orcamento 1333 us, mesmos criterios do
# plugins_custo (octave: pior bloco > 50% do orcamento OU qualquer bloco > 100% = FALHA). 1a rodada: originais (/plugins/octave.plg e tuner.plg) em
# $1/orig; 2a: alternativos (modulos /plugins/octavesp.plg e tunerlite.plg, por caminho absoluto no rig_alt.txt) e o comparativo original x alternativo
# (media e pior bloco) em $1/resultado.txt. O original no cartao nao e tocado. Falha e registrada, o roteiro termina com exit 0.
# Argumento `bloco6` (ou a sessao plugins_custo_alt_b6): block=6 (125 us), N = 20000 chamadas (a rajada e rara); no Pi o criterio de 50% vale sobre 125 us (62,5 us).
#passos 2
NB=6000
BL=
SES=plugins_custo_alt
test x$2 = xbloco6 && NB=20000
test x$2 = xbloco6 && BL=block=6
test x$3 = xcurto && NB=2000
test x$2 = xbloco6 && SES=plugins_custo_alt_b6
tstep originais (octave, tuner)
mkdir $1/orig
cp /testes/plugins_custo_alt/rig_orig.txt $1/orig/rig.txt
rig sim $1/orig n=$NB $BL resultado=$1/orig
tstep alternativos (octavesp, tunerlite) e comparativo
mkdir $1/alt
cp /testes/plugins_custo_alt/rig_alt.txt $1/alt/rig.txt
rig sim $1/alt n=$NB $BL resultado=$1 rotulo=$SES base=$1/orig/resultado.txt
exit 0
