//! Testes da convolucao por particoes (rodam no PC):
//!   cargo test --release --target x86_64-pc-windows-msvc
//!
//! O oraculo e a convolucao direta em f64 sobre o sinal inteiro.

use nam::{Convolver, Error, Ir, LongConvolver};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

fn noise(n: usize, seed: u64) -> Vec<f32> {
    let mut r = Lcg(seed);
    (0..n).map(|_| r.next()).collect()
}

/// IR sintetica: ruido com decaimento exponencial (parece um reverb/caixa).
fn decaying_ir(n: usize, seed: u64) -> Vec<f32> {
    let mut r = Lcg(seed);
    (0..n).map(|i| r.next() * (-(i as f32) * 6.0 / n as f32).exp()).collect()
}

fn direct(h: &[f32], x: &[f32]) -> Vec<f64> {
    (0..x.len())
        .map(|t| {
            let kmax = t.min(h.len() - 1);
            (0..=kmax).map(|k| h[k] as f64 * x[t - k] as f64).sum()
        })
        .collect()
}

fn run(ir: &[f32], x: &[f32], b: usize) -> Vec<f32> {
    let mut c = Convolver::new(ir, b);
    let mut y = vec![0.0f32; x.len()];
    c.process(x, &mut y);
    y
}

fn check(got: &[f32], want: &[f64], what: &str) {
    let peak = want.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1.0);
    let worst = got.iter().zip(want).fold(0.0f64, |m, (g, w)| m.max((*g as f64 - w).abs()));
    assert!(worst < 1e-4 * peak, "{what}: erro maximo {worst:e} (pico {peak:.3})");
}

#[test]
fn delta_ir_delays_the_input() {
    let x = noise(1024, 1);
    for d in [0usize, 1, 63, 64, 65, 200, 640] {
        let mut ir = vec![0.0f32; d + 1];
        ir[d] = 1.0;
        let y = run(&ir, &x, 64);
        for t in 0..x.len() {
            let want = if t >= d { x[t - d] } else { 0.0 };
            assert!((y[t] - want).abs() < 1e-5, "d={d} t={t}: {} contra {want}", y[t]);
        }
    }
}

#[test]
fn matches_direct_convolution_for_many_ir_lengths() {
    let x = noise(4096, 2);
    for len in [1usize, 2, 63, 64, 65, 127, 200, 1000, 5000] {
        let ir = decaying_ir(len, 10 + len as u64);
        check(&run(&ir, &x, 64), &direct(&ir, &x), &format!("IR de {len} amostras"));
    }
}

#[test]
fn long_ir_matches_direct_convolution() {
    let x = noise(2048, 3);
    let ir = decaying_ir(20000, 4);
    check(&run(&ir, &x, 64), &direct(&ir, &x), "IR de 20000 amostras");
}

#[test]
fn works_with_other_block_sizes() {
    let x = noise(2048, 5);
    let ir = decaying_ir(700, 6);
    let want = direct(&ir, &x);
    for b in [4usize, 8, 32, 128, 256, 512] {
        check(&run(&ir, &x, b), &want, &format!("bloco {b}"));
    }
}

#[test]
fn process_in_one_call_or_block_by_block_gives_the_same() {
    let x = noise(1024, 7);
    let ir = decaying_ir(300, 8);
    let whole = run(&ir, &x, 64);
    let mut c = Convolver::new(&ir, 64);
    let mut y = vec![0.0f32; 1024];
    for (i, o) in x.chunks(64).zip(y.chunks_mut(64)) {
        c.process_block(i, o);
    }
    assert_eq!(whole, y);
}

#[test]
fn reset_clears_the_signal_history() {
    let x = noise(512, 9);
    let ir = decaying_ir(400, 10);
    let mut c = Convolver::new(&ir, 64);
    let mut a = vec![0.0f32; 512];
    c.process(&x, &mut a);
    c.reset();
    let mut b = vec![0.0f32; 512];
    c.process(&x, &mut b);
    assert_eq!(a, b, "depois do reset o resultado tem de repetir");
    let mut c2 = vec![0.0f32; 512];
    let mut c3 = Convolver::new(&ir, 64);
    c3.process(&x, &mut c2);
    c3.process(&x, &mut c2); // segunda passada sem reset: ha memoria do sinal anterior
    assert_ne!(a, c2);
}

#[test]
fn silence_in_silence_out_and_zero_ir() {
    let silence = vec![0.0f32; 256];
    let y = run(&decaying_ir(300, 1), &silence, 64);
    assert!(y.iter().all(|&v| v == 0.0));
    let x = noise(256, 2);
    let y = run(&[0.0; 100], &x, 64);
    assert!(y.iter().all(|&v| v.abs() < 1e-9));
}

#[test]
fn reports_sizes() {
    let c = Convolver::new(&decaying_ir(2400, 1), 64);
    assert_eq!(c.partitions(), 38);
    assert_eq!(c.taps(), 2400);
    assert_eq!(c.block_size(), 64);
    assert!(c.memory_bytes() > 0);
}

fn encode_ir(rate: u32, samples: &[f32]) -> Vec<u8> {
    let mut o = b"NAMI".to_vec();
    o.extend(1u32.to_le_bytes());
    o.extend(rate.to_le_bytes());
    o.extend((samples.len() as u32).to_le_bytes());
    for s in samples {
        o.extend(s.to_le_bytes());
    }
    o
}

#[test]
fn ir_file_parses_and_rejects_bad_input() {
    let h = decaying_ir(100, 3);
    let bytes = encode_ir(48000, &h);
    let ir = Ir::parse(&bytes).expect("arquivo valido");
    assert_eq!(ir.sample_rate, 48000);
    assert_eq!(ir.samples, h);
    assert_eq!(Ir::parse(b"XXXX").err(), Some(Error::BadMagic));
    assert_eq!(Ir::parse(&bytes[..bytes.len() - 1]).err(), Some(Error::Truncated));
    let mut v2 = bytes.clone();
    v2[4] = 2;
    assert_eq!(Ir::parse(&v2).err(), Some(Error::Version(2)));
    let mut nan = bytes.clone();
    nan[16..20].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(matches!(Ir::parse(&nan), Err(Error::Invalid(_))));
    assert!(matches!(Ir::parse(&encode_ir(48000, &[])), Err(Error::Invalid(_))));
}

fn read_f32(p: &std::path::Path) -> Option<Vec<f32>> {
    let bytes = std::fs::read(p).ok()?;
    Some(bytes.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
}

/// IR de verdade: WAV -> `scripts/ir2nbi.py` -> `.nbi` -> `Ir::parse` -> `Convolver`, contra a
/// referencia numpy. Pulado se `models/ir` nao existir (a pasta fica fora do git).
#[test]
fn converted_wav_irs_match_numpy_reference() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../models/ir");
    let mut checked = 0;
    for name in ["cab", "room"] {
        let Ok(bytes) = std::fs::read(dir.join(format!("{name}.nbi"))) else { continue };
        let Some(x) = read_f32(&dir.join(format!("ref/{name}.in.f32"))) else { continue };
        let Some(want) = read_f32(&dir.join(format!("ref/{name}.out.f32"))) else { continue };
        let ir = Ir::parse(&bytes).expect("nbi valido");
        let got = run(&ir.samples, &x, 64);
        let peak = want.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1.0);
        let worst = got.iter().zip(&want).fold(0.0f32, |m, (g, w)| m.max((g - w).abs()));
        println!("{name}: {} amostras a {} Hz, erro max {worst:e} (pico {peak:.3})", ir.samples.len(), ir.sample_rate);
        assert!(worst < 1e-4 * peak, "{name}: erro maximo {worst}");
        checked += 1;
    }
    if checked == 0 {
        println!("(IRs reais ausentes em models/ir: teste pulado)");
    }
}

// ---- convolucao nao uniforme (LongConvolver) ---------------------------------------------

fn run_long(ir: &[f32], x: &[f32], b: usize) -> Vec<f32> {
    let mut c = LongConvolver::new(ir, b);
    let mut y = vec![0.0f32; x.len()];
    c.process(x, &mut y);
    y
}

#[test]
fn long_delta_ir_delays_the_input_across_every_stage_boundary() {
    // 1024 = fim da cabeca; 3072 = fim da etapa de 256; os vizinhos pegam os limites das particoes.
    let x = noise(8192 + 4096, 21);
    for d in [0usize, 1, 63, 64, 65, 255, 256, 1023, 1024, 1025, 1279, 1280, 3071, 3072, 3073, 4095, 4096, 5000, 8000] {
        let mut ir = vec![0.0f32; d + 1];
        ir[d] = 1.0;
        let y = run_long(&ir, &x, 64);
        for t in 0..x.len() {
            let want = if t >= d { x[t - d] } else { 0.0 };
            assert!((y[t] - want).abs() < 2e-5, "d={d} t={t}: {} contra {want}", y[t]);
        }
    }
}

#[test]
fn long_matches_direct_convolution_for_many_ir_lengths() {
    let x = noise(12288, 22);
    for len in [1usize, 100, 1024, 1025, 1500, 3071, 3072, 3073, 5000, 9000, 20000] {
        let ir = decaying_ir(len, 100 + len as u64);
        check(&run_long(&ir, &x, 64), &direct(&ir, &x), &format!("IR de {len} amostras"));
    }
}

#[test]
fn long_matches_the_uniform_convolver_on_a_two_second_room() {
    let x = noise(24576, 23);
    let ir = decaying_ir(96000, 24);
    let uniform = run(&ir, &x, 64);
    let long = run_long(&ir, &x, 64);
    let peak = uniform.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1.0);
    let worst = uniform.iter().zip(&long).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(worst < 2e-4 * peak, "erro maximo {worst:e} (pico {peak})");
}

#[test]
fn long_works_with_other_block_sizes() {
    let x = noise(16384, 25);
    let ir = decaying_ir(20000, 26);
    let want = direct(&ir, &x);
    for b in [32usize, 128] {
        check(&run_long(&ir, &x, b), &want, &format!("bloco {b}"));
    }
}

#[test]
fn long_process_in_one_call_or_block_by_block_gives_the_same() {
    let x = noise(8192, 27);
    let ir = decaying_ir(7000, 28);
    let whole = run_long(&ir, &x, 64);
    let mut c = LongConvolver::new(&ir, 64);
    let mut y = vec![0.0f32; x.len()];
    for (i, o) in x.chunks(64).zip(y.chunks_mut(64)) {
        c.process_block(i, o);
    }
    assert_eq!(whole, y);
}

#[test]
fn long_reset_clears_the_history_and_reports_sizes() {
    let x = noise(4096, 29);
    let ir = decaying_ir(9000, 30);
    let mut c = LongConvolver::new(&ir, 64);
    let mut a = vec![0.0f32; 4096];
    c.process(&x, &mut a);
    c.reset();
    let mut b = vec![0.0f32; 4096];
    c.process(&x, &mut b);
    assert_eq!(a, b, "depois do reset o resultado tem de repetir");
    assert_eq!(c.taps(), 9000);
    assert_eq!(c.block_size(), 64);
    assert!(c.partitions() < 9000_usize.div_ceil(64), "menos particoes que a convolucao uniforme");
    assert!(c.memory_bytes() > 0);
}
