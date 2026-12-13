# Gera os atlas de glifos anti-aliased do app cadeia (user/ui_assets/cadeia/fontes.pak).
#
# Cada fonte (tamanho x peso) vira uma folha QOI em que o alfa é a cobertura do glifo (RGB branco), mais a tabela
# de glifos (posição na folha, tamanho, deslocamento, avanço) e os pares de kerning. O app compõe por alfa.
#
# Fonte usada no pacote: Inter 4.1 (SIL OFL 1.1; zip oficial de github.com/rsms/inter/releases, fora do repo):
#   python scripts/make-fontes.py --ui C:\tmp\cad_ref\inter\ttf_Inter-Regular.ttf --ui-bold C:\tmp\cad_ref\inter\ttf_Inter-SemiBold.ttf
# Sem argumentos usa a Cascadia Code (OFL, vem com o Windows), fonte variável (peso 400/700).
# Requer Pillow e numpy. Sem libraqm o Pillow não aplica o kerning GPOS (a Inter fica com o espaçamento padrão).
#
# Formato (little endian):
#   "FNT1" u32 nfontes
#   por fonte: u16 tamanho, u8 negrito, u8 0, i16 ascendente, i16 descendente, u16 altura da linha, u16 nglifos,
#              u16 nkern, u16 largura da folha, u16 altura da folha, u16 0, u32 off do QOI, u32 tamanho do QOI
#              glifos: u32 codepoint, u16 x, u16 y, u8 l, u8 a, i8 dx, i8 dy (do topo da linha), u8 avanço, u8 0  (14 bytes)
#              kerning: u16 a, u16 b, i8 k, u8 0
#   depois, os QOI.
import argparse
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
SAIDA = RAIZ / "user" / "ui_assets" / "cadeia" / "fontes.pak"

# Tamanhos: a tela de 720 linhas (QEMU) e a de 1080 (Pi). Os estilos do app escolhem por altura de tela.
TAMANHOS = [11, 12, 14, 16, 20, 22, 24, 32, 48]
CARS = (
    "".join(chr(c) for c in range(32, 127))
    + "áàâãäéèêëíìîïóòôõöúùûüçñÁÀÂÃÄÉÈÊËÍÌÎÏÓÒÔÕÖÚÙÛÜÇÑ"
    + "µ°·×÷…–—←→↑↓✓⚠•▲▼◀▶±≤≥"
)
KERN = "AVWYTLFPkvwyrtfo.,'\""  # pares com chance de kerning (só fontes proporcionais têm)


def qoi(rgba: np.ndarray) -> bytes:
    """Codificador QOI mínimo (o mesmo formato que o app decodifica)."""
    h, w, _ = rgba.shape
    px = rgba.reshape(-1, 4)
    out = bytearray(b"qoif" + struct.pack(">IIBB", w, h, 4, 0))
    idx = [(0, 0, 0, 0)] * 64
    prev = (0, 0, 0, 255)
    run = 0
    for i in range(len(px)):
        p = tuple(int(v) for v in px[i])
        if p == prev:
            run += 1
            if run == 62 or i == len(px) - 1:
                out.append(0xC0 | (run - 1))
                run = 0
            continue
        if run:
            out.append(0xC0 | (run - 1))
            run = 0
        h_ = (p[0] * 3 + p[1] * 5 + p[2] * 7 + p[3] * 11) % 64
        if idx[h_] == p:
            out.append(h_)
        else:
            idx[h_] = p
            if p[3] == prev[3]:
                dr, dg, db = p[0] - prev[0], p[1] - prev[1], p[2] - prev[2]
                dr, dg, db = ((d + 128) % 256 - 128 for d in (dr, dg, db))
                if -2 <= dr <= 1 and -2 <= dg <= 1 and -2 <= db <= 1:
                    out.append(0x40 | (dr + 2) << 4 | (dg + 2) << 2 | (db + 2))
                elif -32 <= dg <= 31 and -8 <= dr - dg <= 7 and -8 <= db - dg <= 7:
                    out += bytes([0x80 | (dg + 32), (dr - dg + 8) << 4 | (db - dg + 8)])
                else:
                    out += bytes([0xFE, p[0], p[1], p[2]])
            else:
                out += bytes([0xFF, *p])
        prev = p
    out += b"\x00" * 7 + b"\x01"
    return bytes(out)


def abre(caminho, tam, negrito):
    f = ImageFont.truetype(str(caminho), tam)
    try:
        eixos = f.get_variation_axes()
        if eixos:
            f.set_variation_by_axes([700 if negrito else 400])
    except Exception:
        pass
    return f


def tem_glifo(f, ch, falta):
    m = f.getmask(ch)
    return m.size[0] > 0 and bytes(m) != falta


def gera_fonte(caminho, tam, negrito):
    f = abre(caminho, tam, negrito)
    asc, desc = f.getmetrics()
    falta = bytes(f.getmask("\uE000"))
    glifos = []
    for ch in CARS:
        if ch != " " and not tem_glifo(f, ch, falta):
            continue
        adv = int(round(f.getlength(ch)))
        if ch == " ":
            glifos.append((ord(ch), None, 0, 0, adv))
            continue
        # desenha num quadro grande e recorta pela cobertura
        quadro = Image.new("L", (tam * 3, asc + desc + 4), 0)
        ImageDraw.Draw(quadro).text((tam, 2), ch, font=f, fill=255)
        a = np.array(quadro)
        ys, xs = np.nonzero(a > 0)
        if len(xs) == 0:
            glifos.append((ord(ch), None, 0, 0, adv))
            continue
        x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
        glifos.append((ord(ch), a[y0:y1, x0:x1], int(x0 - tam), int(y0 - 2), adv))
    # folha: prateleiras de largura fixa
    larg = 512 if tam <= 24 else 1024
    x = y = alt_lin = 0
    pos = []
    for cp, a, dx, dy, adv in glifos:
        if a is None:
            pos.append((0, 0, 0, 0))
            continue
        gh, gw = a.shape
        if x + gw + 1 > larg:
            x, y, alt_lin = 0, y + alt_lin + 1, 0
        pos.append((x, y, gw, gh))
        x += gw + 1
        alt_lin = max(alt_lin, gh)
    alt = y + alt_lin + 1
    folha = np.zeros((alt, larg, 4), np.uint8)
    folha[..., :3] = 255
    for (cp, a, dx, dy, adv), (px, py, gw, gh) in zip(glifos, pos):
        if a is not None:
            folha[py:py + gh, px:px + gw, 3] = a
    # kerning (só se a fonte for proporcional)
    kern = []
    if f.getlength("i") != f.getlength("W"):
        for a_ in KERN + KERN.lower():
            for b_ in KERN + KERN.lower():
                k = f.getlength(a_ + b_) - f.getlength(a_) - f.getlength(b_)
                if abs(k) >= 0.5:
                    kern.append((ord(a_), ord(b_), int(round(k))))
    kern = sorted(set(kern))
    return dict(tam=tam, negrito=negrito, asc=asc, desc=desc, linha=asc + desc, glifos=glifos, pos=pos, kern=kern,
                larg=larg, alt=alt, qoi=qoi(folha))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ui", default=r"C:\Windows\Fonts\CascadiaCode.ttf")
    ap.add_argument("--ui-bold", default=None)
    a = ap.parse_args()
    fontes = []
    for neg in (False, True):
        arq = a.ui_bold if (neg and a.ui_bold) else a.ui
        for t in TAMANHOS:
            fontes.append(gera_fonte(arq, t, neg))
            print(f"{t:3d} px {'negrito ' if neg else 'regular'}: {len(fontes[-1]['glifos'])} glifos, "
                  f"{len(fontes[-1]['kern'])} pares, QOI {len(fontes[-1]['qoi']) // 1024} KiB", file=sys.stderr)
    cab = bytearray(b"FNT1" + struct.pack("<I", len(fontes)))
    tam_cab = 8
    for fo in fontes:
        tam_cab += 28 + 14 * len(fo["glifos"]) + 6 * len(fo["kern"])
    off = tam_cab
    dados = bytearray()
    for fo in fontes:
        cab += struct.pack("<HBBhhHHHHHHII", fo["tam"], fo["negrito"], 0, fo["asc"], fo["desc"], fo["linha"],
                           len(fo["glifos"]), len(fo["kern"]), fo["larg"], fo["alt"], 0, off + len(dados), len(fo["qoi"]))
        for (cp, a_, dx, dy, adv), (px, py, gw, gh) in zip(fo["glifos"], fo["pos"]):
            cab += struct.pack("<IHHBBbbBB", cp, px, py, gw, gh, max(-128, min(127, dx)), max(-128, min(127, dy)), min(255, adv), 0)
        for a_, b_, k in fo["kern"]:
            cab += struct.pack("<HHbB", a_, b_, k, 0)
        dados += fo["qoi"]
    assert len(cab) == tam_cab
    SAIDA.write_bytes(bytes(cab) + bytes(dados))
    print(f"{SAIDA}: {(len(cab) + len(dados)) // 1024} KiB", file=sys.stderr)


if __name__ == "__main__":
    main()
