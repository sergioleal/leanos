# Variante da sessao rig (pasta propria em /dados/testes/rig_tardio2): roda o roteiro do rig com a linha de plano `rig lead modo=tardio`.
# Cada linha do plano limpa a pasta da sessao; por isso cada varredura tem a sua pasta (lead.txt nao e apagado pela seguinte).
source /testes/rig/teste.sh $1 lead modo=tardio
exit 0
