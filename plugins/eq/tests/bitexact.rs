//! O plugin eq pela ABI e identico bit a bit ao `nam::fx::Eq` de uma banda chamado direto (o estagio do rig).
//! cargo test --release --target x86_64-pc-windows-msvc
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};
use nam::fx::{Band, BandKind, Eq};
use plg_eq::EqPlugin;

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
static TABLE: lops::PluginTable = lops::table::<EqPlugin>();

const TIPOS: [BandKind; 5] = [BandKind::HighPass, BandKind::LowPass, BandKind::LowShelf, BandKind::HighShelf, BandKind::Peak];

/// Sinal deterministico: ruido branco com duas senoides (grave e aguda).
fn sinal(n: usize) -> Vec<f32> {
    let mut s: u32 = 12345;
    (0..n)
        .map(|i| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let ruido = ((s >> 8) as f32 / 8388608.0 - 1.0) * 0.1;
            let t = i as f32 / 48000.0;
            0.4 * (t * 2.0 * 3.14159 * 110.0).sin() + 0.2 * (t * 2.0 * 3.14159 * 3300.0).sin() + ruido
        })
        .collect()
}

fn modulo() -> Module {
    unsafe { Module::from_table(&TABLE) }.expect("descritor valido")
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn confere(kind: usize, freq: f32, gain: f32, q: f32) {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    for (i, v) in [kind as f32, freq, gain, q].iter().enumerate() {
        p.set_param(i as u32, *v).unwrap();
    }
    let mut e = Eq::new(48000.0, &[Band { kind: TIPOS[kind], freq, gain_db: gain, q }]);
    let x = sinal(48000);
    for blk in x.chunks(64) {
        let mut y = vec![0.0f32; blk.len()];
        p.process(blk, &mut y).unwrap();
        let mut r = blk.to_vec();
        e.process(&mut r);
        assert_eq!(bits(&y), bits(&r), "kind {kind} {freq} Hz {gain} dB Q {q}");
    }
}

#[test]
fn descritor_igual_ao_catalogo_do_pluginboard() {
    let m = modulo();
    assert_eq!(m.desc.id, "com.leanos.eq");
    let esperado = [("kind", 0.0, 4.0, 4.0), ("freq", 10.0, 20000.0, 1000.0), ("gain", -24.0, 24.0, 0.0), ("q", 0.1, 20.0, 0.707)];
    assert_eq!(m.desc.params.len(), esperado.len());
    for (d, e) in m.desc.params.iter().zip(esperado) {
        assert_eq!((d.name.as_str(), d.min, d.max, d.default), e);
    }
    assert!(m.desc.params[0].stepped);
    assert_eq!((m.desc.block, m.desc.latency), (0, 0));
}

#[test]
fn identico_ao_estagio_do_rig_nos_cinco_tipos() {
    for k in 0..5 {
        confere(k, 800.0, 6.0, 1.0);
        confere(k, 80.0, -9.0, 0.707);
        confere(k, 5000.0, 12.0, 4.0);
    }
}

#[test]
fn padrao_e_peak_plano() {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    let x = sinal(64);
    let mut y = vec![0.0f32; 64];
    p.process(&x, &mut y).unwrap();
    for (a, b) in x.iter().zip(&y) {
        assert!((a - b).abs() < 1e-5);
    }
}

#[test]
fn silencio_gera_silencio_e_sem_nan_nos_limites() {
    let m = modulo();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    let mut y = vec![1.0f32; 64];
    p.process(&[0.0; 64], &mut y).unwrap();
    assert!(y.iter().all(|&v| v == 0.0));
    let x: Vec<f32> = (0..64).map(|i| if i % 2 == 0 { 1.0 } else { -1.0 }).collect();
    for (i, d) in m.desc.params.iter().enumerate() {
        for v in [d.min, d.default, d.max] {
            p.set_param(i as u32, v).unwrap();
            for _ in 0..50 {
                p.process(&x, &mut y).unwrap();
            }
            assert!(y.iter().all(|v| v.is_finite()), "{} = {}", d.name, v);
        }
    }
}

#[test]
fn reset_repetivel() {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    p.set_param(0, 1.0).unwrap();
    let x = sinal(64 * 20);
    let mut rodada = |p: &mut lops::host::Instance| {
        let mut out = Vec::new();
        for blk in x.chunks(64) {
            let mut y = vec![0.0f32; 64];
            p.process(blk, &mut y).unwrap();
            out.extend(y);
        }
        out
    };
    p.reset();
    let a = rodada(&mut p);
    p.reset();
    let b = rodada(&mut p);
    assert_eq!(a, b);
}
