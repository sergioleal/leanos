"""Latencia algoritmica do reamostrador (ida e volta: decimar para 48 kHz e interpolar de volta), docs/MULTITAXA.md §8.

Uso: python -I scripts/resamp_latencia.py        (precisa so do numpy)

Projeta no PC os mesmos filtros do plugin (`plugins/resamp`, FIR Kaiser de fase linear, q0 e q1) e variantes, simula a cadeia
decimador + interpolador (sem efeito no meio) e mede:
  - atraso de ida e volta (amostras na taxa alta e microssegundos), por correlacao cruzada de ruido em banda e por atraso de grupo
    de senoides (variacao entre 100 Hz e 18 kHz);
  - rejeicao a partir de F_rej e ondulacao na banda de passagem (dB);
  - custo em MAC por amostra de entrada (taxa alta): decimador k MAC por saida baixa + interpolador k MAC por amostra alta
    = (k + k*m)/m... aqui reportado como taps do filtro / m * 2 (decimador e interpolador somados).
Criterio da gestora: atraso de ida e volta < 499 us (ganho do transporte a 192 kHz sobre 48 kHz).
"""
import numpy as np

FB = 48000.0


def kaiser_fir(m, a_db, f_pass, f_stop, fs_mult=None):
    fs = FB * m
    transicao = f_stop - f_pass
    fc = (f_pass + f_stop) / 2.0 / fs
    dw = 2 * np.pi * transicao / fs
    n = int((a_db - 7.95) / (2.285 * dw)) + 2
    if n % 2 == 0:
        n += 1
    beta = 0.1102 * (a_db - 8.7) if a_db > 50 else 0.5842 * (a_db - 21) ** 0.4 + 0.07886 * (a_db - 21)
    t = np.arange(n) - (n - 1) / 2.0
    h = 2 * fc * np.sinc(2 * fc * t) * np.kaiser(n, beta)
    return h / h.sum(), n


def min_phase(h, fft=1 << 16, piso_db=-120.0, corte_db=-70.0):
    """Fase minima com o mesmo modulo (cepstro), truncada ao menor numero de taps cuja cauda fica abaixo de corte_db."""
    H = np.fft.rfft(h, fft)
    mag = np.maximum(np.abs(H), 10 ** (piso_db / 20))
    c = np.fft.irfft(np.log(mag), fft)
    w = np.zeros(fft)
    w[0] = 1
    w[1:fft // 2] = 2
    w[fft // 2] = 1
    hm = np.fft.irfft(np.exp(np.fft.rfft(c * w, fft)), fft)
    env = np.abs(hm)
    pico = env.max()
    n = len(h)
    for k in range(len(h), 4, -1):
        if env[k:].max() > pico * 10 ** (corte_db / 20) if k < fft else False:
            n = k + 1
            break
        n = k
    hm = hm[:n]
    return hm / hm.sum()


def resp(h, f, fs):
    n = np.arange(len(h))
    return np.array([np.sum(h * np.exp(-2j * np.pi * ff / fs * n)) for ff in f])


def cadeia(h, m, x):
    """Decimador (filtro h, 1 de cada m) e interpolador (zero-stuffing, filtro m*h)."""
    y = np.convolve(x, h)[:len(x)]
    baixa = y[::m]
    up = np.zeros(len(x))
    up[::m][:len(baixa)] = baixa
    return np.convolve(up, m * h)[:len(x)]


def atraso_ruido(h, m, n=1 << 16, banda=18000.0, semente=1):
    fs = FB * m
    rng = np.random.default_rng(semente)
    x = rng.standard_normal(n)
    X = np.fft.rfft(x)
    f = np.fft.rfftfreq(n, 1 / fs)
    X[f > banda] = 0
    x = np.fft.irfft(X, n)
    y = cadeia(h, m, x)
    # correlacao cruzada (FFT), pico com interpolacao parabolica
    cc = np.fft.irfft(np.fft.rfft(y) * np.conj(np.fft.rfft(x)), n)
    k = int(np.argmax(cc[: n // 2]))
    a, b, c = cc[k - 1], cc[k], cc[k + 1]
    return k + 0.5 * (a - c) / (a - 2 * b + c)


def atraso_grupo_cadeia(h, m, freqs):
    """Atraso de grupo da cadeia em cada frequencia: resposta (h * h) por fase; vale para o caminho nominal (alias desprezivel na banda)."""
    fs = FB * m
    eps = 20.0
    out = []
    for f in freqs:
        r0 = resp(h, [f - eps], fs)[0] ** 2
        r1 = resp(h, [f + eps], fs)[0] ** 2
        dphi = np.angle(r1 / r0)
        out.append(-dphi / (2 * np.pi * 2 * eps) * 1e6)  # us
    return np.array(out)


def avalia(nome, h, m, f_rej, ruido=True):
    fs = FB * m
    banda = np.linspace(100, 18000, 120)
    rb = np.abs(resp(h, banda, fs))
    rip = 20 * np.log10(rb.max() / rb.min())
    fr = np.linspace(f_rej, fs / 2, 400)
    rej = -20 * np.log10(np.abs(resp(h, fr, fs)).max())
    gd = atraso_grupo_cadeia(h, m, np.array([100.0, 1000.0, 5000.0, 10000.0, 15000.0, 18000.0]))
    lag = atraso_ruido(h, m) if ruido else float("nan")
    macs = 2 * len(h) / m  # decimador + interpolador por amostra de entrada (taxa alta)... por amostra alta: (k + k*m/m)/m taps
    print(f"{nome:<44} m={m} taps={len(h):4d} | ida e volta: correl. {lag:6.1f} amostras = {lag / fs * 1e6:7.1f} us | "
          f"atraso de grupo us (0,1/1/5/10/15/18 kHz): {' '.join(f'{v:6.1f}' for v in gd)} | "
          f"variacao {gd.max() - gd.min():6.1f} us | ondulacao 0,1-18 kHz {rip:5.2f} dB | rejeicao >= {f_rej / 1000:g} kHz {rej:5.1f} dB | MAC/amostra alta ~{macs:5.1f}")


def main():
    print("Criterio: atraso de ida e volta < 499 us\n")
    for m in (4, 2):
        print(f"--- razao {m} (taxa alta {int(FB * m / 1000)} kHz) ---")
        for q, a, fp, fst in ((1, 90.0, 20000.0, 24000.0), (0, 60.0, 16000.0, 24000.0)):
            h, n = kaiser_fir(m, a, fp, fst)
            avalia(f"plugin q{q} FIR fase linear ({int(a)} dB, {fp / 1000:g}->{fst / 1000:g} kHz)", h, m, fst)
        # variantes de fase linear com rejeicao a partir de 28 kHz (dobra para <= 20 kHz)
        for a in (60.0, 75.0, 90.0):
            h, n = kaiser_fir(m, a, 20000.0, 28000.0)
            avalia(f"FIR linear {int(a)} dB, 20->28 kHz (alias so >20 kHz)", h, m, 28000.0)
        # fase minima a partir dos mesmos filtros
        for q, a, fp, fst in ((1, 90.0, 20000.0, 24000.0), (0, 60.0, 16000.0, 24000.0)):
            h, n = kaiser_fir(m, a, fp, fst)
            hm = min_phase(h, corte_db=-(a + 6))
            avalia(f"fase minima de q{q} (truncada a {len(hm)} taps)", hm, m, fst)
        for a in (60.0, 75.0, 90.0):
            h, n = kaiser_fir(m, a, 20000.0, 28000.0)
            hm = min_phase(h, corte_db=-(a + 6))
            avalia(f"fase minima 20->28 kHz {int(a)} dB (trunc. {len(hm)})", hm, m, 28000.0)
        print()


if __name__ == "__main__":
    main()
