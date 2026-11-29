#!/usr/bin/env python3
"""Ícones das teclas do D6 (100x100, JPEG, JÁ GIRADOS 180 graus, como o driver espera)
em user/ui_assets/, e conferência do registro de apps.

    python scripts/make-ui-icons.py            gera os launch_* que faltam (lidos de user/src/registry.rs)
    python scripts/make-ui-icons.py --force    regera também os que existem (só os desenhados aqui)
    python scripts/make-ui-icons.py --check    só confere o registro (binário, ícone, posições); sem PIL

Um app novo no registro ganha um ícone padrão (bloco colorido com o nome); para um desenho
próprio, acrescente uma função `draw_<nome>` em DRAWERS.
"""
import hashlib
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
USER = ROOT / "user"
OUT = USER / "ui_assets"
REGISTRY = USER / "src" / "registry.rs"
APP_RE = re.compile(
    r'AppInfo\s*\{\s*name:\s*"([^"]+)",\s*path:\s*"([^"]+)",\s*pos:\s*(\d+),\s*icon:\s*crate::icon!\("([^"]+)"\)')
POS_RE = re.compile(r"pub const (POS_\w+): usize = (\d+);")
RESERVED_ICONS = re.findall(r'pub const ICON_\w+: &\[u8\] = crate::icon!\("([^"]+)"\)',
                            REGISTRY.read_text(encoding="utf-8"))


def read_registry():
    text = REGISTRY.read_text(encoding="utf-8")
    apps = [(n, p, int(pos), icon) for n, p, pos, icon in APP_RE.findall(text)]
    reserved = {name: int(v) for name, v in POS_RE.findall(text)}
    return apps, reserved


def check():
    """Confere o registro. Retorna a lista de problemas."""
    apps, reserved = read_registry()
    problems = []
    if not apps:
        problems.append("nenhum app lido de registry.rs (formato mudou?)")
    seen = {}
    for name, path, pos, icon in apps:
        prog = path.rsplit("/", 1)[-1].lower()
        if not (USER / "src" / "bin" / f"{prog}.rs").exists():
            problems.append(f"{name}: user/src/bin/{prog}.rs nao existe (path {path})")
        if not (OUT / f"{icon}.jpg").exists():
            problems.append(f"{name}: icone ui_assets/{icon}.jpg falta (rode sem --check para gerar)")
        if not 0 <= pos <= 14:
            problems.append(f"{name}: posicao {pos} fora de 0-14")
        seen.setdefault(pos, []).append(name)
    for pos in reserved.values():
        seen.setdefault(pos, []).append("reservada")
    for pos, names in seen.items():
        if len(names) > 1:
            problems.append(f"posicao {pos} repetida: {', '.join(names)}")
    for icon in RESERVED_ICONS:
        if not (OUT / f"{icon}.jpg").exists():
            problems.append(f"icone ui_assets/{icon}.jpg falta")
    return problems


# ------------------------------------------------------------------ desenho

def font(size):
    from PIL import ImageFont
    for name in ("arialbd.ttf", "arial.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default(size)


def save(im, icon):
    im = im.rotate(180)  # o aparelho espera a imagem girada
    im.save(OUT / f"{icon}.jpg", quality=90)
    print("gerado", OUT / f"{icon}.jpg")


def draw_nambench(name):
    from PIL import Image, ImageDraw
    im = Image.new("RGB", (100, 100), (12, 74, 70))  # verde-azulado escuro
    d = ImageDraw.Draw(im)
    # Forma de onda "saturada" (um amp distorcendo): seno cortado no topo e na base.
    pts = []
    for x in range(10, 91):
        y = 38 - 26 * math.sin((x - 10) / 80 * 2 * math.pi * 2)
        pts.append((x, max(24, min(52, y))))
    d.line(pts, fill=(255, 214, 90), width=3)
    d.line([(10, 38), (90, 38)], fill=(70, 130, 125), width=1)
    d.rectangle([12, 58, 88, 66], outline=(255, 255, 255), width=1)  # medidor de CPU
    d.rectangle([14, 60, 54, 64], fill=(120, 230, 160))
    f = font(15)
    for text, y in (("NAM", 70), ("bench", 84)):
        d.text(((100 - d.textlength(text, font=f)) / 2, y), text, font=f, fill=(255, 255, 255))
    return im


def draw_default(name):
    """Bloco colorido (cor tirada do nome) com o nome em até 3 linhas."""
    from PIL import Image, ImageDraw
    h = hashlib.sha1(name.encode()).digest()
    bg = (30 + h[0] % 90, 30 + h[1] % 90, 30 + h[2] % 90)
    im = Image.new("RGB", (100, 100), bg)
    d = ImageDraw.Draw(im)
    d.rectangle([4, 4, 95, 95], outline=(255, 255, 255), width=2)
    words = name.replace("(", " ").replace(")", " ").split()[:3]
    f = font(17)
    y = 50 - 11 * len(words)
    for w in words:
        d.text(((100 - d.textlength(w, font=f)) / 2, y), w, font=f, fill=(255, 255, 255))
        y += 22
    return im


# Desenhos próprios, por nome do ícone (launch_<x> -> draw_<x>). Os demais ícones do menu
# foram feitos à mão antes e só são regerados se faltarem.
DRAWERS = {"launch_nambench": draw_nambench}


def main():
    args = set(sys.argv[1:])
    if "--check" in args:
        problems = check()
        for p in problems:
            print("PROBLEMA:", p)
        print("registro ok" if not problems else f"{len(problems)} problema(s)")
        sys.exit(1 if problems else 0)

    apps, _ = read_registry()
    force = "--force" in args
    for name, _path, _pos, icon in apps:
        exists = (OUT / f"{icon}.jpg").exists()
        if exists and not (force and icon in DRAWERS):
            continue
        save(DRAWERS.get(icon, draw_default)(name), icon)
    problems = check()
    for p in problems:
        print("PROBLEMA:", p)
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
