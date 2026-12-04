# Roteiro da sessao update_ab_include (docs/UPDATE.md, fase 3, etapa 2b). $1 = /dados/testes/update_ab_include.
# INOFENSIVO (mesmo kernel, config.txt intacto): rodada 1 grava /tryboot.txt com `include` de arquivo que nao existe e de um
# arquivo real, e reinicia com o flag tryboot; rodada 2 (depois do reinicio, `source /testes.sh` de novo) confere que o firmware
# tolerou o include ausente e honrou o include (o kernel le leanos_slot=t em Bootargs). Cada rodada e 1 passo na tela.
#passos 1
test -f /dados/update/ab-incl-estado.txt || tstep "tryboot: grava tryboot.txt com include e reinicia"
test -f /dados/update/ab-incl-estado.txt && tstep "tryboot: confere include e bootargs no boot de teste"
test -f /bin/update && update ab-include-teste $1
test -f /bin/update || echo "RESULTADO update_ab_include PARCIAL 0/0" > $1/resultado.txt
test -f /bin/update || echo "MANUAL falta /bin/update" >> $1/resultado.txt
exit 0
