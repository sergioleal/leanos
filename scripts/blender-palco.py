# Renderiza no Blender (Cycles, linha de comando, sem interface) as peças físicas da vista 3 do app cadeia:
# corpos dos pedais (com serigrafia, parafusos, chave de pé e a sombra de contato), botão serrilhado e as lentes
# do LED (apagada e acesa). As imagens saem em PNG com fundo transparente; o scripts/make-pedaleira.py reduz,
# compõe o ponteiro dos botões em 64 ângulos e empacota no pedaleira.pak.
#
#   blender -b --factory-startup --python scripts/blender-palco.py -- --saida <pasta> --fonte <Inter-SemiBold.ttf>
#           [--paleta A|B] [--so 3,6,botao,led] [--amostras 128] [--ss 2] [--motor cycles|eevee]
#           [--desc pedais.json]   (pedais descritos em JSON, em vez dos do app: tools/pedal-render)
#
# Sistema de coordenadas: o mesmo "pixel de projeto" do make-pedaleira.py (pedal = 240 x 330, 1 px = 0,3 mm).
# A câmera é ortográfica, inclinada INCL graus (mostra a face da frente do pedal), e enquadrada de modo que o plano
# do topo do pedal caia exatamente na grade de projeto: o app compõe botões e LED nas mesmas posições de antes.
import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []


def arg(nome, padrao):
    return argv[argv.index(nome) + 1] if nome in argv else padrao


SAIDA = arg("--saida", "palco_render")
FONTE = arg("--fonte", "")
PALETA = arg("--paleta", "A")
SO = [s for s in arg("--so", "").split(",") if s]
AMOSTRAS = int(arg("--amostras", "128"))
SS = float(arg("--ss", "2"))  # pixels do render por pixel de projeto
# chave de pé (decisão do usuário, 2026-12-13): só o modelo de placa pisável na parte de baixo do corpo (com o
# nome na placa) e o LED no topo. A chave cromada (vista de cima e a de 3/4) ficou no histórico do git (4044181).
# --mascara: em vez do pedal fotográfico, renderiza só a serigrafia (cada texto/traço numa cor de ID, o resto
# escondido) para o teste de pixels de sobreposição (scripts/verifica-serigrafia.py)
MASCARA = "--mascara" in argv
# --motor eevee: prévia rápida (sem sombra de contato nem caminhos de luz); cycles (padrão) = render final
MOTOR = arg("--motor", "cycles")
# --desc: arquivo JSON com os pedais a renderizar (formato em tools/pedal-render/README.md); sem ele, os do app
DESC = arg("--desc", "")
os.makedirs(SAIDA, exist_ok=True)

U = 0.0003  # 1 pixel de projeto = 0,3 mm (em metros)
INCL = math.radians(14.0)
W, H = 240, 330  # pedal, em pixels de projeto
PAD = 20  # margem em volta (sombra)
ALT = 30e-3  # altura do topo do pedal (m)
FRENTE = int(math.ceil(ALT * math.sin(INCL) / U)) + 4  # faixa extra embaixo: a face da frente
KNOB_D = 46  # botão menor e grade mais folgada: arcos sem encostar nos vizinhos nem no pictograma
KNOB_Y = (116, 188)
KNOB_DX = 70  # distância entre colunas
LED_C = (120, 22)  # LED no topo, acima da categoria

# ---- plugins: (sprite, nome serigrafado, categoria, estilo, rótulos dos botões); ordem e rótulos como no
# make-pedaleira.py (PEDAIS e rotulos_dos_botoes)
PLUGINS = [
    (0, "NAM", "AMPLIFICADOR", "cabecote", ["SIZE"]),
    (1, "IR", "GABINETE", "gabinete", ["MODE", "LEVEL", "FASE"]),
    (2, "GATE", "DINÂMICA", "classico", ["OPEN", "HYST", "ATTACK", "HOLD", "RELEASE", "FLOOR"]),
    (3, "GAIN", "GANHO", "classico", ["GAIN"]),
    (4, "EQ", "EQUALIZADOR", "arredondado", ["KIND", "FREQ", "GAIN", "Q"]),
    (5, "OCTAVE", "OITAVA", "arredondado", ["SHIFT", "DRY", "WET"]),
    (6, "DELAY", "ECO", "arredondado", ["MIN", "MAX", "LEVEL", "DETUNE", "DYNAMICS", "TONE"]),
    (7, "TUNER", "AFINADOR", "chanfrado", ["ON", "A4", "FREQ", "NOTE", "CENTS", "LEVEL"]),
    (8, "RESAMP", "REAMOSTRAGEM", "chanfrado", ["BYPASS", "RATIO", "QUALITY", "GAIN"]),
    (9, "METRONOME", "METRÔNOMO", "chanfrado", ["ON", "BPM", "BEATS", "UNIT", "GROUPS", "ACCENT"]),
    (10, "METER", "MEDIDOR", "classico", ["RELEASE", "PEAK", "RMS"]),
    (11, "MUTE", "MUDO", "classico", ["MUTE"]),
    (12, "EQ", "EQ DO BOARD", "arredondado", ["FREQ", "GANHO", "Q"]),
    (13, "PLUGIN", "LOPS", "classico", []),
]

# ---- pedais genéricos (sprite, botões, display, estilo, esmalte): o app usa um deles quando o plugin não tem
# pedal próprio (escolhe pelo número de parâmetros e pela categoria). A arte é neutra: nada serigrafado; o nome,
# a categoria e os rótulos são escritos pelo app nas faixas reservadas (marcadas só na máscara do teste de pixels).
# Esmaltes neutros (iguais nas paletas A e B); o app usa a mesma tabela (GENERICOS no cadeia.rs), com a tinta
# escolhida pelo contraste MEDIDO no render (a luz clareia os cinzas: o esmalte nominal não serve para escolher).
GENERICOS = [
    (20, 1, False, "classico", "#7C8496"),     # ardósia
    (21, 2, False, "classico", "#A39E93"),     # pedra
    (22, 3, False, "arredondado", "#55605A"),  # musgo acinzentado
    (23, 4, False, "classico", "#16191F"),     # grafite azulado
    (24, 6, False, "chanfrado", "#8C7A66"),    # areia escura
    (25, 1, True, "classico", "#101114"),      # carvão, com display
    (26, 3, True, "arredondado", "#6B7480"),   # aço, com display
    (27, 6, True, "chanfrado", "#A9A498"),     # marfim, com display
]
# faixas reservadas aos textos do app (centro x, centro y, largura, altura em pixels de projeto). O nome fica na
# placa (o y é corrigido pela altura da placa); os rótulos ficam embaixo de cada botão.
FAIXA_NOME = (120, 262, 190, 24)
FAIXA_CAT = (120, 48, 150, 12)
FAIXA_ROT = (62, 12)  # largura, altura; centro em (x do botão, y do botão + KNOB_D / 2 + 12)
DISPLAY = (120, 72, 150, 24)  # janela do display (vidro escuro); o app escreve o valor dentro

# ---- paletas (cor do esmalte por plugin, sRGB). A = joias vivas; B = neon/quente.
PALETAS = {
    "A": ["#C9932E", "#1B1B20", "#0B9C8E", "#C8102E", "#12A05C", "#6A2FD0", "#1747D9", "#E39000", "#B0127A",
          "#E0561A", "#0B6A72", "#8E0E24", "#2462B0", "#7C8496"],
    "B": ["#FF7A00", "#17171C", "#00C8E8", "#FF1438", "#62E01C", "#8420F0", "#1A55E6", "#FFC40F", "#FF2E8F",
          "#FF5A00", "#00DDA0", "#C80C28", "#14C2B8", "#A6ADBD"],
}
CREME = "#F4ECD8"
TINTA_ESCURA = "#14110D"
TINTA_FORCADA = [None]  # tinta escolhida na descrição JSON ("creme", "escura" ou #RRGGBB); None = pelo contraste


def lin(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]


def rgba(h):
    return (*lin(h), 1.0)


def contraste(a, b):
    la = 0.2126 * lin(a)[0] + 0.7152 * lin(a)[1] + 0.0722 * lin(a)[2]
    lb = 0.2126 * lin(b)[0] + 0.7152 * lin(b)[1] + 0.0722 * lin(b)[2]
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def tinta_para(cor):
    """Creme sobre esmalte escuro; tinta escura sobre esmalte claro (o que der mais contraste)."""
    return CREME if contraste(CREME, cor) >= contraste(TINTA_ESCURA, cor) else TINTA_ESCURA


def mundo(dx, dy):
    """Pixel de projeto (x para a direita, y para baixo, no plano do topo) -> mundo (m)."""
    return ((dx - W / 2) * U, (H / 2 - dy) * U / math.cos(INCL))


# ---------------------------------------------------------------------------------------------------- cena
def cena():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE_NEXT" if MOTOR == "eevee" and not MASCARA else "CYCLES"
    if sc.render.engine != "CYCLES":
        sc.eevee.taa_render_samples = max(4, min(AMOSTRAS, 32))
    sc.cycles.device = "CPU"
    sc.cycles.samples = AMOSTRAS
    sc.cycles.use_denoising = True
    sc.cycles.use_adaptive_sampling = True
    sc.render.film_transparent = True
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    sc.render.image_settings.color_depth = "16"
    vt = arg("--vista", "standard")
    sc.view_settings.view_transform = "Standard" if vt == "standard" else "AgX"
    if vt.startswith("agx"):
        sc.view_settings.look = {"agx-punchy": "AgX - Punchy", "agx-alto": "AgX - High Contrast"}.get(vt, "AgX - Base Contrast")
    sc.view_settings.exposure = 0.0
    sc.cycles.max_bounces = 10
    sc.cycles.glossy_bounces = 8
    # mundo quase preto, com uma faixa de estúdio fraca (reflexos longos no cromo, não no esmalte inteiro)
    w = bpy.data.worlds.new("mundo")
    sc.world = w
    w.use_nodes = True
    nt = w.node_tree
    bg = nt.nodes["Background"]
    tc = nt.nodes.new("ShaderNodeTexCoord")
    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    rmp = nt.nodes.new("ShaderNodeValToRGB")
    rmp.color_ramp.elements[0].position = 0.0
    rmp.color_ramp.elements[0].color = (0.0015, 0.0018, 0.0028, 1)
    e = rmp.color_ramp.elements.new(0.35)
    e.color = (0.03, 0.035, 0.05, 1)
    rmp.color_ramp.elements[1].position = 0.75
    rmp.color_ramp.elements[1].color = (0.004, 0.005, 0.008, 1)
    nt.links.new(tc.outputs["Generated"], sep.inputs[0])
    nt.links.new(sep.outputs["Y"], rmp.inputs[0])
    nt.links.new(rmp.outputs[0], bg.inputs[0])
    luzes()
    return sc


def luzes():
    def area(nome, loc, power, size, cor=(1, 1, 1), sy=None):
        l = bpy.data.lights.new(nome, "AREA")
        l.energy = power
        l.shape = "RECTANGLE"
        l.size = size
        l.size_y = sy if sy else size
        l.color = cor
        o = bpy.data.objects.new(nome, l)
        bpy.context.collection.objects.link(o)
        o.location = loc
        d = Vector((0, 0, 0)) - Vector(loc)
        o.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()

    # caixa de luz principal, larga, de cima/atrás à esquerda: o brilho do verniz desce em diagonal pelo topo
    area("chave", (-0.10, 0.20, 0.36), 4.0, 0.30, (1.0, 0.96, 0.90), sy=0.12)
    # preenchimento frio e fraco pela direita (mantém a cor saturada nas sombras)
    area("preench", (0.30, -0.10, 0.22), 0.6, 0.40, (0.80, 0.88, 1.0))
    # contraluz rasante atrás: fio de luz nas arestas do topo
    area("recorte", (0.0, 0.34, 0.06), 1.6, 0.50, (1.0, 1.0, 1.0), sy=0.04)
    # luz de frente baixa, fraca: ilumina a face da frente que a câmera inclinada vê
    area("frente", (0.0, -0.40, 0.10), 0.5, 0.40, (1.0, 0.95, 0.9))


def camera(cx_d, cy_d, larg_d, alt_d, z_plano, incl=None):
    """Câmera ortográfica inclinada; o ponto (cx_d, cy_d) do plano z = z_plano vai ao centro do quadro."""
    cam = bpy.data.cameras.new("cam")
    cam.type = "ORTHO"
    cam.sensor_fit = "VERTICAL" if alt_d >= larg_d else "HORIZONTAL"
    cam.ortho_scale = max(larg_d, alt_d) * U
    cam.clip_start = 0.001
    cam.clip_end = 5.0
    o = bpy.data.objects.new("cam", cam)
    bpy.context.collection.objects.link(o)
    incl = INCL if incl is None else incl
    x, y = mundo(cx_d, cy_d)
    p = Vector((x, y, z_plano))
    d = Vector((0, math.sin(incl), -math.cos(incl)))
    o.location = p - d * 1.0
    o.rotation_euler = (incl, 0, 0)
    sc = bpy.context.scene
    sc.camera = o
    sc.render.resolution_x = int(round(larg_d * SS))
    sc.render.resolution_y = int(round(alt_d * SS))
    sc.render.resolution_percentage = 100


def chao(z=0.0):
    if MOTOR == "eevee" and not MASCARA:
        return  # o EEVEE não tem shadow catcher: na prévia o pedal sai sem a sombra de contato
    bpy.ops.mesh.primitive_plane_add(size=1.2, location=(0, 0, z))
    bpy.context.object.is_shadow_catcher = True


# ---------------------------------------------------------------------------------------------------- materiais
def principled(nome):
    m = bpy.data.materials.new(nome)
    m.use_nodes = True
    return m, m.node_tree, m.node_tree.nodes["Principled BSDF"]


def bump(nt, b, altura, forca, dist=0.0002, entrada="Normal"):
    bm = nt.nodes.new("ShaderNodeBump")
    bm.inputs["Strength"].default_value = forca
    bm.inputs["Distance"].default_value = dist
    nt.links.new(altura, bm.inputs["Height"])
    nt.links.new(bm.outputs["Normal"], b.inputs[entrada])


def esmalte(cor, acab):
    """Esmalte de joia: base com flocos metálicos finos sob verniz espesso (coat) quase espelhado."""
    m, nt, b = principled("esmalte")
    b.inputs["Base Color"].default_value = rgba(cor)
    b.inputs["Metallic"].default_value = 0.55 if acab == "flocos" else 0.25
    b.inputs["Roughness"].default_value = 0.38
    b.inputs["Coat Weight"].default_value = 1.0
    b.inputs["Coat Roughness"].default_value = 0.035
    b.inputs["Coat IOR"].default_value = 1.55
    tc = nt.nodes.new("ShaderNodeTexCoord")
    vor = nt.nodes.new("ShaderNodeTexVoronoi")  # flocos metálicos
    vor.inputs["Scale"].default_value = 9000
    nt.links.new(tc.outputs["Object"], vor.inputs["Vector"])
    bump(nt, b, vor.outputs["Distance"], 0.10 if acab == "flocos" else 0.04)
    nz = nt.nodes.new("ShaderNodeTexNoise")  # casca de laranja leve no verniz
    nz.inputs["Scale"].default_value = 260
    nz.inputs["Detail"].default_value = 3
    nt.links.new(tc.outputs["Object"], nz.inputs["Vector"])
    bump(nt, b, nz.outputs["Fac"], 0.025, entrada="Coat Normal")
    return m


def metal(nome, cor, rug, aniso=0.0, escovado=0.0, serrilha=0):
    m, nt, b = principled(nome)
    b.inputs["Base Color"].default_value = cor
    b.inputs["Metallic"].default_value = 1.0
    b.inputs["Roughness"].default_value = rug
    b.inputs["Anisotropic"].default_value = aniso
    tc = nt.nodes.new("ShaderNodeTexCoord")
    if escovado:
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Scale"].default_value = (escovado, escovado * 0.004, escovado)
        nz = nt.nodes.new("ShaderNodeTexNoise")
        nz.inputs["Detail"].default_value = 14
        nt.links.new(tc.outputs["Object"], mp.inputs["Vector"])
        nt.links.new(mp.outputs[0], nz.inputs["Vector"])
        bump(nt, b, nz.outputs["Fac"], 0.06)
    if serrilha:
        sep = nt.nodes.new("ShaderNodeSeparateXYZ")
        at = nt.nodes.new("ShaderNodeMath")
        at.operation = "ARCTAN2"
        mul = nt.nodes.new("ShaderNodeMath")
        mul.operation = "MULTIPLY"
        mul.inputs[1].default_value = serrilha
        pp = nt.nodes.new("ShaderNodeMath")
        pp.operation = "PINGPONG"
        pp.inputs[1].default_value = 0.5
        nt.links.new(tc.outputs["Object"], sep.inputs[0])
        nt.links.new(sep.outputs["Y"], at.inputs[0])
        nt.links.new(sep.outputs["X"], at.inputs[1])
        nt.links.new(at.outputs[0], mul.inputs[0])
        nt.links.new(mul.outputs[0], pp.inputs[0])
        bump(nt, b, pp.outputs[0], 0.9, 0.0004)
    return m


def fosco(nome, cor, rug=0.6, coat=0.0, emis=None):
    m, nt, b = principled(nome)
    b.inputs["Base Color"].default_value = cor
    b.inputs["Roughness"].default_value = rug
    b.inputs["Coat Weight"].default_value = coat
    if emis:
        b.inputs["Emission Color"].default_value = emis[0]
        b.inputs["Emission Strength"].default_value = emis[1]
    return m


def tolex():
    m, nt, b = principled("tolex")
    b.inputs["Base Color"].default_value = (0.012, 0.012, 0.014, 1)
    b.inputs["Roughness"].default_value = 0.5
    b.inputs["Coat Weight"].default_value = 0.25
    b.inputs["Coat Roughness"].default_value = 0.3
    tc = nt.nodes.new("ShaderNodeTexCoord")
    v = nt.nodes.new("ShaderNodeTexVoronoi")
    v.inputs["Scale"].default_value = 4500
    nt.links.new(tc.outputs["Object"], v.inputs["Vector"])
    bump(nt, b, v.outputs["Distance"], 0.25)
    return m


def pisavel():
    """Borracha da placa pisável: preta, com ranhuras antiderrapantes horizontais."""
    m, nt, b = principled("pisavel")
    b.inputs["Base Color"].default_value = (0.014, 0.014, 0.016, 1)
    b.inputs["Roughness"].default_value = 0.62
    tc = nt.nodes.new("ShaderNodeTexCoord")
    wv = nt.nodes.new("ShaderNodeTexWave")
    wv.bands_direction = "Y"
    wv.wave_profile = "SAW"
    wv.inputs["Scale"].default_value = 160
    nt.links.new(tc.outputs["Object"], wv.inputs["Vector"])
    bump(nt, b, wv.outputs["Fac"], 1.0, 0.0006)
    return m


def tela_tecido(cor, escala):
    m, nt, b = principled("tela")
    b.inputs["Base Color"].default_value = cor
    b.inputs["Roughness"].default_value = 0.75
    b.inputs["Sheen Weight"].default_value = 0.6
    tc = nt.nodes.new("ShaderNodeTexCoord")
    w1 = nt.nodes.new("ShaderNodeTexWave")
    w1.inputs["Scale"].default_value = escala
    w2 = nt.nodes.new("ShaderNodeTexWave")
    w2.inputs["Scale"].default_value = escala
    w2.bands_direction = "Y"
    mx = nt.nodes.new("ShaderNodeMath")
    mx.operation = "MULTIPLY"
    nt.links.new(tc.outputs["Object"], w1.inputs["Vector"])
    nt.links.new(tc.outputs["Object"], w2.inputs["Vector"])
    nt.links.new(w1.outputs["Fac"], mx.inputs[0])
    nt.links.new(w2.outputs["Fac"], mx.inputs[1])
    bump(nt, b, mx.outputs[0], 0.8)
    return m


def materiais(cor, acab="esmalte"):
    return {
        "esmalte": esmalte(cor, acab),
        "base": metal("base", (0.03, 0.032, 0.036, 1), 0.32, escovado=2500),
        "cromo": metal("cromo", (0.90, 0.90, 0.92, 1), 0.04),
        "cromo_serr": metal("cromo_serr", (0.86, 0.86, 0.88, 1), 0.10, serrilha=60),
        "aluminio": metal("aluminio", (0.80, 0.81, 0.83, 1), 0.18, aniso=0.8, escovado=4000),
        "aluminio_esc": metal("aluminio_esc", (0.30, 0.31, 0.33, 1), 0.32, aniso=0.7, escovado=4000),
        "ouro": metal("ouro", (0.95, 0.70, 0.32, 1), 0.22, aniso=0.6, escovado=3000),
        "borracha": fosco("borracha", (0.010, 0.010, 0.011, 1), 0.7),
        "tinta": fosco("tinta", rgba(TINTA_FORCADA[0] or tinta_para(cor)), 0.4, coat=0.6),
        "tinta_escura": fosco("tinta_escura", rgba(TINTA_ESCURA), 0.45, coat=0.4),
        "lente": fosco("lente", (0.03, 0.06, 0.04, 1), 0.06, coat=1.0),
        "tolex": tolex(),
        "pisavel": pisavel(),
        "grade": tela_tecido((0.55, 0.43, 0.25, 1), 1100),
        "tela_cx": tela_tecido((0.025, 0.025, 0.03, 1), 1500),
    }


# ---------------------------------------------------------------------------------------------------- geometria
def ret_arred(w, h, r, seg=12):
    pts = []
    for cx, cy, a0 in ((w / 2 - r, h / 2 - r, 0), (-w / 2 + r, h / 2 - r, 90), (-w / 2 + r, -h / 2 + r, 180), (w / 2 - r, -h / 2 + r, 270)):
        for i in range(seg + 1):
            a = math.radians(a0 + 90 * i / seg)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def ret_chanfro(w, h, c):
    return [(w / 2 - c, h / 2), (-w / 2 + c, h / 2), (-w / 2, h / 2 - c), (-w / 2, -h / 2 + c), (-w / 2 + c, -h / 2),
            (w / 2 - c, -h / 2), (w / 2, -h / 2 + c), (w / 2, h / 2 - c)]


def prisma(nome, pts, z0, z1, material, bevel=0.0, seg=5, x=0.0, y=0.0):
    me = bpy.data.meshes.new(nome)
    bm = bmesh.new()
    vb = [bm.verts.new((x + px, y + py, z0)) for px, py in pts]
    vt = [bm.verts.new((x + px, y + py, z1)) for px, py in pts]
    n = len(pts)
    bm.faces.new(vt)
    bm.faces.new(list(reversed(vb)))
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((vb[i], vb[j], vt[j], vt[i]))
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    o = bpy.data.objects.new(nome, me)
    bpy.context.collection.objects.link(o)
    o.data.materials.append(material)
    if bevel > 0:
        md = o.modifiers.new("chanfro", "BEVEL")
        md.width = bevel
        md.segments = seg
        md.limit_method = "ANGLE"
        md.angle_limit = math.radians(40)
        md.profile = 0.6
    for f in o.data.polygons:
        f.use_smooth = True
    o.modifiers.new("wn", "WEIGHTED_NORMAL").keep_sharp = True
    return o


def cilindro(nome, r, z0, z1, material, x=0.0, y=0.0, lados=64, bevel=0.0):
    pts = [(r * math.cos(2 * math.pi * i / lados), r * math.sin(2 * math.pi * i / lados)) for i in range(lados)]
    return prisma(nome, pts, z0, z1, material, bevel=bevel, seg=4, x=x, y=y)


def cupula(nome, r, z, achata, material, x=0.0, y=0.0):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=r, location=(x, y, z), segments=64, ring_count=32)
    o = bpy.context.object
    o.name = nome
    o.scale = (1, 1, achata)
    o.data.materials.append(material)
    bpy.ops.object.shade_smooth()
    return o


def texto(corpo, x, y, z, tam, material, esp=0.0, extr=0.00008, serig=None):
    cu = bpy.data.curves.new("txt", "FONT")
    cu.body = corpo
    if FONTE:
        cu.font = bpy.data.fonts.load(FONTE, check_existing=True)
    cu.size = tam
    cu.space_character = 1.0 + esp
    cu.align_x = "CENTER"
    cu.align_y = "CENTER"
    cu.extrude = extr
    o = bpy.data.objects.new("txt", cu)
    bpy.context.collection.objects.link(o)
    if serig:
        o["serig"] = serig
    o.location = (x, y, z + extr)
    o.data.materials.append(material)
    return o


def traco(pts, z, larg, material, serig=None):
    cu = bpy.data.curves.new("ln", "CURVE")
    cu.dimensions = "3D"
    cu.bevel_depth = larg / 2
    cu.bevel_resolution = 1
    sp = cu.splines.new("POLY")
    sp.points.add(len(pts) - 1)
    for i, (px, py) in enumerate(pts):
        sp.points[i].co = (px, py, z, 1)
    o = bpy.data.objects.new("ln", cu)
    bpy.context.collection.objects.link(o)
    if serig:
        o["serig"] = serig
    o.data.materials.append(material)
    o.scale = (1, 1, 0.2)
    o.location.z = z * 0.8
    return o


def parafuso(x, y, z, r, M):
    cupula("parafuso", r, z, 0.35, M["cromo"], x=x, y=y)
    for ang in (35, 125):
        a = math.radians(ang)
        dx, dy = math.cos(a) * r * 0.62, math.sin(a) * r * 0.62
        traco([(x - dx, y - dy), (x + dx, y + dy)], z + r * 0.36, r * 0.22, M["borracha"])


# ---------------------------------------------------------------------------------------------------- peças
def pos_botoes(n):
    n = min(n, 6)
    pos = []
    for r, cols in enumerate((min(n, 3), max(0, n - 3))):
        for c in range(cols):
            pos.append((120 + (c - (cols - 1) / 2) * KNOB_DX, KNOB_Y[r]))
    return pos


def grafico(ix, z, mat, y0=76.0):
    """Pequeno pictograma serigrafado por tipo, entre o nome e os botões (pixels de projeto)."""
    g = []
    if ix == 2:  # gate: porta que abre
        g = [[(96, y0 + 4), (108, y0 + 4), (108, y0 - 4), (132, y0 - 4), (132, y0 + 4), (144, y0 + 4)]]
    elif ix == 3:  # gain: rampa
        g = [[(98, y0 + 5), (142, y0 - 5), (142, y0 + 5), (98, y0 + 5)]]
    elif ix in (4, 12):  # eq: sino
        g = [[(94 + i, y0 + 4 - 9 * math.exp(-((i - 26) / 7.5) ** 2)) for i in range(0, 53, 2)]]
    elif ix == 5:  # octave: duas ondas
        g = [[(94 + i, y0 + 4 * math.sin(i * 0.25)) for i in range(0, 53, 2)], [(94 + i, y0 + 2.4 * math.sin(i * 0.5)) for i in range(0, 53, 2)]]
    elif ix == 6:  # delay: ecos que diminuem
        for k in range(5):
            r = 4.6 - k * 0.75
            cx = 100 + k * 10
            g.append([(cx + r * math.cos(a / 12 * math.tau), y0 + r * math.sin(a / 12 * math.tau)) for a in range(13)])
    elif ix == 7:  # tuner: arco com agulha
        g = [[(120 + 14 * math.cos(math.radians(a)), y0 + 7 - 14 * math.sin(math.radians(a))) for a in range(25, 156, 10)], [(120, y0 + 7), (126, y0 - 5)]]
    elif ix == 9:  # metrônomo
        g = [[(110, y0 + 6), (130, y0 + 6), (124, y0 - 7), (116, y0 - 7), (110, y0 + 6)], [(120, y0 + 4), (128, y0 - 6)]]
    elif ix == 10:  # meter: barras
        for k, hh in enumerate((4, 7, 10, 6, 3)):
            g.append([(108 + k * 6, y0 + 5), (108 + k * 6, y0 + 5 - hh)])
    elif ix == 11:  # mute: alto-falante riscado
        g = [[(104, y0 - 2), (109, y0 - 2), (115, y0 - 7), (115, y0 + 7), (109, y0 + 2), (104, y0 + 2), (104, y0 - 2)], [(122, y0 - 5), (132, y0 + 5)], [(122, y0 + 5), (132, y0 - 5)]]
    elif ix == 8:  # resamp: amostras
        for k in range(7):
            x = 102 + k * 6
            g.append([(x, y0 + 5), (x, y0 + 5 - (4 + 4 * math.sin(k * 0.9)))])
    elif ix == 13:
        g = [[(104, y0), (136, y0)]]
    for pts in g:
        traco([mundo(px, py) for px, py in pts], z, 1.7 * U, mat, serig="pictograma")


def faixa(nome, cx, cy, w, h, z):
    """Faixa reservada a um texto do app: só existe na máscara (um retângulo plano com a marca), para o teste de
    pixels conferir que nada do que o app desenha a cobre e que ela não encosta em outro texto."""
    if not MASCARA:
        return
    x, y = mundo(cx, cy)
    o = prisma("faixa", ret_arred(w * U, h * U / math.cos(INCL), 1 * U, seg=2), z, z + 0.01e-3, None, x=x, y=y)
    o["serig"] = "faixa:" + nome


def pedal(ix, nome, cat, estilo, params, cor, n_faixas=None, display=False, acab=None):
    """Corpo de um pedal. `params` = rótulos serigrafados embaixo dos botões. Genéricos: `n_faixas` = número de
    botões cujos rótulos o app escreve (nome e categoria também: faixas reservadas, nada serigrafado)."""
    M = materiais(cor, acab or ("flocos" if ix in (0, 5, 10) else "esmalte"))
    tinta = M["tinta"]
    hw = W * U
    hh = H * U / math.cos(INCL)  # compensa a inclinação: o topo cai na grade de projeto
    if estilo == "chanfrado":
        base, corpo = ret_chanfro(hw, hh, 30 * U), ret_chanfro(hw - 10 * U, hh - 10 * U, 27 * U)
    elif estilo == "arredondado":
        base, corpo = ret_arred(hw, hh, 44 * U), ret_arred(hw - 10 * U, hh - 10 * U, 39 * U)
    else:
        base, corpo = ret_arred(hw, hh, 16 * U), ret_arred(hw - 10 * U, hh - 10 * U, 12 * U)
    # rodapé de alumínio escuro + corpo: o chanfro largo do corpo pega o fio de luz
    prisma("base", base, 0.0, 7e-3, M["base"], bevel=1.8e-3)
    sup = ALT
    if estilo in ("cabecote", "gabinete"):
        prisma("corpo", corpo, 5e-3, sup, M["tolex"], bevel=3.2e-3, seg=8)
        for sx in (-1, 1):  # cantoneiras cromadas
            for sy in (-1, 1):
                cupula("canto", 3.2e-3, sup - 0.8e-3, 0.5, M["cromo"], x=sx * (hw / 2 - 7 * U), y=sy * (hh / 2 - 7 * U))
    else:
        prisma("corpo", corpo, 5e-3, sup, M["esmalte"], bevel=3.4e-3, seg=10)
    if estilo == "cabecote":
        # painel de controle dourado escovado (com o botão) e grade de tecido
        x, y = mundo(120, 112)
        prisma("painel", ret_arred(206 * U, 150 * U, 10 * U), sup - 0.6e-3, sup + 0.5e-3, M["ouro"], bevel=0.4e-3, x=x, y=y)
        x, y = mundo(120, 210)
        prisma("grade", ret_arred(206 * U, 36 * U, 10 * U), sup - 0.6e-3, sup + 0.2e-3, M["grade"], bevel=0.5e-3, x=x, y=y)
        sup += 0.5e-3
    elif estilo == "gabinete":
        x, y = mundo(120, 192)
        prisma("tela", ret_arred(206 * U, 70 * U, 12 * U), sup - 0.5e-3, sup + 0.25e-3, M["tela_cx"], bevel=0.6e-3, x=x, y=y)
        x, y = mundo(120, 100)
        prisma("painel", ret_arred(206 * U, 110 * U, 10 * U), sup - 0.5e-3, sup + 0.5e-3, M["aluminio_esc"], bevel=0.4e-3, x=x, y=y)
        sup += 0.5e-3
    if estilo in ("classico", "chanfrado", "arredondado"):
        m = 13 if estilo == "classico" else (22 if estilo == "chanfrado" else 26)
        for dx, dy in ((m, m), (W - m, m), (m, H - m), (W - m, H - m)):
            x, y = mundo(dx, dy)
            parafuso(x, y, sup, 4.0 * U, M)
    escura = estilo in ("cabecote", "gabinete")
    tinta_lab = M["tinta_escura"] if escura else tinta
    zs = sup + 0.02e-3
    tam_nome = (30 if len(nome) <= 6 else 24 if len(nome) <= 8 else 20) * U
    # placa pisável: peça em relevo na parte de baixo, no esmalte do corpo (ou tolex), com a borracha
    # antiderrapante; o nome vai serigrafado na placa
    pz0, pz1 = sup + 0.3e-3, sup + 6.0e-3
    x, y = mundo(120, 282)
    mat_placa = M["tolex"] if escura else M["esmalte"]
    prisma("placa", ret_arred(226 * U, 80 * U / math.cos(INCL), 14 * U), pz0, pz1, mat_placa, bevel=1.6e-3, seg=8, x=x, y=y)["serig"] = "peca:placa"
    x, y = mundo(120, 302)
    prisma("borracha", ret_arred(188 * U, 30 * U / math.cos(INCL), 8 * U), pz1 - 0.2e-3, pz1 + 0.9e-3, M["pisavel"], bevel=0.4e-3, x=x, y=y)
    # o topo da placa está mais alto: para cair na grade, compensa a projeção (sobe pz1 * sen)
    dy = (pz1 - ALT) * math.sin(INCL) / U
    nx, ny = mundo(120, 262 + dy)
    cor_nome = M["cromo"] if estilo == "cabecote" else (M["ouro"] if estilo == "gabinete" else tinta)
    if nome:
        texto(nome, nx, ny, pz1 + 0.02e-3, tam_nome * 0.9, cor_nome, esp=0.36, extr=0.3e-3 if escura else 0.00008, serig="placa:nome")
    if n_faixas is not None:
        fx, fy, fw, fh = FAIXA_NOME
        faixa("nome", fx, fy + dy, fw, fh, pz1 + 0.05e-3)
        faixa("categoria", *FAIXA_CAT, zs)
    if cat:
        x, y = mundo(120, 48)
        texto(cat, x, y, zs, 9.5 * U, M["cromo"] if escura else tinta, esp=0.5, serig="categoria")
    if display:
        # janela do display: moldura de alumínio escuro e vidro fumê; o app escreve o valor dentro
        cx, cy, dw, dh = DISPLAY
        x, y = mundo(cx, cy)
        prisma("moldura", ret_arred((dw + 8) * U, (dh + 8) * U / math.cos(INCL), 5 * U), sup - 0.3e-3, sup + 0.7e-3, M["aluminio_esc"], bevel=0.3e-3, x=x, y=y)
        vidro = fosco("vidro_display", (0.008, 0.014, 0.012, 1), 0.05, coat=1.0)
        prisma("vidro", ret_arred(dw * U, dh * U / math.cos(INCL), 3 * U), sup + 0.5e-3, sup + 0.9e-3, vidro, bevel=0.15e-3, x=x, y=y)
        faixa("display", cx, cy, dw - 6, dh - 4, sup + 1.0e-3)
    elif not escura and n_faixas is None:
        grafico(ix, zs, tinta, y0=66.0)
    nb = n_faixas if n_faixas is not None else len(params)
    for j, (kx, ky) in enumerate(pos_botoes(nb)):
        x, y = mundo(kx, ky)
        cilindro("porca", 17 * U, sup, sup + 1.0e-3, M["cromo"], x=x, y=y, lados=6, bevel=0.25e-3)
        if n_faixas is not None:
            faixa(f"rotulo{j + 1}", kx, ky + KNOB_D / 2 + 12, *FAIXA_ROT, zs)
        elif j < len(params):
            x, y = mundo(kx, ky + KNOB_D / 2 + 12)
            texto(params[j], x, y, zs, 9.0 * U, tinta_lab, esp=0.28, serig="rotulo:" + params[j])
    x, y = mundo(*LED_C)
    cilindro("aro_led", 11 * U, sup, sup + 0.8e-3, M["cromo"], x=x, y=y, lados=48, bevel=0.3e-3)


def botao():
    """Botão serrilhado cromado com tampa preta, sem ponteiro (o make-pedaleira.py desenha o ponteiro nos 64 ângulos)."""
    M = materiais("#888888")
    r = KNOB_D / 2 * U
    cilindro("saia", r, 0, 1.4e-3, M["borracha"], lados=128, bevel=0.5e-3)
    cilindro("corpo", r * 0.80, 1.4e-3, 7.6e-3, M["cromo_serr"], lados=160, bevel=0.5e-3)
    # tampa preta anodizada (fosco acetinado): o ponteiro claro desenhado por cima tem contraste forte
    tampa = fosco("anodizado", (0.006, 0.006, 0.007, 1), 0.55, coat=0.0)
    cilindro("tampa", r * 0.72, 7.6e-3, 8.4e-3, tampa, lados=128, bevel=0.45e-3)


def lente(acesa, cor):
    M = materiais("#888888")
    mt = fosco("lente_acesa", rgba(cor), 0.05, coat=1.0, emis=(rgba(cor), 4.0)) if acesa else M["lente"]
    cupula("lente", 7.5 * U, 0.6e-3, 0.6, mt)


# ---------------------------------------------------------------------------------------------------- renders
def mascara(nome):
    """Só a serigrafia (e a placa pisável), cada objeto marcado com `serig` numa cor de ID única, sem
    luz, sem suavização; os demais objetos ficam fora do render. Grava <nome>.png e <nome>.txt (ID -> marca)."""
    sc = bpy.context.scene
    sc.view_settings.view_transform = "Standard"
    sc.view_settings.look = "None"
    sc.view_settings.exposure = 0.0
    sc.cycles.samples = 1
    sc.cycles.use_denoising = False
    sc.cycles.use_adaptive_sampling = False
    sc.cycles.filter_width = 0.01
    sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.0
    ids = []
    for o in list(sc.objects):
        if o.type in ("LIGHT", "CAMERA"):
            continue
        tag = o.get("serig")
        if not tag:
            o.hide_render = True
            continue
        ids.append(tag)
        k = len(ids)
        m = bpy.data.materials.new(f"id{k}")
        m.use_nodes = True
        nt = m.node_tree
        for n in list(nt.nodes):
            if n.type != "OUTPUT_MATERIAL":
                nt.nodes.remove(n)
        em = nt.nodes.new("ShaderNodeEmission")
        # ID no canal vermelho (k * 8) e verde (k): exato em 8 bits com a vista Standard
        em.inputs["Color"].default_value = (srgb_lin(k * 8 / 255), srgb_lin(k / 255), 0.0, 1)
        nt.links.new(em.outputs[0], nt.nodes["Material Output"].inputs["Surface"])
        o.data.materials.clear()
        o.data.materials.append(m)
        o.modifiers.clear() if o.type == "MESH" else None
    sc.render.image_settings.color_depth = "8"
    sc.render.resolution_x = int(round(sc.render.resolution_x / SS))
    sc.render.resolution_y = int(round(sc.render.resolution_y / SS))
    render(nome)
    with open(os.path.join(SAIDA, nome + ".txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(f"{k + 1} {t}" for k, t in enumerate(ids)) + "\n")


def srgb_lin(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def render(nome):
    bpy.context.scene.render.filepath = os.path.join(SAIDA, nome + ".png")
    bpy.ops.render.render(write_still=True)


def um_pedal(nome_arq, ix, nome, cat, estilo, params, cor, **kw):
    cena()
    chao(0.0)
    pedal(ix, nome, cat, estilo, params, cor, **kw)
    camera(W / 2, (H + FRENTE) / 2, W + 2 * PAD, H + 2 * PAD + FRENTE, ALT)
    if MASCARA:
        mascara(f"mascara{nome_arq}")
    else:
        render(f"pedal{nome_arq}_boss")


def main_desc():
    """Pedais de terceiros descritos em JSON (tools/pedal-render): um corpo por entrada, mesma câmera e grade."""
    import json
    d = json.load(open(DESC, encoding="utf-8"))
    for p in d["pedais"]:
        if SO and p["id"] not in SO:
            continue
        rot = [str(r).upper() for r in p.get("botoes", [])][:6]
        tf = p.get("tinta")
        TINTA_FORCADA[0] = {"creme": CREME, "escura": TINTA_ESCURA}.get(tf, tf)
        um_pedal(p["id"], -1, str(p.get("nome", "")).upper(), str(p.get("categoria", "")).upper(), p.get("estilo", "classico"),
                 rot, p.get("cor", "#7C8496"), n_faixas=None if p.get("serigrafia", True) else len(rot),
                 display=bool(p.get("display", False)), acab=p.get("acabamento", "esmalte"))
        print("pedal", p["id"], "ok")


def main():
    if DESC:
        main_desc()
        return
    cores = PALETAS[PALETA]
    rel = []
    # genéricos: neutros, iguais nas duas paletas (arquivo pedal{ix}_N_boss.png); --so g renderiza só eles
    for ix, nb, disp, estilo, cor in GENERICOS:
        if SO and str(ix) not in SO and "g" not in SO:
            continue
        um_pedal(ix if MASCARA else f"{ix}_N", ix, "", "", estilo, [], cor, n_faixas=nb, display=disp)
    if SO and "g" in SO:
        return
    for ix, nome, cat, estilo, params in PLUGINS:
        cor = cores[ix]
        t = tinta_para(cor)
        rel.append(f"{ix} {nome} {cor} tinta {t} contraste {contraste(t, cor):.2f}")
        if SO and str(ix) not in SO:
            continue
        cena()
        chao(0.0)
        pedal(ix, nome, cat, estilo, params, cor)
        camera(W / 2, (H + FRENTE) / 2, W + 2 * PAD, H + 2 * PAD + FRENTE, ALT)
        if MASCARA:
            mascara(f"mascara{ix}")
            continue
        render(f"pedal{ix}_{PALETA}_boss")
    # botão e LED: o objeto fica na origem do mundo, que é o ponto (W/2, H/2) da grade de projeto
    if not SO or "botao" in SO:
        cena()
        chao(0.0)
        botao()
        camera(W / 2, H / 2, KNOB_D + 20, KNOB_D + 20, 0.0)
        render("botao")
    if not SO or "led" in SO:
        for nome_l, acesa, cor in (("ledoff", False, "#000000"), ("ledon", True, "#38FF7A")):
            cena()
            lente(acesa, cor)
            camera(W / 2, H / 2, 24, 24, 0.0)
            render(nome_l)
    with open(os.path.join(SAIDA, f"contraste_{PALETA}.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(rel) + "\n")


main()
