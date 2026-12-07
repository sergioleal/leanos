# Variante SEM observadores (H-medida, Lab v7): em nao_rt_sem_fluxo, na board com MAIS blocos >= 40 ms na execucao padrao deste boot
# (empate: ir8def); 0 nas duas = a variante nao roda. Depois dela, a volta do padrao (com observadores) na mesma board.
# $1 = pasta do boot, $2 = boot, $3 = ordem no boot da variante (a volta e a seguinte).
N1=$(cat $1/nao_rt_sem_fluxo_ir8def/n_ge40ms.txt)
N2=$(cat $1/nao_rt_sem_fluxo_namir8/n_ge40ms.txt)
V=ir8def
test $N2 -gt $N1 && V=namir8
test $N1 -eq 0 && test $N2 -eq 0 && V=nenhuma
tinfo variante "boot $2: nao_rt_sem_fluxo ir8def $N1, namir8 $N2 eventos >= 40 ms: variante em $V"
test $V = nenhuma || source /testes/nucleo46/var2.sh $1 $2 $V $3
