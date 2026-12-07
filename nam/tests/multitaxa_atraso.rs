// Multitaxa, Pacote 1 da diretriz do usuario (gestora 2026-12-07 10:48; docs/MULTITAXA.md secao 11): atraso REAL do reamostrador do host,
// medido por impulso no mesmo codigo que roda no Pi (nam::multitaxa). Separa POSICAO DO PICO, INICIO DA RESPOSTA (-60 dB do pico) e ATRASO
// DE GRUPO por frequencia; desce sozinho, sobe sozinho e ida e volta; variacao com a FASE de entrada (0 a m-1); contagens variaveis de
// amostras por microquadro (transporte assincrono: 23/24/25...) contra blocos fixos; e se o pico sai no MESMO microquadro da entrada.
//   cargo test --release --target x86_64-pc-windows-msvc --test multitaxa_atraso -- --nocapture
// Atraso algoritmico NAO e custo computacional: aqui so ha atraso (o custo e o rig sim no Pi).
use nam::multitaxa::Multitaxa;
use std::f64::consts::PI;

const T0: usize = 2000; // instante do impulso (amostras altas), longe do inicio

/// Roda `x` pelo reamostrador em blocos de tamanhos `blocos` (ciclicos), com `proc` aplicado as amostras baixas de cada bloco.
fn roda(mt: &mut Multitaxa, x: &[f32], blocos: &[usize], mut proc: impl FnMut(usize, &mut [f32])) -> (Vec<f32>, Vec<usize>) {
    let mut y = vec![0.0f32; x.len()];
    let mut lo = vec![0.0f32; 64];
    let (mut i, mut k, mut base) = (0usize, 0usize, 0usize);
    let mut nbs = Vec::new();
    while i < x.len() {
        let n = blocos[k % blocos.len()].min(x.len() - i);
        let nb = mt.desce(&x[i..i + n], &mut lo);
        nbs.push(nb);
        proc(base, &mut lo[..nb]);
        base += nb;
        mt.sobe(&lo[..nb], &mut y[i..i + n]);
        i += n;
        k += 1;
    }
    (y, nbs)
}

fn pico(h: &[f32]) -> (usize, f32) {
    let mut b = (0, 0.0f32);
    for (i, &v) in h.iter().enumerate() {
        if v.abs() > b.1.abs() {
            b = (i, v);
        }
    }
    b
}

/// Primeira amostra com |h| acima de -60 dB do pico.
fn inicio(h: &[f32]) -> usize {
    let p = pico(h).1.abs();
    h.iter().position(|v| v.abs() > p * 1e-3).unwrap_or(0)
}

/// Atraso de grupo (amostras) em `f` Hz de `h` amostrada a `fs`: -dphi/domega por diferenca central (+-0,5% de f).
fn atraso_grupo(h: &[f32], fs: f64, f: f64) -> f64 {
    let fase = |f: f64| {
        let w = 2.0 * PI * f / fs;
        let (mut re, mut im) = (0.0, 0.0);
        for (n, &v) in h.iter().enumerate() {
            let (s, c) = (w * n as f64).sin_cos();
            re += v as f64 * c;
            im -= v as f64 * s;
        }
        im.atan2(re)
    };
    let d = f * 0.005;
    let mut dp = fase(f + d) - fase(f - d);
    while dp > PI {
        dp -= 2.0 * PI;
    }
    while dp < -PI {
        dp += 2.0 * PI;
    }
    -dp / (2.0 * PI * 2.0 * d / fs)
}

const FREQS: [f64; 6] = [100.0, 1000.0, 5000.0, 10000.0, 15000.0, 18000.0];

#[test]
fn atraso_real_por_impulso() {
    for m in [4usize, 2] {
        let fs = 48000.0 * m as f64;
        let mb = 6 * m; // um microquadro de 125 us na taxa alta
        for q in [2u32, 0, 1] {
            let mut mt = Multitaxa::new(m, q);
            let decl = mt.latencia();
            println!("ATRASO m={m} ({} kHz) q{q}: {} taps, declarado ida e volta {decl} amostras altas = {:.2} us (+ fase 0 a {})", fs / 1000.0, mt.taps(), decl as f64 * 1e6 / fs, m - 1);
            // ida e volta, por fase de entrada
            let mut gds = Vec::new();
            for f in 0..m {
                mt.reset();
                let mut x = vec![0.0f32; T0 + 4096];
                x[T0 + f] = 1.0;
                let (y, _) = roda(&mut mt, &x, &[mb], |_, _| {});
                let h = &y[T0 + f..];
                let (pk, _) = pico(h);
                let ini = inicio(h);
                let gd: Vec<f64> = FREQS.iter().map(|&fr| atraso_grupo(&h[..2048], fs, fr)).collect();
                println!(
                    "ATRASO   ida e volta fase {f}: pico {pk} amostras ({:.2} us), inicio {ini} ({:.2} us), atraso de grupo 0,1/1/5/10/15/18 kHz = {} amostras",
                    pk as f64 * 1e6 / fs,
                    ini as f64 * 1e6 / fs,
                    gd.iter().map(|g| format!("{g:.1}")).collect::<Vec<_>>().join("/")
                );
                gds.push(gd[1]);
            }
            // HM2 (pre-registrado em docs/MULTITAXA.md secao 11): atraso de grupo a 1 kHz dentro de declarado + fase (0 a m-1) +- 1 amostra
            let (gmin, gmax) = gds.iter().fold((f64::MAX, f64::MIN), |(a, b), &g| (a.min(g), b.max(g)));
            println!("ATRASO   1 kHz: atraso de grupo de {gmin:.2} a {gmax:.2} amostras nas {m} fases (declarado {decl} + fase 0..{})", m - 1);
            if q == 2 {
                assert!(gmin >= decl as f64 - 1.0 && gmax <= (decl + m - 1) as f64 + 1.0, "HM2: atraso real fora do declarado + fase");
            }
            // so o decimador: impulso -> amostras baixas (o instante da amostra baixa j e a amostra alta em que a fase fecha)
            mt.reset();
            let mut x = vec![0.0f32; T0 + 4096];
            x[T0] = 1.0;
            let mut lo_all = Vec::new();
            let _ = roda(&mut mt, &x, &[mb], |_, lo| lo_all.extend_from_slice(lo));
            let (pj, _) = pico(&lo_all);
            let t_lo = (pj + 1) * m - 1; // amostra alta em que a baixa pj fechou
            println!("ATRASO   so o desce {}->48 kHz: pico na amostra baixa {pj}, fechada na alta {t_lo} = {} amostras altas depois do impulso ({:.2} us)", fs / 1000.0, t_lo as i64 - T0 as i64, (t_lo as f64 - T0 as f64) * 1e6 / fs);
            // so o interpolador: impulso numa amostra baixa (as baixas de entrada zeradas)
            mt.reset();
            let x = vec![0.0f32; T0 + 4096];
            let jb = T0 / m;
            let (y, _) = roda(&mut mt, &x, &[mb], |base, lo| {
                for (i, v) in lo.iter_mut().enumerate() {
                    *v = if base + i == jb { 1.0 } else { 0.0 };
                }
            });
            let t_in = (jb + 1) * m - 1;
            let (py, _) = pico(&y);
            println!("ATRASO   so o sobe 48->{} kHz: pico {} amostras altas depois do instante da baixa ({:.2} us)", fs / 1000.0, py as i64 - t_in as i64, (py as f64 - t_in as f64) * 1e6 / fs);
        }
    }
}

/// Transporte assincrono: o microquadro traz 23/24/25 amostras (192 kHz) ou 11/12/13 (96 kHz). A saida tem de ser IGUAL (bit a bit) a de
/// blocos fixos (o reamostrador nao depende do tamanho do bloco), e cada bloco devolve suas amostras baixas NA HORA (5/6/7 a 192 kHz).
#[test]
fn contagens_variaveis_do_transporte() {
    for m in [4usize, 2] {
        let mb = 6 * m;
        let var: Vec<usize> = [0i32, -1, 1, 0, 1, -1, 0, 0, 2, -2, 0, 1].iter().map(|d| (mb as i32 + d) as usize).collect();
        let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
        let x: Vec<f32> = (0..48000)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                ((s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0) as f32 * 0.5
            })
            .collect();
        let mut a = Multitaxa::new(m, 2);
        let mut b = Multitaxa::new(m, 2);
        let (ya, nba) = roda(&mut a, &x, &[mb], |_, lo| lo.iter_mut().for_each(|v| *v *= 0.9));
        let (yb, nbb) = roda(&mut b, &x, &var, |_, lo| lo.iter_mut().for_each(|v| *v *= 0.9));
        let dif = ya.iter().zip(&yb).map(|(p, q)| (p - q).abs()).fold(0.0f32, f32::max);
        let mut hist = std::collections::BTreeMap::new();
        for &n in &nbb {
            *hist.entry(n).or_insert(0usize) += 1;
        }
        println!(
            "CONTAGEM m={m}: blocos fixos de {mb} -> sempre {:?} baixas; blocos variaveis {:?} -> baixas por bloco {:?}; maior diferenca da saida {dif:e} (0 = igual)",
            nba.iter().copied().collect::<std::collections::BTreeSet<_>>(),
            var,
            hist
        );
        assert_eq!(dif, 0.0, "HM3: saida depende do tamanho do bloco");
        // nenhuma amostra baixa fica esperando o proximo bloco: total de baixas = total de altas / m
        assert_eq!(nbb.iter().sum::<usize>(), x.len() / m);
    }
}

/// O pico sai no MESMO microquadro da entrada? Para um impulso em cada posicao p do microquadro (0..mb-1), em que microquadro (0 = o mesmo,
/// 1 = o seguinte) sai o pico da ida e volta. E consequencia do atraso algoritmico (17 amostras), nao de bufferizacao: nao ha fila entre os blocos.
#[test]
fn pico_no_mesmo_microquadro() {
    for m in [4usize, 2] {
        let mb = 6 * m;
        let mut mesmo = 0;
        let mut seg = 0;
        for p in 0..mb {
            let mut mt = Multitaxa::new(m, 2);
            let t = 100 * mb + p;
            let mut x = vec![0.0f32; t + 4096];
            x[t] = 1.0;
            let (y, _) = roda(&mut mt, &x, &[mb], |_, _| {});
            let (pk, _) = pico(&y);
            if pk / mb == t / mb {
                mesmo += 1;
            } else {
                seg += 1;
            }
        }
        println!("MICROQUADRO m={m}: impulso nas {mb} posicoes do microquadro de 125 us: pico no MESMO microquadro em {mesmo}, no seguinte em {seg}");
    }
}
