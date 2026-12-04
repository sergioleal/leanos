# Roteiro da sessao update_tryboot (docs/UPDATE.md, fase 3, etapa 2a). $1 = /dados/testes/update_tryboot.
# Prova INOFENSIVA do A/B: rodada 1 grava /tryboot.txt (copia do config.txt, MESMO kernel) e reinicia com o flag tryboot;
# rodada 2 (depois do reinicio, `source /testes.sh` de novo) confere que o firmware subiu em tryboot e apaga o /tryboot.txt.
#passos 1
test -f /dados/update/tryboot-estado.txt || tstep "tryboot: grava tryboot.txt e reinicia"
test -f /dados/update/tryboot-estado.txt && tstep "tryboot: confere o boot de teste e apaga tryboot.txt"
test -f /bin/update && update tryboot-teste $1
test -f /bin/update || echo "RESULTADO update_tryboot PARCIAL 0/0" > $1/resultado.txt
test -f /bin/update || echo "MANUAL falta /bin/update" >> $1/resultado.txt
# O runner so marca o passo como falho por ck/resultado ausente/tempo: um RESULTADO FALHA no arquivo tambem tem de refletir na tela.
test -f $1/resultado.txt && grep -q "RESULTADO update_tryboot FALHA" $1/resultado.txt && tmarca
exit 0
