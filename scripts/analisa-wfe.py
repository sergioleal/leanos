#!/usr/bin/env python3
"""Tabula a colheita do bloq_wfe1 (microbenchmark do WFE isolado, docs/PLANO_WFE_ISOLADO.md): le <pasta>/r<rep><braco><M>.<us>.txt, s<rep><braco>.txt (sem sinal),
irq<braco>.txt e pmu*.txt e imprime (1) sem sinalizacao, (2) publicacao->consumo por braco x medicao x intervalo (mediana entre repeticoes e min-max), (3) perdas/coalescencia/
resgate, (4) M1 - M0 (custo da medida). So leitura. Uso: analisa-wfe.py <pasta_da_colheita>"""
import sys, os, re, statistics as st, collections
D = sys.argv[1]
def rd(p): return open(os.path.join(D, p), encoding='utf-8', errors='replace').read()
def num(pat, t, g=1, f=int):
    m = re.search(pat, t); return f(m.group(g).replace(',', '.')) if m else None
files = sorted(os.listdir(D))
print('== sem sinalizacao (10 s, encerramento por 1 SEV externo; esperado se dorme: WFE <= 100)')
for f in files:
    if re.fullmatch(r's\d[A-E]\.txt|irq[A-E]\.txt', f):
        t = rd(f); print(f"{f:10s} WFE total {num(r'wfe: total=(\d+)', t)}  por_s {num(r'por_s=(\d+)', t)}  em_wfe_us {num(r'em_wfe_us (\d+)', t)} de {num(r'total_us (\d+)', t)}  ativo_x10% {num(r'ativo_pct_x10 (\d+)', t)}  faixas {re.search(r'faixas.*?=(\[.*?\])', t).group(1) if re.search(r'faixas.*?=(\[.*?\])', t) else ''}")
tab = collections.defaultdict(list)
for f in files:
    m = re.fullmatch(r'r(\d)([A-E])([01])\.(\d+)\.txt', f)
    if not m: continue
    t = rd(f); rep, arm, meas, us = m.groups()
    p = re.search(r'publicacao_ate_consumo_ns: min (\d+) p50 (\d+) p99 (\d+) p99,9 (\d+) max (\d+) media (\d+) \(N=(\d+)\)', t)
    if not p: tab[(arm, meas, int(us))].append(None); continue
    row = dict(zip('min p50 p99 p999 max media n'.split(), map(int, p.groups())))
    row['perd'] = num(r'perdas_de_notificacao\(.*?\)=(\d+)', t) or 0; row['coal'] = num(r'coalescidos=(\d+)', t) or 0; row['resg'] = num(r'resgate_sev=(\d+)', t) or 0
    row['wfe_s'] = num(r'wfe: total.*? por_s=(\d+)', t) or num(r'por_s=(\d+)', t); row['wfe_ev'] = num(r'wfe_por_evento_x100=(\d+)', t)
    tab[(arm, meas, int(us))].append(row)
print('\n== publicacao -> consumo (ns), mediana entre repeticoes [min-max] de cada estatistica; N = eventos por rodada; R = repeticoes validas')
print('braco med intervalo_us   R    p50 [min-max]        p99 [min-max]        p99,9        max   perdas coalesc resgate  wfe/s  wfe/evento')
for k in sorted(tab, key=lambda k: (k[2], k[0], k[1])):
    rs = [r for r in tab[k] if r]
    if not rs: print(k, 'sem dados'); continue
    g = lambda c: [r[c] for r in rs]
    f = lambda c: f"{st.median(g(c)):>9.0f} [{min(g(c))}-{max(g(c))}]"
    print(f"{k[0]:>5} M{k[1]} {k[2]:>10} {len(rs):>3}  {f('p50'):>24} {f('p99'):>24} {st.median(g('p999')):>9.0f} {max(g('max')):>9} {sum(g('perd')):>7} {sum(g('coal')):>7} {sum(g('resg')):>7} {st.median([x or 0 for x in g('wfe_s')]):>7.0f} {st.median([x or 0 for x in g('wfe_ev')])/100:>6.2f}")
print('\n== custo da medida: M1 - M0 do p50 e do p99 (ns), por braco e intervalo (mediana entre repeticoes)')
for arm in 'ABCE':
    for us in sorted({k[2] for k in tab}):
        a = [r for r in tab.get((arm, '0', us), []) if r]; b = [r for r in tab.get((arm, '1', us), []) if r]
        if a and b: print(f"{arm} {us:>7} us: p50 {st.median(x['p50'] for x in b) - st.median(x['p50'] for x in a):+.0f}  p99 {st.median(x['p99'] for x in b) - st.median(x['p99'] for x in a):+.0f}")
for f in files:
    if f.startswith('pmu'): print('\n' + f + ':', [l for l in rd(f).splitlines() if 'pmu' in l])
