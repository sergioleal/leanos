#!/usr/bin/env python3
"""Icones das teclas do app de exemplo gfxdemo (100x100, JPEG, JA GIRADOS 180 graus) em user/ui_assets/.

    python scripts/make-gfx-icons.py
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


def mode_icon():
    """Tecla "Modo": alterna redesenho de tela cheia e parcial (so o retangulo que mudou)."""
    im = Image.new("RGB", (100, 100), (20, 70, 110))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    d.rectangle([14, 14, 60, 48], outline=(255, 255, 255), width=1)         # tela
    d.rectangle([34, 26, 50, 40], fill=(255, 160, 64))                       # a parte que muda
    f = font(22)
    d.text(((100 - d.textlength("Modo", font=f)) / 2, 62), "Modo", font=f, fill=(255, 255, 255))
    return im.rotate(180)


def bench_icon():
    """Tecla "Bench": mede a velocidade de escrita na tela (tela cheia e 100x100)."""
    im = Image.new("RGB", (100, 100), (110, 60, 20))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    for i, h in enumerate((14, 26, 38, 50)):  # barras do "medidor"
        d.rectangle([14 + i * 18, 58 - h, 26 + i * 18, 58], fill=(255, 200, 80))
    f = font(22)
    d.text(((100 - d.textlength("Bench", font=f)) / 2, 66), "Bench", font=f, fill=(255, 255, 255))
    return im.rotate(180)


if __name__ == "__main__":
    for name, icon in (("gfxdemo_mode", mode_icon()), ("gfxdemo_bench", bench_icon())):
        icon.save(OUT / (name + ".jpg"), quality=90)
        print("gerado", OUT / (name + ".jpg"))
