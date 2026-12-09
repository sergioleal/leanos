#!/usr/bin/env python3
"""Converte uma resposta ao impulso (IR) em WAV para o formato .nbi do LeanOS.

    python scripts/ir2nbi.py caixa.wav caixa.nbi [--rate 48000] [--max-ms 2000] [--peak 1.0]
                                                [--ref DIR]
    python scripts/ir2nbi.py --selftest

O que faz: le WAV (PCM de 8/16/24/32 bits, float de 32/64 bits, inclusive WAVE_FORMAT_EXTENSIBLE),
junta canais (media), reamostra para --rate (janela sinc de Hann, so numpy), tira o silencio do
final (< -80 dB do pico), limita a --max-ms com um fade-out de 5 ms, opcionalmente normaliza o
pico, e grava o .nbi:  "NAMI" u32 versao(=1) u32 taxa u32 n  f32[n]  (little-endian).

--ref DIR grava tambem um sinal de teste fixo e a saida de referencia (np.convolve em f64) para o
teste em Rust: DIR/<nome>.in.f32 e DIR/<nome>.out.f32 (8192 amostras de f32).
"""
import argparse
import struct
import sys
import tempfile
from pathlib import Path

import numpy as np


def read_wav(path):
    """Retorna (taxa, dados float64 [n, canais])."""
    b = Path(path).read_bytes()
    if b[:4] != b"RIFF" or b[8:12] != b"WAVE":
        raise ValueError("nao e um WAV (RIFF/WAVE)")
    pos, fmt, data = 12, None, None
    while pos + 8 <= len(b):
        cid, size = b[pos:pos + 4], struct.unpack("<I", b[pos + 4:pos + 8])[0]
        body = b[pos + 8:pos + 8 + size]
        if cid == b"fmt ":
            tag, ch, rate, _, _, bits = struct.unpack("<HHIIHH", body[:16])
            if tag == 0xFFFE and len(body) >= 26:  # WAVE_FORMAT_EXTENSIBLE: o formato real vem no GUID
                tag = struct.unpack("<H", body[24:26])[0]
            fmt = (tag, ch, rate, bits)
        elif cid == b"data":
            data = body
        pos += 8 + size + (size & 1)
    if fmt is None or data is None:
        raise ValueError("WAV sem 'fmt ' ou 'data'")
    tag, ch, rate, bits = fmt
    if tag == 1:  # PCM inteiro
        if bits == 8:
            x = (np.frombuffer(data, np.uint8).astype(np.float64) - 128.0) / 128.0
        elif bits == 16:
            x = np.frombuffer(data[: len(data) // 2 * 2], "<i2").astype(np.float64) / 32768.0
        elif bits == 24:
            raw = np.frombuffer(data[: len(data) // 3 * 3], np.uint8).reshape(-1, 3).astype(np.int32)
            v = raw[:, 0] | (raw[:, 1] << 8) | (raw[:, 2] << 16)
            x = ((v ^ 0x800000) - 0x800000).astype(np.float64) / 8388608.0
        elif bits == 32:
            x = np.frombuffer(data[: len(data) // 4 * 4], "<i4").astype(np.float64) / 2147483648.0
        else:
            raise ValueError(f"PCM de {bits} bits nao suportado")
    elif tag == 3:  # float
        if bits == 32:
            x = np.frombuffer(data[: len(data) // 4 * 4], "<f4").astype(np.float64)
        elif bits == 64:
            x = np.frombuffer(data[: len(data) // 8 * 8], "<f8")
        else:
            raise ValueError(f"float de {bits} bits nao suportado")
    else:
        raise ValueError(f"formato WAV {tag} nao suportado (so PCM e float)")
    n = len(x) // ch
    return rate, x[: n * ch].reshape(n, ch)


def resample(x, sr_in, sr_out, half=32):
    """Reamostragem por interpolacao sinc com janela de Hann (passa-baixa em min(sr)/2)."""
    if sr_in == sr_out:
        return x
    ratio = sr_out / sr_in
    n_out = int(np.ceil(len(x) * ratio))
    t = np.arange(n_out) / ratio  # posicoes na grade de entrada
    cutoff = min(1.0, ratio)
    halfw = int(np.ceil(half / cutoff))
    i0 = np.floor(t).astype(np.int64)
    y = np.zeros(n_out)
    for k in range(-halfw + 1, halfw + 1):
        idx = i0 + k
        tau = t - idx
        w = np.where(np.abs(tau) < halfw, 0.5 * (1 + np.cos(np.pi * tau / halfw)), 0.0)
        h = cutoff * np.sinc(cutoff * tau) * w
        ok = (idx >= 0) & (idx < len(x))
        y[ok] += h[ok] * x[idx[ok]]
    return y


def convert(h, sr_in, rate, max_ms, peak, inteira=False):
    h = resample(h, sr_in, rate)
    if len(h) == 0 or not np.any(h):
        raise ValueError("IR vazia ou toda zero")
    # silencio do final: abaixo de -80 dB do pico (`--inteira`: mantem o comprimento do arquivo, para medir custo por comprimento)
    if not inteira:
        keep = np.nonzero(np.abs(h) > np.abs(h).max() * 1e-4)[0]
        h = h[: keep[-1] + 1]
    max_n = int(rate * max_ms / 1000)
    if len(h) > max_n:
        h = h[:max_n].copy()
        fade = min(len(h), int(rate * 0.005))
        h[-fade:] *= 0.5 * (1 + np.cos(np.pi * np.arange(fade) / fade))
    if peak:
        h = h * (peak / np.abs(h).max())
    return h


def write_nbi(path, h, rate):
    Path(path).write_bytes(b"NAMI" + struct.pack("<III", 1, rate, len(h)) + h.astype("<f4").tobytes())


def test_signal(n=8192):
    rng = np.random.default_rng(1)
    t = np.arange(n) / 48000.0
    x = 0.4 * np.sin(2 * np.pi * 110 * t) + 0.2 * np.sin(2 * np.pi * 880 * t + 1.0) + 0.05 * rng.standard_normal(n)
    return x.astype(np.float32)


def make_wav(path, rate, bits, samples, float_fmt=False):
    """So para o autoteste: grava um WAV mono."""
    if float_fmt:
        body, tag = samples.astype("<f4").tobytes(), 3
    elif bits == 16:
        body, tag = np.round(samples * 32767).astype("<i2").tobytes(), 1
    else:  # 24 bits
        v = np.round(samples * 8388607).astype(np.int32)
        body, tag = np.stack([v & 255, (v >> 8) & 255, (v >> 16) & 255], 1).astype(np.uint8).tobytes(), 1
    bits = 32 if float_fmt else bits
    fmt = struct.pack("<HHIIHH", tag, 1, rate, rate * bits // 8, bits // 8, bits)
    riff = b"WAVE" + b"fmt " + struct.pack("<I", 16) + fmt + b"data" + struct.pack("<I", len(body)) + body
    Path(path).write_bytes(b"RIFF" + struct.pack("<I", len(riff)) + riff)


def selftest():
    rng = np.random.default_rng(7)
    n = 4410
    ir44 = rng.standard_normal(n) * np.exp(-np.arange(n) * 6.0 / n) * 0.3
    ok = True
    with tempfile.TemporaryDirectory() as d:
        for name, rate, bits, flt in (("a", 44100, 24, False), ("b", 48000, 16, False), ("c", 96000, 32, True)):
            src = ir44 if rate == 44100 else resample(ir44, 44100, rate)
            w = Path(d) / f"{name}.wav"
            make_wav(w, rate, bits, src, flt)
            sr, data = read_wav(w)
            h = convert(data.mean(axis=1), sr, 48000, 2000, None)
            want_n = len(ir44) * 48000 / 44100
            # energia preservada (a reamostragem nao pode mudar o nivel da IR)
            e_in = np.sum(ir44 ** 2) * (48000 / 44100)
            e_out = np.sum(h ** 2)
            good = abs(len(h) - want_n) < want_n * 0.05 and 0.8 < e_out / e_in < 1.25
            print(f"  {name}: {sr} Hz {bits} bits {'float' if flt else 'PCM'} -> {len(h)} amostras a 48 kHz "
                  f"(esperado ~{want_n:.0f}), energia {e_out / e_in:.3f} {'ok' if good else '*** RUIM ***'}")
            ok &= good
        # seno reamostrado mantem a frequencia: 1 kHz a 44,1 kHz -> 48 kHz
        t = np.arange(8000) / 44100
        s = resample(np.sin(2 * np.pi * 1000 * t), 44100, 48000)
        t2 = np.arange(len(s)) / 48000
        err = np.max(np.abs(s[200:-200] - np.sin(2 * np.pi * 1000 * t2)[200:-200]))
        print(f"  seno 1 kHz reamostrado: erro maximo {err:.2e} {'ok' if err < 1e-3 else '*** RUIM ***'}")
        ok &= err < 1e-3
    print("autoteste", "ok" if ok else "FALHOU")
    return 0 if ok else 1


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("wav", nargs="?")
    ap.add_argument("nbi", nargs="?")
    ap.add_argument("--rate", type=int, default=48000)
    ap.add_argument("--max-ms", type=float, default=2000.0)
    ap.add_argument("--peak", type=float, default=0.0, help="normaliza o pico para este valor (0 = nao mexe)")
    ap.add_argument("--ref", help="pasta para o sinal de teste e a referencia numpy")
    ap.add_argument("--inteira", action="store_true", help="nao corta o silencio do final (comprimento do arquivo; linha de base 2026-12-08)")
    ap.add_argument("--selftest", action="store_true")
    a = ap.parse_args()
    if a.selftest:
        sys.exit(selftest())
    if not (a.wav and a.nbi):
        ap.print_help()
        sys.exit(2)
    sr, data = read_wav(a.wav)
    h = convert(data.mean(axis=1), sr, a.rate, a.max_ms, a.peak or None, a.inteira)
    write_nbi(a.nbi, h, a.rate)
    print(f"{a.wav} ({sr} Hz, {data.shape[1]} canal(is), {len(data)} amostras) -> {a.nbi}: "
          f"{len(h)} amostras a {a.rate} Hz ({1000 * len(h) / a.rate:.1f} ms), pico {np.abs(h).max():.4f}")
    if a.ref:
        out = Path(a.ref)
        out.mkdir(parents=True, exist_ok=True)
        stem = Path(a.nbi).stem
        x = test_signal()
        y = np.convolve(x.astype(np.float64), h.astype(np.float32).astype(np.float64))[: len(x)]
        x.astype("<f4").tofile(out / f"{stem}.in.f32")
        y.astype("<f4").tofile(out / f"{stem}.out.f32")
        print(f"referencia: {out / (stem + '.in.f32')} e {out / (stem + '.out.f32')}")


if __name__ == "__main__":
    main()
