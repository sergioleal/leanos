#!/usr/bin/env python3
"""Icones das teclas do D6 do app `cadeia` (100x100, JPEG, JA GIRADOS 180 graus) em user/ui_assets/cadeia.

Pagina 1 (editar) = k0..k13, pagina 2 (cadeias paralelas e boards) = q0..q13; a tecla n do D6 = Fn do teclado
(0 = F1 ... 11 = F12, 12 = S-F1, 13 = S-F2; a 15 e o Menu). Cada tecla: pictograma grande (forma base + simbolo, cor do
grupo) e o texto em palavras completas, ate 2 linhas. A tabela abaixo e a mesma de PAG1/PAG2 em user/src/bin/cadeia.rs.

    python scripts/make-cadeia-icons.py
"""
import sys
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
# Posicao espelha funcao: horizontal = ao longo da cadeia, vertical = atraves, centro (8) = liga/desliga (pag. 1) ou nova cadeia (pag. 2).
# (base, simbolo, linha1, linha2, grupo) por posicao 0..13 (a 15 e o Menu); None = sem icone. Igual a PAG1/PAG2/PAG4 de cadeia.rs.
PAG1 = [
    ("quad", "mais", "Plugin", "novo", "edit"),
    ("ctrl", "menos", "Diminuir", "valor", "valor"),
    ("", "cima", "Parâmetro", "acima", "param"),
    ("ctrl", "mais", "Aumentar", "valor", "valor"),
    None,  # tecla 5: troca de vista (w1/w2)
    ("", "desfaz", "Desfazer", "", "neutro"),  # tecla 6 (o passo fino / normal foi para a página 4, tecla 4)
    ("", "esq", "Plugin", "anterior", "nav"),
    None,  # centro: icone do plugin selecionado (g*) ou v2
    ("", "dir", "Plugin", "seguinte", "nav"),
    None,  # tecla 10: digitar valor (p_digitar); board anterior/seguinte ficam na página 4
    ("pag", "esq", "Página", "anterior", "neutro"),  # tecla 11 (à esquerda) em todas as páginas
    ("pag", "", "Próxima", "página", "neutro"),  # tecla 12 (à direita)
    ("", "baixo", "Parâmetro", "abaixo", "param"),
    ("disco", "", "Gravar", "", "arq"),
]
PAG2 = [
    ("barras", "menos", "Tirar cadeia", "paralela", "tira"),
    ("quad", "cima", "Plugin para", "cadeia acima", "edit"),
    ("barras", "cima", "Cadeia", "anterior", "cadeia"),
    ("quad", "baixo", "Plugin para", "cadeia abaixo", "edit"),
    None,  # vista
    ("quad", "menos", "Tirar", "plugin", "tira"),
    ("quad", "esq", "Mover plugin", "para trás", "edit"),
    ("barras", "mais", "Nova cadeia", "paralela", "cadeia"),
    ("quad", "dir", "Mover plugin", "para frente", "edit"),
    None,  # tecla 10: a mesma da página 1 (p_digitar / p_troca_m / p_troca_ir), escolhida pelo app
    ("pag", "esq", "Página", "anterior", "neutro"),
    ("pag", "", "Próxima", "página", "neutro"),
    ("barras", "baixo", "Cadeia", "seguinte", "cadeia"),
    ("disco", "", "Gravar", "", "arq"),
]
PAG4 = [
    ("card", "menos", "Tirar", "board", "tira"),
    ("", "refaz", "Refazer", "", "neutro"),
    ("midi", "", "MIDI", "aprender", "board"),
    None,  # tecla 4: passo fino / normal (p_fino / p_normal, muda com o estado)
    None,  # vista
    ("card", "esq", "Board", "anterior", "board"),
    ("", "desfaz", "Desfazer", "", "neutro"),
    ("card", "mais", "Novo", "board", "board"),
    None,  # tecla 9: digitar valor (p_digitar)
    ("card", "dir", "Board", "seguinte", "board"),
    ("pag", "esq", "Página", "anterior", "neutro"),
    ("pag", "", "Próxima", "página", "neutro"),
    None,
    ("disco", "", "Gravar", "", "arq"),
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
    elif base == "pedal":
        d.rectangle([cx - 16, cy - 20, cx + 16, cy + 20], fill=claro, outline=BRANCO, width=2)
        d.ellipse([cx - 11, cy - 15, cx - 3, cy - 7], fill=ESC)
        d.ellipse([cx + 3, cy - 15, cx + 11, cy - 7], fill=ESC)
        d.ellipse([cx - 4, cy - 2, cx + 4, cy + 6], fill=(64, 255, 128))
        d.ellipse([cx - 7, cy + 8, cx + 7, cy + 18], fill=(216, 220, 226), outline=ESC)
    elif base == "caixas":
        for k in range(3):
            d.rectangle([cx - 22 + k * 16, cy - 7, cx - 10 + k * 16, cy + 7], fill=claro, outline=BRANCO)
    elif base == "midi":
        # conector DIN de 5 pinos
        d.ellipse([cx - 20, cy - 20, cx + 20, cy + 20], fill=claro, outline=BRANCO, width=2)
        for ang in (180, 225, 270, 315, 360):
            import math
            r = 12
            x = cx + r * math.cos(math.radians(ang))
            y = cy + r * math.sin(math.radians(ang)) * -1 + 4
            d.ellipse([x - 3, y - 3, x + 3, y + 3], fill=ESC)
        d.rectangle([cx - 4, cy + 13, cx + 4, cy + 18], fill=ESC)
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
    elif sim == "x":
        d.line([(cx - 15, cy - 15), (cx + 15, cy + 15)], fill=c, width=8)
        d.line([(cx - 15, cy + 15), (cx + 15, cy - 15)], fill=c, width=8)
    elif sim in ("pcima", "pbaixo"):
        # seta dupla: página inteira acima / abaixo
        dd = -9 if sim == "pcima" else 9
        seta(d, cx, cy - dd, 11, sim[1:], c)
        seta(d, cx, cy + dd, 11, sim[1:], c)
    elif sim == "refaz":
        d.arc([cx - 16, cy - 14, cx + 16, cy + 18], 180, 340, fill=c, width=7)
        d.polygon([(cx + 21, cy - 4), (cx + 4, cy - 4), (cx + 12, cy - 18)], fill=c)
    elif sim == "desfaz":
        d.arc([cx - 16, cy - 14, cx + 16, cy + 18], 200, 360, fill=c, width=7)
        d.polygon([(cx - 21, cy - 4), (cx - 4, cy - 4), (cx - 12, cy - 18)], fill=c)


def linha(d, texto, y, tam, cor=None):
    f = font(tam)
    while d.textlength(texto, font=f) > 92 and tam > 9:
        tam -= 1
        f = font(tam)
    d.text(((100 - d.textlength(texto, font=f)) / 2, y), texto, font=f, fill=cor or BRANCO)


# Cor de cada cadeia (igual a CORES_CADEIA de cadeia.rs): fundo das teclas de cadeia no D6.
CORES = [0xC62828, 0x1565C0, 0x2E7D32, 0xF9A825, 0xEF6C00, 0xAD1457, 0x00838F, 0x6A1B9A]  # vermelho azul verde ambar laranja magenta ciano roxo


def texto_sobre(rgb):
    # preto-azulado sobre fundo claro, branco sobre fundo escuro (mesma regra de texto_sobre em cadeia.rs)
    lum = (rgb[0] * 299 + rgb[1] * 587 + rgb[2] * 114) // 1000
    return ESC if lum > 118 else BRANCO


def gera_cores():
    # cor{i}: página liga/desliga, tecla 9 = "Cadeia" atual (aperte: próxima); ca{i}/cs{i}: página cadeias,
    # tecla 3 / 5 = cadeia anterior / seguinte, no fundo da cor da cadeia de destino. Texto escuro (contraste).
    for i, hx in enumerate(CORES):
        cor = ((hx >> 16) & 255, (hx >> 8) & 255, hx & 255)
        for nome, sim, l1, l2 in ((f"cor{i}", "dir", "Cadeia", "próxima"), (f"cp{i}", "esq", "Cadeia", "anterior"), (f"ca{i}", "cima", "Cadeia", "anterior"),
                                  (f"cs{i}", "baixo", "Cadeia", "seguinte")):
            im = Image.new("RGB", (100, 100), cor)
            d = ImageDraw.Draw(im)
            tc = texto_sobre(cor)
            d.rectangle([2, 2, 97, 97], outline=tc, width=3)
            if nome.startswith("cor"):
                # fundo na cor da cadeia que vai ficar ativa ao apertar (a próxima); seta para a direita
                d.polygon([(34, 14), (34, 40), (68, 27)], fill=tc)
            elif nome.startswith("cp"):
                # cadeia anterior: seta para a esquerda (na imagem já girada 180 graus: desenhada espelhada abaixo)
                d.polygon([(68, 14), (68, 40), (34, 27)], fill=tc)
            else:
                # seta escura (na imagem já girada: para cima = anterior, para baixo = seguinte)
                if sim == "cima":
                    d.polygon([(50, 14), (34, 40), (66, 40)], fill=tc)
                else:
                    d.polygon([(50, 40), (34, 14), (66, 14)], fill=tc)
            linha(d, l1, 52, 18, tc)
            linha(d, l2, 73, 18, tc)
            im.rotate(180).save(OUT / f"{nome}.jpg", quality=92)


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
    # Uma tecla por (plugin, ligado/desligado, cadeia): o FUNDO INTEIRO da tecla e a cor da cadeia (CORES, igual a
    # CORES_CADEIA de cadeia.rs), para ver de longe a que cadeia o pedal pertence; a cor do TIPO de plugin fica so na
    # plaquinha do monograma. Nome: g{plugin}{a|b}c{cadeia}.jpg (a = ligado, b = desligado).
    for kc, hx in enumerate(CORES):
        fundo = ((hx >> 16) & 255, (hx >> 8) & 255, hx & 255)
        for i, (nome, cor) in enumerate(PLUGS):
            for lig in (True, False):
                # desligado: a mesma cor da cadeia, bem mais escura (ainda reconhecivel) e riscada
                c = fundo if lig else tuple(int(v * 0.42) for v in fundo)
                txt = texto_sobre(fundo) if lig else BRANCO
                borda = texto_sobre(fundo) if lig else (200, 204, 214)
                im = Image.new("RGB", (100, 100), c)
                d = ImageDraw.Draw(im)
                d.rectangle([0, 0, 99, 99], outline=borda, width=3)
                # plaquinha do monograma na cor do tipo de plugin
                d.rectangle([10, 9, 64, 37], fill=cor if lig else (70, 74, 86), outline=borda, width=2)
                mono = nome.upper() if len(nome) <= 4 else nome[:3].upper()
                f = font(24 if len(mono) <= 2 else 18)
                d.text((37 - d.textlength(mono, font=f) / 2, 11 if len(mono) <= 2 else 14), mono, font=f, fill=BRANCO)
                # LED (aceso verde com anel / apagado cinza escuro)
                if lig:
                    d.ellipse([70, 8, 92, 30], fill=(255, 255, 255))
                    d.ellipse([73, 11, 89, 27], fill=(20, 170, 70))
                else:
                    d.ellipse([70, 8, 92, 30], fill=(80, 86, 106))
                    d.ellipse([73, 11, 89, 27], fill=(35, 38, 46))
                linha(d, nome, 41, 15, txt)
                # chave liga/desliga: botao a direita (ligado) ou a esquerda (desligado)
                d.rounded_rectangle([20, 59, 80, 77], radius=9, fill=(30, 140, 75) if lig else (58, 63, 76), outline=borda, width=2)
                if lig:
                    d.ellipse([62, 61, 78, 75], fill=BRANCO)
                else:
                    d.ellipse([22, 61, 38, 75], fill=(150, 156, 168))
                linha(d, "LIGADO" if lig else "DESLIGADO", 80, 15, txt)
                if not lig:
                    d.line([(6, 94), (93, 6)], fill=(255, 93, 93), width=3)
                im.rotate(180).save(OUT / f"g{i}{'a' if lig else 'b'}c{kc}.jpg", quality=92)
    # Voltar e Mais plugins (S-F1 e S-F2 da pagina 3)
    for nome, sim, base, l1, l2 in (("v0", "", "pag", "Próxima", "página"), ("v1", "esq", "pag", "Página", "anterior"), ("v2", "", "", "Selecione", "um plugin"),
                                       ("w1", "", "caixas", "Vista", "caixas"), ("w2", "", "pedal", "Vista", "pedaleira"),
                                       ("w3", "", "pedal", "Vista", "realista")):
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


# Teclas dos diálogos (o D6 sempre mostra os comandos da tela atual): (arquivo, base, símbolo, linha1, linha2, grupo).
# Os mesmos textos de teclas_modal() em cadeia.rs.
MODAIS = [
    ("m_cima", "", "cima", "Item", "acima", "param"),
    ("m_baixo", "", "baixo", "Item", "abaixo", "param"),
    ("m_rcima", "", "cima", "Rolar", "acima", "param"),
    ("m_rbaixo", "", "baixo", "Rolar", "abaixo", "param"),
    ("m_pcima", "", "pcima", "Página", "acima", "param"),
    ("m_pbaixo", "", "pbaixo", "Página", "abaixo", "param"),
    ("m_cancelar", "", "x", "Cancelar", "", "tira"),
    ("m_fechar", "", "x", "Fechar", "", "neutro"),
    ("m_voltar", "", "esq", "Voltar", "", "neutro"),
    ("m_ok", "", "visto", "OK", "", "arq"),
    ("m_escolher", "", "visto", "Escolher", "", "arq"),
    ("m_acrescentar", "quad", "mais", "Acrescentar", "plugin", "edit"),
    ("m_gravar", "disco", "", "Gravar", "mapeamento", "arq"),
    ("m_apagar", "", "menos", "Apagar", "", "tira"),
    ("m_aprender", "midi", "", "Aprender", "", "board"),
    ("m_desfazer", "", "desfaz", "Desfazer", "", "neutro"),
    ("m_apagar_c", "", "esq", "Apagar", "", "tira"),
    ("p_fino", "ctrl", "menos", "Passo", "fino", "valor"),
    ("p_normal", "ctrl", "mais", "Passo", "normal", "valor"),
    ("p_digitar", "ctrl", "", "Digitar", "valor", "valor"),
    ("p_troca_m", "quad", "dir", "Trocar", "modelo", "arq"),
    ("p_troca_ir", "quad", "dir", "Trocar", "IR", "arq"),
    ("m_iritem", "", "dir", "Ir ao", "item", "arq"),
]
# teclado numérico do diálogo "digitar valor": (arquivo, texto grande, grupo)
NUMEROS = [(f"n{d}", str(d), "neutro") for d in range(10)] + [("n_ponto", ".", "neutro"), ("n_sinal", "±", "valor")]


def gera_numeros():
    for nome, txt, grupo in NUMEROS:
        cor = COR[grupo]
        im = Image.new("RGB", (100, 100), cor)
        d = ImageDraw.Draw(im)
        d.rectangle([2, 2, 97, 97], outline=BRANCO, width=2)
        f = font(64)
        bb = d.textbbox((0, 0), txt, font=f)
        d.text(((100 - (bb[2] - bb[0])) / 2 - bb[0], (100 - (bb[3] - bb[1])) / 2 - bb[1] - 2), txt, font=f, fill=BRANCO)
        im.rotate(180).save(OUT / f"{nome}.jpg", quality=92)


def gera_erros():
    # tecla 14 com erros de validação: continua "Gravar" (disco), em vermelho, com o número de erros
    # (e1..e9, e9mais); apertar tenta gravar e abre a lista de erros. vazio = tecla sem função (preta)
    Image.new("RGB", (100, 100), (0, 0, 0)).save(OUT / "vazio.jpg", quality=92)
    for n in list(range(1, 10)) + ["9mais"]:
        cor = (170, 40, 52)
        im = Image.new("RGB", (100, 100), cor)
        d = ImageDraw.Draw(im)
        d.rectangle([2, 2, 97, 97], outline=BRANCO, width=2)
        pictograma(d, "disco", "", 50, 30, cor)
        txt = "9+ erros" if n == "9mais" else (f"{n} erro" if n == 1 else f"{n} erros")
        linha(d, "Gravar", 58, 19)
        linha(d, txt, 79, 17)
        im.rotate(180).save(OUT / f"e{n}.jpg", quality=92)


def gera_modais():
    for nome, base, sim, l1, l2, grupo in MODAIS:
        cor = COR[grupo]
        im = Image.new("RGB", (100, 100), cor)
        d = ImageDraw.Draw(im)
        d.rectangle([2, 2, 97, 97], outline=BRANCO, width=2)
        pictograma(d, base, sim, 50, 34, cor)
        if l2:
            linha(d, l1, 57, 17)
            linha(d, l2, 77, 17)
        else:
            linha(d, l1, 66, 22)
        im.rotate(180).save(OUT / f"{nome}.jpg", quality=92)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    if "--so-modais" in sys.argv:
        gera_modais()
        gera_numeros()
        gera_erros()
        print(f"{len(MODAIS) + len(NUMEROS)} icones dos dialogos em {OUT}")
        return
    gera(PAG1, "k")
    gera(PAG2, "q")
    gera(PAG4, "r")
    gera_plugins()
    gera_cores()
    gera_modais()
    gera_numeros()
    gera_erros()
    print(f"{len(PAG1) + len(PAG2)} icones em {OUT}")


if __name__ == "__main__":
    main()
