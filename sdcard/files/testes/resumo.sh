# /testes/resumo.sh: refaz /dados/testes/resumo.txt a partir do resultado.txt de cada sessao da lista (chamado pelo um.sh e pelo /testes.sh).
# Uma linha por sessao: <1a linha do resultado> | <hora da execucao> | <pacote>  (a hora e o pacote vem de <sessao>/quando.txt).
echo "pacote: $(head 1 /pacote.txt)" > /dados/testes/resumo.txt
echo "atualizado: $(date)" >> /dados/testes/resumo.txt
for TS_R in $(cat /testes/lista.txt) do test -f /dados/testes/$TS_R/resultado.txt && echo "$(head 1 /dados/testes/$TS_R/resultado.txt) | $(cat /dados/testes/$TS_R/quando.txt)" >> /dados/testes/resumo.txt
unset TS_R
