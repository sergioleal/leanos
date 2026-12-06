# carga_real com blocos de 6 amostras (125 us = 1 microquadro; decisao do usuario: so blocos alinhados ao USB). Mesmo roteiro do carga_real, argumento bloco6
# (cadeia sem IR, block=6): ver /testes/carga_real/teste.sh. Duracao esperada no Pi: ~7 min; limite=1800.
#passos 5
source /testes/carga_real/teste.sh $1 bloco6 $2
exit 0
