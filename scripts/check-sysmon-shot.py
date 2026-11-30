#!/usr/bin/env python3
"""Confere a captura do painel do sistema (sysmon) feita pelo qemu-sysmon-test.ps1.

    python scripts/check-sysmon-shot.py out/test-screen.png

O fundo e escuro (0x0C1220) e cada nucleo tem uma cor propria nas linhas do grafico de carga; com os
queimadores ligados pelo menos duas dessas cores precisam aparecer em quantidade, e a tela precisa ter
os cartoes (0x162036).
"""
import sys
from collections import Counter

from PIL import Image

CORES = {"nucleo0": (0x40, 0xC0, 0xFF), "nucleo1": (0x60, 0xE0, 0x80), "nucleo2": (0xFF, 0xC0, 0x40), "nucleo3": (0xFF, 0x60, 0x90)}


def main(path):
    im = Image.open(path).convert("RGB")
    c = Counter(im.getdata())
    w, h = im.size
    ok = True
    present = {n: c[rgb] for n, rgb in CORES.items()}
    cards = c[(0x16, 0x20, 0x36)]
    bg = c[(0x0C, 0x12, 0x20)]
    print(f"tela {w}x{h}: cartoes {cards} px, fundo {bg} px, linhas {present}")
    if cards < w * h // 10:
        print("PROBLEMA: poucos pixels de cartao (o painel nao foi desenhado)")
        ok = False
    visiveis = sum(1 for v in present.values() if v > 60)
    if visiveis < 2:
        print(f"PROBLEMA: so {visiveis} cor(es) de nucleo visivel(is) (esperado >= 2)")
        ok = False
    print("painel ok" if ok else "painel FALHOU")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "out/test-screen.png"))
