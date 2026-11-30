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


def showcase_icons():
    """Teclas do showcase (ui_assets/showcase/k0..k5): plasma, fractal, particulas, mais, menos, pausa."""
    import math
    out = []
    # k0 plasma
    im = Image.new("RGB", (100, 100))
    px = im.load()
    for y in range(100):
        for x in range(100):
            v = math.sin(x / 9.0) + math.sin(y / 7.0) + math.sin((x + y) / 11.0) + math.sin(math.hypot(x - 50, y - 50) / 6.0)
            px[x, y] = (int(128 + 127 * math.sin(v)), int(128 + 127 * math.sin(v + 2.1)), int(128 + 127 * math.sin(v + 4.2)))
    out.append(im)
    # k1 fractal (Mandelbrot de verdade, 100x100)
    im = Image.new("RGB", (100, 100))
    px = im.load()
    for y in range(100):
        for x in range(100):
            c = complex(-2.1 + x * 3.0 / 100, -1.25 + y * 2.5 / 100)
            z, n = 0j, 0
            while abs(z) < 2 and n < 40:
                z = z * z + c
                n += 1
            px[x, y] = (0, 0, 0) if n == 40 else (min(255, n * 9), min(255, n * 4), 160 + n * 2 if n < 40 else 255)
    out.append(im)
    # k2 particulas
    import random
    random.seed(7)
    im = Image.new("RGB", (100, 100), (8, 8, 24))
    d = ImageDraw.Draw(im)
    for _ in range(260):
        a = random.random() * 6.283
        r = 8 + random.random() ** 0.6 * 42
        x, y = 50 + r * math.cos(a + r / 18), 50 + r * math.sin(a + r / 18)
        k = int(255 - r * 4)
        d.point((x, y), fill=(255, max(60, k), 40))
    out.append(im)
    # k3 mais, k4 menos, k5 pausa
    for kind in ("+", "-", "||"):
        im = Image.new("RGB", (100, 100), (30, 60, 110))
        d = ImageDraw.Draw(im)
        d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
        if kind in "+-":
            d.rectangle([24, 44, 76, 56], fill=(255, 255, 255))
            if kind == "+":
                d.rectangle([44, 24, 56, 76], fill=(255, 255, 255))
        else:
            d.rectangle([30, 26, 43, 74], fill=(255, 255, 255))
            d.rectangle([57, 26, 70, 74], fill=(255, 255, 255))
        out.append(im)
    return [i.rotate(180) for i in out]


def sysmon_icons():
    """Teclas do sysmon (ui_assets/sysmon/k0..k2): mais carga, parar a carga, pausa."""
    out = []
    im = Image.new("RGB", (100, 100), (140, 70, 20))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    d.polygon([(50, 14), (26, 46), (42, 46), (42, 62), (58, 62), (58, 46), (74, 46)], fill=(255, 200, 80))
    f = font(20)
    d.text(((100 - d.textlength("Carga +", font=f)) / 2, 70), "Carga +", font=f, fill=(255, 255, 255))
    out.append(im)
    im = Image.new("RGB", (100, 100), (130, 30, 30))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    d.rectangle([30, 16, 70, 56], fill=(255, 255, 255))
    d.text(((100 - d.textlength("Parar", font=f)) / 2, 70), "Parar", font=f, fill=(255, 255, 255))
    out.append(im)
    im = Image.new("RGB", (100, 100), (30, 60, 110))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    d.rectangle([30, 26, 43, 74], fill=(255, 255, 255))
    d.rectangle([57, 26, 70, 74], fill=(255, 255, 255))
    out.append(im)
    return [i.rotate(180) for i in out]


def espectro_icons():
    """Teclas do analisador de audio (ui_assets/espectro/k0..k2): congela, faixa dB, zera picos."""
    out = []
    f = font(18)
    im = Image.new("RGB", (100, 100), (30, 60, 110))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    d.rectangle([30, 22, 43, 62], fill=(255, 255, 255))
    d.rectangle([57, 22, 70, 62], fill=(255, 255, 255))
    d.text(((100 - d.textlength("Congela", font=f)) / 2, 70), "Congela", font=f, fill=(255, 255, 255))
    out.append(im)
    im = Image.new("RGB", (100, 100), (20, 90, 90))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    for i, h in enumerate((18, 34, 26, 44, 30)):
        d.rectangle([16 + i * 14, 62 - h, 26 + i * 14, 62], fill=(255, 200, 80))
    d.text(((100 - d.textlength("Faixa dB", font=f)) / 2, 70), "Faixa dB", font=f, fill=(255, 255, 255))
    out.append(im)
    im = Image.new("RGB", (100, 100), (110, 50, 20))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    d.polygon([(50, 16), (30, 56), (70, 56)], outline=(255, 255, 255), width=3)
    d.text(((100 - d.textlength("Zera picos", font=f)) / 2, 70), "Zera picos", font=f, fill=(255, 255, 255))
    out.append(im)
    return [i.rotate(180) for i in out]


def raytrace_icons():
    """Teclas do raytrace (ui_assets/raytrace/k0..k5): 1 a 4 threads, pausa, resolucao automatica."""
    out = []
    f = font(20)
    colors = [(60, 90, 140), (50, 110, 120), (40, 120, 90), (30, 130, 60)]
    for n in range(1, 5):
        im = Image.new("RGB", (100, 100), colors[n - 1])
        d = ImageDraw.Draw(im)
        d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
        for i in range(n):  # um quadradinho por thread
            d.rectangle([14 + i * 20, 20, 28 + i * 20, 34], fill=(255, 220, 120))
        big = font(40)
        d.text(((100 - d.textlength(str(n), font=big)) / 2, 36), str(n), font=big, fill=(255, 255, 255))
        d.text(((100 - d.textlength("thread" + ("s" if n > 1 else ""), font=f)) / 2, 76), "thread" + ("s" if n > 1 else ""), font=f, fill=(255, 255, 255))
        out.append(im)
    im = Image.new("RGB", (100, 100), (30, 60, 110))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    d.rectangle([30, 26, 43, 74], fill=(255, 255, 255))
    d.rectangle([57, 26, 70, 74], fill=(255, 255, 255))
    out.append(im)
    im = Image.new("RGB", (100, 100), (100, 60, 120))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 96, 96], outline=(255, 255, 255), width=2)
    for i in range(3):
        for j in range(3):
            d.rectangle([22 + i * 18, 22 + j * 18, 36 + i * 18, 36 + j * 18], fill=(255, 255, 255) if (i + j) % 2 == 0 else (150, 150, 200))
    d.text(((100 - d.textlength("Auto", font=f)) / 2, 76), "Auto", font=f, fill=(255, 255, 255))
    out.append(im)
    return [i.rotate(180) for i in out]


if __name__ == "__main__":
    (OUT / "raytrace").mkdir(exist_ok=True)
    for i, icon in enumerate(raytrace_icons()):
        icon.save(OUT / "raytrace" / f"k{i}.jpg", quality=90)
        print("gerado", OUT / "raytrace" / f"k{i}.jpg")
    (OUT / "espectro").mkdir(exist_ok=True)
    for i, icon in enumerate(espectro_icons()):
        icon.save(OUT / "espectro" / f"k{i}.jpg", quality=90)
        print("gerado", OUT / "espectro" / f"k{i}.jpg")
    (OUT / "sysmon").mkdir(exist_ok=True)
    for i, icon in enumerate(sysmon_icons()):
        icon.save(OUT / "sysmon" / f"k{i}.jpg", quality=90)
        print("gerado", OUT / "sysmon" / f"k{i}.jpg")
    (OUT / "showcase").mkdir(exist_ok=True)
    for i, icon in enumerate(showcase_icons()):
        icon.save(OUT / "showcase" / f"k{i}.jpg", quality=90)
        print("gerado", OUT / "showcase" / f"k{i}.jpg")
    for name, icon in (("gfxdemo_mode", mode_icon()), ("gfxdemo_bench", bench_icon())):
        icon.save(OUT / (name + ".jpg"), quality=90)
        print("gerado", OUT / (name + ".jpg"))
