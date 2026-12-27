# /testes.sh: roda o roteiro de cada sessao de /testes/lista.txt e grava os resultados em /dados/testes (docs/TESTES.md).
# O plano da rodada e /testes/lista.txt: uma sessao por linha, `sessao` ou `sessao args` (args vao ao teste.sh depois de $1); # e linhas vazias sao ignoradas.
# Na tela so aparecem as linhas "n/N descricao" e "RESULTADO plano OK n/N" (o detalhe fica em /dados/testes/<sessao>/ e resumo.txt).
# Uso no Pi:  source /testes.sh      (o teste.sh de cada sessao e cortado se passar de $TS_LIMITE segundos; padrao 60)
test x$TS_LIMITE = x && TS_LIMITE=60
test -d /dados || echo "ERRO: /dados nao esta montado (particao DADOS)"
test -d /dados || exit 1
test -d /dados/testes || mkdir /dados/testes
# Atualizacao remota automatica (docs/UPDATE.md): so com `auto=on` no /update.cfg do cartao. Se o canal de teste tem pacote MAIOR, instala e
# REINICIA (o boot novo roda o autorun do pacote novo); sem pacote novo segue o plano. Pacote ja tentado e nao confirmado nao se repete.
# timeout 600 = orcamento do app (60 s de rede + 480 s de download, renovado a cada arquivo, + instalacao): com 150 o sh matava o app no meio do leanos.img.
test -f /bin/update && timeout 600 update autoboot
# Tela: so "n/N descricao" por passo e a linha final (docs/TESTES.md, "Tela"). O resto vai para os arquivos em /dados/testes.
tconta
tquiet on
# registro da rodada: o um.sh acrescenta uma linha "feito <sessao>" por linha do plano que RODOU; o /init.sh so grava o marcador
# do pacote se o numero de linhas feitas for igual ao de linhas do plano (#0199: lista.txt de 1490 bytes, o eachline (ate 1 KiB)
# nao rodou nada e o autorun marcou o pacote como ja rodado)
write /dados/testes/rodada.txt rodada
# log persistente (regra do usuario 2026-12-05 16:03): /dados/testes/autorun.log (o /init.sh abre um por boot; a mao acrescenta)
echo "$(date) testes.sh: inicio; plano (pelo grep, sem #): $(grep -v # /testes/lista.txt)" >> /dados/testes/autorun.log
# o resumo.txt e refeito pelo um.sh a cada sessao (resumo.sh); aqui so garantimos que ele nao fica velho
source /testes/resumo.sh
eachline TS_N /testes/lista.txt source /testes/um.sh $TS_N $TS_N_ARGS
TS_ST=$?
# eachline com ERRO (plano acima de 1023 bytes, aninhado demais) volta 2 sem rodar nada: o motivo vai ao log e a tela
test $TS_ST -eq 2 && echo "ERRO plano: o eachline nao rodou o /testes/lista.txt (acima de 1023 bytes?): nenhuma linha rodou"
echo "$(date) testes.sh: eachline terminou com codigo $TS_ST (2 = falha do eachline: plano acima de 1023 bytes ou aninhado demais); linhas feitas $(grep -c feito /dados/testes/rodada.txt)" >> /dados/testes/autorun.log
unset TS_N TS_N_ARGS TS_ST
tfim
# Coleta SEM cartao (docs/UPDATE.md): manda os resultados ao Worker de retorno; o PC traz com scripts\coletar-remoto.ps1. So no cartao de testes
# (sem /retorno.key nao faz nada). Nunca derruba a rodada: o resultado ja esta em /dados/testes.
test -f /bin/update && test -f /retorno.key && timeout 90 update coletar prazo=60
exit 0
