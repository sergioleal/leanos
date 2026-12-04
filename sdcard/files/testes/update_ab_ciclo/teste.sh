# Roteiro da sessao update_ab_ciclo (docs/UPDATE.md, fase 3, etapa 2b). $1 = /dados/testes/update_ab_ciclo.
# Ciclo COMPLETO do A/B com o MESMO kernel nos dois slots (A -> B -> A): 5 rodadas, `source /testes.sh` depois de cada reinicio.
# Exige o config.txt do pacote (com `include slot.txt`) e update_ab_include OK antes.
test -f /bin/update && update ab-ciclo $1
test -f /bin/update || echo "RESULTADO update_ab_ciclo PARCIAL 0/0" > $1/resultado.txt
test -f /bin/update || echo "MANUAL falta /bin/update" >> $1/resultado.txt
exit 0
