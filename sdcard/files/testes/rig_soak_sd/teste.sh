# Variante da sessao rig (pasta propria em /dados/testes/rig_soak_sd): 6 min com o clique alinhado + carga de SD (leitura/escrita continua em /dados num 4o processo) durante o soak.
# Cada linha do plano limpa a pasta da sessao; por isso cada medida tem a sua pasta.
source /testes/rig/teste.sh $1 soak min=6 limite=420 sd=on
exit 0
