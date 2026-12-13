#!/usr/bin/env python3
"""Icones das teclas do D6 do app `cadeia` (100x100, JPEG, JA GIRADOS 180 graus) em user/ui_assets/cadeia.

Pagina 1 (editar) = k0..k13, pagina 2 (cadeias paralelas e boards) = q0..q13; a tecla n do D6 = Fn do teclado
(0 = F1 ... 11 = F12, 12 = S-F1, 13 = S-F2; a 15 e o Menu). Cada tecla: pictograma grande (forma base + simbolo, cor do
grupo) e o texto em palavras completas, ate 2 linhas. A tabela abaixo e a mesma de PAG1/PAG2 em user/src/bin/cadeia.rs.

    python scripts/make-cadeia-icons.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "user" / "ui_assets" / "cadeia"
BRANCO = (255, 255, 255)
ESC = (12, 16, 24)
COR = {
    "edit": (18, 110, 62), "tira": (150, 40, 40), "nav": (30, 70, 140), "param": (80, 60, 150),
    "valor": (140, 85, 15), "board": (20, 105, 120), "cadeia": (140, 115, 10), "arq": (15, 125, 45),
    "neutro": (70, 75, 90),
}
# Cruz central do deck 5 x 3: tecla 3 acima, 7 esquerda, 8 centro, 9 direita, 13 abaixo (indices 2, 6, 7, 8, 12).
# (base, simbolo, linha1, linha2, grupo) por posicao; None = tecla sem icone. Igual a PAG1/PAG2/PAG4 de cadeia.rs.
PAG1 = [
    ("quad", "mais", "Plugin", "novo", "edit"),
    ("quad", "menos", "Tirar", "plugin", "tira"),
    ("", "cima", "Parâmetro", "acima", "param"),
    ("pag", "", "Próxima", "página", "neutro"),
    ("disco", "", "Gravar", "", "arq"),
    ("ctrl", "menos", "Diminuir", "valor", "valor"),
    ("", "esq", "Plugin", "anterior", "nav"),
    None,  # centro: icone do plugin selecionado (g*) ou v2
    ("", "dir", "Plugin", "seguinte", "nav"),
    ("ctrl", "mais", "Aumentar", "valor", "valor"),
    ("", "desfaz", "Desfazer", "", "neutro"),
    ("", "refaz", "Refazer", "", "neutro"),
    ("", "baixo", "Parâmetro", "abaixo", "param"),
    ("", "visto", "OK", "", "neutro"),
]
PAG2 = [
    ("barras", "mais", "Nova cadeia", "paralela", "cadeia"),
    ("barras", "menos", "Tirar cadeia", "paralela", "tira"),
    ("barras", "cima", "Cadeia", "anterior", "cadeia"),
    ("pag", "", "Próxima", "página", "neutro"),
    ("disco", "", "Gravar", "", "arq"),
    ("quad", "cima", "Plugin para", "cadeia acima", "edit"),
    ("quad", "esq", "Mover plugin", "para trás", "edit"),
    None,
    ("quad", "dir", "Mover plugin", "para frente", "edit"),
    ("quad", "baixo", "Plugin para", "cadeia abaixo", "edit"),
    ("", "desfaz", "Desfazer", "", "neutro"),
    ("", "refaz", "Refazer", "", "neutro"),
    ("barras", "baixo", "Cadeia", "seguinte", "cadeia"),
    ("", "visto", "OK", "", "neutro"),
]
PAG4 = [
    ("card", "mais", "Novo", "board", "board"),
    ("card", "menos", "Tirar", "board", "tira"),
    None,
    ("pag", "", "Próxima", "página", "neutro"),
    ("disco", "", "Gravar", "", "arq"),
    None,
    ("card", "esq", "Board", "anterior", "board"),
    None,
    ("card", "dir", "Board", "seguinte", "board"),
    None,
    ("", "desfaz", "Desfazer", "", "neutro"),
    ("", "refaz", "Refazer", "", "neutro"),
    None,
    ("", "visto", "OK", "", "neutro"),
]


def font(size):
    for name in ("arialbd.ttf", "arial.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default(size)


def seta(d, cx, cy, r, dirn, cor):
    p = {"esq": [(cx - r, cy), (cx + r, cy - r), (cx + r, cy + r)], "dir": [(cx + r, cy), (cx - r, cy - r), (cx - r, cy + r)],
         "cima": [(cx, cy - r), (cx - r, cy + r), (cx + r, cy + r)], "baixo": [(cx, cy + r), (cx - r, cy - r), (cx + r, cy - r)]}[dirn]
    d.polygon(p, fill=cor)


def pictograma(d, base, sim, cx, cy, cor):
    claro = tuple(min(255, c + 110) for c in cor)
    if base == "quad":
        d.rectangle([cx - 17, cy - 17, cx + 17, cy + 17], fill=claro)
    elif base == "card":
        d.rectangle([cx - 19, cy - 14, cx + 19, cy + 16], fill=claro)
        d.rectangle([cx - 19, cy - 14, cx + 19, cy - 8], fill=BRANCO)
    elif base == "ctrl":
        d.rectangle([cx - 21, cy - 3, cx + 21, cy + 3], fill=claro)
        d.rectangle([cx - 7, cy - 14, cx + 7, cy + 14], fill=claro)
    elif base == "barras":
        for k in range(3):
            d.rectangle([cx - 20, cy - 19 + k * 14, cx + 20, cy - 10 + k * 14], fill=claro)
    elif base == "disco":
        d.rectangle([cx - 18, cy - 18, cx + 18, cy + 18], fill=claro)
        d.rectangle([cx - 10, cy - 18, cx + 10, cy - 7], fill=BRANCO)
        d.rectangle([cx - 10, cy + 6, cx + 10, cy + 18], fill=ESC)
    elif base == "pag":
        d.rectangle([cx - 20, cy - 8, cx + 8, cy + 18], fill=claro)
        d.rectangle([cx - 8, cy - 18, cx + 20, cy + 8], fill=BRANCO)
    if base in ("", "disco", "pag"):
        pass
    r = 16 if base == "" else 9
    c = BRANCO if base == "" else ESC
    if sim == "mais":
        d.rectangle([cx - r, cy - 2, cx + r, cy + 2], fill=c)
        d.rectangle([cx - 2, cy - r, cx + 2, cy + r], fill=c)
    elif sim == "menos":
        d.rectangle([cx - r, cy - 2, cx + r, cy + 2], fill=c)
    elif sim in ("esq", "dir", "cima", "baixo"):
        seta(d, cx, cy, r, sim, c)
    elif sim == "visto":
        d.line([(cx - 17, cy), (cx - 5, cy + 13), (cx + 18, cy - 14)], fill=c, width=8)
    elif sim == "refaz":
        d.arc([cx - 16, cy - 14, cx + 16, cy + 18], 180, 340, fill=c, width=7)
        d.polygon([(cx + 21, cy - 4), (cx + 4, cy - 4), (cx + 12, cy - 18)], fill=c)
    elif sim == "desfaz":
        d.arc([cx - 16, cy - 14, cx + 16, cy + 18], 200, 360, fill=c, width=7)
        d.polygon([(cx - 21, cy - 4), (cx - 4, cy - 4), (cx - 12, cy - 18)], fill=c)


def linha(d, texto, y, tam):
    f = font(tam)
    while d.textlength(texto, font=f) > 92 and tam > 9:
        tam -= 1
        f = font(tam)
    d.text(((100 - d.textlength(texto, font=f)) / 2, y), texto, font=f, fill=BRANCO)


def gera(tabela, prefixo):
    for i, ent in enumerate(tabela):
        if ent is None:
            continue
        base, sim, l1, l2, grupo = ent
        tecla = f"F{i + 1}" if i < 12 else f"S-F{i - 11}"
        cor = COR[grupo]
        im = Image.new("RGB", (100, 100), cor)
        d = ImageDraw.Draw(im)
        d.rectangle([2, 2, 97, 97], outline=BRANCO, width=2)
        d.text((7, 5), tecla, font=font(13), fill=(215, 225, 245))
        pictograma(d, base, sim, 50, 34, cor)
        if l2:
            linha(d, l1, 57, 17)
            linha(d, l2, 77, 17)
        else:
            linha(d, l1, 66, 22)
        im.rotate(180).save(OUT / f"{prefixo}{i}.jpg", quality=92)


# pagina 3 (liga/desliga): (nome, cor) por plugin; os indices sao os de PLUG_NOMES em cadeia.rs
PLUGS = [("NAM", (130, 70, 200)), ("IR", (200, 120, 30)), ("Gate", (30, 120, 160)), ("Gain", (40, 130, 80)),
         ("EQ", (160, 60, 110)), ("Octave", (70, 90, 190)), ("Delay", (30, 130, 130)), ("Tuner", (150, 130, 20)),
         ("Resamp", (100, 100, 150)), ("Metronome", (140, 80, 60)), ("Meter", (60, 120, 60)), ("Mute", (120, 50, 50)),
         ("EQ interno", (160, 60, 110)), ("Plugin", (90, 90, 110))]


def gera_plugins():
    for i, (nome, cor) in enumerate(PLUGS):
        for lig in (True, False):
            c = cor if lig else (62, 66, 78)
            im = Image.new("RGB", (100, 100), c)
            d = ImageDraw.Draw(im)
            d.rectangle([2, 2, 97, 97], outline=BRANCO if lig else (120, 126, 140), width=2)
            # monograma do plugin em um quadrado claro
            d.rectangle([28, 8, 72, 40], fill=(235, 238, 245) if lig else (120, 126, 140))
            mono = nome.upper() if len(nome) <= 4 else nome[:3].upper()
            f = font(24 if len(mono) <= 2 else 18)
            d.text((50 - d.textlength(mono, font=f) / 2, 12 if len(mono) <= 2 else 15), mono, font=f, fill=c if lig else (50, 54, 64))
            linha(d, nome, 44, 15)
            # faixa de estado bem visivel
            d.rectangle([6, 66, 93, 92], fill=(20, 140, 60) if lig else (170, 40, 40))
            linha(d, "LIGADO" if lig else "DESLIGADO", 69, 17)
            if not lig:
                d.line([(6, 92), (93, 8)], fill=(255, 93, 93), width=4)
            im.rotate(180).save(OUT / f"g{i}{'a' if lig else 'b'}.jpg", quality=92)
    # Voltar e Mais plugins (S-F1 e S-F2 da pagina 3)
    for nome, sim, base, l1, l2 in (("v0", "", "pag", "Próxima", "página"), ("v1", "", "pag", "Mais", "plugins"), ("v2", "", "", "Selecione", "um plugin")):
        im = Image.new("RGB", (100, 100), COR["neutro"])
        d = ImageDraw.Draw(im)
        d.rectangle([2, 2, 97, 97], outline=BRANCO, width=2)
        pictograma(d, base, sim, 50, 34, COR["neutro"])
        if l2:
            linha(d, l1, 57, 17)
            linha(d, l2, 77, 17)
        else:
            linha(d, l1, 66, 22)
        im.rotate(180).save(OUT / f"{nome}.jpg", quality=92)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    gera(PAG1, "k")
    gera(PAG2, "q")
    gera(PAG4, "r")
    gera_plugins()
    print(f"{len(PAG1) + len(PAG2)} icones em {OUT}")


if __name__ == "__main__":
    main()
