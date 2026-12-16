# bloq_gh14: bloqueio17 (cadeia pareada: 40 rodadas de 8 s, saida_db=38, guarda 0 sync=67, polling; loopback; 48 kHz, bloco 6, cadeia vazia, G1, sem G2; so parametro)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh14 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 40 rodadas de 8 s, todas saida_db=38 guarda 0 (sync=67). Argumentos INLINE. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 42
#passo_s 23
tstart
DS=8
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/rd2.sh
V=/testes/bloqueio/pk/v0
ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"
G14=1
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
test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && write $1/resultado.txt RESULTADO bloq_gh14 AMBIENTE NAO PRONTO - ver AMBIENTE.txt - o teste nao rodou e o pacote nao foi gasto
test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && exit 0
test -f $1/PARADA.txt || source $S $1 CAD-r1 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r2 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r3 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r4 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r5 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r6 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r7 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r8 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r9 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r10 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r11 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r12 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r13 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r14 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r15 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r16 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r17 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r18 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r19 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r20 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r21 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r22 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r23 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r24 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r25 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r26 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r27 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r28 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r29 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r30 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r31 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r32 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r33 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r34 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r35 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r36 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r37 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r38 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r39 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt || source $S $1 CAD-r40 $V 6 off $DS 0 sync=67 saida_db=38
test -f $1/PARADA.txt && tinfo PARADA "parada na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"
test -f $1/PARADA.txt && ck integridade_cadeia "false"
tend bloq_gh14 $1/resultado.txt
exit 0
