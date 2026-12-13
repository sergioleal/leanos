#!/usr/bin/env python3
"""Icones das 14 teclas do D6 do app `cadeia` (100x100, JPEG, JA GIRADOS 180 graus) em user/ui_assets/cadeia/k0..k13.

A tecla n do D6 = a tecla Fn do teclado (k0 = F1 ... k11 = F12, k12 = S-F1, k13 = S-F2; a 15 e o Menu).

    python scripts/make-cadeia-icons.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "user" / "ui_assets" / "cadeia"

# (linha 1, linha 2, cor de fundo): na ordem das teclas F1..F12, S-F1, S-F2
TECLAS = [
    ("F1", "Plugin +", (20, 90, 60)),
    ("F2", "Tira", (120, 40, 40)),
    ("F3", "No <", (30, 60, 110)),
    ("F4", "No >", (30, 60, 110)),
    ("F5", "Param ^", (60, 50, 110)),
    ("F6", "Param v", (60, 50, 110)),
    ("F7", "Valor -", (110, 70, 20)),
    ("F8", "Valor +", (110, 70, 20)),
    ("F9", "Board <", (30, 90, 100)),
    ("F10", "Board >", (30, 90, 100)),
    ("F11", "Board +", (20, 90, 60)),
    ("F12", "Grava", (20, 110, 40)),
    ("S-F1", "Volta", (70, 70, 70)),
    ("S-F2", "OK", (70, 70, 70)),
]


def font(size):
    for name in ("arialbd.ttf", "arial.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default(size)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for i, (a, b, cor) in enumerate(TECLAS):
        im = Image.new("RGB", (100, 100), cor)
        d = ImageDraw.Draw(im)
        d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
        fa, fb = font(18), font(22)
        d.text(((100 - d.textlength(a, font=fa)) / 2, 14), a, font=fa, fill=(200, 210, 230))
        d.text(((100 - d.textlength(b, font=fb)) / 2, 50), b, font=fb, fill=(255, 255, 255))
        im.rotate(180).save(OUT / f"k{i}.jpg", quality=90)
    print(f"{len(TECLAS)} icones em {OUT}")


if __name__ == "__main__":
    main()
