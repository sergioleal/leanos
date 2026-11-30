#!/usr/bin/env python3
"""Confere a captura do ray tracer feita pelo qemu-raytrace-test.ps1.

    python scripts/check-raytrace-shot.py out/test-screen.png

A cena tem ceu em degrade, chao xadrez e esferas: a imagem precisa ter muitas cores (reflexos e degrades), a faixa
do cabecalho (0x101828) e pixels vermelhos (a esfera central espelhada), verdes e azuis (as orbitas).
"""
import sys
from collections import Counter

from PIL import Image


def main(path):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    small = im.resize((w // 4, h // 4))
    c = Counter(small.getdata())
    head = im.getpixel((w // 2, 2))
    red = sum(n for (r, g, b), n in c.items() if r > 100 and r > g + 25)  # esfera central: rosa/vermelha
    green = sum(n for (r, g, b), n in c.items() if g > 120 and r < 110 and b < 140)
    blue = sum(n for (r, g, b), n in c.items() if b > 160 and r < 120 and g < 160)
    light = sum(n for (r, g, b), n in c.items() if min(r, g, b) > 150)
    print(f"tela {w}x{h}: {len(c)} cores, topo {head}, vermelho {red}, verde {green}, azul {blue}, claro {light}")
    ok = True
    if head != (0x10, 0x18, 0x28):
        print("PROBLEMA: faixa do cabecalho ausente")
        ok = False
    if len(c) < 600:
        print("PROBLEMA: poucas cores para uma cena renderizada")
        ok = False
    if red < 20 or blue < 100 or light < 500:
        print("PROBLEMA: esferas ou chao nao aparecem")
        ok = False
    print("ray tracer ok" if ok else "ray tracer FALHOU")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "out/test-screen.png"))
