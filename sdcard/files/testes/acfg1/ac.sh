# acfg1: o AutoCfg do bloco 1 (source /testes/acfg1/ac.sh xMODO). Escolhe sozinho taxa/modo/threads; grava bloco1.csv, escolhas.txt, autocfg_metricas.txt, resumo.txt e progresso.txt em $D/ac.
tstep "AutoCfg bloco 1: A, B, D, F, G (busca, selecao, validacao)"
mkdir $D/ac
test ${1} = x && autoconf $D/ac bloco1=A,B,D,F,G nam=/testes/lbpk nam2=/testes/lbpk2 semente=$SEM passada=$B $S
test ${1} = xcurto && autoconf $D/ac bloco1=A,B,D,F,G nam=/testes/lbpk nam2=/testes/lbpk2 semente=$SEM passada=$B simula=1 $S
ck ac_resumo "grep 'bloco1 AutoCfg:' $D/ac/resumo.txt"
tinfo ac_tempo "$(grep -h 'tempo_total_s\|calibracao_s' $D/ac/autocfg_metricas.txt)"
exit 0
