#!/usr/bin/env python3
"""Confere a captura do analisador de audio (espectro) feita pelo qemu-espectro-test.ps1.

    python scripts/check-espectro-shot.py out/test-screen.png

Procura cores exatas do app: a linha do osciloscopio (0x40E0A0), os cartoes (0x162036), as barras do
espectro (degrade de 0x2060FF a 0xFF4060) e os picos (0xFFE0A0).
"""
import sys
from collections import Counter

from PIL import Image


def main(path):
    im = Image.open(path).convert("RGB")
    c = Counter(im.getdata())
    w, h = im.size
    scope = c[(0x40, 0xE0, 0xA0)]
    cards = c[(0x16, 0x20, 0x36)]
    peaks = c[(0xFF, 0xE0, 0xA0)]
    # barras: azul forte para magenta/vermelho
    # barras: degrade de 0x2060FF (azul) a 0xFF4060 (vermelho): g entre 0x40 e 0x60, b alto, r variavel
    bars = sum(n for (r, g, b), n in c.items() if 0x3C <= g <= 0x64 and b >= 0x58 and r >= 0x1C and (r, g, b) != (0x16, 0x20, 0x36))
    print(f"tela {w}x{h}: osciloscopio {scope} px, cartoes {cards} px, barras {bars} px, picos {peaks} px")
    ok = True
    if cards < w * h // 8:
        print("PROBLEMA: poucos pixels de cartao")
        ok = False
    if scope < 150:
        print("PROBLEMA: a linha do osciloscopio nao aparece")
        ok = False
    if bars < 300:
        print("PROBLEMA: as barras do espectro nao aparecem")
        ok = False
    print("analisador ok" if ok else "analisador FALHOU")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "out/test-screen.png"))
