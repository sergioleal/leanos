//! Testes do inferidor NAM (rodam no PC):
//!   cargo test --release --target x86_64-pc-windows-msvc
//!
//! 1. Invariancia de bloco: o resultado nao pode depender do tamanho do bloco.
//! 2. Oraculo ingenuo em f64 (sinal inteiro, sem streaming, pesos lidos na ordem do
//!    arquivo): confere o layout dos pesos e o historico.
//! 3. Parser rejeita arquivo ruim.
//! 4. Modelos reais (pasta models/nam, fora do git) contra a referencia numpy;
//!    pulados se os arquivos nao existirem.

use nam::format::{Layer, MAX_WIDTH};
use nam::{Error, Model, Nam, SubSpec};
use std::path::Path;

/// Gerador pseudo-aleatorio simples e deterministico.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

fn synthetic(c: usize, b: usize, ks: &[usize], ds: &[usize], hk: usize, head_bias: bool, seed: u64) -> SubSpec {
    let mut s = SubSpec {
        max_value: 1.0,
        channels: c,
        bottleneck: b,
        layers: ks.iter().zip(ds).map(|(&kernel, &dilation)| Layer { kernel, dilation }).collect(),
        head_kernel: hk,
        head_bias,
        negative_slope: 0.01,
        weights: Vec::new(),
    };
    let mut r = Lcg(seed);
    let n = s.expected_weights();
    s.weights = (0..n).map(|_| 0.3 * r.next()).collect();
    *s.weights.last_mut().unwrap() = 0.8; // head_scale
    s
}

fn model_of(subs: Vec<SubSpec>) -> Model {
    Model { sample_rate: 48000, loudness: f32::NAN, input_level_dbu: f32::NAN, output_level_dbu: f32::NAN, subs }
}

fn signal(n: usize, seed: u64) -> Vec<f32> {
    let mut r = Lcg(seed);
    (0..n).map(|i| 0.5 * (i as f32 * 0.07).sin() + 0.2 * r.next()).collect()
}

/// Oraculo: tudo em f64, sinal inteiro, indices explicitos com zeros fora do sinal.
fn oracle(s: &SubSpec, x: &[f32]) -> Vec<f64> {
    let (c, b, t_len) = (s.channels, s.bottleneck, x.len());
    let w: Vec<f64> = s.weights.iter().map(|&v| v as f64).collect();
    let mut pos = 0;
    let mut take = |n: usize| {
        let r = w[pos..pos + n].to_vec();
        pos += n;
        r
    };
    let slope = s.negative_slope as f64;
    let rech = take(c);
    // cur[canal][t]
    let mut cur: Vec<Vec<f64>> = (0..c).map(|ci| x.iter().map(|&v| rech[ci] * v as f64).collect()).collect();
    let mut head = vec![vec![0.0f64; t_len]; b];
    for l in &s.layers {
        let (k, d) = (l.kernel, l.dilation);
        let conv = take(b * c * k); // [i][j][tap]
        let bc = take(b);
        let wm = take(b);
        let w1 = take(c * b); // [c][b]
        let b1 = take(c);
        let mut next = cur.clone();
        for t in 0..t_len {
            let mut a = vec![0.0f64; b];
            for i in 0..b {
                let mut z = bc[i] + wm[i] * x[t] as f64;
                for j in 0..c {
                    for tap in 0..k {
                        // tap k-1 = amostra atual; tap 0 = a mais antiga.
                        let back = (k - 1 - tap) * d;
                        if t >= back {
                            z += conv[(i * c + j) * k + tap] * cur[j][t - back];
                        }
                    }
                }
                a[i] = if z > 0.0 { z } else { slope * z };
                head[i][t] += a[i];
            }
            for ci in 0..c {
                let mut r = b1[ci];
                for i in 0..b {
                    r += w1[ci * b + i] * a[i];
                }
                next[ci][t] += r;
            }
        }
        cur = next;
    }
    let hk = s.head_kernel;
    let hw = take(b * hk); // [j][tap]
    let hb = if s.head_bias { take(1)[0] } else { 0.0 };
    let scale = take(1)[0];
    assert_eq!(pos, w.len());
    (0..t_len)
        .map(|t| {
            let mut acc = hb;
            for j in 0..b {
                for tap in 0..hk {
                    let back = hk - 1 - tap;
                    if t >= back {
                        acc += hw[j * hk + tap] * head[j][t - back];
                    }
                }
            }
            acc * scale
        })
        .collect()
}

fn run(model: &Model, input: &[f32], block: usize, max_block: usize) -> Vec<f32> {
    let mut nam = Nam::new(model, max_block);
    let mut out = vec![0.0f32; input.len()];
    for (i, o) in input.chunks(block).zip(out.chunks_mut(block)) {
        nam.process(i, o);
    }
    out
}

#[test]
fn block_size_does_not_change_the_result() {
    let spec = synthetic(4, 3, &[3, 2, 3, 2], &[1, 2, 5, 11], 5, true, 7);
    let model = model_of(vec![spec]);
    let x = signal(3000, 1);
    let reference = run(&model, &x, 3000, 3000);
    for (block, max_block) in [(1, 1), (7, 64), (64, 64), (100, 128), (333, 256), (1000, 64)] {
        let y = run(&model, &x, block, max_block);
        assert_eq!(y, reference, "bloco {block}, max_block {max_block}");
    }
}

#[test]
fn matches_naive_f64_oracle() {
    for (c, b, ks, ds, hk, hb) in [
        (3usize, 3usize, vec![6usize, 6, 15], vec![1usize, 3, 7], 16usize, true),
        (4, 2, vec![2, 3], vec![1, 4], 1, false), // B != C, head de 1 tap, sem bias
        (1, 1, vec![1], vec![1], 1, true),
        (5, 5, vec![3, 3, 3, 3, 3], vec![1, 2, 4, 8, 16], 4, true),
    ] {
        let spec = synthetic(c, b, &ks, &ds, hk, hb, 11 + c as u64);
        let x = signal(2500, 5);
        let want = oracle(&spec, &x);
        let got = run(&model_of(vec![spec]), &x, 128, 128);
        let mut worst = 0.0f64;
        for (g, w) in got.iter().zip(&want) {
            worst = worst.max((*g as f64 - w).abs() / w.abs().max(1.0));
        }
        assert!(worst < 1e-4, "c={c} b={b} k={ks:?}: erro relativo maximo {worst}");
    }
}

#[test]
fn many_window_rebases_match_oracle() {
    // max_block 16 => janela de 128 linhas: 5000 amostras forcam dezenas de rebases.
    let spec = synthetic(4, 4, &[3, 3, 3, 2], &[1, 4, 16, 37], 8, true, 21);
    let x = signal(5000, 9);
    let want = oracle(&spec, &x);
    for (block, max_block) in [(16, 16), (5, 16), (13, 16), (1, 16), (16, 32)] {
        let got = run(&model_of(vec![spec.clone()]), &x, block, max_block);
        let mut worst = 0.0f64;
        for (g, w) in got.iter().zip(&want) {
            worst = worst.max((*g as f64 - w).abs() / w.abs().max(1.0));
        }
        assert!(worst < 1e-4, "bloco {block}, max_block {max_block}: erro relativo maximo {worst}");
    }
}

#[test]
fn history_survives_blocks_and_reset_clears_it() {
    let spec = synthetic(3, 3, &[4, 4], &[1, 9], 3, true, 3);
    let model = model_of(vec![spec]);
    let x = signal(400, 2);
    let mut nam = Nam::new(&model, 64);
    let mut a = vec![0.0; 400];
    nam.process(&x, &mut a);
    nam.reset();
    let mut b = vec![0.0; 400];
    nam.process(&x, &mut b);
    assert_eq!(a, b, "apos reset o resultado tem de repetir");
    // Sem reset, o mesmo sinal de novo nao da o mesmo resultado (ha memoria).
    let mut c = vec![0.0; 400];
    nam.process(&x, &mut c);
    assert_ne!(a, c);
}

#[test]
fn slimmable_selection_follows_nam_core_rule() {
    let mut lite = synthetic(2, 2, &[2], &[1], 1, true, 1);
    lite.max_value = 0.5;
    let full = synthetic(4, 4, &[2], &[1], 1, true, 2);
    let mut nam = Nam::new(&model_of(vec![lite, full]), 16);
    assert_eq!(nam.submodels(), 2);
    assert_eq!(nam.active(), 1, "comeca no maior");
    nam.set_size(0.0);
    assert_eq!(nam.active(), 0);
    nam.set_size(0.49);
    assert_eq!(nam.active(), 0);
    nam.set_size(0.5);
    assert_eq!(nam.active(), 1, "val < max_value: 0.5 nao e menor que 0.5");
    nam.set_size(2.0);
    assert_eq!(nam.active(), 1);
}

fn encode(model: &Model) -> Vec<u8> {
    let mut o = b"NAMB".to_vec();
    o.extend(1u32.to_le_bytes());
    o.extend(model.sample_rate.to_le_bytes());
    for v in [model.loudness, model.input_level_dbu, model.output_level_dbu] {
        o.extend(v.to_le_bytes());
    }
    o.extend((model.subs.len() as u32).to_le_bytes());
    for s in &model.subs {
        o.extend(s.max_value.to_le_bytes());
        for v in [s.channels, s.bottleneck, s.layers.len(), s.head_kernel, s.head_bias as usize] {
            o.extend((v as u32).to_le_bytes());
        }
        o.extend(s.negative_slope.to_le_bytes());
        for l in &s.layers {
            o.extend((l.kernel as u32).to_le_bytes());
            o.extend((l.dilation as u32).to_le_bytes());
        }
        o.extend((s.weights.len() as u32).to_le_bytes());
        for w in &s.weights {
            o.extend(w.to_le_bytes());
        }
    }
    o
}

#[test]
fn parser_roundtrip_and_rejects_bad_files() {
    let model = model_of(vec![synthetic(3, 3, &[3, 3], &[1, 2], 4, true, 9)]);
    let bytes = encode(&model);
    let back = Model::parse(&bytes).expect("arquivo valido");
    assert_eq!(back.subs[0].weights, model.subs[0].weights);
    assert_eq!(back.subs[0].receptive_field(), model.subs[0].receptive_field());

    assert_eq!(Model::parse(b"XXXX").unwrap_err(), Error::BadMagic);
    assert_eq!(Model::parse(&bytes[..bytes.len() - 3]).unwrap_err(), Error::Truncated);
    assert_eq!(Model::parse(&bytes[..2]).unwrap_err(), Error::Truncated);
    let mut v2 = bytes.clone();
    v2[4] = 2;
    assert_eq!(Model::parse(&v2).unwrap_err(), Error::Version(2));
    // Largura acima do limite.
    let mut wide = bytes.clone();
    let off = 4 + 4 + 4 + 12 + 4 + 4; // depois de max_value
    wide[off..off + 4].copy_from_slice(&((MAX_WIDTH as u32 + 1).to_le_bytes()));
    assert!(matches!(Model::parse(&wide), Err(Error::Invalid(_))));
}

#[test]
fn parser_rejects_oversized_and_nonfinite_models() {
    // kernel 4096 x dilatacao 2^20 x 4 canais: ~64 GiB de historico, deve falhar antes de alocar.
    let huge = synthetic(4, 4, &[4096], &[1 << 20], 4, true, 3);
    assert!(matches!(Model::parse(&encode(&model_of(vec![huge]))), Err(Error::Invalid(_))));
    // Peso NaN/inf.
    let mut m = model_of(vec![synthetic(3, 3, &[3, 3], &[1, 2], 4, true, 9)]);
    m.subs[0].weights[5] = f32::NAN;
    assert!(matches!(Model::parse(&encode(&m)), Err(Error::Invalid(_))));
    m.subs[0].weights[5] = f32::INFINITY;
    assert!(matches!(Model::parse(&encode(&m)), Err(Error::Invalid(_))));
}

fn read_f32(p: &Path) -> Option<Vec<f32>> {
    let b = std::fs::read(p).ok()?;
    Some(b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
}

#[test]
fn real_models_match_numpy_reference() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models/nam");
    // NAM_REQUIRE_REFS=1 (CI): referencia ausente ou incompleta falha em vez de ser pulada.
    let strict = std::env::var("NAM_REQUIRE_REFS").is_ok_and(|v| v == "1");
    let mut checked = 0;
    for name in ["mesa", "jcm800"] {
        let Ok(bytes) = std::fs::read(dir.join(format!("{name}.nbn"))) else {
            assert!(!strict, "modelo {name}.nbn ausente com NAM_REQUIRE_REFS=1");
            continue;
        };
        let Some(x) = read_f32(&dir.join(format!("ref/{name}.in.f32"))) else {
            assert!(!strict, "entrada de referencia de {name} ausente com NAM_REQUIRE_REFS=1");
            continue;
        };
        assert!(!x.is_empty() && x.iter().all(|v| v.is_finite()), "{name}: entrada vazia ou nao finita");
        let model = Model::parse(&bytes).expect("nbn valido");
        for i in 0..model.subs.len() {
            let Some(want) = read_f32(&dir.join(format!("ref/{name}.sub{i}.out.f32"))) else {
                assert!(!strict, "saida de referencia {name} sub{i} ausente com NAM_REQUIRE_REFS=1");
                continue;
            };
            assert_eq!(want.len(), x.len(), "{name} sub{i}: referencia com tamanho diferente da entrada");
            assert!(want.iter().all(|v| v.is_finite()), "{name} sub{i}: referencia nao finita");
            let mut nam = Nam::new(&model, 128);
            nam.select(i);
            let mut got = vec![0.0f32; x.len()];
            nam.process(&x, &mut got);
            let peak = want.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let worst = got.iter().zip(&want).fold(0.0f32, |m, (g, w)| m.max((g - w).abs()));
            println!("{name} sub{i}: erro max {worst:e} (pico {peak:.3})");
            assert!(worst < 1e-4 * peak.max(1.0), "{name} sub{i}: erro max {worst}");
            checked += 1;
        }
    }
    assert!(!strict || checked > 0, "NAM_REQUIRE_REFS=1 mas nenhuma referencia foi comparada");
    if checked == 0 {
        println!("(modelos reais ausentes em models/nam: teste pulado)");
    }
}
