# 12 inicios com reinicio=normal (volta ao modo do boot, fila de 464, antes de cada reinicio; so depois liga o modo tardio para medir). Sem carga.
source /testes/rig/teste.sh $1 inicios inicios=12 seg=10 settle=3 carga=off reinicio=normal
exit 0
