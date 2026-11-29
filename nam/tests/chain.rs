//! Testes da cadeia de efeitos (rodam no PC):
//!   cargo test --release --target x86_64-pc-windows-msvc

use nam::format::{Layer, Model, SubSpec};
use nam::fx::{db_to_lin, Band, BandKind, Eq, Gain, Gate};
use nam::{Chain, Nam};

const FS: f32 = 48000.0;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

fn sine(freq: f32, n: usize, amp: f32) -> Vec<f32> {
    (0..n).map(|i| amp * (2.0 * std::f32::consts::PI * freq * i as f32 / FS).sin()).collect()
}

/// Amplitude em regime (metade final do sinal), via RMS * sqrt(2).
fn amplitude(x: &[f32]) -> f32 {
    let t = &x[x.len() / 2..];
    ((t.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / t.len() as f64).sqrt() * 2f64.sqrt()) as f32
}

/// Ganho do EQ numa frequencia (amplitude de saida / de entrada, em regime).
fn eq_gain(bands: &[Band], freq: f32) -> f32 {
    let mut eq = Eq::new(FS, bands);
    let mut x = sine(freq, 9600, 0.5);
    eq.process(&mut x);
    amplitude(&x) / 0.5
}

fn close(a: f32, b: f32, tol: f32, what: &str) {
    assert!((a - b).abs() <= tol * b.abs().max(1e-3), "{what}: {a} contra {b}");
}

#[test]
fn db_to_lin_is_accurate() {
    close(db_to_lin(0.0), 1.0, 1e-6, "0 dB");
    close(db_to_lin(20.0), 10.0, 1e-5, "+20 dB");
    close(db_to_lin(-20.0), 0.1, 1e-5, "-20 dB");
    close(db_to_lin(6.0206), 2.0, 1e-4, "+6 dB");
    close(db_to_lin(-60.0), 0.001, 1e-5, "-60 dB");
    close(db_to_lin(-120.0), 1e-6, 1e-4, "-120 dB");
}

#[test]
fn peaking_band_hits_its_gain_at_the_center_and_leaves_far_away_alone() {
    let b = [Band { kind: BandKind::Peak, freq: 1000.0, gain_db: 6.0, q: 1.0 }];
    close(eq_gain(&b, 1000.0), db_to_lin(6.0), 0.02, "centro +6 dB");
    close(eq_gain(&b, 60.0), 1.0, 0.03, "longe, abaixo");
    close(eq_gain(&b, 15000.0), 1.0, 0.05, "longe, acima");
    let cut = [Band { kind: BandKind::Peak, freq: 800.0, gain_db: -9.0, q: 2.0 }];
    close(eq_gain(&cut, 800.0), db_to_lin(-9.0), 0.02, "centro -9 dB");
}

#[test]
fn high_pass_and_low_pass_filters() {
    let hp = [Band { kind: BandKind::HighPass, freq: 100.0, gain_db: 0.0, q: 0.707 }];
    assert!(eq_gain(&hp, 20.0) < 0.06, "20 Hz tem de cair mais de 24 dB: {}", eq_gain(&hp, 20.0));
    close(eq_gain(&hp, 100.0), 0.707, 0.03, "no corte: -3 dB");
    close(eq_gain(&hp, 2000.0), 1.0, 0.01, "banda de passagem");
    let lp = [Band { kind: BandKind::LowPass, freq: 5000.0, gain_db: 0.0, q: 0.707 }];
    assert!(eq_gain(&lp, 18000.0) < 0.15, "18 kHz tem de cair: {}", eq_gain(&lp, 18000.0));
    close(eq_gain(&lp, 5000.0), 0.707, 0.03, "no corte: -3 dB");
    close(eq_gain(&lp, 300.0), 1.0, 0.01, "banda de passagem");
}

#[test]
fn shelves_reach_their_gain_far_from_the_corner() {
    let ls = [Band { kind: BandKind::LowShelf, freq: 200.0, gain_db: 6.0, q: 0.707 }];
    close(eq_gain(&ls, 25.0), db_to_lin(6.0), 0.05, "prateleira grave +6 dB, longe");
    close(eq_gain(&ls, 6000.0), 1.0, 0.03, "prateleira grave, agudos intactos");
    let hs = [Band { kind: BandKind::HighShelf, freq: 4000.0, gain_db: -6.0, q: 0.707 }];
    close(eq_gain(&hs, 16000.0), db_to_lin(-6.0), 0.06, "prateleira agudo -6 dB, longe");
    close(eq_gain(&hs, 150.0), 1.0, 0.03, "prateleira agudo, graves intactos");
}

#[test]
fn flat_eq_changes_nothing() {
    let mut eq = Eq::flat();
    let mut x = sine(440.0, 256, 0.4);
    let orig = x.clone();
    eq.process(&mut x);
    assert_eq!(x, orig);
    assert!(eq.is_empty());
}

#[test]
fn gate_passes_loud_signal_and_closes_on_quiet_noise() {
    let mut g = Gate::new(FS, -50.0, 6.0, 1.0, 20.0, 50.0, -80.0);
    // 0,5 s de seno alto: passa quase intacto.
    let mut loud = sine(220.0, 24000, 0.5);
    let orig = loud.clone();
    g.process(&mut loud);
    let tail = &loud[12000..];
    let want = &orig[12000..];
    let worst = tail.iter().zip(want).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(worst < 0.01, "gate aberto altera o sinal: {worst}");
    assert!(g.gain() > 0.99);
    // 0,5 s de ruido a -80 dB (bem abaixo do limiar de -50 dB): fecha.
    let mut r = Lcg(5);
    let mut quiet: Vec<f32> = (0..24000).map(|_| r.next() * 1e-4).collect();
    let before = amplitude(&quiet);
    g.process(&mut quiet);
    let after = amplitude(&quiet);
    assert!(after < before * 0.02, "gate nao fechou: {before} -> {after}");
    assert!(g.gain() < 0.05);
    // Volta a abrir com um novo sinal alto.
    let mut again = sine(220.0, 4800, 0.5);
    g.process(&mut again);
    assert!(g.gain() > 0.9, "gate nao reabriu: {}", g.gain());
}

#[test]
fn gain_ramps_without_clicks() {
    let mut g = Gain::new(FS, 0.0, 10.0);
    g.set_db(-6.0206);
    let mut x = vec![1.0f32; 9600];
    g.process(&mut x);
    close(x[0], 1.0, 0.01, "comeca em 1");
    close(*x.last().unwrap(), 0.5, 0.01, "termina em -6 dB");
    let max_step = x.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    assert!(max_step < 0.01, "salto de {max_step} entre amostras (clique)");
}

// ---- cadeia completa --------------------------------------------------------------------

fn synthetic_model(seed: u64) -> Model {
    let ks = [3usize, 3, 3, 2];
    let ds = [1usize, 2, 5, 11];
    let mut s = SubSpec {
        max_value: 1.0,
        channels: 4,
        bottleneck: 4,
        layers: ks.iter().zip(&ds).map(|(&kernel, &dilation)| Layer { kernel, dilation }).collect(),
        head_kernel: 5,
        head_bias: true,
        negative_slope: 0.01,
        weights: Vec::new(),
    };
    let mut r = Lcg(seed);
    let n = s.expected_weights();
    s.weights = (0..n).map(|_| 0.3 * r.next()).collect();
    *s.weights.last_mut().unwrap() = 0.8;
    Model { sample_rate: 48000, loudness: f32::NAN, input_level_dbu: f32::NAN, output_level_dbu: f32::NAN, subs: vec![s] }
}

fn guitar(n: usize, seed: u64) -> Vec<f32> {
    let mut r = Lcg(seed);
    (0..n).map(|i| 0.4 * (i as f32 * 0.05).sin() + 0.1 * r.next()).collect()
}

fn direct(h: &[f32], x: &[f32]) -> Vec<f64> {
    (0..x.len())
        .map(|t| (0..=t.min(h.len() - 1)).map(|k| h[k] as f64 * x[t - k] as f64).sum())
        .collect()
}

#[test]
fn straight_chain_equals_the_amp_alone() {
    let model = synthetic_model(1);
    let x = guitar(2048, 2);
    let mut alone = vec![0.0f32; x.len()];
    Nam::new(&model, 64).process(&x, &mut alone);
    let mut chain = Chain::new(48000, Nam::new(&model, 64));
    let mut y = vec![0.0f32; x.len()];
    chain.process(&x, &mut y);
    assert_eq!(y, alone, "cadeia reta (tudo plano, 0 dB) tem de ser identica ao NAM");
}

#[test]
fn chain_with_cab_ir_matches_direct_convolution_of_the_amp_output() {
    let model = synthetic_model(3);
    let x = guitar(2048, 4);
    let mut amp = vec![0.0f32; x.len()];
    Nam::new(&model, 64).process(&x, &mut amp);
    let mut r = Lcg(9);
    let ir: Vec<f32> = (0..500).map(|i| r.next() * (-(i as f32) / 80.0).exp()).collect();
    let want = direct(&ir, &amp);
    let mut chain = Chain::new(48000, Nam::new(&model, 64));
    chain.set_cab(Some(&ir));
    let mut y = vec![0.0f32; x.len()];
    chain.process(&x, &mut y);
    let peak = want.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1.0);
    let worst = y.iter().zip(&want).fold(0.0f64, |m, (a, b)| m.max((*a as f64 - b).abs()));
    assert!(worst < 1e-4 * peak, "erro maximo {worst:e} (pico {peak})");
}

#[test]
fn chain_volume_and_room_mix_follow_their_settings() {
    let model = synthetic_model(5);
    let x = guitar(4096, 6);
    let mut base = Chain::new(48000, Nam::new(&model, 64));
    let mut a = vec![0.0f32; x.len()];
    base.process(&x, &mut a);

    // Volume -6 dB: depois da rampa a saida cai pela metade.
    let mut vol = Chain::new(48000, Nam::new(&model, 64));
    vol.set_volume_db(-6.0206);
    let mut b = vec![0.0f32; x.len()];
    vol.process(&x, &mut b);
    let ratio = amplitude(&b) / amplitude(&a);
    close(ratio, 0.5, 0.02, "volume -6 dB");

    // Sala com IR "delta" normalizada = copia do seco: saida = seco * (1 + mix).
    let mut room = Chain::new(48000, Nam::new(&model, 64));
    room.set_room(Some(&[0.25]), -6.0206);
    let mut c = vec![0.0f32; x.len()];
    room.process(&x, &mut c);
    let ratio = amplitude(&c) / amplitude(&a);
    close(ratio, 1.5, 0.02, "sala em paralelo (1 + 0,5)");
}

#[test]
fn full_chain_runs_and_is_repeatable_after_reset() {
    let model = synthetic_model(7);
    let x = guitar(2048, 8);
    let mut r = Lcg(2);
    let cab: Vec<f32> = (0..1000).map(|i| r.next() * (-(i as f32) / 150.0).exp()).collect();
    let room: Vec<f32> = (0..9000).map(|i| r.next() * (-(i as f32) / 2000.0).exp()).collect();
    let mut chain = Chain::new(48000, Nam::new(&model, 64));
    chain.set_input_gain_db(3.0);
    chain.set_gate(Some(Gate::new(FS, -60.0, 6.0, 1.0, 20.0, 50.0, -80.0)));
    chain.set_cab(Some(&cab));
    chain.set_eq(Eq::new(
        FS,
        &[
            Band { kind: BandKind::HighPass, freq: 80.0, gain_db: 0.0, q: 0.707 },
            Band { kind: BandKind::Peak, freq: 800.0, gain_db: 3.0, q: 1.0 },
            Band { kind: BandKind::HighShelf, freq: 5000.0, gain_db: -4.0, q: 0.707 },
        ],
    ));
    chain.set_room(Some(&room), -12.0);
    chain.set_volume_db(-3.0);
    assert!(chain.ir_memory_bytes() > 0);
    chain.reset(); // leva os ganhos aos alvos (sem rampa pendente)
    let mut a = vec![0.0f32; x.len()];
    chain.process(&x, &mut a);
    assert!(a.iter().all(|v| v.is_finite()));
    assert!(amplitude(&a) > 0.0);
    chain.reset();
    let mut b = vec![0.0f32; x.len()];
    chain.process(&x, &mut b);
    assert_eq!(a, b, "depois do reset a cadeia tem de repetir");
}
