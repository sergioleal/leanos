//! Testes da ABI LOPS (rodam no PC):
//!   cargo test --release --target x86_64-pc-windows-msvc
//! Um plugin Rust de teste passa pela tabela C exatamente como um modulo carregado passaria:
//! `export_plugin!` gera a tabela, `lops::host` a le e a usa.

use lops::host::{Error, Module};
use lops::{AssetDesc, AssetError, HostApi, ParamDesc, Plugin, PluginDesc, PluginTable, ABI_VERSION};
use std::sync::atomic::{AtomicUsize, Ordering};

// ---- um host de mentira (aloca com o alocador do PC) ----------------------------------------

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

// ---- plugin 1: ganho, exportado com a macro --------------------------------------------------

static GAIN_PARAMS: [ParamDesc; 2] = [
    ParamDesc::new(c"gain", c"dB", -24.0, 12.0, 0.0),
    ParamDesc::new(c"invert", c"", 0.0, 1.0, 0.0).stepped(),
];
static GAIN_DESC: PluginDesc = PluginDesc::new(c"com.leanos.test.gain", c"Ganho", c"LeanOS", c"MIT", 3, &GAIN_PARAMS, &[], 0, 0);

struct Gain {
    db: f32,
    invert: f32,
}

impl Plugin for Gain {
    const DESC: &'static PluginDesc = &GAIN_DESC;
    fn new(_fs: f32, _max_block: u32) -> Self {
        Gain { db: 0.0, invert: 0.0 }
    }
    fn set_param(&mut self, index: u32, value: f32) {
        match index {
            0 => self.db = value,
            1 => self.invert = value,
            _ => {}
        }
    }
    fn param(&self, index: u32) -> f32 {
        if index == 0 { self.db } else { self.invert }
    }
    fn reset(&mut self) {}
    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let g = 10f32.powf(self.db / 20.0) * if self.invert >= 0.5 { -1.0 } else { 1.0 };
        for (o, i) in output.iter_mut().zip(input) {
            *o = i * g;
        }
    }
}

lops::export_plugin!(Gain);

// ---- plugin 2: bloco fixo de 64, com asset e estado ------------------------------------------

static DROPS: AtomicUsize = AtomicUsize::new(0);
static BLK_ASSETS: [AssetDesc; 1] = [AssetDesc::new(c"data", c"bin")];
static BLK_DESC: PluginDesc = PluginDesc::new(c"com.leanos.test.blk", c"Bloco64", c"LeanOS", c"GPL-3.0", 1, &[], &BLK_ASSETS, 64, 7);

struct Blk {
    asset_len: usize,
    acc: f32,
}

impl Plugin for Blk {
    const DESC: &'static PluginDesc = &BLK_DESC;
    fn new(_fs: f32, _max_block: u32) -> Self {
        Blk { asset_len: 0, acc: 0.0 }
    }
    fn set_param(&mut self, _i: u32, _v: f32) {}
    fn param(&self, _i: u32) -> f32 {
        0.0
    }
    fn load_asset(&mut self, index: u32, data: &[u8]) -> Result<(), AssetError> {
        if index != 0 {
            return Err(AssetError::BadIndex);
        }
        if data.first() == Some(&0xFF) {
            return Err(AssetError::BadData);
        }
        self.asset_len = data.len();
        Ok(())
    }
    fn reset(&mut self) {
        self.acc = 0.0;
    }
    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        // saida = entrada + acumulador (estado entre blocos) + tamanho do asset
        for (o, i) in output.iter_mut().zip(input) {
            self.acc += 1.0;
            *o = i + self.acc + self.asset_len as f32;
        }
    }
    fn memory(&self) -> usize {
        1234
    }
}

impl Drop for Blk {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

static BLK_TABLE: PluginTable = lops::table::<Blk>();

fn gain_module() -> Module {
    unsafe { Module::from_table(lops_entry()) }.unwrap()
}

fn blk_module() -> Module {
    unsafe { Module::from_table(&BLK_TABLE) }.unwrap()
}

// ---- testes ----------------------------------------------------------------------------------

#[test]
fn descriptor_is_decoded_for_both_plugins() {
    let m = gain_module();
    let d = &m.desc;
    assert_eq!((d.id.as_str(), d.name.as_str(), d.vendor.as_str(), d.license.as_str()), ("com.leanos.test.gain", "Ganho", "LeanOS", "MIT"));
    assert_eq!((d.version, d.block, d.latency), (3, 0, 0));
    assert_eq!(d.params.len(), 2);
    assert_eq!((d.params[0].name.as_str(), d.params[0].unit.as_str(), d.params[0].min, d.params[0].max, d.params[0].default), ("gain", "dB", -24.0, 12.0, 0.0));
    assert!(!d.params[0].stepped && d.params[1].stepped);
    assert!(d.assets.is_empty());

    let b = blk_module();
    assert_eq!((b.desc.license.as_str(), b.desc.block, b.desc.latency), ("GPL-3.0", 64, 7));
    assert_eq!((b.desc.assets[0].name.as_str(), b.desc.assets[0].ext.as_str()), ("data", "bin"));
}

#[test]
fn processes_through_the_c_table() {
    let m = gain_module();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    let x: Vec<f32> = (0..64).map(|i| (i as f32 * 0.1).sin()).collect();
    let mut y = vec![0.0f32; 64];
    p.process(&x, &mut y).unwrap();
    assert_eq!(x, y, "0 dB = identico");
    p.set_param(0, 6.0206).unwrap();
    p.process(&x, &mut y).unwrap();
    for (a, b) in x.iter().zip(&y) {
        assert!((b - 2.0 * a).abs() < 1e-3, "{b} contra {}", 2.0 * a);
    }
    p.set_param(1, 1.0).unwrap();
    p.set_param(0, 0.0).unwrap();
    p.process(&x, &mut y).unwrap();
    assert!(x.iter().zip(&y).all(|(a, b)| *b == -*a));
}

#[test]
fn host_clamps_parameters_and_maps_nan_to_default() {
    let m = gain_module();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    p.set_param(0, 100.0).unwrap();
    assert_eq!(p.param(0).unwrap(), 12.0);
    p.set_param(0, -100.0).unwrap();
    assert_eq!(p.param(0).unwrap(), -24.0);
    p.set_param(0, f32::NAN).unwrap();
    assert_eq!(p.param(0).unwrap(), 0.0);
    assert_eq!(p.set_param(2, 1.0), Err(Error::BadIndex));
    assert_eq!(p.param(9), Err(Error::BadIndex));
}

#[test]
fn instances_are_independent_and_defaults_are_applied() {
    let m = gain_module();
    let mut a = m.instance(&HOST, 48000.0, 64).unwrap();
    let mut b = m.instance(&HOST, 48000.0, 64).unwrap();
    a.set_param(0, 6.0).unwrap();
    assert_eq!(a.param(0).unwrap(), 6.0);
    assert_eq!(b.param(0).unwrap(), 0.0);
    b.set_param(0, -6.0).unwrap();
    assert_eq!((a.param(0).unwrap(), b.param(0).unwrap()), (6.0, -6.0));
}

#[test]
fn fixed_block_size_is_enforced() {
    let m = blk_module();
    // a instancia so existe com o bloco exigido
    assert!(matches!(m.instance(&HOST, 48000.0, 128), Err(Error::BadBlock)));
    assert!(matches!(m.instance(&HOST, 48000.0, 0), Err(Error::BadBlock)));
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    let x = vec![0.0f32; 64];
    let mut y = vec![0.0f32; 64];
    assert_eq!(p.process(&x[..32], &mut y[..32]), Err(Error::BadBlock));
    assert_eq!(p.process(&x, &mut y[..60]), Err(Error::BadBlock), "entrada e saida de tamanhos diferentes");
    assert!(p.process(&x, &mut y).is_ok());
    // plugin sem bloco fixo: qualquer tamanho ate max_block
    let g = gain_module();
    let mut q = g.instance(&HOST, 48000.0, 128).unwrap();
    assert!(q.process(&x[..32], &mut y[..32]).is_ok());
    assert_eq!(q.process(&vec![0.0; 129], &mut vec![0.0; 129]), Err(Error::BadBlock));
    assert!(matches!(g.instance(&HOST, 48000.0, 257), Err(Error::BadBlock)));
}

#[test]
fn assets_are_delivered_and_errors_come_back() {
    let m = blk_module();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    assert_eq!(p.load_asset(1, b"x"), Err(Error::BadIndex), "so existe o asset 0");
    assert_eq!(p.load_asset(0, &[0xFF, 1, 2]), Err(Error::Asset(AssetError::BadData as i32)));
    p.load_asset(0, &[1, 2, 3, 4, 5]).unwrap();
    let x = vec![0.0f32; 64];
    let mut y = vec![0.0f32; 64];
    p.process(&x, &mut y).unwrap();
    assert_eq!(y[0], 1.0 + 5.0, "acumulador 1 + 5 bytes de asset");
    // plugin que nao declara assets
    let g = gain_module();
    let mut q = g.instance(&HOST, 48000.0, 64).unwrap();
    assert_eq!(q.load_asset(0, b"x"), Err(Error::BadIndex));
}

#[test]
fn reset_clears_state_and_keeps_params_and_state_runs_between_blocks() {
    let m = blk_module();
    let mut p = m.instance(&HOST, 48000.0, 64).unwrap();
    let x = vec![0.0f32; 64];
    let mut y = vec![0.0f32; 64];
    p.process(&x, &mut y).unwrap();
    p.process(&x, &mut y).unwrap();
    assert_eq!(y[0], 65.0, "o estado continua entre os blocos");
    p.reset();
    p.process(&x, &mut y).unwrap();
    assert_eq!(y[0], 1.0, "reset zera o acumulador");
    assert_eq!(p.memory(), 1234);
}

#[test]
fn instances_are_destroyed_exactly_once() {
    let before = DROPS.load(Ordering::SeqCst);
    let m = blk_module();
    {
        let _a = m.instance(&HOST, 48000.0, 64).unwrap();
        let _b = m.instance(&HOST, 48000.0, 64).unwrap();
    }
    // outros testes tambem criam Blk em paralelo: o contador so pode ter subido pelo menos 2
    assert!(DROPS.load(Ordering::SeqCst) >= before + 2);
}

#[test]
fn bad_modules_are_rejected() {
    assert!(matches!(unsafe { Module::from_table(core::ptr::null()) }, Err(Error::NullTable)));

    // ABI de outra versao
    let mut t = lops::table::<Gain>();
    t.abi = ABI_VERSION + 1;
    assert!(matches!(unsafe { Module::from_table(&t) }, Err(Error::Abi(v)) if v == ABI_VERSION + 1));

    // descritor com intervalo incoerente (min > max)
    static BAD_PARAMS: [ParamDesc; 1] = [ParamDesc::new(c"x", c"", 5.0, 1.0, 2.0)];
    static BAD_DESC: PluginDesc = PluginDesc::new(c"com.leanos.test.bad", c"Ruim", c"LeanOS", c"MIT", 1, &BAD_PARAMS, &[], 0, 0);
    let mut t = lops::table::<Gain>();
    t.desc = &BAD_DESC;
    assert!(matches!(unsafe { Module::from_table(&t) }, Err(Error::BadDescriptor)));

    // padrao fora do intervalo
    static BAD2: [ParamDesc; 1] = [ParamDesc::new(c"x", c"", 0.0, 1.0, 2.0)];
    static BAD2_DESC: PluginDesc = PluginDesc::new(c"com.leanos.test.bad2", c"Ruim2", c"LeanOS", c"MIT", 1, &BAD2, &[], 0, 0);
    t.desc = &BAD2_DESC;
    assert!(matches!(unsafe { Module::from_table(&t) }, Err(Error::BadDescriptor)));

    // id vazio
    static BAD3_DESC: PluginDesc = PluginDesc::new(c"", c"Sem id", c"LeanOS", c"MIT", 1, &[], &[], 0, 0);
    t.desc = &BAD3_DESC;
    assert!(matches!(unsafe { Module::from_table(&t) }, Err(Error::BadDescriptor)));

    // bloco exigido maior que o maximo da ABI
    static BAD4_DESC: PluginDesc = PluginDesc::new(c"com.leanos.test.bad4", c"Ruim4", c"LeanOS", c"MIT", 1, &[], &[], 512, 0);
    t.desc = &BAD4_DESC;
    assert!(matches!(unsafe { Module::from_table(&t) }, Err(Error::BadDescriptor)));
}

#[test]
fn abi_layout_is_what_docs_say() {
    // O layout e o contrato com plugins em C: estas contas quebram se alguem mexer nos campos.
    use core::mem::{offset_of, size_of};
    assert_eq!(size_of::<ParamDesc>(), 32);
    assert_eq!((offset_of!(ParamDesc, min), offset_of!(ParamDesc, default), offset_of!(ParamDesc, flags)), (16, 24, 28));
    assert_eq!(size_of::<AssetDesc>(), 16);
    // v1 (prefixo imutavel): 88 e 80 bytes; v2 acrescenta campos ao fim: PluginDesc ganha n_blocks (84) e blocks (88) = 96; PluginTable ganha get_latency (80) = 88
    assert_eq!(size_of::<lops::PluginDescV1>(), 88);
    assert_eq!(size_of::<lops::PluginTableV1>(), 80);
    assert_eq!(size_of::<PluginDesc>(), 96);
    assert_eq!((offset_of!(PluginDesc, id), offset_of!(PluginDesc, n_params), offset_of!(PluginDesc, params), offset_of!(PluginDesc, block)), (8, 40, 48, 72));
    assert_eq!((offset_of!(PluginDesc, flags), offset_of!(PluginDesc, n_blocks), offset_of!(PluginDesc, blocks)), (80, 84, 88));
    assert_eq!(size_of::<PluginTable>(), 88);
    assert_eq!((offset_of!(PluginTable, desc), offset_of!(PluginTable, create), offset_of!(PluginTable, process), offset_of!(PluginTable, memory), offset_of!(PluginTable, get_latency)), (8, 16, 64, 72, 80));
    assert_eq!(size_of::<HostApi>(), 40);
}

// ---- plugin de "bloco escolhido na criacao" ---------------------------------------------------

static ARG_DESC: PluginDesc = PluginDesc::new(c"com.leanos.test.arg", c"Bloco na criacao", c"LeanOS", c"MIT", 1, &[], &[], 0, 0).block_from_create();

struct ArgBlock {
    block: usize,
}

impl Plugin for ArgBlock {
    const DESC: &'static PluginDesc = &ARG_DESC;
    fn new(_fs: f32, max_block: u32) -> Self {
        ArgBlock { block: max_block as usize }
    }
    fn supports_block(b: u32) -> bool {
        b.is_power_of_two() && (16..=128).contains(&b)
    }
    fn set_param(&mut self, _i: u32, _v: f32) {}
    fn param(&self, _i: u32) -> f32 {
        0.0
    }
    fn reset(&mut self) {}
    fn process(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), self.block, "o host so chama com n == max_block");
        output.copy_from_slice(input);
    }
}

static ARG_TABLE: PluginTable = lops::table::<ArgBlock>();

#[test]
fn block_from_create_plugins_get_exactly_the_chosen_block() {
    let m = unsafe { Module::from_table(&ARG_TABLE) }.unwrap();
    assert!(m.desc.block_is_arg && m.desc.block == 0);
    for b in [16u32, 32, 64, 128] {
        let mut p = m.instance(&HOST, 48000.0, b).unwrap();
        let x = vec![0.5f32; b as usize];
        let mut y = vec![0.0f32; b as usize];
        p.process(&x, &mut y).unwrap();
        assert_eq!(x, y);
        // qualquer outro tamanho e recusado pelo host (inclusive menor que o escolhido)
        let half = b as usize / 2;
        assert_eq!(p.process(&x[..half], &mut y[..half]), Err(Error::BadBlock));
    }
    // tamanhos que o plugin nao suporta: create devolve nulo
    for b in [8u32, 100, 256] {
        assert!(matches!(m.instance(&HOST, 48000.0, b), Err(Error::CreateFailed)), "bloco {b}");
    }
}
