#!/usr/bin/env python3
"""Analise do transport_h (docs/transport/RESEARCH_BACKLOG.md 7.9): patamar do round trip tardio x fase fina do inicio do fluxo.

Uso: python scripts/transport_fase_fina.py <pasta>/transport_h   (acha t48000/i, t96000/i, t192000/i com resultado.txt)

Entrada: linhas `INFO fase_fina: inicio K: patamar_clique_us=P freq=F fb_db=T cap_db=T out_db=T fb_ev1=T cap_ev1=T out_ev1=T`
onde T = contador (48 bits) | MFINDEX << 48. Saida: tabela por inicio e resumo por patamar.

Metodo: (1) os INTERVALOS entre carimbos saem direto do contador (exatos, em us). (2) A FASE de um carimbo dentro do microquadro
usa o MFINDEX: t_us - mf_abs*125 = t0 + deriva*t + fase, com fase em [0,125); a grade (t0, deriva) e estimada como o envelope
inferior (menor soma de folgas, todas >= 0) sobre todos os carimbos da taxa. Resolucao da fase ~ 125/N_carimbos us: leia como
ordem de grandeza. Tudo isto e observacional (N pequeno): H1/H2 so com a tabela na mao.
"""
import re
import sys
import os
import statistics
from collections import defaultdict

CHAVES = ["fb_db", "cap_db", "out_db", "fb_ev1", "cap_ev1", "out_ev1"]
PAT = re.compile(r"fase_fina: inicio (\d+): patamar_clique_us=(\d+)(?: p99_us=(\d+) max_us=(\d+) perdidos=(\d+) cliques=(\d+))? freq=(\d+) " + " ".join(f"{k}=(\\d+)" for k in CHAVES))


def le(pasta):
    rows = []
    p = os.path.join(pasta, "resultado.txt")
    if not os.path.exists(p):
        return rows
    for l in open(p, encoding="utf-8", errors="ignore"):
        m = PAT.search(l)
        if m:
            g = m.groups()
            ex = [int(x) if x is not None else None for x in g[2:6]]
            v = [int(g[0]), int(g[1]), int(g[6])] + [int(x) for x in g[7:]]
            rows.append({"k": v[0], "pat": v[1], "freq": v[2], "raw": dict(zip(CHAVES, v[3:])), "p99": ex[0], "max": ex[1], "perd": ex[2], "n": ex[3]})
    return rows


def unpack(x, freq):
    cnt = x & 0xFFFFFFFFFFFF
    mf = x >> 48
    return cnt / freq * 1e6, mf


def grade(rows):
    """Estima (a, b) de off = t - mf_abs*125 ~ a + b*t, envelope inferior; devolve funcao fase(t_us, mf)."""
    pts = []
    for r in rows:
        for k in CHAVES:
            t, mf = unpack(r["raw"][k], r["freq"])
            if r["raw"][k] == 0:
                continue
            n = round((t / 125.0 - mf) / 16384.0)
            mf_abs = mf + 16384 * n
            pts.append((t, t - mf_abs * 125.0))
    if len(pts) < 8:
        return None
    t_ref = pts[0][0]
    best = None
    for i in range(-4000, 4001):  # deriva de -200..+200 ppm em passos de 0,05 ppm (b em us/us)
        b = i * 0.05e-6
        a = min(o - b * (t - t_ref) for t, o in pts)
        cost = sum(o - b * (t - t_ref) - a for t, o in pts)
        if best is None or cost < best[0]:
            best = (cost, a, b)
    _, a, b = best

    def fase(t, mf):
        n = round((t / 125.0 - mf) / 16384.0)
        mf_abs = mf + 16384 * n
        return (t - mf_abs * 125.0) - b * (t - t_ref) - a

    return fase, b * 1e6, len(pts)


def t1(base, boot="1"):
    """Tabela do T1 (transport_i): Boot | Taxa | Inicio | P50 | P99 | Max | Perdas | Cliques | Degrau. TODOS os inicios, nenhum descartado.
    P99,9: com ~100 cliques por inicio equivale ao maximo (coluna Max); nao ha p99,9 separado."""
    print("Boot | Taxa | Inicio | P50 us | P99 us | P99,9 (~Max) us | Max us | Perdas | Cliques | Degrau (125 us acima do menor da taxa)")
    for hz in (48000, 96000, 192000):
        rows = le(os.path.join(base, f"t{hz}", "i"))
        if not rows:
            continue
        menor = min(r["pat"] for r in rows)
        cont = defaultdict(int)
        for r in rows:
            d = round((r["pat"] - menor) / 125.0)
            cont[d] += 1
            print(f"{boot} | {hz // 1000} kHz | {r['k']} | {r['pat']} | {r['p99']} | {r['max']} | {r['max']} | {r['perd']} | {r['n']} | {d}")
        print(f"   resumo {hz // 1000} kHz: N={len(rows)}; degraus: " + ", ".join(f"{d}:{cont[d]}" for d in sorted(cont)) + f"; menor {menor} us; perdas totais {sum(r['perd'] or 0 for r in rows)}")


def main():
    base = sys.argv[1] if len(sys.argv) > 1 else "."
    if "--t1" in sys.argv:
        t1(base)
        return
    for hz in (48000, 96000, 192000):
        rows = le(os.path.join(base, f"t{hz}", "i"))
        print(f"\n=== {hz // 1000} kHz: {len(rows)} inicios ===")
        if not rows:
            print("sem linhas fase_fina")
            continue
        g = grade(rows)
        fase = g[0] if g else None
        if g:
            print(f"grade: deriva {g[1]:+.2f} ppm, {g[2]} carimbos")
        print("inicio | patamar us | out_db-cap_db us | fb_db-cap_db us | out_ev1-cap_ev1 us | out_ev1-out_db us | cap_ev1-cap_db us | fase out_db us | fase cap_db us")
        tabela = []
        for r in rows:
            T = {k: unpack(r["raw"][k], r["freq"]) for k in CHAVES}
            d = lambda a, b: T[a][0] - T[b][0]
            fo = fase(*T["out_db"]) if fase else float("nan")
            fc = fase(*T["cap_db"]) if fase else float("nan")
            row = (r["k"], r["pat"], d("out_db", "cap_db"), d("fb_db", "cap_db"), d("out_ev1", "cap_ev1"), d("out_ev1", "out_db"), d("cap_ev1", "cap_db"), fo, fc)
            tabela.append(row)
            print(f"{row[0]:>6} | {row[1]:>10} | " + " | ".join(f"{x:>8.1f}" for x in row[2:]))
        grupos = defaultdict(list)
        for row in tabela:
            grupos[round(row[1] / 125.0)].append(row)
        print("resumo por patamar (passos de 125 us): n, mediana e [min..max] de cada variavel")
        nomes = ["out_db-cap_db", "out_ev1-cap_ev1", "fase out_db", "fase cap_db"]
        idx = [2, 4, 7, 8]
        for pg in sorted(grupos):
            rs = grupos[pg]
            partes = []
            for nm, ix in zip(nomes, idx):
                vs = [r[ix] for r in rs if r[ix] == r[ix]]
                if vs:
                    partes.append(f"{nm}: {statistics.median(vs):.1f} [{min(vs):.1f}..{max(vs):.1f}]")
            print(f"  patamar {pg} (~{pg * 125} us): n={len(rs)}; " + "; ".join(partes))
        print("leitura: H1 se as faixas [min..max] de alguma variavel NAO se sobrepoem entre patamares; H2 se se sobrepoem em todas.")


if __name__ == "__main__":
    main()
