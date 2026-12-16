# Uso (na raiz do repo): python scripts/resultados-quantum.py  -- regenera docs/resultados_quantum.json (schema 1 do site) a partir de out/testes.
# Gera docs/resultados_quantum.json no schema 1 da sessao Website a partir dos resultado.txt do rig (varredura).
import re, json, io, sys, os
from collections import Counter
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

def ab_bloco(base, pacote, commit, data, pastas=None, duracao=6.4):
    """P2 (#0178): A/B S1 (bloco fixo) x S2 (bloco variavel) na mesma abertura, um registro por passo.
    Fica FORA de `medidas` (o site usa `medidas` para o destaque e a tabela por taxa; o A/B e outra regua: 6,4 s por passo).
    `aquecimento` = 1o passo do A/B (sempre S1, herda a fila do inicio): nao entra em comparacao nenhuma."""
    N = {48000: 6, 96000: 12, 192000: 24}
    out = []
    # pastas: (prefixo, guarda, traco); #0178 = g0/g125 sem traco; #0181 = g0 (com traco) e c0 (controle sem traco), guarda 0
    for pre, gu, traco in (pastas or [("g0", 0, False), ("g125", 125, False)]):
        for hz in (48000, 96000, 192000):
            fonte = f"{base}/{pre}_{hz}/resultado.txt"
            try:
                txt = io.open(fonte, encoding="utf-8", errors="replace").read()
                steps = [l for l in txt.splitlines() if l.startswith("INFO varre: lead")]
            except OSError:
                # o #0181 perdeu o resultado.txt do g0_192000 (passou dos 60 KiB do syscall de gravacao): os passos estao no varre_parcial.txt
                txt = ""
                fonte = f"{base}/{pre}_{hz}/varre_parcial.txt"
                try:
                    steps = [l for l in io.open(fonte, encoding="utf-8", errors="replace").read().splitlines() if l.startswith("lead 0 us bloco") and " => " in l]
                except OSError:
                    continue
            integ = {}
            for l in txt.splitlines():
                m = re.match(r"INFO varre_integridade: lead 0 us bloco (fixo|var)( aquecimento| par (\d+))?:", l)
                if m:
                    integ[(m.group(1), m.group(3))] = ("sequencia OK" in l, "bit a bit sim" in l)
            trs = {}
            for l in txt.splitlines():
                m = re.match(r"INFO varre_traco: lead 0 us bloco (fixo|var)( aquecimento| par (\d+))? passo \d+:", l)
                if m:
                    st = lambda lab: (lambda mm: int(mm.group(1)) if mm else None)(re.search(re.escape(lab) + r"[^;]*? p50 (-?\d+)", l))
                    trs[(m.group(1), m.group(3))] = {"in_ate_conclusao_out_p50_us": st("[T10-T1]"), "leu_ate_bloco_p50_us": st("[T3-T2]"),
                                                     "escrita_ate_fill_p50_us": st("[T8-T7e]"), "fill_ate_conclusao_p50_us": st("[T10-T8]")}
            for i, l in enumerate(steps):
                g = lambda p: [int(x) for x in re.search(p, l).groups()]
                d = g(r"direto min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) max (\d+)")
                c = g(r"pela cadeia min (\d+) p50 (\d+) p95 (\d+) p99 (\d+) p99,9 (\d+) max (\d+)")
                a = g(r"acrescimo p50 (-?\d+) p99 (-?\d+)")
                e = g(r"erros \+(\d+) underruns \+(\d+) perdas (\d+)")
                mm = re.match(r"(?:INFO varre: )?lead 0 us bloco (fixo|var)( aquecimento| par (\d+))?", l)
                chave = (mm.group(1), mm.group(3)) if mm else None
                aq = bool(mm and mm.group(2) == " aquecimento")
                par = int(mm.group(3)) if mm and mm.group(3) else i // 2 + 1
                item = {
                    "pacote": pacote, "commit": commit, "data": data, "pasta": f"{base}/{pre}_{hz}", "fonte": fonte.rsplit("/", 1)[-1],
                    "xhci": "usb0 xhci0@0x1f00200000", "porta": 2, "taxa_hz": hz, "n": N[hz], "guarda_us": gu,
                    "par": par if pastas else i // 2 + 1, "bloco": "var" if "bloco var" in l else "fixo", "aquecimento": aq if pastas else i == 0,
                    "ordem_no_fluxo": i, "com_traco": traco,
                    "cliques": g(r"cliques (\d+)")[0], "duracao_s": duracao,
                    "direto": {"p50": d[1], "p95": d[2], "p99": d[3], "max": d[4]},
                    "cadeia": {"p50": c[1], "p95": c[2], "p99": c[3], "max": c[5]},
                    "acrescimo": {"p50": a[0], "p99": a[1]},
                    "erros": e[0], "underruns": e[1], "perdas": e[2],
                    "estavel": l.strip().split("=> ")[-1].startswith("ESTAVEL"), "status": "indicio",
                }
                if pastas:
                    ig = integ.get(chave)
                    item["integridade"] = {"sequencia_ok": ig[0], "saida_igual_entrada": ig[1]} if ig else None
                    if traco:
                        item["traco"] = trs.get(chave)
                out.append(item)
    return out

def parcial(regs, motivo):
    """Marca registros de uma rodada incompleta: entram no JSON como dado, com o rotulo de parcial (o site nao os usa como resultado)."""
    for r in regs:
        r["dado_parcial"] = True
        r["nota_parcial"] = motivo
    return regs


def lcpc2(regs):
    """#0192: rotulos do usuario (2026-12-05 11:47): 2 passos de 30 s com pausa e descarte da captura entre eles NAO sao 60 s continuos;
    p99 de ~147 cliques por passo (~294 por abertura e variante, ~882 nas 3) e exploratorio; o 0 depois do 124 e a recuperacao."""
    for r in regs:
        if "cadeia_p99_rotulo" in r:
            r["cadeia_p99_rotulo"] = ("exploratorio (p99 de 1 passo de 30 s com ~147 cliques; ~294 por abertura e variante, ~882 nas 3 aberturas: "
                                      "abaixo de 1000, nao decide)")
            r["duracao_rotulo"] = "estabilidade por passo de 30 s (2 passos por variante com pausa e descarte da captura entre eles; nao equivale a 60 s continuos)"
        if r.get("atraso_us") == 0 and r.get("repeticao") == 3:
            r["papel"] = "recuperacao (carga 0 logo depois do controle negativo de 124 us/mf)"
        elif r.get("atraso_us") == 124:
            r["papel"] = "controle negativo (perdas esperadas)"
    return regs


def atraso_sintetico(base, pacote, commit, data, pastas=None, prefixo="p2c", duracao=6.4, reps=False):
    """P2c (#0182): atraso sintetico FIXO por chamada da cadeia (busy-wait), S1 x S2, guarda 0, um passo de 6,4 s por atraso.
    Dado por passo; a leitura (onde cada modo quebra e por que) fica nas hipoteses do TAXAS_CONSOLIDADO."""
    N = {48000: 6, 96000: 12, 192000: 24}
    out = []
    # (subpasta, taxa, abertura, modelo de carga): o #0182 tem uma pasta a<hz> por taxa; o #0184 (rig_lcpc1) uma por abertura
    pastas = pastas or [(f"a{hz}", hz, None, "chamada") for hz in (96000, 192000, 48000)]
    for sub, hz, abertura, modelo in pastas:
        t = io.open(f"{base}/{sub}/resultado.txt", encoding="utf-8", errors="replace").read()
        # chave (modo, aquecimento, atraso, k-esima vez): o rig_lcpc1b (#0189) repete cada carga 3 vezes na mesma abertura
        integ, blocos, traco = {}, {}, {}
        ki, kb, kt = Counter(), Counter(), Counter()
        for l in re.findall(r"^INFO varre_integridade: (lead 0 us bloco .*)$", t, re.M):
            m = re.match(r"lead 0 us bloco (\w+) (aquecimento )?atraso ([\d.]+) us", l)
            k0 = (m.group(1), bool(m.group(2)), float(m.group(3)))
            ki[k0] += 1
            integ[k0 + (ki[k0],)] = ("sequencia OK" in l, "bit a bit sim" in l,
                int(re.search(r"perdidos na entrada (\d+)", l).group(1)))
        for l in re.findall(r"^INFO varre_blocos: (lead 0 us bloco .*)$", t, re.M):
            m = re.match(r"lead 0 us bloco (\w+) (aquecimento )?atraso ([\d.]+) us(?: \(refino\))?: quadros por bloco executado ([^;]*)", l)
            if m:
                k0 = (m.group(1), bool(m.group(2)), float(m.group(3)))
                kb[k0] += 1
                blocos[k0 + (kb[k0],)] = m.group(4).strip()
        for l in re.findall(r"^INFO varre_traco: (lead 0 us bloco .*)$", t, re.M):
            m = re.match(r"lead 0 us bloco (\w+) (aquecimento )?atraso ([\d.]+) us", l)
            if not m:
                continue
            k0 = (m.group(1), bool(m.group(2)), float(m.group(3)))
            kt[k0] += 1
            tp = {}
            for tag in ("T3-T2", "T8-T7e", "T10-T8", "T10-T1"):
                mm = re.search(r"\[" + tag + r"\][^;]*?p50 (-?\d+)", l)
                tp[tag] = int(mm.group(1)) if mm else None
            lj = re.search(r"LATE_JUMPS (\d+)", l)
            traco[k0 + (kt[k0],)] = (tp, int(lj.group(1)) if lj else None)
        kv = Counter()
        prev = {}
        for l in re.findall(r"^INFO varre_orcamento: (.*)$", t, re.M):
            m = re.search(r"bloco (\w+) \(S\d\).*ultimo atraso no patamar do atraso 0: ([\d.]+) us; primeiro que muda: ([\d.]+) us.*?min (\d+) p1 (\d+)", l)
            if m:
                prev[m.group(1)] = {"criterio_ultimo_igual_us": float(m.group(2)), "criterio_primeiro_muda_us": float(m.group(3)),
                                    "teto_inferido_traco_us": {"min": int(m.group(4)), "p1": int(m.group(5))}}
        for l in re.findall(r"^INFO varre: (lead 0 us bloco .*)$", t, re.M):
            m = re.match(r"lead 0 us bloco (\w+) (aquecimento )?atraso ([\d.]+) us( \(refino\))?", l)
            modo, aq, atr, ref = m.group(1), bool(m.group(2)), float(m.group(3)), bool(m.group(4))
            kv[(modo, aq, atr)] += 1
            kk = (modo, aq, atr, kv[(modo, aq, atr)])
            g = lambda pat: [int(x) for x in re.search(pat, l).groups()]
            cl = g(r"cliques (\d+) \(sem retorno direto (\d+), pela cadeia (\d+)\)")
            d = g(r"direto min (\d+) p50 (\d+) p95 (\d+) p99 (\d+)")
            c = g(r"pela cadeia min (\d+) p50 (\d+) p95 (\d+) p99 (\d+)")
            cu = [float(x) for x in re.search(r"custo por bloco P99,9 ([\d.]+) us max ([\d.]+) us", l).groups()]
            v = g(r"violacoes (\d+); erros \+(\d+) underruns \+(\d+) perdas (\d+)")
            ig = integ.get(kk)
            qpc = blocos.get(kk)
            tr = traco.get(kk)
            # carga por microquadro de audio = atraso x chamadas / (quadros / N); faixa "63+" do histograma conta como 63 (limite inferior)
            carga = None
            if qpc:
                pr = [(int(k.rstrip("+")), int(v)) for k, v in (x.split(":") for x in qpc.split())]
                ch, qd = sum(v for _, v in pr), sum(k * v for k, v in pr)
                carga = atr if modelo == "quadro" else (atr * ch / (qd / N[hz]) if qd else None)
            vm = re.search(r"violacoes em chamada curta \(n < N\) (\d+), do microquadro \(custo > max\(n, N\) / taxa\) (\d+), criterio (\w+)", l)
            jt = re.search(r"jitter_dentro_patamar \(pior, cadeia\) (\d+) us", l)
            out.append({
                "id": f"{pacote:04d}-{prefixo}-{hz // 1000}-{abertura + '-' if abertura else ''}{'s1' if modo == 'fixo' else 's2'}-{atr:g}{'-aq' if aq else ''}{'-r' + str(kk[3]) if reps and not aq else ''}",
                "repeticao": kk[3] if reps and not aq else None,
                "pacote": pacote, "commit": commit, "data": data, "pasta": f"{base}/{sub}", "abertura": abertura,
                "modelo_carga": modelo, "carga_por_mf_us": round(carga, 2) if carga is not None else None,
                "violacoes_chamada_curta": int(vm.group(1)) if vm else None, "violacoes_microquadro": int(vm.group(2)) if vm else None,
                "criterio_do_rig": vm.group(3) if vm else "chamada", "jitter_dentro_patamar_us": int(jt.group(1)) if jt else None,
                "xhci": "usb0 xhci0@0x1f00200000", "porta": 2, "taxa_hz": hz, "n": N[hz], "guarda_us": 0,
                "cenario": "S1" if modo == "fixo" else "S2", "aquecimento": aq, "refino": ref, "atraso_us": atr,
                "duracao_s": duracao, "cliques": cl[0], "cliques_sem_cadeia": cl[2],
                "direto": {"p50": d[1], "p99": d[3]}, "cadeia": {"p50": c[1], "p99": c[3]},
                "custo_por_chamada_us": {"p999": cu[0], "max": cu[1]},
                "violacoes_janela_da_chamada": v[0], "erros": v[1], "underruns": v[2], "perdas": v[3],
                "sequencia_ok": ig[0] if ig else None, "bit_a_bit": ig[1] if ig else None,
                "perdidos_na_entrada": ig[2] if ig else None,
                "quadros_por_chamada": qpc,
                "estado_do_rig": l.strip().split("=> ")[-1],
                **({"traco_p50_us": tr[0], "late_jumps": tr[1]} if reps and tr else {}),
                # correcoes de 2026-12-05 (usuario): p99 de ~37 cliques e o proprio maximo; so vale como indicador com N >= 100
                **({"cadeia_p99_rotulo": "exploratorio (p99 de 1 passo com menos de 100 cliques = maximo; p99 pede N >= 100, p99,9 N >= 1000)",
                    "integridade_por_pacote": "nao instrumentada (limitacao: sem contadores de pacotes IN esperados x recebidos x submetidos)"} if reps else {}),
            })
        for modo, v in prev.items():
            out.append({"id": f"{pacote:04d}-{prefixo}-{hz // 1000}-{abertura + '-' if abertura else ''}{'s1' if modo == 'fixo' else 's2'}-criterio", "pacote": pacote,
                        "taxa_hz": hz, "cenario": "S1" if modo == "fixo" else "S2", "linha_varre_orcamento": v,
                        "nota": "criterio do rig: 1o passo instavel (qualquer violacao) ou cadeia p50 >= referencia + 62 us; ver hipoteses no TAXAS_CONSOLIDADO"})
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

def core1(regs, base):
    """#0200 (rig_core1): contadores de pacote do Core por passo (INFO varre_pacotes), ligados ao passo de mesma ordem (modo, atraso, k-esima vez)."""
    ordem = Counter()
    for r in regs:
        sub = r["abertura"]
        t = io.open(f"{base}/{sub}/resultado.txt", encoding="utf-8", errors="replace").read()
        break
    cont = {}
    for sub in sorted({r["abertura"] for r in regs if r.get("abertura")}):
        t = io.open(f"{base}/{sub}/resultado.txt", encoding="utf-8", errors="replace").read()
        k = Counter()
        for l in t.splitlines():
            m = re.match(r"INFO varre_pacotes: lead 0 us bloco (\w+) (aquecimento )?atraso ([\d.]+) us passo \d+: IN ok (\d+) erro (\d+) missed (\d+) overrun (\d+) esperados (\d+) faltando (-?\d+) \| OUT submetidos (\d+) concluidos (\d+) pendentes (\d+) erro (\d+) missed (\d+) underrun (\d+)", l)
            if m:
                key = (sub, m.group(1), bool(m.group(2)), float(m.group(3)))
                k[key] += 1
                v = [int(x) for x in m.groups()[3:]]
                cont[key + (k[key],)] = {"in_ok": v[0], "in_erro": v[1], "in_missed": v[2], "in_overrun": v[3], "esperados": v[4], "faltando": v[5],
                                          "out_submetidos": v[6], "out_concluidos": v[7], "out_pendentes": v[8], "out_erro": v[9], "out_missed": v[10], "out_underrun": v[11]}
    ok = Counter()
    for r in regs:
        if not r.get("abertura"):
            continue
        key = (r["abertura"], "fixo" if r["cenario"] == "S1" else "var", r["aquecimento"], r["atraso_us"])
        ok[key] += 1
        c = cont.get(key + (ok[key],))
        r["pacotes_core"] = c
    return regs


def autoconf48(base, pacote, commit, data, pasta, taxa_hz=48000, n=6):
    """AutoConfig (cadeia vazia; #0201 a 48 kHz, #0202 a 96 kHz via taxa_hz/n), UMA rodada com 101 passos de 30 s; so o que o proprio autoconf mediu no LeanOS.
    `base` = pasta da colheita lida; `pasta` = rotulo gravado no JSON. p99 por passo (147 cliques) e EXPLORATORIO (p99 pede N >= 100, p99,9 N >= 1000)."""
    import csv
    real = f"{base}/autoconf/real"
    rel = io.open(f"{real}/relatorio.txt", encoding="utf-8", errors="replace").read()
    res = io.open(f"{base}/autoconf/resultado.txt", encoding="utf-8", errors="replace").read()
    cen = list(csv.DictReader(io.open(f"{real}/cenarios.csv", encoding="utf-8", errors="replace")))
    sem_pat = not os.path.exists(f"{real}/patamares.txt")
    if sem_pat:
        # Colheita sem patamares.txt (autoconf do #0200, 192 kHz): passo = ordem dentro da medida; patamar = round(p50/125 us); integro CALCULADO do cenarios.csv
        # (perdas 0, underruns 0, sequencia OK, bit a bit OK; sem os contadores de erro IN/OUT do kernel, que so o patamares.txt do autoconf novo traz).
        cont, pat = {}, []
        for c in cen:
            m = int(c["medida"]); cont[m] = cont.get(m, 0) + 1
            ok = c["perdas"] == "0" and c["underruns"] == "0" and c["sequencia"] == "OK" and c["bit_a_bit"] == "OK"
            pat.append(["m%02d" % m, c["candidato"], c["rotulo"], str(cont[m]), c["guarda_us"], c["carga_us_mf"], c["cadeia_p50_us"], str(round(int(c["cadeia_p50_us"]) / 125)), "OK" if ok else "FALHA"])
    else:
        pat = [l.split() for l in io.open(f"{real}/patamares.txt", encoding="utf-8", errors="replace").read().splitlines() if l.strip() and not l.startswith("#")]
    assert len(cen) == len(pat) and all(len(x) == 9 for x in pat), (len(cen), len(pat))
    passos = []
    for c, q in zip(cen, pat):
        assert abs(float(c["carga_us_mf"]) - float(q[5])) < 0.01 and int(c["cadeia_p50_us"]) == int(q[6]), (c, q)
        passos.append({
            "medida": int(c["medida"]), "candidato": c["candidato"], "rotulo": c["rotulo"], "passo": int(q[3]), "guarda_us": int(c["guarda_us"]),
            "carga_us_mf": float(c["carga_us_mf"]), "cliques": int(c["cliques"]), "cadeia_p50_us": int(c["cadeia_p50_us"]),
            "cadeia_p99_exploratorio_us": int(c["cadeia_p99_exploratorio_us"]), "cadeia_max_us": int(c["cadeia_max_us"]),
            "jitter_us": int(c["jitter_us"]), "patamares": int(c["patamares"]), "patamar_p50_125us": int(q[7]),
            "perdas": int(c["perdas"]), "underruns": int(c["underruns"]), "sequencia": c["sequencia"], "bit_a_bit": c["bit_a_bit"],
            "integro": q[8],
        })
    g = lambda pat_, txt=rel: re.search(pat_, txt, re.M)
    cand = []
    for m in re.finditer(r"^  (S2 \(bloco variavel\)|S1 N=\dmf): guarda (\d+) us, piso p50 (\d+) us, carga de operacao ([\d.]+) us/mf \((\w+)\), recuperacao (.*)$", rel, re.M):
        cand.append({"candidato": m[1], "guarda_us": int(m[2]), "piso_p50_us": int(m[3]), "carga_operacao_us_mf": float(m[4]), "base_carga": m[5], "recuperacao": m[6]})
    fron, secao = [], None
    for l in rel.splitlines():
        if l.startswith("  fronteira de "):
            fron.append({"secao": secao, "linha": l.strip()})
        elif l.strip() and not l.startswith("  "):
            secao = l.strip()[:120]
    fase3 = re.search(r"^## fase 3: recuperacao.*$", rel, re.M)
    recup = [l.strip() for l in rel[fase3.end():].split("## candidatos")[0].splitlines() if l.strip()] if fase3 else []
    cam = {int(m[1]): m[2].strip() for m in re.finditer(r"^camada (\d) \((?:[^)]*)\): (.*)$", rel, re.M)}
    if taxa_hz != 48000:  # camada 1 tem parenteses aninhados no titulo; o #0201 (48 kHz) fica como foi publicado (so aditivo)
        cam = {int(m[1]): m[2].strip() for m in re.finditer(r"^camada (\d) \(.*?\): (.*)$", rel, re.M)}
    sug = g(r"^sugerido: (.*)$"); conf = g(r"^confianca: (.*)$")
    dur = re.search(r"tempo (\d+) min", rel)
    extra = {"integro_origem": "calculado do cenarios.csv (perdas 0, underruns 0, sequencia OK, bit a bit OK; sem contadores de erro IN/OUT do kernel)", "patamares_origem": "calculado: round(p50 / 125 us); passo = ordem dentro da medida"} if sem_pat else {}
    return {
        **extra,
        "pacote": pacote, "commit": commit, "data": data, "pasta": pasta, "taxa_hz": taxa_hz, "n": n, "degrau": "D0 (cadeia vazia)",
        "xhci": "usb0 xhci0@0x1f00200000", "porta": 2, "percentil_def": "posto_mais_proximo (posto = ceil(n*p), sem interpolacao; igual ao rig)",
        "duracao_s": int(re.search(r"^duracao: (\d+) s", res, re.M)[1]) if re.search(r"^duracao: (\d+) s", res, re.M) else None,
        "passos": passos, "candidatos": cand, "fronteiras": fron, "recuperabilidade_fase3": recup,
        "camadas": {str(k): v for k, v in sorted(cam.items())},
        "sugerido": sug[1] if sug else None, "confianca": conf[1] if conf else None,
        "rotulo": (("hipotese (1 rodada de %d passos de 30 s, 147 cliques por passo; p99 por passo exploratorio; integridade calculada do cenarios.csv, sem contadores de erro IN/OUT; camadas: ver campo camadas; os numeros descrevem esta taxa, nao outras)" % len(passos)) if sem_pat else (("hipotese (1 rodada de 101 passos de 30 s, 147 cliques por passo; p99 por passo exploratorio; camada 2 (outro boot) e 5 (soak) nao medidas; "
                    "recuperabilidade: nenhuma sobrecarga testada (125/127/130 us/mf) perdeu de verdade no S1 N=4mf, entao so ha limite inferior)") if taxa_hz == 48000 else
                   (f"hipotese (1 rodada de {len(passos)} passos de 30 s, 147 cliques por passo; p99 por passo exploratorio; camada 1 e 2 (outro boot) nao medidas e 5 (soak) nao medida; "
                    "os numeros descrevem esta taxa, nao outras"))),
    }


def plugins_pi(base, pacote, commit, data, pasta):
    """#0201: custo por bloco dos plugins LOPS no Pi (rig sim, N = 6000 blocos de 64 amostras, 48 kHz, orcamento 1333 us)."""
    t = io.open(f"{base}/plugins_custo/resultado.txt", encoding="utf-8", errors="replace").read()
    cfg = re.search(r"^INFO config: N (\d+) blocos de (\d+) amostras, (\d+) Hz, orcamento (\d+) us por bloco", t, re.M)
    out = []
    for m in re.finditer(r"^INFO plugin: (.*?): media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us,(?: p99,9 ([\d.]+) us,)? pior ([\d.]+) us \(([\d.]+)% do bloco\); blocos acima de 50%: (\d+), acima de 100%: (\d+) \(N (\d+)\)", t, re.M):
        out.append({"plugin": m[1], "media_us": float(m[2]), "p50_us": float(m[3]), "p99_us": float(m[4]), **({"p999_us": float(m[5])} if m[5] else {}), "pior_us": float(m[6]), "pior_pct_do_bloco": float(m[7]),
                    "blocos_acima_50pct": int(m[8]), "blocos_acima_100pct": int(m[9]), "n_blocos": int(m[10])})
    ok = re.findall(r"^OK plugin: (.*)$", t, re.M)
    return {"pacote": pacote, "commit": commit, "data": data, "pasta": pasta, "xhci": None, "n_blocos": int(cfg[1]), "amostras_por_bloco": int(cfg[2]),
            "taxa_hz": int(cfg[3]), "orcamento_us": int(cfg[4]), "plataforma": "Raspberry Pi 500 (rig sim no LeanOS)",
            "percentil_def": "posto_mais_proximo (igual ao rig)", "plugins": out, "verificacoes_ok": ok,
            "criterio_octave": "pior bloco > 50% do orcamento OU qualquer bloco > 100% = FALHA (pre-registrado 2026-12-05)",
            "resultado": t.splitlines()[0]}

RE_CUSTO = r"^INFO (?:plugin|resamp|cadeia): (.*?): media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us,(?: p99,9 ([\d.]+) us,)? pior ([\d.]+) us \(([\d.]+)% do bloco\); blocos acima de 50%: (\d+), acima de 100%: (\d+) \(N (\d+)\)"


def _custos(t):
    return [{"nome": m[1], "media_us": float(m[2]), "p50_us": float(m[3]), "p99_us": float(m[4]), "p999_us": float(m[5]) if m[5] else None, "pior_us": float(m[6]),
             "pior_pct_do_bloco": float(m[7]), "blocos_acima_50pct": int(m[8]), "blocos_acima_100pct": int(m[9]), "n_blocos": int(m[10])} for m in re.finditer(RE_CUSTO, t, re.M)]


def pacote_0203(base, pacote, commit, data):
    """#0203: plugins_custo_alt (octavesp, tunerlite), carga_real (custo por processo + `rig lead` por carga) e resamp_pi; so o que a colheita mediu no Pi."""
    rd = lambda rel: io.open(f"{base}/{rel}", encoding="utf-8", errors="replace").read() if __import__("os").path.exists(f"{base}/{rel}") else ""
    alt = rd("plugins_custo_alt/resultado.txt")
    comp = [{"plugin": m[1], "media_original_us": float(m[2]), "media_alternativo_us": float(m[3]), "pior_original_us": float(m[4]), "pior_alternativo_us": float(m[5]), "pct_do_pior_original": int(m[6])}
            for m in re.finditer(r"^INFO comparativo plugin: (.*?): media original ([\d.]+) us, alternativo ([\d.]+) us; pior original ([\d.]+) us, alternativo ([\d.]+) us \((\d+)% do pior original\)", alt, re.M)]
    cr = rd("carga_real/resultado.txt")
    proc = {}
    for m in re.finditer(r"^INFO (cadeia_c\w+|octave_c\w+): (INFO .*)$", cr, re.M):
        c = _custos(m[2])
        if c:
            proc[m[1]] = c[0]
    rl = re.compile(r"RESUMO lead ([\d.]+) tardio: mediana ([\d.]+) min ([\d.]+) max ([\d.]+) jitter ([\d.]+) ms, perdas (\d+)/(\d+), erros ([+-]?\d+), underruns ([+-]?\d+), gap_audio (\d+) us \(>5ms: (\d+), >20ms: (\d+)\), pico ([-\d.]+)\.\.([-\d.]+) dBFS")
    nomes = {"c0": "0 processos (referencia)", "c1": "1 cadeia NAM Full+IR", "c2": "2 cadeias", "c3": "3 cadeias", "c4": "2 cadeias + octave +7 st"}
    lead = {}
    for c, nome in nomes.items():
        L = [{"lead_us": float(m[1]) * 1000 if float(m[1]) < 10 else float(m[1]), "mediana_ms": float(m[2]), "jitter_ms": float(m[5]), "perdas": int(m[6]), "cliques": int(m[7]), "erros": int(m[8]), "underruns": int(m[9]),
              "gap_audio_us": int(m[10]), "pausas_acima_5ms": int(m[11]), "pico_min_dbfs": float(m[13]), "pico_max_dbfs": float(m[14])} for m in rl.finditer(rd(f"carga_real/{c}/lead.txt"))]
        lead[c] = {"carga": nome, "passos": L}
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)", "orcamento_bloco64_48k_us": 1333,
            "plugins_custo_alt": {"resultado": alt.splitlines()[0] if alt else None, "alternativos": _custos(alt), "comparativo": comp},
            "carga_real": {"resultado": cr.splitlines()[0] if cr else None, "processos": proc, "lead": lead,
                           "nota": "o nivel de pico muda entre cargas (-34,9..-22,7 dBFS em 0 e 2 cadeias; -20,5 dBFS nas demais); a margem sobre o ruido acompanha o sinal de entrada"},
            "resamp_pi": {"resultado": rd("resamp_pi/resultado.txt").splitlines()[0] if rd("resamp_pi/resultado.txt") else None, "casos": _custos(rd("resamp_pi/resultado.txt")),
                          "nota": "so custo; o atraso do reamostrador nao foi medido neste pacote (1,44 ms q1 e 0,46 ms q0 sao do prototipo no PC)"}}

RE_BLOCO = (r"^INFO (?:plugin: )?(.*?): media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us,(?: p99,9 ([\d.]+) us,)? pior ([\d.]+) us \(([\d.]+)% do bloco\); "
            r"blocos acima de 50%: (\d+), acima de 100%: (\d+) \(N (\d+)\)")


def _custos_bloco(t):
    return [{"nome": m[1], "media_us": float(m[2]), "p50_us": float(m[3]), "p99_us": float(m[4]), "p999_us": float(m[5]) if m[5] else None, "pior_us": float(m[6]),
             "pior_pct_do_bloco": float(m[7]), "n_blocos": int(m[10])} for m in re.finditer(RE_BLOCO, t, re.M) if not m[1].startswith("comparativo")]


def pacote_0206(base, pacote, commit, data):
    """#0206 (NAM + IR): degraus D0-D3 (integridade, custo no laco), custo por tamanho de bloco, carga_real_b6 e plugins_custo_alt_b6.
    So o medido. Os degraus NAO tem round trip (p50): quase todos os passos foram FALHA; so o custo no laco (rig sim embutido) e o direto_p50 dos passos integros ficam."""
    import csv, statistics
    rd = lambda rel: io.open(f"{base}/{rel}", encoding="utf-8", errors="replace").read() if os.path.exists(f"{base}/{rel}") else ""
    rows = []
    p = f"{base}/nam/real/degraus.csv"
    if os.path.exists(p):
        rows = list(csv.DictReader(io.open(p, encoding="utf-8", newline="")))
    num = lambda s: None if (s or "").strip() in ("", "N/A") else float(s)
    g = {}
    for r in rows:
        g.setdefault((r["degrau"], r["config"], round(float(r["carga_us_mf"]), 2)), []).append(r)
    d0 = {(cf, c): statistics.median([num(x["custo_p99_9_us"]) for x in v if num(x["custo_p99_9_us"]) is not None])
          for (d, cf, c), v in g.items() if d == "D0" and any(num(x["custo_p99_9_us"]) is not None for x in v)}
    degr = []
    for (d, cf, c), v in sorted(g.items()):
        c999 = [num(x["custo_p99_9_us"]) for x in v if num(x["custo_p99_9_us"]) is not None]
        cmax = [num(x["custo_max_us"]) for x in v if num(x["custo_max_us"]) is not None]
        dr = [num(x["direto_p50_us"]) for x in v if num(x["direto_p50_us"]) is not None and x["integro"] == "OK"]
        m = statistics.median(c999) if c999 else None
        degr.append({"degrau": d, "config": cf, "carga_us_mf": c, "passos": len(v), "integros": sum(1 for x in v if x["integro"] == "OK"),
                     "com_p50": sum(1 for x in v if x["integro"] == "OK" and num(x["p50_us"]) is not None),
                     "custo_p99_9_mediana_us": m, "custo_liquido_menos_d0_us": (m - d0[(cf, c)]) if m is not None and (cf, c) in d0 else None,
                     "custo_max_pior_us": max(cmax) if cmax else None, "direto_p50_mediana_us": statistics.median(dr) if dr else None})
    rel = rd("nam/real/relatorio.txt")
    causas = dict(Counter(m[1] for m in re.finditer(r"^/dados/testes/nam/real/d\w+?r\d+: FALHA (\w+):", rel, re.M)))
    bloco = {}
    for b in (6, 12, 24, 48, 64):
        bloco[f"b{b}"] = _custos_bloco(rd(f"plugins_custo_bloco/b{b}/resultado.txt"))
    cr = rd("carga_real_b6/resultado.txt")
    proc = {}
    for m in re.finditer(r"^INFO ((?:cadeia|octave)_c\w+): INFO (?:cadeia|plugin): (.*)$", cr, re.M):
        c = _custos_bloco("INFO " + m[2])
        if c:
            proc[m[1]] = c[0]
    rl = re.compile(r"RESUMO lead ([\d.]+) tardio: mediana ([\d.]+) min ([\d.]+) max ([\d.]+) jitter ([\d.]+) ms, perdas (\d+)/(\d+), erros ([+-]?\d+), underruns ([+-]?\d+), gap_audio (\d+) us \(>5ms: (\d+), >20ms: (\d+)\)")
    lead = {}
    for c in ("c0", "c1", "c2", "c3", "c4"):
        lead[c] = [{"mediana_ms": float(m[2]), "jitter_ms": float(m[5]), "perdas": int(m[6]), "cliques": int(m[7]), "erros": int(m[8]), "underruns": int(m[9]),
                    "gap_audio_us": int(m[10]), "pausas_acima_5ms": int(m[11])} for m in rl.finditer(rd(f"carga_real_b6/{c}/lead.txt"))]
    alt = rd("plugins_custo_alt_b6/resultado.txt")
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "orcamento_bloco6_48k_us": 125,
            "degraus": {"resultado": rd("nam/resultado.txt").splitlines()[0] if rd("nam/resultado.txt") else None, "passos_de_dados": len(rows),
                        "falhas": sum(1 for r in rows if r["integro"] != "OK"), "causas_falha_por_sessao": causas, "celulas": degr,
                        "nota": "sem round trip (p50 N/A) em todos os passos; o custo inclui a carga sintetica (D0 com 62,5 us/mf marca ~63 us): usar custo_liquido_menos_d0_us"},
            "custo_bloco": {"plataforma_bloco": "rig sim 48 kHz, N 20000 por board", "por_bloco": bloco},
            "carga_real_b6": {"resultado": cr.splitlines()[0] if cr else None, "processos": proc, "lead": lead},
            "plugins_custo_alt_b6": {"resultado": alt.splitlines()[0] if alt else None, "alternativos": _custos_bloco(alt)}}


def pacote_0208(base, pacote, commit, data):
    """#0208: reamostrador q2 no Pi (custo), custo da reverb por bloco, custo_oito_b6 / custo_d3_b6 (rig sim, bloco 6) e integridade dos degraus do `oito`.
    So o medido. O degraus do oito herda assentar=off (H-out do Player): sem round trip, nao usado; o custo_p99_9 do D8 e constante (512 us), provavel teto do estimador."""
    import csv
    rd = lambda rel: io.open(f"{base}/{rel}", encoding="utf-8", errors="replace").read() if os.path.exists(f"{base}/{rel}") else ""
    sim = {}
    for nome, rel in (("oito_b6", "oito/sim_b6/resultado.txt"), ("d3_b6", "oito/sim_d3_b6/resultado.txt")):
        t = rd(rel)
        c = _custos_bloco(t)
        m = re.search(r"blocos acima de 50%: (\d+), acima de 100%: (\d+)", t)
        if c:
            c[0].update({"blocos_acima_50pct": int(m[1]), "blocos_acima_100pct": int(m[2])})
        sim[nome] = c[0] if c else None
    rows = []
    p = f"{base}/oito/real/degraus.csv"
    if os.path.exists(p):
        rows = list(csv.DictReader(io.open(p, encoding="utf-8", newline="")))
    integ = {}
    for r in rows:
        d = integ.setdefault(r["degrau"], {"passos": 0, "integros": 0, "com_p50": 0})
        d["passos"] += 1
        if r["integro"] == "OK":
            d["integros"] += 1
            d["com_p50"] += r["p50_us"] not in ("", "N/A")
    c999 = sorted({float(r["custo_p99_9_us"]) for r in rows if r["degrau"] == "D8" and r["custo_p99_9_us"] not in ("", "N/A")})
    rel = rd("oito/real/relatorio.txt")
    causas = dict(Counter(m[1] for m in re.finditer(r"^/dados/testes/oito/real/d\w+?r\d+: FALHA (\w+):", rel, re.M)))
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "resamp_q2": {"resultado": rd("resamp_q2_pi/resultado.txt").splitlines()[0] if rd("resamp_q2_pi/resultado.txt") else None, "casos": _custos_bloco(rd("resamp_q2_pi/resultado.txt")),
                          "nota": "so custo (N=20000 blocos de 64 amostras da taxa alta); a latencia de ida e volta nao foi medida no Pi (referencia do PC: pico 104 us, centroide 144 us; alvo < 499 us)"},
            "reverb_custo_bloco": {"resultado": rd("reverb_custo_bloco/resultado.txt").splitlines()[0] if rd("reverb_custo_bloco/resultado.txt") else None,
                                   "por_bloco": {f"b{b}": _custos_bloco(rd(f"reverb_custo_bloco/b{b}/resultado.txt")) for b in (6, 12, 24, 48, 64)}},
            "oito_sim_b6": sim,
            "oito_degraus": {"passos_de_dados": len(rows), "falhas": sum(1 for r in rows if r["integro"] != "OK"), "causas_falha_por_sessao": causas, "por_degrau": integ,
                             "custo_p99_9_d8_valores_us": c999,
                             "nota": "sem round trip (assentar=off, H-out do Player); custo_p99_9 do D8 constante, provavel teto do estimador: nao e medida do custo"}}


def pacote_0210(base, pacote, commit, data):
    """#0210 (plano irf): IR em 17 formatos. Custo e latencia declarada por IR (rig sim, bloco 6), e o round trip do laco real (D0 e F01..F16) com assentar OK e ac=1.
    So o medido. Celulas de 44,1 e 88,2 kHz rodaram antes da decisao 'so 48/96/192 kHz': ficam marcadas como fora do escopo."""
    import csv, statistics as st
    rd = lambda rel: io.open(f"{base}/{rel}", encoding="utf-8", errors="replace").read() if os.path.exists(f"{base}/{rel}") else ""
    res = rd("ir_formatos/resultado.txt")
    mapa = {}
    for m in re.finditer(r"^INFO mapa_(f\d+): ([\d,]+)k (\w+) (mono|est)(?: (\d+) ms)?(?: ([a-z ]+))?\s*$", res, re.M):
        mapa[m[1].upper()] = {"taxa_arquivo_khz": m[2], "formato": m[3], "canais": "mono" if m[4] == "mono" else "estereo",
                              "comprimento_ms": int(m[5]) if m[5] else None, "escopo": m[2] not in ("44,1", "88,2"), **({"obs": m[6].strip()} if m[6] else {})}
    sim_t = rd("ir_formatos/sim_b6/resultado.txt")
    lat = {m[1].upper(): int(m[2]) for m in re.finditer(r"^INFO latencia (f\d+): declarada (\d+) amostras", sim_t, re.M)}
    sim = {}
    for c in _custos_bloco(sim_t):
        z = c["nome"].upper()
        sim[z] = dict(c, latencia_declarada_amostras=lat.get(z), **{k: v for k, v in mapa.get(z, {}).items()})
    rows = []
    p = f"{base}/ir_formatos/real/degraus.csv"
    if os.path.exists(p):
        rows = list(csv.DictReader(io.open(p, encoding="utf-8", newline="")))
    num = lambda x: None if x in ("", "N/A") else float(x)
    integ = {}
    for r in rows:
        d = integ.setdefault(r["degrau"], {"passos": 0, "integros": 0, "com_p50": 0})
        d["passos"] += 1
        if r["integro"] == "OK":
            d["integros"] += 1
            d["com_p50"] += num(r["p50_us"]) is not None
    ok = [r for r in rows if r["integro"] == "OK" and num(r["p50_us"]) is not None]
    key = lambda r: (r["degrau"], r["config"], round(float(r["carga_us_mf"]), 2))
    g = {}
    for r in ok:
        g.setdefault(key(r), []).append(r)
    celulas = []
    d0 = {(r["config"], round(float(r["carga_us_mf"]), 2), r["chamada"]): num(r["p50_us"]) for r in ok if r["degrau"] == "D0"}
    for (z, cf, c), v in sorted(g.items()):
        dif = [num(r["p50_us"]) - d0[(cf, c, r["chamada"])] for r in v if (cf, c, r["chamada"]) in d0]
        celulas.append({"degrau": z, "config": cf, "carga_us_mf": c, "chamadas_integras": len(v), "n_cliques": sum(int(r["n_cliques"]) for r in v),
                        "p50_mediana_us": st.median(num(r["p50_us"]) for r in v), "p99_mediana_us": st.median(num(r["p99_us"]) for r in v),
                        "p50_menos_d0_mediana_us": st.median(dif) if dif else None,
                        "custo_p99_9_no_laco_mediana_us": st.median(num(r["custo_p99_9_us"]) for r in v)})
    idx = {(r["degrau"], r["config"], round(float(r["carga_us_mf"]), 2), r["chamada"]): r for r in ok}
    dif = {"p50": [], "p99": []}
    for (z, cf, c, k), a in idx.items():
        if cf == "s1n1" and z.startswith("F") and (z, "s2", c, k) in idx:
            b = idx[(z, "s2", c, k)]
            dif["p50"].append(num(b["p50_us"]) - num(a["p50_us"]))
            dif["p99"].append(num(b["p99_us"]) - num(a["p99_us"]))
    rel = rd("ir_formatos/real/relatorio.txt")
    causas = dict(Counter(f"{m[1].upper()}:{m[3]}" for m in re.finditer(r"^/dados/testes/ir_formatos/real/(f\d+)r(\d+): FALHA (\w+):", rel, re.M)))
    ass = [int(m[1]) for m in re.finditer(r"INFO assentar: assentar: OK, round trip (\d+) us", rel)]
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "mapa_formatos": mapa, "custo_ir_b6": sim,
            "degraus": {"passos_de_dados": len(rows), "integros": sum(1 for r in rows if r["integro"] == "OK"), "falhas": sum(1 for r in rows if r["integro"] != "OK"),
                        "causas_falha_rodada": causas, "por_degrau": integ, "celulas": celulas,
                        "s2_menos_s1_us": {m: {"pares": len(v), "mediana": st.median(v), "min": min(v), "max": max(v)} for m, v in dif.items() if v},
                        "assentar_round_trip_us": {"rodadas": len(ass), "min": min(ass) if ass else None, "max": max(ass) if ass else None},
                        "lat_decl_am_valores": sorted({r["lat_decl_am"] for r in rows if "lat_decl_am" in r}),
                        "nota": "cadeia a 48 kHz em todas as celulas; p50 e p99 por chamada de 15 s (72 cliques), mediana das chamadas integras; celulas de 44,1/88,2 kHz (F01-F06, F12-F14) rodaram antes da decisao so 48/96/192 kHz; F17 so tem rig sim"}}


def pacote_0212(base, pacote, commit, data, anterior, imagem_txt):
    """#0212 (plano irf, 9 celulas): F18 (balao, 192 kHz) no rig sim, repeticao das IRs de 48/96 kHz contra o #0210 e o relogio do Pi. So o medido."""
    import statistics as st
    d = pacote_0210(base, pacote, commit, data)
    a = pacote_0210(anterior, 210, "8267de2", "2026-12-06")
    comuns = ["F07", "F08", "F09", "F10", "F11", "F15", "F16", "F17"]
    comp = {z: {"media_us": [a["custo_ir_b6"][z]["media_us"], d["custo_ir_b6"][z]["media_us"]],
                "p999_us": [a["custo_ir_b6"][z]["p999_us"], d["custo_ir_b6"][z]["p999_us"]],
                "pior_us": [a["custo_ir_b6"][z]["pior_us"], d["custo_ir_b6"][z]["pior_us"]]} for z in comuns if z in a["custo_ir_b6"] and z in d["custo_ir_b6"]}
    zs = {"D0", "F07", "F08", "F09", "F10", "F11", "F15", "F16"}
    ca = {(c["degrau"], c["config"], c["carga_us_mf"]): c for c in a["degraus"]["celulas"]}
    cb = {(c["degrau"], c["config"], c["carga_us_mf"]): c for c in d["degraus"]["celulas"]}
    dif = [cb[k]["p50_mediana_us"] - ca[k]["p50_mediana_us"] for k in cb if k in ca and k[0] in zs]
    i10 = sum(v["integros"] for k, v in a["degraus"]["por_degrau"].items() if k in zs and k != "D0")
    p10 = sum(v["passos"] for k, v in a["degraus"]["por_degrau"].items() if k in zs and k != "D0")
    i12 = sum(v["integros"] for k, v in d["degraus"]["por_degrau"].items() if k in zs and k != "D0")
    p12 = sum(v["passos"] for k, v in d["degraus"]["por_degrau"].items() if k in zs and k != "D0")
    log = io.open(f"{base}/autorun.log", encoding="utf-8", errors="replace").read() if os.path.exists(f"{base}/autorun.log") else ""
    ini = re.search(r"^== (\S+ \S+) boot", log, re.M)
    upt = re.findall(r"^\S+ \S+ .*sem progresso ha \d+ min, uptime (\S+), passo (\d+)", log, re.M)
    sess = {m[2]: {"inicio": m[1]} for m in re.finditer(r"^(\S+ \S+) testes: \d+/\d+ sessao \[(\w+)\]", log, re.M)}
    for m in re.finditer(r"^(\S+ \S+) testes: (\w+): terminou com codigo", log, re.M):
        sess.setdefault(m[2], {})["fim"] = m[1]
    img = io.open(imagem_txt, encoding="utf-8").readline().strip() if os.path.exists(imagem_txt) else None
    d["f18_balao"] = d["custo_ir_b6"].get("F18")
    d["comparacao_0210"] = {"irs": comuns, "custo_ir_b6_0210_0212": comp,
                            "passos_integros_7_irs": {"0210": f"{i10}/{p10}", "0212": f"{i12}/{p12}"},
                            "p50_celulas_0212_menos_0210_us": {"pares": len(dif), "mediana": st.median(dif), "min": min(dif), "max": max(dif), "com_modulo_ge_125": sum(1 for x in dif if abs(x) >= 125)}}
    d["relogio_pi"] = {"primeira_linha_autorun": ini[1] if ini else None, "imagem_cabecalho": img, "sessoes": sess, "avisos_sem_progresso": len(upt),
                       "passos_citados": sorted({int(p) for _, p in upt}),
                       "nota": "o relogio do Pi parte do carimbo da imagem + 3 h (UTC; hipotese); quando.txt registra o fim da sessao; so duracoes valem; o vigia avisou 'sem progresso' com o plano avancando (aviso espurio, hipotese: olha so a pasta de topo)"}
    return d


def pacote_0213(base, pacote, commit, data):
    """#0213 (sessoes semente, f18len, blocos): F18 cortada em 1000/2000/4000 ms e inteira (rig sim), custo de D3 e D8 por bloco 6/12/24/48 (rig sim) e degraus
    D0/D3/D8 x blocos com round trip no laco real (S1 bloco fixo, S2 bloco variavel, cargas 0 e 62,5 us/mf). So o medido; leituras ficam no report do Lab."""
    import csv, statistics as st
    rd = lambda rel: io.open(f"{base}/{rel}", encoding="utf-8", errors="replace").read() if os.path.exists(f"{base}/{rel}") else ""
    pat = (r"media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us, p99,9 ([\d.]+) us, pior ([\d.]+) us \(([\d.]+)% do bloco\); "
           r"blocos acima de 50%: (\d+), acima de 100%: (\d+) \(N (\d+)\)")
    mk = lambda m, o=0: {"media_us": float(m[1 + o]), "p50_us": float(m[2 + o]), "p99_us": float(m[3 + o]), "p999_us": float(m[4 + o]), "pior_us": float(m[5 + o]),
                         "pior_pct_bloco": float(m[6 + o]), "blocos_acima_50pct": int(m[7 + o]), "blocos_acima_100pct": int(m[8 + o]), "n_blocos": int(m[9 + o])}
    taps = {"1000": 48000, "2000": 96000, "4000": 192000, "7067": 339222}
    f18 = {}
    for e in (1, 2):
        for m in re.finditer(r"^INFO t(\d+): " + pat, rd(f"f18len/sim{e}/resultado.txt"), re.M):
            f18.setdefault(f"t{m[1]}", {"corte_ms": int(m[1]), "taps_48k": taps.get(m[1]), "execucoes": []})["execucoes"].append(mk(m, 1))
    cb = {}
    for m in re.finditer(r"^INFO custo_d(\d)_b(\d+): INFO [\w +]+?: " + pat, rd("blocos/resultado.txt"), re.M):
        v = mk(m, 2)
        v["orcamento_bloco_us"] = int(m[2]) / 6 * 125.0
        v["outlier_no_pior"] = v["pior_us"] > 10 * v["p999_us"]
        cb[f"{'D3' if m[1] == '3' else 'D8'}b{m[2]}"] = v
    rows = []
    p = f"{base}/blocos_hist/p0213/degraus.csv"
    if os.path.exists(p):
        rows = list(csv.DictReader(io.open(p, encoding="utf-8", newline="")))
    num = lambda x: None if x in ("", "N/A") else float(x)
    key = lambda r: (r["degrau"], r["config"], round(float(r["carga_us_mf"]), 2))
    ok = [r for r in rows if r["integro"] == "OK" and num(r["p50_us"]) is not None]
    tot, g = {}, {}
    for r in rows:
        t = tot.setdefault(key(r), [0, 0])
        t[0] += 1
        t[1] += r["integro"] == "OK"
    for r in ok:
        g.setdefault(key(r), []).append(r)
    ref0 = {(r["degrau"][2:], r["config"], round(float(r["carga_us_mf"]), 2), r["chamada"]): num(r["p50_us"]) for r in ok if r["degrau"].startswith("D0")}
    cel = []
    for k in sorted(tot):
        v = g.get(k, [])
        blo = k[0].split("b")[1]
        dif = [num(r["p50_us"]) - ref0[(f"b{blo}", k[1], k[2], r["chamada"])] for r in v if not k[0].startswith("D0") and (f"b{blo}", k[1], k[2], r["chamada"]) in ref0]
        aq = [num(r["aquec_p50_us"]) for r in v if num(r.get("aquec_p50_us", "")) is not None]
        cel.append({"degrau": k[0], "config": k[1], "carga_us_mf": k[2], "passos": tot[k][0], "integros": tot[k][1], "chamadas_com_p50": len(v),
                    "p50_mediana_us": st.median(num(r["p50_us"]) for r in v) if v else None, "p99_mediana_us": st.median(num(r["p99_us"]) for r in v) if v else None,
                    "p50_menos_d0_mediana_us": st.median(dif) if dif else None, "pares_menos_d0": len(dif),
                    "custo_p99_9_no_laco_mediana_us": st.median(num(r["custo_p99_9_us"]) for r in v) if v else None,
                    "aquec_p50_mediana_us": st.median(aq) if aq else None})
    idx = {key(r) + (r["chamada"],): r for r in ok}
    s2 = {}
    for (z, cf, c, k), a in idx.items():
        if cf == "s1n1" and (z, "s2", c, k) in idx:
            s2.setdefault(f"{z}|carga {c:g}", []).append(num(idx[(z, "s2", c, k)]["p50_us"]) - num(a["p50_us"]))
    hb2 = {}
    for (z, cf, c, k), a in idx.items():
        if z.startswith("D0") and z != "D0b6" and (("D0b6", cf, c, k) in idx):
            hb2.setdefault(f"{z}-D0b6|{cf}|carga {c:g}", []).append(num(a["p50_us"]) - num(idx[("D0b6", cf, c, k)]["p50_us"]))
    rel = rd("blocos/real/relatorio.txt")
    causas = dict(Counter(f"{m[1].upper()}:{m[3]}" for m in re.finditer(r"^/dados/testes/blocos/real/(d\w+?)r(\d+): FALHA (\w+):", rel, re.M)))
    rs = io.open(f"{base}/blocos/real/resumo.txt", "rb").read() if os.path.exists(f"{base}/blocos/real/resumo.txt") else b""
    alvo = b"D8b48 carga 0.00 PAREADO"
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "f18len_rig_sim_b6": f18, "custo_d3_d8_rig_sim": cb,
            "degraus": {"passos_de_dados": len(rows), "integros": sum(1 for r in rows if r["integro"] == "OK"), "falhas": sum(1 for r in rows if r["integro"] != "OK"),
                        "causas_falha_rodada": causas, "celulas": cel,
                        "s2_menos_s1_p50_us": {k: {"pares": len(v), "mediana": st.median(v), "min": min(v), "max": max(v)} for k, v in sorted(s2.items())},
                        "d0_bloco_x_menos_b6_p50_us": {k: {"pares": len(v), "mediana": st.median(v), "min": min(v), "max": max(v)} for k, v in sorted(hb2.items())},
                        "colunas_novas": ["bloco_quadros", "aquec_p50_us"]},
            "real_pareado": {"resumo_bytes": len(rs), "byte_da_linha_d8b48": rs.find(alvo), "buffer_do_grep_do_pi_bytes_lido_do_codigo": 16384,
                             "nota": "a linha existe no resumo.txt; hipotese: o grep do Pi le so os primeiros 16384 B (user/src/bin/sh.rs, TXTBUF), nao medido no Pi"},
            "nota": "S2 rodou tambem nos itens com NAM (config s2, sem s2na); P99,9 do laco do D8 = 512,0 us em todos os passos (provavel teto do estimador, hipotese H7 do Lab); "
                    "D8b24 tem 1 bloco de 46134 us no rig sim (outlier, 1 em 20000)"}


def pacote_0216(base, pacote, commit, data):
    """#0216 (semente, f18len, decomp, fronteira): F18 cortada em 5 cortes e inteira (rig sim), decomp do D8 por componente e bloco (rig sim), cadeias 1/2/4/6/8 no bloco 6
    (rig sim), D8 b24 repetido 2x e degraus D0/D4/D6/D8 x blocos 6/12/24 com round trip (histograma de custo do laco ate 2048 us). So o medido; leituras ficam no report do Lab."""
    import csv, glob, statistics as st
    rd = lambda rel: io.open(f"{base}/{rel}", encoding="utf-8", errors="replace").read() if os.path.exists(f"{base}/{rel}") else ""
    pat = (r"media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us, p99,9 ([\d.]+) us, pior ([\d.]+) us \(([\d.]+)% do bloco\); "
           r"blocos acima de 50%: (\d+), acima de 100%: (\d+) \(N (\d+)\)")
    mk = lambda m, o=0: {"media_us": float(m[1 + o]), "p50_us": float(m[2 + o]), "p99_us": float(m[3 + o]), "p999_us": float(m[4 + o]), "pior_us": float(m[5 + o]),
                         "pior_pct_bloco": float(m[6 + o]), "blocos_acima_50pct": int(m[7 + o]), "blocos_acima_100pct": int(m[8 + o]), "n_blocos": int(m[9 + o])}
    taps = {"1000": 48000, "1500": 72000, "2000": 96000, "3000": 144000, "4000": 192000, "7067": 339222}
    f18 = {}
    for m in re.finditer(r"^INFO custo_t(\d+)_\d: INFO t\d+: " + pat, rd("f18len/resultado.txt"), re.M):
        f18.setdefault(f"t{m[1]}", {"corte_ms": int(m[1]), "taps_48k": taps.get(m[1]), "execucoes": []})["execucoes"].append(mk(m, 1))
    dec = {}
    for b in (6, 12, 24, 48):
        for m in re.finditer(r"^INFO ([^:\n]+): " + pat, rd(f"decomp/sim_b{b}/resultado.txt"), re.M):
            v = mk(m, 1)
            v["outlier_no_pior"] = v["pior_us"] > 10 * v["p999_us"]
            dec.setdefault(m[1], {})[f"b{b}"] = v
    fr = {}
    for d in sorted(glob.glob(f"{base}/fronteira/sim_*/resultado.txt")):
        nome = os.path.basename(os.path.dirname(d))[4:]
        for m in re.finditer(r"^INFO ([^:\n]+): " + pat, io.open(d, encoding="utf-8", errors="replace").read(), re.M):
            fr.setdefault(nome, {})[m[1]] = mk(m, 1)
    gaps = []
    for f in sorted(glob.glob(f"{base}/decomp/sim_b*/resultado.txt") + glob.glob(f"{base}/fronteira/sim_*/resultado.txt") + glob.glob(f"{base}/fronteira/real/d*/resultado.txt")):
        t = io.open(f, encoding="utf-8", errors="replace").read()
        g = re.search(r"^INFO gap_audio: gaps>5ms \(ms_desde_boot:gap_us\):(.*)$", t, re.M)
        w = re.search(r"^INFO gravacoes_dados: (\d+) gravacoes do rig; ultimas \(ms_desde_boot:duracao_ms:bytes\):(.*?)\(agora (\d+) ms\)", t, re.M)
        if not g or not w:
            continue
        gr = [(int(a), int(b)) for a, b, _ in re.findall(r"(\d+):(\d+):(\d+)", w[2])]
        for T, G in ((int(a), int(b)) for a, b in re.findall(r"(\d+):(\d+)", g[1])):
            if 40000 <= G <= 50000:
                ini = T - G / 1000
                test = bool(gr) and ini >= gr[0][0]
                gaps.append({"resultado": os.path.relpath(os.path.dirname(f), base).replace(os.sep, "/"), "instante_ms": T, "duracao_ms": G / 1000,
                             "gravacoes_no_resultado": int(w[1]), "testavel": test,
                             "inicio_menos_fim_da_gravacao_mais_proxima_ms": round(min((ini - (a + d) for a, d in gr), key=abs)) if test else None})
    rows = []
    p = f"{base}/fronteira_hist/p0216/degraus.csv"
    if os.path.exists(p):
        rows = list(csv.DictReader(io.open(p, encoding="utf-8", newline="")))
    num = lambda x: None if x in ("", "N/A", None) else float(x)
    key = lambda r: (r["degrau"], r["config"], round(float(r["carga_us_mf"]), 2))
    ok = [r for r in rows if r["integro"] == "OK" and num(r["p50_us"]) is not None]
    tot, g2 = {}, {}
    for r in rows:
        t = tot.setdefault(key(r), [0, 0])
        t[0] += 1
        t[1] += r["integro"] == "OK"
    for r in ok:
        g2.setdefault(key(r), []).append(r)
    ref0 = {(r["degrau"][2:], r["config"], round(float(r["carga_us_mf"]), 2), r["chamada"]): num(r["p50_us"]) for r in ok if r["degrau"].startswith("D0")}
    cel = []
    for k in sorted(tot):
        v = g2.get(k, [])
        blo = k[0].split("b")[1]
        dif = [num(r["p50_us"]) - ref0[(f"b{blo}", k[1], k[2], r["chamada"])] for r in v if not k[0].startswith("D0") and (f"b{blo}", k[1], k[2], r["chamada"]) in ref0]
        todos = [r for r in rows if key(r) == k]
        c999 = [num(r["custo_p99_9_us"]) for r in todos if num(r["custo_p99_9_us"]) is not None]
        cmx = [num(r["custo_max_us"]) for r in todos if num(r["custo_max_us"]) is not None]
        cel.append({"degrau": k[0], "config": k[1], "carga_us_mf": k[2], "passos": tot[k][0], "integros": tot[k][1], "chamadas_com_p50": len(v),
                    "p50_mediana_us": st.median(num(r["p50_us"]) for r in v) if v else None, "p99_mediana_us": st.median(num(r["p99_us"]) for r in v) if v else None,
                    "p50_menos_d0_mediana_us": st.median(dif) if dif else None, "pares_menos_d0": len(dif),
                    "custo_p99_9_no_laco_mediana_us": st.median(c999) if c999 else None, "custo_max_pior_us": max(cmx) if cmx else None})
    resumo1 = (rd("fronteira/real/resumo.txt").splitlines() or [""])[0]
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "f18len_rig_sim_b6": f18, "decomp_rig_sim": dec, "fronteira_rig_sim": fr,
            "degraus": {"passos_de_dados": len(rows), "integros": sum(1 for r in rows if r["integro"] == "OK"), "falhas": sum(1 for r in rows if r["integro"] != "OK"),
                        "primeira_linha_resumo": resumo1, "celulas": cel},
            "intervalos_kernel_40_50ms": gaps,
            "nota": "histograma de custo do laco ate 2048 us (no #0213 ia ate 512 us); gap_audio guarda os ultimos 16 intervalos > 5 ms e gravacoes_dados as ultimas gravacoes do rig: "
                    "so da para cruzar quando o intervalo cai depois da primeira gravacao listada; so 48 kHz"}


def pacote_0217(base, pacote, commit, data):
    """#0217 (semente, escala): `rig sim` a 48 kHz, 2 execucoes independentes (sim_r1_b*, sim_r2_b*) x blocos 6/12/24/48: nam1/2/3/4/6/8, ir8, ir8def, namir8, namir8def.
    Por celula: media, p50, p99, p99,9, pior, blocos > 50 % e > 100 % do prazo, N, e as linhas novas do Core (p95, p99,99, violacoes consecutivas, nucleo no inicio/fim, log).
    So o medido; o ajuste, as razoes e as hipoteses ficam no report do Lab."""
    import glob
    pat = (r"^INFO ([^:\n]+): media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us, p99,9 ([\d.]+) us, pior ([\d.]+) us \(([\d.]+)% do bloco\); "
           r"blocos acima de 50%: (\d+), acima de 100%: (\d+) \(N (\d+)\)")
    celulas = []
    for f in sorted(glob.glob(f"{base}/escala/sim_r*_b*/resultado.txt")):
        mr = re.search(r"sim_r(\d+)_b(\d+)", f.replace(os.sep, "/"))
        t = io.open(f, encoding="utf-8", errors="replace").read()
        cfg = re.search(r"^INFO config: N (\d+) blocos de (\d+) amostras, (\d+) Hz", t, re.M)
        extra = {m[1]: m[2] for m in re.finditer(r"^INFO extra ([^:\n]+): (.*)$", t, re.M)}
        nuc = {m[1]: m[2].strip() for m in re.finditer(r"^INFO nucleo ([^:\n]+): (.*)$", t, re.M)}
        lg = {m[1]: m[2].strip() for m in re.finditer(r"^INFO log ([^:\n]+): (.*)$", t, re.M)}
        for m in re.finditer(pat, t, re.M):
            ex = extra.get(m[1], "")
            g = lambda rx, tp=float: tp(re.search(rx, ex)[1]) if re.search(rx, ex) else None
            celulas.append({"board": m[1], "execucao": int(mr[1]), "bloco_amostras": int(mr[2]), "taxa_hz": int(cfg[3]) if cfg else 48000,
                            "media_us": float(m[2]), "p50_us": float(m[3]), "p99_us": float(m[4]), "p999_us": float(m[5]), "pior_us": float(m[6]),
                            "blocos_acima_50pct": int(m[8]), "blocos_acima_100pct": int(m[9]), "n_blocos": int(m[10]),
                            "p95_us": g(r"p95 ([\d.]+)"), "p9999_us": g(r"p99,99 ([\d.]+)"), "violacoes_maior_sequencia": g(r"maior sequencia (\d+)", int),
                            "violacoes_n_sequencias": g(r"(\d+) sequencias", int), "nucleo": nuc.get(m[1]), "log": lg.get(m[1])})
    ev = [c for c in celulas if c["pior_us"] >= 40000]
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "rig_sim_48k": celulas,
            "blocos_ge_40ms": {"limiar_us": 40000, "celulas": len(celulas), "com_evento": len(ev),
                               "por_bloco": {str(b): sum(1 for c in ev if c["bloco_amostras"] == b) for b in (6, 12, 24, 48)},
                               "tempo_execucao_somado_s_calculado": round(sum(c["n_blocos"] * c["media_us"] for c in celulas) / 1e6, 1)},
            "nota": "rig sim em 1 processo, 1 thread, cadeias em serie; interrupcoes N/D (o kernel nao expoe contador); log: 0 gravacoes do rig no /dados durante a medida; so 48 kHz"}


def pacote_0218(base, pacote, commit, data):
    """#0218 (multitaxa_sim): `rig sim` com o fluxo a 48/96/192 kHz; cenarios A (48 nativo), B (96), C (192), D (transporte 192, DSP a 48 pelo reamostrador q2).
    Por celula (board x bloco): media, p50, p99, p99,9, pior, blocos > 50 % e > 100 % do prazo do item (bloco/taxa), N, prazo, e as linhas do Core
    (p95, p99,99, violacoes consecutivas, nucleo, log, latencia declarada, dsp). So o medido; razoes e hipoteses ficam no report do Lab.
    NAO foi medido: round trip no laco real nem latencia do reamostrador (a latencia e a declarada pelo plugin)."""
    import glob
    pat = (r"^INFO ([^:\n]+): media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us, p99,9 ([\d.]+) us, pior ([\d.]+) us \(([\d.]+)% do bloco\); "
           r"blocos acima de 50%: (\d+), acima de 100%: (\d+) \(N (\d+)\)")
    celulas = []
    for f in sorted(glob.glob(f"{base}/multitaxa/sim_*_b*/resultado.txt")):
        t = io.open(f, encoding="utf-8", errors="replace").read()
        cfg = re.search(r"^INFO config: N (\d+) blocos de (\d+) amostras, (\d+) Hz, orcamento (\d+) us por bloco", t, re.M)
        extra = {m[1]: m[2] for m in re.finditer(r"^INFO extra ([^:\n]+): (.*)$", t, re.M)}
        nuc = {m[1]: m[2].strip() for m in re.finditer(r"^INFO nucleo ([^:\n]+): (.*)$", t, re.M)}
        lg = {m[1]: m[2].strip() for m in re.finditer(r"^INFO log ([^:\n]+): (.*)$", t, re.M)}
        lat = {m[1]: m[2].strip() for m in re.finditer(r"^INFO latencia ([^:\n]+): (.*)$", t, re.M)}
        dsp = {m[1]: m[2].strip() for m in re.finditer(r"^INFO dsp ([^:\n]+): (.*)$", t, re.M)}
        if not cfg:
            continue
        for m in re.finditer(pat, t, re.M):
            ex = extra.get(m[1], "")
            g = lambda rx, tp=float: tp(re.search(rx, ex)[1]) if re.search(rx, ex) else None
            celulas.append({"board": m[1], "cenario": m[1][0].upper(), "taxa_hz": int(cfg[3]), "bloco_amostras": int(cfg[2]), "prazo_us": int(cfg[4]),
                            "media_us": float(m[2]), "p50_us": float(m[3]), "p99_us": float(m[4]), "p999_us": float(m[5]), "pior_us": float(m[6]),
                            "blocos_acima_50pct": int(m[8]), "blocos_acima_100pct": int(m[9]), "n_blocos": int(m[10]),
                            "p95_us": g(r"p95 ([\d.]+)"), "p9999_us": g(r"p99,99 ([\d.]+)"), "violacoes_maior_sequencia": g(r"maior sequencia (\d+)", int),
                            "violacoes_n_sequencias": g(r"(\d+) sequencias", int), "nucleo": nuc.get(m[1]), "log": lg.get(m[1]),
                            "latencia_declarada": lat.get(m[1]), "dsp": dsp.get(m[1])})
    ev = [c for c in celulas if c["pior_us"] >= 40000]
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "multitaxa_rig_sim": celulas, "execucoes_por_celula": 1,
            "blocos_ge_40ms": {"limiar_us": 40000, "celulas": len(celulas), "com_evento": len(ev),
                               "tempo_execucao_somado_s_calculado": round(sum(c["n_blocos"] * c["media_us"] for c in celulas) / 1e6, 1)},
            "nota": "rig sim em 1 processo, 1 thread, cadeias em serie; so custo; round trip e latencia do reamostrador NAO medidos (latencia = declarada); 1 execucao por celula"}


def nucleo46_0224(base, pacote, commit, data):
    """#0224 (nucleo46, 4 boots A-D, cartao 128 GB): uma linha por execucao de 600 s (nucleo46_execucoes.csv) e os blocos >= 40 ms datados (nucleo46_eventos.csv).
    So o medido pelo rig; classes, hipoteses e criterios ficam em lab/docs/NUCLEO46_CRITERIOS.md. O CSV de eventos guarda no maximo 4096 blocos por execucao."""
    import csv
    pasta = base + "/nucleo46_hist/"
    ex = []
    with io.open(pasta + "nucleo46_execucoes.csv", encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            ex.append({"boot": r["boot"], "plano": r["plano"], "board": r["board"], "condicao": r["condicao"], "observadores": r["observadores"],
                       "nucleo_real_ini": r["nucleo_real_ini"], "nucleo_real_fim": r["nucleo_real_fim"], "duracao_s": float(r["duracao_s"]),
                       "desde_boot_s_inicio": float(r["desde_boot_s_inicio"]), "n_gt125us": int(r["n_gt125us"]), "n_gt1ms": int(r["n_gt1ms"]),
                       "n_gt5ms": int(r["n_gt5ms"]), "n_gt10ms": int(r["n_gt10ms"]), "n_ge40ms": int(r["n_ge40ms"]), "pior_us": float(r["pior_us"]),
                       "cartao_id": r["cartao_id"]})
    ev = []
    with io.open(pasta + "nucleo46_eventos.csv", encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            if float(r["duracao_us"]) >= 40000:
                ev.append({"boot": r["boot"], "plano": r["plano"], "board": r["board"], "condicao": r["condicao"], "observadores": r["observadores"],
                           "nucleo_real": r["nucleo_real"], "duracao_us": float(r["duracao_us"]), "desde_boot_s": float(r["desde_boot_s"]),
                           "desde_plano_s": float(r["desde_plano_s"])})
    return {"pacote": pacote, "commit": commit, "data": data, "unidades": {"duracao_s": "s", "duracao_us": "us", "pior_us": "us", "desde_boot_s": "s (uptime)"},
            "execucoes": ex, "blocos_ge40ms": ev}


def pacote_0219(base, pacote, commit, data):
    """#0219: sessao `longos` (ir8def e namir8, bloco 6, 48 kHz: N 20000 + 60 s datando cada bloco >= 40 ms em cntpct) e sessao `decomp_rt`
    (round trip da cadeia vazia com traco T1..T10; 48/96/192 kHz x guarda 0/250 us x bloco de 1 e 2 microquadros; 4 passos de 10 s por modo S1/S2).
    So o medido: por passo, round trip p50/p99, direto p50 e a mediana de T10-T1 (dentro do Pi) e T8-T1; o `fora` e as hipoteses ficam no report do Lab."""
    import glob
    import statistics as st
    lg = {}
    arq = f"{base}/longos/sim_b6/resultado.txt"
    if os.path.exists(arq):
        t = io.open(arq, encoding="utf-8", errors="replace").read()
        for m in re.finditer(r"^INFO tempo (\S+): (\d+) blocos >= 40 ms em ([\d.]+) s \((\d+) blocos, pior ([\d.]+) ms\); nucleo (\d+) no inicio, (\d+) no fim; (\d+) gravacoes do rig", t, re.M):
            ev = [(float(x[1]), float(x[2]), int(x[3])) for x in re.finditer(r"^INFO longo_t " + m[1] + r" \d+: cntpct \d+ \(\+([\d.]+) ms\), ([\d.]+) ms, nucleo (\d+)", t, re.M)]
            ml = re.search(r"^INFO longos " + m[1] + r": (\d+) blocos >= 40 ms em ([\d.]+) s de execucao da medida \(N (\d+)\)", t, re.M)
            mc = re.search(r"^INFO " + m[1] + r": media ([\d.]+) us, p50 ([\d.]+) us, p99 ([\d.]+) us, p99,9 ([\d.]+) us, pior ([\d.]+) us .*?acima de 100%: (\d+) \(N (\d+)\)", t, re.M)
            lg[m[1]] = {"duracao_s": float(m[3]), "blocos": int(m[4]), "eventos_ge_40ms": int(m[2]), "pior_ms": float(m[5]), "nucleo_inicio": int(m[6]), "nucleo_fim": int(m[7]),
                        "gravacoes_rig": int(m[8]), "eventos": [{"instante_ms": e[0], "duracao_ms": e[1], "nucleo": e[2]} for e in ev],
                        "celula_n20000": ({"eventos": int(ml[1]), "execucao_s": float(ml[2]), "N": int(ml[3])} if ml else None),
                        "custo_us": ({"media": float(mc[1]), "p50": float(mc[2]), "p99": float(mc[3]), "p999": float(mc[4]), "pior": float(mc[5]), "blocos_acima_100pct": int(mc[6]), "N": int(mc[7])} if mc else None)}
    pat = re.compile(r"^lead (\d+) us bloco (fixo|var\w*) (aquecimento|par (\d+)).*?cliques (\d+) .*?direto min \d+ p50 (\d+).*?pela cadeia min \d+ p50 (\d+) p95 (\d+) p99 (\d+)", re.M)
    passos = []
    for d in sorted(glob.glob(f"{base}/decomp_rt/g*_*_b*")):
        mm = re.search(r"g(\d+)_(\d+)_b(\d+)$", d.replace(os.sep, "/"))
        vp = os.path.join(d, "varre_parcial.txt")
        if not mm or not os.path.exists(vp):
            continue
        ps = list(pat.finditer(io.open(vp, encoding="utf-8", errors="replace").read()))
        trs = sorted(glob.glob(os.path.join(d, "traco_*.txt")))
        if len(ps) != len(trs):
            continue
        for p, f in zip(ps, trs):
            if p[3] == "aquecimento":
                continue
            v = []
            for ln in io.open(f, encoding="utf-8", errors="replace").read().splitlines():
                if ln.startswith("#") or "|" not in ln:
                    continue
                tt = ln.split("|")[1].split()
                if len(tt) >= 10:
                    v.append((int(tt[0]), int(tt[8]), int(tt[9])))
            if v:
                passos.append({"guarda_us": int(mm[1]), "taxa_hz": int(mm[2]), "bloco_amostras": int(mm[3]), "modo": "S1" if p[2] == "fixo" else "S2", "par": int(p[4]),
                               "cliques": int(p[5]), "rt_p50_us": int(p[7]), "rt_p95_us": int(p[8]), "rt_p99_us": int(p[9]), "direto_p50_us": int(p[6]),
                               "n_tracos": len(v), "t10_menos_t1_p50_us": st.median([x[2] - x[0] for x in v]), "t8_menos_t1_p50_us": st.median([x[1] - x[0] for x in v])})
    return {"pacote": pacote, "commit": commit, "data": data, "plataforma": "Raspberry Pi 500 (rig no LeanOS)", "percentil_def": "posto_mais_proximo (igual ao rig)",
            "longos_b6_48k": lg, "decomp_rt_passos": passos,
            "nota": "1 boot, 1 abertura por taxa; passo de 10 s (4 por modo, aquecimento descartado); resolucao do round trip e de T 125 us; ticks de 100 Hz do kernel N/D; interrupcoes N/D"}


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
# regra do usuario (2026-12-04): medida e dado; leitura e hipotese. O "status" fica como chave de maquina (o site valida
# confirmado/indicio/invalido); o texto para gente e o "rotulo", sempre "hipotese (sustentada por ...)".
for r in regs:
    k = (r["taxa_hz"], r["guarda_us"])
    if r["status"] == "invalido":
        r["rotulo"] = "invalido (medida descartada)"
        continue
    if not r["estavel"]:
        r["rotulo"] = f"hipotese de instabilidade (sustentada por 1 rodada de {r['cliques']} cliques)"
        continue
    base = []
    if len(pac[k]) >= 2:
        base.append(f"estavel em {len(pac[k])} pacotes (" + ", ".join(f"#{x:04d}" for x in sorted(pac[k])) + ")")
    if k in rep:
        base.append("ponto repetido no mesmo pacote")
    base.append(f"{r['cliques']} cliques nesta rodada")
    r["rotulo"] = "hipotese de patamar reprodutivel (sustentada por " + "; ".join(base) + ")"
out = {
    "schema": 1, "gerado": "2026-12-04", "interface": "PreSonus Quantum ES 2",
    "metodo": {
        "rig": "usuario", "kernel": "normal", "cadeia": "vazia (passa-direto, sem DSP)", "tela": "desligada",
        "loopback": "saida principal 1 -> entrada 1", "bloco": "1 microquadro USB (125 us)", "usb": "2.0 high-speed",
    },
    "medidas": regs,
    "ab_bloco": ab_bloco("out/testes/20261204-160332/rig_p2", 178, "b2a9602", "2026-12-04"),
    "aberturas": aberturas(179, "1de9169", "2026-12-04"),
    # P2b (#0181): A/B com ordem alternada, aquecimento marcado, integridade e (nas pastas g0) traco T0-T10; 10 s por passo
    "ab_bloco_p2b": ab_bloco("out/testes/20261204-184703/rig_p2b", 181, "63dd7ff", "2026-12-04", [("g0", 0, True), ("c0", 0, False)], 10.0),
    # P2c (#0182): atraso sintetico fixo por chamada, 0-250 us, S1 x S2, guarda 0
    "atraso_sintetico_p2c": atraso_sintetico("out/testes/20261204-191821/rig_p2c", 182, "884ef47", "2026-12-04"),
    # LCPC fase 1 (#0184, rig_lcpc1): 192 kHz, 3 aberturas com carga C2 (por microquadro) + 1 com C1 (por chamada); passos de 8,4 s.
    # A lista de cargas das aberturas C2 foi cortada pelo sh (argumento de script em 48 bytes e linha expandida em 256): rodou 0-120
    # subindo + um "12" (resto de "122"). DADO PARCIAL: nao e o resultado da fase 1 da LCPC (a repeticao com a grade completa e o rig_lcpc1b).
    "lcpc1": parcial(atraso_sintetico("out/testes/20261204-202317/rig_lcpc1", 184, "5cfe88d", "2026-12-04",
                              [("c2a", 192000, "c2a", "quadro"), ("c2b", 192000, "c2b", "quadro"), ("c2c", 192000, "c2c", "quadro"),
                               ("c1", 192000, "c1", "chamada")], "lcpc1", 8.4),
                     "dado parcial do #0184: a grade da LCPC fase 1 foi cortada pelo sh (11 cargas C2 x 1 passo por abertura, sem 122-126 nem "
                     "repeticoes na abertura); nao e o resultado da fase 1 e nao decide H2/H5/H6"),
    # LCPC fase 1 COMPLETA (#0189, rig_lcpc1b): reexecucao do #0184; 15 cargas C2 (0-126 us/mf) x 3 repeticoes (subindo, descendo,
    # subindo) na MESMA abertura x 3 aberturas + C1 de ligacao; 8,4 s e 37 cliques por passo; 287 passos de tela, 282 de dados, todos colhidos.
    "lcpc1b": atraso_sintetico("out/testes/20261204-222549/rig_lcpc1b", 189, "a80c9c8", "2026-12-04",
                               [("c2a", 192000, "c2a", "quadro"), ("c2b", 192000, "c2b", "quadro"), ("c2c", 192000, "c2c", "quadro"),
                                ("c1", 192000, "c1", "chamada")], "lcpc1b", 8.4, reps=True),
    # P4 etapa 1 (#0192, rig_lcpc2): cargas C2 0/100/120/123 us/mf, 2 passos de 30 s por variante (S1/S2 alternados na mesma abertura),
    # 124 como controle negativo e 0 depois dele (recuperacao); 3 aberturas; 147 cliques por passo; 60 passos de dados, todos colhidos.
    "lcpc2": lcpc2(atraso_sintetico("out/testes/20261205-113525/rig_lcpc2", 192, "823de60", "2026-12-05",
                                    [("a1", 192000, "a1", "quadro"), ("a2", 192000, "a2", "quadro"), ("a3", 192000, "a3", "quadro")],
                                    "lcpc2", 30.0, reps=True)),
    # #0200 (rig_core1): rig_lcpc2 com os contadores de pacote do Core (IN ok/erro/missed/overrun, esperados x recebidos, OUT pendentes/erro/missed/underrun) por passo.
    # Mesma regua do #0192 (2 passos de 30 s por variante, cargas 0/100/120/123/124 us/mf, 2 aberturas a1/a2).
    "core1": lcpc2(core1(atraso_sintetico("out/testes/20261205-185735/rig_core1", 200, "d0df947", "2026-12-05",
                                    [("a1", 192000, "a1", "quadro"), ("a2", 192000, "a2", "quadro")],
                                    "core1", 30.0, reps=True), "out/testes/20261205-185735/rig_core1")),
    # #0201 (colheita 20261205-211941, pacote #0201): AutoConfig a 48 kHz (1 rodada, 101 passos) e custo dos plugins LOPS no Pi.
    # O commit do pacote #0201 nao esta registrado nos arquivos da colheita. rig_core1 e update desta pasta sao do #0200 (herdados) e NAO entram aqui.
    "autoconf48_0201": autoconf48("../os-pkgteste/out/testes/20261205-211941", 201, "nao-registrado", "2026-12-05", "out/testes/20261205-211941/autoconf/real"),
    "plugins_pi_0201": plugins_pi("../os-pkgteste/out/testes/20261205-211941", 201, "nao-registrado", "2026-12-05", "out/testes/20261205-211941/plugins_custo"),
    # #0202 (colheita 20261206-084913, pacote #0202, commit ab6c14b = pacote-96k): AutoConfig a 96 kHz (N = 12 amostras por microquadro) e custo dos plugins (12 casos).
    # Nada herdado: so autoconf/real e plugins_custo desta colheita (higiene: 0 arquivos de resultado iguais a colheita anterior, p50 dos cliques = patamares.txt em todos os passos).
    "autoconf96_0202": autoconf48("out/testes/20261206-084913", 202, "ab6c14b", "2026-12-06", "out/testes/20261206-084913/autoconf/real", 96000, 12),
    # #0200 (colheita 20261205-185735, pacote #0200, commit d0df947): o autoconf tambem rodou a 192 kHz (N = 24 amostras/mf), 94 passos; esta colheita nao tem patamares.txt (integro calculado do csv).
    "autoconf192_0200": autoconf48("out/testes/20261205-185735", 200, "d0df947", "2026-12-05", "out/testes/20261205-185735/autoconf/real", 192000, 24),
    "plugins_pi_0202": plugins_pi("out/testes/20261206-084913", 202, "ab6c14b", "2026-12-06", "out/testes/20261206-084913/plugins_custo"),
    # #0203 (colheita 20261206-092333, pacote #0203): plugins no Pi (12), variantes octavesp/tunerlite, carga real e reamostrador; so medido, nada herdado.
    "plugins_pi_0203": plugins_pi("out/testes/20261206-092333", 203, "nao-registrado", "2026-12-06", "out/testes/20261206-092333/plugins_custo"),
    "custo_pi_0203": pacote_0203("out/testes/20261206-092333", 203, "nao-registrado", "2026-12-06"),
    # #0206 (colheita 20261206-143247, pacote #0206, commit 7148859 = pacote-nam): degraus NAM+IR (sem round trip: 96 de 104 passos FALHA), custo por bloco 6-64, carga_real_b6, alt_b6.
    # Higiene: as 5 sessoes do plano tem pacote #0206 em quando.txt; autoconf/real desta colheita e herdado de 20261206-094413 e NAO entra aqui.
    "nam_0206": pacote_0206("../os-pkgteste/out/testes/20261206-143247", 206, "7148859", "2026-12-06"),
    # #0208 (colheita 20261206-154700, pacote #0208, commit df8f54e): resamp q2 no Pi, reverb por bloco, custo_oito_b6 e custo_d3_b6; degraus do oito so integridade.
    # Higiene: as 4 sessoes do plano tem pacote #0208 em quando.txt; autoconf/real e nam/ desta colheita sao restos de pacotes anteriores e NAO entram aqui.
    "oito_0208": pacote_0208("../os-pkgteste/out/testes/20261206-154700", 208, "df8f54e", "2026-12-06"),
    # #0210 (colheita 20261206-171541, pacote #0210, commit 8267de2): plano irf (semente + ir_formatos): custo e latencia declarada por IR (17 formatos) e round trip no laco real com assentar OK.
    # Higiene: as 2 sessoes do plano tem pacote #0210 em quando.txt; autoconf/real, nam/ e oito/ desta colheita sao restos de pacotes anteriores e NAO entram aqui.
    "irf_0210": pacote_0210("../os-pkgteste/out/testes/20261206-171541", 210, "8267de2", "2026-12-06"),
    # #0212 (colheita 20261206-175156, pacote #0212, commit 51c4746): plano irf com 9 celulas (F07-F11, F15-F18); F18 (balao, 192 kHz) so no rig sim; repeticao das IRs de 48/96 kHz contra o #0210; relogio do Pi.
    # Higiene: as 2 sessoes do plano tem pacote #0212 em quando.txt; autoconf/real, nam/ e oito/ sao restos de pacotes anteriores e NAO entram.
    "irf_0212": pacote_0212("../os-pkgteste/out/testes/20261206-175156", 212, "51c4746", "2026-12-06", "../os-pkgteste/out/testes/20261206-171541", "../os/historico/pacotes/p0212.txt"),
    # #0213 (colheita 20261206-195136, pacote #0213, commit fa5c20e): f18len (F18 cortada), custo de D3/D8 por bloco no rig sim e degraus D0/D3/D8 x blocos 6/12/24/48 com round trip; so 48 kHz (NAM).
    # Higiene: as 3 sessoes do plano tem pacote #0213 em quando.txt; blocos_hist/p0213 identico a blocos/real; nam/, oito/, ir_formatos/ e autoconf/ desta colheita sao restos e NAO entram.
    "blocos_0213": pacote_0213("../os-pkgteste/out/testes/20261206-195136", 213, "fa5c20e", "2026-12-06"),
    # #0216 (colheita 20261207-091005 em os/out/testes, pacote #0216, commit 173c891): f18len (5 cortes), decomp do D8 por bloco, fronteira (1-8 cadeias; D0/D4/D6/D8 x blocos 6/12/24), D8 b24 repetido e intervalos do kernel x gravacoes; so 48 kHz.
    # Higiene: as 4 sessoes do plano tem pacote #0216 em quando.txt; fronteira_hist/p0216 identico a fronteira/real; nam/, oito/, blocos/, ir_formatos/ e autoconf/ sao restos e NAO entram.
    "fronteira_0216": pacote_0216("../os/out/testes/20261207-091005", 216, "173c891", "2026-12-07"),
    # #0217 (colheita 20261207-101419 em os/out/testes, pacote #0217, commit 6fc1d0e): escala-1, rig sim, 2 execucoes x blocos 6/12/24/48; so 48 kHz.
    # Higiene: sessoes semente e escala com pacote #0217 em quando.txt; decomp/fronteira/blocos etc. da pasta sao restos de pacotes anteriores e NAO entram.
    "escala_0217": pacote_0217("../os/out/testes/20261207-101419", 217, "6fc1d0e", "2026-12-07"),
    # #0218 (colheita 20261207-102928 em os/out/testes, pacote #0218, commit dc2980b): multitaxa_sim A/B/C/D no rig sim, so custo.
    # Higiene: sessoes semente e multitaxa com pacote #0218 em quando.txt; as demais pastas sao restos de pacotes anteriores e NAO entram.
    "multitaxa_0218": pacote_0218("../os/out/testes/20261207-102928", 218, "dc2980b", "2026-12-07"),
    # #0219 (colheita 20261207-112313 em os/out/testes, pacote #0219, commit bc118a3): longos (ir8def e namir8 b6, 60 s datados) e decomp_rt (T1..T10, 48/96/192 kHz).
    # Higiene: sessoes semente, longos e decomp_rt com pacote #0219 em quando.txt; as demais pastas sao restos e NAO entram.
    "longos_decomp_rt_0219": pacote_0219("../os/out/testes/20261207-112313", 219, "bc118a3", "2026-12-07"),
    # #0219, 2o BOOT (colheita 20261207-115201 em os/out/testes, mesmo pacote #0219 gravado em cartao zerado; commit herdado do boot 1, nao reverificado): mesmas sessoes, 1 boot por chave.
    # Higiene: sessoes semente, longos e decomp_rt com pacote #0219 em quando.txt; 1 boot nao decide nada (unidade = boot).
    "boot2_0219": pacote_0219("../os/out/testes/20261207-115201", 219, "bc118a3", "2026-12-07"),
    # #0224 (colheita 20261207-230811 em os/out/testes, pacote #0224, commit 1688da7): nucleo46, 4 boots A-D x 3 condicoes x 2 boards (600 s), variante sem observadores e volta; cartao de 122070 MiB nos 4 boots.
    # Higiene: sessoes semente e nucleo46 com pacote #0224 em quando.txt/resumo.txt; o relogio do Pi difere do PC, usa-se o uptime.
    "nucleo46_0224": nucleo46_0224("../os/out/testes/20261207-230811", 224, "1688da7", "2026-12-07"),
}
s = json.dumps(out, ensure_ascii=False, indent=2)
io.open("docs/resultados_quantum.json", "w", encoding="utf-8", newline="\n").write(s + "\n")
ok = [r for r in regs if r["estavel"] and r["erros"] == r["underruns"] == r["perdas"] == 0 and r["status"] != "invalido"]
b = min(ok, key=lambda r: r["direto"]["p50"])
print(len(regs), b["id"], b["direto"], b["status"])
