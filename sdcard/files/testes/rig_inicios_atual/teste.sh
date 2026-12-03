# 12 inicios no modo atual (modo tardio continua ligado no reinicio), para comparar no mesmo boot com rig_inicios_normal. Sem carga.
source /testes/rig/teste.sh $1 inicios inicios=12 seg=10 settle=3 carga=off
exit 0
