# Roteiro da sessao update_ab_ciclo (docs/UPDATE.md, fase 3, etapa 2b). $1 = /dados/testes/update_ab_ciclo.
# Ciclo COMPLETO do A/B com o MESMO kernel nos dois slots (A -> B -> A): 5 rodadas, `source /testes.sh` depois de cada reinicio.
# Exige o config.txt do pacote (com `include slot.txt`) e update_ab_include OK antes. Cada rodada e 1 passo na tela.
#passos 1
update ab-ciclo-passo
TS_AB=$?
test $TS_AB -eq 0 && tstep "A/B 1 de 5: copia o kernel no slot B e reinicia em tryboot"
test $TS_AB -eq 1 && tstep "A/B 2 de 5: confere o boot em tryboot no slot B e reinicia normal"
test $TS_AB -eq 2 && tstep "A/B 3 de 5: confere o boot normal no slot B e prepara a volta ao A"
test $TS_AB -eq 3 && tstep "A/B 4 de 5: confere o boot em tryboot no slot A e reinicia normal"
test $TS_AB -ge 4 && tstep "A/B 5 de 5: confere o boot normal no slot A e limpa"
test -f /bin/update && update ab-ciclo $1
test -f /bin/update || echo "RESULTADO update_ab_ciclo PARCIAL 0/0" > $1/resultado.txt
test -f /bin/update || echo "MANUAL falta /bin/update" >> $1/resultado.txt
# O runner so marca o passo como falho por ck/resultado ausente/tempo: um RESULTADO FALHA no arquivo tambem tem de refletir na tela.
test -f $1/resultado.txt && grep -q "RESULTADO update_ab_ciclo FALHA" $1/resultado.txt && tmarca
exit 0
