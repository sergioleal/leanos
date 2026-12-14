# Gera OFFLINE (no PC) os sprites da vista PEDALEIRA do app cadeia: pedais com chanfro iluminado, esmalte com
# granulado ou alumínio escovado, parafusos, chave de pé cromada, LEDs com lente e brilho, botões serrilhados em
# 64 ângulos, cabos e plugues, caixas de ENTRADA/SAÍDA, carpete da pedaleira, trilhos e displays de LED de
# 7 segmentos. Tudo é desenhado em 4x (supersampling) e reduzido, com sombras suaves (blur).
#
# Saída: user/ui_assets/cadeia/pedaleira/pedaleira.pak (todas as imagens em QOI, RGBA, num só arquivo). O app só
# compõe (alfa) esses sprites; nada é desenhado com linhas/retângulos em tempo real nem girado por quadro.
#
# Fonte: Aileron (OFL), a que vem com o Pillow (ImageFont.load_default). Requer Pillow e numpy.
#   python scripts/make-pedaleira.py
#
# Com --render <pasta> [--paleta A|B], os corpos dos pedais e o botão vêm do render físico do Blender
# (scripts/blender-palco.py, mesma grade de projeto: 240 x 330, câmera inclinada 14 graus) em vez do desenho em
# numpy; o resto (LED, cabos, plugues, caixas, rótulos) continua daqui.
#   python scripts/make-pedaleira.py --render C:\tmp\cad_ref\render --paleta A
import argparse
import math
import os
import re
import struct

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

SS = 4
AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
SAIDA = os.path.join(RAIZ, "user", "ui_assets", "cadeia", "pedaleira")
RNG = np.random.default_rng(20261213)

LUZ = np.array([-0.45, -0.62, 0.64])
LUZ = LUZ / np.linalg.norm(LUZ)
MEIO = LUZ + np.array([0.0, 0.0, 1.0])
MEIO = MEIO / np.linalg.norm(MEIO)


def fonte(px):
    return ImageFont.load_default(max(6, int(round(px))))


def hexrgb(c):
    return np.array([(c >> 16) & 255, (c >> 8) & 255, c & 255], dtype=np.float32) / 255.0


def para_img(rgb, a):
    """rgb (H,W,3) 0..1 e alfa (H,W) 0..1 -> Image RGBA."""
    arr = np.dstack([np.clip(rgb, 0, 1), np.clip(a, 0, 1)[..., None]])
    return Image.fromarray((arr * 255 + 0.5).astype(np.uint8), "RGBA")


def reduz(img, w, h):
    return img.resize((w, h), Image.Resampling.BOX)


def ruido(h, w, sigma, amp=1.0):
    """Ruído suave (gaussiano filtrado no espaço de frequência: periódico)."""
    n = RNG.standard_normal((h, w))
    fy = np.fft.fftfreq(h)[:, None]
    fx = np.fft.fftfreq(w)[None, :]
    g = np.exp(-2 * (np.pi ** 2) * (sigma ** 2) * (fx ** 2 + fy ** 2))
    r = np.real(np.fft.ifft2(np.fft.fft2(n) * g))
    r = r / (r.std() + 1e-9)
    return r * amp


def ruido_escovado(h, w, sx, sy, amp=1.0):
    n = RNG.standard_normal((h, w))
    fy = np.fft.fftfreq(h)[:, None]
    fx = np.fft.fftfreq(w)[None, :]
    g = np.exp(-2 * (np.pi ** 2) * ((sx * fx) ** 2 + (sy * fy) ** 2))
    r = np.real(np.fft.ifft2(np.fft.fft2(n) * g))
    return r / (r.std() + 1e-9) * amp


def sd_retangulo(w, h, r):
    """Distância com sinal a um retângulo arredondado de w x h (positiva fora)."""
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32) + 0.5
    qx = np.abs(xx - w / 2) - (w / 2 - r)
    qy = np.abs(yy - h / 2) - (h / 2 - r)
    fora = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) - r
    dentro = np.minimum(np.maximum(qx, qy), 0)
    return fora + dentro


def ilumina(altura, escala):
    """Normais da altura (em pixels) -> (difusa relativa, especular)."""
    gy, gx = np.gradient(altura * escala)
    nz = np.ones_like(gx)
    n = np.dstack([-gx, -gy, nz])
    n = n / np.linalg.norm(n, axis=2, keepdims=True)
    dif = np.clip(n @ LUZ, 0, 1) / LUZ[2]
    esp = np.clip(n @ MEIO, 0, 1)
    return dif, esp, n


def sombra(alfa_img, raio, dx, dy, opac):
    a = alfa_img.filter(ImageFilter.GaussianBlur(raio))
    base = Image.new("RGBA", alfa_img.size, (0, 0, 0, 0))
    preto = Image.new("RGBA", alfa_img.size, (4, 5, 8, 255))
    m = Image.eval(a, lambda v: int(v * opac))
    base.paste(preto, (dx, dy), m)
    return base


def disco_metal(r, cor=(0.78, 0.80, 0.84), cromo=False):
    """Domo metálico de raio r (em px de 4x): devolve (rgb, alfa)."""
    d = int(np.ceil(r * 2 + 2))
    yy, xx = np.mgrid[0:d, 0:d].astype(np.float32) + 0.5
    x = (xx - d / 2) / r
    y = (yy - d / 2) / r
    rr = np.hypot(x, y)
    a = np.clip((1 - rr) * r + 0.5, 0, 1)
    nz = np.sqrt(np.clip(1 - rr ** 2, 0, 1))
    n = np.dstack([x, y, nz])
    if cromo:
        # reflexo de ambiente: céu claro em cima, horizonte escuro, chão médio
        ry = 2 * nz * y
        ceu = np.clip(0.98 - 0.25 * (ry + 1), 0.25, 1)
        hor = np.exp(-((ry - 0.15) ** 2) / 0.02)
        v = ceu * (1 - 0.75 * hor) + 0.18 * np.clip(ry, 0, 1)
        esp = np.clip(n @ MEIO, 0, 1) ** 60
        rgb = np.dstack([v * 0.96, v * 0.98, v * 1.0]) + esp[..., None] * 0.9
    else:
        dif = np.clip(n @ LUZ, 0, 1)
        esp = np.clip(n @ MEIO, 0, 1) ** 30
        rgb = np.array(cor)[None, None, :] * (0.35 + 0.75 * dif[..., None]) + esp[..., None] * 0.6
    return rgb, a


def cola(base, img, x, y):
    """alpha_composite com posição (pode ser negativa ou parcial)."""
    base.alpha_composite(img, (int(round(x)), int(round(y))))


def disco_img(r, **kw):
    rgb, a = disco_metal(r, **kw)
    return para_img(rgb, a)


def parafuso(r):
    """Parafuso Phillips com sombra (imagem 4x)."""
    d = int(r * 2 + 8)
    im = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    m = Image.new("L", (d, d), 0)
    ImageDraw.Draw(m).ellipse([4, 4, 4 + 2 * r, 4 + 2 * r], fill=255)
    cola(im, sombra(m, r * 0.35, int(r * 0.2), int(r * 0.3), 0.7), 0, 0)
    cola(im, disco_img(r, cor=(0.72, 0.74, 0.78)), 4 - 1, 4 - 1)
    dr = ImageDraw.Draw(im)
    c = d / 2
    for ang in (0.35, 0.35 + np.pi / 2):
        dx, dy = np.cos(ang) * r * 0.62, np.sin(ang) * r * 0.62
        dr.line([c - dx + r * 0.08, c - dy + r * 0.08, c + dx + r * 0.08, c + dy + r * 0.08], fill=(235, 238, 242, 160), width=max(2, int(r * 0.2)))
        dr.line([c - dx, c - dy, c + dx, c + dy], fill=(30, 32, 36, 255), width=max(2, int(r * 0.24)))
    return im


def porca_sextavada(r):
    """Porca sextavada (base da chave de pé), facetada pela luz."""
    d = int(r * 2 + 6)
    im = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    c = d / 2
    for k in range(6):
        a0 = np.pi / 6 + k * np.pi / 3
        a1 = a0 + np.pi / 3
        p = [(c, c), (c + r * np.cos(a0), c + r * np.sin(a0)), (c + r * np.cos(a1), c + r * np.sin(a1))]
        am = (a0 + a1) / 2
        nrm = np.array([np.cos(am) * 0.55, np.sin(am) * 0.55, 0.83])
        v = 0.30 + 0.75 * max(0.0, float(nrm @ LUZ))
        cor = tuple(int(255 * min(1, v * q)) for q in (0.92, 0.94, 0.98)) + (255,)
        ImageDraw.Draw(im).polygon(p, fill=cor)
    return im


def chave_de_pe(r):
    """Chave de pé cromada: porca sextavada + botão em domo cromado (imagem 4x, com sombra)."""
    d = int(r * 2.9)
    im = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    c = d / 2
    m = Image.new("L", (d, d), 0)
    ImageDraw.Draw(m).ellipse([c - r * 1.15, c - r * 1.15, c + r * 1.15, c + r * 1.15], fill=255)
    cola(im, sombra(m, r * 0.25, int(r * 0.12), int(r * 0.22), 0.8), 0, 0)
    p = porca_sextavada(r * 1.18)
    cola(im, p, c - p.size[0] / 2, c - p.size[1] / 2)
    anel = disco_img(r * 0.98, cromo=True)
    cola(im, anel, c - anel.size[0] / 2, c - anel.size[1] / 2)
    topo = disco_img(r * 0.74, cromo=True)
    # borda escura entre o anel e o topo
    m2 = Image.new("L", (d, d), 0)
    ImageDraw.Draw(m2).ellipse([c - r * 0.80, c - r * 0.80, c + r * 0.80, c + r * 0.80], fill=200)
    cola(im, sombra(m2, r * 0.06, 0, int(r * 0.05), 0.8), 0, 0)
    cola(im, topo, c - topo.size[0] / 2, c - topo.size[1] / 2)
    return im


def bisel_led(r):
    """Aro cromado do LED (o miolo, a lente, é outro sprite)."""
    d = int(r * 2 + 6)
    im = Image.new("RGBA", (d, d), (0, 0, 0, 0))
    m = Image.new("L", (d, d), 0)
    ImageDraw.Draw(m).ellipse([3, 3, 3 + 2 * r, 3 + 2 * r], fill=255)
    cola(im, sombra(m, r * 0.2, int(r * 0.1), int(r * 0.2), 0.7), 0, 0)
    cola(im, disco_img(r, cromo=True), 3 - 1, 3 - 1)
    furo = r * 0.66
    ImageDraw.Draw(im).ellipse([d / 2 - furo, d / 2 - furo, d / 2 + furo, d / 2 + furo], fill=(10, 12, 12, 255))
    return im


# A Aileron não tem letras acentuadas nem o µ: desenha-se a letra base e o acento por cima (no 4x, com AA).
ACENTOS = {"Â": ("A", "^"), "Ê": ("E", "^"), "Ô": ("O", "^"), "Á": ("A", "´"), "É": ("E", "´"), "Í": ("I", "´"),
           "Ó": ("O", "´"), "Ú": ("U", "´"), "Ã": ("A", "~"), "Õ": ("O", "~"), "â": ("a", "^"), "ê": ("e", "^"),
           "ô": ("o", "^"), "á": ("a", "´"), "é": ("e", "´"), "í": ("ı", "´"), "ó": ("o", "´"), "ã": ("a", "~"),
           "µ": ("u", "µ")}


def _texto_cru(dr, xy, s, f, px, cor, contorno):
    base = "".join(ACENTOS.get(c, (c, None))[0] for c in s)
    base = base.replace("ı", "i")
    dr.text(xy, base, font=f, fill=cor, anchor="ls", stroke_width=contorno, stroke_fill=cor)
    x0, yb = xy
    larg = max(1.0, px * 0.085) + contorno
    for i, c in enumerate(s):
        if c not in ACENTOS:
            continue
        b, ac = ACENTOS[c]
        xa = x0 + f.getlength(base[:i])
        wc = f.getlength(base[i])
        alto = px * (0.72 if b.isupper() else 0.52)
        top, bot = yb - alto - px * 0.30, yb - alto - px * 0.08
        if ac == "^":
            dr.line([(xa + wc * 0.22, bot), (xa + wc * 0.5, top), (xa + wc * 0.78, bot)], fill=cor, width=int(larg), joint="curve")
        elif ac == "´":
            dr.line([(xa + wc * 0.38, bot), (xa + wc * 0.68, top)], fill=cor, width=int(larg))
        elif ac == "~":
            pts = [(xa + wc * (0.15 + 0.7 * k / 10), (top + bot) / 2 - np.sin(k / 10 * 2 * np.pi) * (bot - top) * 0.35) for k in range(11)]
            dr.line(pts, fill=cor, width=int(larg), joint="curve")
        elif ac == "µ":
            dr.line([(xa + wc * 0.16, yb - px * 0.45), (xa + wc * 0.16, yb + px * 0.22)], fill=cor, width=int(larg * 1.15))


def medida(s, f):
    base = "".join(ACENTOS.get(c, (c, None))[0] for c in s).replace("ı", "i")
    return f.getlength(base)


def texto(im, xy, s, px, cor, ancora="mm", contorno=0, sombra_cor=None, sombra_d=(0, 0)):
    """Texto centrado (ancora "mm") ou alinhado à esquerda no meio da altura ("lm"), com os acentos desenhados."""
    dr = ImageDraw.Draw(im)
    f = fonte(px)
    w = medida(s, f)
    x = xy[0] - w / 2 if ancora == "mm" else xy[0]
    y = xy[1] + px * 0.36
    if sombra_cor is not None:
        _texto_cru(dr, (x + sombra_d[0], y + sombra_d[1]), s, f, px, sombra_cor, contorno)
    _texto_cru(dr, (x, y), s, f, px, cor, contorno)


# ---------------------------------------------------------------- catálogo dos plugins (o mesmo do app)

def params_conhecidos():
    src = open(os.path.join(RAIZ, "rigpkg", "src", "lib.rs"), encoding="utf-8").read()
    out = {}
    for m in re.finditer(r'KnownPlugin \{ id: "com\.leanos\.(\w+)", assets: &\[[^\]]*\], params: &\[(.*?)\], cost_us', src):
        out[m.group(1)] = re.findall(r'\("(\w+)",', m.group(2))
    return out


KNOWN = params_conhecidos()
# (índice do app, id curto, nome no pedal, categoria, cor, acabamento, cor do texto)
PEDAIS = [
    (0, "nam", "NAM", "AMPLIFICADOR", 0xB8862E, "flocos", 0x17110A),
    (1, "ir", "IR", "GABINETE", 0x222428, "textura", 0xE9DFC6),
    (2, "gate", "GATE", "DINÂMICA", 0x23695A, "esmalte", 0xF4F1E8),
    (3, "gain", "GAIN", "GANHO", 0xB0221B, "esmalte", 0xFAF4EC),
    (4, "eq", "EQ", "EQUALIZADOR", 0xC6CBD1, "escovado", 0x15171A),
    (5, "octave", "OCTAVE", "OITAVA", 0x55358A, "flocos", 0xF3EEFA),
    (6, "delay", "DELAY", "ECO", 0x245BA6, "esmalte", 0xF2F6FC),
    (7, "tuner", "TUNER", "AFINADOR", 0x1B1C1F, "esmalte", 0xE8EAEE),
    (8, "resamp", "RESAMP", "REAMOSTRAGEM", 0x8A9097, "escovado", 0x101214),
    (9, "metronome", "METRONOME", "METRÔNOMO", 0xD8742A, "esmalte", 0x1A120A),
    (10, "meter", "METER", "MEDIDOR", 0x353B44, "flocos", 0xE6E8EC),
    (11, "mute", "MUTE", "MUDO", 0x6A1B27, "esmalte", 0xF6EDEE),
    (12, None, "EQ", "EQ DO BOARD", 0xD3D6DA, "escovado", 0x15171A),
    (13, None, "PLUGIN", "LOPS", 0x50555C, "esmalte", 0xEEEEEE),
]


def rotulos_dos_botoes(ix, idc):
    if ix == 12:
        return ["freq", "ganho", "q"]
    if idc is None:
        return []
    return KNOWN.get(idc, [])[:6]


# ---------------------------------------------------------------- geometria (unidades do tamanho G; P = escala)

TAM = {
    "x": dict(W=288, H=396, pad=24, esc=1.2),  # 1080p: 4 pedais por fileira
    "g": dict(W=240, H=330, pad=20, esc=1.0),
    "p": dict(W=112, H=154, pad=10, esc=112 / 240),
}
# grade dos botões (a mesma do blender-palco.py e do app): botão de 46, colunas a 70, fileiras 116/188; o arco
# (raio 27) não encosta no vizinho nem na serigrafia (conferido por scripts/verifica-serigrafia.py)
KNOB_D = 46
KNOB_Y = (116, 188)
KNOB_DX = 70
KNOB_Q = KNOB_D + 20  # quadro do botão no atlas
RAIO_ARCO = KNOB_D / 2 + 4
ARCO_LARG = 3.5  # meia largura do arco com o brilho (para o teste de pixels)
LED_C = (120, 250)  # só no desenho de reserva (numpy, sem render)
LED_TOPO = (120, 22)  # corpos renderizados: LED no topo (placa pisável embaixo)
PE_C = (120, 296)


def pos_botoes(n):
    n = min(n, 6)
    pos = []
    linhas = [min(n, 3), max(0, n - 3)]
    for r, cols in enumerate(linhas):
        for c in range(cols):
            pos.append((120 + (c - (cols - 1) / 2) * KNOB_DX, KNOB_Y[r]))
    return pos


def corpo(ix, idc, nome, cat, cor, acab, cor_txt, tam):
    t = TAM[tam]
    e = t["esc"]
    W, H, pad = t["W"], t["H"], t["pad"]
    Ws, Hs = W * SS, H * SS
    r = 16 * e * SS
    bev = 9 * e * SS
    sd = sd_retangulo(Ws, Hs, r)
    a = np.clip(0.5 - sd, 0, 1)
    dentro = np.clip(-sd / bev, 0, 1)
    alt = np.sqrt(1 - (1 - dentro) ** 2) * bev
    # degrau do painel (a tampa é levemente rebaixada a 22 px da borda)
    deg = np.clip((-sd - 20 * e * SS) / (2.0 * SS), 0, 1)
    alt = alt - deg * 0.8 * SS
    dif, esp, n = ilumina(alt, 1.0)
    base = hexrgb(cor)
    yy = np.linspace(0, 1, Hs)[:, None]
    grad = 1.10 - 0.20 * yy
    if acab == "escovado":
        tex = ruido_escovado(Hs, Ws, 60 * SS, 0.6 * SS, 0.035)
        cor_b = base[None, None, :] * (grad[..., None] + tex[..., None])
        brilho = 0.10
        expo = 18
    elif acab == "textura":
        tex = ruido(Hs, Ws, 1.6 * SS, 0.06) + ruido(Hs, Ws, 6 * SS, 0.04)
        cor_b = base[None, None, :] * (grad[..., None] + tex[..., None]) + 0.02
        brilho = 0.06
        expo = 10
    elif acab == "flocos":
        tex = ruido(Hs, Ws, 0.9 * SS, 0.035)
        cor_b = base[None, None, :] * (grad[..., None] + tex[..., None])
        brilho = 0.35
        expo = 40
    else:
        tex = ruido(Hs, Ws, 1.2 * SS, 0.018)
        cor_b = base[None, None, :] * (grad[..., None] + tex[..., None])
        brilho = 0.45
        expo = 60
    luz = 0.32 + 0.72 * np.clip(dif, 0, 1.5)
    rgb = cor_b * luz[..., None] + (esp ** expo)[..., None] * brilho
    # reflexo do verniz: faixa diagonal suave no alto da tampa
    xx = np.linspace(0, 1, Ws)[None, :]
    faixa = np.exp(-(((xx * 0.55 + yy * 1.0) - 0.30) ** 2) / 0.010) * 0.10 * (1 if acab != "textura" else 0.3)
    rgb = rgb + faixa[..., None] * (dentro[..., None] > 0.99)
    # borda inferior que encosta na pedaleira: escurece a última faixa do chanfro
    img = para_img(rgb, a)

    dr = ImageDraw.Draw(img)
    # filete serigrafado contornando a tampa
    ins = 13 * e * SS
    dr.rounded_rectangle([ins, ins, Ws - ins, Hs - ins], radius=r * 0.6, outline=tuple(int(c * 255) for c in hexrgb(cor_txt)) + (70,), width=max(2, int(1.2 * e * SS)))
    # parafusos
    pr = 5.5 * e * SS
    m = 11 * e
    for (px, py) in ((m, m), (W - m, m), (m, H - m), (W - m, H - m)):
        p = parafuso(pr)
        cola(img, p, px * SS - p.size[0] / 2, py * SS - p.size[1] / 2)
    # texto: nome gravado e categoria
    ct = tuple(int(c * 255) for c in hexrgb(cor_txt))
    claro = sum(hexrgb(cor)) / 3 > 0.55
    somb = (255, 255, 255, 90) if claro else (0, 0, 0, 150)
    texto(img, (Ws / 2, 36 * e * SS), nome, 30 * e * SS, ct + (255,), contorno=int(0.6 * e * SS), sombra_cor=somb, sombra_d=(0, int(1.5 * e * SS)))
    if tam != "p":
        texto(img, (Ws / 2, 62 * SS), cat, 11 * SS, ct + (200,))
        for (kx, ky), s in zip(pos_botoes(len(rotulos_dos_botoes(ix, idc))), rotulos_dos_botoes(ix, idc)):
            texto(img, (kx * SS, (ky + KNOB_D / 2 + 9) * SS), s, 12.5 * SS, ct + (235,))
    # aro do LED e chave de pé
    b = bisel_led(11 * e * SS)
    cola(img, b, LED_C[0] * e * SS - b.size[0] / 2, LED_C[1] * e * SS - b.size[1] / 2)
    c = chave_de_pe(19 * e * SS)
    cola(img, c, PE_C[0] * e * SS - c.size[0] / 2, PE_C[1] * e * SS - c.size[1] / 2)
    # sombra do pedal e reduçao
    P = pad * SS
    tela = Image.new("RGBA", (Ws + 2 * P, Hs + 2 * P), (0, 0, 0, 0))
    am = Image.new("L", tela.size, 0)
    am.paste(img.getchannel("A"), (P, P))
    cola(tela, sombra(am, 7 * e * SS, int(5 * e * SS), int(9 * e * SS), 0.75), 0, 0)
    cola(tela, sombra(am, 2 * e * SS, int(1 * e * SS), int(2 * e * SS), 0.6), 0, 0)
    cola(tela, img, P, P)
    return reduz(tela, W + 2 * pad, H + 2 * pad), (pad, pad)


def botao(D, ang_graus, pad):
    """Botão (knob) serrilhado, ponteiro no ângulo dado (0 = para cima, horário). Luz fixa."""
    R = D / 2 * SS
    T = int((D + 2 * pad) * SS)
    c = T / 2
    yy, xx = np.mgrid[0:T, 0:T].astype(np.float32) + 0.5
    x = (xx - c) / R
    y = (yy - c) / R
    rr = np.hypot(x, y)
    th = np.arctan2(x, -y)  # 0 em cima, horário
    ang = np.radians(ang_graus)
    a = np.clip((1 - rr) * R + 0.5, 0, 1)
    # perfil: saia serrilhada (0.72..1) em rampa, topo plano escuro, miolo metálico
    dentes = 0.5 + 0.5 * np.cos(32 * (th - ang))
    saia = (rr > 0.72)
    alt = np.where(rr > 0.72, (1 - rr) / 0.28 * 0.25 + 0.75, 1.0) * R * 0.35
    alt = alt + saia * dentes * 0.025 * R
    gy, gx = np.gradient(alt)
    n = np.dstack([-gx, -gy, np.ones_like(gx)])
    n = n / np.linalg.norm(n, axis=2, keepdims=True)
    dif = np.clip(n @ LUZ, 0, 1) / LUZ[2]
    esp = np.clip(n @ MEIO, 0, 1)
    plast = np.array([0.075, 0.078, 0.085])
    rgb = plast[None, None, :] * (0.4 + 0.9 * dif[..., None]) + (esp ** 25)[..., None] * 0.35
    rgb = rgb + (saia * dentes * 0.05)[..., None]
    # miolo de alumínio torneado (reflexo cônico fixo em relação à luz)
    miolo = rr < 0.50
    conico = 0.58 + 0.30 * np.cos(2 * (th - np.radians(-35))) + ruido(T, T, 0.6 * SS, 0.02)
    alu = np.dstack([conico * 0.92, conico * 0.94, conico * 0.98])
    borda = np.clip((0.50 - rr) * R / (1.5 * SS), 0, 1)
    rgb = np.where(miolo[..., None], alu * (0.75 + 0.25 * borda[..., None]), rgb)
    # anel escuro em volta do miolo
    anel = np.exp(-((rr - 0.505) ** 2) / 0.0004)
    rgb = rgb * (1 - 0.6 * anel[..., None])
    img = para_img(rgb, a)
    # ponteiro branco (gira) da borda do miolo até perto da borda
    dr = ImageDraw.Draw(img)
    p0 = (c + np.sin(ang) * R * 0.30, c - np.cos(ang) * R * 0.30)
    p1 = (c + np.sin(ang) * R * 0.93, c - np.cos(ang) * R * 0.93)
    dr.line([p0, p1], fill=(16, 16, 18, 255), width=int(R * 0.16))
    dr.line([p0, p1], fill=(250, 250, 248, 255), width=int(R * 0.10))
    # sombra
    tela = Image.new("RGBA", (T, T), (0, 0, 0, 0))
    am = img.getchannel("A")
    cola(tela, sombra(am, R * 0.18, int(R * 0.10), int(R * 0.16), 0.85), 0, 0)
    cola(tela, img, 0, 0)
    return reduz(tela, D + 2 * pad, D + 2 * pad)


def atlas_botoes(D, pad, quadros=64):
    lado = D + 2 * pad
    at = Image.new("RGBA", (lado * 8, lado * (quadros // 8)), (0, 0, 0, 0))
    for k in range(quadros):
        ang = -135 + 270 * k / (quadros - 1)
        at.paste(botao(D, ang, pad), ((k % 8) * lado, (k // 8) * lado))
    return at


def lente_led(r, aceso):
    """Lente do LED: acesa (verde, com brilho em volta) ou apagada."""
    g = 3.2 if aceso else 1.3
    T = int(r * 2 * g * SS) + 4
    c = T / 2
    R = r * SS
    yy, xx = np.mgrid[0:T, 0:T].astype(np.float32) + 0.5
    rr = np.hypot(xx - c, yy - c) / R
    a = np.clip((1 - rr) * R + 0.5, 0, 1)
    if aceso:
        miolo = np.array([0.80, 1.0, 0.86])
        verde = np.array([0.10, 0.86, 0.36])
        t = np.clip(rr, 0, 1)[..., None]
        rgb = miolo * (1 - t) ** 1.5 + verde * (1 - (1 - t) ** 1.5)
        brilho = np.exp(-(rr ** 2) / 2.2) * 0.85
        rgb_g = np.dstack([np.full_like(rr, 0.15), np.full_like(rr, 0.95), np.full_like(rr, 0.40)])
        rgb_t = np.where(a[..., None] > 0, rgb, rgb_g)
        alfa = np.maximum(a, brilho * (rr > 0.9))
        img = para_img(rgb_t, alfa)
    else:
        t = np.clip(rr, 0, 1)[..., None]
        rgb = np.array([0.09, 0.16, 0.11]) * (1 - t) + np.array([0.03, 0.05, 0.04]) * t
        img = para_img(rgb + np.zeros((T, T, 3)), a)
    dr = ImageDraw.Draw(img)
    dr.ellipse([c - R * 0.55, c - R * 0.62, c - R * 0.05, c - R * 0.22], fill=(255, 255, 255, 150 if aceso else 70))
    lado = int(np.ceil(T / SS))
    return reduz(img, lado, lado)


def etiqueta_desligado(e):
    s = "DESLIGADO"
    px = (11 if e > 0.9 else 8) * SS
    f = fonte(px)
    w = medida(s, f) + 10 * SS
    h = int(px * 1.45)
    im = Image.new("RGBA", (int(w), h), (0, 0, 0, 0))
    ImageDraw.Draw(im).rounded_rectangle([0, 0, w - 1, h - 1], radius=h * 0.3, fill=(52, 10, 14, 235), outline=(150, 40, 46, 255), width=SS)
    texto(im, (w / 2, h / 2), s, px, (255, 150, 150, 255))
    return reduz(im, int(w / SS), int(h / SS))


def halo(tam):
    t = TAM[tam]
    e = t["esc"]
    W, H = t["W"], t["H"]
    m = int(16 * max(e, 0.6))
    topo = int(round(22 * e)) if tam != "p" else 16
    Tw, Th = (W + 2 * m) * SS, (H + 2 * m + topo) * SS
    im = Image.new("RGBA", (Tw, Th), (0, 0, 0, 0))
    lin = Image.new("L", (Tw, Th), 0)
    ImageDraw.Draw(lin).rounded_rectangle([m * SS - 4 * SS, (m + topo) * SS - 4 * SS, (m + W) * SS + 4 * SS, (m + topo + H) * SS + 4 * SS], radius=20 * e * SS, outline=255, width=3 * SS)
    largo = lin.filter(ImageFilter.GaussianBlur(5 * SS))
    amarelo = Image.new("RGBA", (Tw, Th), (77, 163, 255, 255))
    branco = Image.new("RGBA", (Tw, Th), (214, 234, 255, 255))
    im.paste(amarelo, (0, 0), Image.eval(largo, lambda v: min(255, v * 3)))
    im.alpha_composite(Image.composite(branco, Image.new("RGBA", (Tw, Th), (0, 0, 0, 0)), lin))
    # marcador (seta) acima
    cx = Tw / 2
    s = (11 * e if tam != "p" else 8) * SS
    y0 = 2 * SS
    tri = [(cx - s, y0), (cx + s, y0), (cx, y0 + s * 1.1)]
    mt = Image.new("L", (Tw, Th), 0)
    ImageDraw.Draw(mt).polygon(tri, fill=255)
    im.paste(amarelo, (0, 0), mt.filter(ImageFilter.GaussianBlur(2 * SS)))
    ImageDraw.Draw(im).polygon(tri, fill=(77, 163, 255, 255), outline=(214, 234, 255, 255))
    return reduz(im, W + 2 * m, H + 2 * m + topo), (m, m + topo)


def anel_botao(D):
    T = (D + 20) * SS
    im = Image.new("RGBA", (T, T), (0, 0, 0, 0))
    lin = Image.new("L", (T, T), 0)
    c = T / 2
    r = (D / 2 + 4) * SS
    ImageDraw.Draw(lin).ellipse([c - r, c - r, c + r, c + r], outline=255, width=int(2.2 * SS))
    amarelo = Image.new("RGBA", (T, T), (77, 163, 255, 255))
    im.paste(amarelo, (0, 0), Image.eval(lin.filter(ImageFilter.GaussianBlur(3 * SS)), lambda v: min(255, v * 3)))
    im.paste(Image.new("RGBA", (T, T), (200, 228, 255, 255)), (0, 0), lin)
    return reduz(im, D + 20, D + 20)


# cabo de patch vermelho: o preto sumia no fundo escuro do palco (contraste medido >= 3:1, ver verifica_cabo)
CABO_COR = (0.95, 0.35, 0.20)
CABO_FIO = (236, 238, 242)  # filete de luz em volta do cabo


def cabo_secao(d):
    """Seção do cabo (carimbada ao longo da curva no app): borracha vermelha com realce especular."""
    rgb, al = disco_metal(d / 2 * SS, cor=CABO_COR)
    # piso de luz: o lado na sombra não escurece abaixo de 70% da cor (contraste >= 3:1 no cabo inteiro)
    rgb = np.maximum(rgb, np.array(CABO_COR)[None, None, :] * 0.70)
    return para_img(rgb, al).resize((d + 1, d + 1), Image.Resampling.BOX)


def cabo_fio(d):
    """Contorno claro do cabo: disco liso 2 px maior, carimbado antes da seção (sobra só a borda fina)."""
    T = (d + 3) * SS
    m = Image.new("RGBA", (T, T), (0, 0, 0, 0))
    ImageDraw.Draw(m).ellipse([0, 0, T - 1, T - 1], fill=CABO_FIO + (215,))
    return reduz(m, d + 3, d + 3)


def cabo_sombra(d):
    T = (d + 10) * SS
    m = Image.new("L", (T, T), 0)
    c = T / 2
    ImageDraw.Draw(m).ellipse([c - d / 2 * SS, c - d / 2 * SS, c + d / 2 * SS, c + d / 2 * SS], fill=255)
    s = sombra(m, 2.5 * SS, 0, 0, 0.55)
    return reduz(s, d + 10, d + 10)


def plugue(e, para_direita):
    """Plugue em L (visto de cima): ponta niquelada entrando no pedal, corpo cromado; o cabo sai por baixo."""
    L, A = 13 * e, 18 * e
    Tw, Th = int((L + 8) * SS), int((A + 8) * SS)
    im = Image.new("RGBA", (Tw, Th), (0, 0, 0, 0))
    m = Image.new("L", (Tw, Th), 0)
    ImageDraw.Draw(m).rounded_rectangle([4 * SS, 4 * SS, (L + 4) * SS, (A + 4) * SS], radius=5 * e * SS, fill=255)
    cola(im, sombra(m, 3 * e * SS, int(2 * e * SS), int(3 * e * SS), 0.7), 0, 0)
    # corpo: cilindro deitado (vertical), cromado
    w, h = int(L * SS), int(A * SS)
    xx = np.linspace(-1, 1, w)[None, :]
    nx = xx
    nz = np.sqrt(np.clip(1 - nx ** 2, 0, 1))
    rx = 2 * nz * nx
    v = np.clip(0.95 - 0.35 * (rx + 1), 0.2, 1) * (1 - 0.7 * np.exp(-((rx - 0.2) ** 2) / 0.03)) + 0.15
    v = np.repeat(v, h, axis=0)
    yy = np.linspace(0, 1, h)[:, None]
    v = v * (1.05 - 0.15 * yy)
    corpo_rgb = np.dstack([v * 0.95, v * 0.97, v])
    ma = np.array(Image.new("L", (w, h), 0))
    mi = Image.new("L", (w, h), 0)
    ImageDraw.Draw(mi).rounded_rectangle([0, 0, w - 1, h - 1], radius=5 * e * SS, fill=255)
    corpo_img = para_img(corpo_rgb, np.array(mi) / 255.0)
    cola(im, corpo_img, 4 * SS, 4 * SS)
    # anéis
    dr = ImageDraw.Draw(im)
    for k in (0.30, 0.62):
        y = (4 + A * k) * SS
        dr.line([4 * SS + 2, y, (L + 4) * SS - 2, y], fill=(60, 62, 66, 200), width=int(1.2 * SS))
    if not para_direita:
        im = im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    return reduz(im, int(L + 8), int(A + 8))


def plugue_topo(e):
    """Plugue reto visto de cima (entra na tomada da caixa de ENTRADA/SAÍDA): capa de borracha com anel cromado."""
    r = 10 * e
    T = int((r * 2 + 10) * SS)
    im = Image.new("RGBA", (T, T), (0, 0, 0, 0))
    c = T / 2
    m = Image.new("L", (T, T), 0)
    ImageDraw.Draw(m).ellipse([c - r * SS, c - r * SS, c + r * SS, c + r * SS], fill=255)
    cola(im, sombra(m, 2.5 * e * SS, int(2 * e * SS), int(3 * e * SS), 0.75), 0, 0)
    a = disco_img(r * SS, cromo=True)
    cola(im, a, c - a.size[0] / 2, c - a.size[1] / 2)
    b = disco_img(r * 0.72 * SS, cor=(0.30, 0.31, 0.34))
    cola(im, b, c - b.size[0] / 2, c - b.size[1] / 2)
    b = disco_img(r * 0.60 * SS, cromo=True)  # miolo niquelado (metal claro)
    cola(im, b, c - b.size[0] / 2, c - b.size[1] / 2)
    lado = int(np.ceil(T / SS))
    return reduz(im, lado, lado)


def caixa_es(e, nome):
    """Caixa de ENTRADA/SAÍDA presa na pedaleira: alumínio escovado, tomada com aro e o nome gravado."""
    W, H = int(70 * e), int(130 * e)
    Ws, Hs = W * SS, H * SS
    r = 10 * e * SS
    sd = sd_retangulo(Ws, Hs, r)
    a = np.clip(0.5 - sd, 0, 1)
    dentro = np.clip(-sd / (7 * e * SS), 0, 1)
    alt = np.sqrt(1 - (1 - dentro) ** 2) * 7 * e * SS
    dif, esp, _ = ilumina(alt, 1.0)
    tex = ruido_escovado(Hs, Ws, 50 * SS, 0.5 * SS, 0.04)
    base = np.array([0.62, 0.64, 0.67])
    rgb = base[None, None, :] * (1.0 + tex[..., None]) * (0.35 + 0.72 * dif[..., None]) + (esp ** 20)[..., None] * 0.25
    img = para_img(rgb, a)
    texto(img, (Ws / 2, 18 * e * SS), nome, 13 * e * SS, (22, 24, 28, 255), sombra_cor=(255, 255, 255, 110), sombra_d=(0, int(e * SS)))
    # tomada (jack) com porca
    cx, cy = Ws / 2, Hs * 0.55
    p = porca_sextavada(15 * e * SS)
    cola(img, p, cx - p.size[0] / 2, cy - p.size[1] / 2)
    d = disco_img(11 * e * SS, cromo=True)
    cola(img, d, cx - d.size[0] / 2, cy - d.size[1] / 2)
    ImageDraw.Draw(img).ellipse([cx - 5 * e * SS, cy - 5 * e * SS, cx + 5 * e * SS, cy + 5 * e * SS], fill=(8, 8, 10, 255))
    for py in (10, H - 10):
        s = parafuso(4 * e * SS)
        cola(img, s, Ws / 2 - s.size[0] / 2, py * SS - s.size[1] / 2)
    P = 12 * SS
    tela = Image.new("RGBA", (Ws + 2 * P, Hs + 2 * P), (0, 0, 0, 0))
    am = Image.new("L", tela.size, 0)
    am.paste(img.getchannel("A"), (P, P))
    cola(tela, sombra(am, 6 * e * SS, int(4 * e * SS), int(7 * e * SS), 0.75), 0, 0)
    cola(tela, img, P, P)
    return reduz(tela, W + 24, H + 24), (12, 12)


def carpete(T=256):
    """Carpete (velcro) da pedaleira: fibras escuras, ladrilho sem emenda."""
    n1 = ruido(T, T, 0.7, 0.05) + ruido(T, T, 3.0, 0.035) + ruido(T, T, 14.0, 0.02)
    fib = ruido_escovado(T, T, 0.5, 3.0, 0.02) + ruido_escovado(T, T, 3.0, 0.5, 0.02)
    v = 0.072 + 0.55 * n1 + 0.7 * fib
    rgb = np.dstack([v * 0.95, v * 0.97, v * 1.05])
    return para_img(rgb, np.ones((T, T)))


def trilho(T=256, h=16):
    """Trilho de alumínio (borda da pedaleira), ladrilho horizontal."""
    tex = ruido_escovado(h * SS, T * SS, 40 * SS, 0.4 * SS, 0.05)
    y = np.linspace(0, 1, h * SS)[:, None]
    perfil = 0.45 + 0.45 * np.exp(-((y - 0.30) ** 2) / 0.02) - 0.25 * (y > 0.85)
    v = perfil * (1 + tex)
    img = para_img(np.dstack([v * 0.93, v * 0.95, v]), np.ones_like(v))
    return reduz(img, T, h)


# ---------------------------------------------------------------- displays de LED de 7 segmentos

SEG_H = 30
SEG_W = 17
PAINEL_H = 56
PAINEL_Y = 19  # topo dos dígitos dentro do painel
SEGS = {
    "0": "abcdef", "1": "bc", "2": "abged", "3": "abgcd", "4": "fgbc", "5": "afgcd", "6": "afgedc", "7": "abc",
    "8": "abcdefg", "9": "abcdfg", "-": "g", " ": "",
}
CORES7 = {"v": (1.0, 0.20, 0.13), "a": (1.0, 0.66, 0.05)}


def fundo_painel(w):
    y = np.linspace(0, 1, PAINEL_H * SS)[:, None]
    v = 0.025 + 0.02 * (1 - y)
    reflexo = 0.05 * np.exp(-((y - 0.18) ** 2) / 0.01)
    rgb = np.dstack([v + reflexo, v + reflexo, v * 1.1 + reflexo]) * np.ones((1, w * SS, 1))
    return rgb


def poligonos_7(x0, y0, sw, sh, t):
    """Segmentos levemente inclinados (como um display real)."""
    inc = 0.12
    m = sh / 2

    def P(x, y):
        return (x0 + x + (sh - y) * inc, y0 + y)
    h = t / 2
    seg = {
        "a": [P(h + 1, 0), P(sw - h - 1, 0), P(sw - t - 1, t), P(t + 1, t)],
        "d": [P(t + 1, sh - t), P(sw - t - 1, sh - t), P(sw - h - 1, sh), P(h + 1, sh)],
        "g": [P(t, m - h), P(sw - t, m - h), P(sw - h, m), P(sw - t, m + h), P(t, m + h), P(h, m)],
        "f": [P(0, h + 1), P(t, t + 1), P(t, m - h - 1), P(h, m - 1), P(0, m - h)],
        "b": [P(sw, h + 1), P(sw, m - h), P(sw - h, m - 1), P(sw - t, m - h - 1), P(sw - t, t + 1)],
        "e": [P(0, m + h), P(h, m + 1), P(t, m + h + 1), P(t, sh - t - 1), P(0, sh - h - 1)],
        "c": [P(sw, m + h), P(sw, sh - h - 1), P(sw - t, sh - t - 1), P(sw - t, m + h + 1), P(sw - h, m + 1)],
    }
    return seg


def digito(ch, cor):
    largura = 22 if ch != "/" else 14
    Ws, Hs = largura * SS, PAINEL_H * SS
    rgb = fundo_painel(largura)
    cor = np.array(CORES7[cor])
    if ch == "/":
        aceso = Image.new("L", (Ws, Hs), 0)
        ImageDraw.Draw(aceso).line([(2 * SS, (PAINEL_Y + SEG_H) * SS), (11 * SS, PAINEL_Y * SS)], fill=255, width=3 * SS)
        apagado = Image.new("L", (Ws, Hs), 0)
    else:
        aceso = Image.new("L", (Ws, Hs), 0)
        apagado = Image.new("L", (Ws, Hs), 0)
        da, dp = ImageDraw.Draw(aceso), ImageDraw.Draw(apagado)
        for nome, pol in poligonos_7(1.5 * SS, PAINEL_Y * SS, SEG_W * SS, SEG_H * SS, 3.4 * SS).items():
            (da if nome in SEGS[ch] else dp).polygon(pol, fill=255)
    A = np.array(aceso, dtype=np.float32) / 255
    O = np.array(apagado, dtype=np.float32) / 255
    G = np.array(aceso.filter(ImageFilter.GaussianBlur(3.5 * SS)), dtype=np.float32) / 255
    rgb = rgb + O[..., None] * (cor * 0.10 + 0.012)
    rgb = rgb + G[..., None] * cor * 0.55
    nucleo = cor * 0.85 + 0.15
    rgb = rgb * (1 - A[..., None]) + A[..., None] * nucleo
    # vidro por cima: reflexo do painel
    y = np.linspace(0, 1, Hs)[:, None]
    rgb = rgb + (0.04 * np.exp(-((y - 0.18) ** 2) / 0.01))[..., None]
    img = para_img(rgb, np.ones((Hs, Ws)))
    return reduz(img, largura, PAINEL_H)


def ponto(cor):
    T = 10 * SS
    m = Image.new("L", (T, T), 0)
    ImageDraw.Draw(m).ellipse([3 * SS, 3 * SS, 6.5 * SS, 6.5 * SS], fill=255)
    c = np.array(CORES7[cor])
    g = m.filter(ImageFilter.GaussianBlur(1.5 * SS))
    im = Image.new("RGBA", (T, T), (0, 0, 0, 0))
    im.paste(Image.new("RGBA", (T, T), tuple(int(v * 255) for v in c) + (255,)), (0, 0), Image.eval(g, lambda v: int(v * 0.8)))
    im.paste(Image.new("RGBA", (T, T), tuple(int(255 * min(1, v * 0.85 + 0.15)) for v in c) + (255,)), (0, 0), m)
    return reduz(im, 10, 10)


def tampa_painel(lado):
    """Borda (esquerda/direita) do painel: moldura de acrílico."""
    w = 8
    Ws, Hs = w * SS, PAINEL_H * SS
    rgb = fundo_painel(w)
    img = para_img(rgb, np.ones((Hs, Ws)))
    big = Image.new("RGBA", (Ws * 2, Hs), (0, 0, 0, 0))
    big.paste(img, (0, 0))
    big.paste(img, (Ws, 0))
    ImageDraw.Draw(big).rounded_rectangle([SS, SS, Ws * 2 + 6 * SS, Hs - SS], radius=6 * SS, outline=(70, 74, 82, 255), width=int(1.5 * SS))
    ImageDraw.Draw(big).line([(3 * SS, Hs - 2 * SS), (Ws * 2, Hs - 2 * SS)], fill=(110, 115, 125, 160), width=SS)
    out = big.crop((0, 0, Ws, Hs))
    if lado == "d":
        out = out.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    return reduz(out, w, PAINEL_H)


def meio_painel():
    w = 4
    Ws, Hs = w * SS, PAINEL_H * SS
    img = para_img(fundo_painel(w), np.ones((Hs, Ws)))
    d = ImageDraw.Draw(img)
    d.line([(0, SS), (Ws, SS)], fill=(70, 74, 82, 255), width=int(1.5 * SS))
    d.line([(0, Hs - SS), (Ws, Hs - SS)], fill=(70, 74, 82, 255), width=int(1.5 * SS))
    d.line([(0, Hs - 2 * SS), (Ws, Hs - 2 * SS)], fill=(110, 115, 125, 160), width=SS)
    return reduz(img, w, PAINEL_H)


def rotulo(s, px, cor):
    f = fonte(px * SS)
    w = int(medida(s, f)) + 4 * SS
    h = int(px * 1.5 * SS)
    im = Image.new("RGBA", (max(SS, w), h), (0, 0, 0, 0))
    texto(im, (2 * SS, h / 2), s, px * SS, cor + (255,), ancora="lm")
    return reduz(im, max(1, int(np.ceil(im.size[0] / SS))), int(np.ceil(h / SS)))


# ---------------------------------------------------------------- QOI + pacote

def qoi(img):
    """Codifica RGBA em QOI (formato simples, sem perdas; o app decodifica)."""
    w, h = img.size
    px = img.tobytes()
    out = bytearray()
    idx = [(0, 0, 0, 0)] * 64
    prev = (0, 0, 0, 255)
    run = 0
    n = w * h
    for i in range(n):
        p = (px[4 * i], px[4 * i + 1], px[4 * i + 2], px[4 * i + 3])
        if p[3] == 0:
            p = (0, 0, 0, 0)
        if p == prev:
            run += 1
            if run == 62 or i == n - 1:
                out.append(0xC0 | (run - 1))
                run = 0
            continue
        if run:
            out.append(0xC0 | (run - 1))
            run = 0
        h6 = (p[0] * 3 + p[1] * 5 + p[2] * 7 + p[3] * 11) % 64
        if idx[h6] == p:
            out.append(h6)
        else:
            idx[h6] = p
            if p[3] == prev[3]:
                dr = (p[0] - prev[0] + 128) % 256 - 128
                dg = (p[1] - prev[1] + 128) % 256 - 128
                db = (p[2] - prev[2] + 128) % 256 - 128
                if -2 <= dr <= 1 and -2 <= dg <= 1 and -2 <= db <= 1:
                    out.append(0x40 | ((dr + 2) << 4) | ((dg + 2) << 2) | (db + 2))
                else:
                    drg, dbg = dr - dg, db - dg
                    if -32 <= dg <= 31 and -8 <= drg <= 7 and -8 <= dbg <= 7:
                        out.append(0x80 | (dg + 32))
                        out.append(((drg + 8) << 4) | (dbg + 8))
                    else:
                        out += bytes((0xFE, p[0], p[1], p[2]))
            else:
                out += bytes((0xFF, p[0], p[1], p[2], p[3]))
        prev = p
    return bytes(out)


# ---- peças do render físico (Blender)
def _lista_palco(nome):
    """Lê uma lista do blender-palco.py (sem importar o bpy)."""
    import ast
    src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "blender-palco.py"), encoding="utf-8").read()
    for no in ast.parse(src).body:
        if isinstance(no, ast.Assign) and getattr(no.targets[0], "id", "") == nome:
            return ast.literal_eval(no.value)
    return []


GENERICOS = _lista_palco("GENERICOS")
R_PAD, R_FRENTE, R_INCL = 20, int(math.ceil(30e-3 * math.sin(math.radians(14.0)) / 0.0003)) + 4, math.radians(14.0)


def reduz_pm(im, w, h):
    """Redução Lanczos com alfa pré-multiplicado (sem franja escura na borda)."""
    return im.convert("RGBa").resize((w, h), Image.Resampling.LANCZOS).convert("RGBA")


def tira_veu(im, corpo=None):
    """O shadow catcher deixa um véu escuro fraco no quadro inteiro (a luz ambiente do mundo): o nível de alfa
    medido nos cantos vira zero e o resto é reescalado (a sombra de contato continua)."""
    a = np.asarray(im, dtype=np.float32) / 255.0
    al = a[..., 3]
    k = max(4, al.shape[0] // 40)
    veu = float(np.median(np.concatenate([al[:k, :k].ravel(), al[:k, -k:].ravel(), al[-k:, :k].ravel(), al[-k:, -k:].ravel()])))
    if veu > 0.002:
        al = np.clip((al - veu) / (1 - veu), 0, 1)
    if corpo:  # (x0, y0, x1, y1) do corpo em pixels do render: fora dele a sombra some até a borda do quadro
        x0, y0, x1, y1 = corpo
        hh, ww = al.shape
        yy, xx = np.mgrid[0:hh, 0:ww].astype(np.float32)
        dx = np.maximum(np.maximum(x0 - xx, xx - x1), 0)
        dy = np.maximum(np.maximum(y0 - yy, yy - y1), 0)
        fora = np.hypot(dx, dy)
        borda = np.minimum(np.minimum(xx, ww - 1 - xx), np.minimum(yy, hh - 1 - yy))
        f = np.clip(borda / np.maximum(borda + fora, 1e-3), 0, 1)
        f = np.where(fora > 0, f * f * (3 - 2 * f), 1.0)
        al = al * f
    a[..., 3] = al
    return Image.fromarray((a * 255 + 0.5).astype(np.uint8), "RGBA")


def arq_corpo(pasta, paleta, ix):
    return os.path.join(pasta, f"pedal{ix}_{paleta}_boss.png")


def corpo_render(pasta, paleta, ix, tam):
    e = TAM[tam]["esc"]
    im = Image.open(arq_corpo(pasta, paleta, ix)).convert("RGBA")
    w, h = int(round((240 + 2 * R_PAD) * e)), int(round((330 + 2 * R_PAD + R_FRENTE) * e))
    p = int(round(R_PAD * e))
    k = im.size[0] / (240 + 2 * R_PAD)
    corpo = (R_PAD * k, R_PAD * k, (R_PAD + 240) * k, (R_PAD + 330 + R_FRENTE) * k)
    return reduz_pm(tira_veu(im, corpo), w, h), (p, p)


def lum(rgb):
    c = [x / 255 for x in rgb]
    c = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


PONTEIRO = (255, 255, 255)
ARCO = (255, 250, 238)


def atlas_botoes_render(pasta, e, quadros=64):
    """Botão renderizado (tampa preta) + ponteiro branco espesso com contorno escuro + arco de posição em volta
    (trilha escura e trecho aceso do início até o valor), em 64 ângulos. O arco fica no plano do topo do pedal
    (elipse da câmera inclinada) e lê bem sobre qualquer cor de esmalte."""
    base = Image.open(os.path.join(pasta, "botao.png")).convert("RGBA")
    B = base.size[0]
    kb = B / KNOB_Q
    rk = KNOB_D / 2 + 1
    base = tira_veu(base, (B / 2 - rk * kb, B / 2 - (rk + 7) * kb, B / 2 + rk * kb, B / 2 + rk * kb))  # sombra some na borda
    SSA = 2  # supersampling extra para o desenho do arco e do ponteiro
    base = base.resize((B * SSA, B * SSA), Image.Resampling.LANCZOS)
    B *= SSA
    k = B / KNOB_Q  # pixels por pixel de projeto (quadro = botão + 2 x 10)
    ci = math.cos(R_INCL)
    R = 0.72 * KNOB_D / 2 * k  # raio da tampa
    sobe = 8.4e-3 * math.sin(R_INCL) / 0.0003 * k  # a tampa (8,4 mm) aparece acima do centro da base
    cy, cx = B / 2 - sobe, B / 2
    # contraste medido: ponteiro x média da tampa (pixels do render, dentro de 0,8 R)
    arr = np.asarray(base.convert("RGB"), dtype=np.float32)
    yy, xx = np.mgrid[0:B, 0:B]
    m = (((xx - cx) / R) ** 2 + ((yy - cy) / (R * ci)) ** 2) < 0.64
    tampa = arr[m].mean(axis=0)
    lt, lp = lum(tampa), lum(PONTEIRO)
    contraste = (max(lt, lp) + 0.05) / (min(lt, lp) + 0.05)
    print(f"botão: tampa média RGB {tampa.astype(int).tolist()}, ponteiro {PONTEIRO}: contraste {contraste:.1f}:1")
    ra = RAIO_ARCO * k  # raio do arco (fora da saia do botão)
    larg = 2.6 * k
    lado = int(round(KNOB_Q * e))
    at = Image.new("RGBA", (lado * 8, lado * (quadros // 8)), (0, 0, 0, 0))
    bx, by = B / 2, B / 2  # centro da base (o arco fica no plano do topo do pedal)

    def arco(dr, a0, a1, cor, w):
        n = max(2, int(abs(a1 - a0) / 3) + 1)
        pts = []
        for t in range(n + 1):
            a = math.radians(a0 + (a1 - a0) * t / n)
            pts.append((bx + math.sin(a) * ra, by - math.cos(a) * ra * ci))
        dr.line(pts, fill=cor, width=int(w), joint="curve")
        for p in (pts[0], pts[-1]):
            dr.ellipse([p[0] - w / 2, p[1] - w / 2, p[0] + w / 2, p[1] + w / 2], fill=cor)

    for q in range(quadros):
        ang = -135 + 270 * q / (quadros - 1)
        a = math.radians(ang)
        # arco: trilha escura e trecho aceso com brilho (camada separada, embaixo do botão)
        cam = Image.new("RGBA", (B, B), (0, 0, 0, 0))
        dr = ImageDraw.Draw(cam)
        arco(dr, -135, 135, (0, 0, 0, 150), larg * 1.9)
        brilho = Image.new("RGBA", (B, B), (0, 0, 0, 0))
        if ang > -134:
            arco(ImageDraw.Draw(brilho), -135, ang, ARCO + (255,), larg * 2.2)
            brilho = brilho.filter(ImageFilter.GaussianBlur(2.2 * k))
            cam.alpha_composite(Image.eval(brilho, lambda v: v) if False else brilho)
            arco(dr, -135, ang, ARCO + (255,), larg)
        im = cam
        im.alpha_composite(base)
        dr = ImageDraw.Draw(im)
        ux, uy = math.sin(a), -math.cos(a) * ci
        p0 = (cx + ux * R * 0.08, cy + uy * R * 0.08)
        p1 = (cx + ux * R * 0.97, cy + uy * R * 0.97)
        dr.line([p0, p1], fill=(0, 0, 0, 255), width=int(R * 0.34))
        dr.line([p0, p1], fill=PONTEIRO + (255,), width=int(R * 0.20))
        at.paste(reduz_pm(im, lado, lado), ((q % 8) * lado, (q // 8) * lado))
    return at, lado


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--render", default="")
    ap.add_argument("--paleta", default="A")
    args = ap.parse_args()
    os.makedirs(SAIDA, exist_ok=True)
    itens = []  # (nome, img, ox, oy)

    def add(nome, img, ox=0, oy=0):
        assert len(nome) < 32, nome
        itens.append((nome, img, ox, oy))

    for tam in ("x", "g", "p"):
        e = TAM[tam]["esc"]
        # pedais genéricos (arte neutra, iguais nas duas paletas): só com o render físico; o app usa um deles
        # quando o plugin não tem pedal próprio e cai no 13 (PLUGIN) se o pacote não os tiver
        if args.render and tam != "g":
            for (gix, nb, disp, est, gcor) in GENERICOS:
                if os.path.exists(arq_corpo(args.render, "N", gix)):
                    im, (ox, oy) = corpo_render(args.render, "N", gix, tam)
                    add(f"pedal{gix}{tam}", im, ox, oy)
                    print("pedal genérico", gix, tam, im.size)
        for (ix, idc, nome, cat, cor, acab, ct) in PEDAIS:
            if args.render and tam == "g":
                continue  # o app deriva do tamanho x (redução por área na 1a vez)
            if args.render and os.path.exists(arq_corpo(args.render, args.paleta, ix)):
                im, (ox, oy) = corpo_render(args.render, args.paleta, ix, tam)
            else:
                im, (ox, oy) = corpo(ix, idc, nome, cat, cor, acab, ct, tam)
            add(f"pedal{ix}{tam}", im, ox, oy)
            print("pedal", ix, tam, im.size)
        D = int(round(KNOB_D * e))
        padk = max(4, int(round(8 * e)))
        if args.render and os.path.exists(os.path.join(args.render, "botao.png")):
            if tam != "g":
                at, lado = atlas_botoes_render(args.render, e)
                add(f"botoes{tam}", at, lado // 2, lado // 2)
        else:
            at = atlas_botoes(D, padk)
            add(f"botoes{tam}", at, D // 2 + padk, D // 2 + padk)
        lo = lente_led(7 * e, True)
        add(f"ledon{tam}", lo, lo.size[0] // 2, lo.size[1] // 2)
        lf = lente_led(7 * e, False)
        add(f"ledoff{tam}", lf, lf.size[0] // 2, lf.size[1] // 2)
        et = etiqueta_desligado(e)
        add(f"desligado{tam}", et, 0, et.size[1] // 2)
        hl, (ox, oy) = halo(tam)
        add(f"halo{tam}", hl, ox, oy)
        an = anel_botao(D)
        add(f"anel{tam}", an, an.size[0] // 2, an.size[1] // 2)
        dcab = int(round(10 * e)) if tam != "p" else 6
        cs = cabo_secao(dcab)
        add(f"cabo{tam}", cs, cs.size[0] // 2, cs.size[1] // 2)
        cf = cabo_fio(dcab)
        add(f"cabofio{tam}", cf, cf.size[0] // 2, cf.size[1] // 2)
        cso = cabo_sombra(dcab)
        add(f"cabosombra{tam}", cso, cso.size[0] // 2, cso.size[1] // 2)
        pd = plugue(e if tam != "p" else 0.55, True)
        add(f"plugd{tam}", pd, 4, pd.size[1] // 2)
        pe = plugue(e if tam != "p" else 0.55, False)
        add(f"pluge{tam}", pe, pe.size[0] - 4, pe.size[1] // 2)
        pt = plugue_topo(e if tam != "p" else 0.7)
        add(f"plugtopo{tam}", pt, pt.size[0] // 2, pt.size[1] // 2)
        ce, (ox, oy) = caixa_es(e if tam != "p" else 0.7, "ENTRADA")
        add(f"entrada{tam}", ce, ox, oy)
        cs2, (ox, oy) = caixa_es(e if tam != "p" else 0.7, "SAÍDA")
        add(f"saida{tam}", cs2, ox, oy)
    add("carpete", carpete())
    add("trilho", trilho())
    for cor in ("v", "a"):
        for ch in "0123456789- /":
            nome = {"-": "menos", " ": "vazio", "/": "barra"}.get(ch, ch)
            add(f"d{cor}{nome}", digito(ch, cor))
        add(f"ponto{cor}", ponto(cor))
    add("painele", tampa_painel("e"))
    add("paineld", tampa_painel("d"))
    add("painelm", meio_painel())
    # rótulos: displays, nomes dos parâmetros (VALOR), cadeias e soma
    for s in ("BOARD", "CADEIA", "PLUGIN", "CUSTO µs (LIMITE 666)", "VALOR"):
        add("rv" + s.split()[0].lower(), rotulo(s, 11, (230, 90, 70)) if s in ("BOARD", "CADEIA", "PLUGIN") else rotulo(s, 11, (230, 170, 60)))
    nomes = set()
    for v in KNOWN.values():
        nomes.update(v)
    nomes.update(["freq", "ganho", "q", "model", "ir", "tipo", "ganho_db", "volume", "entrada", "gate", "nome"])
    for s in sorted(nomes):
        add("rp" + s[:28], rotulo(s, 11, (230, 170, 60)))
    for k in range(1, 9):
        add(f"rc{k}", rotulo(f"CADEIA {k}", 13, (200, 204, 212)))
        add(f"rk{k}", rotulo(f"CADEIA {k}", 13, (255, 214, 80)))
    add("rsoma", rotulo("soma / K", 12, (170, 176, 186)))
    add("rvazia", rotulo("CADEIA VAZIA", 13, (150, 156, 166)))

    if args.render:
        add("ledtopo", Image.new("RGBA", (1, 1), (0, 0, 0, 0)))  # marcador: o app põe o LED no topo (y = 22)
    # pacote: "PDL1", n, índice (nome 32 B, w, h, ox, oy, deslocamento, tamanho), dados QOI
    blobs = [qoi(im.convert("RGBA")) for (_, im, _, _) in itens]
    cab = 8 + len(itens) * (32 + 2 + 2 + 2 + 2 + 4 + 4)
    out = bytearray(b"PDL1" + struct.pack("<I", len(itens)))
    off = cab
    for (nome, im, ox, oy), b in zip(itens, blobs):
        out += nome.encode("ascii").ljust(32, b"\0")
        out += struct.pack("<HHhhII", im.size[0], im.size[1], ox, oy, off, len(b))
        off += len(b)
    for b in blobs:
        out += b
    caminho = os.path.join(SAIDA, "pedaleira.pak")
    open(caminho, "wb").write(out)
    if args.render:
        # guarda também a variante (só o pedaleira.pak vai no binário)
        os.makedirs(os.path.join(SAIDA, "variantes"), exist_ok=True)
        open(os.path.join(SAIDA, "variantes", f"pedaleira_{args.paleta.lower()}.pak"), "wb").write(out)
    print(f"{len(itens)} imagens, {len(out) / 1024:.0f} KiB em {caminho}")
    # prévia para conferir no PC
    prev = Image.new("RGBA", (1100, 420), (30, 30, 34, 255))
    x = 10
    for nome in ("pedal0x", "pedal3x", "pedal4x", "pedal6x"):
        im = next(i for (n, i, _, _) in itens if n == nome)
        prev.alpha_composite(im, (x, 10))
        x += im.size[0] - 10
    prev.save(r"C:\tmp\cad_shots\previa_pedaleira.png")


if __name__ == "__main__":
    main()
