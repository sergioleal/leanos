# De onde vem o ~8 ms do rig no #0166 (direto 9,63 ms x kernel 1,82 ms) e o que e efeito do N x efeito de tirar as folgas.
# Causa achada no QEMU: a TELA do rig (limpa e reescreve a cada 500 ms) roda DENTRO do laco de audio e o para por 4-9 ms; o maior atraso fica
# para sempre na fila de saida (produtor = consumidor). Sem tela no laco + volta de aquecimento: QEMU 8,4 -> 1,7 ms, 0 perdas.
# Uma variavel por vez, cadeia vazia, guarda 125 us tardio, 15 s cada. Sondas: acumulo da fila de entrada do rig (e os DEGRAUS: instante em que
# um atraso do laco fez a captura acumular e os blocos sairem de uma vez, atraso que fica para sempre na fila PCM) e a fila de saida medida no
# kernel a cada volta da thread de audio (anel a frente do ultimo pacote concluido + fila PCM entre o rig e o anel). dreno=1 descarta a captura
# acumulada ANTES do laco (nunca durante). Instavel e resultado: o ck so confere que a rodada terminou. ~6 min (10 rodadas de 15 s + a varredura N=6 de 8 passos).
tstart
test x$2 = xcurto && source /testes/rig_folgas/um.sh $1 n6_sem 6 prime=0 fila=1 dreno=1
test x$2 = xcurto && tend rig_folgas $1/resultado.txt
test x$2 = xcurto && exit 0
tinfo plano "base = N=6 sem folgas (prime=0 fila=1), tela fora do laco (tela=0, padrao do vivo) e volta de aquecimento; muda 1 coisa: tela=1 (reproduz o #0166/#0167), dreno 0/1, prime=1 (padrao), fila=32 (padrao), N=16, N=32 (sem e com folgas)"
source /testes/rig_folgas/um.sh $1 n6_sem_tela1 6 prime=0 fila=1 tela=1
source /testes/rig_folgas/um.sh $1 n6_sem_dreno0 6 prime=0 fila=1 dreno=0
source /testes/rig_folgas/um.sh $1 n6_sem 6 prime=0 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n6_prime1 6 prime=1 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n6_fila32 6 prime=0 fila=32 dreno=1
source /testes/rig_folgas/um.sh $1 n16_sem_dreno0 16 prime=0 fila=1 dreno=0
source /testes/rig_folgas/um.sh $1 n16_sem 16 prime=0 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n32_sem 32 prime=0 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n32_com 32 prime=1 fila=32 dreno=1
# Varredura do rig_microframe (S1 rig de usuario, N=6, cadeia vazia, sem folgas, guarda 1,0 -> 0,125 ms, 5 s por passo) agora SEM tela no laco:
# no #0166/#0167 deu 9,6-10,4 ms; o inline da thread de audio deu 2,0 ms. Pergunta: o rig de usuario chega perto de 2,0 ms?
mkdir $1/varre_n6
rig vivo $1/varre_n6 passa malha varre block=6 seg=5 ini=1000 passo=125 min=125 cadeia=vazia prime=0 fila=1 continua
ck rodou_varre_n6 "grep varre_piso: $1/varre_n6/resultado.txt"
tinfo varre_n6_passos "$(grep 'varre:' $1/varre_n6/resultado.txt)"
tinfo varre_n6_piso "$(grep varre_piso: $1/varre_n6/resultado.txt)"
tinfo varre_n6_quebra "$(grep varre_quebra: $1/varre_n6/resultado.txt)"
tinfo varre_n6_decomp "$(grep varre_decomp: $1/varre_n6/resultado.txt)"
tinfo varre_n6_acumulo "$(grep varre_acumulo: $1/varre_n6/resultado.txt)"
tinfo varre_n6_voltas "$(grep laco_voltas_longas: $1/varre_n6/resultado.txt)"
tinfo varre_n6_fila_saida "$(grep fila_saida: $1/varre_n6/resultado.txt)"
tinfo varre_n6_travou "$(grep vivo_travou $1/varre_n6/resultado.txt)"
tend rig_folgas $1/resultado.txt
exit 0
