"""P1 da Fase 2: os 13 pares favoraveis ao S1 e a diferenca de 375 us da abertura c2b (#0189). Le passos189.json e os tracos."""
import json, os, statistics as st
from collections import Counter

BASE = r"C:\tmp\apps\Raspberry Pi 500\os\out\testes\20261204-222549\rig_lcpc1b"
P = [p for p in json.load(open(os.path.join(os.path.dirname(__file__), "passos189.json"))) if not p["aquec"]]
r125 = lambda x: int(round(x / 125.0)) * 125


def ok(p):
    return (p["perdas"] == 0 and p["perd_ent"] == 0 and p["erros"] == 0 and p["underruns"] == 0 and p["seq_ok"] and p["bit_ok"]
            and p["sem_ret_cad"] == 0 and p["recusados"] == 0)


def traco(p):
    """do traco do passo: mediana de (mf_T10 - mf_T1), de fase_T8 (us dentro do microquadro), fracao de blocos n>24 e n<24"""
    f = os.path.join(BASE, p["abertura"], f"traco_0_{p['passo_traco']:02d}.txt")
    mfd, f8, n = [], [], []
    for l in open(f, encoding="utf-8", errors="replace"):
        if "|" not in l or l.startswith("#"):
            continue
        a, b, c, d = [x.split() for x in l.split("|")]
        try:
            n.append(int(a[1]))
            mfd.append(int(c[2]) - int(c[0]))
            f8.append(int(d[3]))
        except (ValueError, IndexError):
            continue
    if not n:
        return None
    return dict(mf101=st.median(mfd), fase8=st.median(f8), gt24=round(100 * sum(1 for x in n if x > 24) / len(n), 1),
                lt24=round(100 * sum(1 for x in n if x < 24) / len(n), 1), blocos=len(n))


def desc(p):
    t = traco(p) or {}
    return (f"cad {p['cad']['p50']} dir {p['dir']['p50']} host {p['t101']['p50']} resto(cad-host) {p['cad']['p50'] - p['t101']['p50']} "
            f"T3-T2 {p['t32']['p50']} T8-T7e {p['t87']['p50']} T10-T8 {p['t108']['p50']} mf(T10-T1) {t.get('mf101')} faseT8 {t.get('fase8')} "
            f"n>24 {t.get('gt24')}% n<24 {t.get('lt24')}% acum {p['acum_max']} anel_med {p['fila_anel_media']} anel_max {p['fila_anel_max']} "
            f"jit {p['jitter']} trans {p['trans']} pat {p['npat']} ordem {p['ordem']}")


C2 = [p for p in P if p["modelo"] == "quadro"]
pares = []
for p in C2:
    if p["modo"] != "S1":
        continue
    q = [x for x in C2 if x["modo"] == "S2" and x["abertura"] == p["abertura"] and x["carga"] == p["carga"] and x["rep"] == p["rep"]][0]
    if ok(p) and ok(q):
        pares.append((p, q))
print("pares validos", len(pares))

print("\n== criterios: cadeia (clique) x host (traco)")
cc = Counter((r125(q["cad"]["p50"] - p["cad"]["p50"]), r125(q["t101"]["p50"] - p["t101"]["p50"])) for p, q in pares)
for k, v in sorted(cc.items()):
    print("cadeia S2-S1", k[0], "host S2-S1", k[1], ":", v)

print("\n== os 13 pares com cadeia do S2 MAIOR (S1 favoravel)")
s1f = [(p, q) for p, q in pares if r125(q["cad"]["p50"] - p["cad"]["p50"]) > 0]
for p, q in sorted(s1f, key=lambda x: (x[0]["abertura"], x[0]["carga"], x[0]["rep"])):
    prim = "S1" if p["ordem"] < q["ordem"] else "S2"
    print(f"\n{p['abertura']} carga {p['carga']:g} rep {p['rep']} (1o a rodar: {prim}); dif cadeia S2-S1 {q['cad']['p50'] - p['cad']['p50']}")
    print("  S1:", desc(p))
    print("  S2:", desc(q))

print("\n== resto = cadeia p50 - host [T10-T1] p50 (parte fora do host: conversores, buffers da interface, transporte), por abertura e modo")
for ab in ("c2a", "c2b", "c2c"):
    for m in ("S1", "S2"):
        g = [p for p in C2 if p["abertura"] == ab and p["modo"] == m and ok(p)]
        print(ab, m, "N", len(g), "resto (arred. 125):", sorted(Counter(r125(p["cad"]["p50"] - p["t101"]["p50"]) for p in g).items()),
              "| direto p50:", sorted(Counter(r125(p["dir"]["p50"]) for p in g).items()))

print("\n== pares S1-favoraveis: o degrau do S2 esta no host ou fora (resto)?")
for p, q in s1f:
    dh = r125(q["t101"]["p50"] - p["t101"]["p50"])
    dr = r125((q["cad"]["p50"] - q["t101"]["p50"]) - (p["cad"]["p50"] - p["t101"]["p50"]))
    print(p["abertura"], p["carga"], p["rep"], "host S2-S1", dh, "resto S2-S1", dr)

print("\n== c2b carga 0 (a diferenca de 375 us das medianas)")
for m in ("S1", "S2"):
    for p in sorted([x for x in C2 if x["abertura"] == "c2b" and x["carga"] == 0 and x["modo"] == m], key=lambda x: x["rep"]):
        print(m, "rep", p["rep"], desc(p))
print("\n== carga 0 nas 3 aberturas")
for ab in ("c2a", "c2c"):
    for m in ("S1", "S2"):
        for p in sorted([x for x in C2 if x["abertura"] == ab and x["carga"] == 0 and x["modo"] == m], key=lambda x: x["rep"]):
            print(ab, m, "rep", p["rep"], desc(p))
