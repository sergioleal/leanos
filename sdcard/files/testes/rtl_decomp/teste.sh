# rtl_decomp (P3 da diretriz do usuario 11:3x; gestora 11:40/11:42; docs/AUDITORIA_TRACO.md): round trip da CADEIA VAZIA com o residual POR
# CLIQUE (rtl_cliques.csv: as mesmas amostras de T1 a T10 e o 2o retorno), 48/96/192 kHz, S1 e S2 na mesma abertura (bloco=ab), guarda 0,
# bloco de 1 microquadro. Por taxa, 10 aberturas: 5 com traco=1 e 5 com traco=0 (controle sem instrumento), alternadas. DOIS BOOTS: o boot 1
# grava /dados/testes/rtl_decomp_b1 e REINICIA o Pi sozinho; no boot seguinte o autorun roda de novo (sem marcador) e grava o rtl_decomp_b2.
# Sem retorno no loopback na 1a abertura (nenhum clique volta): para em ~1 min com aviso na tela, sem reiniciar.
# Cliques da mesma abertura NAO sao replicas: a replica e a abertura e o boot. ~22 min por boot. Cabo Main 1 -> entrada 1, ganho no minimo.
#passos 33
#passo_s 120
tstart
B=1
test -f /dados/testes/rtl_decomp_b1/feito.txt && B=2
D=/dados/testes/rtl_decomp_b$B
mkdir $D
# rodada nova (cabo conferido e Pi religado): tenta de novo
test -f $D/sem_retorno.txt && rm $D/sem_retorno.txt
tinfo boot "boot $B do rtl_decomp (pasta $D)"
lsusb > $D/lsusb.txt
source /testes/rtl_decomp/um.sh $D 48000 6
test -f $D/sem_retorno.txt && tstep "SEM RETORNO no loopback: confira o cabo Main 1 -> entrada 1 e o ganho; o rtl_decomp parou"
test -f $D/sem_retorno.txt && ck retorno_loopback false
test -f $D/sem_retorno.txt && tend rtl_decomp $1/resultado.txt
test -f $D/sem_retorno.txt && exit 0
source /testes/rtl_decomp/um.sh $D 96000 12
source /testes/rtl_decomp/um.sh $D 192000 24
mkdir $D/t48fim
rig taxa $D/t48fim hz=48000
test $B -eq 1 && write /dados/testes/rtl_decomp_b1/feito.txt boot1
test $B -eq 1 && tinfo reinicio "boot 1 feito: o Pi reinicia sozinho para o boot 2 (o autorun roda de novo)"
test $B -eq 1 && tend rtl_decomp $1/resultado.txt
test $B -eq 1 && sleep 2
test $B -eq 1 && reboot
tend rtl_decomp $1/resultado.txt
exit 0
