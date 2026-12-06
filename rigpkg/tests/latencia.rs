//! O rig soma a latencia declarada de cada plugin da cadeia (ABI v2 `get_latency` por instancia; v1: campo do descritor) e plugins v1 continuam funcionando.
//!   cargo test --release --target x86_64-pc-windows-msvc --test latencia
use core::ffi::c_void;
use lops::host::{Instance, Module};
use lops::{HostApi, ParamDesc, PluginDescV1, PluginTableV1, ABI_V1, ABI_VERSION};
use rigpkg::chain_latency;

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

// ---- plugin v1 montado a mao (latencia estatica 11, ganho 1) ----
static V1_PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"gain", c"x", 0.0, 4.0, 1.0)];
static V1_DESC: PluginDescV1 = PluginDescV1 {
    abi: ABI_V1,
    version: 1,
    id: c"com.leanos.test.v1".as_ptr(),
    name: c"v1".as_ptr(),
    vendor: c"LeanOS".as_ptr(),
    license: c"MIT".as_ptr(),
    n_params: 1,
    params: V1_PARAMS.as_ptr(),
    n_assets: 0,
    assets: core::ptr::null(),
    block: 0,
    latency: 11,
    flags: 0,
};
unsafe extern "C" fn v1_create(_h: *const HostApi, _fs: f32, _mb: u32) -> *mut c_void {
    Box::into_raw(Box::new(1.0f32)) as *mut c_void
}
unsafe extern "C" fn v1_destroy(i: *mut c_void) {
    drop(unsafe { Box::from_raw(i as *mut f32) });
}
unsafe extern "C" fn v1_set(i: *mut c_void, _x: u32, v: f32) {
    unsafe { *(i as *mut f32) = v };
}
unsafe extern "C" fn v1_get(i: *mut c_void, _x: u32) -> f32 {
    unsafe { *(i as *mut f32) }
}
unsafe extern "C" fn v1_asset(_i: *mut c_void, _x: u32, _d: *const u8, _l: usize) -> i32 {
    1
}
unsafe extern "C" fn v1_reset(_i: *mut c_void) {}
unsafe extern "C" fn v1_process(i: *mut c_void, input: *const f32, output: *mut f32, n: u32) {
    let g = unsafe { *(i as *mut f32) };
    for k in 0..n as usize {
        unsafe { *output.add(k) = *input.add(k) * g };
    }
}
unsafe extern "C" fn v1_memory(_i: *mut c_void) -> usize {
    4
}
static TABLE_V1: PluginTableV1 = PluginTableV1 {
    abi: ABI_V1,
    desc: &V1_DESC,
    create: v1_create,
    destroy: v1_destroy,
    set_param: v1_set,
    get_param: v1_get,
    load_asset: v1_asset,
    reset: v1_reset,
    process: v1_process,
    memory: v1_memory,
};

// as tabelas precisam viver mais que os `Module`/`Instance` (o host guarda o ponteiro): estaticas, nunca temporarios
static T_RESAMP: lops::PluginTable = lops::table::<plg_resamp::ResampPlugin>();
static T_IRBUF: lops::PluginTable = lops::table::<plg_irbuf::IrBufPlugin>();
static T_GATE: lops::PluginTable = lops::table::<plg_gate::GatePlugin>();

fn modulo_v1() -> Module {
    unsafe { Module::from_table(&TABLE_V1 as *const PluginTableV1 as *const lops::PluginTable) }.unwrap()
}

fn nbi(samples: &[f32]) -> Vec<u8> {
    let mut v = b"NAMI".to_vec();
    v.extend(1u32.to_le_bytes());
    v.extend(48000u32.to_le_bytes());
    v.extend((samples.len() as u32).to_le_bytes());
    for s in samples {
        v.extend(s.to_le_bytes());
    }
    v
}

/// Latencia de uma instancia, na taxa do plugin: (amostras, taxa).
fn estagio(i: &Instance, hz: f32) -> (u32, f32) {
    (i.latency(), hz)
}

#[test]
fn soma_da_cadeia_mistura_v2_dinamica_e_v1_estatica_em_taxas_diferentes() {
    let resamp = unsafe { Module::from_table(&T_RESAMP) }.unwrap();
    let irbuf = unsafe { Module::from_table(&T_IRBUF) }.unwrap();
    let gate = unsafe { Module::from_table(&T_GATE) }.unwrap();
    let v1 = modulo_v1();

    // 1) resamp a 192 kHz com qualidade 2: 17 amostras a 192 kHz (88,5 us)
    let mut rs = resamp.instance(&HOST, 192000.0, 24).unwrap();
    rs.set_param(1, 4.0).unwrap();
    rs.set_param(2, 2.0).unwrap();
    // 2) IR com buffer interno a 48 kHz, bloco 6 (a 192 kHz o bloco de 24 amostras): 16 amostras (333,3 us)
    let mut ir = irbuf.instance(&HOST, 48000.0, 6).unwrap();
    ir.load_asset(0, &nbi(&[0.5, 0.25, 0.125])).unwrap();
    // 3) gate (v2 sem latencia propria): 0; 4) plugin v1: 11 amostras estaticas
    let g = gate.instance(&HOST, 48000.0, 6).unwrap();
    let v = v1.instance(&HOST, 48000.0, 6).unwrap();

    let etapas = [estagio(&rs, 192000.0), estagio(&ir, 48000.0), estagio(&g, 48000.0), estagio(&v, 48000.0)];
    assert_eq!(etapas, [(17, 192000.0), (16, 48000.0), (0, 48000.0), (11, 48000.0)]);
    let (amostras, us) = chain_latency(&etapas, 48000.0);
    // 17/192000 + 16/48000 + 11/48000 = 88,54 + 333,33 + 229,17 us = 651,04 us = 31,25 amostras a 48 kHz (arredonda para 32)
    assert!((us - 651.04).abs() < 0.05, "soma {us} us");
    assert_eq!(amostras, 32);
}

#[test]
fn a_soma_acompanha_a_mudanca_de_parametros_em_tempo_de_execucao() {
    let resamp = unsafe { Module::from_table(&T_RESAMP) }.unwrap();
    let mut rs = resamp.instance(&HOST, 192000.0, 24).unwrap();
    let somar = |rs: &Instance| chain_latency(&[(rs.latency(), 192000.0)], 192000.0);
    rs.set_param(1, 4.0).unwrap();
    rs.set_param(2, 1.0).unwrap();
    assert_eq!(somar(&rs).0, 276, "q1: 1437,5 us");
    rs.set_param(2, 2.0).unwrap();
    assert_eq!(somar(&rs).0, 17, "q2: 88,5 us");
    rs.set_param(2, 0.0).unwrap();
    assert_eq!(somar(&rs).0, 88, "q0: 458,3 us");
    rs.set_param(0, 1.0).unwrap();
    assert_eq!(somar(&rs).0, 0, "bypass");
}

#[test]
fn plugin_v1_na_cadeia_processa_e_conta_a_latencia_do_descritor() {
    let mut v = modulo_v1().instance(&HOST, 48000.0, 64).unwrap();
    v.set_param(0, 3.0).unwrap();
    let x = [0.5f32; 64];
    let mut y = [0.0f32; 64];
    v.process(&x, &mut y).unwrap();
    assert!(y.iter().all(|s| *s == 1.5));
    assert_eq!(chain_latency(&[(v.latency(), 48000.0)], 48000.0), (11, 11.0 * 1.0e6 / 48000.0));
}

#[test]
fn estagios_internos_do_rig_nao_somam() {
    // eq/gate internos entram como (0, taxa); cadeia vazia = 0
    assert_eq!(chain_latency(&[], 48000.0), (0, 0.0));
    assert_eq!(chain_latency(&[(0, 48000.0), (0, 48000.0)], 48000.0).0, 0);
}
