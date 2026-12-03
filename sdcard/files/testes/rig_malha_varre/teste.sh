# Piso do lead com a cadeia (objetivo do usuario: espremer o adiantamento/fila de saida do rig): para cada N e cadeia, varre o lead em passos
# de 125 us (modo tardio), de (2 ms + N/48) para baixo, 6 s por passo com a malha fechada pela cadeia, ate o 1o passo instavel (underrun, erro,
# perda, violacao de deadline ou clique perdido). Por passo: total pela cadeia (p50/p99/p99,9/max), direto, acrescimo e jitter (as duas
# metricas). No fim: varre_piso (menor lead estavel + margem) e varre_tabela. Cada passo traz a decomposicao MEDIDA (varre_decomp) e o fim traz varre_resposta (minimo com a cadeia e por que). passa em N = 16 32 48 64 128, /pb em 16 32 64 128. limite=1800.
tstart
for n in 16 32 48 64 128 do source /testes/rig_malha_varre/um.sh $1 $n passa
for n in 16 32 64 128 do source /testes/rig_malha_varre/um.sh $1 $n pb
tend rig_malha_varre $1/resultado.txt
exit 0
