#!/usr/bin/env python3
"""Gera o roteiro do microbenchmark do WFE isolado (docs/PLANO_WFE_ISOLADO.md): sdcard/files/testes/bloq_wfe1/{teste.sh,apps.txt} e o plano
sdcard/planos/bloqueio18.txt. Sem rig, sem audio, sem USB: so o app `wfeiso` (kernel: src/drivers/wfe_iso.rs). Rode de novo se mudar a matriz."""
import os
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
T = os.path.join(root, 'sdcard', 'files', 'testes', 'bloq_wfe1'); P = os.path.join(root, 'sdcard', 'planos')
def w(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', newline='\n') as f: f.write(text)
ORD = ['A B C D E', 'B C D E A', 'C D E A B', 'D E A B C', 'E A B C D']      # rotacao da ordem dos bracos por repeticao
INT = [(10, 'N1'), (125, 'N2'), (1000, 'N3'), (10000, 'N4'), (100000, 'N5')]  # intervalo em us e a variavel com o n de eventos
REPS = 5
s = '''# bloq_wfe1: microbenchmark do WFE ISOLADO (docs/PLANO_WFE_ISOLADO.md): produtor nucleo 3 -> consumidor nucleo 2, SEM rig, USB, DSP, filas nem audio.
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
'''
for r in range(1, REPS + 1):
    s += f'tstep "repeticao {r}/{REPS}: 5 intervalos x bracos (ordem {ORD[r-1]}) x M0/M1"\nR={r}\n'
    for us, nv in INT:
        s += f'for B in {ORD[r-1]} do for M in 0 1 do test x$B = xD && test x$M = x1 || wfeiso run $B $M {us} ${nv} 0 0 out=$1/r$R$B$M.{us}.txt\n'
    s += f'ck rep{r}_integra "grep -q \'produtor_nao_acordou_consumidor=0\' $1/r{r}A1.100000.txt"\n'
s += '''tstep "irq=1 (tick e IRQ como estao): sem sinalizacao A e C, M1, 10 s (H-WFE-I5)"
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
'''
w(f'{T}/teste.sh', s)
w(f'{T}/apps.txt', '# apps de que os testes precisam (sem tecla no Menu)\nwfeiso\n')
dur = 40 + REPS * 240 + 40 + 20 + 60
plano = f'''# Plano bloqueio18 (docs/PLANO_WFE_ISOLADO.md): microbenchmark do WFE isolado, nucleo 3 -> nucleo 2, sem rig/USB/audio; preflight no inicio. Vira /testes/lista.txt (< 1024 B).
# NAO montado ate a gestora liberar (sd-stage -Plano bloqueio18); o usuario grava e roda.
semente limite=60
bloq_wfe1 ab limite={dur * 4}
# duracao esperada do boot: {dur // 60} min ({dur} s)
'''
w(f'{P}/bloqueio18.txt', plano)
print('teste.sh', len(s.encode()), 'B; plano', len(plano.encode()), 'B; esperado', dur // 60, 'min')
