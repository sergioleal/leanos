"""Renderizador de pedais para plugins LOPS de terceiros (vista 3 do app cadeia).

Lê uma descrição em JSON (nome, categoria, cor, estilo, rótulos dos botões, display), roda o Blender portátil do
próprio usuário (caminho em --blender; este script nunca baixa nada) com o scripts/blender-palco.py, confere a
serigrafia com o teste de pixels (scripts/verifica-serigrafia.py) e grava os sprites no formato do app:
o mesmo tratamento do scripts/make-pedaleira.py (sombra, redução com alfa pré-multiplicado, tamanhos x e p) e um
pacote PDL1 (o formato do pedaleira.pak) só com esses pedais.

    python tools/pedal-render/pedal_render.py --blender C:/blender/blender.exe --fonte Inter-SemiBold.ttf \\
        --desc tools/pedal-render/exemplo/pedais.json --saida C:/tmp/meus_pedais [--modo previa|final]

--modo previa: EEVEE, poucas amostras, sem sombra de contato (segundos por pedal). final: Cycles (minutos).
Sai com código 1 se o teste de pixels falhar (algum texto encostado em botão, LED, placa ou outro texto).

English: renders pedal bodies for third-party LOPS plugins from a JSON description, using your own portable
Blender (path given with --blender; nothing is downloaded), checks the printed artwork with the pixel test and
writes sprites and a PDL1 pack in the cadeia app format. --modo previa = fast EEVEE preview; final = Cycles.
"""
import argparse
import importlib.util
import json
import os
import struct
import subprocess
import sys

from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.normpath(os.path.join(AQUI, "..", ".."))
PALCO = os.path.join(RAIZ, "scripts", "blender-palco.py")
VERIFICA = os.path.join(RAIZ, "scripts", "verifica-serigrafia.py")


def carrega_mp():
    spec = importlib.util.spec_from_file_location("mp", os.path.join(RAIZ, "scripts", "make-pedaleira.py"))
    mp = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mp)
    return mp


def valida(desc):
    """Confere a descrição antes de gastar tempo de render."""
    erros = []
    ids = set()
    for k, p in enumerate(desc.get("pedais", [])):
        pid = str(p.get("id", ""))
        if not pid or not pid.replace("_", "").replace("-", "").isalnum() or len(pid) > 20:
            erros.append(f"pedal {k}: id vazio ou inválido (letras, números, - e _; até 20)")
        if pid in ids:
            erros.append(f"pedal {k}: id repetido {pid}")
        ids.add(pid)
        if len(p.get("botoes", [])) > 6:
            erros.append(f"{pid}: até 6 botões")
        if p.get("estilo", "classico") not in ("classico", "arredondado", "chanfrado"):
            erros.append(f"{pid}: estilo deve ser classico, arredondado ou chanfrado")
        c = str(p.get("cor", "#7C8496"))
        if len(c) != 7 or c[0] != "#":
            erros.append(f"{pid}: cor no formato #RRGGBB")
        if len(str(p.get("nome", ""))) > 10:
            erros.append(f"{pid}: nome com até 10 letras (cabe na placa)")
        for r in p.get("botoes", []):
            if len(str(r)) > 8:
                erros.append(f"{pid}: rótulo '{r}' com mais de 8 letras")
    if not desc.get("pedais"):
        erros.append("nenhum pedal em 'pedais'")
    return erros


def lum(rgb):
    import numpy as np
    c = np.asarray(rgb, dtype=np.float64) / 255.0
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return 0.2126 * c[..., 0] + 0.7152 * c[..., 1] + 0.0722 * c[..., 2]


def contraste_medido(render_png, mascara_png, mascara_txt, pad):
    """Contraste da serigrafia MEDIDO no render (a luz muda a cor do esmalte e da tinta): pixels de texto vêm da
    máscara; o fundo é o anel em volta de cada texto. Devolve (pior texto, mediana) em razão WCAG (x:1)."""
    import numpy as np
    im = np.asarray(Image.open(render_png).convert("RGB"), dtype=np.float64)
    mk = np.asarray(Image.open(mascara_png).convert("RGBA")).astype(int)
    tags = {int(l.split()[0]): l.split(maxsplit=1)[1].strip() for l in open(mascara_txt, encoding="utf-8") if l.strip()}
    k = im.shape[1] / mk.shape[1]
    ok = (mk[..., 3] > 128) & (mk[..., 0] == mk[..., 1] * 8) & (mk[..., 1] > 0)
    res = []
    for idx, tag in tags.items():
        if tag.startswith(("peca:", "faixa:")) or tag == "pictograma":
            continue
        m = ok & (mk[..., 1] == idx)
        ys, xs = np.nonzero(m)
        if not len(xs):
            continue
        x0, x1, y0, y1 = xs.min() - 4, xs.max() + 5, ys.min() - 4, ys.max() + 5
        sub = m[y0:y1, x0:x1]
        dil = sub.copy()
        for dy in (-2, -1, 0, 1, 2):
            for dx in (-2, -1, 0, 1, 2):
                dil |= np.roll(np.roll(sub, dy, 0), dx, 1)
        def px(sel):
            yy, xx = np.nonzero(sel)
            return im[((yy + y0) * k + k / 2).astype(int).clip(0, im.shape[0] - 1), ((xx + x0) * k + k / 2).astype(int).clip(0, im.shape[1] - 1)]
        fundo, tinta = lum(px(~dil)), lum(px(sub))
        lf = np.median(fundo)
        # o miolo do traço: os 30% de pixels de texto mais longe do fundo (a borda é mistura com o esmalte)
        lt = np.percentile(tinta, 85 if np.median(tinta) > lf else 15)
        cf = (max(lf, lt) + 0.05) / (min(lf, lt) + 0.05)
        res.append((tag, cf))
    if not res:
        return None
    v = sorted(c for _, c in res)
    return v[0], v[len(v) // 2], min(res, key=lambda r: r[1])[0]


def blender(exe, args):
    cmd = [exe, "-b", "--factory-startup", "--python", PALCO, "--"] + args
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    falhou = r.returncode != 0 or "Traceback" in r.stdout + r.stderr
    if falhou:
        sys.stderr.write((r.stdout + r.stderr)[-4000:])
        raise SystemExit("o Blender falhou (veja acima)")


def principal():
    # Windows: o console pode estar em cp1252; acentos e ✓ saem em UTF-8 sem derrubar o script
    for s in (sys.stdout, sys.stderr):
        try:
            s.reconfigure(encoding="utf-8", errors="replace")
        except AttributeError:
            pass
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--blender", required=True, help="blender.exe (portátil) do usuário")
    ap.add_argument("--fonte", required=True, help="TTF da serigrafia (ex.: Inter-SemiBold.ttf)")
    ap.add_argument("--desc", required=True, help="descrição dos pedais (JSON)")
    ap.add_argument("--saida", required=True)
    ap.add_argument("--modo", choices=("previa", "final"), default="previa")
    a = ap.parse_args()
    desc = json.load(open(a.desc, encoding="utf-8"))
    erros = valida(desc)
    if erros:
        raise SystemExit("descrição inválida:\n  " + "\n  ".join(erros))
    if not os.path.exists(a.blender):
        raise SystemExit(f"não achei o Blender em {a.blender}")
    os.makedirs(a.saida, exist_ok=True)
    render = os.path.join(a.saida, "render")
    masc = os.path.join(a.saida, "mascara")
    final = a.modo == "final"
    comum = ["--desc", os.path.abspath(a.desc), "--fonte", os.path.abspath(a.fonte)]
    print(f"1/4 render ({'Cycles' if final else 'EEVEE, prévia'})")
    blender(a.blender, comum + ["--saida", render, "--motor", "cycles" if final else "eevee",
                                "--amostras", "128" if final else "16", "--ss", "2" if final else "1.5"])
    print("2/4 máscara da serigrafia")
    blender(a.blender, comum + ["--saida", masc, "--mascara"])
    print("3/4 teste de pixels")
    r = subprocess.run([sys.executable, "-I", "-X", "utf8", VERIFICA, "--mascara", masc, "--desc", os.path.abspath(a.desc),
                        "--png", os.path.join(a.saida, "teste_pixels")], capture_output=True, text=True, encoding="utf-8", errors="replace")
    print(r.stdout.strip())
    rel = [r.stdout]
    aviso = False
    for p in desc["pedais"]:
        c = contraste_medido(os.path.join(render, f"pedal{p['id']}_boss.png"), os.path.join(masc, f"mascara{p['id']}.png"),
                             os.path.join(masc, f"mascara{p['id']}.txt"), 20)
        if c:
            pior, med, qual = c
            ruim = med < 4.5 or pior < 3.0
            aviso |= ruim
            ln = f"contraste medido {p['id']}: mediana {med:.1f}:1, pior {pior:.1f}:1 ({qual})" + ("  AVISO: abaixo de 4,5:1 / 3:1, troque a cor ou a tinta" if ruim else "")
            print(ln)
            rel.append(ln)
    open(os.path.join(a.saida, "teste_pixels.txt"), "w", encoding="utf-8").write("\n".join(rel) + "\n")
    print("4/4 sprites no formato do app")
    mp = carrega_mp()
    itens = []
    for p in desc["pedais"]:
        arq = os.path.join(render, f"pedal{p['id']}_boss.png")
        im0 = Image.open(arq).convert("RGBA")
        k = im0.size[0] / (240 + 2 * mp.R_PAD)
        corpo = (mp.R_PAD * k, mp.R_PAD * k, (mp.R_PAD + 240) * k, (mp.R_PAD + 330 + mp.R_FRENTE) * k)
        limpo = mp.tira_veu(im0, corpo)
        for tam in ("x", "p"):
            e = mp.TAM[tam]["esc"]
            w, h = int(round((240 + 2 * mp.R_PAD) * e)), int(round((330 + 2 * mp.R_PAD + mp.R_FRENTE) * e))
            o = int(round(mp.R_PAD * e))
            im = mp.reduz_pm(limpo, w, h)
            nome = f"pedal_{p['id']}{tam}"
            im.save(os.path.join(a.saida, nome + ".png"))
            itens.append((nome, im, o, o))
    # pacote PDL1 (mesmo formato do pedaleira.pak): "PDL1", n, índice (nome 32 B, w, h, ox, oy, desloc., tam.), QOI
    blobs = [mp.qoi(im) for (_, im, _, _) in itens]
    out = bytearray(b"PDL1" + struct.pack("<I", len(itens)))
    off = 8 + len(itens) * 48
    for (nome, im, ox, oy), b in zip(itens, blobs):
        out += nome.encode("ascii").ljust(32, b"\0") + struct.pack("<HHhhII", im.size[0], im.size[1], ox, oy, off, len(b))
        off += len(b)
    for b in blobs:
        out += b
    open(os.path.join(a.saida, "pedais.pak"), "wb").write(out)
    print(f"{len(itens)} sprites, pedais.pak {len(out)} bytes em {a.saida}")
    sys.exit(r.returncode or (2 if aviso else 0))


if __name__ == "__main__":
    principal()
