# Roteiro de testes da sessao do /dados (exFAT). Chamado por /testes.sh com $1 = /dados/testes/dados (docs/TESTES.md).
# Parte do SHELL: mkdir aninhado, echo >, echo >>, cp, mv, rm e write. O app dtest confere o resultado byte a byte e faz o
# resto (gravacao em etapas, leitura por faixa, df, caixa, pasta grande, velocidade) e escreve $1/resultado.txt.
# Antes dele roda o rdbench, que GERA o proprio arquivo de teste (4 MiB), mede a leitura e o apaga: nada depende de arquivo
# copiado a mao para o cartao. O dtest incorpora o resultado do rdbench (rdbench.txt) ao resultado.txt.
# Precisa do app "Teste dados" (dtest) numa tecla do estudio; sem ele grava RESULTADO dados FALHA.
# IDEMPOTENTE: apaga a propria area de trabalho antes (uma segunda execucao na mesma pasta nao pode herdar a primeira).
test -e $1/sh && rm -r $1/sh
test -e $1/rdbench.txt && rm $1/rdbench.txt
mkdir $1/sh
echo primeira > $1/sh/a.txt
echo segunda >> $1/sh/a.txt
echo terceira >> $1/sh/a.txt
cp $1/sh/a.txt $1/sh/b.txt
mv $1/sh/b.txt $1/sh/c.txt
write $1/sh/w.txt texto via write
mkdir $1/sh/fundo
mkdir $1/sh/fundo/mais
echo x > $1/sh/fundo/mais/f.txt
for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 do echo linha-$i >> $1/sh/cresce.txt
rm $1/sh/a.txt
test -e /bin/rdbench && rdbench gerar 4 $1/rdbench.txt
test -e /bin/dtest || echo RESULTADO dados FALHA 0/0 > $1/resultado.txt
test -e /bin/dtest || echo FALHA dtest: o app dtest nao esta no cartao (ponha Teste dados numa tecla do estudio e monte a imagem) >> $1/resultado.txt
test -e /bin/dtest && dtest $1
exit 0
