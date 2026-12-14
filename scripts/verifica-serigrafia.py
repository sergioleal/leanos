"""Teste de pixels da vista 3 da cadeia: nada do que o app desenha por cima do corpo (botões com arco e ponteiro,
LED, etiqueta "desligado", placa pisável) pode cobrir serigrafia (nome, categoria, pictograma, filete, rótulos), e
nenhum desses elementos pode encostar em outro. Também confere que nenhum texto encosta em outro texto.

Entrada: as máscaras de serigrafia do blender-palco.py --mascara (uma cor de ID por objeto, em pixels de projeto,
com a margem R_PAD), e a geometria do make-pedaleira.py (a mesma que o app usa).

    python scripts/verifica-serigrafia.py --mascara C:/tmp/cad_ref/mascara [--png pasta] [--desc pedais.json]

Também confere os pedais genéricos (GENERICOS do blender-palco.py): as faixas reservadas aos textos que o app
escreve (marca `faixa:*` na máscara) contam como texto. Com --desc, confere os pedais descritos no JSON
(tools/pedal-render) em vez dos do app.

Sai com código 1 se algum pedal falhar. Folga exigida entre elementos: --folga (padrão 2 px de projeto).
"""
import argparse
import importlib.util
import math
import os
import sys

import numpy as np
from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("mp", os.path.join(AQUI, "make-pedaleira.py"))
mp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mp)

PAD = mp.R_PAD


def lista_palco(nome):
    """Lê uma lista (PLUGINS, GENERICOS) do blender-palco.py sem importar o bpy."""
    import ast
    src = open(os.path.join(AQUI, "blender-palco.py"), encoding="utf-8").read()
    for no in ast.parse(src).body:
        if isinstance(no, ast.Assign) and getattr(no.targets[0], "id", "") == nome:
            return ast.literal_eval(no.value)
    raise SystemExit(f"{nome} não achado no blender-palco.py")


PLUGINS = {p[0]: p for p in lista_palco("PLUGINS")}
GENERICOS = lista_palco("GENERICOS")


def disco(h, w, cx, cy, rx, ry):
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    return ((xx - cx) / rx) ** 2 + ((yy - cy) / ry) ** 2 <= 1.0


def botao(h, w, kx, ky):
    """Pegada do botão como o app o desenha: saia na base, corpo subindo até a tampa (deslocada para cima pela
    inclinação), arco de posição (trilha + brilho) em volta da base."""
    ci = math.cos(mp.R_INCL)
    r = mp.KNOB_D / 2
    sobe = 8.4e-3 * math.sin(mp.R_INCL) / 0.0003
    cx, cy = PAD + kx, PAD + ky
    m = np.zeros((h, w), bool)
    for t in np.linspace(0, 1, 9):
        m |= disco(h, w, cx, cy - sobe * t, r, r * ci)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    dx, dy = (xx - cx), (yy - cy) / ci
    rr = np.hypot(dx, dy)
    ang = np.degrees(np.arctan2(dx, -dy))
    meia = mp.ARCO_LARG  # meia largura do arco com o brilho
    m |= (np.abs(rr - mp.RAIO_ARCO) <= meia) & (np.abs(ang) <= 135 + 6)
    return m


def principal():
    ap = argparse.ArgumentParser()
    ap.add_argument("--mascara", required=True)
    ap.add_argument("--png", default="")
    ap.add_argument("--folga", type=int, default=2)
    ap.add_argument("--desc", default="")
    a = ap.parse_args()
    # (arquivo da máscara, rótulo, número de botões)
    if a.desc:
        import json
        d = json.load(open(a.desc, encoding="utf-8"))
        alvos = [(p["id"], str(p.get("nome", p["id"]))[:10], min(6, len(p.get("botoes", [])))) for p in d["pedais"]]
    else:
        alvos = [(ix, nome, min(6, len(PLUGINS[ix][4]))) for (ix, idc, nome, cat, cor, acab, ct) in mp.PEDAIS]
        alvos += [(ix, f"GENÉRICO{nb}{'D' if disp else ''}", nb) for (ix, nb, disp, est, cor) in GENERICOS]
    fol = a.folga
    def dil(m):
        """Dilatação por um disco de raio `fol` (só numpy)."""
        out = m.copy()
        for dy in range(-fol, fol + 1):
            for dx in range(-fol, fol + 1):
                if dx * dx + dy * dy <= fol * fol:
                    out |= np.roll(np.roll(m, dy, 0), dx, 1)
        return out

    def dist_min(a_, b_):
        pa = np.argwhere(a_).astype(np.float32)
        pb = np.argwhere(b_).astype(np.float32)
        if not len(pa) or not len(pb):
            return float("nan")
        best = 1e9
        for i in range(0, len(pa), 2048):
            d = ((pa[i:i + 2048, None, :] - pb[None, :, :]) ** 2).sum(-1)
            best = min(best, float(d.min()))
        return math.sqrt(best)

    falhas_tot = 0
    linhas = []
    for chave in ("boss",):
        for (ix, nome, n) in alvos:
            arq = os.path.join(a.mascara, f"mascara{ix}.png")
            if not os.path.exists(arq):
                linhas.append(f"{chave:8s} {ix!s:>2} {nome:10s} SEM MÁSCARA")
                falhas_tot += 1
                continue
            im = np.asarray(Image.open(arq).convert("RGBA")).astype(int)
            tags = {}
            for ln in open(arq[:-4] + ".txt", encoding="utf-8"):
                k, t = ln.split(maxsplit=1)
                tags[int(k)] = t.strip()
            h, w = im.shape[:2]
            ok = (im[..., 3] > 128) & (im[..., 0] == im[..., 1] * 8) & (im[..., 1] > 0)
            idm = np.where(ok, im[..., 1], 0)
            # serigrafia agrupada por marca (o pictograma tem vários traços)
            grupos = {}
            for k, t in tags.items():
                grupos.setdefault(t, np.zeros((h, w), bool))
                grupos[t] |= idm == k
            placa = grupos.pop("peca:placa", None)
            pecas = {t[5:]: grupos.pop(t) for t in [t for t in grupos if t.startswith("peca:")]}
            # elementos desenhados por cima
            elem = {}
            for j, (kx, ky) in enumerate(mp.pos_botoes(n)):
                elem[f"botão{j + 1}"] = botao(h, w, kx, ky)
            elem.update(pecas)
            ly = mp.LED_TOPO[1]
            elem["LED"] = disco(h, w, PAD + 120, PAD + ly, 11.5, 11.5 * math.cos(mp.R_INCL))
            et = mp.etiqueta_desligado(1.0)
            ew, eh = et.size
            m = np.zeros((h, w), bool)
            y0 = int(PAD + ly - eh // 2)
            m[max(0, y0):y0 + eh, PAD + 138:PAD + 138 + ew] = np.asarray(et)[..., 3][: max(0, min(eh, h - y0)), : max(0, min(ew, w - PAD - 138))] > 40
            elem["desligado"] = m
            falhas = []
            # 1) elemento x serigrafia
            for en, em in elem.items():
                emd = dil(em)
                for tn, tm in grupos.items():
                    if (emd & tm).any():
                        falhas.append(f"{en} cobre {tn} ({int((emd & tm).sum())} px)")
            # 2) elemento x elemento
            nomes = list(elem)
            for i in range(len(nomes)):
                for j in range(i + 1, len(nomes)):
                    if nomes[i] == "LED" and nomes[j] == "desligado":
                        continue  # a etiqueta acompanha o LED de propósito (ao lado dele)
                    s = dil(elem[nomes[i]]) & elem[nomes[j]]
                    if s.any():
                        falhas.append(f"{nomes[i]} encosta em {nomes[j]} ({int(s.sum())} px)")
            # 3) texto x texto (retângulos envolventes de cada marca)
            caixas = {}
            for tn, tm in grupos.items():
                ys, xs = np.nonzero(tm)
                if len(xs):
                    caixas[tn] = (xs.min(), ys.min(), xs.max(), ys.max())
            tn_ = list(caixas)
            for i in range(len(tn_)):
                for j in range(i + 1, len(tn_)):
                    p, q = caixas[tn_[i]], caixas[tn_[j]]
                    if p[0] - fol <= q[2] and q[0] - fol <= p[2] and p[1] - fol <= q[3] and q[1] - fol <= p[3]:
                        falhas.append(f"{tn_[i]} encosta em {tn_[j]}")
            # 4) placa pisável (boss): só o nome dela pode estar em cima; botões/LED não entram nela
            if placa is not None:
                for tn, tm in grupos.items():
                    if tn not in ("placa:nome", "faixa:nome") and (dil(placa) & tm).any():
                        falhas.append(f"placa cobre {tn}")
                for en, em in elem.items():
                    if en not in ("desligado",) and (dil(placa) & em).any():
                        falhas.append(f"{en} entra na placa")
            # folga mínima medida entre botões e qualquer serigrafia (diagnóstico)
            todo = np.zeros((h, w), bool)
            for tm in grupos.values():
                todo |= tm
            bot = np.zeros((h, w), bool)
            for en, em in elem.items():
                if en.startswith("botão"):
                    bot |= em
            folga_min = dist_min(bot, todo)
            st = "PASSA" if not falhas else "FALHA"
            linhas.append(f"{chave:8s} {ix!s:>2} {nome:10s} {n} botões  folga mín. botão-serigrafia {folga_min:4.1f} px  {st}"
                          + ("".join("\n      - " + f for f in falhas)))
            falhas_tot += bool(falhas)
            if a.png:
                os.makedirs(a.png, exist_ok=True)
                vis = np.zeros((h, w, 3), np.uint8)
                vis[todo] = (255, 255, 255)
                if placa is not None:
                    vis[placa & ~todo] = (60, 60, 60)
                for en, em in elem.items():
                    c = (255, 80, 80) if en.startswith("botão") else (80, 160, 255)
                    vis[em] = (vis[em] * 0.4 + np.array(c) * 0.6).astype(np.uint8)
                Image.fromarray(vis).save(os.path.join(a.png, f"teste{ix}_{chave}.png"))
    print("\n".join(linhas))
    print(f"\n{falhas_tot} pedal(is) com falha")
    sys.exit(1 if falhas_tot else 0)


if __name__ == "__main__":
    principal()
