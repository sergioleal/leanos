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
# FALLBACK (o app nao pode ser ponto unico de falha): se /bin/testes nao existe ou o app sai com ERRO DE EXECUCAO (codigo 2 ou mais:
# plano ilegivel, sh nao iniciou; um teste que falha NAO e erro de execucao), o bloco antigo abaixo roda a ponte `source /testes.sh`.
TA_APP=1
test -f /bin/testes || TA_APP=0
TA_FB=0
test -d /dados && test $TA_APP -eq 1 && testes autorun
TA_X=$?
test -d /dados && test $TA_APP -eq 0 && TA_FB=1
test -d /dados && test $TA_APP -eq 1 && test $TA_X -ge 2 && TA_FB=1
test -d /dados && test $TA_APP -eq 0 && echo "$(date) init: FALLBACK para source /testes.sh: /bin/testes ausente (app nao embutido)" >> /dados/testes/autorun.log
test -d /dados && test $TA_APP -eq 1 && test $TA_X -ge 2 && echo "$(date) init: FALLBACK para source /testes.sh: o app testes saiu com erro de execucao (codigo $TA_X)" >> /dados/testes/autorun.log
test -d /dados && test $TA_APP -eq 1 && test $TA_X -lt 2 && echo "$(date) init: testes voltou com codigo $TA_X" >> /dados/testes/autorun.log
# --- ponte (so com TA_FB=1): a logica de antes, com o eachline do sh (plano ate 1023 bytes)
unset A B F I K L N V V2 W X TS_AB TS_ANT TS_CUT TS_DIR TS_LIM TS_LIMITE TS_MOTIVO TS_NOME TS_OK TS_RC TS_UNICA TS_V TS_N TS_N_ARGS TS_R TS_RESTO TS_ST
unset TA_GO TA_P TA_L TA_K TA_M TA_W TA_E TA_X TA_X_ARGS TA_R
TA_GO=$TA_FB
test -d /dados || echo "ERRO: /dados nao montou (particao DADOS): os testes nao rodam. Shell livre."
test -d /dados || TA_GO=0
test $TA_GO -eq 1 && test -f /dados/sem_autorun && echo "autorun desligado (/dados/sem_autorun); para rodar: source /testes.sh"
test $TA_GO -eq 1 && test -f /dados/sem_autorun && echo "$(date) init: NAO roda: /dados/sem_autorun existe" >> /dados/testes/autorun.log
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
test $TA_GO -eq 1 && test x$TA_K = x && echo "$(date) init: NAO roda: ERRO lendo a linha montado: do /pacote.txt (pacote [$TA_P])" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && test x$TA_K = x && TA_GO=0
test $TA_GO -eq 1 && test x$TA_M = x && echo "ERRO autorun: nao li o pacote ou o marcador (tabela de variaveis do sh cheia? veja /dados/testes/autorun_env.txt): nao rodo; para rodar: source /testes.sh"
test $TA_GO -eq 1 && test x$TA_M = x && echo "$(date) init: NAO roda: ERRO lendo o marcador /dados/testes/autorun.txt" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && test x$TA_M = x && TA_GO=0
test $TA_GO -eq 1 && test $TA_K = $TA_M && echo "testes do $TA_P ja rodaram; para repetir: source /testes.sh"
test $TA_GO -eq 1 && test $TA_K = $TA_M && echo "$(date) init: NAO roda: o pacote [$TA_P] ja rodou (marcador [$TA_M])" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && test $TA_K = $TA_M && TA_GO=0
test -d /dados/testes && echo "$(date) init: pacote [$TA_P] chave [$TA_K] marcador [$TA_M] rodar=$TA_GO" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && echo "testes do $TA_P em 5 s (Ctrl+C cancela)"
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && sleep 1
test $TA_GO -eq 1 && echo "$(date) init: source /testes.sh" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && source /testes.sh
TA_X=$?
test $TA_GO -eq 1 && echo "$(date) init: /testes.sh voltou com codigo $TA_X" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && test -d /dados/testes || TA_GO=0
test $TA_GO -eq 1 && grep -q " PARCIAL " /dados/testes/resumo.txt && echo "$(date) init: plano PARCIAL: marcador NAO gravado (roda de novo no proximo boot)" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && grep -q " PARCIAL " /dados/testes/resumo.txt && TA_GO=0
TA_E=0
test $TA_GO -eq 1 && eachline TA_X /testes/lista.txt TA_E=$((TA_E+1))
TA_R=0
test $TA_GO -eq 1 && test -f /dados/testes/rodada.txt && TA_R=$(grep -c feito /dados/testes/rodada.txt)
test $TA_GO -eq 1 && test $TA_E -eq 0 && echo "ERRO autorun: nao li nenhuma linha do plano (/testes/lista.txt vazio ou acima de 1 KiB): marcador NAO gravado"
test $TA_GO -eq 1 && test $TA_E -eq 0 && echo "$(date) init: plano incompleto: nenhuma linha lida do /testes/lista.txt (vazio ou acima de 1023 bytes): marcador NAO gravado" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && test $TA_E -eq 0 && echo "autorun: plano incompleto: nenhuma linha lida (lista vazia ou acima de 1023 bytes): marcador NAO gravado" >> /dados/testes/resumo.txt
test $TA_GO -eq 1 && test $TA_E -eq 0 && TA_GO=0
test $TA_GO -eq 1 && test $TA_R -ne $TA_E && echo "ERRO autorun: rodaram $TA_R de $TA_E linhas do plano: marcador NAO gravado (roda de novo no proximo boot)"
test $TA_GO -eq 1 && test $TA_R -ne $TA_E && echo "$(date) init: plano incompleto: linhas rodadas $TA_R de $TA_E: marcador NAO gravado" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && test $TA_R -ne $TA_E && echo "autorun: plano incompleto: linhas rodadas $TA_R de $TA_E: marcador NAO gravado" >> /dados/testes/resumo.txt
test $TA_GO -eq 1 && test $TA_R -ne $TA_E && TA_GO=0
test $TA_GO -eq 1 && echo "$(date) init: plano completo: linhas rodadas $TA_R de $TA_E: marcador [$TA_K] gravado" >> /dados/testes/autorun.log
test $TA_GO -eq 1 && echo "autorun: plano completo: linhas rodadas $TA_R de $TA_E: marcador gravado" >> /dados/testes/resumo.txt
test $TA_GO -eq 1 && write /dados/testes/autorun.txt $TA_K
unset A B F I K L N V V2 W X TS_AB TS_ANT TS_CUT TS_DIR TS_LIM TS_LIMITE TS_MOTIVO TS_NOME TS_OK TS_RC TS_UNICA TS_V TS_N TS_N_ARGS TS_R TS_RESTO TS_ST
unset TA_GO TA_P TA_L TA_K TA_M TA_W TA_E TA_X TA_X_ARGS TA_R TA_APP TA_FB
