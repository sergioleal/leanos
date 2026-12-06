//! Qualidade do octave com a busca do SOLA espalhada, contra o octave original (`plg-octave`). PC:
//!   cargo test --release --target x86_64-pc-windows-msvc -- --nocapture
//! Medidas por transposicao, so no som transposto (dry mudo, wet 0 dB), entrada: seno de 220 Hz, 0,5 de amplitude, 48 kHz:
//!   - erro de afinacao (cents): frequencia por cruzamentos de zero nos ultimos 2 s contra 220 x 2^(st/12);
//!   - SDR (dB): janelas de 50 ms ajustadas por minimos quadrados a um seno na frequencia esperada; mede o que sobra
//!     (artefatos dos saltos: descontinuidade de fase e de amplitude). Mediana e pior janela;
//!   - maior degrau entre amostras seguidas (artefato de clique);
//!   - candidatos de correlacao avaliados no pior bloco de 64 amostras (proxy do pior tempo de bloco).
use lops::Plugin;
use plg_octave::OctavePlugin as Original;
use plg_octavesp::OctavePlugin as Espalhado;

const SR: f32 = 48000.0;

fn tom(n: usize) -> Vec<f32> {
    (0..n).map(|i| (std::f64::consts::TAU * 220.0 * i as f64 / SR as f64).sin() as f32 * 0.5).collect()
}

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

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

struct Medidas {
    cents: f64,
    sdr_med: f64,
    sdr_min: f64,
    degrau: f32,
}

fn mede(y: &[f32], st: f32) -> Medidas {
    let f_esp = 220.0 * 2f64.powf(st as f64 / 12.0);
    // afinacao: ultimos 2 s
    let cauda = &y[y.len() - 96000..];
    let zc = cauda.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f64;
    let f = zc / 2.0;
    let cents = 1200.0 * (f / f_esp).log2();
    // SDR por janela de 2400 amostras, a partir de 0,5 s
    let w = std::f64::consts::TAU * f_esp / SR as f64;
    let mut sdrs = Vec::new();
    let mut i = 24000;
    while i + 2400 <= y.len() {
        let (mut ss, mut cc, mut sc, mut ys, mut yc, mut yy) = (0.0f64, 0.0, 0.0, 0.0, 0.0, 0.0);
        for k in 0..2400 {
            let (s, c) = (w * (i + k) as f64).sin_cos();
            let v = y[i + k] as f64;
            ss += s * s;
            cc += c * c;
            sc += s * c;
            ys += v * s;
            yc += v * c;
            yy += v * v;
        }
        let det = ss * cc - sc * sc;
        let (a, b) = ((ys * cc - yc * sc) / det, (yc * ss - ys * sc) / det);
        let fit_e = a * ys + b * yc; // energia explicada
        let err = (yy - fit_e).max(1e-12);
        sdrs.push(10.0 * (fit_e.max(1e-12) / err).log10());
        i += 2400;
    }
    sdrs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let degrau = y[24000..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
    Medidas { cents, sdr_med: sdrs[sdrs.len() / 2], sdr_min: sdrs[0], degrau }
}

const SHIFTS: [f32; 8] = [-24.0, -12.0, -5.0, 3.0, 7.0, 12.0, 19.0, 24.0];

#[test]
fn sem_espalhar_e_identico_ao_original() {
    let x = tom(2 * 48000);
    for st in SHIFTS {
        let mut o = <Original as Plugin>::new(SR, 64);
        let mut s = <Espalhado as Plugin>::new(SR, 64);
        s.set_spread(0);
        config(&mut o, st);
        config(&mut s, st);
        assert_eq!(bits(&roda(&mut o, &x, 64)), bits(&roda(&mut s, &x, 64)), "shift {st}");
    }
}

#[test]
fn qualidade_contra_o_original() {
    let x = tom(6 * 48000);
    eprintln!("shift  | afinacao orig / espalhado (cents) | SDR mediana orig / esp (dB) | SDR pior janela orig / esp (dB) | degrau max orig / esp | candidatos no pior bloco orig / esp");
    let mut falhas: Vec<String> = Vec::new();
    for st in SHIFTS {
        let mut o = <Original as Plugin>::new(SR, 64);
        let mut s = <Espalhado as Plugin>::new(SR, 64);
        config(&mut o, st);
        config(&mut s, st);
        let yo = roda(&mut o, &x, 64);
        let ys = roda(&mut s, &x, 64);
        let (mo, ms) = (mede(&yo, st), mede(&ys, st));
        // o original nao conta candidatos: reproduz com a variante em modo "tudo no salto"
        let mut o2 = <Espalhado as Plugin>::new(SR, 64);
        o2.set_spread(0);
        config(&mut o2, st);
        roda(&mut o2, &x, 64);
        eprintln!(
            "{st:+5.0} st | {:+6.2} / {:+6.2} | {:6.1} / {:6.1} | {:6.1} / {:6.1} | {:.3} / {:.3} | {} / {}",
            mo.cents, ms.cents, mo.sdr_med, ms.sdr_med, mo.sdr_min, ms.sdr_min, mo.degrau, ms.degrau, o2.evals_block_max, s.evals_block_max
        );
        if ms.cents.abs() > mo.cents.abs() + 2.0 { falhas.push(format!("{st} st: erro de afinacao {:.2} cents contra {:.2} do original", ms.cents, mo.cents)); }
        if ms.sdr_med < mo.sdr_med - 3.0 { falhas.push(format!("{st} st: SDR mediana {:.1} dB contra {:.1} do original", ms.sdr_med, mo.sdr_med)); }
        if ms.sdr_min < mo.sdr_min - 6.0 { falhas.push(format!("{st} st: pior janela {:.1} dB contra {:.1} do original", ms.sdr_min, mo.sdr_min)); }
        if ms.degrau > mo.degrau * 1.5 + 0.01 { falhas.push(format!("{st} st: degrau {:.3} contra {:.3} do original", ms.degrau, mo.degrau)); }
        let div = if st.abs() >= 24.0 && st > 0.0 { 2 } else { 3 }; // +24 st: o fade + a busca quase enchem a janela, so da para espalhar pela metade
        if s.evals_block_max * div > o2.evals_block_max.max(3) { falhas.push(format!("{st} st: pior bloco {} candidatos contra {} (tudo no salto)", s.evals_block_max, o2.evals_block_max)); }
    }
    assert!(falhas.is_empty(), "{falhas:#?}");
}

#[test]
fn espalhado_nao_depende_do_tamanho_do_bloco() {
    let x = tom(2 * 48000);
    let mut base = None;
    for bloco in [1usize, 16, 64, 100, 256] {
        let mut s = <Espalhado as Plugin>::new(SR, bloco as u32);
        config(&mut s, 7.0);
        let y = bits(&roda(&mut s, &x, bloco));
        match &base {
            None => base = Some(y),
            Some(b) => assert_eq!(&y, b, "bloco {bloco}"),
        }
    }
}

#[test]
fn espalhado_extremos_e_mudanca_de_shift_sem_nan() {
    let x: Vec<f32> = tom(48000).iter().zip(tom(48000)).map(|(a, b)| a + 0.3 * b).collect();
    for st in [-36.0f32, -24.0, 24.0, 36.0] {
        let mut s = <Espalhado as Plugin>::new(SR, 64);
        config(&mut s, st);
        let y = roda(&mut s, &x, 64);
        assert!(y.iter().all(|v| v.is_finite() && v.abs() < 5.0), "shift {st}");
    }
    // muda a transposicao no meio de varias buscas
    let mut s = <Espalhado as Plugin>::new(SR, 64);
    let mut y = Vec::new();
    for (k, b) in tom(96000).chunks(64).enumerate() {
        if k % 7 == 0 {
            s.set_param(0, [-12.0, 7.0, 12.0, -5.0, 19.0, 0.0][(k / 7) % 6]);
            s.set_param(2, 0.0);
        }
        let mut o = vec![0.0f32; b.len()];
        s.process(b, &mut o);
        y.extend(o);
    }
    assert!(y.iter().all(|v| v.is_finite() && v.abs() < 5.0));
}

#[test]
fn silencio_gera_silencio_e_reset_repetivel() {
    let mut s = <Espalhado as Plugin>::new(SR, 64);
    config(&mut s, -12.0);
    assert!(roda(&mut s, &vec![0.0; 6400], 64).iter().all(|&v| v == 0.0));
    let x = tom(24000);
    s.reset();
    let a = roda(&mut s, &x, 64);
    s.reset();
    let b = roda(&mut s, &x, 64);
    assert_eq!(bits(&a), bits(&b));
}
