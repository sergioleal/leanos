# /testes/um.sh SESSAO: roda o roteiro de UMA sessao (chamado pelo /testes.sh). Protege contra roteiro ausente ou travado.
TS_NOME=$1
TS_DIR=/dados/testes/$TS_NOME
test -d $TS_DIR || mkdir $TS_DIR
test -f $TS_DIR/resultado.txt && rm $TS_DIR/resultado.txt
echo "=== teste: $TS_NOME ==="
TS_MOTIVO=nao_gravou_resultado
test -f /testes/$TS_NOME/teste.sh || TS_MOTIVO=roteiro_ausente
test -f /testes/$TS_NOME/teste.sh && timeout $TS_LIMITE source /testes/$TS_NOME/teste.sh $TS_DIR
TS_RC=$?
TS_OK=0
test -f $TS_DIR/resultado.txt && TS_OK=1
test $TS_OK -eq 1 || echo "RESULTADO $TS_NOME FALHA 0/0" > $TS_DIR/resultado.txt
test $TS_OK -eq 1 || echo "FALHA roteiro: $TS_MOTIVO (codigo $TS_RC, limite $TS_LIMITE s)" >> $TS_DIR/resultado.txt
echo "$(head 1 $TS_DIR/resultado.txt)" >> /dados/testes/resumo.txt
unset TS_NOME TS_DIR TS_MOTIVO TS_RC TS_OK
