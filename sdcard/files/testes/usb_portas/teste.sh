# Variante da sessao rig (pasta propria em /dados/testes/usb_portas): mapa das portas USB. O usuario pluga o D6 em cada porta fisica sem janela de tempo: o roteiro espera; termina com q/Esc ou limite=900 s.
# Cada linha do plano limpa a pasta da sessao; por isso este roteiro tem a sua pasta.
source /testes/rig/teste.sh $1 portas limite=900
exit 0
