# Roteiro cartao (docs/TESTES.md): identifica o cartao SD (CID, CSD, OCR, SCR, SD Status, CMD6 consulta, clock) e mede o
# desempenho (escrita/leitura sequencial com pedidos de 4 KiB/64 KiB/1 MiB, leitura aleatoria 4 KiB, comandos isolados,
# CPU por MiB, pico de bloqueio, erros) comparando com o cartao antigo. $1 = /dados/testes/cartao. O app cartao grava o
# resultado.txt (e identificacao.txt, driver.txt, microbench.txt); precisa do app "Cartao SD" numa tecla do estudio.
# Usa ~30 s num cartao de ~10 MiB/s: no plano da rodada, "cartao limite=120" da folga.
test -e /bin/cartao || echo RESULTADO cartao FALHA 0/0 > $1/resultado.txt
test -e /bin/cartao || echo FALHA cartao: o app cartao nao esta no cartao (ponha Cartao SD numa tecla do estudio e monte a imagem) >> $1/resultado.txt
test -e /bin/cartao && cartao $1
exit 0
