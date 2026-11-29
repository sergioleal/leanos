#!/usr/bin/env python3
"""Gera icones de tecla do D6 (100x100, JPEG, JA GIRADOS 180 graus, como o driver espera)
em user/ui_assets/. Hoje so o do nambench; os demais foram feitos antes, a mao.

    python scripts/make-ui-icons.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "user" / "ui_assets"


def font(size):
    for name in ("arialbd.ttf", "arial.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default(size)


def launch_nambench():
    im = Image.new("RGB", (100, 100), (12, 74, 70))  # verde-azulado escuro
    d = ImageDraw.Draw(im)
    # Forma de onda "saturada" (um amp distorcendo): seno cortado no topo e na base.
    import math
    pts = []
    for x in range(10, 91):
        y = 38 - 26 * math.sin((x - 10) / 80 * 2 * math.pi * 2)
        y = max(24, min(52, y))  # clipping
        pts.append((x, y))
    d.line(pts, fill=(255, 214, 90), width=3)
    d.line([(10, 38), (90, 38)], fill=(70, 130, 125), width=1)
    # Medidor de uso de CPU.
    d.rectangle([12, 58, 88, 66], outline=(255, 255, 255), width=1)
    d.rectangle([14, 60, 54, 64], fill=(120, 230, 160))
    f = font(15)
    for text, y in (("NAM", 70), ("bench", 84)):
        w = d.textlength(text, font=f)
        d.text(((100 - w) / 2, y), text, font=f, fill=(255, 255, 255))
    im = im.rotate(180)
    im.save(OUT / "launch_nambench.jpg", quality=90)
    print("gerado", OUT / "launch_nambench.jpg")


if __name__ == "__main__":
    launch_nambench()
