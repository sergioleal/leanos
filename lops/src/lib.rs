//! LOPS: Low-latency Optimized Plugin Standard (formato de plugins de som do LeanOS), versao 2 da ABI (a versao 1 continua carregando: `get_latency` e a lista de blocos aceitos sao so da v2).
//!
//! Dois lados usam este crate:
//! - **o plugin** (um modulo ELF em `/plugins`): implementa [`Plugin`] e chama [`export_plugin!`],
//!   que gera a tabela de funcoes `extern "C"` ([`PluginTable`]) e o ponto de entrada;
//! - **o host** (o processo de audio): usa [`host::Module`] e [`host::Instance`] para ler o descritor,
//!   criar instancias e processar blocos, sem tocar em ponteiros crus.
//!
//! A ABI e C puro (veja `docs/LOPS.md`): plugins em C/C++ implementam a mesma tabela sem este crate.
//!
//! ```ignore
//! struct Ganho { g: f32 }
//! impl lops::Plugin for Ganho {
//!     const DESC: &'static lops::PluginDesc = &lops::PluginDesc::new(
//!         c"com.exemplo.ganho", c"Ganho", c"Exemplo", c"MIT", 1, &PARAMS, &[], 0, 0);
//!     fn new(_fs: f32, _max_block: u32) -> Self { Ganho { g: 1.0 } }
//!     fn set_param(&mut self, _i: u32, db: f32) { self.g = 10f32.powf(db / 20.0); }
//!     fn param(&self, _i: u32) -> f32 { 0.0 }
//!     fn reset(&mut self) {}
//!     fn process(&mut self, i: &[f32], o: &mut [f32]) { for (a, b) in i.iter().zip(o) { *b = a * self.g; } }
//! }
//! lops::export_plugin!(Ganho);
//! ```

#![no_std]

extern crate alloc;

#[cfg(feature = "global-alloc")]
mod global_alloc;
pub mod host;
mod plugin;

pub use plugin::{table, AdaptadorBloco, AssetError, Plugin};

#[cfg(feature = "global-alloc")]
pub use global_alloc::{set_host, HostAlloc};

use core::ffi::{c_char, c_void};

/// Versao da ABI descrita neste crate (v2: `PluginTable::get_latency` e `PluginDesc::blocks`, ao fim das estruturas da v1).
/// O host aceita plugins de `ABI_V1` a `ABI_VERSION` e recusa as outras.
pub const ABI_VERSION: u32 = 2;

/// Primeira versao da ABI: estruturas [`PluginDescV1`] e [`PluginTableV1`], sem latencia dinamica nem lista de blocos.
pub const ABI_V1: u32 = 1;

/// Maior bloco (em amostras) que o host entrega a `process`.
pub const MAX_BLOCK: u32 = 256;

/// Bit de `ParamDesc::flags`: o parametro so assume valores inteiros (liga/desliga, escolha em lista).
pub const PARAM_STEPPED: u32 = 1;

/// Bit de `PluginDesc::flags`: o tamanho do bloco e o `max_block` entregue a `create` (o plugin aceita os
/// tamanhos para os quais `Plugin::supports_block` devolve verdadeiro; `create` devolve nulo nos outros) e
/// `process` e SEMPRE chamado com `n == max_block`. Com `block == 0` e sem este bit, qualquer `n` ate
/// `max_block` vale.
pub const FLAG_BLOCK_IS_ARG: u32 = 1;

/// Funcoes que o host oferece ao plugin (o plugin nao chama o kernel diretamente).
#[repr(C)]
pub struct HostApi {
    /// `ABI_VERSION` do host.
    pub abi: u32,
    /// Aloca `size` bytes alinhados a `align`; devolve nulo se faltar memoria.
    pub alloc: unsafe extern "C" fn(size: usize, align: usize) -> *mut u8,
    /// Libera um bloco obtido em `alloc` (com o mesmo `size` e `align`).
    pub free: unsafe extern "C" fn(ptr: *mut u8, size: usize, align: usize),
    /// Mensagem de texto UTF-8 (sem NUL) para o log do host.
    pub log: unsafe extern "C" fn(msg: *const u8, len: usize),
    /// Relogio monotonico em microssegundos.
    pub uptime_us: unsafe extern "C" fn() -> u64,
}

/// Descricao de um parametro (strings terminadas em NUL, UTF-8).
#[repr(C)]
pub struct ParamDesc {
    pub name: *const c_char,
    pub unit: *const c_char,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub flags: u32,
}

impl ParamDesc {
    pub const fn new(name: &'static core::ffi::CStr, unit: &'static core::ffi::CStr, min: f32, max: f32, default: f32) -> ParamDesc {
        ParamDesc { name: name.as_ptr(), unit: unit.as_ptr(), min, max, default, flags: 0 }
    }

    /// Parametro inteiro (liga/desliga ou escolha em lista).
    pub const fn stepped(mut self) -> ParamDesc {
        self.flags |= PARAM_STEPPED;
        self
    }
}

/// Um arquivo de dados que o plugin sabe receber (modelo NAM, IR...).
#[repr(C)]
pub struct AssetDesc {
    pub name: *const c_char,
    /// Extensao esperada, sem ponto (ex.: `nbn`).
    pub ext: *const c_char,
}

impl AssetDesc {
    pub const fn new(name: &'static core::ffi::CStr, ext: &'static core::ffi::CStr) -> AssetDesc {
        AssetDesc { name: name.as_ptr(), ext: ext.as_ptr() }
    }
}

/// Descritor estatico do plugin.
#[repr(C)]
pub struct PluginDesc {
    pub abi: u32,
    /// Versao do plugin (numero inteiro crescente).
    pub version: u32,
    /// Identificador unico e estavel (`com.autor.nome`), usado nos presets.
    pub id: *const c_char,
    pub name: *const c_char,
    pub vendor: *const c_char,
    pub license: *const c_char,
    pub n_params: u32,
    pub params: *const ParamDesc,
    pub n_assets: u32,
    pub assets: *const AssetDesc,
    /// Tamanho de bloco exigido (0 = qualquer ate `MAX_BLOCK`).
    pub block: u32,
    /// Latencia introduzida, em amostras.
    pub latency: u32,
    pub flags: u32,
    // ---- a partir daqui, so na ABI v2 (o host le so se `abi >= 2`) ----
    /// Quantidade de tamanhos de bloco aceitos em `blocks` (0 = nao declara: vale a regra da v1, `block`/`FLAG_BLOCK_IS_ARG`/`supports_block`).
    pub n_blocks: u32,
    /// Lista de tamanhos de bloco (`max_block` da criacao) que o plugin aceita; o host recusa os outros na criacao, antes de chamar `create`.
    pub blocks: *const u32,
}

/// Layout do descritor da ABI v1 (prefixo de [`PluginDesc`]): o que um plugin compilado com a v1 expoe. O host le so isto quando `abi == 1`.
#[repr(C)]
pub struct PluginDescV1 {
    pub abi: u32,
    pub version: u32,
    pub id: *const c_char,
    pub name: *const c_char,
    pub vendor: *const c_char,
    pub license: *const c_char,
    pub n_params: u32,
    pub params: *const ParamDesc,
    pub n_assets: u32,
    pub assets: *const AssetDesc,
    pub block: u32,
    pub latency: u32,
    pub flags: u32,
}

impl PluginDesc {
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        id: &'static core::ffi::CStr,
        name: &'static core::ffi::CStr,
        vendor: &'static core::ffi::CStr,
        license: &'static core::ffi::CStr,
        version: u32,
        params: &'static [ParamDesc],
        assets: &'static [AssetDesc],
        block: u32,
        latency: u32,
    ) -> PluginDesc {
        PluginDesc {
            abi: ABI_VERSION,
            version,
            id: id.as_ptr(),
            name: name.as_ptr(),
            vendor: vendor.as_ptr(),
            license: license.as_ptr(),
            n_params: params.len() as u32,
            params: params.as_ptr(),
            n_assets: assets.len() as u32,
            assets: assets.as_ptr(),
            block,
            latency,
            flags: 0,
            n_blocks: 0,
            blocks: core::ptr::null(),
        }
    }

    /// ABI v2: declara a lista de tamanhos de bloco aceitos (o host recusa os outros na criacao).
    pub const fn with_blocks(mut self, blocks: &'static [u32]) -> PluginDesc {
        self.n_blocks = blocks.len() as u32;
        self.blocks = blocks.as_ptr();
        self
    }

    /// Marca o plugin como de "bloco escolhido na criacao" (veja `FLAG_BLOCK_IS_ARG`).
    pub const fn block_from_create(mut self) -> PluginDesc {
        self.flags |= FLAG_BLOCK_IS_ARG;
        self
    }
}

/// Tabela de funcoes do plugin: o que o ponto de entrada do modulo devolve.
#[repr(C)]
pub struct PluginTable {
    pub abi: u32,
    pub desc: *const PluginDesc,
    /// Cria uma instancia (estado proprio); nulo se faltar memoria.
    pub create: unsafe extern "C" fn(host: *const HostApi, sample_rate: f32, max_block: u32) -> *mut c_void,
    pub destroy: unsafe extern "C" fn(inst: *mut c_void),
    /// `value` ja esta dentro de `min..=max`.
    pub set_param: unsafe extern "C" fn(inst: *mut c_void, index: u32, value: f32),
    pub get_param: unsafe extern "C" fn(inst: *mut c_void, index: u32) -> f32,
    /// Entrega os dados do asset `index`; 0 = ok, outro valor = `AssetError`.
    pub load_asset: unsafe extern "C" fn(inst: *mut c_void, index: u32, data: *const u8, len: usize) -> i32,
    pub reset: unsafe extern "C" fn(inst: *mut c_void),
    /// Mono: `input` e `output` tem `n` amostras e **nao se sobrepoem**.
    pub process: unsafe extern "C" fn(inst: *mut c_void, input: *const f32, output: *mut f32, n: u32),
    /// Memoria usada pela instancia, em bytes.
    pub memory: unsafe extern "C" fn(inst: *mut c_void) -> usize,
    // ---- a partir daqui, so na ABI v2 (o host le so se `abi >= 2`) ----
    /// Latencia atual desta instancia, em amostras na taxa do plugin (pode depender dos parametros e do bloco). Nula = vale `PluginDesc::latency`.
    pub get_latency: Option<unsafe extern "C" fn(inst: *mut c_void) -> u32>,
}

/// Layout da tabela da ABI v1 (prefixo de [`PluginTable`]). O host le so isto quando `abi == 1`.
#[repr(C)]
pub struct PluginTableV1 {
    pub abi: u32,
    pub desc: *const PluginDescV1,
    pub create: unsafe extern "C" fn(host: *const HostApi, sample_rate: f32, max_block: u32) -> *mut c_void,
    pub destroy: unsafe extern "C" fn(inst: *mut c_void),
    pub set_param: unsafe extern "C" fn(inst: *mut c_void, index: u32, value: f32),
    pub get_param: unsafe extern "C" fn(inst: *mut c_void, index: u32) -> f32,
    pub load_asset: unsafe extern "C" fn(inst: *mut c_void, index: u32, data: *const u8, len: usize) -> i32,
    pub reset: unsafe extern "C" fn(inst: *mut c_void),
    pub process: unsafe extern "C" fn(inst: *mut c_void, input: *const f32, output: *mut f32, n: u32),
    pub memory: unsafe extern "C" fn(inst: *mut c_void) -> usize,
}

// Tudo isto e estatico e imutavel (ponteiros para dados 'static): pode ser compartilhado.
unsafe impl Sync for ParamDesc {}
unsafe impl Sync for AssetDesc {}
unsafe impl Sync for PluginDesc {}
unsafe impl Sync for PluginTable {}
unsafe impl Sync for PluginDescV1 {}
unsafe impl Sync for PluginTableV1 {}

/// Gera o ponto de entrada do modulo (`lops_entry`) para o tipo `$t: Plugin`.
#[macro_export]
macro_rules! export_plugin {
    ($t:ty) => {
        static __LOPS_TABLE: $crate::PluginTable = $crate::table::<$t>();

        /// Ponto de entrada do modulo: devolve a tabela do plugin.
        #[unsafe(no_mangle)]
        pub extern "C" fn lops_entry() -> *const $crate::PluginTable {
            &__LOPS_TABLE
        }
    };
}
