# Variante da sessao rig (pasta propria em /dados/testes/rig_soak_tick): a medida CURTA do soak (2 min) com o TICK LIGADO no core de audio (A/B contra rig_soak_curto, que o desliga).
# Cada linha do plano limpa a pasta da sessao; por isso cada medida tem a sua pasta.
source /testes/rig/teste.sh $1 soak min=2 limite=150 tick=on
exit 0
