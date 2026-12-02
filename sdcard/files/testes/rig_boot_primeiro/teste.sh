# Distribuicao do patamar ENTRE BOOTS: 1o inicio do boot (sem reinicio) + 1 reinicio leve; anexa uma linha a /dados/testes/boots.txt. Rodar uma vez por boot.
source /testes/rig/teste.sh $1 inicios inicios=2 seg=10 settle=0 carga=off boot=on
exit 0
