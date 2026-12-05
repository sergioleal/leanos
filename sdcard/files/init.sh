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
# - Marcador so com o plano INTEIRO feito (#0199: o plano tinha 1490 bytes, o eachline le ate 1 KiB, nada rodou e o pacote foi
#   marcado): conta as linhas do plano (eachline aqui tambem; plano grande = 0 = nao marca) e as "feito" do /dados/testes/rodada.txt
#   (o um.sh escreve uma por sessao que rodou). Diferente = ERRO na tela, sem marcador: roda de novo no proximo boot.
# - LOG PERSISTENTE (regra do usuario 2026-12-05 16:03: "nao pode depender de foto da tela, tudo deve ir pro log"):
#   /dados/testes/autorun.log (um por boot, o anterior em autorun.log.ant): cada decisao do autorun com o motivo, cada linha do
#   plano lida pelo testes.sh/um.sh com o codigo de saida, e o fechamento (linhas rodadas X de N, marcador gravado ou nao).
# /dados/testes ja no inicio (num cartao novo ela so nascia no testes.sh e o log do autorun dava "caminho ou nome invalido")
TA_X=0
test -d /dados && TA_X=1
test $TA_X -eq 1 && test -d /dados/testes && TA_X=2
test $TA_X -eq 1 && mkdir /dados/testes
test -d /dados/testes && env > /dados/testes/autorun_env.txt
# um log por execucao do /init.sh (o >> do sh rele o arquivo ate 24 KiB): o anterior fica em autorun.log.ant
test -d /dados/testes && test -f /dados/testes/autorun.log.ant && rm /dados/testes/autorun.log.ant
test -d /dados/testes && test -f /dados/testes/autorun.log && mv /dados/testes/autorun.log /dados/testes/autorun.log.ant
test -d /dados/testes && echo "== $(date) boot: /init.sh (autorun) ==" > /dados/testes/autorun.log
# log do kernel do boot (enumeracao USB, audio-diag: fora da tela desde 2026-12-05 15:05)
test -d /dados/testes && test -f /bin/klog && klog /dados/testes/dmesg_boot.txt
test -d /dados/testes && test -f /state/sh.bin && cp /state/sh.bin /dados/testes/autorun_sh_estado.bin
# O app `testes` (user/src/bin/testes.rs) decide (pacote, marcador, /dados/sem_autorun), roda o plano SEM o limite de 1023 bytes do
# eachline e grava o marcador so com o plano inteiro rodado; tudo vai para /dados/testes/autorun.log (mesmo arquivo deste init).
# A ponte antiga continua: `source /testes.sh`.
test -d /dados || echo "ERRO: /dados nao montou (particao DADOS): os testes nao rodam. Shell livre."
test -d /dados && test -f /bin/testes || echo "ERRO autorun: /bin/testes ausente (app nao embutido): nao rodo; ponte: source /testes.sh"
test -d /dados && test -f /bin/testes || echo "$(date) init: NAO roda: /bin/testes ausente" >> /dados/testes/autorun.log
test -d /dados && test -f /bin/testes && testes autorun
TA_X=$?
test -d /dados && test -f /bin/testes && echo "$(date) init: testes voltou com codigo $TA_X" >> /dados/testes/autorun.log
unset A B F I K L N V V2 W X TS_AB TS_ANT TS_CUT TS_DIR TS_LIM TS_LIMITE TS_MOTIVO TS_NOME TS_OK TS_RC TS_UNICA TS_V TS_N TS_N_ARGS TS_R TS_RESTO TS_ST
unset TA_GO TA_P TA_L TA_K TA_M TA_W TA_E TA_X TA_X_ARGS TA_R
