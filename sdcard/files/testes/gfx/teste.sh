# Roteiro da sessao gfx (docs/TESTES.md). $1 = pasta de resultados (/dados/testes/gfx).
# Qualquer app grafico do pacote hospeda o roteiro (`<app> suite <pasta>`, ulib::gfxsuite): confere /lib/gfx, roda cada app
# grafico presente em modo autoteste (~4 s cada) e grava $1/resultado.txt. Dura ~30 s.
test -f /bin/showcase && showcase suite $1 && exit 0
test -f /bin/sysmon && sysmon suite $1 && exit 0
test -f /bin/gfxdemo && gfxdemo suite $1 && exit 0
test -f /bin/espectro && espectro suite $1 && exit 0
test -f /bin/raytrace && raytrace suite $1 && exit 0
write $1/resultado.txt "RESULTADO gfx PARCIAL 0/0"
echo MANUAL gfx: nenhum app grafico no pacote - ponha showcase ou sysmon numa tecla do D6 >> $1/resultado.txt
exit 0
