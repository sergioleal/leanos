# /testes.sh: roda o roteiro de cada sessao de /testes/lista.txt e grava os resultados em /dados/testes (docs/TESTES.md).
# O plano da rodada e /testes/lista.txt: uma sessao por linha, `sessao` ou `sessao args` (args vao ao teste.sh depois de $1); # e linhas vazias sao ignoradas.
# Na tela so aparecem as linhas "n/N descricao" e "RESULTADO plano OK n/N" (o detalhe fica em /dados/testes/<sessao>/ e resumo.txt).
# Uso no Pi:  source /testes.sh      (o teste.sh de cada sessao e cortado se passar de $TS_LIMITE segundos; padrao 60)
test x$TS_LIMITE = x && TS_LIMITE=60
test -d /dados || echo "ERRO: /dados nao esta montado (particao DADOS)"
test -d /dados || exit 1
test -d /dados/testes || mkdir /dados/testes
# Tela: so "n/N descricao" por passo e a linha final (docs/TESTES.md, "Tela"). O resto vai para os arquivos em /dados/testes.
tconta
tquiet on
# o resumo.txt e refeito pelo um.sh a cada sessao (resumo.sh); aqui so garantimos que ele nao fica velho
source /testes/resumo.sh
eachline TS_N /testes/lista.txt source /testes/um.sh $TS_N $TS_N_ARGS
unset TS_N TS_N_ARGS
tfim
# Coleta SEM cartao (docs/UPDATE.md): manda os resultados ao Worker de retorno; o PC traz com scripts\coletar-remoto.ps1. So no cartao de testes
# (sem /retorno.key nao faz nada). Nunca derruba a rodada: o resultado ja esta em /dados/testes.
test -f /bin/update && test -f /retorno.key && update coletar
exit 0
