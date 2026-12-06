//! O plugin NAM tem de dar EXATAMENTE a saida do motor chamado direto (PC):
//!   cargo test --release --target x86_64-pc-windows-msvc
//! Usa um modelo real de `models/nam/` (fora do git: o teste e pulado se nao existir).
use lops::host::{Error, Module};
use lops::{HostApi, ABI_VERSION};
use nam::{Model, Nam};
use plg_nam::NamPlugin;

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
static TABLE: lops::PluginTable = lops::table::<NamPlugin>();

fn model_bytes() -> Option<Vec<u8>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/nam");
    for name in ["jcm800.nbn", "mesa-drec.nbn"] {
        if let Ok(b) = std::fs::read(dir.join(name)) {
            return Some(b);
        }
    }
    None
}

fn guitar(n: usize) -> Vec<f32> {
    (0..n).map(|i| 0.4 * (i as f32 * 0.05).sin() + 0.1 * (i as f32 * 0.37).sin()).collect()
}

#[test]
fn descriptor_and_asset_errors() {
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    assert_eq!(m.desc.id, "com.leanos.nam");
    // sem FLAG_BLOCK_IS_ARG (S2 do rig, gestora 2026-12-06 09:24): o host aceita qualquer n <= max_block por chamada
    assert_eq!((m.desc.block, m.desc.block_is_arg, m.desc.latency), (0, false, 0), "bloco variavel ate o max_block");
    assert_eq!(m.desc.params[0].name, "size");
    assert_eq!((m.desc.assets[0].name.as_str(), m.desc.assets[0].ext.as_str()), ("model", "nbn"));
    for ok in [6u32, 12, 16, 24, 32, 48, 64, 128] {
        assert!(m.instance(&HOST, 48000.0, ok).is_ok(), "bloco {ok}");
    }
    for bad in [8u32, 20, 100] {
        assert!(matches!(m.instance(&HOST, 48000.0, bad), Err(Error::CreateFailed)), "bloco {bad}");
    }
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    assert_eq!(p.load_asset(0, b"isto nao e um modelo"), Err(Error::Asset(lops::AssetError::BadData as i32)));
    // sem modelo: silencio
    let x = guitar(64);
    let mut y = vec![1.0f32; 64];
    p.process(&x, &mut y).unwrap();
    assert!(y.iter().all(|v| *v == 0.0));
}

#[test]
fn plugin_output_is_bit_identical_to_the_engine_called_directly() {
    let Some(bytes) = model_bytes() else {
        eprintln!("(sem models/nam/*.nbn: teste pulado)");
        return;
    };
    let model = Model::parse(&bytes).unwrap();
    let mut direct = Nam::new(&model, 64);
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let mut p = m.instance(&HOST, model.sample_rate as f32, 64).unwrap();
    p.load_asset(0, &bytes).unwrap();

    let x = guitar(64 * 400);
    let (mut a, mut b) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    for (blk, chunk) in x.chunks_exact(64).enumerate() {
        direct.process(chunk, &mut a);
        p.process(chunk, &mut b).unwrap();
        assert_eq!(a.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), b.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "bloco {blk}");
    }
    // Lite (size 0): tambem identico ao motor com set_size(0)
    direct.set_size(0.0);
    direct.reset();
    p.set_param(0, 0.0).unwrap();
    p.reset();
    for chunk in x.chunks_exact(64).take(100) {
        direct.process(chunk, &mut a);
        p.process(chunk, &mut b).unwrap();
        assert_eq!(a, b);
    }
    // o plugin tem que dar um som (nao silencio) com o modelo carregado
    assert!(b.iter().any(|v| *v != 0.0));
}

/// Qualquer tamanho de bloco da a MESMA saida (e o motor e streaming): 6, 12, 16, 24, 32, 48 e 128 contra 64 (os blocos 6/12/24/48 sao os alinhados ao USB).
#[test]
fn output_is_identical_for_every_block_size() {
    let Some(bytes) = model_bytes() else {
        eprintln!("(sem models/nam/*.nbn: teste pulado)");
        return;
    };
    let model = Model::parse(&bytes).unwrap();
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let x = guitar(64 * 300);
    let run = |block: usize| -> Vec<f32> {
        let mut p = m.instance(&HOST, model.sample_rate as f32, block as u32).unwrap();
        p.load_asset(0, &bytes).unwrap();
        let mut out = vec![0.0f32; x.len()];
        for (i, o) in x.chunks_exact(block).zip(out.chunks_exact_mut(block)) {
            p.process(i, o).unwrap();
        }
        out
    };
    let ref64 = run(64);
    for block in [6usize, 12, 16, 24, 32, 48, 128] {
        let got = run(block);
        let bad = got.iter().zip(&ref64).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        assert_eq!(bad, 0, "bloco {block}: {bad} amostras diferentes do bloco 64");
    }
}

/// n VARIAVEL por chamada (1..=max_block, como o S2 do rig com `cadeia=pacote`) pelo host: saida bit a bit igual a do bloco 64.
#[test]
fn variable_n_per_call_is_bit_identical() {
    let Some(bytes) = model_bytes() else {
        eprintln!("(sem models/nam/*.nbn: teste pulado)");
        return;
    };
    let model = Model::parse(&bytes).unwrap();
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    let x = guitar(64 * 300);
    let mut r = m.instance(&HOST, model.sample_rate as f32, 64).unwrap();
    r.load_asset(0, &bytes).unwrap();
    let mut want = vec![0.0f32; x.len()];
    for (i, o) in x.chunks_exact(64).zip(want.chunks_exact_mut(64)) {
        r.process(i, o).unwrap();
    }
    for max in [6usize, 12, 24, 48] {
        let mut p = m.instance(&HOST, model.sample_rate as f32, max as u32).unwrap();
        p.load_asset(0, &bytes).unwrap();
        let mut out = vec![0.0f32; x.len()];
        let (mut k, mut s) = (0usize, 1usize);
        while k < x.len() {
            let n = (s % max + 1).min(x.len() - k);
            p.process(&x[k..k + n], &mut out[k..k + n]).unwrap();
            k += n;
            s = s.wrapping_mul(7).wrapping_add(3);
        }
        let bad = out.iter().zip(&want).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        assert_eq!(bad, 0, "max_block {max} com n variavel: {bad} amostras diferentes do bloco 64");
        assert!(p.process(&x[..max + 1], &mut out[..max + 1]).is_err(), "n > max_block tem de ser recusado");
    }
}

/// Blocos aceitos: os alinhados ao USB (6, 12, 24, 48) e os de sempre; um bloco fora da lista (7) e recusado na criacao.
#[test]
fn accepts_usb_aligned_blocks_and_refuses_others() {
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    for block in [6u32, 12, 16, 24, 32, 48, 64, 128] {
        assert!(m.instance(&HOST, 48000.0, block).is_ok(), "bloco {block} deveria ser aceito");
    }
    for block in [1u32, 5, 7, 13, 20, 96] {
        assert!(m.instance(&HOST, 48000.0, block).is_err(), "bloco {block} deveria ser recusado");
    }
}

/// A recusa de modelo com taxa diferente da do host continua valendo em qualquer bloco (o NAM e treinado a taxa fixa).
#[test]
fn model_with_other_sample_rate_is_still_refused() {
    let Some(mut bytes) = model_bytes() else {
        eprintln!("(sem models/nam/*.nbn: teste pulado)");
        return;
    };
    let model = Model::parse(&bytes).unwrap();
    let m = unsafe { Module::from_table(&TABLE) }.unwrap();
    for block in [6u32, 24, 48, 64] {
        let mut p = m.instance(&HOST, model.sample_rate as f32, block).unwrap();
        assert!(p.load_asset(0, &bytes).is_ok(), "bloco {block}: o modelo da taxa certa carrega");
    }
    // taxa do modelo trocada (u32 no deslocamento 8 do .nbn) para o dobro: o host a 48 kHz recusa
    let dobro = (model.sample_rate * 2).to_le_bytes();
    bytes[8..12].copy_from_slice(&dobro);
    for block in [6u32, 12, 24, 48, 64] {
        let mut p = m.instance(&HOST, model.sample_rate as f32, block).unwrap();
        assert_eq!(p.load_asset(0, &bytes), Err(Error::Asset(lops::AssetError::BadData as i32)), "bloco {block}");
    }
}
