# bloq_g5: K2: custo das 7 operacoes atomicas do q_probe (microbench no usuario: sozinha x disputada por outra thread), 3 x 10 s
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_g5 [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# 3 repeticoes, 60 s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos 3
#passo_s 30
tstart
DS=60
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
tstep "rig atomicos 1/3 (2 x 10 s)"
rig atomicos seg=10 arq=$1/atomicos1.txt
ck atomicos1 "grep -q atomicos_sozinha $1/atomicos1.txt"
tinfo atomicos1-sozinha "$(grep atomicos_sozinha $1/atomicos1.txt)"
tinfo atomicos1-disputada "$(grep atomicos_disp $1/atomicos1.txt)"
tstep "rig atomicos 2/3 (2 x 10 s)"
rig atomicos seg=10 arq=$1/atomicos2.txt
ck atomicos2 "grep -q atomicos_sozinha $1/atomicos2.txt"
tinfo atomicos2-sozinha "$(grep atomicos_sozinha $1/atomicos2.txt)"
tinfo atomicos2-disputada "$(grep atomicos_disp $1/atomicos2.txt)"
tstep "rig atomicos 3/3 (2 x 10 s)"
rig atomicos seg=10 arq=$1/atomicos3.txt
ck atomicos3 "grep -q atomicos_sozinha $1/atomicos3.txt"
tinfo atomicos3-sozinha "$(grep atomicos_sozinha $1/atomicos3.txt)"
tinfo atomicos3-disputada "$(grep atomicos_disp $1/atomicos3.txt)"
tend bloq_g5 $1/resultado.txt
exit 0
