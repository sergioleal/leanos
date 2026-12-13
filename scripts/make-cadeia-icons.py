#!/usr/bin/env python3
"""Icones das 14 teclas do D6 do app `cadeia` (100x100, JPEG, JA GIRADOS 180 graus) em user/ui_assets/cadeia/k0..k13.

Cada tecla: um desenho grande (mais, menos, triangulos, disco, seta de desfazer, visto) e uma palavra curta em
negrito; o nome da tecla (F1...) vai pequeno no canto. A tecla n do D6 = a tecla Fn do teclado (k0 = F1 ... k11 = F12,
k12 = S-F1, k13 = S-F2; a 15 e o Menu).

    python scripts/make-cadeia-icons.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "user" / "ui_assets" / "cadeia"
BRANCO = (255, 255, 255)

# (tecla, desenho, palavra, cor de fundo)
TECLAS = [
    ("F1", "mais", "PLUG", (18, 110, 62)),
    ("F2", "menos", "PLUG", (150, 40, 40)),
    ("F3", "esq", "NÓ", (30, 70, 140)),
    ("F4", "dir", "NÓ", (30, 70, 140)),
    ("F5", "cima", "PAR", (80, 60, 150)),
    ("F6", "baixo", "PAR", (80, 60, 150)),
    ("F7", "menos", "VAL", (140, 85, 15)),
    ("F8", "mais", "VAL", (140, 85, 15)),
    ("F9", "esq", "BOARD", (20, 105, 120)),
    ("F10", "dir", "BOARD", (20, 105, 120)),
    ("F11", "mais", "NOVO", (18, 110, 62)),
    ("F12", "grava", "GRAVA", (15, 125, 45)),
    ("S-F1", "desfaz", "DESFAZ", (110, 110, 120)),
    ("S-F2", "visto", "OK", (60, 60, 70)),
]


def font(size):
    for name in ("arialbd.ttf", "arial.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default(size)


def desenho(d, nome, cx, cy):
    r = 17
    if nome == "mais":
        d.rectangle([cx - r, cy - 5, cx + r, cy + 5], fill=BRANCO)
        d.rectangle([cx - 5, cy - r, cx + 5, cy + r], fill=BRANCO)
    elif nome == "menos":
        d.rectangle([cx - r, cy - 5, cx + r, cy + 5], fill=BRANCO)
    elif nome == "esq":
        d.polygon([(cx - r, cy), (cx + r - 2, cy - r), (cx + r - 2, cy + r)], fill=BRANCO)
    elif nome == "dir":
        d.polygon([(cx + r, cy), (cx - r + 2, cy - r), (cx - r + 2, cy + r)], fill=BRANCO)
    elif nome == "cima":
        d.polygon([(cx, cy - r), (cx - r, cy + r - 2), (cx + r, cy + r - 2)], fill=BRANCO)
    elif nome == "baixo":
        d.polygon([(cx, cy + r), (cx - r, cy - r + 2), (cx + r, cy - r + 2)], fill=BRANCO)
    elif nome == "grava":  # seta para dentro de uma bandeja
        d.polygon([(cx, cy + 4), (cx - 13, cy - 9), (cx + 13, cy - 9)], fill=BRANCO)
        d.rectangle([cx - 5, cy - 20, cx + 5, cy - 8], fill=BRANCO)
        d.rectangle([cx - 17, cy + 10, cx + 17, cy + 16], fill=BRANCO)
    elif nome == "desfaz":  # seta curva para tras
        d.arc([cx - 16, cy - 14, cx + 16, cy + 18], 200, 360, fill=BRANCO, width=7)
        d.polygon([(cx - 21, cy - 4), (cx - 4, cy - 4), (cx - 12, cy - 18)], fill=BRANCO)
    elif nome == "visto":
        d.line([(cx - 17, cy), (cx - 5, cy + 13), (cx + 18, cy - 14)], fill=BRANCO, width=8)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for i, (tecla, des, palavra, cor) in enumerate(TECLAS):
        im = Image.new("RGB", (100, 100), cor)
        d = ImageDraw.Draw(im)
        d.rectangle([2, 2, 97, 97], outline=BRANCO, width=2)
        d.text((8, 6), tecla, font=font(14), fill=(215, 225, 245))
        desenho(d, des, 50, 38)
        f = font(26 if len(palavra) <= 4 else 22 if len(palavra) == 5 else 19)
        d.text(((100 - d.textlength(palavra, font=f)) / 2, 66), palavra, font=f, fill=BRANCO)
        im.rotate(180).save(OUT / f"k{i}.jpg", quality=92)
    print(f"{len(TECLAS)} icones em {OUT}")


if __name__ == "__main__":
    main()
