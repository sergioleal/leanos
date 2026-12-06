//! Testes de audio do protótipo (PC): cargo test --release --target x86_64-pc-windows-msvc
use lops::Plugin;
use plg_resamp::ResampPlugin;

fn novo(ratio: f32, qualidade: f32) -> ResampPlugin {
    let mut p = ResampPlugin::new(48000.0, 64);
    p.set_param(1, ratio);
    p.set_param(2, qualidade);
    p
}

fn roda(p: &mut ResampPlugin, x: &[f32], bloco: usize) -> Vec<f32> {
    let mut y = vec![0.0f32; x.len()];
    for (a, b) in x.chunks(bloco).zip(y.chunks_mut(bloco)) {
        p.process(a, b);
    }
    y
}

fn seno(f: f64, fs: f64, n: usize) -> Vec<f32> {
    (0..n).map(|i| (2.0 * std::f64::consts::PI * f * i as f64 / fs).sin() as f32).collect()
}

/// amplitude RMS * sqrt(2) do trecho final (depois do transitório)
fn amplitude(y: &[f32]) -> f64 {
    let t = &y[y.len() / 2..];
    (t.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / t.len() as f64).sqrt() * std::f64::consts::SQRT_2
}

#[test]
fn atraso_do_impulso_confere_com_n_menos_1() {
    for (ratio, q) in [(2.0, 0.0), (2.0, 1.0), (4.0, 0.0), (4.0, 1.0)] {
        let mut p = novo(ratio, q);
        let mut x = vec![0.0f32; 4096];
        x[0] = 1.0;
        let y = roda(&mut p, &x, 64);
        let (pico, _) = y.iter().enumerate().fold((0, 0.0f32), |a, (i, v)| if v.abs() > a.1 { (i, v.abs()) } else { a });
        let esperado = p.atraso_amostras();
        // o alinhamento de fase do decimador soma 0 a (m-1) amostras
        assert!(pico >= esperado - 1 && pico <= esperado + ratio as usize, "ratio {ratio} q {q}: pico em {pico}, N-1 = {esperado}");
        println!("ratio {ratio} qualidade {q}: pico do impulso em {pico} amostras (N-1 = {esperado})");
    }
}

#[test]
fn ganho_dc_unitario_e_passagem() {
    for (ratio, q, fmax) in [(2.0, 1.0, 19000.0), (4.0, 1.0, 19000.0), (2.0, 0.0, 15000.0), (4.0, 0.0, 15000.0)] {
        let fs = 48000.0 * ratio as f64;
        let mut p = novo(ratio, q);
        for f in [100.0, 1000.0, 5000.0, 10000.0, fmax] {
            let y = roda(&mut p, &seno(f, fs, 20000), 64);
            let a = amplitude(&y);
            assert!((a - 1.0).abs() < 0.02, "ratio {ratio} q {q} f {f}: ganho {a}");
            p.reset();
        }
        let y = roda(&mut p, &vec![0.5f32; 20000], 64);
        assert!((y[19999] - 0.5).abs() < 5e-4, "DC: {}", y[19999]);
    }
}

#[test]
fn rejeicao_acima_de_24k() {
    // tom que, sem filtro, dobraria para dentro da banda na taxa baixa
    for (ratio, q, minimo_db) in [(2.0, 1.0, 85.0), (4.0, 1.0, 85.0), (2.0, 0.0, 55.0), (4.0, 0.0, 55.0)] {
        let fs = 48000.0 * ratio as f64;
        let mut p = novo(ratio, q);
        for f in [25000.0, 30000.0, 40000.0] {
            if f >= fs / 2.0 {
                continue;
            }
            let y = roda(&mut p, &seno(f, fs, 30000), 64);
            let a = amplitude(&y);
            let db = -20.0 * a.max(1e-12).log10();
            assert!(db >= minimo_db, "ratio {ratio} q {q} f {f}: rejeicao {db} dB < {minimo_db}");
            p.reset();
        }
    }
}

#[test]
fn bypass_e_bit_a_bit() {
    let mut p = novo(4.0, 1.0);
    p.set_param(0, 1.0);
    let x = seno(1000.0, 192000.0, 1000);
    let y = roda(&mut p, &x, 64);
    assert_eq!(x, y);
}

#[test]
fn independe_do_tamanho_do_bloco() {
    let x = seno(1234.0, 192000.0, 3000);
    let ref_ = roda(&mut novo(4.0, 1.0), &x, 3000);
    for b in [1usize, 5, 7, 16, 64, 100, 256] {
        let y = roda(&mut novo(4.0, 1.0), &x, b);
        assert_eq!(ref_, y, "bloco {b}");
    }
}

#[test]
fn ganho_na_taxa_baixa() {
    let mut p = novo(4.0, 1.0);
    p.set_param(3, 6.0);
    let y = roda(&mut p, &seno(1000.0, 192000.0, 20000), 64);
    let a = amplitude(&y);
    assert!((a - 1.995).abs() < 0.02, "6 dB deveria dar ~1,995: {a}");
}

// ---- qualidade 2: FIR de fase minima (90 dB, passa ate 20 kHz, rejeita a partir de 28 kHz) ----

#[test]
fn q2_latencia_de_ida_e_volta_abaixo_de_499_us() {
    for (ratio, max_us) in [(4.0f32, 130.0f64), (2.0, 130.0)] {
        let fs = 48000.0 * ratio as f64;
        let mut p = novo(ratio, 2.0);
        let mut x = vec![0.0f32; 4096];
        x[0] = 1.0;
        let y = roda(&mut p, &x, 64);
        // atraso efetivo: centroide de energia da resposta (fase nao linear: o pico nao diz tudo) e pico
        let e: f64 = y.iter().map(|v| (*v as f64).powi(2)).sum();
        let centroide = y.iter().enumerate().map(|(i, v)| i as f64 * (*v as f64).powi(2)).sum::<f64>() / e;
        let (pico, _) = y.iter().enumerate().fold((0, 0.0f32), |a, (i, v)| if v.abs() > a.1 { (i, v.abs()) } else { a });
        let us = |a: f64| a / fs * 1e6;
        println!("ratio {ratio} q2: pico em {pico} amostras ({:.1} us), centroide {centroide:.1} amostras ({:.1} us), nominal {} amostras ({:.1} us)", us(pico as f64), us(centroide), p.atraso_amostras(), us(p.atraso_amostras() as f64));
        assert!(us(centroide) < 499.0 && us(pico as f64) < 499.0 && us(p.atraso_amostras() as f64) < max_us, "ratio {ratio}: latencia acima do criterio");
    }
}

#[test]
fn q2_ganho_dc_passagem_e_rejeicao() {
    for ratio in [2.0f32, 4.0] {
        let fs = 48000.0 * ratio as f64;
        let mut p = novo(ratio, 2.0);
        for f in [100.0, 1000.0, 5000.0, 10000.0, 18000.0, 19500.0] {
            let y = roda(&mut p, &seno(f, fs, 20000), 64);
            let a = amplitude(&y);
            assert!((a - 1.0).abs() < 0.02, "ratio {ratio} f {f}: ganho {a}");
            p.reset();
        }
        let y = roda(&mut p, &vec![0.5f32; 20000], 64);
        assert!((y[19999] - 0.5).abs() < 5e-4, "DC: {}", y[19999]);
        p.reset();
        for f in [28000.0, 30000.0, 40000.0] {
            if f >= fs / 2.0 {
                continue;
            }
            let y = roda(&mut p, &seno(f, fs, 30000), 64);
            let db = -20.0 * amplitude(&y).max(1e-12).log10();
            println!("ratio {ratio} q2: rejeicao em {f} Hz = {db:.1} dB");
            assert!(db >= 85.0, "ratio {ratio} f {f}: rejeicao {db} dB");
            p.reset();
        }
    }
}

#[test]
fn q2_independe_do_tamanho_do_bloco() {
    let x = seno(1234.0, 192000.0, 3000);
    let ref_ = roda(&mut novo(4.0, 2.0), &x, 3000);
    for b in [1usize, 5, 7, 24, 64, 100] {
        assert_eq!(ref_, roda(&mut novo(4.0, 2.0), &x, b), "bloco {b}");
    }
}

#[test]
fn q2_troca_de_qualidade_em_voo_sem_nan() {
    let mut p = novo(4.0, 1.0);
    let x = seno(1000.0, 192000.0, 6000);
    for (i, c) in x.chunks(500).enumerate() {
        p.set_param(2, (i % 3) as f32);
        let mut y = vec![0.0f32; c.len()];
        p.process(c, &mut y);
        assert!(y.iter().all(|v| v.is_finite()));
    }
}
