#!/usr/bin/env python3
"""Confere as capturas do showcase (plasma, fractal, particulas) feitas pelo qemu-showcase-test.ps1.

    python scripts/check-showcase-shots.py <pasta com plasma.ppm, fractal.ppm e particulas.ppm>

Cada captura precisa ter o cabecalho do app (faixa escura no topo) e cor suficiente; o plasma e o
fractal precisam ser bem coloridos, as particulas tem fundo escuro com pontos quentes; e as tres
imagens precisam ser diferentes entre si.
"""
import sys
from pathlib import Path

from PIL import Image


def stats(im):
    w, h = im.size
    small = im.resize((w // 8, h // 8)).convert("RGB")
    px = list(small.getdata())
    colors = len(set(px))
    mean = tuple(sum(c[i] for c in px) // len(px) for i in range(3))
    bright = sum(1 for p in px if max(p) > 200) * 100 // len(px)
    dark = sum(1 for p in px if max(p) < 120) * 100 // len(px)
    return colors, mean, bright, dark


def main(folder):
    folder = Path(folder)
    ok = True
    images = {}
    for name in ("plasma", "fractal", "particulas"):
        f = folder / f"{name}.ppm"
        if not f.exists():
            print(f"PROBLEMA: captura {name} ausente ({f})")
            ok = False
            continue
        im = Image.open(f).convert("RGB")
        images[name] = im
        colors, mean, bright, dark = stats(im)
        w, h = im.size
        head = im.getpixel((w // 2, 2))
        print(f"{name}: {w}x{h}, {colors} cores, media {mean}, {bright}% claros, {dark}% escuros, topo {head}")
        if head != (0x10, 0x18, 0x28):
            print(f"PROBLEMA: {name}: faixa do cabecalho ausente (topo {head})")
            ok = False
        need = {"plasma": 300, "fractal": 60, "particulas": 15}[name]
        if colors < need:
            print(f"PROBLEMA: {name}: poucas cores ({colors} < {need})")
            ok = False
        if name == "particulas" and dark < 10:
            print(f"PROBLEMA: particulas: o fundo devia ser escuro ({dark}% escuros)")
            ok = False
    names = list(images)
    for i in range(len(names)):
        for j in range(i + 1, len(names)):
            if images[names[i]].tobytes() == images[names[j]].tobytes():
                print(f"PROBLEMA: {names[i]} e {names[j]} sao a mesma imagem")
                ok = False
    print("capturas ok" if ok else "capturas FALHARAM")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
