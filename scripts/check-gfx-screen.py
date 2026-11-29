#!/usr/bin/env python3
"""Confere a captura de tela do QEMU com o gfxdemo (modo grafico) rodando.

    python scripts/check-gfx-screen.py out/test-screen-apps.png

O gfxdemo pinta um rodape verde (0x7CD992) na ultima linha e um degrade escuro no topo. Se o console
tivesse desenhado por cima (barra de status verde no topo), ou se a tela ainda fosse de texto,
os pixels nao bateriam.
"""
import sys
from PIL import Image


def close(p, rgb, tol=24):
    return all(abs(a - b) <= tol for a, b in zip(p[:3], rgb))


def main(path):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    ok = True
    footer = im.getpixel((w // 2, h - 3))
    top = im.getpixel((w // 2, 2))
    colors = len(set(im.resize((w // 8, h // 8)).getdata()))
    if not close(footer, (0x7C, 0xD9, 0x92)):
        print(f"PROBLEMA: rodape do gfxdemo ausente (pixel {footer}, esperado ~7CD992)")
        ok = False
    bar = im.getpixel((60, 155))
    if not close(bar, (0xE0, 0x40, 0x40)):
        print(f"PROBLEMA: barra vermelha (parte fixa, desenhada uma vez) ausente (pixel {bar})")
        ok = False
    if close(top, (0x7C, 0xD9, 0x92)):
        print("PROBLEMA: a barra de status do console desenhou por cima do modo grafico")
        ok = False
    if colors < 40:
        print(f"PROBLEMA: poucas cores na tela ({colors}): parece a tela de texto")
        ok = False
    print(f"tela {w}x{h}: rodape {footer}, topo {top}, {colors} cores (amostra)")
    print("modo grafico ok" if ok else "modo grafico FALHOU")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "out/test-screen.png"))
