# Roteiro de teste da sessao rede (contrato: docs/TESTES.md). $1 = /dados/testes/rede.
# Automatico e finito (<= ~45 s): o `netdemo selftest` confere a biblioteca /lib/net, o driver gem-rp1
# (GEM, PHY, ETH_RST_N, link), o envio/recebimento de quadros, DHCP, ping no gateway, TCP, UDP, DNS e um GET HTTP,
# e grava resultado.txt (e info.txt, http.txt) em $1. Sem cabo/servidor o que falta vira INFO/MANUAL, nao FALHA.
# Tudo o que o teste precisa vem no pacote: o app netdemo e a /lib/net (o netdemo precisa estar numa tecla do estudio).
# $2, $3... vem da linha do plano em /testes/lista.txt (ex.: `rede ping=192.168.1.102` mede o ping a um host da LAN gigabit).
test -f /bin/netdemo && netdemo selftest $1 $2 $3 $4
test -f /bin/netdemo || echo "RESULTADO rede PARCIAL 0/0" > $1/resultado.txt
test -f /bin/netdemo || echo "MANUAL falta /bin/netdemo: arraste o netdemo para uma tecla do estudio D6 (leva a /lib/net junto), monte a imagem e grave" >> $1/resultado.txt
test -f $1/resultado.txt && exit 0
echo "RESULTADO rede PARCIAL 0/0" > $1/resultado.txt
echo "MANUAL netdemo_nao_gravou: o netdemo selftest nao escreveu o resultado (veja a tela)" >> $1/resultado.txt
exit 0
