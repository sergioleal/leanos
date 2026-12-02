# Roteiro da sessao mem (docs/TESTES.md, docs/MEMORIA.md). $1 = pasta de resultados (/dados/testes/mem).
# Qualquer app do pacote hospeda o roteiro (`<app> memsuite <pasta>`, ulib::memsuite): abre cada app em autoteste, mede o pico
# de RAM (kernel stats a cada 50 ms), o residuo depois que sai, o heap do kernel, soma tudo e calcula se cabe em 1 GiB e 2 GiB.
# Dura ~30 s.
test -f /bin/calc && calc memsuite $1 && exit 0
test -f /bin/showcase && showcase memsuite $1 && exit 0
test -f /bin/sysmon && sysmon memsuite $1 && exit 0
test -f /bin/gfxdemo && gfxdemo memsuite $1 && exit 0
write $1/resultado.txt "RESULTADO mem PARCIAL 0/0"
echo MANUAL mem: nenhum app do pacote hospeda o roteiro - ponha calc numa tecla do D6 >> $1/resultado.txt
exit 0
