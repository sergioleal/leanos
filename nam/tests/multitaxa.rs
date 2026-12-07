// Multitaxa (docs/MULTITAXA.md §10): reamostrador do host em blocos e IR reamostrada no carregamento. Mede no PC (o codigo e o mesmo do Pi):
// equivalencia em qualquer bloco, atraso, e a FIDELIDADE de cada cenario contra a IR original de 48 kHz.
//   cargo test --release --target x86_64-pc-windows-msvc --test multitaxa -- --nocapture
// Com as IRs locais (models/ir/*.nbi, fora do git) os numeros saem tambem para elas; sem elas, so a IR sintetica.
use nam::multitaxa::{sobe_ir, Multitaxa};
use std::f64::consts::PI;

/// IR sintetica de caixa (deterministica): ruido x decaimento de 6 ms, passa-baixas de 4 polos em ~5 kHz, 2048 taps a 48 kHz.
fn ir_sintetica() -> Vec<f32> {
    let mut s: u64 = 0x1234_5678_9abc_def1;
    let mut y = [0.0f64; 4];
    let a = (-2.0 * PI * 5000.0 / 48000.0).exp();
    (0..2048)
        .map(|i| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let r = (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0;
            let x = r * (-(i as f64) / (0.006 * 48000.0)).exp();
            let mut v = x;
            for yk in y.iter_mut() {
                *yk = (1.0 - a) * v + a * *yk;
                v = *yk;
            }
            v as f32
        })
        .collect()
}

fn irs() -> Vec<(String, Vec<f32>)> {
    let mut v = vec![(String::from("sintetica 2048 taps"), ir_sintetica())];
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../models/ir");
    for n in ["mesa412.nbi", "cab.nbi"] {
        if let Ok(b) = std::fs::read(format!("{dir}/{n}")) {
            if let Ok(ir) = nam::conv::Ir::parse(&b) {
                if ir.sample_rate == 48000 {
                    v.push((format!("{n} {} taps", ir.samples.len()), ir.samples));
                }
            }
        }
    }
    v
}

/// H(f) de uma resposta ao impulso `h` amostrada a `fs`.
fn h_de(h: &[f32], fs: f64, f: f64) -> (f64, f64) {
    let w = 2.0 * PI * f / fs;
    let (mut re, mut im) = (0.0, 0.0);
    for (n, &v) in h.iter().enumerate() {
        let (s, c) = (w * n as f64).sin_cos();
        re += v as f64 * c;
        im -= v as f64 * s;
    }
    (re, im)
}

fn grade(f0: f64, f1: f64, n: usize) -> Vec<f64> {
    (0..n).map(|i| f0 * (f1 / f0).powf(i as f64 / (n - 1) as f64)).collect()
}

/// Erro COMPLEXO relativo (dB) de `g` (a `fg`) contra `h` (48 kHz) em 20 Hz..`fmax`, grade linear de 10 Hz: 10 log10(sum |G-H|^2 / sum |H|^2).
/// Pega magnitude E fase (um deslocamento no tempo aparece aqui). -40 dB = erro de 1% da energia.
fn erro_complexo_db(h: &[f32], g: &[f32], fg: f64, fmax: f64) -> f64 {
    let (mut e, mut r) = (0.0, 0.0);
    let mut f = 20.0;
    while f <= fmax {
        let (a, b) = h_de(h, 48000.0, f);
        let (c, d) = h_de(g, fg, f);
        e += (c - a) * (c - a) + (d - b) * (d - b);
        r += a * a + b * b;
        f += 10.0;
    }
    10.0 * (e / r).log10()
}

/// Erro de magnitude por terco de oitava (energia da banda, dB): maior |diferenca| entre 25 Hz e `fmax` (centros).
fn erro_terco_db(h: &[f32], g: &[f32], fg: f64, fmax: f64) -> f64 {
    let mut mx = 0.0f64;
    let mut fc = 25.0f64;
    while fc <= fmax {
        let (lo, hi) = (fc / 2f64.powf(1.0 / 6.0), fc * 2f64.powf(1.0 / 6.0));
        let (mut eh, mut eg) = (0.0, 0.0);
        for f in grade(lo, hi, 24) {
            let (a, b) = h_de(h, 48000.0, f);
            let (c, d) = h_de(g, fg, f);
            eh += a * a + b * b;
            eg += c * c + d * d;
        }
        if std::env::var("MT_DEBUG").is_ok() {
            eprintln!("  banda {fc:.0} Hz: H {:.1} dB, dif {:.3} dB", 10.0 * eh.log10(), 10.0 * (eg / eh).log10());
        }
        mx = mx.max((10.0 * (eg / eh).log10()).abs());
        fc *= 2f64.powf(1.0 / 3.0);
    }
    mx
}

/// Atraso de grupo de `g` (a `fg`) em `f` (us), por diferenca de fase.
fn atraso_grupo_us(g: &[f32], fg: f64, f: f64) -> f64 {
    let df = 2.0;
    let fase = |f: f64| { let (a, b) = h_de(g, fg, f); b.atan2(a) };
    let mut d = fase(f + df) - fase(f - df);
    while d > PI { d -= 2.0 * PI; }
    while d < -PI { d += 2.0 * PI; }
    -d / (2.0 * PI * 2.0 * df) * 1e6
}

/// Energia acima de 24 kHz relativa a 20 Hz..20 kHz (dB): as imagens que a reamostragem deixa passar.
fn imagens_db(g: &[f32], fg: f64) -> f64 {
    let e = |f0: f64, f1: f64| { let v = grade(f0, f1, 200); v.iter().map(|&f| { let (a, b) = h_de(g, fg, f); a * a + b * b }).sum::<f64>() / 200.0 };
    10.0 * (e(24500.0, fg / 2.0 - 500.0) / e(20.0, 20000.0)).log10()
}

/// Cenario D: impulso a 48 kHz x m -> desce -> convolucao direta com `ir` (48 kHz) -> sobe; devolve a resposta na taxa alta.
fn caminho_d(ir: &[f32], m: usize, q: u32, bloco: usize) -> Vec<f32> {
    let mut mt = Multitaxa::new(m, q);
    let len = ir.len() * m + 4096;
    let mut x = vec![0.0f32; len];
    x[0] = 1.0;
    let mut y = vec![0.0f32; len];
    let mut hist: Vec<f32> = Vec::new();
    let mut baixa = vec![0.0f32; mt.max_baixas(bloco)];
    let mut i = 0;
    while i < len {
        let n = bloco.min(len - i);
        let nb = mt.desce(&x[i..i + n], &mut baixa);
        for b in baixa.iter_mut().take(nb) {
            hist.push(*b);
            let t = hist.len() - 1;
            let mut acc = 0.0f32;
            for (k, &h) in ir.iter().enumerate() {
                if k > t { break; }
                acc += h * hist[t - k];
            }
            *b = acc;
        }
        mt.sobe(&baixa[..nb], &mut y[i..i + n]);
        i += n;
    }
    y
}

#[test]
fn bloco_nao_muda_a_saida() {
    // identidade no meio: a saida com blocos de 1, 24, 48 e tamanhos sorteados (S2) e a mesma, bit a bit
    let x: Vec<f32> = (0..9000).map(|i| ((i as f32) * 0.0137).sin() * 0.5 + ((i * 7919 % 211) as f32 / 211.0 - 0.5) * 0.1).collect();
    for (m, q) in [(4, 2), (2, 2), (4, 1), (4, 0)] {
        let roda = |tam: &dyn Fn(usize) -> usize| {
            let mut mt = Multitaxa::new(m, q);
            let mut y = vec![0.0f32; x.len()];
            let mut b = vec![0.0f32; 64];
            let (mut i, mut k) = (0, 0);
            while i < x.len() {
                let n = tam(k).min(x.len() - i);
                let nb = mt.desce(&x[i..i + n], &mut b);
                mt.sobe(&b[..nb].to_vec(), &mut y[i..i + n]);
                i += n;
                k += 1;
            }
            y
        };
        let a = roda(&|_| 1);
        let b = roda(&|_| 24);
        let c = roda(&|_| 48);
        let d = roda(&|k| 1 + (k * 37 + 11) % 48);
        assert_eq!(a, b, "m {m} q {q}: bloco 24");
        assert_eq!(a, c, "m {m} q {q}: bloco 48");
        assert_eq!(a, d, "m {m} q {q}: blocos variaveis");
    }
}

#[test]
fn atraso_e_passagem() {
    // pico do impulso de ida e volta (amostras altas) e ganho em 1 kHz; os valores do plugin resamp (docs/MULTITAXA.md §2, §8.5): q1 276 a 192 kHz,
    // q2 pico 20 amostras (104 us) a 192 kHz e 8 (83 us) a 96 kHz
    for (m, q, pico_esp) in [(4usize, 1u32, 276usize), (4, 2, 20), (2, 2, 8), (4, 0, 88), (2, 1, 138)] {
        let mut mt = Multitaxa::new(m, q);
        let mut x = vec![0.0f32; 2048];
        x[0] = 1.0;
        let mut y = vec![0.0f32; 2048];
        let mut b = vec![0.0f32; 1024];
        let nb = mt.desce(&x, &mut b);
        mt.sobe(&b[..nb].to_vec(), &mut y);
        let pico = y.iter().enumerate().fold((0, 0.0f32), |a, (i, &v)| if v.abs() > a.1 { (i, v.abs()) } else { a }).0;
        let fs = 48000.0 * m as f64;
        println!("multitaxa m {m} q {q}: {} taps, pico do impulso em {pico} amostras = {:.1} us, latencia declarada {} amostras = {:.1} us",
            mt.taps(), pico as f64 * 1e6 / fs, mt.latencia(), mt.latencia() as f64 * 1e6 / fs);
        assert!((pico as isize - pico_esp as isize).abs() <= 1, "m {m} q {q}: pico {pico}, esperado {pico_esp}");
        // 1 kHz passa com ganho 1
        let mut mt = Multitaxa::new(m, q);
        let n = 48000 * m / 10;
        let x: Vec<f32> = (0..n).map(|i| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / fs as f32).sin()).collect();
        let mut y = vec![0.0f32; n];
        let mut b = vec![0.0f32; 64];
        for (xi, yi) in x.chunks(24).zip(y.chunks_mut(24)) {
            let nb = mt.desce(xi, &mut b);
            let bb = b[..nb].to_vec();
            mt.sobe(&bb, yi);
        }
        let pk = y[n / 2..].iter().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!((pk - 1.0).abs() < 0.02, "m {m} q {q}: 1 kHz saiu com pico {pk}");
    }
}

#[test]
fn tabela_q2_igual_a_do_plugin() {
    let a = include_str!("../src/minfase.rs");
    let b = include_str!("../../plugins/resamp/src/minfase.rs");
    assert_eq!(a, b, "nam/src/minfase.rs tem de ser a copia exata de plugins/resamp/src/minfase.rs");
}

#[test]
fn fidelidade_dos_cenarios() {
    // A (48 kHz nativo): a IR original sem reamostrar (Hib, bit a bit contra a convolucao direta: plugins/ir/tests/bitexact.rs): referencia, erro 0.
    // B/C: IR reamostrada no carregamento (sobe_ir) e tocada a 96/192 kHz. D: 192 kHz, desce -> IR a 48 kHz -> sobe (bloco 24 = 1 microquadro).
    // So o reamostrador (IR = impulso unitario): atraso de grupo por frequencia e magnitude.
    let fg = 192000.0;
    for q in [2u32, 0, 1] {
        let y = caminho_d(&[1.0], 4, q, 24);
        let at: Vec<String> = [100.0, 1000.0, 5000.0, 10000.0, 18000.0].iter().map(|&f| format!("{:.1}", atraso_grupo_us(&y, fg, f))).collect();
        let mag: Vec<String> = [100.0, 10000.0, 16000.0, 18000.0, 20000.0].iter().map(|&f| { let (a, b) = h_de(&y, fg, f); format!("{:+.3}", 10.0 * (a * a + b * b).log10()) }).collect();
        println!("REAMOSTRADOR D 192k q{q} sozinho: atraso de grupo 0,1/1/5/10/18 kHz {} us; magnitude 0,1/10/16/18/20 kHz {} dB; imagens acima de 24 kHz {:.1} dB",
            at.join("/"), mag.join("/"), imagens_db(&y, fg));
    }
    for (nome, ir) in irs() {
        for m in [2usize, 4] {
            let up = sobe_ir(&ir, m);
            let fg = 48000.0 * m as f64;
            let pico0 = ir.iter().enumerate().fold((0, 0.0f32), |a, (i, &v)| if v.abs() > a.1 { (i, v.abs()) } else { a }).0;
            let pico1 = up.iter().enumerate().fold((0, 0.0f32), |a, (i, &v)| if v.abs() > a.1 { (i, v.abs()) } else { a }).0;
            let ec = erro_complexo_db(&ir, &up, fg, 20000.0);
            let ec16 = erro_complexo_db(&ir, &up, fg, 16000.0);
            let et = erro_terco_db(&ir, &up, fg, 16000.0);
            let et20 = erro_terco_db(&ir, &up, fg, 20000.0);
            println!("FIDELIDADE {} {nome}: IR reamostrada no carregamento ({} -> {} taps): erro complexo 20 Hz-20 kHz {ec:.1} dB, ate 16 kHz {ec16:.1} dB; magnitude por 1/3 de oitava max {et:.3} dB ate 16 kHz, {et20:.3} dB ate 20 kHz; imagens acima de 24 kHz {:.1} dB (original: nenhuma); pico em {:.1} -> {:.1} us",
                if m == 2 { "B 96k" } else { "C 192k" }, ir.len(), up.len(), imagens_db(&up, fg), pico0 as f64 * 1e6 / 48000.0, pico1 as f64 * 1e6 / fg);
            assert!(ec16 < -40.0, "{nome} m {m}: erro complexo {ec16} dB ate 16 kHz");
            // H do corte do pre-eco: com 48 zeros na frente (1 ms) o interpolador nao perde nada antes do 1o tap; compara com a original deslocada igual
            let mut pad = vec![0.0f32; 48];
            pad.extend_from_slice(&ir);
            let upp = sobe_ir(&pad, m);
            println!("FIDELIDADE {} {nome} SEM CORTE do pre-eco (IR com 1 ms de zeros na frente, comparada com a original deslocada igual): erro complexo 20 Hz-20 kHz {:.1} dB, magnitude por 1/3 de oitava max {:.3} dB ate 16 kHz",
                if m == 2 { "B 96k" } else { "C 192k" }, erro_complexo_db(&pad, &upp, fg, 20000.0), erro_terco_db(&pad, &upp, fg, 16000.0));
        }
        for q in [2u32, 0, 1] {
            let y = caminho_d(&ir, 4, q, 24);
            let et = erro_terco_db(&ir, &y, fg, 16000.0);
            let et20 = erro_terco_db(&ir, &y, fg, 20000.0);
            println!("FIDELIDADE D 192k q{q} {nome}: desce -> IR 48 kHz -> sobe, bloco 24: magnitude por 1/3 de oitava max {et:.3} dB ate 16 kHz, {et20:.3} dB ate 20 kHz; imagens acima de 24 kHz {:.1} dB; (atraso = o do reamostrador, linha REAMOSTRADOR)",
                imagens_db(&y, fg));
            if q == 2 {
                assert!(et < 0.5, "{nome} D q2: erro {et} dB ate 16 kHz");
            }
        }
    }
}
