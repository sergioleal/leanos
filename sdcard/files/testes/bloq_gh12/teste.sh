# bloq_gh12: bloqueio15 (P1 serie de CHK da cadeia saida_db=26/30/34/38 (so registra, nunca para) + P6 A/B de folga 125 us (sync=51) x 0 (sync=67), polling nos dois; loopback; 48 kHz, bloco 6, cadeia vazia, G1, sem G2; N=20 por braco)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh12 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# CHK + 20 repeticoes por braco, 20 s por rodada; so o ramo ab. Argumentos INLINE. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 46
#passo_s 35
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/rd2.sh
SC=/testes/bloqueio/rd2c.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
tstep "AMBIENTE: preflight (cabo, USB, /dados)"
mkdir $1/preverif_antes
test x$QU = x1 && write $1/amb_ok.txt qemu
test x$QU = x1 && write $1/amb_usb.txt qemu
test x$QU = x1 || rig soak $1/preverif_antes so=preverif minimo=33
grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/amb_ok.txt tentativa 1
test -f $1/amb_ok.txt || mkdir $1/preverif_2
test -f $1/amb_ok.txt || rig soak $1/preverif_2 so=preverif minimo=33
grep -q 'OK soak_retorno' $1/preverif_2/resultado.txt && write $1/amb_ok.txt tentativa 2
test -f $1/amb_ok.txt || mkdir $1/preverif_3
test -f $1/amb_ok.txt || rig soak $1/preverif_3 so=preverif minimo=33
grep -q 'OK soak_retorno' $1/preverif_3/resultado.txt && write $1/amb_ok.txt tentativa 3
grep -q 'usb0 xhci0@0x1f00200000 porta 2 = MIDI #0 Quantum' $1/preverif_antes/resultado.txt && write $1/amb_usb.txt ok
grep -q 'usb0 xhci0@0x1f00200000 porta 2 = MIDI #0 Quantum' $1/preverif_2/resultado.txt && write $1/amb_usb.txt ok
grep -q 'usb0 xhci0@0x1f00200000 porta 2 = MIDI #0 Quantum' $1/preverif_3/resultado.txt && write $1/amb_usb.txt ok
test x$4 = xambfalha && rm $1/amb_ok.txt
write $1/amb_esc.txt ok
test -f /pacote.txt && cp /pacote.txt $1/amb_pacote.txt
test -f /retorno.key && write $1/amb_retorno.txt retorno remoto: chave presente
tinfo preverif_antes "$(grep 'soak_preverif\|soak_taxa\|soak_nivel' $1/preverif_antes/resultado.txt)"
test -f $1/amb_ok.txt && test -f $1/amb_usb.txt && test -f $1/amb_esc.txt && write $1/AMBIENTE.txt AMBIENTE PRONTO
test -f $1/AMBIENTE.txt && tstep "AMBIENTE PRONTO"
test -f $1/amb_usb.txt || write $1/AMBIENTE.txt AMBIENTE NAO PRONTO: Quantum fora de usb0 posicao 3. FACA: ligue-a na porta da ponta
test -f $1/amb_usb.txt || tstep "AMBIENTE NAO PRONTO: Quantum fora de usb0 pos 3. FACA: ligar na ponta"
test -f $1/amb_ok.txt || write $1/AMBIENTE.txt AMBIENTE NAO PRONTO: loopback (3 tentativas). FACA: confira o cabo Main 1 na entrada 1 da Quantum
test -f $1/amb_ok.txt || tstep "AMBIENTE NAO PRONTO: loopback. FACA: cabo Main 1 na entrada 1"
test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && tinfo AMBIENTE "$(cat $1/AMBIENTE.txt)"
test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && write $1/resultado.txt RESULTADO bloq_gh12 AMBIENTE NAO PRONTO - ver AMBIENTE.txt - o teste nao rodou e o pacote nao foi gasto
test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && exit 0
source $SC $1 CHK26 $V 6 off $DS 0 sync=67 saida_db=26
source $SC $1 CHK30 $V 6 off $DS 0 sync=67 saida_db=30
source $SC $1 CHK34 $V 6 off $DS 0 sync=67 saida_db=34
source $SC $1 CHK38 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 F125-r1 $V 6 off $DS 0 sync=51 saida_db=20
test -f $1/PARADA.txt || source $S $1 F0-r1 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r2 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r2 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r3 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r3 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r4 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r4 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r5 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r5 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r6 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r6 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r7 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r7 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r8 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r8 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r9 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r9 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r10 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r10 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r11 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r11 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r12 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r12 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r13 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r13 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r14 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r14 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r15 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r15 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r16 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r16 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r17 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r17 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r18 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r18 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r19 $V 6 off $DS 0 sync=51 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r19 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F0-r20 $V 6 off $DS 0 sync=67 saida_db=20
test x$3 = xcurto || test -f $1/PARADA.txt || source $S $1 F125-r20 $V 6 off $DS 0 sync=51 saida_db=20
test -f $1/PARADA.txt && tinfo PARADA "parada na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"
test -f $1/PARADA.txt && ck integridade_folga "false"
tend bloq_gh12 $1/resultado.txt
exit 0
