# De onde vem o ~8 ms do rig no #0166 (direto 9,63 ms x kernel 1,82 ms) e o que e efeito do N x efeito de tirar as folgas.
# Uma variavel por vez, cadeia vazia, guarda 125 us tardio, 15 s cada. Sondas: acumulo da fila de entrada do rig (e os DEGRAUS: instante em que
# um atraso do laco fez a captura acumular e os blocos sairem de uma vez, atraso que fica para sempre na fila PCM) e a fila de saida medida no
# kernel a cada volta da thread de audio (anel a frente do ultimo pacote concluido + fila PCM entre o rig e o anel). dreno=1 descarta a captura
# acumulada ANTES do laco (nunca durante). Instavel e resultado: o ck so confere que a rodada terminou. ~5 min.
tstart
test x$2 = xcurto && source /testes/rig_folgas/um.sh $1 n6_sem 6 prime=0 fila=1 dreno=1
test x$2 = xcurto && tend rig_folgas $1/resultado.txt
test x$2 = xcurto && exit 0
tinfo plano "base = N=6 sem folgas (prime=0 fila=1); muda 1 coisa: dreno 0/1, prime=1 (padrao), fila=32 (padrao), N=16, N=32 (com e sem dreno), N=32 com folgas"
source /testes/rig_folgas/um.sh $1 n6_sem_dreno0 6 prime=0 fila=1 dreno=0
source /testes/rig_folgas/um.sh $1 n6_sem 6 prime=0 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n6_prime1 6 prime=1 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n6_fila32 6 prime=0 fila=32 dreno=1
source /testes/rig_folgas/um.sh $1 n16_sem_dreno0 16 prime=0 fila=1 dreno=0
source /testes/rig_folgas/um.sh $1 n16_sem 16 prime=0 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n32_sem 32 prime=0 fila=1 dreno=1
source /testes/rig_folgas/um.sh $1 n32_com 32 prime=1 fila=32 dreno=1
tend rig_folgas $1/resultado.txt
exit 0
