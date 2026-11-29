#!/usr/bin/env python3
"""Converte um modelo .nam (JSON) para o formato binario .nbn do LeanOS e,
opcionalmente, gera uma saida de referencia independente (numpy) para testar o
inferidor em Rust.

Uso:
    python scripts/nam2nbn.py modelo.nam saida.nbn [--ref DIR]

--ref DIR grava, alem do .nbn, um sinal de entrada fixo e a saida de referencia de
cada submodelo (DIR/<nome>.in.f32, DIR/<nome>.sub<i>.out.f32), todos float32
little-endian. A referencia processa o sinal INTEIRO de uma vez (sem streaming), com
historico inicial zerado.

Suporta apenas o que os modelos A2 que baixamos usam: 1 array de camadas, entrada e
condicao de 1 canal, sem gating, sem FiLM, grupos = 1, layer1x1 ativo, head1x1
inativo, ativacao LeakyReLU, saida de 1 canal. O resto e rejeitado com erro claro.

Formato .nbn (little-endian):
  "NAMB" u32 versao(=1) u32 sample_rate f32 loudness f32 input_dbu f32 output_dbu u32 n_sub
  por submodelo (em ordem crescente de max_value):
    f32 max_value u32 C u32 B u32 n_layers u32 head_kernel u32 head_bias f32 neg_slope
    n_layers x (u32 kernel u32 dilation)
    u32 n_weights  f32 weights[n_weights]   (mesma ordem do .nam; o ultimo e o head_scale)
Os valores ausentes de loudness/dbu sao NaN.
"""
import json
import struct
import sys
from pathlib import Path

import numpy as np


class Unsupported(Exception):
    pass


def nan_if_none(v):
    return float("nan") if v is None else float(v)


def parse_submodel(model):
    """Valida um submodelo WaveNet e devolve um dict com o que o inferidor precisa."""
    if model["architecture"] != "WaveNet":
        raise Unsupported(f"arquitetura {model['architecture']!r} (so WaveNet)")
    cfg = model["config"]
    if len(cfg["layers"]) != 1:
        raise Unsupported(f"{len(cfg['layers'])} arrays de camadas (so 1)")
    if cfg.get("head") is not None:
        raise Unsupported("head pos-pilha (with_head) nao suportado")
    la = cfg["layers"][0]
    C = la["channels"]
    B = la.get("bottleneck", C)
    if la["input_size"] != 1 or la["condition_size"] != 1:
        raise Unsupported("so input_size = condition_size = 1")
    # Estes campos podem ser um valor so ou uma lista com um valor por camada.
    def per_layer(v):
        return v if isinstance(v, list) else [v]

    if any(g != "none" for g in per_layer(la.get("gating_mode", "none"))):
        raise Unsupported(f"gating_mode {la.get('gating_mode')!r}")
    if any(a is not None for a in per_layer(la.get("secondary_activation"))):
        raise Unsupported("secondary_activation")
    if la.get("groups_input", 1) != 1 or la.get("groups_input_mixin", 1) != 1:
        raise Unsupported("grupos != 1")
    if not la["layer1x1"]["active"] or la["layer1x1"].get("groups", 1) != 1:
        raise Unsupported("layer1x1 inativo ou com grupos")
    if la["head1x1"]["active"]:
        raise Unsupported("head1x1 ativo")
    for k, v in la.items():
        if k.endswith("_film") and v.get("active"):
            raise Unsupported(f"FiLM ativo: {k}")
    if la.get("slimmable") is not None:
        raise Unsupported("campo 'slimmable' por camada (SlimmableWavenet)")
    head = la["head"]
    if head["out_channels"] != 1:
        raise Unsupported("head com mais de 1 canal de saida")
    if la.get("head_dilation", 1) != 1 or head.get("head_dilation", 1) != 1:
        raise Unsupported("head_dilation != 1")
    acts = la["activation"]
    acts = acts if isinstance(acts, list) else [acts] * len(la["dilations"])
    slopes = set()
    for a in acts:
        if a["type"] != "LeakyReLU":
            raise Unsupported(f"ativacao {a['type']!r} (so LeakyReLU)")
        slopes.add(a.get("negative_slope", 0.01))
    if len(slopes) != 1:
        raise Unsupported("negative_slope diferente entre camadas")
    ks, ds = la["kernel_sizes"], la["dilations"]
    n = len(ks)
    if len(ds) != n:
        raise Unsupported("kernel_sizes e dilations de tamanhos diferentes")
    w = np.asarray(model["weights"], dtype=np.float32)
    # Contagem esperada de pesos (confere com o NAM Core).
    exp = C  # rechannel 1 -> C, sem bias
    for k in ks:
        exp += B * C * k + B  # conv C->B + bias
        exp += B  # input_mixin 1 -> B, sem bias
        exp += C * B + C  # layer1x1 B->C + bias
    exp += B * head["kernel_size"] + (1 if head["bias"] else 0)  # head conv
    exp += 1  # head_scale
    if len(w) != exp:
        raise Unsupported(f"{len(w)} pesos, esperava {exp}")
    return dict(C=C, B=B, ks=ks, ds=ds, hk=head["kernel_size"], hb=bool(head["bias"]),
                slope=float(next(iter(slopes))), w=w)


def load(path):
    d = json.load(open(path, encoding="utf-8"))
    md = d.get("metadata") or {}
    subs = []
    if d["architecture"] == "SlimmableContainer":
        for s in d["config"]["submodels"]:
            subs.append((float(s["max_value"]), parse_submodel(s["model"])))
        subs.sort(key=lambda x: x[0])
        if subs[-1][0] < 1.0:
            raise Unsupported("o ultimo submodelo deve ter max_value >= 1")
    else:
        subs.append((1.0, parse_submodel(d)))
    return d, md, subs


def write_nbn(path, d, md, subs):
    out = bytearray(b"NAMB")
    out += struct.pack("<II", 1, int(d.get("sample_rate", 48000)))
    out += struct.pack("<fff", nan_if_none(md.get("loudness")),
                       nan_if_none(md.get("input_level_dbu")), nan_if_none(md.get("output_level_dbu")))
    out += struct.pack("<I", len(subs))
    for mx, s in subs:
        out += struct.pack("<fIIIIIf", mx, s["C"], s["B"], len(s["ks"]), s["hk"], int(s["hb"]), s["slope"])
        for k, dil in zip(s["ks"], s["ds"]):
            out += struct.pack("<II", k, dil)
        out += struct.pack("<I", len(s["w"]))
        out += s["w"].astype("<f4").tobytes()
    Path(path).write_bytes(bytes(out))


def reference(s, x):
    """Saida do submodelo s para o sinal x inteiro (float32), historico inicial zero."""
    C, B = s["C"], s["B"]
    w = s["w"]
    pos = 0

    def take(n):
        nonlocal pos
        r = w[pos:pos + n]
        pos += n
        return r

    T = len(x)
    leaky = lambda v: np.where(v > 0, v, np.float32(s["slope"]) * v)
    cur = take(C).reshape(C, 1) * x[None, :]  # rechannel
    head_acc = np.zeros((B, T), np.float32)
    for K, dil in zip(s["ks"], s["ds"]):
        Wc = take(B * C * K).reshape(B, C, K)
        bc = take(B)
        Wm = take(B).reshape(B, 1)
        W1 = take(C * B).reshape(C, B)
        b1 = take(C)
        P = (K - 1) * dil
        xp = np.concatenate([np.zeros((C, P), np.float32), cur], axis=1)
        z = bc[:, None] + Wm * x[None, :]
        for k in range(K):
            z = z + Wc[:, :, k] @ xp[:, k * dil:k * dil + T]
        a = leaky(z.astype(np.float32))
        head_acc += a
        cur = cur + (W1 @ a + b1[:, None])
    Wh = take(B * s["hk"]).reshape(B, s["hk"])  # [1][B][hk], out = 1
    hb = take(1)[0] if s["hb"] else np.float32(0)
    scale = take(1)[0]
    assert pos == len(w)
    hp = np.concatenate([np.zeros((B, s["hk"] - 1), np.float32), head_acc], axis=1)
    out = np.full(T, hb, np.float32)
    for k in range(s["hk"]):
        out = out + Wh[:, k] @ hp[:, k:k + T]
    return (out * scale).astype(np.float32)


def test_signal(n=12000):
    rng = np.random.default_rng(1)
    t = np.arange(n) / 48000.0
    x = 0.35 * np.sin(2 * np.pi * 110 * t) + 0.2 * np.sin(2 * np.pi * 440 * t + 1.0)
    x += 0.05 * rng.standard_normal(n)
    return x.astype(np.float32)


def main():
    args = sys.argv[1:]
    if len(args) < 2:
        print(__doc__)
        sys.exit(2)
    src, dst = args[0], args[1]
    ref_dir = args[args.index("--ref") + 1] if "--ref" in args else None
    d, md, subs = load(src)
    write_nbn(dst, d, md, subs)
    print(f"{src} -> {dst}: {len(subs)} submodelo(s)",
          [(mx, s["C"], len(s["w"])) for mx, s in subs])
    if ref_dir:
        Path(ref_dir).mkdir(parents=True, exist_ok=True)
        stem = Path(dst).stem
        x = test_signal()
        x.astype("<f4").tofile(Path(ref_dir) / f"{stem}.in.f32")
        for i, (_, s) in enumerate(subs):
            y = reference(s, x)
            y.astype("<f4").tofile(Path(ref_dir) / f"{stem}.sub{i}.out.f32")
            print(f"  ref sub{i}: min {y.min():.4f} max {y.max():.4f} rms {np.sqrt((y**2).mean()):.4f}")


if __name__ == "__main__":
    main()
