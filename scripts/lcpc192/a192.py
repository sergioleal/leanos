"""#0192 (rig_lcpc2, etapa 1 do P4): tabelas por abertura/variante, criterio pre-registrado (teste.sh), pares S1xS2, recuperacao,
agregacao (blocos > 24 quadros) e chamadas por microquadro. Le passos192.json (x192.py)."""
import json, sys
from collections import defaultdict

P = json.load(open(sys.argv[1]))
N = 24


def valido(p):
    return (p["perdas"] == 0 and p["perd_ent"] == 0 and p["erros"] == 0 and p["underruns"] == 0 and p["seq_ok"] and p["bit_ok"]
            and p["sem_ret_cad"] == 0 and p["recusados"] == 0)


def agreg(p):
    h = {int(k): v for k, v in p["blocos"].items()}
    calls = sum(h.values())
    fr = sum(n * c for n, c in h.items())
    gt = sum(c for n, c in h.items() if n > N)
    ge26 = sum(c for n, c in h.items() if n >= 26)
    eq25 = sum(c for n, c in h.items() if n == 25)
    return dict(calls_mf=calls * N / fr if fr else None, gt24=100.0 * gt / calls if calls else None,
                ge26=100.0 * ge26 / calls if calls else None, eq25=100.0 * eq25 / calls if calls else None)


for p in P:
    p["ok"] = valido(p)
    p.update(agreg(p))

dados = [p for p in P if not p["aquec"]]
print("passos de dados", len(dados), "validos", sum(p["ok"] for p in dados))
print()
print("| abertura | carga (us/mf) | rep | modo | valido | cliques | cadeia p50 / p99 / max (us) | host [T10-T1] p50 (us) | [T10-T8] p50 (us) | [T3-T2] p50 (us) | fila_pcm max (us) | acumulo max (us) | chamadas por microquadro | blocos n>24 (% das chamadas) | n=25 | n>=26 | perdas/perd_ent/erros/underr/sem ret |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for p in dados:
    f = lambda x, d=1: "N/A" if x is None else f"{x:.{d}f}"
    print(f"| {p['abertura']} | {p['carga']:g} | {p['rep']} | {p['modo']} | {'sim' if p['ok'] else 'NAO'} | {p['cliques']} | {p['cad']['p50']} / {p['cad']['p99']} / {p['cad']['max']} | {p['t101']['p50']} | {p['t108']['p50']} | {p['t32']['p50']} | {p['fila_pcm_max']} | {p['acum_max']} | {f(p['calls_mf'],2)} | {f(p['gt24'],3)} | {f(p['eq25'],3)} | {f(p['ge26'],3)} | {p['perdas']}/{p['perd_ent']}/{p['erros']}/{p['underruns']}/{p['sem_ret_cad']} |")

# variante integra (2 passos validos) por abertura, modo e carga 0/100/120/123 (reps 1 e 2)
print()
print("## Variante integra (criterio pre-registrado: os 2 passos de 30 s validos)")
print("| carga | modo | a1 | a2 | a3 |")
print("|---|---|---|---|---|")
for c in (0, 100, 120, 123):
    for m in ("S1", "S2"):
        cel = []
        for ab in ("a1", "a2", "a3"):
            g = [p for p in dados if p["abertura"] == ab and p["modo"] == m and p["carga"] == c and p["rep"] in (1, 2)]
            cel.append(("integra" if all(p["ok"] for p in g) and len(g) == 2 else "NAO") + f" ({sum(p['ok'] for p in g)}/{len(g)})")
        print(f"| {c} | {m} | " + " | ".join(cel) + " |")

print()
print("## Controle 124 e recuperacao (0 depois do 124: valido e p50 da cadeia a +-5 us de algum 0 inicial da mesma abertura e modo)")
print("| abertura | modo | 124 valido | 124 perdas | rec valido | rec p50 | 0 iniciais p50 | rec fila_pcm max | iniciais fila_pcm max | recuperacao |")
print("|---|---|---|---|---|---|---|---|---|---|")
for ab in ("a1", "a2", "a3"):
    for m in ("S1", "S2"):
        c124 = [p for p in dados if p["abertura"] == ab and p["modo"] == m and p["carga"] == 124]
        ini = [p for p in dados if p["abertura"] == ab and p["modo"] == m and p["carga"] == 0 and p["rep"] in (1, 2)]
        rec = [p for p in dados if p["abertura"] == ab and p["modo"] == m and p["carga"] == 0 and p["rep"] == 3]
        r = rec[0]
        okr = r["ok"] and any(abs(r["cad"]["p50"] - q["cad"]["p50"]) <= 5 for q in ini)
        print(f"| {ab} | {m} | {'sim' if c124[0]['ok'] else 'NAO'} | {c124[0]['perdas']} | {'sim' if r['ok'] else 'NAO'} | {r['cad']['p50']} | {', '.join(str(q['cad']['p50']) for q in ini)} | {r['fila_pcm_max']} | {', '.join(str(q['fila_pcm_max']) for q in ini)} | {'OK' if okr else 'NAO'} |")

print()
print("## Pares S1 x S2 (mesma abertura, carga e repeticao; os dois passos validos), cadeia p50 e host [T10-T1] p50")
pares = defaultdict(dict)
for p in dados:
    pares[(p["abertura"], p["carga"], p["rep"])][p["modo"]] = p
cnt = defaultdict(lambda: [0, 0, 0])
cnth = defaultdict(lambda: [0, 0, 0])
lista = []
for k, d in sorted(pares.items()):
    if "S1" in d and "S2" in d and d["S1"]["ok"] and d["S2"]["ok"]:
        dc = d["S2"]["cad"]["p50"] - d["S1"]["cad"]["p50"]
        dh = d["S2"]["t101"]["p50"] - d["S1"]["t101"]["p50"]
        lista.append((k, dc, dh))
        for cc, dd in ((cnt, dc), (cnth, dh)):
            idx = 0 if dd < -5 else (2 if dd > 5 else 1)
            cc["todas"][idx] += 1
            cc[k[1]][idx] += 1
print("| carga | pares validos | cadeia: S2 menor / igual (+-5 us) / S2 maior | host: S2 menor / igual / S2 maior |")
print("|---|---|---|---|")
for c in sorted(k for k in cnt if k != "todas") + ["todas"]:
    a, b = cnt[c], cnth[c]
    print(f"| {c} | {sum(a)} | {a[0]} / {a[1]} / {a[2]} | {b[0]} / {b[1]} / {b[2]} |")
print("pares (abertura, carga, rep, S2-S1 cadeia, S2-S1 host):", [(k[0], k[1], k[2], dc, dh) for k, dc, dh in lista])

print()
print("## Por carga e modo (todos os passos validos): mediana dos p50, chamadas/mf e blocos n>24")
import statistics as st
fm = lambda xs: 'N/A' if any(x is None for x in xs) else f'{st.median(xs):.2f}'
fr = lambda xs: 'N/A' if any(x is None for x in xs) else f'{min(xs):.3f}-{max(xs):.3f}'
print("| carga | modo | passos validos | cadeia p50 (mediana dos p50; min-max) | host p50 (mediana) | [T10-T8] p50 (mediana) | chamadas/mf (mediana) | n>24 % (min-max) | cliques (soma) |")
print("|---|---|---|---|---|---|---|---|---|")
for c in (0, 100, 120, 123, 124):
    for m in ("S1", "S2"):
        g = [p for p in dados if p["modo"] == m and p["carga"] == c and (p["rep"] in (1, 2) or c == 124)]
        v = [p for p in g if p["ok"]]
        if not g:
            continue
        gg = v if v else g
        p50 = [p["cad"]["p50"] for p in gg]
        print(f"| {c} | {m} | {len(v)}/{len(g)} | {st.median(p50):g} ({min(p50)}-{max(p50)}) | {st.median(p['t101']['p50'] for p in gg):g} | {st.median(p['t108']['p50'] for p in gg):g} | {fm([p['calls_mf'] for p in gg])} | {fr([p['gt24'] for p in gg])} | {sum(p['cliques'] for p in gg)} |")
json.dump(P, open(sys.argv[1].replace(".json", "_a.json"), "w"), indent=1)
