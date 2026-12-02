# /testes/um.sh SESSAO [args]: roda o roteiro de UMA sessao (chamado pelo /testes.sh). Protege contra roteiro ausente ou travado.
# Roda sozinho: source /testes/um.sh <sessao>  (o /testes.sh so chama este script uma vez por sessao da lista)
test x$TS_LIMITE = x && TS_LIMITE=60
test -d /dados || echo "ERRO: /dados nao esta montado (particao DADOS)"
test -d /dados || exit 1
test -d /dados/testes || mkdir /dados/testes
test x$1 != x || echo "uso: source /testes/um.sh SESSAO"
test x$1 != x || exit 1
TS_NOME=$1
TS_DIR=/dados/testes/$TS_NOME
TS_ANT=/dados/testes/$TS_NOME.ant
# Cada execucao comeca com a pasta da sessao LIMPA (restos da anterior nao contam); a anterior fica em <sessao>.ant.
test -d $TS_ANT && rm -r $TS_ANT
test -d $TS_DIR && mv $TS_DIR $TS_ANT
test -d $TS_DIR && rm -r $TS_DIR
mkdir $TS_DIR
echo "=== teste: $TS_NOME ==="
TS_MOTIVO=nao_gravou_resultado
test -f /testes/$TS_NOME/teste.sh || TS_MOTIVO=roteiro_ausente
test -f /testes/$TS_NOME/teste.sh && timeout $TS_LIMITE source /testes/$TS_NOME/teste.sh $TS_DIR $2 $3 $4 $5 $6 $7 $8
TS_RC=$?
TS_OK=0
test -f $TS_DIR/resultado.txt && TS_OK=1
test $TS_OK -eq 1 || echo "RESULTADO $TS_NOME FALHA 0/0" > $TS_DIR/resultado.txt
test $TS_OK -eq 1 || echo "FALHA roteiro: $TS_MOTIVO (codigo $TS_RC, limite $TS_LIMITE s)" >> $TS_DIR/resultado.txt
echo "$(date) | $(head 1 /pacote.txt)" > $TS_DIR/quando.txt
source /testes/resumo.sh
unset TS_ANT TS_NOME TS_DIR TS_MOTIVO TS_RC TS_OK
