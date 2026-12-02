# Variante da sessao rig (pasta propria em /dados/testes/rig_soak_cont1): 6 min em modo CONTINUO (PRBS + correlacao em janelas de 100 ms, sem clique, sem alinhamento artificial); repeticao 1.
# Cada linha do plano limpa a pasta da sessao; por isso cada medida tem a sua pasta.
source /testes/rig/teste.sh $1 soak min=6 limite=420 modo=continuo
exit 0
