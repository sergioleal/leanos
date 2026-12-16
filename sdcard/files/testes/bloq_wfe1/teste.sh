# bloq_wfe1: microbenchmark do WFE ISOLADO (docs/PLANO_WFE_ISOLADO.md): produtor nucleo 3 -> consumidor nucleo 2, SEM rig, USB, DSP, filas nem audio.
# Bracos A (WFE minimo, sem contador) B (contador local nao atomico) C (fetch_add atomico) D (polling) E (LDAXR+WFE sem SEV); M0 = so o carimbo por evento,
# M1 = carimbo antes/depois de cada WFE. Ordem: preflight; sem sinalizacao (decisivo, 10 s); 5 repeticoes (ordem dos bracos rotacionada) x 5 intervalos;
# irq=1; PMU por ULTIMO. Uso: bloq_wfe1 [ab|ba] [curto]. Argumentos INLINE. `curto` (QEMU) so prova o encanamento.
#passos 9
#passo_s 150
tstart
N1=50000
N2=16000
N3=3000
N4=500
N5=60
NS=10
QU=0
test x$3 = xcurto && QU=1
test x$QU = x1 && N1=100
test x$QU = x1 && N2=100
test x$QU = x1 && N3=50
test x$QU = x1 && N4=20
test x$QU = x1 && N5=5
test x$QU = x1 && NS=1
tstep "AMBIENTE: preflight do microbenchmark (nucleos 2 e 3, /dados)"
write $1/wr.txt ok
test -f /pacote.txt && cp /pacote.txt $1/amb_pacote.txt
wfeiso pre out=$1/pre.txt
cat $1/pre.txt
grep -q 'AMBIENTE PRONTO' $1/pre.txt && test -f $1/wr.txt && write $1/AMBIENTE.txt AMBIENTE PRONTO
test -f $1/AMBIENTE.txt || write $1/AMBIENTE.txt AMBIENTE NAO PRONTO: o microbenchmark nao rodou nos nucleos 2 e 3. FACA: reinicie o Pi sem rig nem audio e rode de novo
test x$4 = xambfalha && write $1/AMBIENTE.txt AMBIENTE NAO PRONTO: falha simulada
grep -q NAO $1/AMBIENTE.txt && tinfo AMBIENTE "$(cat $1/AMBIENTE.txt)"
grep -q NAO $1/AMBIENTE.txt && write $1/resultado.txt RESULTADO bloq_wfe1 AMBIENTE NAO PRONTO - ver AMBIENTE.txt - o teste nao rodou e o pacote nao foi gasto
grep -q NAO $1/AMBIENTE.txt && exit 0
tstep "sem sinalizacao: 4 bracos x M1, 10 s cada, encerramento por 1 SEV externo (H-WFE-I1 e I2: espera efetiva? o atomico degenera?)"
R=0
for B in A B C E do wfeiso nosig $B 1 $NS 0 0 out=$1/s$R$B.txt
for B in A B C E do tinfo nosig_$B "$(grep 'wfe: total' $1/s$R$B.txt) $(grep 'tempo: total' $1/s$R$B.txt)"
for B in A B C E do ck nosig_$B "grep -q 'produtor_nao_acordou_consumidor=0' $1/s$R$B.txt"
tstep "repeticao 1/5: 5 intervalos x bracos (ordem A B C D E) x M0/M1"
R=1
for B in A B C D E do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10 $N1 0 0 out=$1/r$R$B$M.10.txt
for B in A B C D E do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 125 $N2 0 0 out=$1/r$R$B$M.125.txt
for B in A B C D E do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 1000 $N3 0 0 out=$1/r$R$B$M.1000.txt
for B in A B C D E do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10000 $N4 0 0 out=$1/r$R$B$M.10000.txt
for B in A B C D E do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 100000 $N5 0 0 out=$1/r$R$B$M.100000.txt
ck rep1_integra "grep -q 'produtor_nao_acordou_consumidor=0' $1/r1A1.100000.txt"
tstep "repeticao 2/5: 5 intervalos x bracos (ordem B C D E A) x M0/M1"
R=2
for B in B C D E A do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10 $N1 0 0 out=$1/r$R$B$M.10.txt
for B in B C D E A do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 125 $N2 0 0 out=$1/r$R$B$M.125.txt
for B in B C D E A do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 1000 $N3 0 0 out=$1/r$R$B$M.1000.txt
for B in B C D E A do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10000 $N4 0 0 out=$1/r$R$B$M.10000.txt
for B in B C D E A do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 100000 $N5 0 0 out=$1/r$R$B$M.100000.txt
ck rep2_integra "grep -q 'produtor_nao_acordou_consumidor=0' $1/r2A1.100000.txt"
tstep "repeticao 3/5: 5 intervalos x bracos (ordem C D E A B) x M0/M1"
R=3
for B in C D E A B do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10 $N1 0 0 out=$1/r$R$B$M.10.txt
for B in C D E A B do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 125 $N2 0 0 out=$1/r$R$B$M.125.txt
for B in C D E A B do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 1000 $N3 0 0 out=$1/r$R$B$M.1000.txt
for B in C D E A B do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10000 $N4 0 0 out=$1/r$R$B$M.10000.txt
for B in C D E A B do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 100000 $N5 0 0 out=$1/r$R$B$M.100000.txt
ck rep3_integra "grep -q 'produtor_nao_acordou_consumidor=0' $1/r3A1.100000.txt"
tstep "repeticao 4/5: 5 intervalos x bracos (ordem D E A B C) x M0/M1"
R=4
for B in D E A B C do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10 $N1 0 0 out=$1/r$R$B$M.10.txt
for B in D E A B C do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 125 $N2 0 0 out=$1/r$R$B$M.125.txt
for B in D E A B C do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 1000 $N3 0 0 out=$1/r$R$B$M.1000.txt
for B in D E A B C do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10000 $N4 0 0 out=$1/r$R$B$M.10000.txt
for B in D E A B C do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 100000 $N5 0 0 out=$1/r$R$B$M.100000.txt
ck rep4_integra "grep -q 'produtor_nao_acordou_consumidor=0' $1/r4A1.100000.txt"
tstep "repeticao 5/5: 5 intervalos x bracos (ordem E A B C D) x M0/M1"
R=5
for B in E A B C D do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10 $N1 0 0 out=$1/r$R$B$M.10.txt
for B in E A B C D do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 125 $N2 0 0 out=$1/r$R$B$M.125.txt
for B in E A B C D do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 1000 $N3 0 0 out=$1/r$R$B$M.1000.txt
for B in E A B C D do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 10000 $N4 0 0 out=$1/r$R$B$M.10000.txt
for B in E A B C D do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M 100000 $N5 0 0 out=$1/r$R$B$M.100000.txt
ck rep5_integra "grep -q 'produtor_nao_acordou_consumidor=0' $1/r5A1.100000.txt"
tstep "irq=1 (tick e IRQ como estao): sem sinalizacao A e C, M1, 10 s (H-WFE-I5)"
for B in A C do wfeiso nosig $B 1 $NS 1 0 out=$1/irq$B.txt
for B in A C do ck irq_$B "grep -q 'wfeiso braco' $1/irq$B.txt"
for B in A C do tinfo irq_$B "$(grep 'wfe: total' $1/irq$B.txt)"
tstep "PMU por ULTIMO: B sem sinalizacao e B com eventos de 1 ms (so se PMUVer != 0)"
wfeiso nosig B 1 $NS 0 1 out=$1/pmuB.txt
wfeiso run B 1 1000 500 0 1 out=$1/pmuB1ms.txt
tinfo pmu "$(grep 'pmu' $1/pmuB.txt) | $(grep 'pmu' $1/pmuB1ms.txt)"
ck pmu_rodou "grep -q 'wfeiso braco=B' $1/pmuB1ms.txt"
tend bloq_wfe1 $1/resultado.txt
exit 0
