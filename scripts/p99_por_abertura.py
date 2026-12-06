# p99 POR ABERTURA (unidade de replica = abertura) a partir dos cliques brutos do autoconf.
# Uso: python -I abertura.py <rotulo> <pasta autoconf/real> [<rotulo> <pasta> ...]
# Por medida "confirma ... abertura k" e "validacao 3: abertura reservada k": junta os passos sem aquecimento (cliques_*.txt,
# coluna 2 = cadeia em us), calcula N, p50, p99 (posto mais proximo: ceil(n*p), igual ao rig/autoconf), max e o patamar (125 us).
import sys, os, csv, math, glob

def pct(v, p):
    if not v:
        return None
    s = sorted(v)
    k = max(1, math.ceil(len(s) * p))
    return s[k - 1]

def le_cliques(d, p50_csv=None):
    # p50_csv: p50 por passo do cenarios.csv (na ordem); confere cada arquivo contra ele (colheita misturada = ERRO)
    out, k = [], 0
    for f in sorted(glob.glob(os.path.join(d, 'cliques_*.txt'))):
        with open(f, encoding='utf-8', errors='replace') as h:
            cab = h.readline()
            if 'aquecimento' in cab:
                continue
            v = []
            for l in h:
                c = l.strip().split(',')
                if len(c) >= 2 and c[1].lstrip('-').isdigit():
                    v.append(int(c[1]))
            if p50_csv is not None:
                esp = p50_csv[k] if k < len(p50_csv) else None
                if esp is None or pct(v, 0.5) != esp:
                    CONF.append('%s: p50 %s no arquivo, %s no cenarios.csv' % (f, pct(v, 0.5), esp))
            k += 1
            out += v
    return out

CONF = []

args = sys.argv[1:]
print('| taxa/pacote | config | abertura | carga (us/mf) | N cliques | p50 (us) | p99 (us) | max (us) | patamar do p99 (us) |')
print('|---|---|---|---|---|---|---|---|---|')
resumo = []
for i in range(0, len(args), 2):
    rot, d = args[i], args[i + 1]
    rot_med, p50s = {}, {}
    with open(os.path.join(d, 'cenarios.csv'), encoding='utf-8', errors='replace') as h:
        for r in csv.DictReader(h):
            rot_med.setdefault(int(r['medida']), (r['candidato'], r['rotulo'], r['carga_us_mf']))
            p50s.setdefault(int(r['medida']), []).append(int(r['cadeia_p50_us']) if r['cadeia_p50_us'].lstrip('-').isdigit() else None)
    grupos = {}
    for m, (cand, rotulo, carga) in sorted(rot_med.items()):
        if 'abertura' not in rotulo:
            continue
        v = le_cliques(os.path.join(d, 'm%02d' % m), p50s.get(m, []))
        conf = 'confirma' if rotulo.startswith('confirma') else 'reservada'
        nome = rotulo.split(' abertura')[0].replace('confirma ', '').replace('validacao 3: ', '')
        ab = rotulo.split('abertura')[-1].strip()
        p99 = pct(v, 0.99)
        print('| %s | %s | %s %s | %s | %d | %s | %s | %s | %s |' % (rot, nome if conf == 'confirma' else cand + ' (reservada)', conf, ab, carga, len(v),
              pct(v, 0.5), p99, max(v) if v else 'N/A', (p99 + 62) // 125 * 125 if p99 else 'N/A'))
        grupos.setdefault((cand, conf), []).append((p99, v))
    for (cand, conf), L in grupos.items():
        p99s = [x[0] for x in L if x[0] is not None]
        todos = [c for x in L for c in x[1]]
        resumo.append('%s %s %s: %d aberturas; p99 por abertura min..mediana..max %s..%s..%s us; p99 agrupado %s us (N=%d)' % (
            rot, cand, conf, len(L), min(p99s), sorted(p99s)[len(p99s) // 2], max(p99s), pct(todos, 0.99), len(todos)))
print()
for l in resumo:
    print('- ' + l)
print()
print('conferencia arquivo x cenarios.csv (p50 por passo): ' + ('OK em todos os passos' if not CONF else '%d DIVERGENCIAS' % len(CONF)))
for l in CONF:
    print('  ERRO ' + l)
