#!/usr/bin/env python3
"""Confirma por amostra as famílias de IRs (mesmo áudio em taxas diferentes). Somente leitura.

Para cada pacote com famílias multi-taxa, sorteia até N famílias, reamostra (FFT) todos os membros
para a menor taxa da família e mede a correlação cruzada normalizada de pico contra o membro de menor taxa.
Uso: python -I families_check.py --lib <pasta> [--n 8]   (requer numpy; usa out/ir_index.json)
"""
import argparse, collections, json, os, random, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np
import families, server


def decode(data):
    import struct
    p = 12; fmt = None
    while p + 8 <= len(data):
        cid = data[p:p + 4]; sz = struct.unpack('<I', data[p + 4:p + 8])[0]
        if cid == b'fmt ':
            tag, ch, sr, _, ba, bits = struct.unpack('<HHIIHH', data[p + 8:p + 24])
            if tag == 0xFFFE and sz >= 40: tag = struct.unpack('<H', data[p + 32:p + 34])[0]
            fmt = (tag, ch, sr, bits, ba)
        if cid == b'data':
            tag, ch, sr, bits, ba = fmt
            raw = data[p + 8:p + 8 + sz]
            n = len(raw) // ba
            if tag == 3 and bits == 32: a = np.frombuffer(raw[:n * ba], '<f4').reshape(n, ch)[:, 0].astype(np.float64)
            elif bits == 16: a = np.frombuffer(raw[:n * ba], '<i2').reshape(n, ch)[:, 0].astype(np.float64) / 32768
            elif bits == 24:
                b = np.frombuffer(raw[:n * ba], np.uint8).reshape(n, ch, 3)[:, 0, :].astype(np.int32)
                v = b[:, 0] | (b[:, 1] << 8) | (b[:, 2] << 16); v = np.where(v >= 1 << 23, v - (1 << 24), v)
                a = v / 8388608.0
            elif bits == 32: a = np.frombuffer(raw[:n * ba], '<i4').reshape(n, ch)[:, 0].astype(np.float64) / 2 ** 31
            else: raise ValueError('bits %d' % bits)
            return a, sr
        p += 8 + sz + (sz & 1)
    raise ValueError('sem data')


def resample_down(x, sa, sb):
    if sa == sb: return x
    m = int(round(len(x) * sb / sa))
    X = np.fft.rfft(x)
    Y = np.zeros(m // 2 + 1, complex); k = min(len(Y), len(X)); Y[:k] = X[:k]
    return np.fft.irfft(Y, m) * (m / len(x))


def peakcorr(a, b):
    n = len(a) + len(b)
    c = np.fft.irfft(np.fft.rfft(a, n) * np.conj(np.fft.rfft(b, n)), n)
    d = np.linalg.norm(a) * np.linalg.norm(b)
    return float(np.max(np.abs(c)) / d) if d else 0.0


def main():
    ap = argparse.ArgumentParser(); ap.add_argument('--lib', required=True); ap.add_argument('--n', type=int, default=8)
    ap.add_argument('--index', default=os.path.join(HERE, '..', '..', 'out', 'ir_index.json'))
    ap.add_argument('--out', default=os.path.join(HERE, '..', '..', 'out', 'ir_families_check.json'))
    a = ap.parse_args()
    items = json.load(open(a.index, encoding='utf-8'))['items']
    families.assign(items)
    ix = server.Indexer(os.path.abspath(a.lib), a.index); ix.items = items
    fam = collections.defaultdict(list)
    for r in items:
        if r['dup_of'] < 0: fam[r['fam']].append(r)
    multi = collections.defaultdict(list)
    for f in fam.values():
        if len({r['sr'] for r in f}) > 1: multi[f[0]['pkg']].append(f)
    random.seed(7); res = {}
    for pkg, fs in sorted(multi.items()):
        out = []
        for f in random.sample(fs, min(a.n, len(fs))):
            f = sorted(f, key=lambda r: (r['sr'], r['bits']))
            ref, rs = f[0], f[0]['sr']
            xa, sa = decode(ix.read_bytes(ref))
            worst = 1.0; cnt = 0
            for m in f[1:]:
                xb, sb = decode(ix.read_bytes(m))
                xb = resample_down(xb, sb, rs)
                k = min(len(xa), len(xb)); c = peakcorr(xa[:k], xb[:k]); worst = min(worst, c); cnt += 1
            out.append(dict(n=len(f), worst=round(worst, 4), ok=worst >= 0.99))
        # controle: pares de famílias DIFERENTES do mesmo pacote, mesma taxa e duração (correlação esperada baixa)
        ctrl = []
        for _ in range(a.n * 2):
            f1, f2 = random.sample(fs, 2)
            r1 = [r for r in f1 if r['sr'] == f1[0]['sr']][0]
            r2 = [r for r in f2 if r['sr'] == r1['sr']]
            if not r2: continue
            x1, s1 = decode(ix.read_bytes(r1)); x2, s2 = decode(ix.read_bytes(r2[0]))
            k = min(len(x1), len(x2)); ctrl.append(round(peakcorr(x1[:k], x2[:k]), 4))
        res[pkg] = dict(control_median=float(np.median(ctrl)) if ctrl else None, control_max=max(ctrl) if ctrl else None, families_multi=len(fs), sampled=len(out), ok=sum(o['ok'] for o in out), worst=min(o['worst'] for o in out), detail=out)
        print(pkg, res[pkg]['families_multi'], res[pkg]['sampled'], res[pkg]['ok'], res[pkg]['worst'], res[pkg]['control_median'], res[pkg]['control_max'], flush=True)
    json.dump(res, open(a.out, 'w'), indent=1)


if __name__ == '__main__':
    main()
