# /testes/resumo.sh: refaz /dados/testes/resumo.txt a partir do resultado.txt de cada sessao do plano (/testes/lista.txt).
# Topo: o pacote e o PLANO da rodada (o conteudo da lista); depois uma linha por sessao:
#   <1a linha do resultado> | <hora da execucao> | <pacote>   (a hora e o pacote vem de <sessao>/quando.txt)
echo "pacote: $(head 1 /pacote.txt)" > /dados/testes/resumo.txt
echo "atualizado: $(date)" >> /dados/testes/resumo.txt
echo "plano: $(grep -v # /testes/lista.txt)" >> /dados/testes/resumo.txt
echo "log: /dados/testes/autorun.log (decisoes do autorun, cada linha do plano com o codigo de saida)" >> /dados/testes/resumo.txt
eachline TS_R /testes/lista.txt test -f /dados/testes/$TS_R/resultado.txt && echo "$(head 1 /dados/testes/$TS_R/resultado.txt) | $(cat /dados/testes/$TS_R/quando.txt)" >> /dados/testes/resumo.txt
unset TS_R TS_R_ARGS
