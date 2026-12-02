# /testes.sh: roda o roteiro de cada sessao de /testes/lista.txt e grava os resultados em /dados/testes (docs/TESTES.md).
# Uso no Pi:  source /testes.sh      (o teste.sh de cada sessao e cortado se passar de $TS_LIMITE segundos; padrao 60)
test x$TS_LIMITE = x && TS_LIMITE=60
test -d /dados || echo "ERRO: /dados nao esta montado (particao DADOS)"
test -d /dados || exit 1
test -d /dados/testes || mkdir /dados/testes
# o resumo.txt e refeito pelo um.sh a cada sessao (resumo.sh); aqui so garantimos que ele nao fica velho
source /testes/resumo.sh
for TS_N in $(cat /testes/lista.txt) do source /testes/um.sh $TS_N
echo "=== resumo (/dados/testes/resumo.txt) ==="
cat /dados/testes/resumo.txt
exit 0
