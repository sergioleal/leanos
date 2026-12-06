//! Testes de contrato pela ABI (PC): cargo test --release --target x86_64-pc-windows-msvc
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};
use plg_resamp::ResampPlugin;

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
static TABLE: lops::PluginTable = lops::table::<ResampPlugin>();

fn modulo() -> Module {
    unsafe { Module::from_table(&TABLE) }.expect("descritor valido")
}

#[test]
fn descritor() {
    let m = modulo();
    assert_eq!(m.desc.id, "com.leanos.resamp");
    assert!(!m.desc.license.is_empty(), "a licenca e obrigatoria");
}

#[test]
fn silencio_gera_silencio_e_sem_nan() {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    let z = vec![0.0f32; 64];
    let mut y = vec![1.0f32; 64];
    p.process(&z, &mut y).unwrap();
    assert!(y.iter().all(|&v| v == 0.0));
    let x: Vec<f32> = (0..64).map(|i| if i % 2 == 0 { 1.0e6 } else { -1.0e6 }).collect();
    p.process(&x, &mut y).unwrap();
    assert!(y.iter().all(|v| v.is_finite()), "sem NaN/inf com entrada extrema");
}

#[test]
fn parametros_nos_limites() {
    let m = modulo();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    let x = vec![0.1f32; 64];
    let mut y = vec![0.0f32; 64];
    for (i, d) in m.desc.params.iter().enumerate() {
        for v in [d.min, d.default, d.max] {
            p.set_param(i as u32, v).unwrap();
            p.process(&x, &mut y).unwrap();
            assert!(y.iter().all(|v| v.is_finite()), "parametro {} em {}", d.name, v);
        }
    }
}

#[test]
fn reset_repetivel() {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    let x: Vec<f32> = (0..64).map(|i| (i as f32 * 0.1).sin()).collect();
    let (mut a, mut b) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    p.reset();
    p.process(&x, &mut a).unwrap();
    p.reset();
    p.process(&x, &mut b).unwrap();
    assert_eq!(a, b, "reset deve tornar a saida repetivel");
}

/// ABI v2: a latencia declarada acompanha ratio, quality e bypass (ida e volta em amostras da taxa alta).
#[test]
fn latencia_declarada_segue_ratio_quality_e_bypass() {
    let mut p = modulo().instance(&HOST, 192000.0, 24).unwrap();
    let mut lat = |p: &mut lops::host::Instance, ratio: f32, q: f32, bypass: f32| {
        p.set_param(0, bypass).unwrap();
        p.set_param(1, ratio).unwrap();
        p.set_param(2, q).unwrap();
        p.latency()
    };
    // fase linear: N - 1; fase minima (q2): ~2 x atraso de grupo em DC (17 e 7 amostras)
    assert_eq!(lat(&mut p, 4.0, 1.0, 0.0), 276);
    assert_eq!(lat(&mut p, 4.0, 0.0, 0.0), 88);
    assert_eq!(lat(&mut p, 2.0, 1.0, 0.0), 138);
    assert_eq!(lat(&mut p, 2.0, 0.0, 0.0), 44);
    assert_eq!(lat(&mut p, 4.0, 2.0, 0.0), 17);
    assert_eq!(lat(&mut p, 2.0, 2.0, 0.0), 7);
    assert_eq!(lat(&mut p, 4.0, 1.0, 1.0), 0, "bypass nao tem latencia");
    // em microssegundos a 192 kHz / 96 kHz: q2 < 499 us
    assert!(17.0 / 192000.0 * 1e6 < 499.0 && 7.0 / 96000.0 * 1e6 < 499.0);
}
