# carga_real (docs/MULTITAXA.md, avaliacao critica de 2026-12-06): o DSP em carga REAL de varios nucleos atrapalha o audio da Quantum?
# Cabo Main 1 -> entrada 1 montado (como o rig_p1), sem guitarra. Sem Quantum, o `rig lead` registra INFO e so a parte de CPU vale.
# Cada passo roda, em segundo plano nos nucleos 0-2 (o nucleo 3 e exclusivo da thread de audio), K processos `rig sim` de ocupacao 100%
# (blocos de 64 amostras de volta em volta, sem pacing: pior caso de interferencia em cache, barramento e travas, mais pesado que a
# ocupacao real de ~7% por cadeia), e ao mesmo tempo o `rig lead modo=tardio kernel` mede o round trip da Quantum DENTRO da thread de
# audio (nucleo 3): jitter, perdas, erros, underruns e gap_audio. O custo por bloco de cada processo (media, p50, p99, p99,9, pior)
# sai do proprio `rig sim`.
#   passo 1: 0 processos (referencia)     passo 2: 1 cadeia NAM Full+IR       passo 3: 2 cadeias       passo 4: 3 cadeias
#   passo 5: 2 cadeias + 1 octave (+7 st)
# Hipoteses (a decidir pela analise, nada e aprovado/reprovado aqui): H-cpu: o p99,9 do NAM com 3 processos fica < 50% do bloco (667 us);
# H-cache: o p99,9 por processo cresce com o numero de processos; H-sinc: o jitter e o gap_audio do lead crescem com a carga.
# Refutaria H-sinc: jitter com 3 processos <= jitter de referencia + 5 us e gap_audio sem pausas > 5 ms nos 5 passos.
# Argumentos do plano: `bloco6` (ou a sessao carga_real_b6) = blocos de 6 amostras, `curto` = N pequeno (QEMU, so prova o encanamento; os numeros do QEMU nao valem para o Pi).
# Duracao esperada no Pi: ~65 s por passo com carga (~52 s de lead + espera dos processos) ~ 6 min no total; limite=1800 (>= 4x).
#passos 5
tstart
N=700000
NO=3000000
PK=nam
BL=
SES=carga_real
# bloco6 (sessao carga_real_b6): bloco de 6 amostras (125 us, 1 microquadro). A cadeia NAO leva o IR (o IR so aceita blocos potencia de 2 de 16 a 128;
# docs/MULTITAXA.md §7.3), entao e gate + NAM Full + eq + delay (~76 us por 64 amostras); N maior porque cada chamada e curta.
test x$2 = xbloco6 && PK=nam6
test x$2 = xbloco6 && BL=block=6
test x$2 = xbloco6 && SES=carga_real_b6
test x$2 = xbloco6 && N=6000000
test x$2 = xbloco6 && NO=6000000
test x$2 = xcurto && N=3000
test x$2 = xcurto && NO=6000
test x$3 = xcurto && N=3000
test x$3 = xcurto && NO=6000
# modelos e IR vem do pacote do rig (/rig, copiados pelo sd-stage de models\ fora do git)
mkdir /testes/carga_real/nam/models
mkdir /testes/carga_real/nam/ir
cp /rig/models/mesa.nbn /testes/carga_real/nam/models/mesa.nbn
cp /rig/ir/cab.nbi /testes/carga_real/nam/ir/cab.nbi
mkdir /testes/carga_real/nam6/models
cp /rig/models/mesa.nbn /testes/carga_real/nam6/models/mesa.nbn
ck pacote_modelo "test -f /testes/carga_real/nam/models/mesa.nbn"
ck pacote_ir "test -f /testes/carga_real/nam/ir/cab.nbi"
tinfo config "rig sim N $N blocos de 64 amostras a 48 kHz por processo de cadeia (orcamento 1333 us), N $NO no octave; ocupacao 100% sem pacing; lead modo=tardio medido no nucleo 3 (kernel); carga nos nucleos 0-2"
tinfo inicio "$(date)"

tstep 0 processos de carga (referencia)
mkdir $1/c0
rig lead $1/c0 modo=tardio kernel

tstep 1 cadeia NAM Full + IR em segundo plano
mkdir $1/c1a
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c1a &
sleep 3
rig lead $1/c1 modo=tardio kernel
wait

tstep 2 cadeias NAM Full + IR em segundo plano
mkdir $1/c2a
mkdir $1/c2b
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c2a &
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c2b &
sleep 3
rig lead $1/c2 modo=tardio kernel
wait

tstep 3 cadeias NAM Full + IR em segundo plano
mkdir $1/c3a
mkdir $1/c3b
mkdir $1/c3c
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c3a &
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c3b &
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c3c &
sleep 3
rig lead $1/c3 modo=tardio kernel
wait

tstep 2 cadeias + 1 octave em segundo plano
mkdir $1/c4a
mkdir $1/c4b
mkdir $1/c4o
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c4a &
rig sim /testes/carga_real/$PK n=$N $BL resultado=$1/c4b &
rig sim /testes/carga_real/oct n=$NO $BL resultado=$1/c4o &
sleep 3
rig lead $1/c4 modo=tardio kernel
wait

tinfo fim "$(date)"
# verificacoes de integridade da medida (os numeros ficam como INFO: a decisao e da analise)
for c in c1a c2a c2b c3a c3b c3c c4a c4b do ck cadeia_$c "grep -q 'INFO cadeia' $1/$c/resultado.txt"
ck octave_c4o "grep -q 'INFO plugin: octave' $1/c4o/resultado.txt"
for c in c1a c2a c2b c3a c3b c3c c4a c4b do tinfo cfg_$c "$(grep 'INFO config' $1/$c/resultado.txt)"
for c in c1a c2a c2b c3a c3b c3c c4a c4b do tinfo cadeia_$c "$(grep 'INFO cadeia' $1/$c/resultado.txt)"
tinfo cfg_c4o "$(grep 'INFO config' $1/c4o/resultado.txt)"
tinfo octave_c4o "$(grep 'INFO plugin: octave' $1/c4o/resultado.txt)"
for c in c0 c1 c2 c3 c4 do tinfo lead_$c "$(grep RESUMO $1/$c/lead.txt)"
for c in c0 c1 c2 c3 c4 do tinfo leadarq_$c "$(ls $1/$c)"
for c in c0 c1 c2 c3 c4 do tinfo leadinfo_$c "$(grep INFO $1/$c/resultado.txt)"
tend $SES $1/resultado.txt
exit 0
