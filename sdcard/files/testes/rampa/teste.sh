# rampa (gestora 08:55/09:02, aprovado 48 kHz b6 S2 guardas 0 e 125; criterio lab/docs/CRITERIO_FOLGA.md): FOLGA do microquadro na
# thread de audio real. Cadeia vazia, S2, bloco 6 (1 microquadro, prazo 125 us), carga SINTETICA do rig de X us/mf (espera ocupada no
# laco; ferramenta de medida, nada novo no kernel) em degraus a partir de X = 0: passo grosso 10 ate o 1o estouro, depois fino 2. Cada
# degrau = 5 passos de 30 s no mesmo X (150 s, ~1,2 M blocos). Estouro = bloco tardio, pulo do tardio, underrun, erro, perda, sem retorno,
# nao integro ou bloco >= 40 ms. 3 boots (A-C, o Pi reinicia sozinho), cada um recomeca em X = 0, guardas 0 e 125. Retorno do clique
# verificado antes e depois do rig taxa (aborta cedo). Quantum na pos3 (usb0 p2), pos1 vazia. CSVs em /dados/testes/rampa_hist.
# Com `curto` (QEMU): rampa simulada (exercita a grade) e 1 degrau real em X = 0 com passos de 3 s.
#passos 40
#passo_s 600
tstart
R=/dados/testes/rampa_hist
mkdir $R
B=A
test -f $R/fim_A.txt && B=B
test -f $R/fim_B.txt && B=C
test -f $R/fim_C.txt && B=X
test $B = X && ck ja_rodou "test -f $R/fim_C.txt"
test $B = X && tinfo fim "os 3 boots ja rodaram (fim_C.txt): nada a fazer"
test $B = X && tend rampa $1/resultado.txt
test $B = X && exit 0
D=$R/boot_$B
mkdir $D
klog $D/dmesg.txt
lsusb > $D/lsusb.txt
info > $D/info_ini.txt
tinfo boot "boot $B da rampa (pasta $D)"
tstep "boot $B: retorno do clique (pre-verificacao, ~6 s)"
mkdir $D/retorno
test x$2 = xcurto && write $D/retorno_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno so=preverif
grep -q 'OK soak_retorno' $D/retorno/resultado.txt && write $D/retorno_ok.txt clique voltou
tinfo retorno "$(grep 'INFO soak_preverif' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_falha "$(grep 'FALHA soak' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || tinfo retorno_manual "$(grep 'MANUAL' $D/retorno/resultado.txt)"
test -f $D/retorno_ok.txt || ck retorno_clique "test -f $D/retorno_ok.txt"
test -f $D/retorno_ok.txt || tend rampa $1/resultado.txt
test -f $D/retorno_ok.txt || exit 0
tstep "boot $B: taxa 48 kHz e retorno do clique depois dela"
rig taxa $D/t48 hz=48000
mkdir $D/retorno2
test x$2 = xcurto && write $D/retorno2_ok.txt qemu sem audio
test x$2 = xcurto || rig soak $D/retorno2 so=preverif
grep -q 'OK soak_retorno' $D/retorno2/resultado.txt && write $D/retorno2_ok.txt clique voltou depois do rig taxa
tinfo retorno2 "$(grep 'INFO soak_preverif' $D/retorno2/resultado.txt)"
test -f $D/retorno2_ok.txt || ck retorno_clique_pos_taxa "test -f $D/retorno2_ok.txt"
test -f $D/retorno2_ok.txt || tend rampa $1/resultado.txt
test -f $D/retorno2_ok.txt || exit 0
test x$2 = xcurto && autoconf $D/simula rampa=1 simula=1 rapido=1
test x$2 = xcurto && ck simula_resumo "grep 'guarda 125 us: X_ok' $D/simula/resumo.txt"
test x$2 = xcurto && tinfo simula_resumo "$(grep 'guarda 0 us' $D/simula/resumo.txt)"
test x$2 = xcurto && autoconf $D/real rampa=1 guardas=0 max=0 rapido=1 historico=$R
test x$2 = xcurto || autoconf $D/real rampa=1 guardas=0,125 grosso=10 fino=2 max=124 seg=30 repet=5 historico=$R
ck real_resumo "grep 'rampa de carga:' $D/real/resumo.txt"
tinfo real_g0 "$(grep 'guarda 0 us' $D/real/resumo.txt)"
tinfo real_g125 "$(grep 'guarda 125 us' $D/real/resumo.txt)"
info > $D/info_fim.txt
ck contadores "grep -q 'Ticks/nuc : c0=' $D/info_fim.txt"
write $R/fim_$B.txt boot $B feito
test $B = C || tinfo reinicio "boot $B feito: o Pi reinicia sozinho para o proximo boot (o autorun roda de novo)"
test $B = C || tend rampa $1/resultado.txt
test $B = C || sleep 2
test $B = C || reboot
tinfo fim "boot C feito: os 3 boots rodaram"
tend rampa $1/resultado.txt
exit 0
