# Roteiro da sessao update (docs/UPDATE.md, docs/TESTES.md). $1 = /dados/testes/update; $2.. vem da linha do plano (url=host/prefixo).
# O `update selftest` confere, contra o servidor REAL e SEM gravar nada no cartao (stage=-): placa/link/DHCP/gateway/DNS,
# manifesto assinado (Ed25519) e o download de todos os arquivos com SHA-256 conferido. Sem cabo/DHCP/internet vira MANUAL, nao FALHA.
# Com `grava` faz tambem um apply REAL no staging (/dados/update, particao DADOS; a FAT nao e tocada), confere pronto.txt, o ultimo_update (C-01) e a retomada.
test -f /bin/update && update selftest $1 $2 $3 $4
test -f /bin/update || echo "RESULTADO update PARCIAL 0/0" > $1/resultado.txt
test -f /bin/update || echo "MANUAL falta /bin/update: arraste o update para uma tecla do estudio D6 (leva a /lib/net junto), monte a imagem e grave" >> $1/resultado.txt
test -f $1/resultado.txt || echo "RESULTADO update PARCIAL 0/0" > $1/resultado.txt
test -f $1/resultado.txt || echo "MANUAL update_nao_gravou: o update selftest nao escreveu o resultado (veja a tela)" >> $1/resultado.txt
echo "INFO pacote_testado: $(head 1 /pacote.txt)" >> $1/resultado.txt
echo "INFO topologia: Pi 500 -> switch gigabit -> roteador 10/100 -> internet (informada no roteiro; confira o cabo)" >> $1/resultado.txt
# o passo falha na tela se alguma verificacao FALHOU no resultado (o runner so olha ck/tempo/resultado ausente)
test -f $1/resultado.txt && grep -q "FALHA " $1/resultado.txt && tmarca
exit 0
