#!/usr/bin/env python3
"""Gera modelos .nam A2 SINTETICOS (WaveNet de 1 array, LeakyReLU) para medir CUSTO por estrutura.

NAO sao amplificadores: os pesos sao aleatorios (semente fixa, pequenos e estaveis), so para benchmark de custo
por bloco; o custo do inferidor depende da estrutura (canais, camadas, kernel), nao dos pesos. A estrutura copia
a do Full A2 do TONE3000 (canais 8, 23 camadas, kernel 6 e duas de 15, dilatacoes 1..239, head kernel 16 com bias), mudando
so canais e numero de camadas. A ordem/contagem dos pesos e a do scripts/nam2nbn.py (parse_submodel), que valida.

Uso (no PC; a saida fica em models/, ignorada pelo git, nunca em repo/site/pacote publicado):
    python scripts/namsint.py SAIDA_DIR [C:L ...]      (padrao: 4:23 8:23 12:23 16:23 24:23 8:46 32:23)
Para cada C:L grava SAIDA_DIR/sint_cCC_lLL.nam; converter com scripts/nam2nbn.py.
"""
import json
import sys
from pathlib import Path

import numpy as np

# dilatacoes do Full A2 (23 camadas); para outro numero de camadas a sequencia e repetida/cortada
DIL_A2 = [1, 3, 7, 17, 41, 101, 239, 1, 3, 7, 17, 41, 101, 239, 1, 13, 1, 3, 7, 17, 41, 101, 239]
KS_A2 = [6] * 14 + [15, 15] + [6] * 7  # kernels do Full A2 (2 camadas de 15)
KERNEL = 6  # so para a escala inicial dos pesos
HEAD_K = 16


def rep(seq, n):
    return (seq * (n // len(seq) + 1))[:n]


def n_pesos(c, n):
    # mesma conta do nam2nbn.py: rechannel + por camada (conv, input_mixin, layer1x1) + head + head_scale
    return c + sum(c * c * k + c + c + c * c + c for k in rep(KS_A2, n)) + c * HEAD_K + 1 + 1


def modelo(c, n, seed):
    rng = np.random.default_rng(seed)
    dil = rep(DIL_A2, n)
    off = {"active": False, "shift": True, "groups": 1}
    la = {
        "input_size": 1, "condition_size": 1, "channels": c, "bottleneck": c,
        "kernel_sizes": rep(KS_A2, n), "dilations": dil,
        "activation": {"type": "LeakyReLU", "negative_slope": 0.01},
        "head": {"out_channels": 1, "kernel_size": HEAD_K, "bias": True},
        "head1x1": {"active": False, "out_channels": 1, "groups": 1},
        "layer1x1": {"active": True, "groups": 1},
        "groups_input": 1, "groups_input_mixin": 1,
        "gating_mode": ["none"] * n, "secondary_activation": [None] * n, "slimmable": None,
    }
    for k in ("conv_pre_film", "conv_post_film", "input_mixin_pre_film", "input_mixin_post_film",
              "activation_pre_film", "activation_post_film", "layer1x1_post_film", "head1x1_post_film"):
        la[k] = dict(off)
    w = (rng.standard_normal(n_pesos(c, n)) * (0.5 / np.sqrt(c * KERNEL))).astype(np.float32)
    w[-1] = 1.0  # head_scale
    return {
        "version": "0.7.0", "architecture": "WaveNet", "sample_rate": 48000,
        "metadata": {"name": f"sintetico c{c} l{n}", "modeled_by": "namsint.py (benchmark de custo, nao e amp)"},
        "config": {"layers": [la], "head": None, "head_scale": 1.0},
        "weights": [float(x) for x in w],
    }


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    pares = sys.argv[2:] or ["4:23", "8:23", "12:23", "16:23", "24:23", "8:46", "32:23"]
    for i, p in enumerate(pares):
        c, n = (int(x) for x in p.split(":"))
        if not (1 <= c <= 64 and 1 <= n <= 64):
            sys.exit(f"{p}: fora dos limites do motor (canais <= 64, camadas <= 64; nam/src/format.rs)")
        f = out / f"sint_c{c:02d}_l{n:02d}.nam"
        f.write_text(json.dumps(modelo(c, n, 1000 + i)), encoding="utf-8")
        print(f"{f.name}: canais {c}, camadas {n}, pesos {n_pesos(c, n)}")


if __name__ == "__main__":
    main()
