//! Testes da ABI LOPS v2 (PC): `get_latency` dinamico por instancia, lista de blocos aceitos, adaptador de bloco e compatibilidade com modulos v1.
//!   cargo test --release --target x86_64-pc-windows-msvc --test abi_v2
//! Um modulo v1 e montado a mao com as estruturas `PluginDescV1`/`PluginTableV1` (o que um plugin compilado com o crate antigo expoe).

use core::ffi::c_void;
use lops::host::{Error, Module};
use lops::{AdaptadorBloco, HostApi, ParamDesc, Plugin, PluginDesc, PluginDescV1, PluginTableV1, ABI_V1, ABI_VERSION};

unsafe extern "C" fn h_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align(size, align).unwrap()) }
}
unsafe extern "C" fn h_free(ptr: *mut u8, size: usize, align: usize) {
    unsafe { std::alloc::dealloc(ptr, std::alloc::Layout::from_size_align(size, align).unwrap()) }
}
unsafe extern "C" fn h_log(_msg: *const u8, _len: usize) {}
unsafe extern "C" fn h_uptime() -> u64 {
    0
}
static HOST: HostApi = HostApi { abi: ABI_VERSION, alloc: h_alloc, free: h_free, log: h_log, uptime_us: h_uptime };

// ---- plugin v2: latencia dinamica (parametro `lat` em amostras) e lista de blocos aceitos ---------------------------

static PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"lat", c"amostras", 0.0, 1000.0, 0.0)];
static BLOCOS: [u32; 4] = [6, 12, 24, 48];
static DESC: PluginDesc = PluginDesc::new(c"com.leanos.test.lat", c"Latencia dinamica", c"LeanOS", c"MIT", 1, &PARAMS, &[], 0, 5).with_blocks(&BLOCOS);

struct Lat {
    lat: u32,
}

impl Plugin for Lat {
    const DESC: &'static PluginDesc = &DESC;
    fn new(_fs: f32, _max_block: u32) -> Self {
        Lat { lat: 0 }
    }
    fn set_param(&mut self, _index: u32, value: f32) {
        self.lat = value as u32;
    }
    fn param(&self, _index: u32) -> f32 {
        self.lat as f32
    }
    fn reset(&mut self) {}
    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        output.copy_from_slice(input);
    }
    fn latency(&self) -> u32 {
        self.lat
    }
}

static TABLE_V2: lops::PluginTable = lops::table::<Lat>();

/// Plugin sem `latency()` proprio: vale a latencia estatica do descritor (7).
static DESC_EST: PluginDesc = PluginDesc::new(c"com.leanos.test.est", c"Estatica", c"LeanOS", c"MIT", 1, &[], &[], 0, 7);
struct Est;
impl Plugin for Est {
    const DESC: &'static PluginDesc = &DESC_EST;
    fn new(_fs: f32, _mb: u32) -> Self {
        Est
    }
    fn set_param(&mut self, _i: u32, _v: f32) {}
    fn param(&self, _i: u32) -> f32 {
        0.0
    }
    fn reset(&mut self) {}
    fn process(&mut self, i: &[f32], o: &mut [f32]) {
        o.copy_from_slice(i);
    }
}
static TABLE_EST: lops::PluginTable = lops::table::<Est>();

#[test]
fn v2_declara_abi_2_e_a_latencia_dinamica_segue_o_parametro() {
    let m = unsafe { Module::from_table(&TABLE_V2) }.unwrap();
    assert_eq!(m.abi, ABI_VERSION);
    assert_eq!(m.desc.latency, 5, "a latencia estatica do descritor continua visivel");
    let mut a = m.instance(&HOST, 48000.0, 12).unwrap();
    let mut b = m.instance(&HOST, 48000.0, 24).unwrap();
    assert_eq!(a.latency(), 0, "get_latency vale, nao o campo estatico");
    a.set_param(0, 138.0).unwrap();
    assert_eq!((a.latency(), b.latency()), (138, 0), "cada instancia tem a sua latencia");
    b.set_param(0, 17.0).unwrap();
    assert_eq!((a.latency(), b.latency()), (138, 17));
}

#[test]
fn plugin_v2_sem_latency_proprio_devolve_a_estatica() {
    let m = unsafe { Module::from_table(&TABLE_EST) }.unwrap();
    assert_eq!(m.instance(&HOST, 48000.0, 64).unwrap().latency(), 7);
}

#[test]
fn lista_de_blocos_aceitos_e_checada_na_criacao() {
    let m = unsafe { Module::from_table(&TABLE_V2) }.unwrap();
    assert_eq!(m.desc.blocks, vec![6, 12, 24, 48]);
    for b in [6u32, 12, 24, 48] {
        assert!(m.instance(&HOST, 48000.0, b).is_ok(), "bloco {b}");
    }
    for b in [1u32, 5, 7, 16, 64, 128] {
        assert!(matches!(m.instance(&HOST, 48000.0, b), Err(Error::BadBlock)), "bloco {b} deveria ser recusado na criacao");
    }
    // plugin que nao declara lista: a regra da v1 (qualquer bloco)
    let e = unsafe { Module::from_table(&TABLE_EST) }.unwrap();
    assert!(e.desc.blocks.is_empty());
    assert!(e.instance(&HOST, 48000.0, 7).is_ok());
}

#[test]
fn descritor_v2_com_lista_corrompida_e_recusado() {
    static ZERO: [u32; 2] = [6, 0];
    static BAD: PluginDesc = PluginDesc::new(c"com.leanos.test.badblk", c"Ruim", c"LeanOS", c"MIT", 1, &[], &[], 0, 0).with_blocks(&ZERO);
    let mut t = lops::table::<Est>();
    t.desc = &BAD;
    assert!(matches!(unsafe { Module::from_table(&t) }, Err(Error::BadDescriptor)));
    static GRANDE: [u32; 1] = [1024];
    static BAD2: PluginDesc = PluginDesc::new(c"com.leanos.test.badblk2", c"Ruim2", c"LeanOS", c"MIT", 1, &[], &[], 0, 0).with_blocks(&GRANDE);
    t.desc = &BAD2;
    assert!(matches!(unsafe { Module::from_table(&t) }, Err(Error::BadDescriptor)));
}

// ---- modulo v1 montado a mao (layout antigo, sem get_latency e sem lista de blocos) ------------------------------------

static V1_PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"gain", c"x", 0.0, 4.0, 1.0)];
static V1_DESC: PluginDescV1 = PluginDescV1 {
    abi: ABI_V1,
    version: 1,
    id: c"com.leanos.test.v1".as_ptr(),
    name: c"Plugin v1".as_ptr(),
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
unsafe extern "C" fn v1_set(i: *mut c_void, _idx: u32, v: f32) {
    unsafe { *(i as *mut f32) = v };
}
unsafe extern "C" fn v1_get(i: *mut c_void, _idx: u32) -> f32 {
    unsafe { *(i as *mut f32) }
}
unsafe extern "C" fn v1_asset(_i: *mut c_void, _idx: u32, _d: *const u8, _l: usize) -> i32 {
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

fn tabela_v1() -> Box<PluginTableV1> {
    // alocada com o tamanho EXATO da v1 (80 bytes): se o host lesse alem do prefixo, o teste sob sanitizador/miri pegaria; aqui o tamanho e conferido
    assert_eq!(core::mem::size_of::<PluginTableV1>(), 80);
    Box::new(PluginTableV1 {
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
    })
}

#[test]
fn modulo_v1_continua_carregando_com_latencia_estatica_e_sem_lista_de_blocos() {
    let t = tabela_v1();
    let m = unsafe { Module::from_table(&*t as *const PluginTableV1 as *const lops::PluginTable) }.unwrap();
    assert_eq!(m.abi, ABI_V1);
    assert_eq!((m.desc.id.as_str(), m.desc.latency), ("com.leanos.test.v1", 11));
    assert!(m.desc.blocks.is_empty());
    // qualquer bloco ate MAX_BLOCK (regra da v1), nenhum recusado pela lista
    let mut inst = m.instance(&HOST, 48000.0, 7).unwrap();
    assert_eq!(inst.latency(), 11, "v1: latencia do descritor");
    inst.set_param(0, 2.0).unwrap();
    let x = [1.0f32, -0.5, 0.25];
    let mut y = [0.0f32; 3];
    inst.process(&x, &mut y).unwrap();
    assert_eq!(y, [2.0, -1.0, 0.5], "o plugin v1 processa normalmente");
    assert_eq!(inst.memory(), 4);
}

#[test]
fn abi_desconhecida_continua_recusada() {
    let mut t = tabela_v1();
    t.abi = ABI_VERSION + 1;
    assert!(matches!(unsafe { Module::from_table(&*t as *const PluginTableV1 as *const lops::PluginTable) }, Err(Error::Abi(v)) if v == ABI_VERSION + 1));
    t.abi = 0;
    assert!(matches!(unsafe { Module::from_table(&*t as *const PluginTableV1 as *const lops::PluginTable) }, Err(Error::Abi(0))));
}

// ---- adaptador de bloco (buffer interno com latencia declarada) ------------------------------------------------------

#[test]
fn adaptador_de_bloco_atrasa_exatamente_b_amostras_em_qualquer_n() {
    const B: usize = 16;
    let x: Vec<f32> = (1..=400).map(|i| i as f32).collect();
    for n in [1usize, 6, 12, 24, 48, 64, 100] {
        let mut ad = AdaptadorBloco::<B>::novo();
        let mut y = Vec::new();
        for c in x.chunks(n) {
            let mut o = vec![0.0f32; c.len()];
            // o "processador" de bloco fixo: dobra a amostra
            ad.processa(c, &mut o, |e, s| {
                for (a, b) in e.iter().zip(s.iter_mut()) {
                    *b = a * 2.0;
                }
            });
            y.extend(o);
        }
        assert_eq!(ad.latencia() as usize, B);
        for (i, v) in y.iter().enumerate() {
            let esperado = if i < B { 0.0 } else { x[i - B] * 2.0 };
            assert_eq!(*v, esperado, "n={n} i={i}");
        }
    }
}
