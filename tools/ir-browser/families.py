"""Famílias de IRs: o mesmo conjunto em taxas/bits diferentes (heurística barata, sem ler áudio).

Chave = pacote + caminho normalizado (sem pastas de taxa/bits/ms, sem .zip, '-'/'_' viram espaço)
+ cluster de duração (|diferença| <= 1 ms). Só considera os conteúdos únicos (dup_of < 0);
as duplicatas herdam a família do original.
"""
import re

RATE = re.compile(r'^\d+([.,]\d+)?\s*(k\s*hz|k)?([\s_-]*\d+\s*-?\s*bit(\s*float)?)?$')
RATE2 = re.compile(r'^(\d+([.,]\d+)?\s*k\s*hz)[\s_-]*(\d+\s*-?\s*bit)?$')
MS = re.compile(r'^\d+\s*ms$')
INL = re.compile(r'\b(44[.,]1|48|88[.,]2|96|176[.,]4|192)\s*-?\s*k\s*hz\b|\b(16|24|32)\s*-?\s*bit\b')


def norm_path(rel):
    comps = rel.replace('!/', '/').split('/')
    out = []
    for i, c in enumerate(comps):
        c = c.lower()
        if i == len(comps) - 1:
            c = re.sub(r'\.(wav|wave|aif|aiff|aifc|flac|bwf)$', '', c)
        c = re.sub(r'\.zip$', '', c)
        c = INL.sub(' ', c)
        c = re.sub(r'[-_]+', ' ', c)
        c = re.sub(r'\s+', ' ', c).strip()
        if not c or RATE.match(c) or RATE2.match(c) or MS.match(c):
            continue
        if out and out[-1] == c:
            continue
        out.append(c)
    return '/'.join(out)


def assign(items):
    """Preenche r['fam'] (id do 1º membro) em todos os itens."""
    groups = {}
    for r in items:
        if r['dup_of'] < 0:
            groups.setdefault(r['pkg'] + '|' + norm_path(r['rel']), []).append(r)
    for rs in groups.values():
        rs.sort(key=lambda r: r['ms'])
        cur = [rs[0]]
        clusters = []
        for r in rs[1:]:
            if r['ms'] - cur[-1]['ms'] <= 1.0: cur.append(r)
            else: clusters.append(cur); cur = [r]
        clusters.append(cur)
        for cl in clusters:
            fid = min(r['id'] for r in cl)
            for r in cl: r['fam'] = fid
    by = {r['id']: r for r in items}
    for r in items:
        if r['dup_of'] >= 0: r['fam'] = by[r['dup_of']]['fam']
