# bloq_gh13: bloqueio16 (P2 H-WFE-07: A WFE atual, B laco enxuto, C B+contador em registrador, D polling; guarda 0; loopback; 48 kHz, bloco 6, G1, sem G2; N=20 por braco)
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_gh13 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 20 repeticoes por braco (quadrado latino de Williams), 20 s por rodada. Argumentos INLINE. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 82
#passo_s 35
tstart
DS=20
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/rd3.sh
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
test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && write $1/resultado.txt RESULTADO bloq_gh13 AMBIENTE NAO PRONTO - ver AMBIENTE.txt - o teste nao rodou e o pacote nao foi gasto
test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && exit 0
test -f $1/PARADA.txt || source $S $1 A-r1 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r1 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r1 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r1 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r2 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r2 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r2 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r2 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r3 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r3 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r3 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r3 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r4 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r4 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r4 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r4 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r5 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r5 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r5 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r5 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r6 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r6 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r6 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r6 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r7 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r7 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r7 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r7 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r8 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r8 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r8 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r8 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r9 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r9 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r9 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r9 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r10 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r10 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r10 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r10 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r11 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r11 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r11 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r11 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r12 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r12 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r12 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r12 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r13 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r13 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r13 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r13 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r14 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r14 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r14 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r14 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r15 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r15 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r15 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r15 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r16 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r16 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r16 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r16 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r17 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r17 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r17 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r17 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r18 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r18 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r18 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r18 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r19 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r19 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r19 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r19 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 D-r20 $V 6 off $DS 0 sync=67 saida_db=20
test -f $1/PARADA.txt || source $S $1 A-r20 $V 6 off $DS 0 sync=199 saida_db=20
test -f $1/PARADA.txt || source $S $1 C-r20 $V 6 off $DS 0 sync=711 saida_db=20
test -f $1/PARADA.txt || source $S $1 B-r20 $V 6 off $DS 0 sync=455 saida_db=20
test -f $1/PARADA.txt && tinfo PARADA "parada na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"
test -f $1/PARADA.txt && ck integridade_h_wfe_07 "false"
tend bloq_gh13 $1/resultado.txt
exit 0
