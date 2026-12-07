//! O plugin IR tem de dar EXATAMENTE a saida do convolver chamado direto, como a `Chain` fazia (PC):
//!   cargo test --release --target x86_64-pc-windows-msvc
use lops::host::{Error, Module};
use lops::{HostApi, ABI_VERSION};
use nam::{Chain, Convolver, Ir, LongConvolver, Model, Nam};
use plg_ir::IrPlugin;

unsafe extern "C" fn h_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align(size, align).unwrap()) }
}
unsafe extern "C" fn h_free(p: *mut u8, size: usize, align: usize) {
    unsafe { std::alloc::dealloc(p, std::alloc::Layout::from_size_align(size, align).unwrap()) }
}
unsafe extern "C" fn h_log(_m: *const u8, _l: usize) {}
unsafe extern "C" fn h_up() -> u64 {
    0
}
static HOST: HostApi = HostApi { abi: ABI_VERSION, alloc: h_alloc, free: h_free, log: h_log, uptime_us: h_up };
static TABLE: lops::PluginTable = lops::table::<IrPlugin>();

/// Uma IR sintetica (decaimento exponencial com ruido) no formato `.nbi`.
fn nbi(n: usize, rate: u32) -> (Vec<u8>, Vec<f32>) {
    let mut s = 12345u64;
    let h: Vec<f32> = (0..n)
        .map(|i| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let r = ((s >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0;
            r * (-(i as f32) / (n as f32 / 6.0)).exp()
        })
        .collect();
    let mut b = b"NAMI".to_vec();
    for v in [1u32, rate, n as u32] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    for v in &h {
        b.extend_from_slice(&v.to_le_bytes());
    }
    (b, h)
}

fn guitar(n: usize) -> Vec<f32> {
    (0..n).map(|i| 0.4 * (i as f32 * 0.05).sin() + 0.1 * (i as f32 * 0.37).sin()).collect()
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn descriptor_and_errors() {
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    assert_eq!(m.desc.id, "com.leanos.ir");
    assert_eq!((m.desc.params[0].name.as_str(), m.desc.params[0].stepped), ("mode", true));
    assert_eq!(m.desc.params[1].name, "level");
    assert!(m.instance(&HOST, 48000.0, 32).is_ok(), "bloco escolhido na criacao");
    assert!(matches!(m.instance(&HOST, 48000.0, 100), Err(Error::CreateFailed)));
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    assert_eq!(p.load_asset(0, b"lixo"), Err(Error::Asset(lops::AssetError::BadData as i32)));
    let (bytes44, _) = nbi(100, 44100);
    assert_eq!(p.load_asset(0, &bytes44), Err(Error::Asset(lops::AssetError::BadData as i32)), "taxa diferente da do host");
    // sem IR: passa o sinal
    let x = guitar(64);
    let mut y = vec![0.0f32; 64];
    p.process(&x, &mut y).unwrap();
    assert_eq!(x, y);
}

#[test]
fn cab_mode_is_bit_identical_to_the_uniform_convolver() {
    let (bytes, h) = nbi(3960, 48000);
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    p.load_asset(0, &bytes).unwrap();
    let mut direct = Convolver::new(&h, 64);
    let x = guitar(64 * 300);
    let (mut a, mut b) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    for chunk in x.chunks_exact(64) {
        direct.process_block(chunk, &mut a);
        p.process(chunk, &mut b).unwrap();
        assert_eq!(bits(&a), bits(&b));
    }
    // level != 0 dB multiplica a saida
    p.reset();
    direct.reset();
    p.set_param(1, 6.0).unwrap();
    let g = nam::fx::db_to_lin(6.0);
    for chunk in x.chunks_exact(64).take(50) {
        direct.process_block(chunk, &mut a);
        p.process(chunk, &mut b).unwrap();
        let want: Vec<f32> = a.iter().map(|v| v * g).collect();
        assert_eq!(bits(&want), bits(&b));
    }
}

#[test]
fn room_mode_is_bit_identical_to_the_long_convolver_with_normalization() {
    let (bytes, h) = nbi(48000, 48000);
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    p.set_param(0, 1.0).unwrap();
    p.set_param(1, -9.0).unwrap();
    p.load_asset(0, &bytes).unwrap();
    // referencia: o que `Chain::set_room` fazia
    let e: f64 = h.iter().map(|&v| v as f64 * v as f64).sum();
    let s = (1.0 / nam::fx::sqrt(e)) as f32;
    let scaled: Vec<f32> = h.iter().map(|&v| v * s).collect();
    let mut direct = LongConvolver::new(&scaled, 64);
    let mix = nam::fx::db_to_lin(-9.0);
    let x = guitar(64 * 400);
    let (mut wet, mut b) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    for chunk in x.chunks_exact(64) {
        direct.process_block(chunk, &mut wet);
        p.process(chunk, &mut b).unwrap();
        let want: Vec<f32> = chunk.iter().zip(&wet).map(|(x, w)| *x + mix * w).collect();
        assert_eq!(bits(&want), bits(&b));
    }
}

#[test]
fn changing_mode_after_loading_rebuilds_the_convolver() {
    let (bytes, h) = nbi(2000, 48000);
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    p.load_asset(0, &bytes).unwrap();
    p.set_param(0, 1.0).unwrap(); // vira sala
    p.set_param(0, 0.0).unwrap(); // volta a caixa
    let mut direct = Convolver::new(&h, 64);
    let x = guitar(64 * 20);
    let (mut a, mut b) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    for chunk in x.chunks_exact(64) {
        direct.process_block(chunk, &mut a);
        p.process(chunk, &mut b).unwrap();
        assert_eq!(bits(&a), bits(&b));
    }
}

/// A cadeia inteira com os dois plugins (NAM sintetico direto + cab + sala) bate com a `Chain`.
#[test]
fn cab_then_room_plugins_match_the_native_chain() {
    // modelo sintetico minimo do crate de testes da cadeia
    use nam::format::{Layer, SubSpec};
    let ks = [3usize, 3, 3, 2];
    let ds = [1usize, 2, 5, 11];
    let mut sp = SubSpec {
        max_value: 1.0,
        channels: 4,
        bottleneck: 4,
        layers: ks.iter().zip(&ds).map(|(&kernel, &dilation)| Layer { kernel, dilation }).collect(),
        head_kernel: 5,
        head_bias: true,
        negative_slope: 0.01,
        weights: Vec::new(),
    };
    let mut st = 99u64;
    sp.weights = (0..sp.expected_weights())
        .map(|_| {
            st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            0.3 * (((st >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0)
        })
        .collect();
    *sp.weights.last_mut().unwrap() = 0.8;
    let model = Model { sample_rate: 48000, loudness: f32::NAN, input_level_dbu: f32::NAN, output_level_dbu: f32::NAN, subs: vec![sp] };

    let (cab_b, cab) = nbi(3960, 48000);
    let (room_b, room) = nbi(48000, 48000);
    let mut chain = Chain::new(48000, Nam::new(&model, 64));
    chain.set_cab(Some(&cab));
    chain.set_room(Some(&room), 0.0);
    chain.reset();

    let mut amp = Nam::new(&model, 64);
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let mut pcab = m.instance(&HOST, 48000.0, 64).unwrap();
    pcab.load_asset(0, &cab_b).unwrap();
    let mut proom = m.instance(&HOST, 48000.0, 64).unwrap();
    proom.set_param(0, 1.0).unwrap();
    proom.load_asset(0, &room_b).unwrap();

    let x = guitar(64 * 300);
    let (mut want, mut t1, mut t2, mut got) = (vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64]);
    for chunk in x.chunks_exact(64) {
        chain.process_block(chunk, &mut want);
        amp.process(chunk, &mut t1);
        pcab.process(&t1, &mut t2).unwrap();
        proom.process(&t2, &mut got).unwrap();
        assert_eq!(bits(&want), bits(&got));
    }
    let _ = Ir::parse(&cab_b).unwrap();
}

/// Com os arquivos reais (fora do git; pulado se faltar): modelo + caixa + sala de 2 s.
#[test]
fn real_files_chain_matches_native_chain() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let (Ok(mb), Ok(cb), Ok(rb)) = (std::fs::read(dir.join("nam/mesa.nbn")), std::fs::read(dir.join("ir/cab.nbi")), std::fs::read(dir.join("ir/room.nbi"))) else {
        eprintln!("(sem models/: teste pulado)");
        return;
    };
    let model = Model::parse(&mb).unwrap();
    let (cab, room) = (Ir::parse(&cb).unwrap(), Ir::parse(&rb).unwrap());
    let mut chain = Chain::new(48000, Nam::new(&model, 64));
    chain.set_cab(Some(&cab.samples));
    chain.set_room(Some(&room.samples), 0.0);
    chain.reset();
    let mut amp = Nam::new(&model, 64);
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let mut pcab = m.instance(&HOST, 48000.0, 64).unwrap();
    pcab.load_asset(0, &cb).unwrap();
    let mut proom = m.instance(&HOST, 48000.0, 64).unwrap();
    proom.set_param(0, 1.0).unwrap();
    proom.set_param(1, 0.0).unwrap();
    proom.load_asset(0, &rb).unwrap();
    // o mesmo sinal do teste no Pi
    let mut s = 12345u32;
    let x: Vec<f32> = (0..64 * 600)
        .map(|i| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            ((i % 109) as f32 / 54.5 - 1.0) * 0.3 + ((s >> 8) as f32 / 8_388_608.0 - 1.0) * 0.1
        })
        .collect();
    let (mut want, mut t1, mut t2, mut got) = (vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut bad = Vec::new();
    for (k, chunk) in x.chunks_exact(64).enumerate() {
        chain.process_block(chunk, &mut want);
        amp.process(chunk, &mut t1);
        pcab.process(&t1, &mut t2).unwrap();
        proom.process(&t2, &mut got).unwrap();
        if bits(&want) != bits(&got) {
            bad.push(k);
        }
    }
    assert!(bad.is_empty(), "{} blocos diferentes, o primeiro: {:?}", bad.len(), bad.first());
}

/// Convolucao direta em f64 (o oraculo).
fn direct(h: &[f32], x: &[f32]) -> Vec<f64> {
    (0..x.len()).map(|t| (0..=t.min(h.len() - 1)).map(|k| h[k] as f64 * x[t - k] as f64).sum()).collect()
}

/// Caixa e sala em blocos de 16, 32 e 128 batem com a convolucao direta (erro de arredondamento).
#[test]
fn small_blocks_match_direct_convolution() {
    let (bytes, h) = nbi(6000, 48000);
    let x = guitar(64 * 100);
    let want = direct(&h, &x);
    let peak = want.iter().fold(1.0f64, |m, v| m.max(v.abs()));
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    for block in [16usize, 32, 64, 128] {
        let mut p = m.instance(&HOST, 48000.0, block as u32).unwrap();
        p.load_asset(0, &bytes).unwrap();
        let mut out = vec![0.0f32; x.len()];
        for (i, o) in x.chunks_exact(block).zip(out.chunks_exact_mut(block)) {
            p.process(i, o).unwrap();
        }
        let worst = out.iter().zip(&want).fold(0.0f64, |m, (g, w)| m.max((*g as f64 - w).abs()));
        assert!(worst < 1e-4 * peak, "caixa, bloco {block}: erro {worst:e} (pico {peak})");
    }
    // sala (normalizada, somada ao seco), nivel 0 dB: seco + sala
    let e: f64 = h.iter().map(|&v| v as f64 * v as f64).sum();
    let s = (1.0 / nam::fx::sqrt(e)) as f32;
    let scaled: Vec<f32> = h.iter().map(|&v| v * s).collect();
    let wet = direct(&scaled, &x);
    for block in [16usize, 32, 128] {
        let mut p = m.instance(&HOST, 48000.0, block as u32).unwrap();
        p.set_param(0, 1.0).unwrap();
        p.load_asset(0, &bytes).unwrap();
        let mut out = vec![0.0f32; x.len()];
        for (i, o) in x.chunks_exact(block).zip(out.chunks_exact_mut(block)) {
            p.process(i, o).unwrap();
        }
        let worst = out.iter().zip(x.iter().zip(&wet)).fold(0.0f64, |m, (g, (xi, w))| m.max((*g as f64 - (*xi as f64 + w)).abs()));
        assert!(worst < 1e-4 * peak, "sala, bloco {block}: erro {worst:e}");
    }
}

/// Blocos alinhados ao USB (6/12/24/48, `Hib`): caixa e sala batem com a convolucao direta (latencia zero), tambem com n
/// VARIAVEL por chamada (1..=bloco, como o S2 do rig), e o resultado nao depende de como o sinal foi fatiado.
#[test]
fn usb_aligned_blocks_match_direct_convolution() {
    let (bytes, h) = nbi(6000, 48000);
    let x = guitar(48 * 150);
    let want = direct(&h, &x);
    let peak = want.iter().fold(1.0f64, |m, v| m.max(v.abs()));
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    for block in [6usize, 12, 24, 48] {
        let mut p = m.instance(&HOST, 48000.0, block as u32).unwrap();
        p.load_asset(0, &bytes).unwrap();
        let mut out = vec![0.0f32; x.len()];
        for (i, o) in x.chunks_exact(block).zip(out.chunks_exact_mut(block)) {
            p.process(i, o).unwrap();
        }
        let worst = out.iter().zip(&want).fold(0.0f64, |m, (g, w)| m.max((*g as f64 - w).abs()));
        assert!(worst < 1e-4 * peak, "caixa, bloco {block}: erro {worst:e} (pico {peak})");
        // latencia zero: o 1o impulso sai na 1a amostra
        let mut q = m.instance(&HOST, 48000.0, block as u32).unwrap();
        q.load_asset(0, &bytes).unwrap();
        let mut imp = vec![0.0f32; block];
        imp[0] = 1.0;
        let mut o = vec![0.0f32; block];
        q.process(&imp, &mut o).unwrap();
        assert!((o[0] - h[0]).abs() < 1e-6 && (o[1] - h[1]).abs() < 1e-6, "bloco {block}: latencia diferente de zero");
    }
    let e: f64 = h.iter().map(|&v| v as f64 * v as f64).sum();
    let s = (1.0 / nam::fx::sqrt(e)) as f32;
    let scaled: Vec<f32> = h.iter().map(|&v| v * s).collect();
    let wet = direct(&scaled, &x);
    for block in [6usize, 48] {
        let mut p = m.instance(&HOST, 48000.0, block as u32).unwrap();
        p.set_param(0, 1.0).unwrap();
        p.load_asset(0, &bytes).unwrap();
        let mut out = vec![0.0f32; x.len()];
        for (i, o) in x.chunks_exact(block).zip(out.chunks_exact_mut(block)) {
            p.process(i, o).unwrap();
        }
        let worst = out.iter().zip(x.iter().zip(&wet)).fold(0.0f64, |m, (g, (xi, w))| m.max((*g as f64 - (*xi as f64 + w)).abs()));
        assert!(worst < 1e-4 * peak, "sala, bloco {block}: erro {worst:e}");
    }
    // n variavel por chamada PELO HOST (sem FLAG_BLOCK_IS_ARG, gestora 2026-12-06 09:24; S2 do rig): mesmo resultado bit a bit
    for max in [6usize, 12, 24, 48] {
        let mut a = m.instance(&HOST, 48000.0, max as u32).unwrap();
        a.load_asset(0, &bytes).unwrap();
        let mut b = m.instance(&HOST, 48000.0, max as u32).unwrap();
        b.load_asset(0, &bytes).unwrap();
        let mut oa = vec![0.0f32; x.len()];
        let mut ob = vec![0.0f32; x.len()];
        for (i, o) in x.chunks_exact(max).zip(oa.chunks_exact_mut(max)) {
            a.process(i, o).unwrap();
        }
        let mut k = 0usize;
        let mut r = 1usize;
        while k < x.len() {
            let n = (r % max + 1).min(x.len() - k);
            b.process(&x[k..k + n], &mut ob[k..k + n]).unwrap();
            k += n;
            r = r.wrapping_mul(7).wrapping_add(3);
        }
        assert_eq!(bits(&oa), bits(&ob), "max_block {max}: n variavel por chamada muda a saida");
    }
}

/// `fase` (H2 do #0215): adianta o calendario das particoes da cauda do `Hib`, mas a saida e a MESMA convolucao (so a ordem das somas
/// em ponto flutuante muda): igual a fase 0 dentro de 1e-4 do pico, em bloco 6/12/24/48, inclusive depois do reset.
#[test]
fn fase_nao_muda_a_saida() {
    let (bytes, _) = nbi(1115, 48000);
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    assert_eq!(m.desc.params[2].name, "fase");
    for blk in [6usize, 12, 24, 48] {
        let x = guitar(blk * 2000);
        let mut saidas = Vec::new();
        for fase in [0.0f32, 5.0, 14.0, 64.0] {
            let mut p = m.instance(&HOST, 48000.0, blk as u32).unwrap();
            p.set_param(2, fase).unwrap();
            p.load_asset(0, &bytes).unwrap();
            let mut y = vec![0.0f32; x.len()];
            for (i, o) in x.chunks(blk).zip(y.chunks_mut(blk)) {
                p.process(i, o).unwrap();
            }
            saidas.push(y);
        }
        let pico = saidas[0].iter().fold(0f32, |a, v| a.max(v.abs()));
        for (k, y) in saidas.iter().enumerate().skip(1) {
            let d = y.iter().zip(&saidas[0]).fold(0f32, |a, (u, v)| a.max((u - v).abs()));
            assert!(d <= 1e-4 * pico, "bloco {blk}, fase #{k}: diferenca {d} (pico {pico})");
        }
    }
}

#[test]
fn ir_de_48k_reamostrada_no_carregamento() {
    // multitaxa B/C (docs/MULTITAXA.md §10): host a 96/192 kHz com a IR de 48 kHz = convolucao direta com nam::multitaxa::sobe_ir; 44,1 segue recusada
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let (bytes, h) = nbi(700, 48000);
    let x = guitar(4000);
    for (hz, b) in [(96000.0f32, 12u32), (192000.0, 24), (192000.0, 48)] {
        let mut p = m.instance(&HOST, hz, b).unwrap();
        p.load_asset(0, &bytes).unwrap();
        let up = nam::multitaxa::sobe_ir(&h, (hz as usize) / 48000);
        let esp = direct(&up, &x);
        let mut y = vec![0.0f32; x.len()];
        for (xi, yi) in x.chunks(b as usize).zip(y.chunks_mut(b as usize)) {
            p.process(xi, yi).unwrap();
        }
        let pico = esp.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        let err = y.iter().zip(&esp).fold(0.0f64, |a, (u, v)| a.max((*u as f64 - v).abs()));
        assert!(err <= 1e-4 * pico, "{hz} Hz bloco {b}: erro {err} (pico {pico})");
    }
    let mut p = m.instance(&HOST, 96000.0, 12).unwrap();
    let (b44, _) = nbi(100, 44100);
    assert!(p.load_asset(0, &b44).is_err(), "44,1 kHz num host de 96 kHz: recusada");
}
