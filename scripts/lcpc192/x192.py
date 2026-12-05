"""#0192 (rig_lcpc2): extrai um registro por passo de cada abertura (ordem de execucao) -> passos192.json (mesmo parser do x189.py)"""
import re, json, sys, os

BASE = sys.argv[1]
OUT = sys.argv[2]
ABS = [("a1", "quadro"), ("a2", "quadro"), ("a3", "quadro")]


def stat(txt, tag):
    m = re.search(re.escape(tag) + r"[^;]*?p50 (-?\d+) p99 (-?\d+) p99,9 (-?\d+) max (-?\d+) min (-?\d+)", txt)
    return dict(zip(("p50", "p99", "p999", "max", "min"), map(int, m.groups()))) if m else None


def i(pat, txt, cast=int, d=None):
    m = re.search(pat, txt)
    return cast(m.group(1)) if m else d


passos = []
for ab, modelo in ABS:
    r = open(os.path.join(BASE, ab, "resultado.txt"), encoding="utf-8", errors="replace").read().splitlines()
    cur = None
    k = 0
    for l in r:
        if l.startswith("INFO varre: lead"):
            m = re.search(r"bloco (fixo|var) (aquecimento )?atraso ([\d.]+) us", l)
            k += 1
            cur = dict(abertura=ab, modelo=modelo, ordem=k, modo="S1" if m.group(1) == "fixo" else "S2", aquec=bool(m.group(2)), carga=float(m.group(3)))
            passos.append(cur)
            cur["cliques"] = i(r"cliques (\d+)", l)
            cur["sem_ret_dir"] = i(r"sem retorno direto (\d+)", l)
            cur["sem_ret_cad"] = i(r"pela cadeia (\d+)\)", l)
            m2 = re.search(r"pela cadeia min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) p99,9 (\d+) max (\d+)", l)
            cur["cad"] = dict(zip(("min", "p50", "p95", "p99", "p999", "max"), map(int, m2.groups()))) if m2 else None
            m3 = re.search(r"direto min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) max (\d+)", l)
            cur["dir"] = dict(zip(("min", "p50", "p95", "p99", "max"), map(int, m3.groups()))) if m3 else None
            cur["jitter"] = i(r"jitter_dentro_patamar \(pior, cadeia\) (\d+) us", l)
            cur["trans"] = i(r"transicoes_entre_patamares (\d+)", l)
            cur["npat"] = i(r"\((\d+) patamares?\)", l)
            cur["custo_p999"] = i(r"custo por bloco P99,9 ([\d.]+) us", l, float)
            cur["custo_max"] = i(r"custo por bloco P99,9 [\d.]+ us max ([\d.]+) us", l, float)
            cur["viol_chamada"] = i(r"violacoes (\d+);", l)
            cur["erros"] = i(r"erros \+(\d+)", l)
            cur["underruns"] = i(r"underruns \+(\d+)", l)
            cur["perdas"] = i(r"perdas (\d+)", l)
            cur["viol_curta"] = i(r"chamada curta \(n < N\) (\d+)", l)
            cur["viol_mf"] = i(r"taxa\) (\d+), criterio", l)
            cur["estado"] = i(r"=> (\w+)", l, str)
            cur["dur_ms"] = i(r"duracao do passo (\d+) ms", l)
        elif cur is None:
            continue
        elif l.startswith("INFO varre_integridade"):
            cur["recebidos"] = i(r"quadros recebidos (\d+)", l)
            cur["processados"] = i(r"processados (\d+)", l)
            cur["na_fila"] = i(r"na fila (\d+)", l)
            cur["escritos"] = i(r"escritos (\d+)", l)
            cur["recusados"] = i(r"recusados pela saida (\d+)", l)
            cur["perd_ent"] = i(r"perdidos na entrada (\d+)", l)
            cur["seq_ok"] = "sequencia OK" in l
            cur["bit_ok"] = "bit a bit sim" in l
            cur["ppm"] = i(r"taxa nominal (-?\d+) ppm", l)
        elif l.startswith("INFO varre_blocos"):
            m = re.search(r"quadros por bloco executado ([\d: ]+);", l)
            h = {}
            for par in (m.group(1).split() if m else []):
                a, b = par.split(":")
                h[int(a)] = int(b)
            cur["blocos"] = h
        elif l.startswith("INFO varre_acumulo"):
            cur["acum_max"] = i(r"maior durante o passo (\d+) us", l)
        elif l.startswith("INFO varre_decomp"):
            cur["espera_bloco_p50"] = i(r"\[1a\] espera do bloco \(por posicao da amostra\) p50 (\d+)", l)
            cur["fila_anel_max"] = i(r"anel min \d+ media \d+ max (\d+)", l)
            cur["fila_anel_media"] = i(r"anel min \d+ media (\d+)", l)
            cur["fila_pcm_max"] = i(r"fila_pcm min \d+ media \d+ max (\d+)", l)
        elif l.startswith("INFO varre_traco"):
            cur["passo_traco"] = i(r"passo (\d+):", l)
            for tag, key in (("[T2-T1]", "t21"), ("[T3-T2]", "t32"), ("[T5-T4]", "t54"), ("[T8-T7e]", "t87"), ("[T10-T8]", "t108"), ("[T10-T1]", "t101")):
                cur[key] = stat(l, tag)
            cur["late_jumps"] = i(r"LATE_JUMPS (\d+)", l)
            cur["fila_min_tardio"] = i(r"fila minima do tardio (\d+)", l)
            cur["casados"] = i(r"blocos casados (\d+)", l)

# repeticao (1a/2a/3a vez da mesma carga e modo na abertura) e sentido
from collections import defaultdict
cnt = defaultdict(int)
for p in passos:
    if p["aquec"]:
        p["rep"] = 0
        continue
    key = (p["abertura"], p["modo"], p["carga"])
    cnt[key] += 1
    p["rep"] = cnt[key]
json.dump(passos, open(OUT, "w"), indent=1)
print(len(passos), "passos;", sum(1 for p in passos if not p["aquec"]), "de dados")
faltam = [k for k in ("cad", "t32", "t101", "late_jumps", "recebidos") if any(p.get(k) is None for p in passos)]
print("campos faltando em algum passo:", faltam)
for k in ("cad", "t32", "t101", "late_jumps", "recebidos", "blocos"):
    print(k, sum(1 for p in passos if p.get(k) is None))
