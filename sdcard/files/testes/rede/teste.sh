# Roteiro de teste da sessao rede (contrato: docs/TESTES.md). $1 = /dados/testes/rede.
# Automatico e finito (<= ~45 s): o `netdemo selftest` confere a biblioteca /lib/net, o driver gem-rp1
# (GEM, PHY, ETH_RST_N, link), o envio/recebimento de quadros, DHCP, ping no gateway, TCP, UDP, DNS e um GET HTTP,
# e grava resultado.txt (e info.txt, http.txt) em $1. Sem cabo/servidor o que falta vira INFO/MANUAL, nao FALHA.
# O netdemo precisa estar numa tecla do estudio (isso leva o app e a /lib/net ao cartao).
netdemo selftest $1
test -f $1/resultado.txt && exit 0
echo "RESULTADO rede PARCIAL 0/0" > $1/resultado.txt
echo "MANUAL netdemo_ausente: arraste o netdemo para uma tecla do estudio (leva a /lib/net junto) e grave a imagem" >> $1/resultado.txt
exit 0
