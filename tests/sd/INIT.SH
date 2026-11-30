# Script de teste do shell (so entra no cartao SIMULADO do QEMU; veja scripts/qemu-apps-test.ps1).
echo T-INIT-OK
X=42
echo T-VAR x=$X
echo "T-ASPAS dupla=$X" 'simples=$X'
test $X -eq 42 && echo T-TEST-OK || echo T-TEST-FALHOU
test -e /LEIAME.TXT && echo T-EXISTE || echo T-NAO-EXISTE
false || echo T-OU-OK
true && echo T-E-OK
for i in a b c do echo T-FOR $i
source /TESTE.SH um dois
echo T-DEPOIS-SOURCE $?
PATH=/BIN
echo T-PATH $PATH $#
