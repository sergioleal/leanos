"""P2 da Fase 2: carga sintetica pedida x consumida por segundo, por quadro, por microquadro, execucoes/s e ocupacao (traco de 1,2 s)."""
import json, os, statistics as st
from collections import defaultdict

BASE = r"C:\tmp\apps\Raspberry Pi 500\os\out\testes\20261204-222549\rig_lcpc1b"
P = [p for p in json.load(open(os.path.join(os.path.dirname(__file__), "passos189.json"))) if not p["aquec"] and p["modelo"] == "quadro"]


def le(p):
    f = os.path.join(BASE, p["abertura"], f"traco_0_{p['passo_traco']:02d}.txt")
    rows = []
    for l in open(f, encoding="utf-8", errors="replace"):
        if "|" not in l or l.startswith("#"):
            continue
        a, b, c, d = [x.split() for x in l.split("|")]
        try:
            t = list(map(int, b))
            rows.append((int(a[1]), t))
        except ValueError:
            continue
    return rows


res = defaultdict(list)
for p in P:
    if p["carga"] > 123:
        continue
    rows = le(p)
    if len(rows) < 10:
        continue
    # janela: do T3 do 1o bloco ao T3 do ultimo (us); T = T1 T2 T3 T4 T5 T6 T7 T7e T8 T10
    t0, t1 = rows[0][1][2], rows[-1][1][2]
    jan = t1 - t0
    if jan <= 0:
        continue
    corpo = rows[:-1]
    q = sum(n for n, _ in corpo)
    cad = sum(t[4] - t[3] for _, t in corpo)          # [T5-T4]: espera sintetica + cadeia vazia
    ocup = sum(t[7] - t[2] for _, t in corpo)          # [T7e-T3]: bloco inteiro ate a escrita
    pedido = p["carga"] * q / 24.0                      # us de espera pedidos (carga x n / N, somado)
    res[(p["carga"], p["modo"])].append(dict(
        q_por_s=q / jan * 1e6, ex_por_s=len(corpo) / jan * 1e6, ped_por_s=pedido / jan * 1e6, cons_por_s=cad / jan * 1e6,
        cons_por_q=cad / q, cons_por_mf=cad / (q / 24.0), ped_por_mf=p["carga"], ocup=ocup / jan,
        sobra_por_ex=(cad - pedido) / len(corpo), fora_por_mf=(ocup - cad) / (q / 24.0)))

print("| carga (µs/mf) | modo | passos | quadros/s | execuções/s | pedido (µs/s) | consumido [T5−T4] (µs/s) | consumido por microquadro (µs) | excedente por execução (µs) | ocupação [T7e−T3] (% do tempo) | fora da espera por microquadro (µs) |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
for (c, m), g in sorted(res.items()):
    md = lambda k: st.median(x[k] for x in g)
    print(f"| {c:g} | {m} | {len(g)} | {md('q_por_s'):.0f} | {md('ex_por_s'):.0f} | {md('ped_por_s'):.0f} | {md('cons_por_s'):.0f} | {md('cons_por_mf'):.2f} | {md('sobra_por_ex'):.2f} | {100 * md('ocup'):.1f} | {md('fora_por_mf'):.2f} |")
