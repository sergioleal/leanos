"""Gera plugins/resamp/src/minfase.rs: coeficientes da qualidade 2 do resamp (FIR de FASE MINIMA, 90 dB, passa ate 20 kHz, rejeicao a partir de 28 kHz).
Uso (do diretorio do repositorio): python scripts/resamp_gerar_q2.py   (precisa do numpy). Projeto em scripts/resamp_latencia.py (kaiser_fir + min_phase)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from resamp_latencia import kaiser_fir, min_phase  # noqa: E402

A = 90.0
saida = ["//! GERADO por scripts/resamp_gerar_q2.py (nao editar a mao): FIR de fase minima da qualidade 2 do resamp, ganho DC 1 (soma = 1).",
         f"//! Projeto: Kaiser {A:g} dB, passa ate 20 kHz, rejeicao a partir de 28 kHz (dobra para <= 20 kHz), fase minima por cepstro, cauda truncada abaixo de -{A + 6:g} dB.", ""]
for m in (2, 4):
    h, _ = kaiser_fir(m, A, 20000.0, 28000.0)
    hm = min_phase(h, corte_db=-(A + 6))
    hm = (hm / hm.sum()).astype(np.float32)
    saida.append(f"/// Razao {m} ({48 * m} kHz): {len(hm)} taps.")
    saida.append(f"pub static Q2_M{m}: [f32; {len(hm)}] = [")
    for i in range(0, len(hm), 6):
        saida.append("    " + ", ".join(f"{float(v):.9e}" for v in hm[i:i + 6]) + ",")
    saida.append("];")
    saida.append("")
raiz = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
with open(os.path.join(raiz, "plugins", "resamp", "src", "minfase.rs"), "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(saida))
print("ok")
