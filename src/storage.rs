//! Armazenamento de dados do app (docs/STORE.md): região crua do cartão com o pacote somente
//! leitura e o log append-only. Esta é a PARTE 1 da integração: acha a partição MBR 0xDA, valida o
//! superbloco e carrega o pacote na RAM. A thread dona do cartão e as syscalls vêm depois.
//!
//! O pacote vai para páginas físicas (fora do heap de 32 MiB), alinhado a 4096: depois de carregado
//! é imutável e qualquer núcleo lê sem trava.

use crate::arch::timer;
use crate::drivers::sdhci::{SdError, Sdhci};
use crate::fs::{SD_BUS, SD_HANDLE};
use crate::mm::{self, frame};
use crate::println;
use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};
use leanos_store::log::Log;
use leanos_store::block::{BlockDev, SETOR};
use leanos_store::pkg::Package;
use leanos_store::region::{Layout, acha_particao};
use leanos_store::Error;

/// Dispositivo de blocos da store sobre o SDHCI. LBAs absolutos do cartão (o `Layout` já os traz).
/// Todo acesso passa pela trava do barramento (`SD_BUS`), a mesma do FAT32.
pub struct SdRaw {
    sd: Sdhci,
}

impl SdRaw {
    pub fn novo() -> Option<Self> {
        SD_HANDLE.lock(|h| h.clone()).map(|sd| SdRaw { sd })
    }
}

fn io(_: SdError) -> Error {
    Error::Io
}

impl BlockDev for SdRaw {
    fn read(&mut self, lba: u64, buf: &mut [u8; SETOR]) -> Result<(), Error> {
        if lba >= self.sectors() {
            return Err(Error::Io);
        }
        SD_BUS.lock(|_| self.sd.read_block(lba, buf)).map_err(io)
    }
    fn read_many(&mut self, lba: u64, dest: &mut [u8]) -> Result<(), Error> {
        if lba + (dest.len() / SETOR) as u64 > self.sectors() {
            return Err(Error::Io);
        }
        // CMD18 em pedaços de até 128 setores: a trava segura as IRQs só durante cada pedaço.
        for (i, parte) in dest.chunks_mut(128 * SETOR).enumerate() {
            let l = lba + (i * 128) as u64;
            SD_BUS.lock(|_| self.sd.read_blocks(l, parte)).map_err(io)?;
        }
        Ok(())
    }
    fn write(&mut self, lba: u64, dados: &[u8]) -> Result<(), Error> {
        // Gravar em partes de 64 KiB (o driver aceita até 65535 blocos, mas a trava segura as IRQs).
        for (i, parte) in dados.chunks(128 * SETOR).enumerate() {
            let l = lba + (i * 128) as u64;
            if l + (parte.len() / SETOR) as u64 > self.sectors() {
                return Err(Error::Io);
            }
            SD_BUS.lock(|_| self.sd.write_blocks(l, parte)).map_err(io)?;
        }
        Ok(())
    }
    fn sectors(&self) -> u64 {
        self.sd.capacity_bytes / SETOR as u64
    }
    // O driver só devolve depois do cartão sair de "ocupado" (veja write_blocks): já é uma barreira.
}

fn libera(base: usize, paginas: usize) {
    for i in 0..paginas {
        frame::free(base + i * mm::PAGE_SIZE);
    }
}

struct Estado {
    pacote: &'static [u8],
}

static ESTADO: SpinLock<Option<Estado>> = SpinLock::new(None);

/// O pacote carregado (imutável, 'static), se houver.
#[allow(dead_code)]
pub fn pacote() -> Option<Package<'static>> {
    ESTADO.lock(|e| e.as_ref().map(|e| e.pacote)).and_then(|b| Package::parse(b).ok())
}

/// Layout da região, assim que o superbloco é válido (mesmo sem pacote): a thread dona abre o log por ele.
static LAYOUT: SpinLock<Option<Layout>> = SpinLock::new(None);

#[allow(dead_code)]
pub fn layout() -> Option<Layout> {
    LAYOUT.lock(|l| *l)
}

/// Procura a partição 0xDA, valida o superbloco e carrega o pacote. Retorna uma descrição
/// (também quando não há nada: um cartão sem a partição é normal por enquanto).
pub fn init() -> String {
    let Some(mut dev) = SdRaw::novo() else { return String::from("sem cartao SD") };
    let mut mbr = [0u8; SETOR];
    if dev.read(0, &mut mbr).is_err() {
        return String::from("erro lendo o MBR");
    }
    let Some((inicio, setores)) = acha_particao(&mbr) else {
        return String::from("sem particao 0xDA (regiao crua) no cartao");
    };
    let layout = match Layout::read(&mut dev, inicio) {
        Ok(l) => l,
        Err(e) => return format!("particao 0xDA em {inicio} sem superbloco valido ({e:?}); rode o storepack/gravacao"),
    };
    LAYOUT.lock(|l| *l = Some(layout));
    let desc = format!(
        "regiao crua em {inicio} ({} MiB), log 2x{} KiB",
        setores >> 11,
        layout.log_half / 2
    );
    let total = match layout.tamanho_pacote(&mut dev) {
        Ok(t) => t as usize,
        Err(_) => return format!("{desc}; sem pacote gravado"),
    };
    let paginas = total.div_ceil(mm::PAGE_SIZE).max(1);
    let Some(base) = frame::alloc_contiguous(paginas) else {
        return format!("{desc}; pacote de {} MiB nao cabe na RAM livre", total >> 20);
    };
    // SAFETY: páginas físicas recém-alocadas, mapeadas em identidade (como o heap), de uso exclusivo.
    let buf: &'static mut [u8] = unsafe { core::slice::from_raw_parts_mut(base as *mut u8, total) };
    let t0 = timer::uptime_us();
    if let Err(e) = layout.le_pacote(&mut dev, buf) {
        libera(base, paginas);
        return format!("{desc}; erro lendo o pacote ({e:?})");
    }
    let ms = (timer::uptime_us() - t0) / 1000;
    let buf: &'static [u8] = buf;
    match Package::parse(buf) {
        Ok(p) => {
            let n = p.len();
            ESTADO.lock(|e| *e = Some(Estado { pacote: buf }));
            format!("{desc}; pacote de {} KiB, {n} entradas, lido em {ms} ms", total >> 10)
        }
        Err(e) => {
            libera(base, paginas);
            format!("{desc}; pacote invalido ({e:?})")
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Thread DONA do cartão (docs/STORE.md, seção 5): é a única que mexe no log. Os demais pedem por
// fila; um SD tem uma fila só, então paralelismo não ajudaria e a serialização garante o `seq`
// consecutivo do log. Quem chama nunca toca o cartão: a thread de áudio só enfileira e segue.
// ---------------------------------------------------------------------------------------------

enum Op {
    Put(Vec<u8>, Vec<u8>),
    Delete(Vec<u8>),
    Get(Vec<u8>),
    Compacta,
}

/// Resposta de um pedido: `pronto` vira true depois que `res` foi preenchido.
pub struct Resposta {
    pronto: AtomicBool,
    res: SpinLock<Option<Result<Option<Vec<u8>>, Error>>>,
}

impl Resposta {
    pub fn pronta(&self) -> bool {
        self.pronto.load(Ordering::Acquire)
    }
    /// Tira o resultado (só depois de `pronta()`). `Ok(Some(v))` só no `get`.
    pub fn resultado(&self) -> Option<Result<Option<Vec<u8>>, Error>> {
        if !self.pronta() {
            return None;
        }
        self.res.lock(|r| r.take())
    }
}

struct Pedido {
    op: Op,
    resp: Arc<Resposta>,
}

static FILA: SpinLock<VecDeque<Pedido>> = SpinLock::new(VecDeque::new());
static DONA_ATIVA: AtomicBool = AtomicBool::new(false);

fn enfileira(op: Op) -> Option<Arc<Resposta>> {
    if !DONA_ATIVA.load(Ordering::Acquire) {
        return None;
    }
    let resp = Arc::new(Resposta { pronto: AtomicBool::new(false), res: SpinLock::new(None) });
    FILA.lock(|f| f.push_back(Pedido { op, resp: resp.clone() }));
    Some(resp)
}

/// Pedidos sem esperar (a thread de áudio usa estes). `None` = não há log (sem partição/superbloco).
#[allow(dead_code)]
pub fn put_async(chave: &[u8], valor: &[u8]) -> Option<Arc<Resposta>> {
    enfileira(Op::Put(chave.to_vec(), valor.to_vec()))
}
#[allow(dead_code)]
pub fn delete_async(chave: &[u8]) -> Option<Arc<Resposta>> {
    enfileira(Op::Delete(chave.to_vec()))
}
#[allow(dead_code)]
pub fn get_async(chave: &[u8]) -> Option<Arc<Resposta>> {
    enfileira(Op::Get(chave.to_vec()))
}
#[allow(dead_code)]
pub fn compacta_async() -> Option<Arc<Resposta>> {
    enfileira(Op::Compacta)
}

/// Espera a resposta (SÓ para threads de kernel: dorme com `ksleep`). Não use dentro de syscall.
#[allow(dead_code)]
pub fn espera(r: &Resposta) -> Result<Option<Vec<u8>>, Error> {
    while !r.pronta() {
        crate::task::ksleep(1);
    }
    r.resultado().unwrap_or(Err(Error::Io))
}

/// Há uma thread dona rodando (o log abriu)?
#[allow(dead_code)]
pub fn log_ativo() -> bool {
    DONA_ATIVA.load(Ordering::Acquire)
}

extern "C" fn thread_dona(_: usize) {
    let Some(layout) = layout() else { crate::task::exit_kernel_thread(1) };
    let Some(dev) = SdRaw::novo() else { crate::task::exit_kernel_thread(1) };
    let mut log = match Log::open(dev, layout.log_lba, layout.log_half) {
        Ok(l) => l,
        Err(e) => {
            println!("Armazen.   : log nao abriu ({e:?}); sem presets salvos nesta sessao");
            crate::task::exit_kernel_thread(1)
        }
    };
    let i = log.info;
    println!(
        "Armazen.   : log aberto, {} registros, metade {}, epoca {}{}",
        i.registros,
        i.metade,
        i.epoca,
        if i.descartou_cauda { ", cauda rasgada descartada (queda de energia?)" } else { "" }
    );
    DONA_ATIVA.store(true, Ordering::Release);
    loop {
        let Some(p) = FILA.lock(|f| f.pop_front()) else {
            crate::task::ksleep(2);
            continue;
        };
        let r = match p.op {
            Op::Put(k, v) => log.put(&k, &v).map(|_| None),
            Op::Delete(k) => log.delete(&k).map(|_| None),
            Op::Get(k) => log.get(&k),
            Op::Compacta => log.compacta().map(|_| None),
        };
        p.resp.res.lock(|x| *x = Some(r));
        p.resp.pronto.store(true, Ordering::Release);
    }
}

/// Sobe a thread dona do cartão (chame depois de `task::init_core`). Sem superbloco válido, não faz nada.
pub fn start() {
    if layout().is_none() {
        return;
    }
    if crate::task::spawn_kernel("store", thread_dona, 0).is_none() {
        println!("Armazen.   : sem memoria para a thread do cartao");
    }
    #[cfg(feature = "demo_store")]
    crate::task::spawn_kernel("store-demo", demo_thread, 0);
}

/// Teste de bancada (feature `demo_store`): um contador gravado no log. Se ele continua de onde parou
/// depois de desligar da tomada, o armazenamento persiste. ATENÇÃO: escreve no log do cartão.
#[cfg(feature = "demo_store")]
extern "C" fn demo_thread(_: usize) {
    while !log_ativo() {
        crate::task::ksleep(10);
    }
    let lido = get_async(b"demo/contador").map(|r| espera(&r));
    let n = match lido {
        Some(Ok(Some(v))) if v.len() == 4 => u32::from_le_bytes([v[0], v[1], v[2], v[3]]),
        _ => 0,
    };
    println!("store-demo : contador lido = {n}");
    for k in n + 1..n + 6 {
        let r = put_async(b"demo/contador", &k.to_le_bytes()).map(|r| espera(&r));
        println!("store-demo : gravou {k}: {r:?}");
        crate::task::ksleep(500);
    }
    crate::task::exit_kernel_thread(0)
}
