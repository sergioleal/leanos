# Script de teste do shell (so entra no cartao SIMULADO do QEMU; veja scripts/qemu-apps-test.ps1).
echo T-INIT-OK
X=42
echo T-VAR x=$X
echo "T-ASPAS dupla=$X" 'simples=$X'
test $X -eq 42 && echo T-TEST-OK || echo T-TEST-FALHOU
test -e /leiame.txt && echo T-EXISTE || echo T-NAO-EXISTE
test -e /LEIAME.TXT && echo T-CAIXA-ERRADA-1 || echo T-CAIXA-OK-1
false || echo T-OU-OK
true && echo T-E-OK
for i in a b c do echo T-FOR $i
source /teste.sh um dois
echo T-DEPOIS-SOURCE $?
PATH=/bin
echo T-PATH $PATH $#
# A caixa conta: Caixa.txt e caixa.txt sao arquivos diferentes; nomes longos; mv/cp/rm.
write /Caixa.txt T-MAIUSC
write /caixa.txt T-minusc
cat /Caixa.txt
cat /caixa.txt
test -e /CAIXA.TXT && echo T-CAIXA-ERRADA-2 || echo T-CAIXA-OK-2
write /um-nome-bem-longo-de-arquivo.txt T-LONGO
cat /um-nome-bem-longo-de-arquivo.txt
mkdir /Pasta
write /Pasta/dentro.txt T-DENTRO
mv /Pasta/dentro.txt /Pasta/Fora.txt
cat /Pasta/Fora.txt
test -e /Pasta/dentro.txt && echo T-MV-ERRADO || echo T-MV-OK
cp /caixa.txt /copia.txt
cat /copia.txt
rm /copia.txt
test -e /copia.txt && echo T-RM-ERRADO || echo T-RM-OK
rm -r /Pasta
test -e /Pasta && echo T-RMR-ERRADO || echo T-RMR-OK
# O relogio: acerta a hora e confere que o arquivo novo leva essa data no FAT (fat-check --dates).
date 2030-05-06 07:08:09
write /datado.txt T-DATADO
# Redirecionamento e jobs.
echo T-REDIR > /redir.txt
echo T-APPEND >> /redir.txt
cat /redir.txt
hello &
wait
jobs
echo T-JOBS-FIM
# Pastas do teste de MARCAR VARIOS no fc (0lote e 1destino ficam no topo da lista: digitos vem antes das letras).
mkdir /0lote
write /0lote/a.txt T-LOTE-A
write /0lote/b.txt T-LOTE-B
write /0lote/c.txt T-LOTE-C
mkdir /1destino
# Arquivos do teste do Tab (nomes parecidos, um nome longo, um com espaco e uma subpasta).
mkdir /tabtest
write /tabtest/alfa-um.txt T-ALFA1
write /tabtest/alfa-dois.txt T-ALFA2
write /tabtest/alfa-tres.txt T-ALFA3
write /tabtest/zeta-longo-nome-de-arquivo.txt T-ZETA
write "/tabtest/arquivo com espaco.txt" T-ESPACO
mkdir /tabtest/pasta-x
ls /
