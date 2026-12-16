#!/usr/bin/env python3
"""Teste do plano de bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md): confere os arquivos gerados por gen-bloqueio.py, sem Pi nem QEMU.
Uso: python scripts/check-bloqueio.py   (sai com 1 e lista os problemas)."""
import os, re, sys, collections
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
T = os.path.join(root, 'sdcard', 'files', 'testes'); P = os.path.join(root, 'sdcard', 'planos')
bad = []
def need(c, msg):
    if not c: bad.append(msg)

for nome, grupos in (('bloqueio', ['g4', 'g0', 'g5', 'g1', 'g2']), ('bloqueio2', ['gh1', 'g3', 'g7', 'g6']), ('bloqueio5', ['gh2', 'gh2b']), ('bloqueio6', ['gh3', 'gh3b']), ('bloqueio7', ['gh4', 'gh4b']), ('bloqueio8', ['gh5', 'gh5b']), ('bloqueio9', ['gh6']), ('bloqueio10', ['gh7']), ('bloqueio11', ['gh8']), ('bloqueio12', ['gh9']), ('bloqueio13', ['gh10']), ('bloqueio14', ['gh11']), ('bloqueio15', ['gh12']), ('bloqueio16', ['gh13']), ('bloqueio17', ['gh14']), ('bloqueio3', ['ga1', 'ga5']), ('bloqueio4', ['gb0', 'gb1', 'gb2', 'gb3'])):
    txt = open(f'{P}/{nome}.txt', encoding='utf-8').read()
    need(len(txt.encode()) < 1024, f'{nome}.txt: {len(txt.encode())} B (>= 1024: o eachline nao roda)')
    linhas = [l for l in txt.splitlines() if l and not l.startswith('#')]
    need(all(len(l.split()) >= 3 for l in linhas[1:]), f'{nome}: toda linha leva ab|ba (para curto ser o $3)')
    need([l.split()[0] for l in linhas] == ['semente'] + [f'bloq_{g}' for g in grupos], f'{nome}: ordem das sessoes {[l.split()[0] for l in linhas]}')
    need(not any(g in linhas[0] for g in grupos), 'semente')
    for l in linhas[1:]:
        m = re.search(r'limite=(\d+)', l)
        need(m is not None, f'{nome}: {l} sem limite=')
        g = l.split()[0]; gg = g[5:]
        sh = open(f'{T}/{g}/teste.sh', encoding='utf-8').read()
        ps = int(re.search(r'^#passos (\d+)', sh, re.M).group(1)); pss = int(re.search(r'^#passo_s (\d+)', sh, re.M).group(1))
        need(m and int(m.group(1)) >= 4 * ps * pss * 0.5, f'{l}: limite abaixo de 4x o esperado')   # esperado = passos x passo_s (as reps ab/ba contam 1x)
        # cada id de rodada aparece exatamente 2 vezes (ordem ab e ordem ba) e as duas linhas sao complementares
        ids = collections.Counter(re.findall(r'source \$S \$1 (\S+) ', sh))
        need(ids and all(c == (1 if gg in ('gh9', 'gh10', 'gh11', 'gh12', 'gh13', 'gh14') else 2) for c in ids.values()) or gg in ('g4', 'g5', 'ga1', 'gb0'), f'{g}: id de rodada repetido ou ausente nos dois ramos: {[i for i, c in ids.items() if c != 2][:3]}')
        need(sh.startswith('# bloq_') and 'tstart' in sh and sh.rstrip().endswith('exit 0') and f'tend {g} $1/resultado.txt' in sh, f'{g}: cabecalho/tend')
        need(len(set(re.findall(r'^#passos', sh, re.M))) == 1, f'{g}: #passos')
        need(len(sh.encode()) <= 11000, f'{g}: {len(sh.encode())} B (SCRIPT_MAX do sh = 12288 B)')
        for ln in sh.splitlines():
            need(len(ln) < 250, f'{g}: linha longa ({len(ln)}): {ln[:60]}')
        # pasta propria: nenhum id repete entre sessoes (cada sessao ja tem a sua pasta em /dados/testes/bloq_gN)
        if gg in ('g0', 'g1', 'g2', 'g3', 'g6', 'g7', 'ga5', 'gb1', 'gb2', 'gb3'):
            ab = re.findall(r'xba \|\| source \$S \$1 (\S+)', sh)
            ba = re.findall(r'xba && source \$S \$1 (\S+)', sh)
            need(sorted(ab) == sorted(ba) and len(ab) == len(set(ab)) and len(ab) > 0, f'{g}: ab e ba nao tem as mesmas rodadas')
            # ordem alterna por repeticao: a rodada r1 e r2 do 1o id comecam em pontas opostas
            if gg in ('g0', 'g3'):
                r1 = [i for i in ab if i.endswith('-r1')]; r2 = [i for i in ab if i.endswith('-r2')]
                need([i[:-3] for i in r1] == [i[:-3] for i in reversed(r2)], f'{g}: ordem nao alterna na rep 2')
            need(len(re.findall(r'-r\d', ' '.join(ab))) == len(ab), f'{g}: id sem repeticao')
for f in ('r.sh',):
    need(os.path.exists(f'{T}/bloqueio/{f}'), f'falta {f}')
r = open(f'{T}/bloqueio/r.sh', encoding='utf-8').read()
for k in ('instr=$I', 'vivo_efetivo_decorrido', 'vivo_picos', 'vivo_escrita_espera', 'vivo_instr', 'pasta_nova_', 'vivo_custo_dist', 'vivo_syscalls_dist', 'vivo_nucleo_por_s', 'vivo_partida', 'vivo_eventos', 'vivo_init_instantes', 'vivo_marcos_kernel', 'vivo_sequencia', 'vivo_assimetria', 'vivo_trava_pcm', 'vivo_prontidao', 'vivo_evolucao', 'vivo_primeira_escrita', 'vivo_ctrl', 'vivo_travou', 'ctrl=$5'):
    need(k in r, f'r.sh sem {k}')
g4 = open(f'{T}/bloq_g4/teste.sh', encoding='utf-8').read()
need(g4.index('primeira-b6') < g4.index('rig taxa'), 'g4: a 1a escrita do boot tem que ser a 1a rodada (antes de qualquer rig taxa)')
# fase 2: instr=0 so nas condicoes T0 (a linha tem que levar o 0, nao o padrao), kexp so no plano do kernel experimental, features do plano 4
t = open(f'{T}/bloq_gb3/teste.sh', encoding='utf-8').read()
need(re.search(r'T0-v0-b6-r1 \$V 6 off \$DS 0 kexp=3 aquece=1', t) is not None, 'gb3: T0 sem instr=0')
need(open(f'{P}/bloqueio4.features.txt').read().split()[-1] == 'exp_ablacao', 'bloqueio4.features.txt')
need(not os.path.exists(f'{P}/bloqueio.features.txt') and not os.path.exists(f'{P}/bloqueio3.features.txt'), 'features so no plano 4 (kernel padrao nos demais)')
for g in ('g0', 'g1', 'g2', 'g3', 'g4', 'g5', 'g6', 'g7', 'ga1', 'ga5', 'gb0'):
    need('kexp=' not in open(f'{T}/bloq_{g}/teste.sh', encoding='utf-8').read(), f'{g}: kexp fora do plano do kernel experimental')
print('\n'.join(bad) if bad else 'check-bloqueio: ok')
sys.exit(1 if bad else 0)
