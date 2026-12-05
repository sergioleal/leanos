# /testes/um.sh SESSAO [args]: roda o roteiro de UMA sessao (chamado pelo /testes.sh). Protege contra roteiro ausente ou travado.
# Roda sozinho: source /testes/um.sh <sessao>  (o /testes.sh so chama este script uma vez por linha do plano)
# Argumentos do plano: limite=SEGUNDOS (1..7200) muda o tempo maximo DESTA linha (nao vai ao teste.sh); os outros vao ao teste.sh depois de $1.
test x$TS_LIMITE = x && TS_LIMITE=60
test -d /dados || echo "ERRO: /dados nao esta montado (particao DADOS)"
test -d /dados || exit 1
test -d /dados/testes || mkdir /dados/testes
echo "$(date) um.sh: linha do plano: sessao [$1] args [$2 $3 $4 $5 $6 $7 $8]" >> /dados/testes/autorun.log
test x$1 != x || echo "$(date) um.sh: saida antecipada: sem nome de sessao" >> /dados/testes/autorun.log
test x$1 != x || echo "uso: source /testes/um.sh SESSAO"
test x$1 != x || exit 1
TS_NOME=$1
TS_DIR=/dados/testes/$TS_NOME
TS_ANT=/dados/testes/$TS_NOME.ant
TS_LIM=$TS_LIMITE
tplano TS_LIM TS_RESTO $2 $3 $4 $5 $6 $7 $8
# Cada execucao comeca com a pasta da sessao LIMPA (restos da anterior nao contam); a anterior fica em <sessao>.ant.
test -d $TS_ANT && rm -r $TS_ANT
test -d $TS_DIR && mv $TS_DIR $TS_ANT
test -d $TS_DIR && rm -r $TS_DIR
mkdir $TS_DIR
echo "=== teste: $TS_NOME (limite $TS_LIM s) $TS_RESTO ==="
tabre $TS_NOME
TS_MOTIVO=nao_gravou_resultado
test -f /testes/$TS_NOME/teste.sh || TS_MOTIVO=roteiro_ausente
echo "$(date) um.sh: $TS_NOME: limite $TS_LIM s, args do roteiro [$TS_RESTO], roteiro /testes/$TS_NOME/teste.sh, pasta $TS_DIR" >> /dados/testes/autorun.log
test -f /testes/$TS_NOME/teste.sh && timeout $TS_LIM source /testes/$TS_NOME/teste.sh $TS_DIR $TS_RESTO
TS_RC=$?
TS_CUT=
test $TS_RC -eq 124 && TS_CUT=" | CORTADO POR TEMPO"
test $TS_RC -eq 124 && TS_MOTIVO=cortado_por_tempo
# resultado.txt precisa ter a linha RESULTADO; um arquivo parcial (sem ela) vira parcial.txt
TS_OK=0
test -f $TS_DIR/resultado.txt && grep -q "RESULTADO " $TS_DIR/resultado.txt && TS_OK=1
test $TS_OK -eq 0 && test -f $TS_DIR/resultado.txt && mv $TS_DIR/resultado.txt $TS_DIR/parcial.txt
test $TS_OK -eq 1 || echo "RESULTADO $TS_NOME FALHA 0/0" > $TS_DIR/resultado.txt
test $TS_OK -eq 1 || echo "FALHA roteiro: $TS_MOTIVO (codigo $TS_RC, limite $TS_LIM s)" >> $TS_DIR/resultado.txt
test $TS_OK -eq 1 && test $TS_RC -eq 124 && echo "FALHA roteiro: cortado_por_tempo (limite $TS_LIM s; o resultado acima pode estar incompleto)" >> $TS_DIR/resultado.txt
echo "$(date) | $(head 1 /pacote.txt) | limite $TS_LIM s$TS_CUT" > $TS_DIR/quando.txt
echo "$(date) um.sh: $TS_NOME: terminou com codigo $TS_RC (124 = cortado por tempo); motivo se faltou resultado: $TS_MOTIVO; $(head 1 $TS_DIR/resultado.txt)" >> /dados/testes/autorun.log
# log do kernel (descritores USB, audio-diag, eventos de porta: fora da tela desde 2026-12-05 15:05) ao fim do roteiro, FORA do limite
test -f /bin/klog && klog $TS_DIR/dmesg.txt
# passo falho para a linha final: o VEREDITO do resultado.txt manda (1a linha tem que ser "RESULTADO <sessao> OK"; FALHA/PARCIAL, roteiro
# sem resultado ou cortado por tempo tambem marcam), nao so as verificacoes ck/ckeq feitas pelo shell
# PARCIAL (teste de varios reinicios, rodada intermediaria) e NEUTRO: nao falha, a linha final pede rodar de novo
TS_V=falha
grep -q "RESULTADO $TS_NOME OK " $TS_DIR/resultado.txt && TS_V=ok
grep -q "RESULTADO $TS_NOME PARCIAL " $TS_DIR/resultado.txt && TS_V=parcial
test $TS_V = falha && tmarca
test $TS_V = parcial && tparcial
unset TS_V
test $TS_OK -eq 1 || tmarca
test $TS_RC -eq 124 && tmarca
tfecha
source /testes/resumo.sh
echo feito $TS_NOME >> /dados/testes/rodada.txt
unset TS_ANT TS_NOME TS_DIR TS_MOTIVO TS_RC TS_OK TS_LIM TS_RESTO TS_CUT
