# Roteiro da sessao update_ab_include (docs/UPDATE.md, fase 3, etapa 2b). $1 = /dados/testes/update_ab_include.
# 4 rodadas: variantes 1 cmdline direto, 2 include existente, 3 include ausente (uma por reinicio).
# INOFENSIVO (mesmo kernel, config.txt intacto): rodada 1 grava /tryboot.txt com `include` de arquivo que nao existe e de um
# arquivo real, e reinicia com o flag tryboot; rodada 2 (depois do reinicio, `source /testes.sh` de novo) confere que o firmware
# tolerou o include ausente e honrou o include (o kernel le leanos_slot=t em Bootargs). Cada rodada e 1 passo na tela.
#passos 1
test -f /dados/update/ab-incl-estado.txt || tstep "tryboot: liga a variante 1 (cmdline direto) e reinicia"
test -f /dados/update/ab-incl-estado.txt && tstep "tryboot: confere a variante anterior e liga a seguinte"
test -f /bin/update && update ab-include-teste $1
test -f /bin/update || echo "RESULTADO update_ab_include PARCIAL 0/0" > $1/resultado.txt
test -f /bin/update || echo "MANUAL falta /bin/update" >> $1/resultado.txt
# O runner so marca o passo como falho por ck/resultado ausente/tempo: um RESULTADO FALHA no arquivo tambem tem de refletir na tela.
test -f $1/resultado.txt && grep -q "RESULTADO update_ab_include FALHA" $1/resultado.txt && tmarca
exit 0
