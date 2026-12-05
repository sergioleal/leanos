"""#0192: H-onibus. Por passo com traco (1,2 s, ate 3000 blocos casados), distribuicao de (mf_T10 - mf_T1) = microquadros entre a
captura IN do 1o quadro do bloco e a conclusao do pacote OUT em que ele foi posto, e de (s - done) no FILL, separadas por n<=24 e n>24.
Le passos192_a.json (a192.py) e os traco_0_NN.txt. Uso: python onibus.py <pasta rig_lcpc2> <passos192_a.json>"""
import json, os, sys
from collections import Counter, defaultdict

base, J = sys.argv[1], sys.argv[2]
P = [p for p in json.load(open(J)) if not p["aquec"]]


def le(ab, k):
    rows = []
    for l in open(os.path.join(base, ab, f"traco_0_{k:02d}.txt"), encoding="utf-8", errors="replace"):
        if l.startswith("#") or "|" not in l:
            continue
        a, t, m, s = [x.split() for x in l.split("|")]
        try:
            rows.append(dict(n=int(a[1]), mf1=int(m[0]), mf8=int(m[1]), mf10=int(m[2]), sd=int(s[1]), t108=int(t[9]) - int(t[8]), t101=int(t[9]) - int(t[0])))
        except (ValueError, IndexError):
            pass
    return rows


agg = defaultdict(lambda: defaultdict(Counter))
for p in P:
    if p["carga"] > 123:
        continue
    rows = le(p["abertura"], p["passo_traco"])
    for r in rows:
        g = "n>24" if r["n"] > 24 else "n<=24"
        key = (p["carga"], p["modo"])
        agg[key][g + " mf10-mf1"][r["mf10"] - r["mf1"]] += 1
        agg[key][g + " mf10-mf8"][r["mf10"] - r["mf8"]] += 1
        agg[key][g + " s-done"][r["sd"]] += 1
        agg[key]["todos mf10-mf1"][r["mf10"] - r["mf1"]] += 1


def fmt(c):
    t = sum(c.values())
    return "N/A (0)" if not t else ", ".join(f"{k}: {100 * v / t:.1f}%" for k, v in sorted(c.items()) if 100 * v / t >= 0.5) + f" (N={t})"


print("| carga (us/mf) | modo | blocos | mf_T10 - mf_T1 (microquadros; todos os blocos) | n>24: mf_T10 - mf_T1 | n<=24: s - done no FILL | n>24: s - done no FILL |")
print("|---|---|---|---|---|---|---|")
for key in sorted(agg):
    a = agg[key]
    print(f"| {key[0]:g} | {key[1]} | {sum(a['todos mf10-mf1'].values())} | {fmt(a['todos mf10-mf1'])} | {fmt(a['n>24 mf10-mf1'])} | {fmt(a['n<=24 s-done'])} | {fmt(a['n>24 s-done'])} |")
