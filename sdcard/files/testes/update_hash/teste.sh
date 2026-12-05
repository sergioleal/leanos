# Roteiro da sessao update_hash (docs/UPDATE.md). $1 = /dados/testes/update_hash.
# UMA rodada curta, sem reinicio e sem escrever na FAT: mede onde vai o tempo ao ler o kernel da FAT de boot (sonda read_at, copia de uma
# passada para /dados, hash da copia, leitura direta do 1o MiB). Resultado e tempos em resultado.txt e progresso.txt.
#passos 1
tstep "mede a leitura do kernel na FAT e a copia para /dados"
test -f /bin/update && update hash-medida $1
test -f /bin/update || echo "RESULTADO update_hash PARCIAL 0/0" > $1/resultado.txt
test -f /bin/update || echo "MANUAL falta /bin/update" >> $1/resultado.txt
test -f $1/resultado.txt && grep -q "RESULTADO update_hash FALHA" $1/resultado.txt && tmarca
exit 0
