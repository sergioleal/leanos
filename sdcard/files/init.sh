# /init.sh: o shell roda isto ao abrir no boot (o /autostart "sh autorun" abre o shell direto). Autorun dos testes: roda o plano
# /testes/lista.txt UMA vez por pacote (docs/TESTES.md, "Autorun"). A logica fica AQUI, sem outro `source`: cada nivel de script
# gasta pilha do sh (64 KiB) e o plano ja aninha testes.sh > um.sh > teste.sh > ... Sem `exit` (o teste do QEMU embute este texto).
# - Ja rodou: /dados/testes/autorun.txt tem a linha `montado:` do /pacote.txt (unica por pacote; gravada so quando o plano TERMINA sem
#   PARCIAL) = nao repete. A linha vai SEM espacos (`for` junta as palavras): `test "$A" = "$B"` com valores de $(...) e espacos da
#   falso no sh mesmo com textos iguais (medido no QEMU, 2026-12-05); sem espacos a comparacao funciona.
#   Pacote novo = roda de novo. PARCIAL (o runner pede "rode de novo", ex.: update_ab_ciclo entre reinicios) = roda no proximo boot.
# - Cancelar sem cartao: Ctrl+C na contagem (ou entre linhas do roteiro) = shell. Desligar de vez: touch /dados/sem_autorun.
# - Sem /dados: uma linha de ERRO e o shell (o /init.sh roda uma vez por boot: sem laco).
# - Estado do sh (#0193, 2o boot repetiu o plano): o "sh autorun" restaura /state/sh.bin com as variaveis de TODOS os boots anteriores
#   (o menu salva ao sair). Com a tabela do sh cheia (28), as TA_* nao gravam e a comparacao com o marcador falhava -> repetia.
#   Agora: (1) unset das variaveis que os roteiros do cartao deixam; (2) o env e o estado vao para /dados/testes (a colheita traz);
#   (3) sem conseguir ler o pacote ou o marcador = NAO roda (ERRO e shell), nunca repete por duvida.
test -d /dados/testes && env > /dados/testes/autorun_env.txt
# log do kernel do boot (enumeracao USB, audio-diag: fora da tela desde 2026-12-05 15:05)
test -d /dados/testes && test -f /bin/klog && klog /dados/testes/dmesg_boot.txt
test -d /dados/testes && test -f /state/sh.bin && cp /state/sh.bin /dados/testes/autorun_sh_estado.bin
unset A B F I K L N V V2 W X TS_AB TS_ANT TS_CUT TS_DIR TS_LIM TS_LIMITE TS_MOTIVO TS_NOME TS_OK TS_RC TS_UNICA TS_V TS_N TS_N_ARGS TS_R TS_RESTO
unset TA_GO TA_P TA_L TA_K TA_M TA_W
TA_GO=1
test -d /dados || echo "ERRO: /dados nao montou (particao DADOS): os testes nao rodam. Shell livre."
test -d /dados || TA_GO=0
test $TA_GO -eq 1 && test -f /dados/sem_autorun && echo "autorun desligado (/dados/sem_autorun); para rodar: source /testes.sh"
test $TA_GO -eq 1 && test -f /dados/sem_autorun && TA_GO=0
TA_P=sem_pacote
test -f /pacote.txt && TA_P=$(head 1 /pacote.txt)
TA_L=sem_montado
test -f /pacote.txt && grep -q montado: /pacote.txt && TA_L=$(grep montado: /pacote.txt)
TA_K=
for TA_W in $TA_L do TA_K=$TA_K$TA_W
TA_L=nenhum
test $TA_GO -eq 1 && test -f /dados/testes/autorun.txt && TA_L=$(head 1 /dados/testes/autorun.txt)
TA_M=
for TA_W in $TA_L do TA_M=$TA_M$TA_W
test $TA_GO -eq 1 && test x$TA_K = x && echo "ERRO autorun: nao li o pacote ou o marcador (tabela de variaveis do sh cheia? veja /dados/testes/autorun_env.txt): nao rodo; para rodar: source /testes.sh"
test $TA_GO -eq 1 && test x$TA_K = x && TA_GO=0
test $TA_GO -eq 1 && test x$TA_M = x && echo "ERRO autorun: nao li o pacote ou o marcador (tabela de variaveis do sh cheia? veja /dados/testes/autorun_env.txt): nao rodo; para rodar: source /testes.sh"
test $TA_GO -eq 1 && test x$TA_M = x && TA_GO=0
test $TA_GO -eq 1 && test $TA_K = $TA_M && echo "testes do $TA_P ja rodaram; para repetir: source /testes.sh"
test $TA_GO -eq 1 && test $TA_K = $TA_M && TA_GO=0
test $TA_GO -eq 1 && echo "testes do $TA_P em 5 s (Ctrl+C cancela)"
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && source /testes.sh
test $TA_GO -eq 1 && test -d /dados/testes || TA_GO=0
test $TA_GO -eq 1 && grep -q " PARCIAL " /dados/testes/resumo.txt && TA_GO=0
test $TA_GO -eq 1 && write /dados/testes/autorun.txt $TA_K
unset A B F I K L N V V2 W X TS_AB TS_ANT TS_CUT TS_DIR TS_LIM TS_LIMITE TS_MOTIVO TS_NOME TS_OK TS_RC TS_UNICA TS_V TS_N TS_N_ARGS TS_R TS_RESTO
unset TA_GO TA_P TA_L TA_K TA_M TA_W
