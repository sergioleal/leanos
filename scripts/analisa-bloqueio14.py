#!/usr/bin/env python3
# Analise da colheita do plano `bloqueio14` (grupo bq_gh11): A/B minimo polling (H0, sync=67) x SEV+WFE (HW0, sync=199), guarda 0, 3->2->3.
# Uso:  python scripts/analisa-bloqueio14.py out/testes/<data>/bloq_gh11 [-o saida.md]
# So le os resultado.txt de cada rodada (H0-rN / HW0-rN). Nao escolhe vencedor: imprime uma tabela por criterio (integridade, determinismo,
# latencia, simplicidade/custo) e deixa a conclusao para quem le; as comparacoes entre bracos usam as MEDIANAS POR RODADA (N rodadas x
# N rodadas), com intervalo bootstrap da diferenca de medianas e teste de Mann-Whitney (permutacao exata ate N=20 vs 20 por Monte Carlo
# de 20000 sorteios, semente fixa). Interpretacao = hipotese; numero = dado.
import os, re, sys, random, statistics as st

def num(s):
    return float(s.replace('.', '').replace(',', '.')) if re.fullmatch(r'[\d.]+,\d+', s) else float(s.replace('.', '')) if re.fullmatch(r'\d{1,3}(\.\d{3})+', s) else float(s)

def pega(txt, rx, g=1, default=None):
    m = re.search(rx, txt)
    return (m.group(g) if m.groups() else m.group(0)) if m else default

def rodada(pasta):
    f = os.path.join(pasta, 'resultado.txt')
    if not os.path.isfile(f):
        return None
    t = open(f, encoding='utf-8', errors='replace').read()
    r = {}
    md = pega(t, r'malha_direto:.*')
    if md:
        for k, rx in [('n', r' n (\d+)'), ('min', r' min (\d+)'), ('p50', r' p50 (\d+)'), ('p99', r' p99 (\d+)'), ('p999', r'p99,9 (\d+)'), ('max', r' max (\d+) us'),
                      ('jit_pior', r'pior (\d+) us'), ('jit_med', r'mediana (\d+) us'), ('trans', r'transicoes_entre_patamares: (\d+)')]:
            v = pega(md, rx)
            r[k] = float(v) if v is not None else None
    # nivel (anel+pcm medios, us) em ~100 ms / ~500 ms e na ultima janela: linha vivo_partida
    for k, rx in [('nivel100', r'~100 ms (\d+)'), ('nivel500', r'~500 ms (\d+)'), ('nivel_ult', r'ultima janela (\d+)')]:
        v = pega(t, rx)
        r[k] = float(v) if v is not None else None
    r['gap'] = float(pega(t, r'vivo_gap_audio: maior intervalo (\d+) us', 1, 'nan'))
    r['gaps5'] = int(pega(t, r'acima de 5 ms: (\d+)', 1, '-1'))
    r['perdas_ok'] = 'OK vivo_sem_perdas' in t
    r['gaps_ok'] = 'OK vivo_sem_gaps_5ms' in t
    r['direto_ok'] = 'perdidos: 0 no retorno direto' in t
    r['g2'] = pega(t, r'recuperacoes \(G2\): ([^\n]{0,30})', 1, '?')
    e = pega(t, r'vivo_espera:.*')
    if e:
        r['modo'] = pega(e, r'modo=(\d)')
        for k, rx in [('chamadas', r'chamadas_espera=(\d+)'), ('com_dado', r'com_dado=(\d+)'), ('prazo', r'por_prazo=(\d+)'), ('wfes', r'wfes=(\d+)'),
                      ('medidas', r'medidas=(\d+)'), ('tesp_us', r'tempo_em_espera_us=(\d+)'), ('variante', r'variante=(\d)'), ('media_ns', r'media_ns=(\d+)'), ('max_ns', r'max_ns=(\d+)')]:
            v = pega(e, rx)
            r[k] = float(v) if v is not None else None
        fx = pega(e, r'despertar_us\([^)]*\)=\[([^\]]*)\]')
        r['faixas'] = [int(x) for x in fx.split(',')] if fx else None
        wx = pega(e, r'intervalo entre acordadas do WFE \(us, mesmas faixas\)=\[([^\]]*)\]')
        r['wfaixas'] = [int(x) for x in wx.split(',')] if wx else None
        if r.get('chamadas'):
            r['wfes_por_chamada'] = (r['wfes'] or 0) / r['chamadas']
    return r

def pctl(v, p):
    v = sorted(v); k = (len(v) - 1) * p / 100.0; a = int(k); b = min(a + 1, len(v) - 1)
    return v[a] + (v[b] - v[a]) * (k - a)

def resumo(v):
    v = [x for x in v if x is not None and x == x]
    if not v:
        return None
    return dict(n=len(v), min=min(v), p50=st.median(v), p90=pctl(v, 90), max=max(v), media=st.mean(v), dp=st.pstdev(v) if len(v) > 1 else 0.0)

def rank(v):
    o = sorted(range(len(v)), key=lambda i: v[i]); r = [0.0] * len(v); i = 0
    while i < len(o):
        j = i
        while j + 1 < len(o) and v[o[j + 1]] == v[o[i]]:
            j += 1
        for k in range(i, j + 1):
            r[o[k]] = (i + j) / 2 + 1
        i = j + 1
    return r

def mw_p(a, b, nsim=20000):
    # Mann-Whitney U bilateral por permutacao (Monte Carlo, semente fixa)
    if not a or not b:
        return None
    z = a + b; rk = rank(z); u0 = sum(rk[:len(a)]) - len(a) * (len(a) + 1) / 2; mu = len(a) * len(b) / 2
    rnd = random.Random(14); cnt = 0; idx = list(range(len(z)))
    for _ in range(nsim):
        rnd.shuffle(idx)
        u = sum(rk[i] for i in idx[:len(a)]) - len(a) * (len(a) + 1) / 2
        if abs(u - mu) >= abs(u0 - mu) - 1e-9:
            cnt += 1
    return cnt / nsim

def boot_dif(a, b, nb=10000):
    if not a or not b:
        return None
    rnd = random.Random(15); d = []
    for _ in range(nb):
        d.append(st.median([rnd.choice(b) for _ in b]) - st.median([rnd.choice(a) for _ in a]))
    d.sort()
    return st.median(b) - st.median(a), d[int(0.025 * nb)], d[int(0.975 * nb)]

def spearman(y):
    if len(y) < 4:
        return None
    x = list(range(len(y))); rx, ry = rank(x), rank(y); mx, my = st.mean(rx), st.mean(ry)
    sx = sum((p - mx) ** 2 for p in rx); sy = sum((q - my) ** 2 for q in ry)
    return sum((p - mx) * (q - my) for p, q in zip(rx, ry)) / ((sx * sy) ** 0.5) if sx and sy else 0.0

def main():
    if len(sys.argv) < 2:
        print(__doc__); return 1
    pasta = sys.argv[1]; saida = sys.argv[sys.argv.index('-o') + 1] if '-o' in sys.argv else None
    # -a ARM1,ARM2: nomes dos dois bracos (padrao H0,HW0; bloqueio15: F125,F0). Internamente o 1o vira 'H0' e o 2o 'HW0' nas tabelas (e o 2o menos o 1o e a diferenca).
    A1, A2 = (sys.argv[sys.argv.index('-a') + 1].split(',') if '-a' in sys.argv else ['H0', 'HW0'])
    bracos = {'H0': [], 'HW0': []}
    for d in os.listdir(pasta):
        m = re.fullmatch(r'(' + re.escape(A1) + '|' + re.escape(A2) + r')-r(\d+)', d)
        if m:
            r = rodada(os.path.join(pasta, d))
            if r is not None:
                r['id'] = d; r['ordem'] = int(m.group(2)); bracos['H0' if m.group(1) == A1 else 'HW0'].append(r)
    for b in bracos.values():
        b.sort(key=lambda r: r['ordem'])
    out = []; P = out.append
    parada = os.path.join(pasta, 'PARADA.txt')
    P('# Analise bloqueio14 (A/B H0 polling x HW0 SEV+WFE, guarda 0, 3->2->3)\n')
    P(f'Pasta: {pasta}  |  rodadas lidas: H0 {len(bracos["H0"])}, HW0 {len(bracos["HW0"])}')
    P(f'Bracos: "H0" nas tabelas = {A1}; "HW0" nas tabelas = {A2} (diferenca = {A2} menos {A1})')
    P('PARADA.txt: ' + (open(parada, encoding="utf-8", errors="replace").read().strip() if os.path.isfile(parada) else 'nao existe (nenhuma parada por integridade/configuracao)') + '\n')
    # 1. tabela por rodada
    P('## 1. Por rodada (RTL direto em us; nivel = anel+pcm medios em us; despertar da 1a leitura com dado)\n')
    P('| rodada | n | min | p50 | p99 | p99,9 | max | jitter pior | patamares trocas | nivel ~500 ms | maior gap us | perdas | gaps>5ms | direto | G2 | modo | wfes/chamada | por_prazo/chamadas | desp media ns | desp max ns | desp <1us |')
    P('|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|')
    def f(x, d=0):
        return '-' if x is None or x != x else f'{x:.{d}f}'
    todas = sorted(bracos['H0'] + bracos['HW0'], key=lambda r: r['ordem'] * 10 + (0 if r['id'].startswith(A1) else 1))
    for r in todas:
        fx = r.get('faixas'); tot = sum(fx) if fx else 0
        P(f"| {r['id']} | {f(r.get('n'))} | {f(r.get('min'))} | {f(r.get('p50'))} | {f(r.get('p99'))} | {f(r.get('p999'))} | {f(r.get('max'))} | {f(r.get('jit_pior'))} | {f(r.get('trans'))} | {f(r.get('nivel500'))} | {f(r.get('gap'))} | {'ok' if r['perdas_ok'] else 'FALHA'} | {'ok' if r['gaps_ok'] else 'FALHA'} | {'ok' if r['direto_ok'] else 'FALHA'} | {r['g2']} | {r.get('modo','-')} | {f(r.get('wfes_por_chamada'),1)} | {f(r['prazo']/r['chamadas'],2) if r.get('chamadas') else '-'} | {f(r.get('media_ns'))} | {f(r.get('max_ns'))} | {f(fx[0]/tot*100,1)+'%' if tot else '-'} |")
    # 2. por braco: distribuicao das medianas por rodada
    P('\n## 2. Por braco: distribuicao, ENTRE rodadas, de cada estatistica por rodada (N = numero de rodadas)\n')
    P('| metrica | braco | N | min | mediana | p90 | max | media | desvio |')
    P('|---|---|---|---|---|---|---|---|---|')
    metr = [('p50', 'RTL direto p50 (us)'), ('p99', 'RTL direto p99 (us)'), ('p999', 'RTL direto p99,9 (us)'), ('max', 'RTL direto max (us)'), ('min', 'RTL direto min (us)'),
            ('jit_pior', 'jitter dentro do patamar, pior (us)'), ('nivel500', 'nivel anel+pcm ~500 ms (us)'), ('gap', 'maior gap da thread de audio (us)'),
            ('media_ns', 'despertar medio (ns)'), ('max_ns', 'despertar maximo (ns)'), ('wfes_por_chamada', 'wfes por chamada'), ('tesp_us', 'tempo dentro de esp_espera (us por rodada)'), ('prazo', 'saidas por prazo (por rodada)')]
    for k, nome in metr:
        for b in ('H0', 'HW0'):
            s = resumo([r.get(k) for r in bracos[b]])
            if s:
                P(f"| {nome} | {b} | {s['n']} | {f(s['min'],1)} | {f(s['p50'],1)} | {f(s['p90'],1)} | {f(s['max'],1)} | {f(s['media'],1)} | {f(s['dp'],1)} |")
    # 3. comparacao
    P('\n## 3. HW0 menos H0 (diferenca de medianas das metricas por rodada; IC 95% bootstrap; Mann-Whitney por permutacao)\n')
    P('| metrica | mediana H0 | mediana HW0 | HW0-H0 | IC95% | p (MW) | N H0 | N HW0 |')
    P('|---|---|---|---|---|---|---|---|')
    for k, nome in metr[:8]:
        a = [r[k] for r in bracos['H0'] if r.get(k) is not None and r[k] == r[k]]; b = [r[k] for r in bracos['HW0'] if r.get(k) is not None and r[k] == r[k]]
        bd = boot_dif(a, b)
        if bd:
            P(f"| {nome} | {f(st.median(a),1)} | {f(st.median(b),1)} | {f(bd[0],1)} | [{f(bd[1],1)}; {f(bd[2],1)}] | {f(mw_p(a,b),3)} | {len(a)} | {len(b)} |")
    P('\nLeitura de escala: o RTL e quantizado em 125 us (1 microquadro); diferenca de medianas < 125 us e do tamanho de 1 degrau.')
    # 4. tendencia
    P('\n## 4. Tendencia por ordem de execucao (Spearman entre a ordem da rodada e a metrica; |rho| alto = deriva ou aquecimento)\n')
    P('| braco | metrica | N | rho |')
    P('|---|---|---|---|')
    for b in ('H0', 'HW0'):
        for k, nome in (('p50', 'RTL p50'), ('p99', 'RTL p99'), ('nivel500', 'nivel'), ('media_ns', 'despertar medio')):
            y = [r[k] for r in bracos[b] if r.get(k) is not None]
            rho = spearman(y)
            P(f"| {b} | {nome} | {len(y)} | {f(rho,2)} |")
    # 5. integridade
    P('\n## 5. Integridade (eliminatoria)\n')
    P('| braco | rodadas | perdas/erros/underruns ok | gaps>5ms ok | retorno direto sem perda | G2 sem recuperacao | maior gap us (max) |')
    P('|---|---|---|---|---|---|---|')
    for b in ('H0', 'HW0'):
        rs = bracos[b]
        P(f"| {b} | {len(rs)} | {sum(r['perdas_ok'] for r in rs)}/{len(rs)} | {sum(r['gaps_ok'] for r in rs)}/{len(rs)} | {sum(r['direto_ok'] for r in rs)}/{len(rs)} | {sum(1 for r in rs if r['g2'].startswith('nenhuma'))}/{len(rs)} | {f(max([r['gap'] for r in rs if r['gap']==r['gap']] or [float('nan')]))} |")
    # 6. despertar e wfes
    P('\n## 6. Despertar (1a leitura com dado por lote) e comportamento do WFE, somando as rodadas de cada braco\n')
    nomes = ['<1', '<2', '<5', '<10', '<20', '<50', '<100', '>=100']
    P('| braco | medidas | ' + ' | '.join(nomes) + ' us | chamadas | com dado | por prazo | wfes | wfes/chamada | intervalos entre acordadas <1 us |')
    P('|---|---|' + '---|' * 8 + '---|---|---|---|---|---|')
    for b in ('H0', 'HW0'):
        rs = [r for r in bracos[b] if r.get('faixas')]
        if not rs:
            continue
        fx = [sum(r['faixas'][i] for r in rs) for i in range(8)]; tot = sum(fx) or 1
        ch = sum(r.get('chamadas') or 0 for r in rs); wf = sum(r.get('wfes') or 0 for r in rs)
        wi = [sum((r.get('wfaixas') or [0] * 8)[i] for r in rs) for i in range(8)]; wt = sum(wi)
        P(f"| {b} | {tot} | " + ' | '.join(f'{x} ({x/tot*100:.2f}%)' for x in fx) + f" | {ch} | {sum(r.get('com_dado') or 0 for r in rs)} | {sum(r.get('prazo') or 0 for r in rs)} | {wf} | {(wf/ch if ch else 0):.1f} | " + (f'{wi[0]}/{wt} ({wi[0]/wt*100:.2f}%)' if wt else '-') + ' |')
    P('\nHipotese (nao dado): H-WFE-NAO-DORME se `wfes/chamada` for centenas e quase todos os intervalos entre acordadas for < 1 us (ver docs/INVESTIGACAO_WFE_CODIGO.md).')
    # 7. criterios
    P('\n## 7. Criterios (sem vencedor automatico: integridade primeiro, depois determinismo, latencia e simplicidade)\n')
    P('| criterio | H0 (polling) | HW0 (SEV+WFE) | como ler |')
    P('|---|---|---|---|')
    def med(b, k):
        v = [r[k] for r in bracos[b] if r.get(k) is not None and r[k] == r[k]]
        return f(st.median(v), 1) if v else '-'
    def mx(b, k):
        v = [r[k] for r in bracos[b] if r.get(k) is not None and r[k] == r[k]]
        return f(max(v), 1) if v else '-'
    P(f"| integridade (rodadas sem falha) | {sum(r['perdas_ok'] and r['gaps_ok'] and r['direto_ok'] for r in bracos['H0'])}/{len(bracos['H0'])} | {sum(r['perdas_ok'] and r['gaps_ok'] and r['direto_ok'] for r in bracos['HW0'])}/{len(bracos['HW0'])} | eliminatoria |")
    P(f"| determinismo: pior jitter dentro do patamar (max entre rodadas, us) | {mx('H0','jit_pior')} | {mx('HW0','jit_pior')} | menor = mais previsivel |")
    P(f"| determinismo: RTL p99,9 maximo entre rodadas (us) | {mx('H0','p999')} | {mx('HW0','p999')} | cauda |")
    P(f"| latencia: mediana dos p50 (us) | {med('H0','p50')} | {med('HW0','p50')} | ver secao 3 (IC e p) antes de afirmar diferenca |")
    P(f"| despertar medio (ns, mediana entre rodadas) | {med('H0','media_ns')} | {med('HW0','media_ns')} | menor = o rig ve o lote antes |")
    P(f"| despertar maximo (ns, pior rodada) | {mx('H0','max_ns')} | {mx('HW0','max_ns')} | cauda do despertar |")
    P("| simplicidade/custo | polling puro (espera ativa) | SEV no nucleo 3 + WFE por syscall no nucleo 2 + 1 syscall por espera | WFE so vale se reduzir latencia/jitter OU consumo, e o consumo NAO e medido aqui |")
    P('\nNao medido neste plano: uso de CPU/consumo (o WFE so teria vantagem de energia se dormisse; ver H-WFE-NAO-DORME).')
    txt = '\n'.join(out) + '\n'
    if saida:
        open(saida, 'w', encoding='utf-8').write(txt)
    sys.stdout.reconfigure(encoding='utf-8'); print(txt)
    return 0

if __name__ == '__main__':
    sys.exit(main())
