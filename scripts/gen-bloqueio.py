#!/usr/bin/env python3
"""Gera os roteiros do plano de medida dos bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md): sdcard/files/testes/bloq_g0..g6, o r.sh compartilhado,
os pacotes e os planos sdcard/planos/bloqueio.txt (boot 1) e bloqueio2.txt (boot 2). Os arquivos gerados ficam no git; rode de novo se mudar o plano."""
import os, itertools
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
T = os.path.join(root, 'sdcard', 'files', 'testes')
P = os.path.join(root, 'sdcard', 'planos')
REPS = 3
DS = 60            # segundos por rodada (curto: 5)
OV = 15            # abertura+fechamento estimados por rodada (s)

def w(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', newline='\n') as f:
        f.write(text)

APPS = "# apps de que os testes precisam (sem tecla no Menu)\nrig\n"

R_SH = '''# /testes/bloqueio/r.sh: UMA rodada do plano de bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md).
# Uso: source /testes/bloqueio/r.sh PASTA_DO_GRUPO ID PACOTE BLOCO CTRL SEGUNDOS [INSTR]   (ctrl = off | thread | laco; instr = 0 minima | 1 padrao | 2 completa, padrao 2; QU=1 no QEMU)
# Cada rodada tem a SUA pasta $1/$2 (pasta nova: se ja existe, a condicao falha em vez de misturar dados: bug do draw_ab).
tstep "$2 | $(date)"
test -d $1/$2 && ckeq pasta_nova_$2 nova repetida
mkdir $1/$2
I=$7
test x$I = x && I=2
E1=$8
test x$E1 = x && E1=x=0
E2=$9
test x$E2 = x && E2=x=0
GN=nucleo=guarda
test x$E1 = xnucleo=livre && GN=x=0
test x$E2 = xnucleo=livre && GN=x=0
test x$E1 = xnucleo=fora3 && GN=x=0
rig vivo $1/$2 pacote=$3 assentar=off block=$4 secs=$6 ctrl=$5 instr=$I $E1 $E2 $GN
test x$QU = x1 || ck rodou-$2 "grep vivo_custo_dist $1/$2/resultado.txt"
tinfo $2-config "pacote $3 bloco $4 ctrl $5 instr $I extra $E1 $E2 secs $6 | $(date)"
test x$QU = x1 || tinfo $2-custo "$(grep vivo_custo_dist $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-syscalls "$(grep vivo_syscalls_dist $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-gap "$(grep vivo_gap_audio $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-voltas "$(grep laco_voltas_longas $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-nucleos "$(grep vivo_nucleo_por_s $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-ctrl "$(grep vivo_ctrl $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-partida "$(grep vivo_partida $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-eventos "$(grep vivo_eventos $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-init "$(grep vivo_init_instantes $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-marcos "$(grep vivo_marcos_kernel $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-seq "$(grep vivo_sequencia $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-assim "$(grep vivo_assimetria $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-trava "$(grep vivo_trava_pcm $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-prontidao "$(grep vivo_prontidao $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-evolucao "$(grep vivo_evolucao $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-primeira "$(grep vivo_primeira_escrita $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-perdas "$(grep vivo_sem_perdas $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-acumulo "$(grep acumulo_entrada $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-instr "$(grep vivo_instr $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-efetivo "$(grep vivo_efetivo_decorrido $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-picos "$(grep vivo_picos $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-escrita "$(grep vivo_escrita_espera $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-kexp "$(grep 'vivo_kexp\\|vivo_aquece_k1' $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-threads "$(grep vivo_threads $1/$2/resultado.txt)"
grep -q vivo_travou $1/$2/resultado.txt && tinfo $2-travou "$(grep -h 'vivo_travou\\|vigia_laco\\|vigia_nucleos' $1/$2/resultado.txt)"
'''

def head(g, titulo, passos, passo_s):
    return f'''# bloq_{g}: {titulo}
# Plano de medida dos bloqueios na thread de audio (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado pelo usuario 2026-12-14). Uso: bloq_{g} [ab|ba] [curto] (g4 e g5 ignoram ab/ba, mas o argumento fica para `curto` ser sempre o $3).
# Pasta propria por rodada ($1/<id>, r.sh); ordem das condicoes alterna por repeticao (ab: rep impar na ordem da lista, par invertida; ba inverte);
# {REPS} repeticoes, {DS} s por rodada. `curto` (QEMU, sem aparelho de audio): 5 s e so o encanamento.
#passos {passos}
#passo_s {passo_s}
tstart
DS={DS}
test x$3 = xcurto && DS=5
QU=0
test x$3 = xcurto && QU=1
S=/testes/bloqueio/r.sh
V=/testes/bloqueio/pk/v0
'''

TAIL = 'tend bloq_{g} $1/resultado.txt\nexit 0\n'

def rodada(g, ident, pk, bloco, ctrl, ba, instr='', e1='', e2=''):
    """linha `source r.sh` (so na ordem ab) ou (so na ordem ba)."""
    pre = 'test x$2 = xba && ' if ba else 'test x$2 = xba || '
    pk = pk.replace('/testes/bloqueio/pk/v0', '$V')
    extra = ''
    if e1 or e2:
        extra = f' {instr if instr != "" else 2} {e1 or "x=0"} {e2 or "x=0"}'
    elif instr != '':
        extra = f' {instr}'
    return f'{pre}source $S $1 {ident} {pk} {bloco} {ctrl} $DS{extra}\n'

def emite(linhas_ab):
    """linhas_ab: lista de (ident, pk, bloco, ctrl). A ordem ba usa, por repeticao, a ordem invertida da repeticao (lista por rep)."""
    pass

def grupo_reps(g, conds, prefix=''):
    """conds: lista de (ident_base, pk, bloco, ctrl). Devolve texto: por repeticao r, ordem ab = conds (r impar) / invertida (r par); ba = o contrario."""
    out = ''
    for r in range(1, REPS + 1):
        ab = conds if r % 2 == 1 else list(reversed(conds))
        ba = list(reversed(ab))
        for c in ab:
            out += rodada(g, f'{c[0]}-r{r}', c[1], c[2], c[3], False)
        for c in ba:
            out += rodada(g, f'{c[0]}-r{r}', c[1], c[2], c[3], True)
    return out

PK = '/testes/bloqueio/pk'
planos = {}

# ---- G0: piso
conds = [(f'b{b}', f'{PK}/v0', b, 'thread') for b in (6, 64)]
n = len(conds) * REPS
t = head('g0', 'piso reproduzivel (cadeia vazia, 48 kHz, bloco 6 e 64, ctrl=thread)', n, DS + OV)
t += 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n' + grupo_reps('g0', conds) + TAIL.format(g='g0')
w(f'{T}/bloq_g0/teste.sh', t); w(f'{T}/bloq_g0/apps.txt', APPS); planos['g0'] = n * (DS + OV)

# ---- G1: controle (teclado/D6)
pares = [(48000, 6), (48000, 64), (96000, 32), (192000, 64)]
t_corpo = ''
n = 0
for hz in (48000, 96000, 192000):
    bl = [b for (h, b) in pares if h == hz]
    t_corpo += f'tstep "rig taxa {hz} Hz"\nrig taxa $1/taxa{hz // 1000} hz={hz}\n'
    conds = [(f'k{hz // 1000}-b{b}-{c}', f'{PK}/v0', b, c) for b in bl for c in ('off', 'thread', 'laco')]
    # a ordem alterna por repeticao DENTRO de cada bloco: troca so o trio de ctrl
    for r in range(1, REPS + 1):
        for ba in (False, True):
            for b in bl:
                trio = ['off', 'thread', 'laco']
                if (r % 2 == 0) != ba:
                    trio = list(reversed(trio))
                for c in trio:
                    t_corpo += rodada('g1', f'k{hz // 1000}-b{b}-{c}-r{r}', f'{PK}/v0', b, c, ba)
    n += len(bl) * 3 * REPS
t_corpo += 'tstep "rig taxa 48000 Hz (volta ao padrao)"\nrig taxa $1/taxa48fim hz=48000\n'
t = head('g1', 'efeito de teclado/D6 no laco (ctrl=off|thread|laco; 4 pares taxa x bloco; cadeia vazia)', n + 4, DS + OV)
t += 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n' + t_corpo + TAIL.format(g='g1')
w(f'{T}/bloq_g1/teste.sh', t); w(f'{T}/bloq_g1/apps.txt', APPS); planos['g1'] = n * (DS + OV) + 4 * 30

# ---- G2: taxa x bloco
t_corpo = ''
n = 0
for hz in (48000, 96000, 192000):
    t_corpo += f'tstep "rig taxa {hz} Hz"\nrig taxa $1/taxa{hz // 1000} hz={hz}\n'
    conds = [(f'x{hz // 1000}-b{b}', f'{PK}/v0', b, 'thread') for b in (6, 32, 64)]
    t_corpo += grupo_reps('g2', conds)
    n += len(conds) * REPS
t_corpo += 'tstep "rig taxa 48000 Hz (volta ao padrao)"\nrig taxa $1/taxa48fim hz=48000\n'
t = head('g2', 'taxa x bloco (48/96/192 kHz x bloco 6/32/64, cadeia vazia, ctrl=thread)', n + 4, DS + OV)
t += 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n' + t_corpo + TAIL.format(g='g2')
w(f'{T}/bloq_g2/teste.sh', t); w(f'{T}/bloq_g2/apps.txt', APPS); planos['g2'] = n * (DS + OV) + 4 * 30

# ---- G3: carga de DSP (cadeias NAM+IR, threads 1|2), 48 kHz
confs = [('v0', 'v0'), ('n1', 'n1'), ('n2', 'n2'), ('n2t', 'n2t'), ('n4', 'n4'), ('n4t', 'n4t')]
conds = [(f'd-b{b}-{c}', f'{PK}/{p}', b, 'thread') for b in (6, 64) for (c, p) in confs]
n = len(conds) * REPS
prep = '''IRF=/rig/ir/cab.nbi
test -f /mesa412.nbi && IRF=/mesa412.nbi
for p in n1 n2 n2t n4 n4t do mkdir /testes/bloqueio/pk/$p/models ; mkdir /testes/bloqueio/pk/$p/ir ; cp /rig/models/mesa.nbn /testes/bloqueio/pk/$p/models/mesa.nbn ; cp $IRF /testes/bloqueio/pk/$p/ir/ir.nbi
ck pacotes_nam_ir "test -f /testes/bloqueio/pk/n4t/ir/ir.nbi"
tinfo ir_usada "$IRF"
unset IRF
'''
t = head('g3', 'carga de DSP: 0/1/2/4 cadeias NAM+IR (2 e 4 em `ramo` paralelo) x threads 1|2 (fork-join), 48 kHz, bloco 6 e 64', n, DS + OV)
t += 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n' + prep + grupo_reps('g3', conds) + TAIL.format(g='g3')
w(f'{T}/bloq_g3/teste.sh', t); w(f'{T}/bloq_g3/apps.txt', APPS); planos['g3'] = n * (DS + OV) + 60

# ---- G7: interferencia da propria instrumentacao (instr 0 minima x 1 padrao x 2 completa), bloco 6, cadeia vazia e 2 cadeias NAM+IR
conds = []
for pk, pn in (('v0', 'v0'), ('n2', 'n2')):
    for ins in (0, 1, 2):
        conds.append((f'i-{pn}-b6-n{ins}', f'{PK}/{pk}', 6, 'thread', ins))
def grupo_reps_i(g, conds):
    out = ''
    for r in range(1, REPS + 1):
        ab = conds if r % 2 == 1 else list(reversed(conds))
        for c in ab:
            out += rodada(g, f'{c[0]}-r{r}', c[1], c[2], c[3], False, c[4])
        for c in reversed(ab):
            out += rodada(g, f'{c[0]}-r{r}', c[1], c[2], c[3], True, c[4])
    return out
n = len(conds) * REPS
t = head('g7', 'interferencia da instrumentacao: instr=0 (minima) x 1 (padrao) x 2 (completa), bloco 6, 48 kHz, cadeia vazia e 2 cadeias NAM+IR', n, DS + OV)
t += 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n' + prep.split('for p in')[0] + 'for p in n2 do mkdir /testes/bloqueio/pk/$p/models ; mkdir /testes/bloqueio/pk/$p/ir ; cp /rig/models/mesa.nbn /testes/bloqueio/pk/$p/models/mesa.nbn ; cp $IRF /testes/bloqueio/pk/$p/ir/ir.nbi\n' + 'unset IRF\n' + grupo_reps_i('g7', conds) + TAIL.format(g='g7')
w(f'{T}/bloq_g7/teste.sh', t); w(f'{T}/bloq_g7/apps.txt', APPS); planos['g7'] = n * (DS + OV)

# ---- G4: K1 (1a escrita; reabertura do fluxo)
t = head('g4', 'K1: custo da 1a escrita PCM (aloca ~150 KiB sob o spinlock; 1x por BOOT) e das escritas apos reabrir o fluxo (taxa 96/192/48 x4)', 27, 40)
t += 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n'
t += '# a 1a escrita do boot: tem que ser a PRIMEIRA rodada do 1o boot (nada tocou audio antes)\n'
t += 'source $S $1 primeira-b6 $V 6 thread 10\n'
for b in (6, 64):
    for i in range(1, 5):
        for hz in (96000, 192000, 48000):
            t += f'tstep "reabrir a {hz // 1000} kHz (bloco {b}, ciclo {i})"\nrig taxa $1/ta-b{b}-{i}-{hz // 1000} hz={hz}\n'
            t += f'source $S $1 ab-b{b}-c{i}-{hz // 1000}k $V {b} thread 8\n'
t += TAIL.format(g='g4')
w(f'{T}/bloq_g4/teste.sh', t); w(f'{T}/bloq_g4/apps.txt', APPS); planos['g4'] = 10 + 24 * 30

# ---- G5: K2 (atomicos)
t = head('g5', 'K2: custo das 7 operacoes atomicas do q_probe (microbench no usuario: sozinha x disputada por outra thread), 3 x 10 s', 3, 30)
for i in (1, 2, 3):
    t += f'tstep "rig atomicos {i}/3 (2 x 10 s)"\nrig atomicos seg=10 arq=$1/atomicos{i}.txt\n'
    t += f'ck atomicos{i} "grep -q atomicos_sozinha $1/atomicos{i}.txt"\n'
    t += f'tinfo atomicos{i}-sozinha "$(grep atomicos_sozinha $1/atomicos{i}.txt)"\n'
    t += f'tinfo atomicos{i}-disputada "$(grep atomicos_disp $1/atomicos{i}.txt)"\n'
t += TAIL.format(g='g5')
w(f'{T}/bloq_g5/teste.sh', t); w(f'{T}/bloq_g5/apps.txt', APPS); planos['g5'] = 3 * 30

# ---- G6: trava (nucleo; intervalo 1 s x 10 s entre rodadas), rodadas de 30 s
t_corpo = ''
n = 0
for b in (6, 64):
    for r in range(1, 13):
        ordem = (1, 10) if r % 2 == 1 else (10, 1)
        for ba in (False, True):
            od = ordem if not ba else tuple(reversed(ordem))
            for gap in od:
                pre = 'test x$2 = xba && ' if ba else 'test x$2 = xba || '
                t_corpo += f'{pre}sleep $G{gap}\n'
                t_corpo += rodada('g6', f't-b{b}-i{gap}-r{r}', f'{PK}/v0', b, 'thread', ba).replace('$DS', '$DT')
    n += 24
t = head('g6', 'trava vivo_travou: nucleo do laco (pre/pos rt, por segundo) e intervalo de 1 s x 10 s entre rodadas (HT1/HT2), passa-direto, 48 kHz', n, 30 + OV + 5)
t = t.replace('DS=60\n', 'DS=60\nDT=30\nG1=1\nG10=10\ntest x$3 = xcurto && DT=5\ntest x$3 = xcurto && G10=1\n')
t += 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n' + t_corpo + TAIL.format(g='g6')
w(f'{T}/bloq_g6/teste.sh', t); w(f'{T}/bloq_g6/apps.txt', APPS); planos['g6'] = n * (30 + OV + 5 + 5)

# ======================= FASE 2: MEDIR SEM OS BLOQUEIOS (ablacoes EXPERIMENTAIS; nunca no caminho padrao) =======================
# Cada ablacao e PAREADA com a linha de base da mesma rodada de boot (B = rig enxuto: ctrl=thread, instr=1, sonda q_probe ligada, fila PCM com trava,
# sem aquecimento), 3 repeticoes, ordem alternada. Boot 3 = kernel PADRAO (so variantes do rig); boot 4 = kernel EXPERIMENTAL (exp_ablacao).
def pares(g, conds):
    out = ''
    for r in range(1, REPS + 1):
        ab = conds if r % 2 == 1 else list(reversed(conds))
        for c in ab:
            out += rodada(g, f'{c[0]}-r{r}', c[1], c[2], c[3], False, c[4], c[5], c[6])
        for c in reversed(ab):
            out += rodada(g, f'{c[0]}-r{r}', c[1], c[2], c[3], True, c[4], c[5], c[6])
    return out
def pk_(n): return f'{PK}/{n}'
def prep_for(lst):
    return ('IRF=/rig/ir/cab.nbi\ntest -f /mesa412.nbi && IRF=/mesa412.nbi\n' + 'for p in ' + ' '.join(lst) + ' do mkdir /testes/bloqueio/pk/$p/models ; mkdir /testes/bloqueio/pk/$p/ir ; cp /rig/models/mesa.nbn /testes/bloqueio/pk/$p/models/mesa.nbn ; cp $IRF /testes/bloqueio/pk/$p/ir/ir.nbi\n' + 'unset IRF\n')
CK = 'ck pacote_v0 "test -f /testes/bloqueio/pk/v0/rig.txt"\n'

# GA1: K1 aquecer a 1a audio_write (so a 1a escrita do BOOT paga a alocacao: 1 rodada por boot, comparada com a 1a rodada sem aquecimento do boot 1 e do boot 2)
t = head('ga1', 'K1: 1a audio_write do boot COM aquecimento (aquece=1: 1 bloco de silencio escrito antes do laco; +1 bloco de latencia fixa so no experimento)', 1, 40)
t += CK + 'source $S $1 primeira-b6-aq $V 6 thread 10 1 aquece=1 x=0\n' + TAIL.format(g='ga1')
w(f'{T}/bloq_ga1/teste.sh', t); w(f'{T}/bloq_ga1/apps.txt', APPS); planos['ga1'] = 40
# GA5: DSP pre-aquecido (aquece_dsp=5: 5 s de laco antes de medir) x sem aquecimento; 2 e 4 cadeias NAM+IR (a ablacao "sem NAM/IR" e o v0 da fase 1, G3)
conds = [(f'w{w_}-{pn}-b{b}', pk_(pn), b, 'thread', 1, f'aquece_dsp={w_}' if w_ else 'x=0', 'x=0') for pn in ('n2', 'n4') for b in (6, 64) for w_ in (0, 5)]
n = len(conds) * REPS
t = head('ga5', 'H-DSP: DSP pre-aquecido (aquece_dsp=5) x sem aquecimento; 2 e 4 cadeias NAM+IR, bloco 6 e 64, 48 kHz', n, DS + OV + 5)
t += CK + prep_for(['n2', 'n4']) + pares('ga5', conds) + TAIL.format(g='ga5')
w(f'{T}/bloq_ga5/teste.sh', t); w(f'{T}/bloq_ga5/apps.txt', APPS); planos['ga5'] = n * (DS + OV + 5)
# GB0: 1a escrita do boot 4 (kernel experimental, variantes desligadas) COM aquecimento: 2a amostra do K1
t = head('gb0', 'K1 no boot 4 (kernel experimental com variantes desligadas): 1a audio_write do boot com aquecimento', 1, 40)
t += CK + 'source $S $1 primeira-b6-aq $V 6 thread 10 1 aquece=1 x=0\n' + TAIL.format(g='gb0')
w(f'{T}/bloq_gb0/teste.sh', t); w(f'{T}/bloq_gb0/apps.txt', APPS); planos['gb0'] = 40
# GB1: K2 sonda q_probe desligada (kexp=1) x ligada; GB2: fila PCM SPSC sem trava (kexp=2) x com trava
for g, k, titulo in (('gb1', 1, 'K2: sonda q_probe DESLIGADA (kexp=1) x ligada'), ('gb2', 2, 'H-PCM: fila PCM SPSC SEM trava (kexp=2) x com trava (SpinLock)')):
    conds = [(f'k{kk}-{pn}-b{b}', pk_(pn), b, 'thread', 1, f'kexp={kk}' if kk else 'x=0', 'x=0') for (pn, b) in (('v0', 6), ('v0', 64), ('n2', 6)) for kk in (0, k)]
    n = len(conds) * REPS
    t = head(g, titulo + '; kernel EXPERIMENTAL (exp_ablacao); v0 bloco 6 e 64, 2 cadeias NAM+IR bloco 6', n, DS + OV)
    t += CK + prep_for(['n2']) + pares(g, conds) + TAIL.format(g=g)
    w(f'{T}/bloq_{g}/teste.sh', t); w(f'{T}/bloq_{g}/apps.txt', APPS); planos[g] = n * (DS + OV)
# GB3: melhor caso (tudo removido junto): ctrl=off, q_probe off, fila SPSC, K1 aquecido, DSP aquecido; com instr=0 e com instr=1, contra a base B
conds = []
for pn in ('v0', 'n2', 'n4'):
    conds.append((f'B-{pn}-b6', pk_(pn), 6, 'thread', 1, 'x=0', 'x=0'))
    conds.append((f'T1-{pn}-b6', pk_(pn), 6, 'off', 1, 'kexp=3', 'aquece=1'))
    conds.append((f'T0-{pn}-b6', pk_(pn), 6, 'off', 0, 'kexp=3', 'aquece=1'))
n = len(conds) * REPS
t = head('gb3', 'MELHOR CASO: tudo removido junto (ctrl=off, q_probe off, fila SPSC, 1a escrita aquecida; T1 com instr=1, T0 com instr=0) x base B; kernel EXPERIMENTAL', n, DS + OV)
t += CK + prep_for(['n2', 'n4']) + pares('gb3', conds) + TAIL.format(g='gb3')
w(f'{T}/bloq_gb3/teste.sh', t); w(f'{T}/bloq_gb3/apps.txt', APPS); planos['gb3'] = n * (DS + OV)

# ======================= GH1: achado do #0276 (laco no nucleo 3 trava) =======================
# Cada rodada abre o rig; `nucleo=guarda` (padrao agora em TODAS as rodadas: repete rt(false)/rt(true) ate cair no nucleo 2 antes da baixa latencia),
# `nucleo=livre` (o de sempre, sem guarda: com o kernel corrigido e a rodada decisiva). N = 20 por condicao.
NH = 20
DH = 20   # segundos por rodada (uma rodada travada custa secs + 8 s)
t = head('gh1', 'H1 do #0276 com o kernel CORRIGIDO (leaving[core]): o mesmo rig sem guarda (nucleo=livre, decisiva) x guarda do nucleo 2 (nucleo=guarda); v0, 48 kHz, bloco 6; N = 20 por condicao', NH * 2, DH + OV + 8)
t = t.replace('DS=60\n', f'DS={DH}\n')
t += CK
conds_h = [('livre', 'nucleo=livre'), ('guarda', 'nucleo=guarda')]   # livre = a rodada decisiva (kernel corrigido); guarda = a comparacao com o boot 1
for r in range(1, NH + 1):
    k = r % 2
    ordem = conds_h[k:] + conds_h[:k]     # rotaciona a ordem entre repeticoes
    for c in ordem:
        t += f'test x$2 = xba || source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} x=0\n'
    for c in reversed(ordem):
        t += f'test x$2 = xba && source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} x=0\n'
t += TAIL.format(g='gh1')
w(f'{T}/bloq_gh1/teste.sh', t); w(f'{T}/bloq_gh1/apps.txt', APPS); planos['gh1'] = NH * 2 * (DH + OV)

# ======================= GH2: a perda de entrada do b6 com o laco no nucleo 3 (#0280): H1 x H2 =======================
# 3 bracos, N = 20 cada, alternados (a ordem dos bracos gira a cada repeticao); 2 sessoes de 10 repeticoes (o script do sh cabe em 12 288 B):
#  A = padrao (rt(true) e depois audio_latency), sem guarda  (referencia: ~90% das rodadas com o laco no nucleo 3 perderam entrada no #0280)
#  B = ordem=lat_antes, sem guarda (a thread de audio ja esta fixada no nucleo 3 quando o laco sobe: o laco nao nasce no nucleo 3)
#  C = padrao com guarda do nucleo 2 (nucleo=guarda)
# Todas levam o log das voltas dos 100 ms (`vivo_log100ms`, ja no rig) em cada resultado.txt de rodada.
DG = 20
conds_g = [('A', 'nucleo=livre', 'x=0'), ('B', 'nucleo=livre', 'ordem=lat_antes'), ('C', 'nucleo=guarda', 'x=0')]
for nome, rs in (('gh2', range(1, 11)), ('gh2b', range(11, 21))):
    t = head(nome, 'H1 x H2 da perda de entrada do b6 (#0280): A padrao/livre, B ordem=lat_antes/livre, C padrao/guarda; v0, 48 kHz, bloco 6; N = 10 por braco nesta sessao (20 no total com gh2 + gh2b)', 30, DG + OV + 8)
    t = t.replace('DS=60\n', f'DS={DG}\n')
    t += CK
    for r in rs:
        k = r % 3
        ordem = conds_g[k:] + conds_g[:k]
        for c in ordem:
            t += f'test x$2 = xba || source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
        for c in reversed(ordem):
            t += f'test x$2 = xba && source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
    t += TAIL.format(g=nome)
    w(f'{T}/bloq_{nome}/teste.sh', t); w(f'{T}/bloq_{nome}/apps.txt', APPS); planos[nome] = 30 * (DG + OV)

# ======================= GH3: #0285 (GH2): o laco que nasce no nucleo 3 perde entrada; sair do 3 antes de medir =======================
# 3 bracos, N = 20 cada (2 sessoes de 10 repeticoes, ordem girando): A = padrao/livre (referencia); D = ordem=lat_antes + nucleo=fora3; E = padrao + nucleo=fora3.
# `nucleo=fora3` (rig): depois de ligar rt e a baixa latencia, se o laco esta no nucleo 3 repete rt(false)/1 ms/rt(true) ate sair (<= 40 tentativas).
conds_3 = [('A', 'nucleo=livre', 'x=0'), ('D', 'nucleo=fora3', 'ordem=lat_antes'), ('E', 'nucleo=fora3', 'x=0')]
for nome, rs in (('gh3', range(1, 11)), ('gh3b', range(11, 21))):
    t = head(nome, 'GH3 (#0285): sair do nucleo 3 antes de medir; A padrao/livre, D lat_antes+fora3, E padrao+fora3; v0, 48 kHz, bloco 6; N = 10 por braco nesta sessao (20 com gh3 + gh3b); log por volta com quadros lidos', 30, DG + OV + 8)
    t = t.replace('DS=60\n', f'DS={DG}\n')
    t += CK
    for r in rs:
        k = r % 3
        ordem = conds_3[k:] + conds_3[:k]
        for c in ordem:
            t += f'test x$2 = xba || source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
        for c in reversed(ordem):
            t += f'test x$2 = xba && source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
    t += TAIL.format(g=nome)
    w(f'{T}/bloq_{nome}/teste.sh', t); w(f'{T}/bloq_{nome}/apps.txt', APPS); planos[nome] = 30 * (DG + OV)

# ======================= GH4 / GH5: G2 (recuperacao) e G1 (isolamento), docs/PLANO_ISOLAMENTO_E_RECUPERACAO.md =======================
# GH4 (kernel PADRAO, so o rig; plano bloqueio7): A = antes (padrao, nucleo=livre) x R = G2 (recupera=1). GH5 (kernel com o patch G1, branch claude/g1-isolamento;
# plano bloqueio8): A = so G1 x R = G1 + G2 (recupera=1). Mesmas condicoes: v0, 48 kHz, bloco 6, 20 s, N = 20 por braco (2 sessoes de 10 repeticoes), alternados.
# Cada resultado.txt de rodada leva `vivo_atraso_por_s` (atraso da saida por segundo, eventos de recuperacao) e `vivo_log100ms`.
conds_r = [('A', 'nucleo=livre', 'x=0'), ('R', 'nucleo=livre', 'recupera=1')]
for nome, rs, tit in (('gh4', range(1, 11), 'G2: A antes (padrao) x R recupera=1, kernel PADRAO'), ('gh4b', range(11, 21), 'G2: A antes (padrao) x R recupera=1, kernel PADRAO'),
                      ('gh5', range(1, 11), 'G1 (kernel com isolamento de nucleos): A so G1 x R G1+G2 (recupera=1)'), ('gh5b', range(11, 21), 'G1 (kernel com isolamento de nucleos): A so G1 x R G1+G2 (recupera=1)')):
    t = head(nome, tit + '; v0, 48 kHz, bloco 6; N = 10 por braco nesta sessao (20 com a sessao b)', 20, DG + OV + 8)
    t = t.replace('DS=60\n', f'DS={DG}\n')
    t += CK
    for r in rs:
        ordem = conds_r[r % 2:] + conds_r[:r % 2]
        for c in ordem:
            t += f'test x$2 = xba || source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
        for c in reversed(ordem):
            t += f'test x$2 = xba && source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
    t += TAIL.format(g=nome)
    w(f'{T}/bloq_{nome}/teste.sh', t); w(f'{T}/bloq_{nome}/apps.txt', APPS); planos[nome] = 20 * (DG + OV)

# ======================= GH6: a MENOR validacao integrada G1+G2 (so DEPOIS do veredito do G1 no #0288; NAO montar antes) =======================
# Uma sessao, kernel da branch do G1, so o braco G1+G2 (recupera=1), N = 20 rodadas de 60 s (mais longas que as outras, para ver crescimento persistente das filas).
# Metas e criterios: docs/PLANO_ISOLAMENTO_E_RECUPERACAO.md secao 9.
t = head('gh6', 'validacao integrada G1+G2 (recupera=1) com kernel G1; v0, 48 kHz, bloco 6; N = 20 rodadas de 60 s', 20, 60 + OV + 8)
t = t.replace('DS=60\n', 'DS=60\n')
t += CK
for r in range(1, 21):
    t += f'test x$2 = xba || source $S $1 R-r{r} $V 6 thread $DS 1 nucleo=livre recupera=1\n'
    t += f'test x$2 = xba && source $S $1 R-r{r} $V 6 thread $DS 1 nucleo=livre recupera=1\n'
t += TAIL.format(g='gh6')
w(f'{T}/bloq_gh6/teste.sh', t); w(f'{T}/bloq_gh6/apps.txt', APPS); planos['gh6'] = 20 * (60 + OV)

# ======================= GH7: P0 do plano docs/PLANO_DETERMINISMO_PROXIMO_CICLO.md (nivel de partida e residuos) =======================
# Kernel da branch do G1, G1+G2 (recupera=1), v0, 48 kHz, bloco 6, N = 20 rodadas de 20 s POR BRACO: L = nucleo=livre (como o #0290) x G = nucleo=guarda (o laco
# so liga a baixa latencia depois de cair no nucleo 2; intervencao que decide se o nucleo antes do rt(true) influencia o nivel). O rig escreve em cada
# resultado.txt: vivo_fila_abs (fila de saida absoluta, 10 ms nos 500 ms e 1 s depois), vivo_partida (HB), vivo_eventos (M4) e vivo_init_instantes.
conds_p = [('L', 'nucleo=livre', 'recupera=1'), ('G', 'nucleo=guarda', 'recupera=1')]
t = head('gh7', 'P0 (nivel de partida e residuos): kernel G1, recupera=1; L livre x G guarda; v0, 48 kHz, bloco 6; N = 20 por braco, rodadas de 20 s', 40, 20 + OV + 8)
t = t.replace('DS=60\n', f'DS={DG}\n')
t += CK
for r in range(1, 21):
    ordem = conds_p[r % 2:] + conds_p[:r % 2]
    for c in ordem:
        t += f'test x$2 = xba || source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
    for c in reversed(ordem):
        t += f'test x$2 = xba && source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
t += TAIL.format(g='gh7')
w(f'{T}/bloq_gh7/teste.sh', t); w(f'{T}/bloq_gh7/apps.txt', APPS); planos['gh7'] = 40 * (20 + OV)

# ======================= GH8: P0 bloqueio11 (marcos de kernel da partida + H-S1 por intervencao) =======================
# Kernel da branch do G1 COM os marcos da partida (op 26; `set_latency` zera, so `store` atomico). Braco C = como o #0293 (nucleo=guarda recupera=1: o rig escreve
# a folga de silencio assim que liga a baixa latencia); braco E = `partida=espera`: o rig so escreve DEPOIS da 1a volta tardia da thread de audio (marco 4), sem folga
# extra. N = 20 rodadas de 20 s POR BRACO; ordem alternada por rodada, ab e ba (cada id aparece duas vezes: uma por ordem de braco).
conds_q = [('C', 'recupera=1', 'x=0'), ('E', 'recupera=1', 'partida=espera'), ('T', 'recupera=1', 'trava=mede')]
t = head('gh8', 'P0 bloqueio11 (marcos de kernel da partida; H-S1): C controle x E partida=espera; kernel G1+marcos, recupera=1; v0, 48 kHz, bloco 6; N = 20 por braco, rodadas de 20 s', 60, 20 + OV + 8)
t = t.replace('DS=60\n', f'DS={DG}\n')
t += CK
for r in range(1, 21):
    ordem = conds_q[r % 3:] + conds_q[:r % 3]
    for c in ordem:
        t += f'test x$2 = xba || source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
    for c in reversed(ordem):
        t += f'test x$2 = xba && source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'
t += TAIL.format(g='gh8')
w(f'{T}/bloq_gh8/teste.sh', t); w(f'{T}/bloq_gh8/apps.txt', APPS); planos['gh8'] = 60 * (20 + OV)

# ======================= GH9: bloqueio12 (validacao FISICA da sincronia de partida entre os nucleos 3 e 2) =======================
# 5 bracos com o loopback fisico (`malha`: cabo Main 1 -> entrada 1, clique do kernel a cada 200 ms, RTL direto e pela cadeia, ocupacoes e idade na mesma rodada):
# C = partida convencional; E = `partida=espera` (so a espera, como o #0294); H = sincronia de partida nos DOIS sentidos com o rig girando (polling, sync=3);
# HW = H + disparo 3->2 no REGIME por WFE+SEV (sync=7); HL = H + disparo por LDAXR+WFE sem SEV (sync=11). H1/H2 (so um sentido) ficam para depois, se H ou HW mostrarem efeito.
# Pre-verificacao do loopback ANTES e DEPOIS (`rig soak so=preverif minimo=33`: >= 33 cliques e 0 perdidos); sem ela o plano PARA. No fim, `rig ping`: custo e jitter de acordar a thread USB.
conds_h = [('C', 'recupera=1', 'x=0'), ('E', 'recupera=1', 'partida=espera'), ('H', 'recupera=1', 'sync=3'), ('HW', 'recupera=1', 'sync=7'), ('HL', 'recupera=1', 'sync=11')]
t = head('gh9', 'bloqueio12 (validacao fisica da sincronia nucleo 3<->2): C x E x H x HW x HL com loopback; Quantum ES 2, 48 kHz, bloco 6, cadeia vazia (v0), G1+G2; N = 20 por braco, rodadas de 20 s', 108, 20 + OV + 8)
t = t.replace('DS=60\n', f'DS={DG}\n')
t = t.replace('S=/testes/bloqueio/r.sh', 'S=/testes/bloqueio/rm.sh')
t = t.replace('# 3 repeticoes, 60 s por rodada.', '# 20 repeticoes por braco (5 bracos), 20 s por rodada; so o ramo ab (limite de 12 KB do script).')
t += CK
t += 'tstep "retorno do clique ANTES (pre-verificacao do loopback, ~6 s; >= 33 e 0 perdidos)"\nmkdir $1/preverif_antes\n'
t += 'test x$3 = xcurto && write $1/preverif_antes/ok.txt qemu sem aparelho\ntest x$3 = xcurto || rig soak $1/preverif_antes so=preverif minimo=33\n'
t += "grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/preverif_antes/ok.txt loopback ok\n"
t += 'tinfo preverif_antes "$(grep \'INFO soak_preverif\' $1/preverif_antes/resultado.txt)"\n'
t += 'test -f $1/preverif_antes/ok.txt || tinfo preverif_falha "$(grep \'FALHA\\|MANUAL\' $1/preverif_antes/resultado.txt)"\n'
t += 'test -f $1/preverif_antes/ok.txt || ck loopback_preverif "test -f $1/preverif_antes/ok.txt"\n'
t += 'test -f $1/preverif_antes/ok.txt || tend bloq_gh9 $1/resultado.txt\ntest -f $1/preverif_antes/ok.txt || exit 0\n'
for r in range(1, 21):
    ordem = conds_h[r % 5:] + conds_h[:r % 5]
    if r % 2 == 0:
        ordem = ordem[::-1]  # ordem ALTERNADA a cada repeticao (so o `ab`; o script do sh tem limite de 12 KB, entao sem a copia `ba`)
    for c in ordem:
        t += ('test x$3 = xcurto || ' if r > 1 else '') + f'source $S $1 {c[0]}-r{r} $V 6 thread $DS 1 {c[1]} {c[2]}\n'  # `curto` (QEMU): so a repeticao 1 (os 5 bracos)
t += 'tstep "retorno do clique DEPOIS (pre-verificacao do loopback)"\nmkdir $1/preverif_depois\n'
t += 'test x$3 = xcurto || rig soak $1/preverif_depois so=preverif minimo=33\n'
t += 'tinfo preverif_depois "$(grep \'INFO soak_preverif\\|FALHA\' $1/preverif_depois/resultado.txt)"\n'
t += 'tstep "ping entre nucleos (custo e jitter de acordar a thread USB)"\nmkdir $1/ping\n'
t += 'test x$3 = xcurto || rig ping $1/ping pings=2000\n'
t += 'tinfo ping "$(grep \'ping_\' $1/ping/resultado.txt)"\n'
t += TAIL.format(g='gh9')
w(f'{T}/bloq_gh9/teste.sh', t); w(f'{T}/bloq_gh9/apps.txt', APPS); planos['gh9'] = 100 * (20 + OV) + 60

# ======================= GH10: bloqueio13 (cadeia medida: saida_db=38; carimbo da 1a leitura em todos os bracos; cliques por CSV; braco de guarda) =======================
# Bracos: E, H (sync=3, polling), HW (WFE+SEV, sync=7), HL (LDAXR+WFE, sync=11; so 10 rodadas), C (so 4, controle), e GUARDA 500/250/125 us no H (sync=19/35/51: guarda so REDUZ).
# Antes do pacote: 1 rodada de verificacao da malha PELA CADEIA (CHK) com saida_db=38 (H-GANHO): se `malha_cliques` falhar, o plano PARA.
ARMS = {'C': 'x=0', 'E': 'partida=espera', 'H': 'sync=3', 'HW': 'sync=7', 'HL': 'sync=11', 'G500': 'sync=19', 'G250': 'sync=35', 'G125': 'sync=51'}
NREP = {'C': 4, 'E': 20, 'H': 20, 'HW': 20, 'HL': 10, 'G500': 20, 'G250': 20, 'G125': 20}
nrod = sum(NREP.values())
t = head('gh10', 'bloqueio13 (cadeia medida com saida_db=38; carimbo da 1a leitura em todos os bracos; cliques por CSV; guarda 1000/500/250/125 us no H): E, H, HW, HL, C(4), G500, G250, G125; loopback; 48 kHz, bloco 6, v0, G1+G2', nrod + 4, 20 + OV)
t = t.replace('DS=60\n', f'DS={DG}\n')
t = t.replace('S=/testes/bloqueio/r.sh', 'S=/testes/bloqueio/rm.sh')
t = t.replace('# 3 repeticoes, 60 s por rodada.', '# 20 repeticoes por braco (HL 10, C 4), 20 s por rodada; so o ramo ab (limite de 12 KB do script).')
t += CK
t += 'tstep "retorno do clique ANTES (taxa >= 9,0/s, 0 perdidos, margem >= 6 dB)"\nmkdir $1/preverif_antes\n'
t += 'test x$QU = x1 && write $1/preverif_antes/ok.txt qemu\ntest x$QU = x1 || rig soak $1/preverif_antes so=preverif minimo=33\n'
t += "grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/preverif_antes/ok.txt loopback ok\n"
t += 'tinfo preverif_antes "$(grep \'soak_preverif\\|soak_taxa\\|soak_nivel\' $1/preverif_antes/resultado.txt)"\n'
t += 'test -f $1/preverif_antes/ok.txt || ck loopback_preverif "test -f $1/preverif_antes/ok.txt"\n'
t += 'test -f $1/preverif_antes/ok.txt || tend bloq_gh10 $1/resultado.txt\ntest -f $1/preverif_antes/ok.txt || exit 0\n'
t += 'tstep "CHK: malha PELA CADEIA com saida_db=38 (H-GANHO)"\nsource $S $1 CHK-r0 $V 6 thread $DS 1 recupera=1 sync=3\n'
t += 'tinfo chk "$(grep \'malha_cliques\\|vivo_clip\\|malha_tabela\' $1/CHK-r0/resultado.txt)"\n'
t += 'test x$QU = x1 && write $1/chk_ok.txt qemu\n'
t += "test x$QU = x1 || grep -q 'FALHA malha_cliques' $1/CHK-r0/resultado.txt || write $1/chk_ok.txt cadeia mediu\n"
t += 'test -f $1/chk_ok.txt || ck malha_cadeia_mediu "test -f $1/chk_ok.txt"\n'
t += 'test -f $1/chk_ok.txt || tend bloq_gh10 $1/resultado.txt\ntest -f $1/chk_ok.txt || exit 0\n'
nomes = list(ARMS)
for r in range(1, 21):
    ordem = [a for a in nomes if r <= NREP[a]]
    k = r % len(ordem)
    ordem = ordem[k:] + ordem[:k]
    if r % 2 == 0:
        ordem = ordem[::-1]  # ordem alternada a cada repeticao (so o `ab`)
    for a in ordem:
        t += f'source $S $1 {a}-r{r} $V 6 thread $DS 1 recupera=1 {ARMS[a]}\n'
t += 'tstep "retorno do clique DEPOIS"\nmkdir $1/preverif_depois\n'
t += 'test x$QU = x1 || rig soak $1/preverif_depois so=preverif minimo=33\n'
t += 'tinfo preverif_depois "$(grep \'soak_preverif\\|soak_taxa\\|FALHA\' $1/preverif_depois/resultado.txt)"\n'
t += 'tstep "ping entre nucleos"\nmkdir $1/ping\ntest x$QU = x1 || rig ping $1/ping pings=2000\n'
t += 'tinfo ping "$(grep \'ping_\' $1/ping/resultado.txt)"\n'
t += TAIL.format(g='gh10')
w(f'{T}/bloq_gh10/teste.sh', t); w(f'{T}/bloq_gh10/apps.txt', APPS); planos['gh10'] = (nrod + 1) * (20 + OV) + 60

# ======================= GH11: bloqueio14 (A/B minimo: polling H x SEV+WFE HW, ambos com GUARDA ZERO; decisao do usuario 2026-12-15) =======================
# UMA variavel: a espera do rig pela captura (H = polling; HW = WFE+SEV). Guarda ZERO (`sync=64`: tardio com lead 0), mesma sincronia de partida (sync=3),
# mesmo kernel/rig, loopback, 48 kHz, bloco 6, cadeia vazia, G1+G2, N=20 por braco, 20 s por rodada, ordem alternada, 1 boot. Sem malha pela cadeia (saida_db=20
# como no bloqueio12: so o retorno DIRETO vale), sem sweep, sem T0-T7. Integridade eliminatoria: a 1a rodada que perder (clique direto, erro/underrun, gap > 5 ms,
# G2) grava PARADA.txt e as seguintes nao rodam (nao aumenta guarda, nao mascara).
RD_SH = R_SH.replace('/testes/bloqueio/r.sh', '/testes/bloqueio/rd.sh').replace(' $E1 $E2 $GN\n', ' $E1 $E2 $GN malha saida_db=20\n')
assert RD_SH != R_SH
RD_SH += '''test x$QU = x1 || tinfo $2-direto "$(grep 'malha_direto\\|vivo_config\\|vivo_espera\\|vivo_sincronia:\\|vivo_fila_abs\\|vivo_guarda:' $1/$2/resultado.txt)"
test x$QU = x1 && write $1/ok_$2.txt qemu
test x$QU = x1 && write $1/c_$2.txt qemu
grep -q 'bloco 6 amostras' $1/$2/resultado.txt && grep -q 'adiantamento 0.000 ms' $1/$2/resultado.txt && grep -q 'sincronia sync=3' $1/$2/resultado.txt && write $1/c_$2.txt ok
test -f $1/c_$2.txt || write $1/PARADA.txt $2 config_errada_bloco_guarda_ou_sync
test x$QU = x1 && write $1/w_$2.txt qemu
test x$8 = xsync=199 && grep -q 'modo=1 (WFE+SEV)' $1/$2/resultado.txt && write $1/w_$2.txt hw
test x$8 = xsync=199 && grep -q 'wfes=0 ' $1/$2/resultado.txt && rm $1/w_$2.txt
test x$8 = xsync=67 && grep -q 'modo=3' $1/$2/resultado.txt && write $1/w_$2.txt h
test -f $1/w_$2.txt || write $1/PARADA.txt $2 espera_errada
grep -q 'OK vivo_sem_perdas' $1/$2/resultado.txt && grep -q 'OK vivo_sem_gaps_5ms' $1/$2/resultado.txt && write $1/i_$2.txt audio
grep -q 'perdidos: 0 no retorno direto' $1/$2/resultado.txt && write $1/d_$2.txt h
grep -q 'OK malha_sem_perda_clique' $1/$2/resultado.txt && write $1/d_$2.txt h
test x$G14 = x1 && write $1/d_$2.txt cadeia
test -f $1/i_$2.txt && test -f $1/d_$2.txt && write $1/ok_$2.txt integra
test -f $1/ok_$2.txt || write $1/PARADA.txt $2
'''
w(f'{T}/bloqueio/rd.sh', RD_SH)
t = head('gh11', 'bloqueio14 (A/B minimo, UMA variavel: espera por polling H x SEV+WFE HW; ambos com GUARDA ZERO e a mesma sincronia de partida; loopback; 48 kHz, bloco 6, cadeia vazia, G1+G2; N=20 por braco)', 41, 20 + OV)
t = t.replace('DS=60\n', f'DS={DG}\n')
t = t.replace('S=/testes/bloqueio/r.sh', 'S=/testes/bloqueio/rd.sh')
t = t.replace('# 3 repeticoes, 60 s por rodada.', '# 20 repeticoes por braco, 20 s por rodada; so o ramo ab. Argumentos INLINE (o shell nao separa palavras de variavel).')
t += CK
t += 'tstep "retorno do clique ANTES (taxa >= 9,0/s, 0 perdidos, margem >= 6 dB)"\nmkdir $1/preverif_antes\n'
t += 'test x$QU = x1 && write $1/preverif_antes/ok.txt qemu\ntest x$QU = x1 || rig soak $1/preverif_antes so=preverif minimo=33\n'
t += "grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/preverif_antes/ok.txt loopback ok\n"
t += 'tinfo preverif_antes "$(grep \'soak_preverif\\|soak_taxa\\|soak_nivel\' $1/preverif_antes/resultado.txt)"\n'
t += 'test -f $1/preverif_antes/ok.txt || ck loopback_preverif "test -f $1/preverif_antes/ok.txt"\n'
t += 'test -f $1/preverif_antes/ok.txt || tend bloq_gh11 $1/resultado.txt\ntest -f $1/preverif_antes/ok.txt || exit 0\n'
for r in range(1, 21):
    ordem = [('H', 'sync=67'), ('HW', 'sync=199')]
    if r % 2 == 0:
        ordem = ordem[::-1]
    for a, s in ordem:
        t += ('test x$3 = xcurto || ' if r > 1 else '') + f'test -f $1/PARADA.txt || source $S $1 {a}0-r{r} $V 6 off $DS 0 {s}\n'
t += 'test -f $1/PARADA.txt && tinfo PARADA "integridade perdida na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"\n'
t += 'test -f $1/PARADA.txt && ck integridade_guarda_zero "false"\n'
t += TAIL.format(g='gh11')
w(f'{T}/bloq_gh11/teste.sh', t); w(f'{T}/bloq_gh11/apps.txt', APPS); planos['gh11'] = 40 * (20 + OV) + 60

# ---- PREFLIGHT do ambiente (regra do usuario 2026-12-16: todo teste testa o ambiente antes). Falha do preflight = AMBIENTE NAO PRONTO (PARCIAL), nao falha do teste.
# Ate 3 tentativas de loopback (o #0301 teve margem 2,9 dB na 1a e 15,2 dB na 2a sem mudar nada: 1 clique fraco por sorteio). Escreve AMBIENTE.txt e, na tela, o passo
# "AMBIENTE PRONTO" ou "AMBIENTE NAO PRONTO: causa -> o que fazer". Itens: Quantum em usb0 porta 2 (posicao 3), loopback (taxa >= 9,0/s, 0 perdidos, margem >= 6 dB),
# /dados gravavel, /pacote.txt presente (copiado), /retorno.key (so registra). NAO verificado: espaco livre em /dados e rede/DHCP (sem comando que os leia no shell).
def preflight(g):
    s = 'tstep "AMBIENTE: preflight (cabo, USB, /dados)"\n'
    s += 'mkdir $1/preverif_antes\n'
    s += 'test x$QU = x1 && write $1/amb_ok.txt qemu\ntest x$QU = x1 && write $1/amb_usb.txt qemu\n'
    s += 'test x$QU = x1 || rig soak $1/preverif_antes so=preverif minimo=33\n'
    s += "grep -q 'OK soak_retorno' $1/preverif_antes/resultado.txt && write $1/amb_ok.txt tentativa 1\n"
    for k in (2, 3):
        s += f'test -f $1/amb_ok.txt || mkdir $1/preverif_{k}\n'
        s += f'test -f $1/amb_ok.txt || rig soak $1/preverif_{k} so=preverif minimo=33\n'
        s += f"grep -q 'OK soak_retorno' $1/preverif_{k}/resultado.txt && write $1/amb_ok.txt tentativa {k}\n"
    for d in ('preverif_antes', 'preverif_2', 'preverif_3'):
        s += f"grep -q 'usb0 xhci0@0x1f00200000 porta 2 = MIDI #0 Quantum' $1/{d}/resultado.txt && write $1/amb_usb.txt ok\n"
    s += 'test x$4 = xambfalha && rm $1/amb_ok.txt\n'
    s += 'write $1/amb_esc.txt ok\ntest -f /pacote.txt && cp /pacote.txt $1/amb_pacote.txt\ntest -f /retorno.key && write $1/amb_retorno.txt retorno remoto: chave presente\n'
    s += 'tinfo preverif_antes "$(grep \'soak_preverif\\|soak_taxa\\|soak_nivel\' $1/preverif_antes/resultado.txt)"\n'
    s += 'test -f $1/amb_ok.txt && test -f $1/amb_usb.txt && test -f $1/amb_esc.txt && write $1/AMBIENTE.txt AMBIENTE PRONTO\n'
    s += 'test -f $1/AMBIENTE.txt && tstep "AMBIENTE PRONTO"\n'
    s += 'test -f $1/amb_usb.txt || write $1/AMBIENTE.txt AMBIENTE NAO PRONTO: Quantum fora de usb0 posicao 3. FACA: ligue-a na porta da ponta\n'
    s += 'test -f $1/amb_usb.txt || tstep "AMBIENTE NAO PRONTO: Quantum fora de usb0 pos 3. FACA: ligar na ponta"\n'
    s += 'test -f $1/amb_ok.txt || write $1/AMBIENTE.txt AMBIENTE NAO PRONTO: loopback (3 tentativas). FACA: confira o cabo Main 1 na entrada 1 da Quantum\n'
    s += 'test -f $1/amb_ok.txt || tstep "AMBIENTE NAO PRONTO: loopback. FACA: cabo Main 1 na entrada 1"\n'
    s += 'test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && tinfo AMBIENTE "$(cat $1/AMBIENTE.txt)"\n'
    s += 'test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && write $1/resultado.txt RESULTADO bloq_%s AMBIENTE NAO PRONTO - ver AMBIENTE.txt - o teste nao rodou e o pacote nao foi gasto\n' % g
    s += 'test -f $1/AMBIENTE.txt && grep -q NAO $1/AMBIENTE.txt && exit 0\n'
    return s


# ======================= GH12: bloqueio15 (P1 + P6; decisao do usuario 2026-12-16; SO PARAMETRO, sem kernel/rig novos, sem WFE) =======================
# P1: 1 rodada CHK da cadeia com saida_db=38 (polling, guarda 0): registra o 2o retorno/malha_cliques; NAO para o plano se a cadeia falhar.
# P6: A/B de FOLGA, UMA variavel: guarda 125 us (sync=51) x guarda 0 (sync=67), polling nos dois, saida_db=20 como no #0300 (baseline preservado), N=20 por braco,
# 20 s, ordem alternada, 1 boot. Fail-fast por braco (bloco 6, guarda esperada, sincronia aplicada, modo=3 polling) e parada por integridade (perdas/erros/underruns,
# gap > 5 ms, perda no retorno direto; G2 fora). Argumentos INLINE (o shell nao separa palavras de variavel); $8 = sync=N, $9 = saida_db=N.
RD2_SH = RD_SH.split('test x$QU = x1 && write $1/ok_$2.txt qemu')[0].replace(' malha saida_db=20\n', ' malha\n')
assert RD2_SH != RD_SH.split('test x$QU = x1 && write $1/ok_$2.txt qemu')[0]
RD2_SH += """test x$QU = x1 && write $1/ok_$2.txt qemu
test x$QU = x1 && write $1/c_$2.txt qemu
test x$8 = xsync=67 && grep -q 'bloco 6 amostras' $1/$2/resultado.txt && grep -q 'adiantamento 0.000 ms' $1/$2/resultado.txt && grep -q 'sincronia sync=3' $1/$2/resultado.txt && write $1/c_$2.txt ok
test x$8 = xsync=51 && grep -q 'bloco 6 amostras' $1/$2/resultado.txt && grep -q 'adiantamento 0.125 ms' $1/$2/resultado.txt && grep -q 'sincronia sync=3' $1/$2/resultado.txt && write $1/c_$2.txt ok
test -f $1/c_$2.txt || write $1/PARADA.txt $2 config_errada_bloco_guarda_ou_sync
test x$QU = x1 && write $1/w_$2.txt qemu
grep -q 'modo=3' $1/$2/resultado.txt && write $1/w_$2.txt h
test -f $1/w_$2.txt || write $1/PARADA.txt $2 espera_errada
grep -q 'OK vivo_sem_perdas' $1/$2/resultado.txt && grep -q 'OK vivo_sem_gaps_5ms' $1/$2/resultado.txt && write $1/i_$2.txt audio
grep -q 'perdidos: 0 no retorno direto' $1/$2/resultado.txt && write $1/d_$2.txt h
grep -q 'OK malha_sem_perda_clique' $1/$2/resultado.txt && write $1/d_$2.txt h
test x$G14 = x1 && write $1/d_$2.txt cadeia
test -f $1/i_$2.txt && test -f $1/d_$2.txt && write $1/ok_$2.txt integra
test -f $1/ok_$2.txt || write $1/PARADA.txt $2
"""
w(f'{T}/bloqueio/rd2.sh', RD2_SH)
# rd2c.sh: rodada de CHK da cadeia (series de ganho): SO REGISTRA, nunca escreve PARADA (decisao 2026-12-16: o CHK nao pode parar o A/B).
RD2C_SH = RD2_SH.split('test x$QU = x1 && write $1/ok_$2.txt qemu')[0]
RD2C_SH += """test x$QU = x1 || tinfo $2-chk "$(grep 'malha_direto\\|malha_cadeia\\|malha_acrescimo\\|malha_decomposicao\\|malha_tabela\\|vivo_clip\\|malha_sem_perda_clique\\|OK vivo_sem\\|FALHA vivo_sem' $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-csv "$(head 16 $1/$2/cliques.csv)"
"""
w(f'{T}/bloqueio/rd2c.sh', RD2C_SH)
t = head('gh12', 'bloqueio15 (P1 serie de CHK da cadeia saida_db=26/30/34/38 (so registra, nunca para) + P6 A/B de folga 125 us (sync=51) x 0 (sync=67), polling nos dois; loopback; 48 kHz, bloco 6, cadeia vazia, G1, sem G2; N=20 por braco)', 46, 20 + OV)
t = t.replace('DS=60\n', f'DS={DG}\n')
t = t.replace('S=/testes/bloqueio/r.sh', 'S=/testes/bloqueio/rd2.sh\nSC=/testes/bloqueio/rd2c.sh')
t = t.replace('# 3 repeticoes, 60 s por rodada.', '# CHK + 20 repeticoes por braco, 20 s por rodada; so o ramo ab. Argumentos INLINE.')
t += CK
t += preflight('gh12')
for g in (26, 30, 34, 38):
    t += f'source $SC $1 CHK{g} $V 6 off $DS 0 sync=67 saida_db={g}\n'
for r in range(1, 21):
    ordem = [('F125', 'sync=51'), ('F0', 'sync=67')]
    if r % 2 == 0:
        ordem = ordem[::-1]
    for a, s in ordem:
        t += ('test x$3 = xcurto || ' if r > 1 else '') + f'test -f $1/PARADA.txt || source $S $1 {a}-r{r} $V 6 off $DS 0 {s} saida_db=20\n'
t += 'test -f $1/PARADA.txt && tinfo PARADA "parada na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"\n'
t += 'test -f $1/PARADA.txt && ck integridade_folga "false"\n'
t += TAIL.format(g='gh12')
w(f'{T}/bloq_gh12/teste.sh', t); w(f'{T}/bloq_gh12/apps.txt', APPS); planos['gh12'] = 45 * (20 + OV) + 60

# ======================= GH13: bloqueio16 (P2: H-WFE-07, 4 bracos isolados A-D; decisao do usuario 2026-12-16; MUDANCA SO DE MEDIDA no kernel) =======================
# UMA variavel: o conteudo do laco de espera do nucleo 2. Todos: guarda 0, sync de partida 3->2->3, 48 kHz, bloco 6, G1, sem G2/ctrl/instr, saida_db=20, loopback.
#  A = WFE+SEV atual (histograma ESP_W com atomica LL/SC por volta)   sync=199 (variante 0)
#  B = WFE+SEV enxuto (so CAP_WR/CAP_RD/prazo/WFE; duracao medida por fora) sync=455 (variante 1: bit 8 do sync)
#  C = B + contador de WFEs em REGISTRADOR publicado depois          sync=711 (variante 2: bit 9 do sync)
#  D = polling (controle)                                            sync=67
# (o evento periodico do timer fica DESLIGADO em A-C: bit 7). Ordem: quadrado latino balanceado de Williams (ABDC, BCAD, CDBA, DACB) x 5 = N=20 por braco.
RD3_SH = RD2_SH.split('test x$QU = x1 && write $1/ok_$2.txt qemu')[0]
RD3_SH += """test x$QU = x1 && write $1/ok_$2.txt qemu
test x$QU = x1 && write $1/c_$2.txt qemu
grep -q 'bloco 6 amostras' $1/$2/resultado.txt && grep -q 'adiantamento 0.000 ms' $1/$2/resultado.txt && grep -q 'sincronia sync=3' $1/$2/resultado.txt && write $1/c_$2.txt ok
test -f $1/c_$2.txt || write $1/PARADA.txt $2 config_errada_bloco_guarda_ou_sync
test x$QU = x1 && write $1/w_$2.txt qemu
test x$8 = xsync=67 && grep -q 'modo=3' $1/$2/resultado.txt && write $1/w_$2.txt d
test x$8 = xsync=199 && grep -q 'modo=1 (WFE+SEV) variante=0' $1/$2/resultado.txt && write $1/w_$2.txt a
test x$8 = xsync=455 && grep -q 'modo=1 (WFE+SEV) variante=1' $1/$2/resultado.txt && write $1/w_$2.txt b
test x$8 = xsync=711 && grep -q 'modo=1 (WFE+SEV) variante=2' $1/$2/resultado.txt && write $1/w_$2.txt c
test -f $1/w_$2.txt || write $1/PARADA.txt $2 espera_errada
grep -q 'OK vivo_sem_perdas' $1/$2/resultado.txt && grep -q 'OK vivo_sem_gaps_5ms' $1/$2/resultado.txt && write $1/i_$2.txt audio
grep -q 'perdidos: 0 no retorno direto' $1/$2/resultado.txt && write $1/d_$2.txt h
grep -q 'OK malha_sem_perda_clique' $1/$2/resultado.txt && write $1/d_$2.txt h
test x$G14 = x1 && write $1/d_$2.txt cadeia
test -f $1/i_$2.txt && test -f $1/d_$2.txt && write $1/ok_$2.txt integra
test -f $1/ok_$2.txt || write $1/PARADA.txt $2
"""
w(f'{T}/bloqueio/rd3.sh', RD3_SH)
t = head('gh13', 'bloqueio16 (P2 H-WFE-07: A WFE atual, B laco enxuto, C B+contador em registrador, D polling; guarda 0; loopback; 48 kHz, bloco 6, G1, sem G2; N=20 por braco)', 82, 20 + OV)
t = t.replace('DS=60\n', f'DS={DG}\n')
t = t.replace('S=/testes/bloqueio/r.sh', 'S=/testes/bloqueio/rd3.sh')
t = t.replace('# 3 repeticoes, 60 s por rodada.', '# 20 repeticoes por braco (quadrado latino de Williams), 20 s por rodada. Argumentos INLINE.')
t += CK
t += preflight('gh13')
SYN13 = {'A': 'sync=199', 'B': 'sync=455', 'C': 'sync=711', 'D': 'sync=67'}
WIL = ['ABDC', 'BCAD', 'CDBA', 'DACB']
for r in range(1, 21):
    for a in WIL[(r - 1) % 4]:
        t += f'test -f $1/PARADA.txt || source $S $1 {a}-r{r} $V 6 off $DS 0 {SYN13[a]} saida_db=20\n'
t += 'test -f $1/PARADA.txt && tinfo PARADA "parada na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"\n'
t += 'test -f $1/PARADA.txt && ck integridade_h_wfe_07 "false"\n'
t += TAIL.format(g='gh13')
w(f'{T}/bloq_gh13/teste.sh', t); w(f'{T}/bloq_gh13/apps.txt', APPS); planos['gh13'] = 80 * (20 + OV) + 60

# ======================= GH14: bloqueio17 (cadeia pareada: 40 rodadas CURTAS com cadeia valida; decisao de 2026-12-16 apos a analise do #0306; SO PARAMETRO) =======================
# UMA variavel (a cadeia): TODAS as rodadas com saida_db=38 (2a passagem pela cadeia detectavel), guarda 0 (sync=67), polling, 3->2->3, 48 kHz, bloco 6, G1, sem G2/ctrl/instr.
# Rodadas de 8 s (~36 cliques medidos): o que varia e a FASE DE PARTIDA entre rodadas (~0,5 ms), entao vale mais rodadas que cliques por rodada. Previsao a testar
# (H-PAREAMENTO-TRAVA, docs/ANALISE_0306_GUARDA_E_CADEIA.md): fracao de rodadas TRAVADAS (T1 p50 > 100 ms) ~ 63% (28/44 no #0306); validas dao o acrescimo pareado da cadeia.
DS14 = 8
t = head('gh14', 'bloqueio17 (cadeia pareada: 40 rodadas de 8 s, saida_db=38, guarda 0 sync=67, polling; loopback; 48 kHz, bloco 6, cadeia vazia, G1, sem G2; so parametro)', 42, DS14 + OV)
t = t.replace('DS=60\n', f'DS={DS14}\n')
t = t.replace('S=/testes/bloqueio/r.sh', 'S=/testes/bloqueio/rd2.sh')
t = t.replace('# 3 repeticoes, 60 s por rodada.', '# 40 rodadas de 8 s, todas saida_db=38 guarda 0 (sync=67). Argumentos INLINE.')
t += CK
t += 'G14=1\n'
t += preflight('gh14')
for r in range(1, 41):
    t += f'test -f $1/PARADA.txt || source $S $1 CAD-r{r} $V 6 off $DS 0 sync=67 saida_db=38\n'
t += 'test -f $1/PARADA.txt && tinfo PARADA "parada na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"\n'
t += 'test -f $1/PARADA.txt && ck integridade_cadeia "false"\n'
t += TAIL.format(g='gh14')
w(f'{T}/bloq_gh14/teste.sh', t); w(f'{T}/bloq_gh14/apps.txt', APPS); planos['gh14'] = 40 * (DS14 + OV) + 60


# ======================= GH15: bloqueio19 (ETAPA 1 da integracao do WFE no rig; decisao de 2026-12-16 apos o #0312/bloq_wfe1; UMA variavel: a espera do nucleo 2) =======================
# A = polling (sync=67, a base do #0310/#0311); W = WFE SO NO NUCLEO 2 (sync=711: modo 1 WFE+SEV, variante 2 = laco enxuto SEM LL/SC/fetch_add/histograma entre dois wfe, contador de WFEs em REGISTRADOR
# publicado depois do laco, SEM evento periodico do timer (bit 7), prazo de 50 us so conferido DEPOIS de uma acordada) com o nucleo 3 em polling sincronizado como hoje (sem WFE no nucleo 3).
# Todo o resto igual: guarda 0, sync de partida 3->2->3, 48 kHz, bloco 6, cadeia vazia, G1, sem G2, saida_db=38 (a cadeia do #0310), loopback, rodadas de 8 s, registro por clique do 9d46e90 nos DOIS bracos
# (so medida). Ordem intercalada AB,BA,AB,... (rep impar A depois W; par W depois A). N=30 por braco. O rig registra em `vivo_espera` (modo, variante, chamadas, wfes, tempo em espera, por prazo) se o WFE dormiu.
DS15 = 8
REPS15 = 30
t = head('gh15', 'bloqueio19 (etapa 1 do WFE: A polling sync=67 x W WFE so no nucleo 2 sync=711 (sem LL/SC, sem evento do timer); cadeia saida_db=38, guarda 0, 8 s, N=30 por braco; loopback; 48 kHz, bloco 6, cadeia vazia, G1, sem G2; so a espera do nucleo 2)', 2 + 2 * REPS15, DS15 + OV)
t = t.replace('DS=60\n', f'DS={DS15}\n')
t = t.replace('S=/testes/bloqueio/r.sh', 'S=/testes/bloqueio/rd3.sh')
t = t.replace('# 3 repeticoes, 60 s por rodada.', f'# {REPS15} repeticoes por braco (AB, BA alternando), {DS15} s por rodada. Argumentos INLINE.')
t += CK
t += 'G14=1\n'
t += preflight('gh15')
for r in range(1, REPS15 + 1):
    ordem = [('A', 'sync=67'), ('W', 'sync=711')]
    if r % 2 == 0:
        ordem.reverse()
    for a, sy in ordem:
        t += f'test -f $1/PARADA.txt || source $S $1 {a}-r{r} $V 6 off $DS 0 {sy} saida_db=38\n'
t += 'test -f $1/PARADA.txt && tinfo PARADA "parada na rodada $(cat $1/PARADA.txt): registrado e PARADO; guarda NAO aumentada"\n'
t += 'test -f $1/PARADA.txt && ck integridade_wfe_nucleo2 "false"\n'
t += TAIL.format(g='gh15')
w(f'{T}/bloq_gh15/teste.sh', t); w(f'{T}/bloq_gh15/apps.txt', APPS); planos['gh15'] = 2 * REPS15 * (DS15 + OV) + 60

# ---- r.sh e pacotes
w(f'{T}/bloqueio/r.sh', R_SH)
# rm.sh = r.sh + loopback (`malha`, ganho de medida de 20 dB que compensa o volume -20 dB do v0) + as linhas da sincronia e da malha
RM_SH = R_SH.replace('/testes/bloqueio/r.sh', '/testes/bloqueio/rm.sh').replace(' $E1 $E2 $GN\n', ' $E1 $E2 $GN malha saida_db=38\n')
assert RM_SH != R_SH
RM_SH += '''test x$QU = x1 || tinfo $2-sincronia "$(grep vivo_sincronia $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-espera "$(grep vivo_espera $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-malha-tabela "$(grep malha_tabela $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-malha-direto "$(grep malha_direto $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-malha-cadeia "$(grep malha_cadeia $1/$2/resultado.txt)"
test x$QU = x1 || tinfo $2-malha-cliques "$(grep 'malha_cliques\\|malha_sem_perda_clique' $1/$2/resultado.txt)"
'''
w(f'{T}/bloqueio/rm.sh', RM_SH)
BASE = '''lops-rig 1
name "{nome}"
sample_rate 48000
block 64
{thr}
# Plano de medida dos bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md). {desc} O bloco vem do argumento block= do `rig vivo`. Modelo e IR vem do cartao
# (/rig/models/mesa.nbn e a IR local), copiados pelo teste.sh do G3 (fora do git).
'''
NAMIR = '  plugin com.leanos.nam model=models/mesa.nbn size=1\n  plugin com.leanos.ir ir=ir/ir.nbi mode=0 level=0\n'
w(f'{T}/bloqueio/pk/v0/rig.txt', BASE.format(nome='bloqueio v0 passa-direto', thr='', desc='Passa-direto: so ganho, EQ a 0 dB e volume -20 dB.') +
  'board "v0"\n  in_gain 0\n  eq peak 1000 0 1.0\n  volume -20\nend\n')
for k, thr in (('n1', 0), ('n2', 0), ('n2t', 1), ('n4', 0), ('n4t', 1)):
    nc = int(k[1])
    body = ('  ramo\n').join([NAMIR] * nc)
    w(f'{T}/bloqueio/pk/{k}/rig.txt', BASE.format(nome=f'bloqueio {k}', thr='threads 2' if thr else '', desc=f'{nc} cadeia(s) NAM+IR' + (' em ramos paralelos (`ramo`)' if nc > 1 else '') + (', fork-join `threads 2`.' if thr else ', `threads 1`.')) +
      f'board "{k}"\n' + body + 'end\n')

# ---- planos
LIM = 4
def linha(g, extra, tmin):
    return f'bloq_{g} {extra} limite={int(tmin * LIM)}'.replace('  ', ' ')
b1 = [('g4', 'ab', planos['g4']), ('g0', 'ab', planos['g0']), ('g5', 'ab', planos['g5']), ('g1', 'ab', planos['g1']), ('g2', 'ab', planos['g2'])]
b2 = [('gh1', 'ab', planos['gh1']), ('g3', 'ba', planos['g3']), ('g7', 'ba', planos['g7']), ('g6', 'ba', planos['g6'])]
b5 = [('gh2', 'ab', planos['gh2']), ('gh2b', 'ab', planos['gh2b'])]
b6 = [('gh3', 'ab', planos['gh3']), ('gh3b', 'ab', planos['gh3b'])]
b7 = [('gh4', 'ab', planos['gh4']), ('gh4b', 'ab', planos['gh4b'])]
b8 = [('gh5', 'ab', planos['gh5']), ('gh5b', 'ab', planos['gh5b'])]
b9 = [('gh6', 'ab', planos['gh6'])]
b10 = [('gh7', 'ab', planos['gh7'])]
b11 = [('gh8', 'ab', planos['gh8'])]
b12 = [('gh9', 'ab', planos['gh9'])]
b13 = [('gh10', 'ab', planos['gh10'])]
b14 = [('gh11', 'ab', planos['gh11'])]
b15 = [('gh12', 'ab', planos['gh12'])]
b16 = [('gh13', 'ab', planos['gh13'])]
b17 = [('gh14', 'ab', planos['gh14'])]
b19 = [('gh15', 'ab', planos['gh15'])]
b3 = [('ga1', 'ab', planos['ga1']), ('ga5', 'ab', planos['ga5'])]
b4 = [('gb0', 'ab', planos['gb0']), ('gb1', 'ab', planos['gb1']), ('gb2', 'ab', planos['gb2']), ('gb3', 'ab', planos['gb3'])]
for nome, lst, titulo in (('bloqueio19', b19, 'bloqueio19 (etapa 1 do WFE no rig: A polling x W WFE so no nucleo 2 sem LL/SC e sem evento do timer; cadeia saida_db=38, guarda 0, N=30 por braco; kernel/rig do 9d46e90 com registro por clique; so a espera do nucleo 2)'), ('bloqueio17', b17, 'bloqueio17 (cadeia pareada: 40 rodadas de 8 s, saida_db=38, guarda 0, polling; loopback; so parametro; kernel/rig do #0306)'), ('bloqueio5', b5, 'boot 5 (GH2: A padrao/livre, B ordem=lat_antes/livre, C padrao/guarda; N=20 cada; kernel PADRAO com a correcao leaving[core])'), ('bloqueio6', b6, 'boot 6 (GH3: A padrao/livre, D ordem=lat_antes+fora3, E padrao+fora3; N=20 cada; kernel PADRAO)'), ('bloqueio7', b7, 'pacote G2 (kernel PADRAO, so o rig): A antes x R recupera=1, N=20 cada'), ('bloqueio8', b8, 'pacote G1 (kernel da branch claude/g1-isolamento): A so G1 x R G1+G2, N=20 cada'), ('bloqueio9', b9, 'validacao integrada G1+G2 (kernel da branch G1): so apos o veredito do #0288; N=20 rodadas de 60 s'), ('bloqueio10', b10, 'P0 (nivel de partida e residuos; kernel da branch G1, recupera=1; L livre x G guarda, N=20 rodadas de 20 s por braco)'), ('bloqueio11', b11, 'P0 bloqueio11 (marcos de kernel da partida; H-S1 por intervencao: C controle x E partida=espera; kernel da branch G1 com marcos, recupera=1; N=20 rodadas de 20 s por braco)'), ('bloqueio12', b12, 'bloqueio12 (validacao FISICA da sincronia nucleo 3<->2 com loopback: C controle x E espera x H sincronia (polling) x HW WFE+SEV x HL LDAXR+WFE; kernel da branch claude/sincronia-3-2; N=20 por braco; pre-verificacao do loopback antes e depois + rig ping)'), ('bloqueio16', b16, 'bloqueio16 (P2 H-WFE-07: A WFE atual, B laco enxuto, C B+contador em registrador, D polling; guarda 0; N=20 por braco; kernel/rig da branch claude/sincronia-3-2 com a variante de laco so de medida)'), ('bloqueio15', b15, 'bloqueio15 (P1 CHK da cadeia saida_db=38 + P6 A/B de folga 125 us x 0, polling nos dois; loopback; N=20 por braco; kernel da branch claude/sincronia-3-2)'), ('bloqueio14', b14, 'bloqueio14 (A/B minimo: polling H x SEV+WFE HW, GUARDA ZERO, mesma sincronia; loopback; N=20 por braco; kernel da branch claude/sincronia-3-2)'), ('bloqueio13', b13, 'bloqueio13 (cadeia medida saida_db=38 + carimbo da 1a leitura em todos os bracos + cliques CSV + guarda 1000/500/250/125 us; E, H, HW, HL, C(4); loopback; kernel da branch claude/sincronia-3-2; N=20 por braco, HL 10)'), ('bloqueio3', b3, 'FASE 2, boot 3 (kernel PADRAO; variantes so do rig: K1 aquecido, DSP aquecido)'), ('bloqueio4', b4, 'FASE 2, boot 4 (kernel EXPERIMENTAL exp_ablacao: K1, q_probe off, fila SPSC, melhor caso)'), ('bloqueio', b1, 'boot 1 (G4 primeiro: 1a escrita do boot; G0, G5, G1, G2), ordem ab'), ('bloqueio2', b2, 'boot 2 (G3, G7 e G6), ordem ba (invertida)')):
    s = f'# Plano {nome} (docs/PLANO_MEDIDA_BLOQUEIO.md, aprovado 2026-12-14): {titulo}. Quantum pos3 (usb0 p2), pos1 vazia. Vira /testes/lista.txt (< 1024 B).\n'
    s += '# Limite por linha = 4 x a duracao esperada (rodadas x (segundos + abertura)). Cada rodada tem pasta propria em /dados/testes/bloq_gN/<id>/.\n'
    s += '# NAO montado ate a gestora liberar (sd-stage -Plano ' + nome + '); o usuario grava e roda.\nsemente limite=60\n'
    tot = 0
    for g, ex, tm in lst:
        s += linha(g, ex, tm) + '\n'
        tot += tm
    s += f'# duracao esperada do boot: {tot // 60} min ({tot} s)\n'
    w(f'{P}/{nome}.txt', s)
    print(nome, 'tamanho', len(s.encode()), 'B; esperado', tot // 60, 'min')
w(f'{P}/bloqueio4.features.txt', '# kernel EXPERIMENTAL deste plano (sd-stage -Plano bloqueio4 passa ao build.ps1 -Features): variantes de ablacao do plano de bloqueios\nexp_ablacao\n')
print({g: round(v / 60, 1) for g, v in planos.items()})
