//! Benchmark no PC (so indicativo: o numero que importa e o do Pi 500).
//!   cargo run --release --target x86_64-pc-windows-msvc --example bench -- ../models/nam/mesa.nbn
//!
//! Para cada submodelo e tamanho de bloco: tempo medio e pior caso por bloco, e o
//! uso em % do orcamento de tempo do bloco (N amostras / taxa de amostragem).

use nam::{Model, Nam};
use std::time::Instant;

fn main() {
    let path = std::env::args().nth(1).expect("uso: bench <modelo.nbn>");
    let model = Model::parse(&std::fs::read(&path).expect("ler .nbn")).expect("nbn invalido");
    let rate = model.sample_rate as f64;
    println!("{path}: {} submodelos, {} Hz", model.subs.len(), model.sample_rate);
    for (i, s) in model.subs.iter().enumerate() {
        println!(
            "  sub{i}: C={} B={} camadas={} pesos={} MACs/amostra={} campo receptivo={}",
            s.channels, s.bottleneck, s.layers.len(), s.weights.len(), s.macs_per_sample(), s.receptive_field()
        );
    }
    println!("\n sub  bloco  media(us)  pior(us)  orcamento(us)  media%  pior%   ns/amostra");
    for i in 0..model.subs.len() {
        for block in [64usize, 128, 256] {
            let mut nam = Nam::new(&model, block);
            nam.select(i);
            let x: Vec<f32> = (0..block).map(|k| 0.4 * (k as f32 * 0.05).sin()).collect();
            let mut y = vec![0.0f32; block];
            for _ in 0..200 {
                nam.process(&x, &mut y); // aquecimento
            }
            let n = 3000;
            let mut worst = 0.0f64;
            let mut total = 0.0f64;
            for _ in 0..n {
                let t = Instant::now();
                nam.process(&x, &mut y);
                let dt = t.elapsed().as_secs_f64();
                total += dt;
                worst = worst.max(dt);
            }
            std::hint::black_box(&y);
            let mean = total / n as f64;
            let budget = block as f64 / rate;
            println!(
                " {i:>3}  {block:>5}  {:>9.2}  {:>8.2}  {:>13.1}  {:>5.1}%  {:>5.1}%  {:>9.1}",
                mean * 1e6, worst * 1e6, budget * 1e6, 100.0 * mean / budget, 100.0 * worst / budget,
                mean * 1e9 / block as f64
            );
        }
    }
}
