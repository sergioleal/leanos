# Uso (na raiz do repo): python scripts/resultados-quantum.py  -- regenera docs/resultados_quantum.json (schema 1 do site) a partir de out/testes.
# Gera docs/resultados_quantum.json no schema 1 da sessao Website a partir dos resultado.txt do rig (varredura).
import re, json, io, sys
def varre(base, pacote, commit, data, pastafmt, regs, repetidos):
    N = {48000: 6, 96000: 12, 192000: 24}
    for hz in (48000, 96000, 192000):
        for l in io.open(f"{base}/v{hz}/resultado.txt", encoding="utf-8", errors="replace"):
            if not l.startswith("INFO varre: lead"):
                continue
            g = lambda p: [int(x) for x in re.search(p, l).groups()]
            lead = g(r"lead (\d+) us")[0]
            d = g(r"direto min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) max (\d+)")
            c = g(r"pela cadeia min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) p99,9 (\d+) max (\d+)")
            a = g(r"acrescimo p50 (\d+) p99 (\d+)")
            e = g(r"erros \+(\d+) underruns \+(\d+) perdas (\d+)")
            n = g(r"cliques (\d+)")[0]
            sem = g(r"sem retorno direto (\d+), pela cadeia (\d+)")
            est = l.strip().split("=> ")[-1].startswith("ESTAVEL") and sem == [0, 0]
            nz = lambda v: v if n > 0 else None
            item = {
                "id": f"{pacote:04d}-{hz // 1000}-{lead}", "pacote": pacote, "commit": commit, "data": data,
                "pasta": pastafmt.format(hz=hz), "xhci": "usb0 xhci0@0x1f00200000", "porta": 2,
                "taxa_hz": hz, "n": N[hz], "guarda_us": lead, "cliques": n,
                "direto": {"p50": nz(d[1]), "p99": nz(d[3])}, "cadeia": {"p50": nz(c[1]), "p99": nz(c[3])},
                "acrescimo": {"p50": nz(a[0]), "p99": nz(a[1])},
                "erros": e[0], "underruns": e[1], "perdas": e[2], "estavel": est,
                # confirmado so quando o mesmo ponto (taxa, guarda) ja foi medido estavel em outro pacote; o resto e indicio (17 cliques)
                "status": "confirmado" if (hz, lead) in repetidos else "indicio",
            }
            if lead == 0:
                dc = decomp(f"{base}/v{hz}/resultado.txt", lead)
                if dc:
                    item["decomposicao"] = dc
            regs.append(item)

def decomp(path, lead):
    """Bloco opcional `decomposicao` (p50, us) da linha varre_decomp do passo: [1a], [1b], [2]+[3], [4] e o total da cadeia."""
    for l in io.open(path, encoding="utf-8", errors="replace"):
        if not l.startswith(f"INFO varre_decomp: lead {lead} us:"):
            continue
        p = lambda tag: int(re.search(re.escape(tag) + r".*?p50 (\d+)", l).group(1))
        try:
            return {
                "espera_bloco_us": p("[1a]"),
                "software_laco_us": p("[1b]"),
                "cadeia_escrita_us": p("[2]") + p("[3]"),
                "escrita_ate_2o_retorno_us": p("[4]"),
                "total_cadeia_us": p("TOTAL"),
            }
        except (AttributeError, ValueError):
            return None  # sem cliques casados: o bloco fica fora (ausente, nunca 0)
    return None
def vivo(base, pacote, commit, data, regs):
    """Rodadas longas do P1 (`rig vivo ... malha`, 60 s): g<guarda>_<Hz>/resultado.txt e a DIAG em dg<guarda>_<Hz>."""
    N = {48000: 6, 96000: 12, 192000: 24}
    for hz in (96000, 192000, 48000):
        for gu in (0, 125):
            nome = f"g{gu}_{hz}"
            try:
                t = io.open(f"{base}/{nome}/resultado.txt", encoding="utf-8", errors="replace").read()
            except OSError:
                continue
            dg = io.open(f"{base}/d{nome}/resultado.txt", encoding="utf-8", errors="replace").read()
            m = lambda pat, txt=t: [int(x) for x in re.search(pat, txt).groups()]
            d = m(r"malha_direto:.*? n (\d+) min \d+ p50 (\d+) p99 (\d+)")
            c = m(r"malha_cadeia:.*? n (\d+) min \d+ p50 (\d+) p99 (\d+)")
            a = m(r"malha_acrescimo:.*? n \d+ min \d+ p50 (\d+) p99 (\d+)")
            perdas = m(r"malha_tabela:.*?perdas=(\d+)")[0]
            eu = m(r"erros (\d+) \(ultimo codigo \d+\), underruns (\d+)", dg)
            perdidos = m(r"cliques perdidos: (\d+) no retorno direto, (\d+) pela cadeia") if "cliques perdidos:" in t else [0, 0]
            n = c[0]
            est = "RESULTADO rig OK" in t and perdas == 0 and eu == [0, 0] and perdidos == [0, 0] and "OK malha_sem_perda_clique" in t
            item = {
                "id": f"{pacote:04d}-{hz // 1000}-{gu}", "pacote": pacote, "commit": commit, "data": data,
                "pasta": f"{base}/{nome}", "xhci": "usb0 xhci0@0x1f00200000", "porta": 2,
                "taxa_hz": hz, "n": N[hz], "guarda_us": gu, "cliques": n,
                "direto": {"p50": d[1], "p99": d[2]}, "cadeia": {"p50": c[1], "p99": c[2]},
                "acrescimo": {"p50": a[0], "p99": a[1]},
                "erros": eu[0], "underruns": eu[1], "perdas": perdas, "estavel": est, "status": "indicio",
            }
            # P4 (#0179 em diante): eventos do cursor tardio na DIAG, por faixa de tempo desde o inicio do fluxo (<1 s, 1-10 s, 10-60 s, >=60 s)
            ev_g = re.search(r"pulos na guarda \(done <= cursor < safe\) <1 s (\d+), 1-10 s (\d+), 10-60 s (\d+), >=60 s (\d+)", dg)
            ev_c = re.search(r"atrasos em pacote JA concluido \(cursor < done, nao contados antes do P4\) <1 s (\d+), 1-10 s (\d+), 10-60 s (\d+), >=60 s (\d+)", dg)
            if ev_g and ev_c:
                item["eventos_tardios"] = {
                    "faixas_s": ["<1", "1-10", "10-60", ">=60"],
                    "pulos_guarda": [int(x) for x in ev_g.groups()],
                    "atrasos_pacote_concluido": [int(x) for x in ev_c.groups()],
                }
            l = re.search(r"INFO malha_decomposicao:.*", t)
            if l:
                dc = decomp_linha(l.group(0))
                if dc:
                    item["decomposicao"] = dc
            regs.append(item)

def decomp_linha(l):
    p = lambda tag: int(re.search(re.escape(tag) + r".*?p50 (\d+)", l).group(1))
    try:
        return {
            "espera_bloco_us": p("[1a]"),
            "software_laco_us": p("[1b]"),
            "cadeia_escrita_us": p("[2]") + p("[3]"),
            "escrita_ate_2o_retorno_us": p("[4]"),
            "total_cadeia_us": p("TOTAL"),
        }
    except (AttributeError, ValueError):
        return None

def ab_bloco(base, pacote, commit, data):
    """P2 (#0178): A/B S1 (bloco fixo) x S2 (bloco variavel) na mesma abertura, um registro por passo.
    Fica FORA de `medidas` (o site usa `medidas` para o destaque e a tabela por taxa; o A/B e outra regua: 6,4 s por passo).
    `aquecimento` = 1o passo do A/B (sempre S1, herda a fila do inicio): nao entra em comparacao nenhuma."""
    N = {48000: 6, 96000: 12, 192000: 24}
    out = []
    for gu in (0, 125):
        for hz in (48000, 96000, 192000):
            steps = [l for l in io.open(f"{base}/g{gu}_{hz}/resultado.txt", encoding="utf-8", errors="replace") if l.startswith("INFO varre: lead")]
            for i, l in enumerate(steps):
                g = lambda p: [int(x) for x in re.search(p, l).groups()]
                d = g(r"direto min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) max (\d+)")
                c = g(r"pela cadeia min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) p99,9 (\d+) max (\d+)")
                a = g(r"acrescimo p50 (-?\d+) p99 (-?\d+)")
                e = g(r"erros \+(\d+) underruns \+(\d+) perdas (\d+)")
                out.append({
                    "pacote": pacote, "commit": commit, "data": data, "pasta": f"{base}/g{gu}_{hz}",
                    "xhci": "usb0 xhci0@0x1f00200000", "porta": 2, "taxa_hz": hz, "n": N[hz], "guarda_us": gu,
                    "par": i // 2 + 1, "bloco": "var" if "bloco var" in l else "fixo", "aquecimento": i == 0,
                    "cliques": g(r"cliques (\d+)")[0], "duracao_s": 6.4,
                    "direto": {"p50": d[1], "p95": d[2], "p99": d[3], "max": d[4]},
                    "cadeia": {"p50": c[1], "p95": c[2], "p99": c[3], "max": c[5]},
                    "acrescimo": {"p50": a[0], "p99": a[1]},
                    "erros": e[0], "underruns": e[1], "perdas": e[2],
                    "estavel": l.strip().split("=> ")[-1].startswith("ESTAVEL"), "status": "indicio",
                })
    return out

def aberturas(pacote, commit, data):
    """P3 (#0179): uma medida por ABERTURA do fluxo (5 s / 22 cliques nas reaberturas do rig_p3; 8 s / 37 cliques nos boots).
    Fica FORA de `medidas` (outra regua: rodadas curtas, para ver a distribuicao dos patamares entre aberturas)."""
    N = {48000: 6, 96000: 12, 192000: 24}
    out = []
    def um(rot, origem, hz, n, af, tm):
        try:
            a = io.open(af, encoding="utf-8", errors="replace").read()
            t = io.open(tm, encoding="utf-8", errors="replace").read()
        except OSError:
            return
        tab = re.search(r"malha_tabela: (.*)", t)
        if not tab:
            return
        kv = dict(re.findall(r"(\w+)=(\S+)", tab.group(1)))
        fa = dict(re.findall(r"(\w+)=(\S+)", (re.search(r"abertura_fase: (.*)", a) or re.search(r"()", "")).group(1)))
        pat = [[int(x), int(y), int(z)] for x, y, z in re.findall(r"(\d+)\.\.(\d+)\(n=(\d+)\)", (re.search(r"malha_cadeia: (.*)", t) or re.search(r"()", "")).group(1))]
        perd = re.search(r"cliques perdidos: (\d+) no retorno direto, (\d+) pela cadeia", t)
        off = lambda x, y: int(fa[x]) - int(fa[y]) if x in fa and y in fa else None
        out.append({
            "id": rot, "pacote": pacote, "commit": commit, "data": data, "origem": origem, "pasta": tm.rsplit("/", 1)[0],
            "xhci": "usb0 xhci0@0x1f00200000", "porta": 2, "taxa_hz": hz, "n": N[hz], "guarda_us": 0, "abertura": n,
            "cliques": int(float(kv["cliques"])), "direto": {"p50": int(kv["direto_p50"])},
            "cadeia": {"p50": int(kv["cadeia_p50"]), "p99": int(kv["cadeia_p99"]), "max": int(kv["cadeia_max"])},
            "patamares_cadeia": pat, "perdas": int(kv["perdas"]),
            "cliques_perdidos_cadeia": int(perd.group(2)) if perd else 0,
            "fase": {"mf_out_menos_cap_1o_evento": off("mf_out_ev1", "mf_cap_ev1"), "mf_out_menos_cap_campainha": off("mf_out_db", "mf_cap_db")},
            "status": "indicio",
        })
    base = "out/testes/20261204-174617"
    for hz in (96000, 192000, 48000):
        for k in range(1, 31):
            um(f"{pacote:04d}-reab-{hz // 1000}-{k:02d}", "reabertura (rig taxa, mesmo boot)", hz, k, f"{base}/rig_p3/t{hz}/a{k:02d}/resultado.txt", f"{base}/rig_p3/t{hz}/m{k:02d}/resultado.txt")
    for b in range(1, 11):
        d = f"{base}/p3_boots/b{b:02d}"
        um(f"{pacote:04d}-boot-{b:02d}-abre48", "abertura do boot (48 kHz)", 48000, b, f"{d}/abertura_boot.txt", f"{d}/boot48/resultado.txt")
        for hz in (96000, 192000, 48000):
            um(f"{pacote:04d}-boot-{b:02d}-{hz // 1000}", "reabertura no boot", hz, b, f"{d}/t{hz}/resultado.txt", f"{d}/v{hz}/resultado.txt")
    return out

regs = []
# (taxa, guarda) repetidos em outro pacote na mesma regua: 48k g125..1000 no #0169 (varredura N=6), 192k g125..1000 no #0172
rep = {(48000, g) for g in range(125, 1001, 125)} | {(192000, g) for g in range(125, 1001, 125)}
varre("out/testes/20261204-080039/rig_192u", 175, "0cb88c1", "2026-12-04", "out/testes/20261204-080039/rig_192u/v{hz}", regs, rep)
# P1 (#0176): rodadas longas de 60 s (297 cliques) na guarda 0 e 125 us
vivo("out/testes/20261204-152450/rig_p1", 176, "cf6eb81", "2026-12-04", regs)
# P4 (#0179): o mesmo roteiro do P1, com os eventos do cursor tardio na DIAG
vivo("out/testes/20261204-174617/rig_p4", 179, "1de9169", "2026-12-04", regs)
# confirmado: ponto (taxa, guarda) estavel em DOIS pacotes, ou numa rodada longa (>= 250 cliques) estavel; senao indicio
from collections import defaultdict
pac = defaultdict(set)
for r in regs:
    if r["estavel"]:
        pac[(r["taxa_hz"], r["guarda_us"])].add(r["pacote"])
for r in regs:
    k = (r["taxa_hz"], r["guarda_us"])
    if not r["estavel"]:
        continue
    if k in rep or len(pac[k]) >= 2 or r["cliques"] >= 250:
        r["status"] = "confirmado"
out = {
    "schema": 1, "gerado": "2026-12-04", "interface": "PreSonus Quantum ES 2",
    "metodo": {
        "rig": "usuario", "kernel": "normal", "cadeia": "vazia (passa-direto, sem DSP)", "tela": "desligada",
        "loopback": "saida principal 1 -> entrada 1", "bloco": "1 microquadro USB (125 us)", "usb": "2.0 high-speed",
    },
    "medidas": regs,
    "ab_bloco": ab_bloco("out/testes/20261204-160332/rig_p2", 178, "b2a9602", "2026-12-04"),
    "aberturas": aberturas(179, "1de9169", "2026-12-04"),
}
s = json.dumps(out, ensure_ascii=False, indent=2)
io.open("docs/resultados_quantum.json", "w", encoding="utf-8", newline="\n").write(s + "\n")
ok = [r for r in regs if r["estavel"] and r["erros"] == r["underruns"] == r["perdas"] == 0 and r["status"] != "invalido"]
b = min(ok, key=lambda r: r["direto"]["p50"])
print(len(regs), b["id"], b["direto"], b["status"])
