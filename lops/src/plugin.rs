//! Lado do plugin: o trait seguro e a cola que o transforma na tabela C.

use crate::{HostApi, PluginDesc, PluginTable, ABI_VERSION};
use alloc::boxed::Box;
use core::ffi::c_void;

/// Erro ao receber um asset (codigo devolvido a `load_asset`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AssetError {
    /// O plugin nao recebe esse asset.
    Unsupported = 1,
    /// Os dados nao sao validos.
    BadData = 2,
    /// Faltou memoria.
    NoMemory = 3,
    /// Indice de asset inexistente.
    BadIndex = 4,
}

/// Um plugin de som mono. O host chama os metodos sempre da mesma thread de audio.
pub trait Plugin: Sized {
    /// Descritor estatico (id, parametros, assets, bloco, latencia).
    const DESC: &'static PluginDesc;

    /// Cria o estado. Pode alocar (aqui e em `load_asset`, nunca em `process`).
    fn new(sample_rate: f32, max_block: u32) -> Self;

    /// Este plugin aceita criar uma instancia com esse tamanho de bloco? (`create` devolve nulo se nao.)
    fn supports_block(_block: u32) -> bool {
        true
    }

    /// `value` ja limitado a `min..=max` pelo host.
    fn set_param(&mut self, index: u32, value: f32);

    fn param(&self, index: u32) -> f32;

    /// Recebe o conteudo de um asset (ex.: bytes de um `.nbn`).
    fn load_asset(&mut self, _index: u32, _data: &[u8]) -> Result<(), AssetError> {
        Err(AssetError::Unsupported)
    }

    /// Zera o estado interno (caudas, filtros), mantendo os parametros.
    fn reset(&mut self);

    /// Processa `input.len()` amostras (igual a `output.len()`, no maximo `MAX_BLOCK`).
    fn process(&mut self, input: &[f32], output: &mut [f32]);

    /// Memoria usada, em bytes.
    fn memory(&self) -> usize {
        core::mem::size_of::<Self>()
    }

    /// ABI v2: latencia atual desta instancia, em amostras na taxa do plugin. O padrao e a latencia estatica do descritor.
    fn latency(&self) -> u32 {
        Self::DESC.latency
    }
}

unsafe extern "C" fn create<P: Plugin>(host: *const HostApi, sample_rate: f32, max_block: u32) -> *mut c_void {
    #[cfg(feature = "global-alloc")]
    crate::set_host(host);
    let _ = host;
    if !P::supports_block(max_block) {
        return core::ptr::null_mut();
    }
    Box::into_raw(Box::new(P::new(sample_rate, max_block))) as *mut c_void
}

unsafe extern "C" fn destroy<P: Plugin>(inst: *mut c_void) {
    drop(unsafe { Box::from_raw(inst as *mut P) });
}

unsafe extern "C" fn set_param<P: Plugin>(inst: *mut c_void, index: u32, value: f32) {
    unsafe { (*(inst as *mut P)).set_param(index, value) }
}

unsafe extern "C" fn get_param<P: Plugin>(inst: *mut c_void, index: u32) -> f32 {
    unsafe { (*(inst as *mut P)).param(index) }
}

unsafe extern "C" fn load_asset<P: Plugin>(inst: *mut c_void, index: u32, data: *const u8, len: usize) -> i32 {
    let bytes: &[u8] = if len == 0 { &[] } else { unsafe { core::slice::from_raw_parts(data, len) } };
    match unsafe { (*(inst as *mut P)).load_asset(index, bytes) } {
        Ok(()) => 0,
        Err(e) => e as i32,
    }
}

unsafe extern "C" fn reset<P: Plugin>(inst: *mut c_void) {
    unsafe { (*(inst as *mut P)).reset() }
}

unsafe extern "C" fn process<P: Plugin>(inst: *mut c_void, input: *const f32, output: *mut f32, n: u32) {
    let (i, o) = unsafe { (core::slice::from_raw_parts(input, n as usize), core::slice::from_raw_parts_mut(output, n as usize)) };
    unsafe { (*(inst as *mut P)).process(i, o) }
}

unsafe extern "C" fn memory<P: Plugin>(inst: *mut c_void) -> usize {
    unsafe { (*(inst as *mut P)).memory() }
}

unsafe extern "C" fn get_latency<P: Plugin>(inst: *mut c_void) -> u32 {
    unsafe { (*(inst as *mut P)).latency() }
}

/// A tabela C de um plugin Rust (usada por `export_plugin!`; tambem serve em testes).
pub const fn table<P: Plugin>() -> PluginTable {
    PluginTable {
        abi: ABI_VERSION,
        desc: P::DESC,
        create: create::<P>,
        destroy: destroy::<P>,
        set_param: set_param::<P>,
        get_param: get_param::<P>,
        load_asset: load_asset::<P>,
        reset: reset::<P>,
        process: process::<P>,
        memory: memory::<P>,
        get_latency: Some(get_latency::<P>),
    }
}

/// Adaptador de bloco para plugins que so processam blocos de tamanho fixo `B` (ex.: convolucao uniforme, FFT): acumula as amostras que chegam em
/// chamadas de qualquer tamanho `n`, processa cada vez que junta `B` e devolve a saida atrasada por `B` amostras. **A latencia declarada
/// (`latencia()`) e `B`** (o plugin a devolve em `Plugin::latency`). Sem alocar em `processa`.
pub struct AdaptadorBloco<const B: usize> {
    entrada: [f32; B],
    saida: [f32; B],
    pos: usize,
}

impl<const B: usize> Default for AdaptadorBloco<B> {
    fn default() -> Self {
        AdaptadorBloco { entrada: [0.0; B], saida: [0.0; B], pos: 0 }
    }
}

impl<const B: usize> AdaptadorBloco<B> {
    pub fn novo() -> Self {
        Self::default()
    }

    /// Latencia introduzida, em amostras (= `B`).
    pub const fn latencia(&self) -> u32 {
        B as u32
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `f(entrada, saida)` processa um bloco completo de `B` amostras. A saida de `n` amostras sai atrasada de `B`.
    pub fn processa(&mut self, input: &[f32], output: &mut [f32], mut f: impl FnMut(&[f32; B], &mut [f32; B])) {
        for (x, y) in input.iter().zip(output.iter_mut()) {
            *y = self.saida[self.pos];
            self.entrada[self.pos] = *x;
            self.pos += 1;
            if self.pos == B {
                self.pos = 0;
                f(&self.entrada, &mut self.saida);
            }
        }
    }
}
