//! Lado do host: le o descritor de um modulo, cria instancias e processa blocos sem ponteiros crus
//! no codigo de quem usa. O host valida tudo que vem do plugin (descritor) e tudo que manda a ele
//! (indices, tamanho de bloco, intervalo dos parametros).

use crate::{HostApi, PluginDesc, PluginTable, PluginTableV1, ABI_V1, ABI_VERSION, MAX_BLOCK, PARAM_STEPPED};
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_void, CStr};

/// Limite de parametros/assets por plugin (protege o host de um descritor corrompido).
const MAX_ITEMS: u32 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// O ponto de entrada devolveu nulo.
    NullTable,
    /// Versao da ABI diferente da do host.
    Abi(u32),
    /// Descritor invalido (ponteiro nulo, texto nao UTF-8, intervalo incoerente...).
    BadDescriptor,
    /// `create` devolveu nulo (sem memoria ou parametros invalidos).
    CreateFailed,
    /// Indice de parametro ou asset inexistente.
    BadIndex,
    /// Tamanho de bloco fora do que o plugin aceita.
    BadBlock,
    /// O plugin recusou o asset (codigo de `AssetError`).
    Asset(i32),
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub unit: String,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub stepped: bool,
}

#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub ext: String,
}

/// O descritor do plugin, copiado para tipos proprios do host.
#[derive(Clone, Debug)]
pub struct Descriptor {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub license: String,
    pub version: u32,
    pub params: Vec<Param>,
    pub assets: Vec<Asset>,
    /// Bloco exigido (0 = qualquer ate `MAX_BLOCK`).
    pub block: u32,
    /// O bloco e o `max_block` da criacao (`FLAG_BLOCK_IS_ARG`): `process` so aceita `n == max_block`.
    pub block_is_arg: bool,
    /// Latencia ESTATICA do descritor, em amostras (a da instancia, que pode mudar, e `Instance::latency`).
    pub latency: u32,
    /// ABI v2: tamanhos de bloco aceitos (vazio = nao declara; vale a regra da v1).
    pub blocks: Vec<u32>,
}

fn text(p: *const c_char) -> Result<String, Error> {
    if p.is_null() {
        return Err(Error::BadDescriptor);
    }
    unsafe { CStr::from_ptr(p) }.to_str().map(String::from).map_err(|_| Error::BadDescriptor)
}

/// Um modulo de plugin ja validado (a tabela vive o tempo todo que o modulo estiver carregado).
pub struct Module {
    table: *const PluginTable,
    /// ABI do modulo (1 ou 2).
    pub abi: u32,
    pub desc: Descriptor,
}

impl Module {
    /// # Safety
    /// `table` e o que o ponto de entrada do modulo devolveu e continua valido (modulo carregado)
    /// enquanto este `Module` e as suas `Instance` existirem.
    pub unsafe fn from_table(table: *const PluginTable) -> Result<Module, Error> {
        if table.is_null() {
            return Err(Error::NullTable);
        }
        // So o prefixo da v1 existe em todo modulo: a v2 acrescenta campos ao fim e so se le o que a versao declarada tem.
        let t = unsafe { &*(table as *const PluginTableV1) };
        let abi = t.abi;
        if !(ABI_V1..=ABI_VERSION).contains(&abi) {
            return Err(Error::Abi(abi));
        }
        if t.desc.is_null() {
            return Err(Error::BadDescriptor);
        }
        let d = unsafe { &*t.desc };
        if d.abi != abi {
            return Err(Error::Abi(d.abi));
        }
        if d.n_params > MAX_ITEMS || d.n_assets > MAX_ITEMS || d.block > MAX_BLOCK {
            return Err(Error::BadDescriptor);
        }
        if (d.n_params > 0 && d.params.is_null()) || (d.n_assets > 0 && d.assets.is_null()) {
            return Err(Error::BadDescriptor);
        }
        let mut params = Vec::new();
        for k in 0..d.n_params as usize {
            let p = unsafe { &*d.params.add(k) };
            if !(p.min.is_finite() && p.max.is_finite() && p.default.is_finite()) || p.min > p.max || p.default < p.min || p.default > p.max {
                return Err(Error::BadDescriptor);
            }
            params.push(Param {
                name: text(p.name)?,
                unit: text(p.unit)?,
                min: p.min,
                max: p.max,
                default: p.default,
                stepped: p.flags & PARAM_STEPPED != 0,
            });
        }
        let mut assets = Vec::new();
        for k in 0..d.n_assets as usize {
            let a = unsafe { &*d.assets.add(k) };
            assets.push(Asset { name: text(a.name)?, ext: text(a.ext)? });
        }
        let mut blocks = Vec::new();
        if abi >= 2 {
            let d2 = unsafe { &*(t.desc as *const PluginDesc) };
            if d2.n_blocks > MAX_ITEMS || (d2.n_blocks > 0 && d2.blocks.is_null()) {
                return Err(Error::BadDescriptor);
            }
            for k in 0..d2.n_blocks as usize {
                let b = unsafe { *d2.blocks.add(k) };
                if b == 0 || b > MAX_BLOCK {
                    return Err(Error::BadDescriptor);
                }
                blocks.push(b);
            }
        }
        let desc = Descriptor {
            id: text(d.id)?,
            name: text(d.name)?,
            vendor: text(d.vendor)?,
            license: text(d.license)?,
            version: d.version,
            params,
            assets,
            block: d.block,
            block_is_arg: d.flags & crate::FLAG_BLOCK_IS_ARG != 0,
            latency: d.latency,
            blocks,
        };
        if desc.id.is_empty() {
            return Err(Error::BadDescriptor);
        }
        Ok(Module { table, abi, desc })
    }

    /// Cria uma instancia com todos os parametros nos valores padrao. `max_block` e o maior bloco
    /// que sera passado a `process` (se o plugin exige um bloco fixo, e esse bloco).
    pub fn instance(&self, host: &'static HostApi, sample_rate: f32, max_block: u32) -> Result<Instance, Error> {
        if max_block == 0 || max_block > MAX_BLOCK || (self.desc.block != 0 && max_block != self.desc.block) || (!self.desc.blocks.is_empty() && !self.desc.blocks.contains(&max_block)) {
            return Err(Error::BadBlock);
        }
        let t = unsafe { &*self.table };
        let inst = unsafe { (t.create)(host, sample_rate, max_block) };
        if inst.is_null() {
            return Err(Error::CreateFailed);
        }
        let mut i = Instance {
            table: self.table,
            abi: self.abi,
            static_latency: self.desc.latency,
            inst,
            ranges: self.desc.params.iter().map(|p| (p.min, p.max, p.default)).collect(),
            n_assets: self.desc.assets.len() as u32,
            block: if self.desc.block != 0 {
                self.desc.block
            } else if self.desc.block_is_arg {
                max_block
            } else {
                0
            },
            max_block,
        };
        for k in 0..i.ranges.len() as u32 {
            let d = i.ranges[k as usize].2;
            i.set_param(k, d)?;
        }
        Ok(i)
    }
}

/// Uma instancia viva de um plugin (estado proprio). Destroi o estado ao sair de escopo.
pub struct Instance {
    table: *const PluginTable,
    abi: u32,
    static_latency: u32,
    inst: *mut c_void,
    ranges: Vec<(f32, f32, f32)>,
    n_assets: u32,
    block: u32,
    max_block: u32,
}

impl Instance {
    fn t(&self) -> &PluginTable {
        unsafe { &*self.table }
    }

    /// Ajusta um parametro: limita ao intervalo declarado (NaN vira o padrao).
    pub fn set_param(&mut self, index: u32, value: f32) -> Result<(), Error> {
        let &(min, max, def) = self.ranges.get(index as usize).ok_or(Error::BadIndex)?;
        let v = if value.is_nan() { def } else { value.clamp(min, max) };
        unsafe { (self.t().set_param)(self.inst, index, v) };
        Ok(())
    }

    pub fn param(&self, index: u32) -> Result<f32, Error> {
        if index as usize >= self.ranges.len() {
            return Err(Error::BadIndex);
        }
        Ok(unsafe { (self.t().get_param)(self.inst, index) })
    }

    pub fn load_asset(&mut self, index: u32, data: &[u8]) -> Result<(), Error> {
        if index >= self.n_assets {
            return Err(Error::BadIndex);
        }
        match unsafe { (self.t().load_asset)(self.inst, index, data.as_ptr(), data.len()) } {
            0 => Ok(()),
            code => Err(Error::Asset(code)),
        }
    }

    pub fn reset(&mut self) {
        unsafe { (self.t().reset)(self.inst) }
    }

    /// Processa um bloco. `input` e `output` tem o mesmo tamanho, no maximo o `max_block` da
    /// instancia, e exatamente o bloco exigido se o plugin exige um.
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        let n = input.len();
        if n != output.len() || n == 0 || n as u32 > self.max_block || (self.block != 0 && n as u32 != self.block) {
            return Err(Error::BadBlock);
        }
        unsafe { (self.t().process)(self.inst, input.as_ptr(), output.as_mut_ptr(), n as u32) };
        Ok(())
    }

    /// Latencia atual desta instancia, em amostras na taxa do plugin: `get_latency` (ABI v2) se o plugin a tem, senao a latencia estatica do descritor (v1).
    pub fn latency(&self) -> u32 {
        if self.abi >= 2 {
            if let Some(f) = self.t().get_latency {
                return unsafe { f(self.inst) };
            }
        }
        self.static_latency
    }

    pub fn memory(&self) -> usize {
        unsafe { (self.t().memory)(self.inst) }
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe { (self.t().destroy)(self.inst) }
    }
}
