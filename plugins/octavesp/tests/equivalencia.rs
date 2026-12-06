//! Equivalencia SONORA do octavesp contra o octave original (mesmas entradas, mesmos parametros). PC:
//!   cargo test --release --target x86_64-pc-windows-msvc --test equivalencia -- --nocapture
//! Entradas (48 kHz, 4 s): seno de 220 Hz; nota de guitarra sintetica (Karplus-Strong, semente fixa, E2 82,41 Hz); acorde de potencia
//! (E2 + B2) e melodia (A2, C3, E3 com trocas de nota). NAO ha gravacao de guitarra no repositorio: as cordas sao modelos e a
//! equivalencia com guitarra real fica como hipotese a verificar no Pi com a Quantum.
//! Por entrada e transposicao (so som transposto: dry mudo, wet 0 dB), comparamos original (O) e espalhado (E):
//!   - erro direto: 10 log10(sum (E-O)^2 / sum O^2), sem alinhar;
//!   - atraso relativo (amostras) que maximiza a correlacao entre O e E em +-512 amostras, e o erro depois de alinhar;
//!   - distancia espectral: media sobre quadros de 2048 amostras (Hann, FFT) de |20 log10 |E| - 20 log10 |O|| nos bins com energia
//!     a menos de 50 dB do pico do quadro de O (dB);
//!   - diferenca de nivel RMS (dB) e de afinacao (cents, pico espectral dominante, 32768 pontos) entre E e O.
//! O erro de forma de onda (direto/alinhado) NAO e criterio de qualidade: o SOLA escolhe pontos de emenda por correlacao e o
//! espalhado decide mais tarde, entao os dois plugins geram sinais equivalentes ao ouvido mas com emendas diferentes.
use lops::Plugin;
use plg_octave::OctavePlugin as Original;
use plg_octavesp::OctavePlugin as Espalhado;

const SR: f64 = 48000.0;
const N: usize = 4 * 48000;

fn config<P: Plugin>(p: &mut P, st: f32) {
    p.set_param(0, st);
    p.set_param(1, -60.0);
    p.set_param(2, 0.0);
}

fn roda<P: Plugin>(p: &mut P, x: &[f32], bloco: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(x.len());
    for b in x.chunks(bloco) {
        let mut y = vec![0.0f32; b.len()];
        p.process(b, &mut y);
        out.extend(y);
    }
    out
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

/// Corda dedilhada (Karplus-Strong com filtro de media e um pouco de perda), comecando em `ini` amostras.
fn corda(freq: f64, ini: usize, dur: usize, n: usize, semente: u64, amp: f32) -> Vec<f32> {
    let mut r = Rng(semente);
    let l = (SR / freq).round() as usize;
    let mut buf: Vec<f32> = (0..l).map(|_| r.next()).collect();
    let mut out = vec![0.0f32; n];
    let mut i = 0;
    for k in 0..dur {
        let j = k % l;
        let prox = buf[(j + 1) % l];
        let v = 0.5 * (buf[j] + prox) * 0.9985;
        buf[j] = v;
        if ini + k < n {
            out[ini + k] = v * amp;
        }
        i += 1;
    }
    let _ = i;
    out
}

fn soma(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

fn entradas() -> Vec<(&'static str, Vec<f32>)> {
    let seno: Vec<f32> = (0..N).map(|i| (std::f64::consts::TAU * 220.0 * i as f64 / SR).sin() as f32 * 0.5).collect();
    let e2 = corda(82.41, 0, N, N, 1, 0.8);
    let b2 = corda(123.47, 0, N, N, 2, 0.8);
    let acorde = soma(&e2, &b2);
    let mel = {
        let a = corda(110.0, 0, 48000, N, 3, 0.8);
        let c = corda(130.81, 48000, 48000, N, 4, 0.8);
        let e = corda(164.81, 96000, 96000, N, 5, 0.8);
        soma(&soma(&a, &c), &e)
    };
    vec![("seno 220 Hz", seno), ("corda E2", e2), ("acorde E2+B2", acorde), ("melodia A2-C3-E3", mel)]
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

/// FFT radix-2 in-place (re, im).
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -std::f64::consts::TAU / len as f64;
        for i in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f64).sin_cos();
                let (ur, ui) = (re[i + k], im[i + k]);
                let (vr, vi) = (re[i + k + len / 2] * c - im[i + k + len / 2] * s, re[i + k + len / 2] * s + im[i + k + len / 2] * c);
                re[i + k] = ur + vr;
                im[i + k] = ui + vi;
                re[i + k + len / 2] = ur - vr;
                im[i + k + len / 2] = ui - vi;
            }
        }
        len <<= 1;
    }
}

fn espectro(q: &[f32]) -> Vec<f64> {
    let n = q.len();
    let mut re: Vec<f64> = q.iter().enumerate().map(|(i, v)| *v as f64 * (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos())).collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    (0..n / 2).map(|k| (re[k] * re[k] + im[k] * im[k]).sqrt()).collect()
}

fn dist_espectral(o: &[f32], e: &[f32]) -> f64 {
    let (q, passo) = (2048usize, 1024usize);
    let (mut soma, mut cont) = (0.0f64, 0usize);
    let mut ini = 24000; // ignora o transitorio dos primeiros 0,5 s
    while ini + q <= o.len() {
        let so = espectro(&o[ini..ini + q]);
        let se = espectro(&e[ini..ini + q]);
        let pico = so.iter().cloned().fold(0.0, f64::max);
        if pico > 1e-6 {
            let lim = pico * 10f64.powf(-50.0 / 20.0);
            for k in 1..so.len() {
                if so[k] > lim {
                    soma += (20.0 * (se[k].max(1e-12) / so[k]).log10()).abs();
                    cont += 1;
                }
            }
        }
        ini += passo;
    }
    soma / cont.max(1) as f64
}

fn erro_db(o: &[f32], e: &[f32]) -> f64 {
    let num: f64 = o.iter().zip(e).map(|(a, b)| ((*b - *a) as f64).powi(2)).sum();
    let den: f64 = o.iter().map(|a| (*a as f64).powi(2)).sum();
    10.0 * (num / den.max(1e-30)).log10()
}

/// Atraso (amostras) de E em relacao a O que maximiza a correlacao, em +-512, no trecho 0,5 s .. fim - 1024.
fn melhor_atraso(o: &[f32], e: &[f32]) -> i32 {
    let (a, b) = (24000usize, o.len() - 1024);
    let (mut melhor, mut lag_m) = (f64::MIN, 0i32);
    for lag in -512i32..=512 {
        let mut c = 0.0f64;
        for i in a..b {
            c += o[i] as f64 * e[(i as i32 + lag) as usize] as f64;
        }
        if c > melhor {
            melhor = c;
            lag_m = lag;
        }
    }
    lag_m
}

/// Frequencia do pico espectral dominante (Hz) em 32768 amostras a partir de 1 s, com interpolacao parabolica.
fn pico_hz(y: &[f32]) -> f64 {
    let q = &y[48000..48000 + 32768];
    let sp = espectro(q);
    let k = (1..sp.len() - 1).fold(1usize, |m, i| if sp[i] > sp[m] { i } else { m });
    let (a, b, c) = (sp[k - 1].max(1e-12).ln(), sp[k].max(1e-12).ln(), sp[k + 1].max(1e-12).ln());
    let d = 0.5 * (a - c) / (a - 2.0 * b + c);
    (k as f64 + d) * SR / 32768.0
}

#[test]
fn equivalencia_sonora_octavesp_x_octave() {
    println!("entrada | shift | erro direto (dB) | atraso E-O (amostras, ms) | erro apos alinhar (dB) | dist. espectral (dB) | nivel E-O (dB) | cents E-O (pico espectral)");
    let (mut pior_dist, mut pior_nivel) = (0.0f64, 0.0f64);
    for (nome, x) in entradas() {
        for st in [-24.0f32, -12.0, -5.0, 7.0, 12.0, 19.0] {
            let mut o = Original::new(SR as f32, 64);
            let mut e = Espalhado::new(SR as f32, 64);
            config(&mut o, st);
            config(&mut e, st);
            let yo = roda(&mut o, &x, 64);
            let ye = roda(&mut e, &x, 64);
            let direto = erro_db(&yo, &ye);
            let lag = melhor_atraso(&yo, &ye);
            let (a, b) = (512usize, yo.len() - 512);
            let alinhado: Vec<f32> = (a..b).map(|i| ye[(i as i32 + lag) as usize]).collect();
            let apos = erro_db(&yo[a..b], &alinhado);
            let dist = dist_espectral(&yo, &ye);
            let nivel = 20.0 * (rms(&ye[24000..]) / rms(&yo[24000..]).max(1e-12)).log10();
            let ce = {
                let (fo, fe) = (pico_hz(&yo), pico_hz(&ye));
                1200.0 * (fe / fo).log2()
            };
            pior_dist = pior_dist.max(dist);
            pior_nivel = pior_nivel.max(nivel.abs());
            println!("{nome:<18} | {st:+5.0} | {direto:7.1} | {lag:+4} ({:+.2} ms) | {apos:7.1} | {dist:5.2} | {nivel:+5.2} | {ce:+6.2}", lag as f64 * 1000.0 / SR);
        }
    }
    println!("pior distancia espectral {pior_dist:.2} dB, pior diferenca de nivel {pior_nivel:.2} dB");
    assert!(pior_nivel < 1.5, "o nivel do espalhado diverge do original em mais de 1,5 dB");
}

/// Latencia percebida: uma nota (E2) comeca em 0,5 s num fundo de silencio; mede-se o instante em que a saida passa de 10% do seu maximo,
/// contra o instante em que a entrada passa de 10% do seu maximo (ms). Vale para a nota inteira, nao para um impulso (o SOLA o desfaz).
#[test]
fn latencia_de_ataque_nos_dois() {
    println!("shift | ataque original (ms) | ataque espalhado (ms) | diferenca (ms)");
    let ini = 24000usize;
    let x = corda(82.41, ini, 96000, 96000 + ini, 7, 0.8);
    let limiar = |y: &[f32]| {
        let m = y.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        y.iter().position(|v| v.abs() > 0.1 * m).unwrap_or(0)
    };
    let ent = limiar(&x);
    for st in [-24.0f32, -12.0, -5.0, 7.0, 12.0, 19.0] {
        let mut o = Original::new(SR as f32, 64);
        let mut e = Espalhado::new(SR as f32, 64);
        config(&mut o, st);
        config(&mut e, st);
        let (so, se) = (limiar(&roda(&mut o, &x, 64)), limiar(&roda(&mut e, &x, 64)));
        let ms = |a: usize| (a as f64 - ent as f64) * 1000.0 / SR;
        println!("{st:+5.0} | {:6.2} | {:6.2} | {:+6.2}", ms(so), ms(se), ms(se) - ms(so));
    }
}
