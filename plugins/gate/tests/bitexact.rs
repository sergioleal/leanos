//! O plugin gate pela ABI e identico bit a bit ao `nam::fx::Gate` chamado direto (o estagio do rig).
//! cargo test --release --target x86_64-pc-windows-msvc
use lops::host::Module;
use lops::{HostApi, ABI_VERSION};
use nam::fx::Gate;
use plg_gate::GatePlugin;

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
static TABLE: lops::PluginTable = lops::table::<GatePlugin>();

/// Sinal deterministico: rajadas altas e trechos quase silenciosos (abre e fecha o gate), grave e agudo.
fn sinal(n: usize) -> Vec<f32> {
    let mut s: u32 = 12345;
    (0..n)
        .map(|i| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let ruido = ((s >> 8) as f32 / 8388608.0 - 1.0) * 0.001;
            let env = if (i / 6000) % 2 == 0 { 0.5 } else { 0.0 };
            let t = i as f32 / 48000.0;
            env * ((t * 2.0 * 3.14159 * 110.0).sin() + 0.3 * (t * 2.0 * 3.14159 * 3300.0).sin()) + ruido
        })
        .collect()
}

fn modulo() -> Module {
    unsafe { Module::from_table(&TABLE) }.expect("descritor valido")
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn confere(ps: [f32; 6]) {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    for (i, v) in ps.iter().enumerate() {
        p.set_param(i as u32, *v).unwrap();
    }
    let mut g = Gate::new(48000.0, ps[0], ps[1], ps[2], ps[3], ps[4], ps[5]);
    let x = sinal(48000);
    for blk in x.chunks(64) {
        let mut y = vec![0.0f32; blk.len()];
        p.process(blk, &mut y).unwrap();
        let mut r = blk.to_vec();
        g.process(&mut r);
        assert_eq!(bits(&y), bits(&r), "params {ps:?}");
    }
}

#[test]
fn descritor_igual_ao_catalogo_do_pluginboard() {
    let m = modulo();
    assert_eq!(m.desc.id, "com.leanos.gate");
    let esperado = [("open", -90.0, 0.0, -60.0), ("hyst", 0.0, 24.0, 6.0), ("attack", 0.1, 50.0, 1.0), ("hold", 0.0, 500.0, 50.0), ("release", 1.0, 1000.0, 100.0), ("floor", -90.0, 0.0, -80.0)];
    assert_eq!(m.desc.params.len(), esperado.len());
    for (d, e) in m.desc.params.iter().zip(esperado) {
        assert_eq!((d.name.as_str(), d.min, d.max, d.default), e);
    }
    assert_eq!((m.desc.block, m.desc.latency), (0, 0));
}

#[test]
fn identico_ao_estagio_do_rig_com_o_padrao() {
    confere([-60.0, 6.0, 1.0, 50.0, 100.0, -80.0]);
}

#[test]
fn identico_com_outros_parametros() {
    confere([-30.0, 3.0, 0.5, 10.0, 40.0, -60.0]);
    confere([-45.0, 12.0, 5.0, 200.0, 500.0, -90.0]);
}

#[test]
fn silencio_gera_silencio_e_sem_nan() {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    let mut y = vec![1.0f32; 64];
    p.process(&[0.0; 64], &mut y).unwrap();
    assert!(y.iter().all(|&v| v == 0.0));
    let x: Vec<f32> = (0..64).map(|i| if i % 2 == 0 { 1.0e6 } else { -1.0e6 }).collect();
    p.process(&x, &mut y).unwrap();
    assert!(y.iter().all(|v| v.is_finite()));
}

#[test]
fn reset_repetivel() {
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    let x = sinal(64 * 40);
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

#[test]
fn mudar_parametro_nao_zera_o_estado() {
    // Fecha o gate com silencio, muda o hold e confere que o ganho continua no piso (nao volta a 1 de repente).
    let mut p = modulo().instance(&HOST, 48000.0, 64).unwrap();
    for _ in 0..400 {
        p.process(&[0.0; 64], &mut [0.0; 64]).unwrap();
    }
    p.set_param(3, 20.0).unwrap();
    let x = [0.0001f32; 64];
    let mut y = [0.0f32; 64];
    p.process(&x, &mut y).unwrap();
    assert!(y[0] < 0.0001 * 0.01, "o gate reabriu ao mudar o parametro: {}", y[0]);
}
