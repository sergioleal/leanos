#!/usr/bin/env python3
"""Confere a conversao de IRs (WAV int16/int24/float32, 44,1/48/88,2/96 kHz, mono/estereo) para o .nbi do LeanOS (f32, 48 kHz).

    python -I scripts/ir_formatos_teste.py --selftest
    python -I scripts/ir_formatos_teste.py --matriz out/ir_matriz.md [--index out/ir_index.json] [--nbi models/ir/fmt]

Plano: docs/IR_FORMATOS.md. NENHUMA IR vai para o repositorio: --matriz le os WAV de dentro dos zips da biblioteca pessoal
(caminhos do indice local, fora do git) e grava relatorio/.nbi so em out/ e models/ (fora do git).

Convencao: uma IR amostrada a sr representa a resposta continua g(t) por h[n] = g(n/sr)/sr (soma ~ integral). Trocar a
taxa preservando a resposta em frequencia exige reescalar por sr_in/sr_out alem de interpolar. As medidas comparam a
resposta em frequencia H(f) = sum h[n] e^{-j 2 pi f n / sr} da IR convertida (48 kHz) com a da original (na taxa dela):
  - erro de magnitude em dB (20 Hz .. min(18 kHz, 0,9 x menor Nyquist)): pior e mediana;
  - ganho a 1 kHz (dB) e energia em banda (dB);
  - atraso de grupo: diferenca media ponderada pela energia, 100 Hz..10 kHz, em amostras de 48 kHz;
  - 1o pico: posicao do maximo absoluto em ms (diferenca em amostras de 48 kHz);
  - estereo: energia de (L-R)/2 relativa a (L+R)/2, em dB (o plugin `ir` e mono: o conversor usa a media).
"""
import argparse
import csv
import io
import json
import sys
import zipfile
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ir2nbi  # noqa: E402  (mesmo diretorio)

RATE = 48000
# criterios provisorios (docs/IR_FORMATOS.md); a decisao fica na analise, aqui so marca ok/RUIM
LIM_MAG_DB = 0.1       # pior erro de magnitude na banda
LIM_GANHO_DB = 0.05    # ganho a 1 kHz
LIM_GD_AM = 1.0        # atraso de grupo medio, amostras a 48 kHz
LIM_PICO_AM = 1.0      # 1o pico, amostras a 48 kHz


def resposta(h, sr, f):
    """H(f) da IR h amostrada a sr, nas frequencias f (Hz). FFT longa + interpolacao complexa."""
    n = 1
    while n < max(len(h) * 4, 1 << 16):
        n <<= 1
    H = np.fft.rfft(h, n)
    fb = np.fft.rfftfreq(n, 1.0 / sr)
    return np.interp(f, fb, H.real) + 1j * np.interp(f, fb, H.imag)


def atraso_grupo(h, sr, f):
    """Atraso de grupo em segundos nas frequencias f: -d(fase)/d(omega), fase desenrolada numa grade fina."""
    Hf = resposta(h, sr, f)
    ph = np.unwrap(np.angle(Hf))
    return -np.gradient(ph, 2 * np.pi * f), np.abs(Hf) ** 2


def mede(h_orig, sr, h48):
    """Compara a IR convertida (48 kHz) com a original (sr). Devolve dict de medidas."""
    fmax = min(18000.0, 0.9 * min(sr, RATE) / 2)
    f = np.geomspace(20.0, fmax, 600)
    Ho, H8 = resposta(h_orig, sr, f), resposta(h48, RATE, f)
    mo, m8 = 20 * np.log10(np.abs(Ho) + 1e-12), 20 * np.log10(np.abs(H8) + 1e-12)
    # so onde a IR tem energia (acima de -60 dB do maximo): nas regioes mortas o erro relativo nao significa nada
    viva = mo > mo.max() - 60
    err = (m8 - mo)[viva]
    # erro so na faixa que pesa no som (ate 20 dB abaixo do maximo): os vales profundos inflam o 'pior' sem ser audiveis
    forte = mo > mo.max() - 20
    err20 = (m8 - mo)[forte]
    k1 = np.argmin(np.abs(f - 1000.0))
    fg = np.linspace(100.0, min(10000.0, fmax), 2000)
    go, wo = atraso_grupo(h_orig, sr, fg)
    g8, _ = atraso_grupo(h48, RATE, fg)
    dgd = float(np.sum((g8 - go) * wo) / np.sum(wo)) * RATE
    p_o, p_8 = np.argmax(np.abs(h_orig)) / sr, np.argmax(np.abs(h48)) / RATE
    e_o = float(np.sum(np.abs(Ho[viva]) ** 2))
    e_8 = float(np.sum(np.abs(H8[viva]) ** 2))
    return {
        "mag_pior_db": float(np.max(np.abs(err))),
        "mag_mediana_db": float(np.median(err)),
        "mag_pior_20db": float(np.max(np.abs(err20))),
        "ganho_1k_db": float(m8[k1] - mo[k1]),
        "energia_db": 10 * np.log10(e_8 / e_o),
        "atraso_grupo_am48": dgd,
        "pico_ms_orig": 1000 * p_o,
        "pico_dif_am48": (p_8 - p_o) * RATE,
        "fmax_hz": fmax,
    }


def veredito(m, nivel_db=0.0):
    """nivel_db = ganho ESPERADO pela convencao da conversao: o ir2nbi mantem o nivel por amostra (como os fabricantes, que
    gravam a mesma IR em varias taxas com o mesmo nivel: H-fab), entao H(f) muda 20 log10(48k/sr); so o resto e erro."""
    falhas = []
    m["ganho_resid_db"] = m["ganho_1k_db"] - nivel_db
    m["mag_resid_20db"] = m["mag_pior_20db"] - abs(nivel_db)
    if m["mag_resid_20db"] > LIM_MAG_DB:
        falhas.append("mag")
    if abs(m["ganho_resid_db"]) > LIM_GANHO_DB:
        falhas.append("ganho")
    if abs(m["atraso_grupo_am48"]) > LIM_GD_AM:
        falhas.append("atraso")
    if abs(m["pico_dif_am48"]) > LIM_PICO_AM:
        falhas.append("pico")
    return "ok" if not falhas else "RUIM(" + ",".join(falhas) + ")"


def estereo_db(data):
    if data.shape[1] < 2:
        return None
    m = (data[:, 0] + data[:, 1]) / 2
    s = (data[:, 0] - data[:, 1]) / 2
    return 10 * np.log10((np.sum(s ** 2) + 1e-30) / (np.sum(m ** 2) + 1e-30))


def converte(data, sr, escala):
    """Como o ir2nbi (media dos canais, reamostra, corta a cauda), sem limite de 2 s nem normalizacao.
    escala=True aplica sr/48000 (preserva H(f)); False reproduz o ir2nbi atual."""
    h = ir2nbi.convert(data.mean(axis=1), sr, RATE, 1e9, None)
    return h * (sr / RATE) if escala else h


# ---------- autoteste sintetico: g(t) analitica, todas as celulas ----------

def g_cont(t):
    """IR 'de caixa' analitica: 1o pico em ~0,5 ms, ressonancias de 80 Hz a 12 kHz, cauda ~80 ms; banda < 16 kHz."""
    t0 = 0.0005
    x = np.where(t >= t0, t - t0, 0.0)
    y = np.zeros_like(t)
    for fk, tau, a in ((90, 0.03, 1.0), (450, 0.008, 0.8), (1800, 0.004, 0.6), (4200, 0.002, 0.5), (11000, 0.0006, 0.3)):
        y += a * np.exp(-x / tau) * np.sin(2 * np.pi * fk * x + 0.3)
    return np.where(t >= t0, y, 0.0)


def quantiza(x, fmt):
    if fmt == "i16":
        return np.round(np.clip(x, -1, 1 - 2 ** -15) * 32768) / 32768
    if fmt == "i24":
        return np.round(np.clip(x, -1, 1 - 2 ** -23) * 8388608) / 8388608
    return x.astype(np.float32).astype(np.float64)


def selftest():
    ok_atual, ok_escala = True, True
    linhas = []
    for sr in (44100, 48000, 88200, 96000):
        n = int(0.12 * sr)
        h = g_cont(np.arange(n) / sr) / sr
        pk = np.abs(h).max()
        h = h * (0.5 / pk)  # nivel tipico de arquivo (pico -6 dBFS); a mesma escala vale para todas as taxas abaixo
        ref48 = g_cont(np.arange(int(0.12 * RATE)) / RATE) / RATE * (0.5 / pk)
        for fmt in ("i16", "i24", "f32"):
            for ch in (1, 2):
                q = quantiza(h, fmt)
                data = np.stack([q] * ch, 1) if ch == 2 else q[:, None]
                erro_fmt = 20 * np.log10(np.max(np.abs(q - h)) + 1e-30)
                for escala in (False, True):
                    h48 = converte(data, sr, escala)
                    m = mede(q, sr, h48)
                    # contra a referencia analitica a 48 kHz (independe da conversao): ganho a 1 kHz
                    f1 = np.array([1000.0])
                    g_ref = 20 * np.log10(abs(resposta(ref48, RATE, f1)[0]) / abs(resposta(h48, RATE, f1)[0]))
                    v = veredito(m, 0.0 if escala else 20 * np.log10(RATE / sr))
                    if escala:
                        ok_escala &= v == "ok"
                    else:
                        ok_atual &= v == "ok"
                    linhas.append(f"  {sr:6d} {fmt} {'est' if ch == 2 else 'mono'} {'x(sr/48k)' if escala else 'ir2nbi   '}: "
                                  f"mag pior {m['mag_pior_db']:.3f} dB, ganho 1k {m['ganho_1k_db']:+.3f} dB (ref analitica {-g_ref:+.3f}), "
                                  f"atraso {m['atraso_grupo_am48']:+.2f} am, pico {m['pico_dif_am48']:+.2f} am, "
                                  f"quantizacao {erro_fmt:.0f} dBFS -> {v}")
    print("\n".join(linhas))
    print(f"autoteste: ir2nbi atual {'ok' if ok_atual else 'FALHOU'}; com escala sr/48k {'ok' if ok_escala else 'FALHOU'}")
    return 0 if ok_escala else 1


# ---------- biblioteca local (representantes da matriz + pares entre taxas) ----------

def le_membro(lib, src):
    """src = [zip, membro, (membro de zip interno)...] relativo a lib. Le sem extrair para disco."""
    z = zipfile.ZipFile(Path(lib) / src[0])
    for m in src[1:-1]:
        z = zipfile.ZipFile(io.BytesIO(z.read(m)))
    return z.read(src[-1])


def read_wav_bytes(b):
    import tempfile
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as t:
        t.write(b)
    try:
        return ir2nbi.read_wav(t.name)
    finally:
        Path(t.name).unlink()


def representantes(matriz):
    """Tabela 'Representante por celula' do ir_matriz.md: (celula, rel com '!')."""
    out, dentro = [], False
    for l in Path(matriz).read_text(encoding="utf-8").splitlines():
        if l.startswith("## Representante"):
            dentro = True
            continue
        if dentro and l.startswith("## "):
            break
        if dentro and l.startswith("| ") and "`" in l:
            cel = l.split("|")[1].strip()
            rel = l.split("`")[1]
            out.append((cel, rel))
    return out


def acha(items, rel):
    alvo = rel.replace("\\", "/").removeprefix("Fonts/ir/")
    for it in items:
        if it["rel"].replace("\\", "/") == alvo:
            return it
    return None


PARES = [  # mesma IR em varias taxas: a de 48 kHz nativa e a referencia (so informativo: gravacoes podem diferir)
    ("Marshall 1960A R121 ConeEdge 6in", "Marshall1960A-G12Ms-R121-ConeEdge-6in.wav", "Marshall 1960A 4x12 (Redwire)"),
    ("Gods Cab C02 stereo pres 1", "C02_stereo_pres_1.wav", "Gods Cab"),
]


def biblioteca(matriz, index, nbi_dir):
    idx = json.loads(Path(index).read_text(encoding="utf-8"))
    lib, items = idx["lib"], idx["items"]
    saida = Path("out/ir_formatos")
    saida.mkdir(parents=True, exist_ok=True)
    regs = []
    for cel, rel in representantes(matriz):
        it = acha(items, rel)
        if it is None:
            print(f"  {cel}: nao achei no indice ({rel})")
            continue
        sr, data = read_wav_bytes(le_membro(lib, it["src"]))
        h_orig = data.mean(axis=1)
        st = estereo_db(data)
        for escala in (False, True):
            h48 = converte(data, sr, escala)
            m = mede(h_orig, sr, h48)
            r = {"celula": cel, "conversao": "x(sr/48k)" if escala else "ir2nbi", "taxa_hz": sr,
                 "bits": it["bits"], "fmt": it["fmt"], "canais": it["ch"], "ms": round(it["ms"], 1),
                 "estereo_lr_db": "N/A" if st is None else round(st, 1), "veredito": veredito(m, 0.0 if escala else 20 * np.log10(RATE / sr)),
                 **{k: round(v, 3) for k, v in m.items()}}
            regs.append(r)
            print(f"  {cel:34s} {r['conversao']:9s} mag {m['mag_pior_db']:.3f} dB ganho {m['ganho_1k_db']:+.2f} dB "
                  f"(faixa -20 dB {m['mag_pior_20db']:.3f}) atraso {m['atraso_grupo_am48']:+.2f} am pico {m['pico_dif_am48']:+.2f} am L-R {r['estereo_lr_db']} -> {r['veredito']}")
            if not escala and nbi_dir:  # .nbi do Pi = ir2nbi atual (H-fab: fabricantes mantem o nivel por amostra entre taxas)
                Path(nbi_dir).mkdir(parents=True, exist_ok=True)
                nome = "".join(c if c.isalnum() else "_" for c in cel.lower()).strip("_")
                ir2nbi.write_nbi(Path(nbi_dir) / f"{nome}.nbi", h48[: int(2.0 * RATE)], RATE)
    # pares entre taxas
    pares = []
    for rotulo, base, pasta in PARES:
        cand = [it for it in items if it["rel"].endswith("/" + base) and pasta in it["rel"]]
        por_taxa = {}
        for it in cand:
            por_taxa.setdefault(it["sr"], it)
        if RATE not in por_taxa:
            continue
        sr0, d0 = read_wav_bytes(le_membro(lib, por_taxa[RATE]["src"]))
        h0 = d0.mean(axis=1)
        for sr, it in sorted(por_taxa.items()):
            if sr == RATE:
                continue
            s, d = read_wav_bytes(le_membro(lib, it["src"]))
            for escala in (False, True):
                h48 = converte(d, s, escala)
                m = mede(h0, RATE, h48)
                pares.append({"par": rotulo, "taxa_hz": s, "conversao": "x(sr/48k)" if escala else "ir2nbi",
                              **{k: round(v, 3) for k, v in m.items()}})
                print(f"  par {rotulo}: {s} -> 48k ({pares[-1]['conversao']}) vs 48k nativa: mag mediana "
                      f"{m['mag_mediana_db']:+.2f} dB, pior {m['mag_pior_db']:.2f} dB (faixa -20 dB {m['mag_pior_20db']:.2f}), ganho 1k {m['ganho_1k_db']:+.2f} dB, "
                      f"pico {m['pico_dif_am48']:+.1f} am")
    with open(saida / "representantes.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=list(regs[0].keys()))
        w.writeheader()
        w.writerows(regs)
    if pares:
        with open(saida / "pares.csv", "w", newline="", encoding="utf-8") as f:
            w = csv.DictWriter(f, fieldnames=list(pares[0].keys()))
            w.writeheader()
            w.writerows(pares)
    print(f"gravado: {saida / 'representantes.csv'}" + (f", {saida / 'pares.csv'}" if pares else ""))
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--selftest", action="store_true")
    ap.add_argument("--matriz")
    ap.add_argument("--index", default="out/ir_index.json")
    ap.add_argument("--nbi", help="grava o .nbi (com escala sr/48k) de cada representante nesta pasta (fora do git)")
    a = ap.parse_args()
    if a.selftest:
        sys.exit(selftest())
    if a.matriz:
        sys.exit(biblioteca(a.matriz, a.index, a.nbi))
    ap.print_help()
    sys.exit(2)


if __name__ == "__main__":
    main()
