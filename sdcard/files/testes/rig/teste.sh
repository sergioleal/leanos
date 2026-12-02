# Roteiro de teste da sessao rig (contrato: docs/TESTES.md). $1 = /dados/testes/rig; $2 em diante = argumentos da linha de plano.
# Sem argumento: autoteste automatico e finito (~15 s), sem cabo nem guitarra (rig selftest).
# `rig lead [modo=atual|tardio|todos] [carga]`: varredura do lead com a Quantum e o cabo Main 1 -> entrada 1 deixados montados
#   (grava lead.txt com as linhas RESUMO e o resultado.txt; ~52 s no maximo; sem Quantum ou sem cabo vira INFO/MANUAL).
test x$2 = xlead && rig lead $1 $3 $4 || rig selftest $1
exit 0
