# Roteiro de teste da sessao rig (contrato: docs/TESTES.md). $1 = pasta de resultados; $2 em diante = argumentos da linha de plano.
# Sem argumento: autoteste automatico e finito (~15 s), sem cabo nem guitarra (rig selftest).
# `lead [modo=atual|tardio|piso|todos] [carga]`: varredura do lead com a Quantum e o cabo Main 1 -> entrada 1 deixados montados
#   (lead.txt com as linhas RESUMO e resultado.txt; ~52 s no maximo; sem Quantum ou sem cabo vira INFO/MANUAL).
# `soak [min=30] [limite=SEGUNDOS]`: teste de resistencia do round trip (3 spins, medida dentro da thread de audio no core 3; soak.txt a cada minuto).
# `portas [limite=900]`: mapa das portas USB (eventos de conexao, enumeracao e relatorio HID do D6 por controlador/porta; portas.txt).
# `vivo [secs=20] [passa]`: o rig ao vivo por alguns segundos no modo padrao (tardio 1,0 ms); `passa` = pacote de passa-direto (sem NAM/IR); conta perdas, erros, underruns e gaps da thread de audio.
test x$2 = xlead && rig lead $1 $3 $4 $5
test x$2 = xlead && exit 0
test x$2 = xvivo && rig vivo $1 $3 $4 $5
test x$2 = xvivo && exit 0
test x$2 = xportas && rig portas $1 $3
test x$2 = xportas && exit 0
test x$2 = xinicios && rig inicios $1 $3 $4 $5 $6 $7 $8
test x$2 = xinicios && exit 0
test x$2 = xdsp && rig dsp $1 $3 $4 $5 $6 $7
test x$2 = xdsp && exit 0
test x$2 = xsoak && rig soak $1 $3 $4 $5
test x$2 = xsoak && exit 0
rig selftest $1
exit 0
