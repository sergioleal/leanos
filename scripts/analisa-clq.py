#!/usr/bin/env python3
"""Le o log por clique (linhas mk/clq anexadas ao cliques.csv pelo kernel; #0311) de <pasta>/<grupo>/<rodada>/cliques.csv e, por rodada,
mostra os 8 primeiros cliques e prova (ou refuta) o pareamento errado: para cada clique com deteccao > 100 ms depois da marca dele, procura a
marca j cujo t0 fica 1..5 ms antes da deteccao (o retorno e da marca j, nao da marca do clique). So leitura.
Uso: analisa-clq.py <pasta_da_colheita> [grupo=bloq_gh14] [prefixo=CAD-r]"""
import sys, os, re, csv, io
D = sys.argv[1]; G = os.path.join(D, sys.argv[2] if len(sys.argv) > 2 else 'bloq_gh14'); P = sys.argv[3] if len(sys.argv) > 3 else 'CAD-r'
def tabela(txt, pre):
    ls = [l for l in txt.splitlines() if l.startswith(pre + ',')]
    if not ls: return []
    h = next(l for l in txt.splitlines() if l.startswith(pre + ',') and not l.split(',')[1].lstrip('-').isdigit()).split(',')
    return [dict(zip(h, map(lambda x: int(x) if x.lstrip('-').isdigit() else x, l.split(',')))) for l in ls if l.split(',')[1].lstrip('-').isdigit()]
tot = dict(rod=0, trav=0, prova=0, nprova=0, drpk=0, idpk=0, pre=0, sobre=0, vel=0)
for r in sorted([x for x in os.listdir(G) if re.fullmatch(re.escape(P) + r'\d+', x)], key=lambda s: int(s[len(P):])):
    t = open(os.path.join(G, r, 'cliques.csv'), encoding='utf-8', errors='replace').read()
    mk = tabela(t, 'mk'); cl = tabela(t, 'clq')
    if not cl: print(r, 'SEM log por clique'); continue
    tot['rod'] += 1
    m = re.search(r'descartadas_marca_velha=(\d+)', t); tot['vel'] += int(m.group(1)) if m else 0
    tot['sobre'] += sum(x['sobrescreveu_pendente'] for x in mk)
    tr = [c for c in cl if c['det_dt_us'] > 100000]
    trav = len(tr) > 0; tot['trav'] += trav
    print(f"== {r}: {len(cl)} cliques, {len(mk)} marcas, {len(tr)} com det>100 ms, marcas sobrescritas {sum(x['sobrescreveu_pendente'] for x in mk)}")
    for c in cl[:8]:
        print(f"  k={c['k']} m->det {c['det_dt_us']} us dreno {c['dreno_quadros']}q pico {c['dreno_pico']} ocioso_pico {c['ocioso_pico']} (voltas {c['ocioso_voltas']}) pre_t0 {c['pre_t0']} why {c['why']} marcas_ate_aqui {c['marcas_ate_aqui']}")
    for c in tr:
        j = [x for x in mk if 1000 <= c['det_us'] - x['t0_us'] <= 5000]
        if j: tot['prova'] += 1; print(f"  PAREADO k={c['k']}: deteccao {c['det_us']} e {c['det_us']-j[0]['t0_us']} us depois da marca i={j[0]['i']} (t0 {j[0]['t0_us']}), nao da marca do clique (t0 {c['marca_us']}); marcas entre as duas: {j[0]['i'] - next((x['i'] for x in mk if x['t0_us'] == c['marca_us']), -1)}")
        else: tot['nprova'] += 1; print(f"  SEM marca casada k={c['k']} det {c['det_us']} (marca {c['marca_us']})")
    tot['drpk'] += sum(1 for c in cl if c['dreno_pico'] > 60000); tot['idpk'] += sum(1 for c in cl if c['ocioso_pico'] > 0); tot['pre'] += sum(1 for c in cl if c['pre_t0'] > 0)
print('TOTAL', tot, '(prova = cliques com det>100 ms cuja deteccao cai 1..5 ms depois de OUTRA marca; drpk = cliques cujo dreno descartou pico acima do limiar; idpk = pico ocioso descartado; pre = quadros acima do limiar antes de t0)')
