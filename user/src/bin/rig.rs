//! rig: o player de boards do LeanOS. Toca o pacote que o PluginBoard (modo LeanOS) gera (docs/RIG.md).
//!
//! Uso: `rig [sim] [pasta-do-pacote] [lat=<ms>]`   |   `rig selftest <pasta-de-resultados> [pacotes...]` (autoteste, docs/TESTES.md)
//! Uso (player): `rig [sim] [pasta-do-pacote] [lat=<ms>]`   (padrao: /dados/rig, se tiver rig.txt, senao /rig)
//!   O rig so abre o rig.txt (UMA vez) e roda IO -> cadeia -> IO (decisao do usuario, 2026-12-14): sem MIDI, sem tela, sem presets e sem troca de
//!   board ao vivo. As linhas `midi` do rig.txt sao aceitas e ignoradas. Menu/q volta ao menu (framework). docs/MEMORIA_RIG.md, secao 10.
//!   `block=<16|32|64|128>` troca o bloco do pacote (so para testar); `lat=` e o adiantamento da saida em ms, aceita decimais (padrao 3; abaixo de ~2.4 a saida do Quantum nao volta; 0 = modo normal de 58 ms, sem baixa latencia).
//!   `rig jitter [segundos]`: mede o jitter do sistema (maior intervalo entre voltas de um laco num core
//!   reservado, com e sem a reserva, com carga nos outros cores): decide se o kernel geral basta.
//!   - ao vivo: entrada da Quantum (canal 1 = L, 2 = R) -> cadeia do board atual -> saida (L = R);
//!     toca o primeiro board pronto; Menu volta ao menu.
//!   - `sim`: sem interface de audio; processa um sinal sintetico em cada board e mostra o custo.
//!
//! Cada board e uma cadeia mono: ganho -> gate -> estagios (plugins LOPS e EQ) -> volume. Os plugins sao
//! modulos `.plg` carregados do cartao pelo kernel (docs/LOPS.md). Todos os boards sao montados antes de
//! tocar (nada de ler o cartao ao trocar), e a troca usa um fade de ~20 ms.
//!
//! Compilado hardfloat (aarch64-unknown-none). Veja user/Cargo.toml.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use lops::host::{Instance, Module};
use nam::fx::{Band, BandKind, Eq, Gain, Gate};
use nam::multitaxa::Multitaxa;
use rigpkg::{EqKind, Package, Stage, TaxaDsp};
use ulib::app::{self, App};
use ulib::util::{tick_freq, ticks};
use ulib::{args, print, println, read_file};

ulib::entry!(main);

// ---- alocador simples: um bloco fixo no .bss, sem liberar nada --------------------------

const HEAP_SIZE: usize = 56 << 20;

#[repr(align(64))]
struct Heap(UnsafeCell<[u8; HEAP_SIZE]>);
unsafe impl Sync for Heap {}
static HEAP: Heap = Heap(UnsafeCell::new([0; HEAP_SIZE]));
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Bump;
unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let mut cur = NEXT.load(Ordering::Relaxed);
        loop {
            let start = (cur + l.align() - 1) & !(l.align() - 1);
            let end = start + l.size();
            if end > HEAP_SIZE {
                return core::ptr::null_mut();
            }
            match NEXT.compare_exchange(cur, end, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return unsafe { (HEAP.0.get() as *mut u8).add(start) },
                Err(c) => cur = c,
            }
        }
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}
#[global_allocator]
static ALLOC: Bump = Bump;

// ---- host dos plugins LOPS ---------------------------------------------------------------

unsafe extern "C" fn h_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe { alloc::alloc::alloc(Layout::from_size_align_unchecked(size, align)) }
}
unsafe extern "C" fn h_free(p: *mut u8, size: usize, align: usize) {
    unsafe { alloc::alloc::dealloc(p, Layout::from_size_align_unchecked(size, align)) }
}
unsafe extern "C" fn h_log(msg: *const u8, len: usize) {
    let s = unsafe { core::slice::from_raw_parts(msg, len) };
    println!("[plugin] {}", core::str::from_utf8(s).unwrap_or("?"));
}
unsafe extern "C" fn h_uptime() -> u64 {
    ulib::uptime_ms() * 1000
}
static HOST: lops::HostApi = lops::HostApi { abi: lops::ABI_VERSION, alloc: h_alloc, free: h_free, log: h_log, uptime_us: h_uptime };

/// Tamanho do bloco do pacote (16, 32, 64 ou 128); fixado ao ler o rig.txt, antes de montar os boards.
static BLK: AtomicUsize = AtomicUsize::new(64);
/// `block=N` na linha de comando: troca o bloco do pacote (para testar tamanhos diferentes sem editar o rig.txt).
static BLK_OVERRIDE: AtomicUsize = AtomicUsize::new(0);
/// `cadeia=vazia|ganho` (campanha de frequencia/bloco, docs/RIG.md 13.7): 0 = cadeia do pacote; 1 = S1 cadeia vazia (so a copia do bloco, sem ganho nem EQ);
/// 2 = S2 ganho unitario (um unico estagio de ganho 1.0, sem EQ).
static CADEIA: AtomicUsize = AtomicUsize::new(0);
/// `porta_ms=N` (modo MALHA; lb1r 2026-12-09): a porta fica aberta N ms (em TEMPO, igual nas 3 taxas) depois do clique; 0 = 96 quadros
/// (o de sempre: 2 ms a 48 kHz, 0,5 ms a 192 kHz). IR com pre-atraso (3.3: 2,4 ms) ou subida lenta (3.5) saia toda depois da porta
/// fechar e o 2o retorno nunca vinha (lb1 #0228). Guardado em us.
static PORTA_US: AtomicUsize = AtomicUsize::new(0);
/// `saida_db=N` (modo MALHA; lb1r): ganho de MEDIDA depois da cadeia e do volume (nao e plugin; custo ~0; a integridade compara antes
/// dele). Para a cadeia vazia: a malha fisica perde ~23 dB e o 2o retorno em 0 dB ficaria abaixo do limiar do kernel (-42,9 dBFS).
static SAIDA_G: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0x3f80_0000); // 1.0f32

/// Uma abertura da porta do modo MALHA (lb1r): SAIDA da cadeia (pico, quadro do pico, 1o quadro acima de -42,9 dBFS) e ENTRADA depois
/// de >= 0,5 ms de silencio que se seguiu ao 1o retorno (a MESMA regra do detector do kernel): o 2o retorno visto pelo rig (maior pico
/// na janela armada, 1o quadro acima de -42,9 dBFS e pico no 1 ms seguinte). Quadros contados da abertura; u32::MAX = nunca.
/// Com `porta_ms`, a porta FECHA assim que o rig ve o 2o retorno chegar (+1 ms): sem realimentar a malha pelo resto da porta.
#[derive(Clone, Copy)]
struct Abert {
    pk: f32,
    q_pk: u32,
    q_lim: u32,
    q: u32,
    in_max: f32,
    in_cruza: u32,
    in_pk: f32,
    quieto: u32,
    armado: bool,
}

impl Abert {
    const NOVA: Abert = Abert { pk: 0.0, q_pk: u32::MAX, q_lim: u32::MAX, q: 0, in_max: 0.0, in_cruza: u32::MAX, in_pk: 0.0, quieto: 0, armado: false };
}

/// Teto do ganho de medida: -3,1 dBFS (0,70), abaixo do proprio clique do kernel (6 000 000 = -2,9 dBFS); satura, sem wrap.
const SAIDA_TETO: f32 = 0.70;

/// dBFS de uma amplitude (1.0 = 0 dBFS; acima de 1 = clip), sem libm.
fn db_amp(x: f32) -> f32 {
    ulib::audio::dbfs((x.clamp(0.0, 255.0) * 8_388_607.0) as u32)
}

/// `saida=original` (decisao do usuario 2026-12-09 10:00): a cadeia roda inteira em cada bloco (custo, prazo e temporizacao iguais),
/// mas o que vai para a saida e a COPIA DA ENTRADA daquele bloco, escrita no mesmo instante em que o processado seria escrito (depois
/// do process_block). O processado passa por `black_box` (o compilador nao elimina a cadeia) e e descartado. O round trip passa a nao
/// depender do som da cadeia (pre-atraso de IR, nivel, forma); o atraso ALGORITMICO da cadeia (pre-atraso, reamostrador) nao entra.
static SAIDA_ORIG: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Quadros de porta aberta no modo MALHA (`porta_ms`, senao 96).
fn porta_q() -> usize {
    match PORTA_US.load(Ordering::Relaxed) {
        0 => 96,
        us => ((us as u64 * hz() as u64) / 1_000_000).max(1) as usize,
    }
}
/// `fila=N` (laboratorio, docs/RIG.md 13.7): profundidade da fila do modo tardio em pacotes (0 = padrao do kernel, 32; o kernel impoe lead + 2 como piso).
static FILA: AtomicUsize = AtomicUsize::new(0);
/// `dreno=0` (so para reproduzir o #0166): NAO descarta a captura acumulada antes do laco. Padrao 1: o rig comeca do "agora" (docs/RIG.md 13.10).
static DRENO: AtomicUsize = AtomicUsize::new(1);
/// Fase bloco x pacote (campanha, docs/RIG.md 13.7): leituras da captura por (quadros lidos mod 6): 0 = multiplo de um pacote nominal de 125 us (6 quadros).
/// Mostra se o fluxo entrega pacotes na quantidade nominal; `RD_N` = quadros lidos no total.
static RD_MOD: [core::sync::atomic::AtomicU64; 6] = [const { core::sync::atomic::AtomicU64::new(0) }; 6];
static RD_N: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Quadros por leitura da captura (indice = quadros, 63 = 63 ou mais), contados a partir do dreno: o "bloco" que o modo variavel processaria
/// (docs/DSP_BLOCO_VARIAVEL.md). Uma leitura pode juntar mais de um pacote se o laco atrasou.
static RD_HIST: [core::sync::atomic::AtomicU64; 64] = [const { core::sync::atomic::AtomicU64::new(0) }; 64];

/// `bloco=fixo|var|ab` (P2, docs/DSP_BLOCO_VARIAVEL.md): 0 = S1, bloco fixo de `blk()` quadros (espera o bloco fechar); 1 = S2, bloco VARIAVEL:
/// processa tudo o que a captura entregou (o N efetivo do pacote, ou mais de um pacote se o laco atrasou), ate `VMAX` quadros por chamada.
/// O motor e o MESMO nos dois (o laco do `pump` com o tamanho como parametro); `ab` alterna S1/S2 dentro da mesma abertura do fluxo (varre).
static BLOCO: AtomicUsize = AtomicUsize::new(0);
/// Maior bloco do modo variavel (quadros): os buffers do laco sao pre-alocados para isso (sem alocacao no caminho critico).
const VMAX: usize = 512;
/// Atraso sintetico da cadeia (item 7 do P2, docs/DSP_BLOCO_VARIAVEL.md), em NANOSSEGUNDOS por chamada da cadeia: espera ocupada no
/// contador (spin_loop, sem syscall, sem desligar interrupcoes, so no nucleo do audio) dentro do `process_block`, entao entra no custo
/// medido por bloco (histograma e violacoes) e no [T5-T4] do traco. Custo FIXO por chamada (no S2 a chamada pode juntar mais de um pacote).
static ATRASO_NS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// `atraso_por=quadro` (P2d, H3 do #0182): o atraso vale por MICROQUADRO e cada chamada espera atraso x n / N (custo proporcional aos
/// quadros, como uma cadeia real); sem a opcao o atraso e fixo por chamada.
static ATRASO_PROP: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// `crit=mf` (P2d, H2 do #0182): o passo so e instavel por violacao do MICROQUADRO (custo > max(n, N) / taxa). A violacao antiga
/// (custo > n / taxa) segue contada e informada, mas no S2 ela dispara em chamadas de 1 quadro (10,4 us a 96 kHz).
static CRIT_MF: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// Quadros por bloco EXECUTADO no laco (indice = quadros, 63 = 63 ou mais), desde o dreno: a distribuicao dos blocos do DSP (item 10).
static BL_HIST: [core::sync::atomic::AtomicU64; 64] = [const { core::sync::atomic::AtomicU64::new(0) }; 64];

fn blk() -> usize {
    BLK.load(Ordering::Relaxed)
}
/// Distribuicao de um histograma de quadros (`quadros:contagem`, so os nao nulos); N/A se vazio.
fn dist_txt(h: &[core::sync::atomic::AtomicU64; 64]) -> String {
    let mut d = String::new();
    for (q, c) in h.iter().enumerate() {
        let c = c.load(Ordering::Relaxed);
        if c > 0 {
            d.push_str(&format!("{}{q}{}:{c}", if d.is_empty() { "" } else { " " }, if q == 63 { "+" } else { "" }));
        }
    }
    if d.is_empty() { String::from("N/A") } else { d }
}
fn zera_dist(h: &[core::sync::atomic::AtomicU64; 64]) {
    for c in h.iter() {
        c.store(0, Ordering::Relaxed);
    }
}
/// So com `cadeia=vazia|ganho`: os plugins da cadeia do pacote ainda sao de bloco fixo (itens 7/13 adiados), entao fora disso o S2 nao liga.
fn bloco_var() -> bool {
    BLOCO.load(Ordering::Relaxed) == 1 && s2_possivel()
}
/// O S2 (bloco variavel) e possivel: cadeia vazia/ganho, ou `cadeia=pacote` sem plugin de bloco fixo (FLAG_BLOCK_IS_ARG ou bloco
/// declarado: o host recusa n != bloco, ex. nam e ir hoje). Senao o passo pedido como S2 roda fixo e sai rotulado `bloco s2na`.
fn s2_possivel() -> bool {
    CADEIA.load(Ordering::Relaxed) != 0 || (VAR_PACOTE.load(Ordering::Relaxed) && !FIXO_NA_CADEIA.load(Ordering::Relaxed))
}
/// Algum plugin montado exige bloco exato (ver `s2_possivel`).
static FIXO_NA_CADEIA: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// Maior latencia DECLARADA (amostras, ABI v2 `get_latency` ou descritor v1) entre os boards montados: o `vivo malha varre` a registra por
/// passo (`INFO varre_latencia`) para o autoconf somar ao round trip medido da cadeia completa (P0c). O IR em bloco alinhado (Hib) declara 0.
static LAT_DECL: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
/// `cadeia=pacote` (degraus da cadeia do autoconf, docs/AUTOCONFIG_PROPOSTA.md): o S2 (bloco variavel) liga TAMBEM com a cadeia do
/// pacote (plugins de verdade). Cada chamada da cadeia leva o que chegou, ate `blk()` quadros (o max_block com que os plugins foram
/// criados; o ABI do LOPS aceita n <= max_block). Plugin que exige bloco exato recusa o bloco (Instance::process da erro).
static VAR_PACOTE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// `pacote=<pasta>` no `rig vivo`: carrega o pacote dessa pasta (no lugar de `passa`, /pb ou /rig).
fn pacote_de(extra: &[String]) -> Option<String> {
    extra.iter().find_map(|a| a.strip_prefix("pacote=")).filter(|d| ulib::fs::stat(&join(d, "rig.txt")).is_some()).map(String::from)
}
/// Capacidade dos buffers do laco (quadros): o maior entre o bloco fixo e o maior bloco variavel.
fn cap() -> usize {
    blk().max(VMAX)
}
const RATE: f32 = 48000.0;
/// Taxa do fluxo em uso (Hz), lida do kernel no inicio (`audio_info`); 48 kHz sem aparelho. So para converter quadros em tempo nos relatorios
/// e no prazo do bloco (o DSP da cadeia do pacote segue em 48 kHz; a cadeia vazia nao depende da taxa). docs/RIG.md 13.11
static TAXA_HZ: AtomicUsize = AtomicUsize::new(48_000);
/// `rig sim ... tempo=S`: depois da medida de N blocos, cada board roda mais S segundos so contando/datando os blocos >= 40 ms (H-tempo, item 7)
static SIM_TEMPO_S: AtomicUsize = AtomicUsize::new(0);
fn hz() -> usize {
    TAXA_HZ.load(Ordering::Relaxed)
}
// ---- pacote em memoria -------------------------------------------------------------------

/// Junta a pasta do pacote com um caminho relativo.
fn join(dir: &str, rel: &str) -> String {
    // caminho absoluto no pacote (ex.: `module com.leanos.octave /plugins/octavesp.plg`) vale como esta
    if rel.starts_with('/') {
        return rel.to_string();
    }
    format!("{}/{}", dir.trim_end_matches('/'), rel)
}

/// Le um arquivo inteiro (ate `limit` bytes) num Vec.
fn read_all(path: &str, buf: &mut Vec<u8>) -> Result<usize, String> {
    let n = read_file(path, buf).ok_or_else(|| format!("{path}: nao achei o arquivo"))?;
    if n == buf.len() {
        return Err(format!("{path}: grande demais (limite {} KiB)", buf.len() / 1024));
    }
    Ok(n)
}

/// Um modulo `.plg` ja carregado (cada um e carregado uma vez por processo).
struct Mods {
    list: Vec<(String, Module)>,
}

impl Mods {
    fn get(&mut self, pkg: &Package, dir: &str, id: &str) -> Result<usize, String> {
        if let Some(i) = self.list.iter().position(|(k, _)| k == id) {
            return Ok(i);
        }
        let path = match pkg.modules.iter().find(|m| m.id == id) {
            Some(m) => join(dir, &m.path),
            None => format!("/plugins/{}.plg", id.rsplit('.').next().unwrap_or(id)),
        };
        let entry = ulib::plugin_load(&path).ok_or_else(|| format!("{path}: o kernel nao carregou o modulo (veja dmesg)"))?;
        let f: extern "C" fn() -> *const lops::PluginTable = unsafe { core::mem::transmute(entry) };
        let m = unsafe { Module::from_table(f()) }.map_err(|e| format!("{path}: modulo recusado ({e:?})"))?;
        if m.desc.id != id {
            return Err(format!("{path}: e o plugin {}, nao {id}", m.desc.id));
        }
        self.list.push((id.to_string(), m));
        Ok(self.list.len() - 1)
    }
}

enum Rt {
    /// O plugin e os nomes dos parametros (para os controles MIDI `param`).
    Plug(Instance, Vec<String>),
    Eq(Eq),
}

/// Estagios em serie nas `n` primeiras amostras de `a` (resultado em `a`; `b` e o rascunho).
fn estagios(stages: &mut [Rt], a: &mut Vec<f32>, b: &mut Vec<f32>, n: usize) {
    for s in stages {
        match s {
            Rt::Plug(p, _) => {
                p.process(&a[..n], &mut b[..n]).unwrap();
                core::mem::swap(a, b);
            }
            Rt::Eq(e) => e.process(&mut a[..n]),
        }
    }
}

/// A cadeia montada de um board.
struct BoardRt {
    name: String,
    in_gain: Gain,
    gate: Option<Gate>,
    stages: Vec<Rt>,
    volume: Gain,
    a: Vec<f32>,
    b: Vec<f32>,
    /// Latencia declarada somada dos plugins do board, em amostras (`Instance::latency`: ABI v2 dinamica, v1 do descritor), medida na montagem.
    /// Com `taxa_dsp` (multitaxa) ja em amostras do FLUXO: plugins x razao + o reamostrador.
    latency: u32,
    /// Multitaxa (`taxa_dsp 48000` com o fluxo a 96/192 kHz, docs/MULTITAXA.md §10): o host desce para 48 kHz, roda a cadeia em `lo` e sobe.
    mt: Option<Multitaxa>,
    lo: Vec<f32>,
    /// maior bloco do fluxo por chamada (quadros)
    nmax: usize,
    /// Como o board roda (linha INFO do `rig sim`): taxa dos plugins, do fluxo e o reamostrador.
    dsp_txt: String,
    /// Ramos em PARALELO (`ramo` no rig.txt; linha de base 2026-12-08): faixas [inicio, fim) de `stages`, uma por ramo.
    /// Vazio = serie. Cada ramo recebe a mesma entrada (`x0`), as saidas somam em `acc` e saem divididas pelo numero de
    /// ramos. Mesma thread e mesmo bloco: nao acrescenta latencia (so custo).
    ramos: Vec<(usize, usize)>,
    x0: Vec<f32>,
    acc: Vec<f32>,
    /// `threads 2` (fase 3 da linha de base, 2026-12-09): a 2a metade dos ramos roda na thread auxiliar (fork-join no MESMO bloco).
    aux: Option<Aux>,
}

/// Metade dos ramos que a thread auxiliar processa, com buffers proprios (nada compartilhado com a principal alem de `x0`, so lido).
struct Aux {
    ramos: Vec<(usize, usize)>,
    a: Vec<f32>,
    b: Vec<f32>,
    acc: Vec<f32>,
}

/// Um pedido da principal para a auxiliar: ponteiros validos ate a principal ver DONE (ela espera antes de sair de `cadeia_a`).
struct JobRamos {
    stages: *mut Rt,
    aux: *mut Aux,
    x0: *const f32,
    n: usize,
}

// ---- fork-join de 2 threads (fase 3 da linha de base) -------------------------------------------------------------
// Sem pipeline: a principal publica o bloco (GEN), roda a sua metade dos ramos, espera a auxiliar (DONE) e soma. O bloco sai na
// MESMA chamada: nenhum bloco de bufferizacao a mais. Escalonador e afinidade do kernel intocados: as 2 threads ficam livres nos
// nucleos; o nucleo de cada uma em cada bloco e contado (ulib::cpu) e sai na linha `INFO threads`.
static FJ_JOB: core::sync::atomic::AtomicPtr<JobRamos> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
static FJ_GEN: AtomicU64 = AtomicU64::new(0);
static FJ_DONE: AtomicU64 = AtomicU64::new(0);
static FJ_ON: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static FJ_CORE_AUX: AtomicU64 = AtomicU64::new(0);
static FJ_NUC_P: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static FJ_NUC_A: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static FJ_MESMO: AtomicU64 = AtomicU64::new(0);
static FJ_BLOCOS: AtomicU64 = AtomicU64::new(0);
static FJ_STK: ulib::thread::Stack<131072> = ulib::thread::Stack::new();

/// Espera ativa curta e cede o nucleo depois (se as 2 threads cairem no mesmo nucleo, a outra roda).
fn fj_espera(cond: impl Fn() -> bool) {
    let mut k = 0u32;
    while !cond() {
        k = k.wrapping_add(1);
        if k & 0x3ff == 0 {
            ulib::yield_now();
        } else {
            core::hint::spin_loop();
        }
    }
}

/// Thread auxiliar: um pedido por geracao; roda os ramos dela a partir de `x0` e soma em `aux.acc`.
fn fj_trabalho(_: usize) {
    let mut visto = 0u64;
    loop {
        fj_espera(|| FJ_GEN.load(Ordering::Acquire) != visto);
        visto = FJ_GEN.load(Ordering::Acquire);
        let j = FJ_JOB.load(Ordering::Acquire);
        if !j.is_null() {
            // SAFETY: a principal so reusa stages/aux/x0 depois de ver FJ_DONE == visto; os ramos da auxiliar sao faixas disjuntas
            unsafe {
                let j = &*j;
                let aux = &mut *j.aux;
                let n = j.n;
                let x0 = core::slice::from_raw_parts(j.x0, n);
                aux.acc[..n].fill(0.0);
                for &(i, f) in &aux.ramos {
                    aux.a[..n].copy_from_slice(x0);
                    let st = core::slice::from_raw_parts_mut(j.stages.add(i), f - i);
                    estagios(st, &mut aux.a, &mut aux.b, n);
                    for (s, v) in aux.acc[..n].iter_mut().zip(aux.a[..n].iter()) {
                        *s += *v;
                    }
                }
            }
            FJ_CORE_AUX.store(ulib::cpu(), Ordering::Relaxed);
        }
        FJ_DONE.store(visto, Ordering::Release);
    }
}

/// Linha `INFO threads` (so com `threads 2` ativo): blocos em fork-join e o nucleo observado de cada thread.
fn fj_texto() -> Option<String> {
    if !FJ_ON.load(Ordering::Relaxed) {
        return None;
    }
    let c = |v: &[AtomicU64; 4]| v.iter().map(|x| x.load(Ordering::Relaxed).to_string()).collect::<Vec<_>>().join("/");
    Some(format!("2 threads (fork-join, sem pipeline): {} blocos; nucleo da principal c0/c1/c2/c3 = {}; da auxiliar = {}; as 2 no mesmo nucleo em {} blocos",
        FJ_BLOCOS.load(Ordering::Relaxed), c(&FJ_NUC_P), c(&FJ_NUC_A), FJ_MESMO.load(Ordering::Relaxed)))
}

impl BoardRt {
    fn process(&mut self, input: &[f32], out: &mut [f32]) {
        match CADEIA.load(Ordering::Relaxed) {
            1 => {
                out.copy_from_slice(input);
                return;
            }
            2 => {
                for (o, x) in out.iter_mut().zip(input.iter()) {
                    *o = *x * core::hint::black_box(1.0f32);
                }
                return;
            }
            _ => {}
        }
        // n quadros (S1: sempre blk(); S2 com `cadeia=pacote`: 1..=blk())
        let n = input.len().min(self.nmax);
        if let Some(mut mt) = self.mt.take() {
            // multitaxa: desce (0 a blk/razao amostras a 48 kHz), a cadeia inteira nelas, sobe as n amostras do fluxo (sem buffer extra)
            let mut lo = core::mem::take(&mut self.lo);
            let nb = mt.desce(&input[..n], &mut lo);
            self.cadeia(&mut lo[..nb]);
            mt.sobe(&lo[..nb], &mut out[..n]);
            self.lo = lo;
            self.mt = Some(mt);
            return;
        }
        self.a[..n].copy_from_slice(&input[..n]);
        self.cadeia_a(n);
        out[..n].copy_from_slice(&self.a[..n]);
    }

    /// A cadeia em `buf` (no lugar), via `a`/`b`.
    fn cadeia(&mut self, buf: &mut [f32]) {
        let n = buf.len().min(self.a.len());
        if n == 0 {
            return;
        }
        self.a[..n].copy_from_slice(&buf[..n]);
        self.cadeia_a(n);
        buf[..n].copy_from_slice(&self.a[..n]);
    }

    /// A cadeia nas `n` primeiras amostras de `a` (resultado em `a`).
    fn cadeia_a(&mut self, n: usize) {
        self.in_gain.process(&mut self.a[..n]);
        if let Some(g) = &mut self.gate {
            g.process(&mut self.a[..n]);
        }
        if self.ramos.is_empty() {
            estagios(&mut self.stages, &mut self.a, &mut self.b, n);
        } else {
            // paralelo: cada ramo parte da mesma entrada; soma das saidas / numero de ramos (buffers pre-alocados, nada aloca)
            self.x0[..n].copy_from_slice(&self.a[..n]);
            self.acc[..n].fill(0.0);
            let mut job = None;
            if let Some(aux) = &mut self.aux {
                let mut j = JobRamos { stages: self.stages.as_mut_ptr(), aux: aux as *mut Aux, x0: self.x0.as_ptr(), n };
                FJ_JOB.store(&mut j as *mut JobRamos, Ordering::Release);
                job = Some((FJ_GEN.fetch_add(1, Ordering::AcqRel) + 1, j));
            }
            for &(i, f) in &self.ramos {
                self.a[..n].copy_from_slice(&self.x0[..n]);
                estagios(&mut self.stages[i..f], &mut self.a, &mut self.b, n);
                for (s, v) in self.acc[..n].iter_mut().zip(self.a[..n].iter()) {
                    *s += *v;
                }
            }
            let mut nr = self.ramos.len();
            if let (Some((g, _j)), Some(aux)) = (&job, &self.aux) {
                // join: a principal espera a auxiliar no MESMO bloco e soma a metade dela
                let cp = ulib::cpu();
                fj_espera(|| FJ_DONE.load(Ordering::Acquire) == *g);
                let ca = FJ_CORE_AUX.load(Ordering::Relaxed);
                FJ_NUC_P[(cp & 3) as usize].fetch_add(1, Ordering::Relaxed);
                FJ_NUC_A[(ca & 3) as usize].fetch_add(1, Ordering::Relaxed);
                if cp == ca {
                    FJ_MESMO.fetch_add(1, Ordering::Relaxed);
                }
                FJ_BLOCOS.fetch_add(1, Ordering::Relaxed);
                for (s, v) in self.acc[..n].iter_mut().zip(aux.acc[..n].iter()) {
                    *s += *v;
                }
                nr += aux.ramos.len();
            }
            let k = 1.0 / nr as f32;
            for (o, s) in self.a[..n].iter_mut().zip(self.acc[..n].iter()) {
                *o = *s * k;
            }
        }
        self.volume.process(&mut self.a[..n]);
    }

    fn reset(&mut self) {
        self.in_gain.snap();
        self.volume.snap();
        if let Some(g) = &mut self.gate {
            g.reset();
        }
        if let Some(m) = &mut self.mt {
            m.reset();
        }
        for s in &mut self.stages {
            match s {
                Rt::Plug(p, _) => p.reset(),
                Rt::Eq(e) => e.reset(),
            }
        }
    }
}

fn band_kind(k: EqKind) -> BandKind {
    match k {
        EqKind::HighPass => BandKind::HighPass,
        EqKind::LowPass => BandKind::LowPass,
        EqKind::LowShelf => BandKind::LowShelf,
        EqKind::HighShelf => BandKind::HighShelf,
        EqKind::Peak => BandKind::Peak,
    }
}

/// Monta um board: cria os plugins, aplica parametros e entrega os arquivos (assets).
fn build_board(def: &rigpkg::Board, pkg: &Package, dir: &str, mods: &mut Mods, fbuf: &mut Vec<u8>) -> Result<BoardRt, String> {
    let mut stages = Vec::new();
    let mut latency = 0u32;
    // taxa dos plugins e reamostrador do host (multitaxa, docs/MULTITAXA.md §10). Legado: 48 kHz sempre (so correto com o fluxo a 48 kHz).
    let fluxo = hz() as u32;
    let (rate, mt): (f32, Option<Multitaxa>) = match pkg.taxa_dsp {
        TaxaDsp::Legado => (RATE, None),
        TaxaDsp::Fluxo => (fluxo as f32, None),
        TaxaDsp::Baixa { .. } if fluxo == 48000 => (RATE, None),
        TaxaDsp::Baixa { qualidade } if fluxo == 96000 || fluxo == 192000 => {
            let mt = Multitaxa::new((fluxo / 48000) as usize, qualidade as u32);
            if blk() % mt.razao() != 0 {
                return Err(format!("taxa_dsp 48000: bloco de {} quadros nao e multiplo da razao {} (fluxo a {fluxo} Hz)", blk(), mt.razao()));
            }
            (RATE, Some(mt))
        }
        TaxaDsp::Baixa { .. } => return Err(format!("taxa_dsp 48000: fluxo a {fluxo} Hz (so 48/96/192 kHz)")),
    };
    let razao = mt.as_ref().map_or(1, |m| m.razao());
    // bloco dos plugins: com o reamostrador, no maximo blk()/razao amostras a 48 kHz por chamada (blk multiplo da razao)
    let pblk = blk() / razao;
    for st in &def.stages {
        match st {
            Stage::Eq(e) => stages.push(Rt::Eq(Eq::new(rate, &[Band { kind: band_kind(e.kind), freq: e.freq, gain_db: e.gain_db, q: e.q }]))),
            Stage::Plugin(p) => {
                let mi = mods.get(pkg, dir, &p.id).map_err(|e| format!("linha {}: {e}", p.line))?;
                let m = &mods.list[mi].1;
                let mut inst = m.instance(&HOST, rate, pblk as u32).map_err(|e| format!("linha {}: {}: nao criou a instancia a {rate:.0} Hz, bloco {pblk} ({e:?})", p.line, p.id))?;
                if m.desc.block != 0 || m.desc.block_is_arg {
                    FIXO_NA_CADEIA.store(true, Ordering::Relaxed);
                }
                // parametros primeiro, assets depois
                for (k, v) in &p.args {
                    if let Some(i) = m.desc.params.iter().position(|d| &d.name == k) {
                        let val: f32 = v.parse().map_err(|_| format!("linha {}: {k}={v} nao e um numero", p.line))?;
                        inst.set_param(i as u32, val).map_err(|e| format!("linha {}: {k}: {e:?}", p.line))?;
                    } else if !m.desc.assets.iter().any(|a| &a.name == k) {
                        return Err(format!("linha {}: {}: chave desconhecida \"{k}\"", p.line, p.id));
                    }
                }
                for (k, v) in &p.args {
                    if let Some(i) = m.desc.assets.iter().position(|a| &a.name == k) {
                        let path = join(dir, v);
                        let n = read_all(&path, fbuf).map_err(|e| format!("linha {}: {e}", p.line))?;
                        inst.load_asset(i as u32, &fbuf[..n]).map_err(|e| format!("linha {}: {path}: o plugin recusou o arquivo ({e:?})", p.line))?;
                    }
                }
                latency += inst.latency();
                stages.push(Rt::Plug(inst, m.desc.params.iter().map(|d| d.name.clone()).collect()));
            }
        }
    }
    let gate = def.gate.map(|g| Gate::new(rate, g.open_db, g.hyst_db, g.attack_ms, g.hold_ms, g.release_ms, g.floor_db));
    let dsp_txt = match (&pkg.taxa_dsp, &mt) {
        (TaxaDsp::Legado, _) => format!("legado: plugins criados a 48000 Hz, fluxo a {fluxo} Hz (so correto a 48 kHz)"),
        (_, Some(m)) => format!("multitaxa: fluxo a {fluxo} Hz, plugins a 48000 Hz com bloco de ate {pblk}, reamostrador do host q{} ({} taps, ida e volta {} amostras do fluxo = {:.1} us + fase de 0 a {} amostras)",
            match pkg.taxa_dsp { TaxaDsp::Baixa { qualidade } => qualidade, _ => 0 }, m.taps(), m.latencia(), m.latencia() as f64 * 1e6 / fluxo as f64, m.razao() - 1),
        _ => format!("nativo: plugins e fluxo a {rate:.0} Hz, bloco {pblk}"),
    };
    let latency = latency * razao as u32 + mt.as_ref().map_or(0, |m| m.latencia() as u32);
    let mut b = BoardRt {
        name: def.name.clone(),
        in_gain: Gain::new(rate, def.in_gain, 10.0),
        gate,
        stages,
        volume: Gain::new(rate, def.volume, 10.0),
        a: vec![0.0; pblk.max(1)],
        b: vec![0.0; pblk.max(1)],
        latency,
        lo: vec![0.0; pblk.max(1)],
        mt,
        nmax: blk(),
        dsp_txt,
        ramos: if def.ramos.is_empty() {
            Vec::new()
        } else {
            let mut ini = vec![0usize];
            ini.extend(def.ramos.iter().copied());
            let mut fim: Vec<usize> = def.ramos.clone();
            fim.push(def.stages.len());
            ini.into_iter().zip(fim).collect()
        },
        x0: vec![0.0; pblk.max(1)],
        acc: vec![0.0; pblk.max(1)],
        aux: None,
    };
    if pkg.threads == 2 && b.ramos.len() >= 2 {
        // a principal fica com a 1a metade (arredondada para cima), a auxiliar com o resto
        let meio = b.ramos.len().div_ceil(2);
        let resto = b.ramos.split_off(meio);
        if !FJ_ON.swap(true, Ordering::AcqRel) && ulib::thread::spawn(&FJ_STK, fj_trabalho, 0).is_none() {
            FJ_ON.store(false, Ordering::Release);
            return Err(String::from("threads 2: nao consegui criar a thread auxiliar"));
        }
        b.aux = Some(Aux { ramos: resto, a: vec![0.0; pblk.max(1)], b: vec![0.0; pblk.max(1)], acc: vec![0.0; pblk.max(1)] });
    }
    LAT_DECL.fetch_max(latency, core::sync::atomic::Ordering::Relaxed);
    b.reset();
    Ok(b)
}

/// Carrega o pacote de `dir`: le e valida o rig.txt, monta os boards. Boards com erro ficam `None`.
struct Loaded {
    pkg: Package,
    boards: Vec<Option<BoardRt>>,
    problems: Vec<String>,
}

/// `estagio=1|2` (so `rig vivo`): le `rig_e1.txt`/`rig_e2.txt` da pasta do pacote no lugar de `rig.txt` (cadeia parcial para achar a divergencia de pico).
static RIG_ALT: AtomicUsize = AtomicUsize::new(0);

fn load_package(dir: &str) -> Result<Loaded, String> {
    let mut text = vec![0u8; 256 * 1024];
    let alt = RIG_ALT.load(Ordering::Relaxed);
    let rig_txt = if alt == 0 { String::from("rig.txt") } else { format!("rig_e{alt}.txt") };
    let n = read_all(&join(dir, &rig_txt), &mut text)?;
    let text = core::str::from_utf8(&text[..n]).map_err(|_| "rig.txt nao e UTF-8".to_string())?;
    let parsed = rigpkg::parse(text);
    let mut problems: Vec<String> = parsed.errors.iter().map(|e| format!("rig.txt linha {}: {}", e.line, e.msg)).collect();
    let mut pkg = parsed.package.ok_or_else(|| problems.join("; "))?;
    let ov = BLK_OVERRIDE.load(Ordering::Relaxed);
    if ov != 0 {
        pkg.block = ov as u32;
    }
    // blocos fora do contrato (48, 256, 512) so por `block=` na linha de comando (campanha de latencia, docs/RIG.md 13.2): o contrato do rig.txt segue 16/32/64/128
    let extra_blk = ov != 0 && matches!(pkg.block, 6 | 11 | 12 | 18 | 22 | 24 | 36 | 48 | 96 | 192 | 256 | 384 | 512);
    if matches!(pkg.block, 16 | 32 | 64 | 128) || extra_blk {
        BLK.store(pkg.block as usize, Ordering::Relaxed);
    }
    let issues = rigpkg::check(&pkg);
    let mut bad_board = vec![false; pkg.boards.len()];
    for i in &issues {
        if extra_blk && i.severity == rigpkg::Severity::Error && i.msg.starts_with("block ") {
            continue;
        }
        // medida com `block=` na linha de comando (linha de base 2026-12-08: as cadeias x8 SAO o limite a medir): o custo ESTIMADO
        // acima da meta vira aviso, a cadeia roda e o custo medido decide
        if extra_blk && i.severity == rigpkg::Severity::Error && i.msg.contains("custo estimado") {
            problems.push(format!("aviso (medida, block={ov}): {}", i.msg));
            continue;
        }
        let tag = if i.severity == rigpkg::Severity::Error { "erro" } else { "aviso" };
        problems.push(format!("{tag}: {}", i.msg));
        if i.severity == rigpkg::Severity::Error {
            match i.board {
                Some(b) => bad_board[b] = true,
                None => return Err(format!("pacote recusado: {}", i.msg)),
            }
        }
    }
    let mut mods = Mods { list: Vec::new() };
    let mut fbuf = vec![0u8; 4 << 20];
    let mut boards = Vec::new();
    for (i, def) in pkg.boards.iter().enumerate() {
        if bad_board[i] {
            boards.push(None);
            continue;
        }
        match build_board(def, &pkg, dir, &mut mods, &mut fbuf) {
            Ok(b) => boards.push(Some(b)),
            Err(e) => {
                problems.push(format!("board \"{}\": {e}", def.name));
                boards.push(None);
            }
        }
    }
    Ok(Loaded { pkg, boards, problems })
}

fn find_package() -> String {
    for d in ["/dados/rig", "/rig"] {
        let mut b = vec![0u8; 16];
        if read_file(&join(d, "rig.txt"), &mut b).is_some() {
            return d.to_string();
        }
    }
    "/rig".to_string()
}

// ---- sinais e conversoes -----------------------------------------------------------------

/// Sinal de teste deterministico (serra + ruido), sem libm.
fn test_signal(n: usize) -> Vec<f32> {
    let mut s = 12345u32;
    (0..n)
        .map(|i| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((s >> 8) as f32 / 8_388_608.0 - 1.0) * 0.05;
            ((i % 109) as f32 / 54.5 - 1.0) * 0.3 + noise
        })
        .collect()
}

/// Integridade da sequencia de amostras no rig (etapa 4 do P2). So conta e soma; nao muda o caminho.
/// Cada quadro recebe um indice na ordem de chegada; o hash e a SOMA de `mistura(indice, bits da amostra)`. Sendo soma, o que ainda esta
/// na fila de entrada pode ser descontado na hora do relatorio: hash(entrou) - hash(ainda na fila) = hash(saiu da fila) se nada se perdeu,
/// duplicou, inverteu ou foi inserido. A saida da cadeia usa o mesmo indice: com a cadeia vazia (passa-direto, ganhos 0 dB) ela deve dar o
/// mesmo hash, bit a bit. O enchimento (prime) e os descartes do rearme ficam fora: a janela comeca em `zera()`.
#[derive(Default)]
struct Integ {
    on: bool,
    recebidos: u64,
    processados: u64,
    escritos: u64,
    h_entra: u64,
    h_sai: u64,
    h_cadeia: u64,
    t0: u64,
}

fn mistura(i: u64, bits: u32) -> u64 {
    // splitmix64 de (indice, amostra): uma troca de posicao ou de valor muda o termo
    let mut z = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((bits as u64) << 17 | bits as u64);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Integ {
    /// Abre a janela: o que ja esta na fila conta como recebido nesta janela (indices 0..len).
    fn zera(&mut self, fila: &[f32]) {
        *self = Integ { on: true, t0: ticks(), ..Default::default() };
        for &v in fila {
            self.entra(v);
        }
    }
    fn entra(&mut self, v: f32) {
        if self.on {
            self.h_entra = self.h_entra.wrapping_add(mistura(self.recebidos, v.to_bits()));
            self.recebidos += 1;
        }
    }
    fn bloco(&mut self, x: &[f32], y: &[f32]) {
        if self.on {
            for (k, (a, b)) in x.iter().zip(y).enumerate() {
                let i = self.processados + k as u64;
                self.h_sai = self.h_sai.wrapping_add(mistura(i, a.to_bits()));
                self.h_cadeia = self.h_cadeia.wrapping_add(mistura(i, b.to_bits()));
            }
            self.processados += x.len() as u64;
        }
    }
    /// (sequencia ok, cadeia = entrada bit a bit, texto). `passa`: a cadeia e passa-direto (cadeia=vazia), senao a 2a fica N/A.
    fn relatorio(&self, fila: &[f32], perdidos_entrada: u32, recusados_saida: u32, passa: bool, hz: u64) -> (bool, Option<bool>, String) {
        let mut resto = 0u64;
        for (k, &v) in fila.iter().enumerate() {
            resto = resto.wrapping_add(mistura(self.processados + k as u64, v.to_bits()));
        }
        let conta = self.recebidos == self.processados + fila.len() as u64;
        let seq = conta && self.h_entra.wrapping_sub(resto) == self.h_sai && perdidos_entrada == 0;
        let igual = if passa { Some(self.h_cadeia == self.h_sai) } else { None };
        let dt = ticks().wrapping_sub(self.t0);
        let f = tick_freq();
        // quadros recebidos por segundo contra a taxa nominal (ppm); a borda da janela vale ~1 pacote (125 us), entao e estimativa
        let ppm = if dt > 0 && hz > 0 { (self.recebidos as f64 * f as f64 / dt as f64 / hz as f64 - 1.0) * 1e6 } else { 0.0 };
        let txt = format!(
            "quadros recebidos {} processados {} na fila {} escritos {} (recusados pela saida {} blocos, perdidos na entrada {}); sequencia {} (contagem {}, hash por posicao {}); saida da cadeia = entrada bit a bit {}; janela {} ms, recebidos/taxa nominal {:+.0} ppm (estimativa, +-{:.0} ppm de borda)",
            self.recebidos,
            self.processados,
            fila.len(),
            self.escritos,
            recusados_saida,
            perdidos_entrada,
            if seq { "OK" } else { "FALHA" },
            if conta { "ok" } else { "difere" },
            if self.h_entra.wrapping_sub(resto) == self.h_sai { "ok" } else { "difere" },
            match igual { Some(true) => "sim", Some(false) => "NAO", None => "N/A (cadeia nao e passa-direto)" },
            dt * 1000 / f.max(1),
            ppm,
            if dt > 0 && hz > 0 { 125e-6 * f as f64 / dt as f64 * 1e6 } else { 0.0 }
        );
        (seq, igual, txt)
    }
}

fn to_i24(x: f32) -> i32 {
    (x.clamp(-1.0, 1.0) * 8_388_607.0) as i32
}

// ---- modo sim ----------------------------------------------------------------------------

/// Numero que vem logo depois de `chave` na linha (ex.: `media 12.3 us` com a chave "media ").
fn num_apos(linha: &str, chave: &str) -> Option<f64> {
    let i = linha.find(chave)? + chave.len();
    linha[i..].split(|c: char| c == ' ' || c == ',').next()?.parse().ok()
}

/// `rig sim <pacote> n=6000 resultado=<pasta> [rotulo=<sessao>] [base=<resultado.txt de outra rodada>]`: com `base`, cada board
/// ganha uma linha `INFO comparativo` (media e pior bloco da base x desta rodada, por nome do board).
fn sim(dir: &str, runs: usize, resultado: Option<&str>, base: Option<&str>, rotulo: &str) {
    let mut base_txt = String::new();
    if let Some(bp) = base {
        let mut bb = vec![0u8; 16384];
        match read_all(bp, &mut bb) {
            Ok(n) => base_txt = String::from_utf8_lossy(&bb[..n]).into_owned(),
            Err(e) => println!("  base: {e}"),
        }
    }
    println!("rig sim: pacote em {dir}");
    let l = match load_package(dir) {
        Ok(l) => l,
        Err(e) => {
            println!("  ERRO: {e}");
            if let Some(r) = resultado {
                grava(&format!("{r}/resultado.txt"), format!("RESULTADO {rotulo} FALHA 0/1
FALHA pacote: {e}
").as_bytes());
            }
            return;
        }
    };
    println!("  \"{}\": {} boards", l.pkg.name, l.boards.len());
    for p in &l.problems {
        println!("  {p}");
    }
    let f = tick_freq();
    let sig = test_signal(blk() * 64);
    let mut out = vec![0.0f32; blk()];
    let budget = blk() as f64 * 1e6 / hz() as f64;
    // Resultado no formato do runner (docs/TESTES.md): INFO por board e uma verificacao por board (nenhum bloco acima do
    // orcamento; boards "octave": pior bloco tambem <= 50% do orcamento, criterio pre-registrado).
    let (mut passou, mut total) = (0u32, 0u32);
    let mut corpo = String::new();
    corpo.push_str(&format!("INFO config: N {runs} blocos de {} amostras, {} Hz, orcamento {budget:.0} us por bloco
", blk(), hz()));
    println!("  board                        custo medio/pior (us)   % do bloco (med/pior)   estimado (us)");
    for (i, b) in l.boards.into_iter().enumerate() {
        let Some(mut b) = b else {
            println!("  {:<28} pulado (erro)", l.pkg.boards[i].name);
            total += 1;
            corpo.push_str(&format!("FALHA {}: board pulado (erro no pacote)
", l.pkg.boards[i].name));
            continue;
        };
        for k in 0..30 {
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut out);
        }
        let mut dt = vec![0u32; runs];
        // Lab (HN6, 2026-12-07): nucleo no inicio/fim e gravacoes do rig no /dados durante a medida (le antes/depois, nada no laco medido)
        let (cpu0, grav0) = (ulib::cpu(), GRAV_N.load(Ordering::Relaxed));
        // blocos longos (>= 40 ms; H-tempo/H-46b, item 7): instante (cntpct, o relogio do kernel), duracao e nucleo logo depois do bloco.
        // So os primeiros 64 guardados; o nucleo e lido FORA do trecho cronometrado e so quando o bloco foi longo.
        let lim40 = f * 40 / 1000;
        let mut longos: Vec<(u64, u64, u64)> = Vec::new();
        let mut n_longos = 0usize;
        let tm0 = ticks();
        for (k, d) in dt.iter_mut().enumerate() {
            let t0 = ticks();
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut out);
            let dd = ticks() - t0;
            *d = dd.min(u32::MAX as u64) as u32;
            if dd >= lim40 {
                n_longos += 1;
                if longos.len() < 64 {
                    longos.push((t0, dd, ulib::cpu()));
                }
            }
        }
        let tm1 = ticks();
        let (cpu1, grav1) = (ulib::cpu(), GRAV_N.load(Ordering::Relaxed));
        // fase extra por tempo (tempo=S): sem guardar os custos, so conta/data os blocos longos
        let tempo_s = SIM_TEMPO_S.load(Ordering::Relaxed) as u64;
        let (mut nt, mut nt_longos, mut nt_pior) = (0u64, 0usize, 0u64);
        let mut longos_t: Vec<(u64, u64, u64)> = Vec::new();
        let (tt0, cput0) = (ticks(), ulib::cpu());
        if tempo_s > 0 {
            let fim = tt0 + tempo_s * f;
            let mut k = 0usize;
            loop {
                let t0 = ticks();
                if t0 >= fim {
                    break;
                }
                b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut out);
                let dd = ticks() - t0;
                nt += 1;
                nt_pior = nt_pior.max(dd);
                if dd >= lim40 {
                    nt_longos += 1;
                    if longos_t.len() < 64 {
                        longos_t.push((t0, dd, ulib::cpu()));
                    }
                }
                k += 1;
            }
        }
        let (tt1, cput1, gravt) = (ticks(), ulib::cpu(), GRAV_N.load(Ordering::Relaxed));
        let us = |t: u32| t as f64 * 1e6 / f as f64;
        let media = dt.iter().map(|&t| us(t)).sum::<f64>() / runs as f64;
        let acima100 = dt.iter().filter(|&&t| us(t) > budget).count();
        // violacoes CONSECUTIVAS (na ordem da medida, antes de ordenar): maior sequencia e quantas sequencias
        let (mut seq, mut seq_max, mut seqs) = (0usize, 0usize, 0usize);
        for &t in &dt {
            if us(t) > budget {
                seq += 1;
                if seq == 1 {
                    seqs += 1;
                }
                seq_max = seq_max.max(seq);
            } else {
                seq = 0;
            }
        }
        let acima50 = dt.iter().filter(|&&t| us(t) > budget / 2.0).count();
        dt.sort_unstable();
        let (med, worst) = (us(dt[runs / 2]), us(dt[runs - 1]));
        let p99 = us(dt[(runs * 99 / 100).min(runs - 1)]);
        let p999 = us(dt[(runs * 999 / 1000).min(runs - 1)]);
        let p95 = us(dt[(runs * 95 / 100).min(runs - 1)]);
        let p9999 = us(dt[(runs * 9999 / 10000).min(runs - 1)]);
        println!(
            "  {:<28} {:>8.1} / {:>8.1}       {:>5.1}% / {:>5.1}%          {:>6.0}",
            b.name,
            med,
            worst,
            100.0 * med / budget,
            100.0 * worst / budget,
            rigpkg::board_cost_us_at(&l.pkg.boards[i], l.pkg.block) * blk() as f32 / 64.0
        );
        corpo.push_str(&format!(
            "INFO {}: media {media:.1} us, p50 {med:.1} us, p99 {p99:.1} us, p99,9 {p999:.1} us, pior {worst:.1} us ({:.1}% do bloco); blocos acima de 50%: {acima50}, acima de 100%: {acima100} (N {runs})
",
            b.name,
            100.0 * worst / budget
        ));
        corpo.push_str(&format!(
            "INFO extra {}: p95 {p95:.1} us, p99,99 {p9999:.1} us, violacoes consecutivas: maior sequencia {seq_max}, {seqs} sequencias (N {runs})
INFO nucleo {}: {cpu0} no inicio, {cpu1} no fim da medida da thread principal ({})
INFO interrupcoes {}: N/D (o kernel nao expoe contador de interrupcoes ao app)
INFO log {}: {} gravacoes do rig no /dados durante a medida; ocupacao de filas: N/D (rig sim nao usa filas)
",
            b.name, b.name, if b.aux.is_some() { "1 processo, 2 threads: ramos divididos em fork-join" } else { "1 processo, 1 thread, cadeias em serie" }, b.name, b.name, grav1 - grav0
        ));
        if let Some(t) = fj_texto() {
            corpo.push_str(&format!("INFO threads {}: {t}\n", b.name));
        }
        let ms = |t: u64| t as f64 * 1e3 / f as f64;
        // um bloco longo por linha (as linhas do tinfo cortam perto de 256 caracteres)
        corpo.push_str(&format!(
            "INFO longos {}: {n_longos} blocos >= 40 ms em {:.2} s de execucao da medida (N {runs}); inicio da medida em cntpct {tm0}, {f} Hz
",
            b.name,
            ms(tm1 - tm0) / 1e3
        ));
        for (i, &(t0, dd, c)) in longos.iter().enumerate() {
            corpo.push_str(&format!("INFO longo {} {}: cntpct {t0} (+{:.3} ms da medida), {:.2} ms, nucleo {c}
", b.name, i + 1, ms(t0 - tm0), ms(dd)));
        }
        if tempo_s > 0 {
            corpo.push_str(&format!(
                "INFO tempo {}: {nt_longos} blocos >= 40 ms em {:.2} s ({nt} blocos, pior {:.2} ms); nucleo {cput0} no inicio, {cput1} no fim; {} gravacoes do rig; inicio cntpct {tt0}
",
                b.name,
                ms(tt1 - tt0) / 1e3,
                ms(nt_pior),
                gravt - grav1
            ));
            for (i, &(t0, dd, c)) in longos_t.iter().enumerate() {
                corpo.push_str(&format!("INFO longo_t {} {}: cntpct {t0} (+{:.3} ms), {:.2} ms, nucleo {c}
", b.name, i + 1, ms(t0 - tt0), ms(dd)));
            }
            corpo.push_str(&format!("INFO ticks {}: N/D (o instante dos ticks de 100 Hz do kernel nao e visivel ao app; precisa de contador no kernel)
", b.name));
        }
        let tl = if l.pkg.taxa_dsp == TaxaDsp::Legado { RATE } else { hz() as f32 };
        let (lat_n, lat_us) = rigpkg::chain_latency(&[(b.latency, tl)], tl);
        corpo.push_str(&format!("INFO latencia {}: declarada {lat_n} amostras na taxa do plugin ({lat_us:.1} us se essa taxa for {:.0} Hz; o resamp conta em amostras da taxa alta)
", b.name, tl));
        corpo.push_str(&format!("INFO dsp {}: {}
", b.name, b.dsp_txt));
        if !base_txt.is_empty() {
            let chave = format!("INFO {}: media ", b.name);
            match base_txt.lines().find(|l| l.starts_with(chave.as_str())) {
                Some(l) => {
                    if let (Some(bm), Some(bp)) = (num_apos(l, "media "), num_apos(l, "pior ")) {
                        corpo.push_str(&format!(
                            "INFO comparativo {}: media original {bm:.1} us, alternativo {media:.1} us; pior original {bp:.1} us, alternativo {worst:.1} us ({:.0}% do pior original)
",
                            b.name,
                            if bp > 0.0 { 100.0 * worst / bp } else { 0.0 }
                        ));
                    }
                }
                None => corpo.push_str(&format!("INFO comparativo {}: sem linha igual na base
", b.name)),
            }
        }
        total += 1;
        let octave = b.name.contains("octave");
        if acima100 > 0 {
            corpo.push_str(&format!("FALHA {}: {acima100} bloco(s) acima do orcamento de {budget:.0} us (pior {worst:.0} us)
", b.name));
        } else if octave && worst > budget / 2.0 {
            corpo.push_str(&format!("FALHA {}: pior bloco {worst:.0} us passa de 50% do orcamento ({:.0} us): espalhar a busca do SOLA
", b.name, budget / 2.0));
        } else {
            passou += 1;
            corpo.push_str(&format!("OK {}
", b.name));
        }
    }
    if let Some(r) = resultado {
        let veredito = if passou == total { "OK" } else { "FALHA" };
        let txt = format!("RESULTADO {rotulo} {veredito} {passou}/{total}
{}{corpo}", h46_txt());
        if !grava(&format!("{r}/resultado.txt"), txt.as_bytes()) {
            println!("  ERRO: nao gravou {r}/resultado.txt");
        }
    }
}

// ---- modo ao vivo (app do D6) --------------------------------------------------------------

struct Rig {
    dir: String,
    pkg: Package,
    boards: Vec<Option<BoardRt>>,
    problems: Vec<String>,
    cur: usize,
    /// Mudo (so o `fonte=teste` liga: a saida fica muda enquanto o sinal de teste passa pela cadeia).
    mute: bool,
    inq: Vec<f32>,
    /// Maior acumulo na fila de ENTRADA do rig (quadros) desde a ultima leitura: acima de 1 bloco = o rig esta atrasado e o atraso vira latencia fixa.
    inq_max: usize,
    /// degraus do acumulo de entrada no laco: (ms desde o inicio do laco, quadros na fila de entrada) cada vez que o maximo sobe acima de 2 blocos
    degraus: Vec<(u32, u32)>,
    t_laco: u64,
    rd: Vec<i32>,
    wr: Vec<i32>,
    o_new: Vec<f32>,
    /// bloco de entrada do laco (pre-alocado, `cap()` quadros): antes era um Vec novo por bloco
    xb: Vec<f32>,
    /// copia da entrada do bloco (antes do in_gain) para `saida=original`
    orig: Vec<f32>,
    f: u64,
    lost_in: u32,
    lost_out: u32,
    /// Integridade da sequencia (etapa 4 do P2, docs/DSP_BLOCO_VARIAVEL.md): contagens e hash por posicao de cada quadro. Ver `Integ`.
    ig: Integ,
    /// Traco T0-T10 (etapa 5): por bloco [T3 inicio, T4 cadeia, T5 fim da cadeia, T6 saida pronta, T7 escrita, p<<16|n, quadros escritos antes].
    /// Pre-alocado; so grava com `tb_on` e nunca cresce no laco.
    tb: Vec<[u64; 7]>,
    tb_on: bool,
    /// Totais desde o inicio (blocos, tempo de DSP e pior bloco em ticks), para o teste `rig vivo`.
    tot_blocks: u64,
    tot_work: u64,
    tot_worst: u64,
    has_input: bool,
    lat_us: u32,
    /// Sem entrada de audio: sinal de demonstracao gerado em tempo real (ultimo instante e posicao).
    demo_last: u64,
    demo_pos: usize,
    demo: Vec<f32>,
    /// `vivo fonte=teste`: o sinal de teste (serra + ruido, ~-20 dBFS) entra na cadeia no lugar da captura, e a saida da cadeia
    /// e medida (`pre_peak`, antes do mudo) para provar que o DSP rodou sobre sinal de verdade.
    inject: bool,
    /// Modo MALHA (`rig malha`): a saida so sai durante a porta aberta pelo clique do kernel (senao a malha fisica realimentaria a cadeia).
    gate: bool,
    gate_open: usize,
    gate_cool: usize,
    /// por abertura da porta (lb1r): pico da saida da cadeia (depois do ganho de medida), quadro do pico e 1o quadro acima de -42,9 dBFS
    /// (contados da abertura; u32::MAX = nunca), quadros abertos
    pk_abert: Vec<Abert>,
    pk_cur: Option<Abert>,
    /// Clique de medida (48 quadros de 6 000 000) escrito na PROPRIA fila de saida do rig, de 200 em 200 ms: quadros que faltam e
    /// proximo instante (ms); depois da escrita do 1o bloco do clique avisa o motor do kernel (`audio_soak_ctl(14)`).
    click_left: usize,
    /// Quadros de silencio antes do inicio do clique no 1o bloco (fase aleatoria 0..N-1: o clique cai em pontos diferentes do bloco).
    click_skip: usize,
    /// tamanho do bloco em que o clique apareceu (o `open_k0` e a posicao nele): no log vai `open_n - open_k0` = quadros ate o fim do bloco
    open_n: usize,
    click_rng: u32,
    click_next_ms: u64,
    click_mark: bool,
    /// Instantes do rig (us do contador) por clique: (bloco com o 1o retorno visto antes da cadeia, escrita da saida desse bloco concluida).
    click_log: Vec<(u64, u64, u64, u32)>,
    open_us: u64,
    after_us: u64,
    open_k0: usize,
    /// Custo por bloco (histograma de 0,25 us) e blocos que estouraram a janela do bloco (violacao de deadline).
    hist: Hist,
    viol: u64,
    /// Duracao (histograma de 0,25 us) das duas syscalls do caminho do audio: `capture::read` (lock-free no kernel) e `audio_write` (spinlock do PCM
    /// com IRQ desligada no kernel). Mede se elas BLOQUEIAM (docs/MEMORIA_RIG.md, secao 10.8); so os ticks antes/depois, sem I/O nem alocacao.
    hist_r: Hist,
    hist_w: Hist,
    /// Duracao (ticks) das 8 primeiras `audio_write` do rig (a 1a pode alocar o buffer do PCM, ~150 KiB, DENTRO do spinlock: K1 do plano de bloqueios).
    w_prim: [u64; 8],
    w_np: usize,
    /// Instrumentacao completa (nivel 2), inicio da volta atual, ultimo `n % 6` lido da captura e custo do ultimo bloco (ticks).
    fase: Box<Fase>,
    t_volta: u64,
    rd_mod_ult: usize,
    ultimo_dt: u64,
    /// das `viol`, as de chamadas com menos de N quadros; e as chamadas acima da janela do microquadro (max(n, N) / taxa)
    viol_curta: u64,
    viol_mf: u64,
    pre_peak: f32,
    /// Amostras de saida acima de 0 dBFS (|x| > 1, ANTES do corte duro de `to_i24`) e total de amostras: o `vivo` as informa (`vivo_clip`).
    clip: u64,
    out_samples: u64,
}

/// Blocos de silencio escritos antes de comecar: a folga que absorve o jitter entre o laco do rig e a
/// thread de audio do kernel (1 bloco = 1,3 ms de latencia a mais, mas sem estalos).
const PRIME_BLOCKS: usize = 1;
/// Blocos de folga em uso (`prime=0..4` troca; o modo tardio com guarda pequena pode dispensar a folga).
static PRIME: AtomicUsize = AtomicUsize::new(PRIME_BLOCKS);

impl Rig {
    fn new(dir: &str, l: Loaded, lat_us: u32) -> Rig {
        let first = l.boards.iter().position(|b| b.is_some()).unwrap_or(0);
        Rig {
            dir: dir.to_string(),
            pkg: l.pkg,
            boards: l.boards,
            problems: l.problems,
            cur: first,
            mute: false,
            // pre-alocados no tamanho maximo: o laco nao aloca (a fila de entrada tem teto de 64 blocos; os buffers cobrem o bloco variavel)
            inq: Vec::with_capacity(blk() * 64 + VMAX),
            inq_max: 0,
            degraus: Vec::with_capacity(32),
            t_laco: 0,
            rd: vec![0; 2 * 512],
            wr: vec![0; 2 * cap()],
            o_new: vec![0.0; cap()],
            xb: vec![0.0; cap()],
            orig: vec![0.0; cap()],
            f: tick_freq(),
            lost_in: 0,
            lost_out: 0,
            ig: Integ::default(),
            tb: Vec::new(),
            tb_on: false,
            tot_blocks: 0,
            tot_work: 0,
            tot_worst: 0,
            has_input: true,
            lat_us,
            demo_last: 0,
            demo_pos: 0,
            demo: test_signal(blk() * 109),
            inject: false,
            gate: false,
            gate_open: 0,
            gate_cool: 0,
            pk_abert: Vec::with_capacity(256),
            pk_cur: None,
            click_left: 0,
            click_skip: 0,
            open_n: 0,
            click_rng: 0x2545_F491,
            click_next_ms: 0,
            click_mark: false,
            click_log: Vec::with_capacity(4096),
            open_us: 0,
            after_us: 0,
            open_k0: 0,
            hist: Hist::new(),
            viol: 0,
            hist_r: Hist::new(),
            hist_w: Hist::new(),
            w_prim: [0; 8],
            w_np: 0,
            fase: Box::new(Fase::new()),
            t_volta: 0,
            rd_mod_ult: 0,
            ultimo_dt: 0,
            viol_curta: 0,
            viol_mf: 0,
            pre_peak: 0.0,
            clip: 0,
            out_samples: 0,
        }
    }

    /// Nivel 2: fase dos picos do custo do bloco e excesso da escrita (so contadores em vetores fixos; nada de alocacao).
    fn fase_bloco(&mut self, t3: u64, dt: u64, dw: Option<u64>) {
        let f = self.f.max(1);
        let (t10, tvl) = ((f / 100).max(1), (f / 2000).max(1));
        let ph10 = (t3 % t10 * 16 / t10) as usize;
        let vl = (t3.wrapping_sub(self.t_volta) * 8 / tvl).min(7) as usize;
        let b = self.tot_blocks;
        let rd6 = self.rd_mod_ult;
        let fa = &mut *self.fase;
        if fa.ew == 0 {
            fa.ew = dt.max(1) * 64;
        }
        let lim = (fa.ew / 64 * 4).max(f * 5 / 1_000_000);
        fa.ew = fa.ew - fa.ew / 64 + dt;
        fa.n_blk += 1;
        fa.blk_ph10[ph10] += 1;
        fa.blk_vl[vl] += 1;
        if dt > lim {
            fa.n_pico += 1;
            fa.pico_ph10[ph10] += 1;
            fa.pico_vl[vl] += 1;
            fa.pico_rd6[rd6] += 1;
            for (i, k) in KS.iter().enumerate() {
                fa.pico_mod[i][(b % *k as u64) as usize] += 1;
            }
            if fa.last_pico != 0 {
                let d = b.saturating_sub(fa.last_pico).max(1);
                fa.pico_int[(63 - d.leading_zeros() as usize).min(15)] += 1;
            }
            fa.last_pico = b;
        }
        // escrita: excesso sobre o menor valor visto (o piso = chamada + copia sem espera); sem aparelho de audio (QEMU) nao ha escrita
        let Some(dw) = dw else { return };
        if fa.n_blk > 8 && (fa.w_floor == 0 || dw < fa.w_floor) {
            fa.w_floor = dw;
        }
        if fa.n_blk > 8 {
            let ex = dw.saturating_sub(fa.w_floor);
            fa.hist_wx.add(ex, f);
            for (i, us) in [2u64, 5, 20, 100].iter().enumerate() {
                if ex * 1_000_000 > us * f {
                    fa.wex[i] += 1;
                }
            }
            if ex * 200_000 > f {
                fa.w_ph10[ph10] += 1;
            }
        }
    }

    /// Linhas do nivel de instrumentacao (exigencias 1 a 4 do plano de bloqueios), para o `vivo` e o `memlaco`: (nome, texto). `secs` = duracao do laco.
    fn instr_linhas(&self, secs: u64, cal_ns: f64) -> Vec<(&'static str, String)> {
        let f = tick_freq().max(1);
        let ins = instr();
        let mut v: Vec<(&'static str, String)> = Vec::new();
        let leituras = 2 * self.hist_r.n * (ins >= 1) as u64 + self.tot_blocks * [0u64, 7, 9][ins.min(2)];
        let est_us = leituras as f64 * cal_ns / 1000.0;
        v.push((
            "vivo_instr",
            format!(
                "{} | nivel {ins} ({}); leitura do contador {cal_ns:.1} ns (N=100000); ~{leituras} leituras na rodada = ~{est_us:.0} us = {:.3}% do tempo do laco de {secs} s; por bloco ~{:.2} us",
                hms(ulib::uptime_ms()),
                ["minima: so soma/pior/violacoes", "padrao: histogramas do bloco e das 2 syscalls", "completa: padrao + fase dos picos, excesso da escrita"][ins.min(2)],
                100.0 * est_us / (secs.max(1) as f64 * 1e6),
                est_us / self.tot_blocks.max(1) as f64
            ),
        ));
        if ins < 1 {
            return v;
        }
        // (2) efetivo x decorrido: so o relogio de parede esta disponivel ao usuario (o kernel nao exporta tempo de CPU por thread), entao o "efetivo" e ESTIMADO
        // pelo valor tipico (mediana) de cada operacao; o que passa disso e tempo decorrido sem trabalho proporcional (interrupcao, preempcao, espera).
        let acima = |h: &Hist| -> String {
            if h.n == 0 {
                return String::from("sem amostras");
            }
            let med = h.pct(0.5);
            let (mut ex, mut na) = (0f64, 0u64);
            for (q, c) in h.bins.iter().enumerate() {
                let us = q as f64 / 4.0;
                if *c > 0 && us > med {
                    ex += (us - med) * *c as f64;
                    na += *c as u64;
                }
            }
            let dec = h.sum as f64 * 1e6 / f as f64;
            format!("N={} mediana {med:.2} us; decorrido {dec:.0} us, efetivo estimado (N x mediana) {:.0} us, acima da mediana {ex:.0} us ({:.2}% do decorrido) em {na} chamadas ({:.2}%)", h.n, h.n as f64 * med, 100.0 * ex / dec.max(1.0), 100.0 * na as f64 / h.n as f64)
        };
        let entregues = self.tot_blocks.saturating_sub(self.lost_out as u64);
        v.push((
            "vivo_efetivo_decorrido",
            format!(
                "bloco (processar): {}; leitura da captura: {}; escrita da saida: {}; blocos processados {} x entregues por inteiro {} (escritas parciais {}), quadros perdidos entrada {}; so relogio de parede (sem tempo de CPU por thread no kernel): o efetivo e estimado pela mediana",
                acima(&self.hist), acima(&self.hist_r), acima(&self.hist_w), self.tot_blocks, entregues, self.lost_out, self.lost_in
            ),
        ));
        if ins < 2 {
            return v;
        }
        let fa = &*self.fase;
        let pct = |n: u64, d: u64| 100.0 * n as f64 / d.max(1) as f64;
        // (3) fase dos picos
        let mut modt = String::new();
        for (i, k) in KS.iter().enumerate() {
            let (mx, arg) = fa.pico_mod[i][..*k].iter().enumerate().fold((0u32, 0usize), |a, (j, c)| if *c > a.0 { (*c, j) } else { a });
            modt.push_str(&format!("{}K={k}: bin {arg} com {:.1}% (uniforme {:.1}%)", if modt.is_empty() { "" } else { "; " }, pct(mx as u64, fa.n_pico), 100.0 / *k as f64));
        }
        v.push((
            "vivo_picos",
            format!(
                "pico = bloco com custo > 4x a media movel (minimo 5 us): {} de {} blocos ({:.3}%); faixa no tick de 10 ms do escalonador (16 faixas, picos|todos): [{}] | [{}]; faixa na volta de 0,5 ms (8, picos|todos): [{}] | [{}]; quadros mod 6 da ultima leitura (picos): [{}]; ciclo em blocos: {modt}; intervalo entre picos em blocos (potencias de 2, 1,2,4,...): [{}]",
                fa.n_pico, fa.n_blk, pct(fa.n_pico, fa.n_blk), faixas(&fa.pico_ph10, true), faixas(&fa.blk_ph10, false), faixas(&fa.pico_vl, true), faixas(&fa.blk_vl, false), faixas(&fa.pico_rd6, true), faixas(&fa.pico_int, true)
            ),
        ));
        // (1) espera x copia: so o excesso sobre o piso da `audio_write` e visivel ao usuario
        v.push((
            "vivo_escrita_espera",
            format!(
                "piso da audio_write {:.2} us (menor visto: chamada + copia, sem espera); excesso sobre o piso: {}; escritas com excesso > 2/5/20/100 us: {}/{}/{}/{} de {}; faixa do tick de 10 ms das com excesso > 5 us: [{}]; leituras da captura acima de 10 us: {} (soma {:.0} us), faixa do tick: [{}]; NAO separa espera pelo lock de tempo dentro da regiao critica (uma syscall so): so o contraste piso x excesso",
                fa.w_floor as f64 * 1e6 / f as f64, fa.hist_wx.texto(f), fa.wex[0], fa.wex[1], fa.wex[2], fa.wex[3], fa.hist_wx.n, faixas(&fa.w_ph10, true), fa.hic_n, fa.hic_sum as f64 * 1e6 / f as f64, faixas(&fa.hic_ph10, true)
            ),
        ));
        v
    }

    /// Compatibilidade com o rigpkg: as linhas `midi` do rig.txt sao aceitas e IGNORADAS (o rig nao le MIDI nem troca de board). O aviso sai UMA vez, no inicio.
    fn aviso_midi(&self) -> Option<String> {
        (!self.pkg.midi.is_empty()).then(|| format!("rig: {} linha(s) `midi` do rig.txt ignoradas (o rig so roda a cadeia)", self.pkg.midi.len()))
    }

    /// Processa `x` (o bloco: `blk()` quadros no fixo, o N recebido no variavel) para `o_new[..x.len()]`.
    fn process_block(&mut self, x: &[f32]) {
        marca_rig(1);
        let t0 = ticks();
        let n = x.len();
        let atr = ATRASO_NS.load(Ordering::Relaxed);
        if atr > 0 {
            let atr = if ATRASO_PROP.load(Ordering::Relaxed) { atr.saturating_mul(n as u64) / (blk().max(1) as u64) } else { atr };
            let alvo = atr.saturating_mul(self.f) / 1_000_000_000;
            while ticks().wrapping_sub(t0) < alvo {
                core::hint::spin_loop();
            }
        }
        let Some(b) = self.boards.get_mut(self.cur).and_then(|b| b.as_mut()) else {
            self.o_new[..n].fill(0.0);
            return;
        };
        b.process(x, &mut self.o_new[..n]);
        let dt = ticks() - t0;
        self.tot_work += dt;
        self.tot_worst = self.tot_worst.max(dt);
        self.tot_blocks += 1;
        self.ultimo_dt = dt;
        if instr() >= 1 {
            self.hist.add(dt, self.f);
        }
        if dt.saturating_mul(hz() as u64) > (n as u64).saturating_mul(self.f) {
            self.viol += 1;
            if n < blk() {
                self.viol_curta += 1;
            }
        }
        if dt.saturating_mul(hz() as u64) > (n.max(blk()) as u64).saturating_mul(self.f) {
            self.viol_mf += 1;
        }
    }

}

/// G2, recuperacao da baixa latencia (docs/PLANO_ISOLAMENTO_E_RECUPERACAO.md). `recupera=1` (ou `recupera=<us>`): se, depois de ler a captura, o rig tem mais
/// de `RECUP_US` (padrao 2000 us, no minimo 2 blocos) de entrada acumulada, DESCARTA a mais velha e fica com 1 bloco. Sem isso uma rajada de captura
/// (ex.: o laco que dividiu o nucleo com a thread de audio) e processada de uma vez e vira audio a mais na fila de saida, que o hardware so esvazia em
/// tempo real: o atraso fica fixo ate reiniciar. Custa um corte unico no audio (as amostras ja perdidas pelo atraso); sem o argumento, nada muda.
static RECUP_US: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static RECUP_EV: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static RECUP_Q: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
// Instantes (ticks do contador) e nucleo de cada etapa da inicializacao do vivo, para o P0 do plano de determinismo (docs/PLANO_DETERMINISMO_PROXIMO_CICLO.md):
// 0 rt(true) ini, 1 rt(true) fim, 2 audio_latency ini, 3 audio_latency fim, 4 folga de silencio escrita, 5 dreno da entrada feito, 6 esc0/toc0 lidos. So le o contador e o
// nucleo (sem espera, sem trava); o 7o (inicio do laco) e o tk0 do vivo. INIT_FILA = a sonda da fila de saida lida no inicio de pos_start (antes da folga).
static INIT_T: [core::sync::atomic::AtomicU64; 8] = [const { core::sync::atomic::AtomicU64::new(0) }; 8];
static INIT_C: [AtomicUsize; 8] = [const { AtomicUsize::new(9) }; 8];
static INIT_FILA: [core::sync::atomic::AtomicU64; 3] = [const { core::sync::atomic::AtomicU64::new(0) }; 3]; // n voltas, anel media, pcm media (us)
fn marca_init(i: usize) {
    INIT_T[i].store(ticks(), Ordering::Relaxed);
    INIT_C[i].store(ulib::cpu() as usize, Ordering::Relaxed);
}
// Marcos de KERNEL da partida da baixa latencia (bloqueio11, op 26 de audio_soak_text): `pN=cntpct,nucleo,valor`. `marco_k` acha um deles no texto.
// ESPERA (EXPERIMENTAL, teste de H-S1 por intervencao): `partida=espera` faz o rig so comecar a escrever (folga de silencio e laco) DEPOIS de a thread de audio ter
// dado a 1a volta do modo tardio (marco 4 do kernel), sem folga extra; ESPERA_RES = (ms esperados, 1 se o marco apareceu, 0 se esgotou os 500 ms).
// Marcos do LADO DO RIG (so o 1o instante de cada, em ticks do contador e o nucleo): 0 1a leitura da fila de entrada (capture::read com quadros no laco), 1 1o bloco
// processado (DSP), 2 1a escrita real na fila PCM (`audio_write` do laco, depois da folga de silencio). So um `load` por chamada depois de tomado.
static RIG_T: [core::sync::atomic::AtomicU64; 3] = [const { core::sync::atomic::AtomicU64::new(0) }; 3];
static RIG_C: [AtomicUsize; 3] = [const { AtomicUsize::new(9) }; 3];
#[inline]
fn marca_rig(i: usize) {
    if RIG_T[i].load(Ordering::Relaxed) == 0 {
        RIG_C[i].store(ulib::cpu() as usize, Ordering::Relaxed);
        RIG_T[i].store(ticks().max(1), Ordering::Relaxed);
    }
}
/// Numero depois de `chave=` num texto `chave=valor ...` (0 se nao achar).
fn num_chave(txt: &str, chave: &str) -> u64 {
    txt.split_whitespace().find_map(|t| t.strip_prefix(chave)).and_then(|v| v.parse().ok()).unwrap_or(0)
}
/// Campos que o bloqueio11 acrescentou ao texto da sonda (op 15), depois de `n N (us)`: (entrada_k min, media, max, tocados, silencio); zeros se o kernel nao os traz.
fn parse_fila_x(t: &str) -> (u64, u64, u64, u64, u64) {
    let v: Vec<u64> = t.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect();
    if v.len() < 12 { (0, 0, 0, 0, 0) } else { (v[7], v[8], v[9], v[10], v[11]) }
}
static ESPERA: AtomicUsize = AtomicUsize::new(0);
/// SINCRONIA de partida (bracos H1/H2/H do bloqueio12, `sync=N`): bit 0 = 3->2 (o rig espera PRONTO_IN do kernel antes de comecar), bit 1 = 2->3 (o kernel aplica o
/// pedido na propria thread, o rig espera PRONTO_OUT e declara PRIME). SYNC_RES = (us esperados pelo estado, 1 se chegou / 0 se esgotou os 500 ms de guarda-corpo, epoca).
static SYNC_MASK: AtomicUsize = AtomicUsize::new(0);
/// DISPARO 3->2 no regime (bracos HW/HL do bloqueio12): 0 = o rig gira lendo a captura (hoje); 1 = quando nao ha dado dorme em WFE ate a thread USB dar SEV;
/// 2 = LDAXR+WFE sem SEV. A espera e uma syscall do kernel (WFE em EL0 e interceptado) com prazo de ~50 us e evento do timer como rede de seguranca.
static ESPERA_MODO: AtomicUsize = AtomicUsize::new(0);
static SYNC_RES: [core::sync::atomic::AtomicU64; 3] = [const { core::sync::atomic::AtomicU64::new(0) }; 3];
static ESPERA_RES: [core::sync::atomic::AtomicU64; 2] = [const { core::sync::atomic::AtomicU64::new(0) }; 2];
fn marco_k(txt: &str, i: usize) -> (u64, u64, u64) {
    let chave = format!("p{i}=");
    let Some(pos) = txt.split_whitespace().find_map(|t| t.strip_prefix(chave.as_str())) else { return (0, 9, 0) };
    let v: Vec<u64> = pos.split(',').filter_map(|x| x.parse().ok()).collect();
    if v.len() == 3 { (v[0], v[1], v[2]) } else { (0, 9, 0) }
}
static RECUP_T: [core::sync::atomic::AtomicU64; 8] = [const { core::sync::atomic::AtomicU64::new(0) }; 8]; // instantes (ms desde o inicio do laco) dos 1os eventos

/// Resultado da guarda do nucleo (`nucleo=guarda`): tentativas, nucleo visto a cada uma e se terminou no nucleo 2.
static GUARDA_TENT: AtomicUsize = AtomicUsize::new(0);
static GUARDA_OK: AtomicUsize = AtomicUsize::new(2); // 2 = guarda nao usada, 1 = caiu no nucleo 2, 0 = esgotou as tentativas
static GUARDA_TRILHA: [core::sync::atomic::AtomicU8; 48] = [const { core::sync::atomic::AtomicU8::new(0) }; 48];
const GUARDA_MAX: usize = 40;

/// A guarda: repete `rt(false)`/`rt(true)` ate o laco cair no nucleo 2 (no maximo `GUARDA_MAX` tentativas). Deixa tentativas, trilha e resultado nas estaticas.
fn extra_args_n(positional: &[String]) -> usize {
    positional.iter().find_map(|a| a.strip_prefix("n=")).and_then(|v| v.parse().ok()).unwrap_or(10usize).clamp(1, 200)
}

fn guarda_nucleo() {
    let mut n = 0usize;
    loop {
        let c = ulib::cpu();
        if n < GUARDA_TRILHA.len() {
            GUARDA_TRILHA[n].store(c as u8, Ordering::Relaxed);
        }
        n += 1;
        if c == 2 {
            GUARDA_OK.store(1, Ordering::Relaxed);
            break;
        }
        if n >= GUARDA_MAX {
            GUARDA_OK.store(0, Ordering::Relaxed);
            break;
        }
        ulib::rt(false);
        ulib::rt(true); // volta a disputar os nucleos 2 e 3
    }
    GUARDA_TENT.store(n, Ordering::Relaxed);
}

/// `nucleo=fora3` (GH3): DEPOIS de ligar `rt` e a baixa latencia, se o laco esta no nucleo 3 (onde o #0280 achou perda de entrada em 23 de 26 rodadas),
/// repete `rt(false)`, 1 ms de sono, `rt(true)` ate sair do 3 (no maximo `GUARDA_MAX`). So chamadas de usuario; o escalonador nao muda.
fn guarda_fora3() {
    let mut n = 0usize;
    loop {
        let c = ulib::cpu();
        if n < GUARDA_TRILHA.len() {
            GUARDA_TRILHA[n].store(c as u8, Ordering::Relaxed);
        }
        n += 1;
        if c != 3 {
            GUARDA_OK.store(1, Ordering::Relaxed);
            break;
        }
        if n >= GUARDA_MAX {
            GUARDA_OK.store(0, Ordering::Relaxed);
            break;
        }
        ulib::rt(false);
        ulib::sleep(1);
        ulib::rt(true);
    }
    GUARDA_TENT.store(n, Ordering::Relaxed);
}

impl Rig {
    /// Liga o modo de tempo real e o de baixa latencia. `ordem_lat_antes` (EXPERIMENTAL, teste de H1 do achado do #0276): chama
    /// `audio_latency` ANTES de `rt(true)`. `guarda` (0 = padrao; 1 = guarda do nucleo): repete `rt(false)`/`rt(true)` ate o laco cair no nucleo 2
    /// ANTES de ligar a baixa latencia (a thread de audio fixa no nucleo 3 e desliga o tick dele: um rig que estava no nucleo 3 ficava em `leaving`
    /// para sempre). So chamadas de usuario (`rt`, `cpu`); escalonador e afinidade nao mudam.
    fn on_start_modo(&mut self, guarda: u8, ordem_lat_antes: bool, fora3: bool) {
        if ordem_lat_antes {
            marca_init(2);
            ulib::audio_latency(self.lat_us);
            marca_init(3);
            marca_init(0);
            ulib::rt(true);
            marca_init(1);
        } else {
            marca_init(0);
            ulib::rt(true); // cores 2 e 3 reservados ao audio
            marca_init(1);
            if guarda == 1 {
                guarda_nucleo();
            }
            marca_init(2);
            ulib::audio_latency(self.lat_us); // baixa latencia: a thread de audio do kernel roda sem dormir
            marca_init(3);
        }
        if fora3 {
            guarda_fora3();
        }
        self.pos_start();
    }

    /// O que vem depois de ligar `rt` e a baixa latencia: fila da sonda, folga inicial de silencio, dreno da entrada.
    fn pos_start(&mut self) {
        {
            let mut qb0 = vec![0u8; 256];
            if let Some(q) = parse_fila_q(ulib::audio_soak_text(15, &mut qb0)) {
                INIT_FILA[0].store(q.0, Ordering::Relaxed);
                INIT_FILA[1].store(q.2, Ordering::Relaxed);
                INIT_FILA[2].store(q.5, Ordering::Relaxed);
            }
        }
        let fila = FILA.load(Ordering::Relaxed);
        ulib::audio_soak_ctl(16, if fila == 0 { 32 } else { fila as u64 });
        let sm = SYNC_MASK.load(Ordering::Relaxed);
        if sm != 0 {
            // SINCRONIA: espera o ESTADO (flag atomico do kernel), sem tempo fixo; o limite de 500 ms so DETECTA falha (a rodada falha, nao mascara). Espera ativa no
            // nucleo 2 (so na inicializacao: o laco ainda nao comecou). 3->2: PRONTO_IN (captura valida ja na CAP_RING); 2->3: PRONTO_OUT (1a volta completa fixada no 3).
            let t0 = ticks();
            let ep = ulib::audio_soak_val(29, 0) & 0xFFFF;
            let mut ok = 0u64;
            loop {
                let st = ulib::audio_soak_val(29, 0);
                let (po, pi) = ((st >> 32) & 0xFFFF, (st >> 48) & 0x7FFF);
                if (if sm & 1 != 0 { pi == ep } else { po == ep }) {
                    ok = 1;
                    break;
                }
                if ticks().wrapping_sub(t0) > self.f / 2 {
                    break;
                }
                core::hint::spin_loop();
            }
            SYNC_RES[0].store(ticks().wrapping_sub(t0) * 1_000_000 / self.f.max(1), Ordering::Relaxed);
            SYNC_RES[1].store(ok, Ordering::Relaxed);
            SYNC_RES[2].store(ep, Ordering::Relaxed);
        }
        if ESPERA.load(Ordering::Relaxed) == 1 {
            // H-S1 por intervencao (antes de QUALQUER escrita do rig; so aqui, fora do laco): espera o marco 4 do kernel (1a volta tardia da thread de audio)
            let te = ulib::uptime_ms();
            let mut eb = vec![0u8; 2048];
            let mut ok = 0u64;
            while ulib::uptime_ms() - te < 500 {
                if marco_k(ulib::audio_soak_text(26, &mut eb), 4).0 != 0 {
                    ok = 1;
                    break;
                }
                ulib::sleep(1);
            }
            ESPERA_RES[0].store(ulib::uptime_ms() - te, Ordering::Relaxed);
            ESPERA_RES[1].store(ok, Ordering::Relaxed);
        }
        // Folga inicial: silencio suficiente para o primeiro bloco nao chegar atrasado.
        self.wr.fill(0);
        for _ in 0..PRIME.load(Ordering::Relaxed) {
            ulib::audio_write(&self.wr[..2 * blk()]);
        }
        marca_init(4);
        self.drena_entrada();
        marca_init(5);
        if SYNC_MASK.load(Ordering::Relaxed) & 2 != 0 {
            ulib::audio_soak_ctl(30, 0); // PRIME: silencio escrito e dreno feito; a thread USB passa a consumir a PCM
        }
        println!("rig: pronto, {} boards", self.boards.len());
        if let Some(t) = self.aviso_midi() {
            println!("{t}");
        }
    }
}

impl App for Rig {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &[]
    }

    fn idle_ms(&self) -> u64 {
        1
    }

    fn on_start(&mut self) {
        self.on_start_modo(0, false, false);
    }


    fn on_exit(&mut self) {
        ulib::audio_soak_ctl(16, 32);
        ulib::audio_latency(0);
        ulib::rt(false);
    }

    /// Laco quente: gira (sem dormir) por ~0,5 ms processando o que chegar, e volta ao framework (D6,
    /// teclado, tela). Dormir aqui custaria um tick de 10 ms de latencia.
    fn on_tick(&mut self) -> bool {
        let t0 = ticks();
        self.t_volta = t0;
        let spin = self.f / 2000;
        loop {
            if !self.pump() {
                if ESPERA_MODO.load(Ordering::Relaxed) != 0 {
                    ulib::audio_soak_val(33, 0); // dorme em WFE ate chegar dado (o evento nunca substitui o contador: o kernel confere CAP_WR != CAP_RD)
                } else {
                    core::hint::spin_loop(); // sem syscall: o yield martelava a trava do escalonador
                }
            }
            if ticks().wrapping_sub(t0) > spin {
                break;
            }
        }
        WD_WHERE.store(22, Ordering::Relaxed);
        true
    }
}

impl Rig {
    /// Descarta a captura que se acumulou antes de o laco comecar (o fluxo esta aberto ha segundos): sem isso o 1o pump le tudo, a fila de
    /// entrada enche ate o teto (64 blocos), os blocos saem de uma vez e esse atraso fica PARA SEMPRE na fila PCM (produtor = consumidor).
    /// Foi a causa dos ~8 ms do #0166 (N=6: 384 quadros = 8 ms) e, com N maior, de parte do excesso do #0155. Descarte so ANTES de comecar.
    fn drena_entrada(&mut self) {
        if DRENO.load(Ordering::Relaxed) == 0 {
            return;
        }
        for _ in 0..512 {
            match ulib::capture::read(&mut self.rd) {
                Some(n) if n > 0 => {}
                _ => break,
            }
        }
        self.inq.clear();
        self.inq_max = 0; // o acumulo reportado passa a ser so o do laco (o de antes do dreno foi descartado)
        zera_dist(&RD_HIST);
        zera_dist(&BL_HIST);
    }

    /// Sem entrada USB: gera o sinal de demonstracao no ritmo de 48 kHz (para testar o rig sem a Quantum).
    fn demo_feed(&mut self) {
        let now = ticks();
        if self.demo_last == 0 {
            self.demo_last = now;
            return;
        }
        let n = (now.wrapping_sub(self.demo_last) * 48_000 / self.f) as usize;
        if n == 0 {
            return;
        }
        self.demo_last = self.demo_last.wrapping_add(n as u64 * self.f / 48_000);
        for _ in 0..n.min(blk() * 4) {
            let v = if self.inject { self.demo[self.demo_pos] * 0.3 } else { self.demo[self.demo_pos] };
            self.demo_pos = (self.demo_pos + 1) % self.demo.len();
            if self.inq.len() < blk() * 64 {
                self.ig.entra(v);
                self.inq.push(v);
            }
        }
    }

    /// Uma passada: le a captura, processa os blocos completos e escreve a saida. `true` se fez algo.
    fn pump(&mut self) -> bool {
        let mut did = false;
        WD_WHERE.store(11, Ordering::Relaxed);
        if self.inject {
            self.demo_feed(); // fonte=teste: o sinal vem do gerador interno, no ritmo de 48 kHz; a captura so e descartada
        }
        // Entrada: quadros (L, R) -> o canal escolhido do pacote.
        WD_WHERE.store(10, Ordering::Relaxed);
        let use_right = self.pkg.input == 2;
        loop {
            let ins = instr();
            let tr = if ins >= 1 { ticks() } else { 0 };
            let lido_r = ulib::capture::read(&mut self.rd);
            if ins >= 1 {
                let dr = ticks().wrapping_sub(tr);
                self.hist_r.add(dr, self.f);
                if ins >= 2 && dr * 100_000 > self.f {
                    // leitura acima de 10 us: a thread ficou fora da CPU (preempcao/IRQ) ou a syscall foi retardada
                    let fa = &mut *self.fase;
                    fa.hic_n += 1;
                    fa.hic_sum += dr;
                    fa.hic_ph10[(tr % (self.f / 100).max(1) * 16 / (self.f / 100).max(1)) as usize] += 1;
                }
            }
            match lido_r {
                Some(n) if n > 0 => {
                    marca_rig(0);
                    self.rd_mod_ult = n % 6;
                    RD_MOD[n % 6].fetch_add(1, Ordering::Relaxed);
                    RD_N.fetch_add(n as u64, Ordering::Relaxed);
                    RD_HIST[n.min(63)].fetch_add(1, Ordering::Relaxed);
                    self.has_input = true;
                    for k in 0..if self.inject { 0 } else { n } {
                        let v = self.rd[2 * k + use_right as usize] as f32 / 8_388_608.0;
                        if self.inq.len() < blk() * 64 {
                            self.ig.entra(v);
                            self.inq.push(v);
                        } else {
                            self.lost_in += 1;
                        }
                    }
                    did = true;
                    if n < 512 {
                        break;
                    }
                }
                Some(_) => break,
                None => {
                    self.has_input = false;
                    self.demo_feed();
                    break;
                }
            }
        }
        if self.inq.len() > self.inq_max {
            self.inq_max = self.inq.len();
            if self.t_laco != 0 && self.inq_max > 2 * blk() && self.degraus.len() < 32 {
                self.degraus.push(((ulib::uptime_ms() - self.t_laco) as u32, self.inq_max as u32));
            }
        }
        let rl = RECUP_US.load(Ordering::Relaxed);
        if rl != 0 && !self.inject {
            let lim = (rl as usize * hz() / 1_000_000).max(2 * blk());
            if self.inq.len() > lim {
                let corta = self.inq.len() - blk();
                self.inq.drain(..corta);
                let n = RECUP_EV.fetch_add(1, Ordering::Relaxed) as usize;
                RECUP_Q.fetch_add(corta as u64, Ordering::Relaxed);
                if n < RECUP_T.len() {
                    RECUP_T[n].store(if self.t_laco != 0 { ulib::uptime_ms() - self.t_laco } else { 0 }, Ordering::Relaxed);
                }
            }
        }
        // Blocos: cadeia -> saida. S1 (fixo): so blocos completos de `blk()` quadros. S2 (variavel, `bloco=var`): processa o que chegou
        // (ate VMAX quadros por chamada), sem esperar o bloco fechar. Mesmo laco nos dois: so o tamanho `n` muda (docs/DSP_BLOCO_VARIAVEL.md).
        let var = bloco_var();
        let minimo = if var { 1 } else { blk() };
        // cursor de leitura: os blocos saem da frente da fila SEM deslocar o resto a cada bloco; um unico `drain` no fim da passada
        // (nada entra na fila durante este laco), com o mesmo estado final de antes
        let mut lido = 0usize;
        while self.inq.len() - lido >= minimo {
            // S2 com a cadeia do pacote: no maximo `blk()` por chamada (max_block dos plugins); com cadeia vazia/ganho, ate VMAX
            let n = if var { (self.inq.len() - lido).min(if CADEIA.load(Ordering::Relaxed) == 0 { blk() } else { VMAX }) } else { blk() };
            let (t3, p0) = (ticks(), self.ig.processados);
            BL_HIST[n.min(63)].fetch_add(1, Ordering::Relaxed);
            // bloco de entrada no buffer pre-alocado (o drain de um Vec nao aloca: so desloca o resto)
            let mut x = core::mem::take(&mut self.xb);
            x[..n].copy_from_slice(&self.inq[lido..lido + n]);
            lido += n;
            // porta do modo MALHA: abre no bloco em que o clique aparece na entrada (antes do ganho) e fica ~2 ms aberta; depois 150 ms fechada
            let mut gate_pass = true;
            if self.gate {
                // contadores da porta em QUADROS (nao em blocos), para valer com bloco variavel; no fixo da o mesmo numero de blocos de antes
                let pk = x[..n].iter().fold(0f32, |a, v| a.max(v.abs()));
                if self.gate_cool > 0 {
                    self.gate_cool = self.gate_cool.saturating_sub(n);
                    gate_pass = false;
                } else if self.gate_open > 0 {
                    self.gate_open = self.gate_open.saturating_sub(n);
                    if self.gate_open == 0 {
                        self.gate_cool = 7201;
                    }
                } else if pk > 0.0072 {
                    self.gate_open = porta_q();
                    if let Some(r) = self.pk_cur.take() {
                        if self.pk_abert.len() < self.pk_abert.capacity() {
                            self.pk_abert.push(r);
                        }
                    }
                    self.pk_cur = Some(Abert::NOVA);
                    self.open_us = ticks() * 1_000_000 / self.f;
                    self.open_k0 = x[..n].iter().position(|v| v.abs() > 0.0072).unwrap_or(0);
                    self.open_n = n;
                    self.after_us = 0;
                } else {
                    gate_pass = false;
                }
            }
            WD_WHERE.store(12, Ordering::Relaxed);
            let t4 = ticks();
            let so = SAIDA_ORIG.load(Ordering::Relaxed);
            if so {
                self.orig[..n].copy_from_slice(&x[..n]);
            }
            self.process_block(&x[..n]);
            WD_WHERE.store(13, Ordering::Relaxed);
            // integridade: o bloco que saiu da fila (x, antes do ganho) e o que a cadeia devolveu (antes da porta, do mudo e do clique)
            self.ig.bloco(&x[..n], &self.o_new[..n]);
            if so {
                // o processado existiu (custo e prazo reais) e e descartado; sai a entrada do bloco, no instante de sempre
                core::hint::black_box(&self.o_new[..n]);
                self.o_new[..n].copy_from_slice(&self.orig[..n]);
            }
            let g = f32::from_bits(SAIDA_G.load(Ordering::Relaxed));
            if g != 1.0 {
                for v in self.o_new[..n].iter_mut() {
                    *v = (*v * g).clamp(-SAIDA_TETO, SAIDA_TETO);
                }
            }
            let t5 = ticks();
            self.xb = x;
            if self.open_us != 0 && self.after_us == 0 {
                self.after_us = ticks() * 1_000_000 / self.f;
            }
            for k in 0..n {
                let a = self.o_new[k].abs();
                self.pre_peak = self.pre_peak.max(a);
                self.clip += (a > 1.0) as u64;
            }
            self.out_samples += n as u64;
            if self.mute || !gate_pass {
                self.o_new[..n].fill(0.0);
            } else if let Some(r) = self.pk_cur.as_mut() {
                // saida da cadeia por abertura da porta (o que de fato sai para a malha) e a entrada armada (2o retorno)
                let q_quieto = (24 * hz() / 48_000) as u32;
                let q1ms = (hz() / 1000) as u32;
                for k in 0..n {
                    let a = self.o_new[k].abs();
                    let q = r.q + k as u32;
                    if a > r.pk {
                        r.pk = a;
                        r.q_pk = q;
                    }
                    if r.q_lim == u32::MAX && a > 0.0072 {
                        r.q_lim = q;
                    }
                    let e = self.xb[k].abs();
                    if !r.armado {
                        r.quieto = if e > 0.0072 { 0 } else { r.quieto + 1 };
                        r.armado = r.quieto >= q_quieto;
                    } else {
                        r.in_max = r.in_max.max(e);
                        if r.in_cruza == u32::MAX && e > 0.0072 {
                            r.in_cruza = q;
                        }
                        if r.in_cruza != u32::MAX && q < r.in_cruza + q1ms {
                            r.in_pk = r.in_pk.max(e);
                        }
                    }
                }
                r.q += n as u32;
                // porta longa: fecha 1 ms depois de o 2o retorno chegar (o kernel ja o detectou nas mesmas amostras); a cadeia nao
                // realimenta a malha pelo resto dos 25 ms
                if PORTA_US.load(Ordering::Relaxed) != 0 && r.in_cruza != u32::MAX && r.q >= r.in_cruza + q1ms && self.gate_open > 0 {
                    self.gate_open = 0;
                    self.gate_cool = 7201;
                }
            }
            for k in 0..n {
                let v = to_i24(self.o_new[k]);
                self.wr[2 * k] = v;
                self.wr[2 * k + 1] = v;
            }
            let t6 = ticks();
            // modo MALHA: o clique de medida sai na propria fila do rig (sem passar pela cadeia nem pela porta)
            if self.gate {
                let now = ulib::uptime_ms();
                if self.click_left == 0 && now >= self.click_next_ms {
                    self.click_left = 48;
                    self.click_mark = true;
                    self.click_rng = self.click_rng.wrapping_mul(1664525).wrapping_add(1013904223);
                    self.click_skip = (self.click_rng >> 8) as usize % n;
                    self.click_next_ms = now + 200;
                }
                for k in 0..n {
                    if k < self.click_skip {
                        continue;
                    }
                    if self.click_left > 0 {
                        self.wr[2 * k] = 6_000_000;
                        self.wr[2 * k + 1] = 6_000_000;
                        self.click_left -= 1;
                    }
                }
            }
            // Sem interface de audio nao ha para onde escrever: so mostra o custo e os medidores.
            let mut dw_ult: Option<u64> = None;
            if self.has_input {
                let ins = instr();
                let (t7, w0) = (ticks(), self.ig.escritos);
                let aceitos = ulib::audio_write(&self.wr[..2 * n]);
                marca_rig(2);
                if ins >= 1 {
                    let dw = ticks().wrapping_sub(t7);
                    self.hist_w.add(dw, self.f);
                    if self.w_np < 8 {
                        self.w_prim[self.w_np] = dw;
                        self.w_np += 1;
                    }
                    dw_ult = Some(dw);
                }
                if self.tb_on && self.tb.len() < self.tb.capacity() {
                    self.tb.push([t3, t4, t5, t6, t7, p0 << 16 | n as u64, w0]);
                }
                self.ig.escritos += aceitos as u64;
                if aceitos < n {
                    self.lost_out += 1;
                }
            }
            if instr() >= 2 {
                self.fase_bloco(t3, self.ultimo_dt, dw_ult);
            }
            if self.open_us != 0 {
                if self.click_log.len() < 4096 {
                    self.click_log.push((self.open_us, self.after_us.max(self.open_us), ticks() * 1_000_000 / self.f, (self.open_n.saturating_sub(self.open_k0)) as u32));
                }
                self.open_us = 0;
            }
            if self.click_mark {
                self.click_mark = false;
                ulib::audio_soak_ctl(14, self.click_skip as u64); // o clique acabou de entrar na fila de saida: t0 = agora + a fase dentro do bloco
                self.click_skip = 0;
            }
            did = true;
        }
        if lido > 0 {
            self.inq.drain(..lido);
        }
        WD_WHERE.store(14, Ordering::Relaxed);
        did
    }
}

// ---- teste de jitter do sistema -----------------------------------------------------------

/// Intervalos acima destes limites (us) sao contados.
const JIT_LIMITS: [u32; 7] = [5, 10, 20, 50, 100, 500, 2000];

/// Gira por `secs` segundos medindo o intervalo entre voltas. `reserved`: com a marca rt (cores 2 e 3 so
/// para rt) ou nos cores comuns. Devolve (contagens por limite, maior intervalo us, voltas).
fn jitter_phase(secs: u64, reserved: bool) -> ([u32; 7], u32, u64) {
    ulib::rt(reserved);
    let f = tick_freq();
    let end = ticks() + secs * f;
    let mut last = ticks();
    let mut counts = [0u32; 7];
    let mut max = 0u32;
    let mut loops = 0u64;
    let mut now = last;
    while now < end {
        now = ticks();
        let gap = (now.wrapping_sub(last) * 1_000_000 / f) as u32;
        last = now;
        loops += 1;
        if gap > JIT_LIMITS[0] {
            for (i, l) in JIT_LIMITS.iter().enumerate() {
                if gap > *l {
                    counts[i] += 1;
                }
            }
            max = max.max(gap);
        }
    }
    ulib::rt(false);
    (counts, max, loops)
}

fn jitter(secs: u64) {
    println!("rig jitter: {secs} s por fase, com 2 processos ocupando a CPU (rig spin) durante o teste");
    println!("  (mede o piso de jitter do escalonador, do tick e das interrupcoes; o ideal e tudo baixo de 50 us)");
    for reserved in [true, false] {
        // carga: dois processos que giram sem parar (em cores comuns quando ha reserva)
        let mut pids = [0u64; 2];
        for p in pids.iter_mut() {
            *p = ulib::spawn("/bin/rig", &format!("spin {}", secs + 1)).unwrap_or(0);
        }
        ulib::sleep(300);
        let (c, max, loops) = jitter_phase(secs, reserved);
        println!("  {} :", if reserved { "COM reserva de core (rt)" } else { "SEM reserva (core comum)   " });
        println!(
            "    voltas {loops}, maior intervalo {max} us; acima de: {}",
            JIT_LIMITS.iter().zip(c.iter()).map(|(l, n)| format!("{l} us={n}")).collect::<Vec<_>>().join("  ")
        );
        for p in pids {
            if p != 0 {
                ulib::wait(p);
            }
        }
    }
    println!("fim.");
}

// ---- autoteste (docs/TESTES.md): `rig selftest <pasta de resultados>` ------------------------

/// Acumula as linhas do resultado: OK/FALHA contam; INFO e MANUAL nao.
struct Res {
    lines: Vec<String>,
    pass: u32,
    total: u32,
}

impl Res {
    fn ok(&mut self, name: &str) {
        self.pass += 1;
        self.total += 1;
        self.lines.push(format!("OK {name}"));
    }
    fn fail(&mut self, name: &str, why: &str) {
        self.total += 1;
        self.lines.push(format!("FALHA {name}: {why}"));
    }
    fn check(&mut self, name: &str, good: bool, why: &str) {
        if good {
            self.ok(name)
        } else {
            self.fail(name, why)
        }
    }
    fn info(&mut self, name: &str, v: &str) {
        self.lines.push(format!("INFO {name}: {v}"));
    }
    fn manual(&mut self, name: &str, v: &str) {
        self.lines.push(format!("MANUAL {name}: {v}"));
    }
}

fn first_line(s: &str) -> &str {
    s.lines().next().unwrap_or("").trim()
}

/// Mede o custo por bloco de cada board (como `rig sim`) e compara com o orcamento do bloco.
fn selftest_package(r: &mut Res, tag: &str, dir: &str) {
    let l = match load_package(dir) {
        Ok(l) => l,
        Err(e) => {
            r.fail(&format!("pacote_{tag}"), &e);
            return;
        }
    };
    r.check(&format!("pacote_{tag}"), true, "");
    let ready = l.boards.iter().filter(|b| b.is_some()).count();
    r.check(
        &format!("boards_{tag}"),
        ready == l.boards.len() && ready > 0,
        &format!("{ready} de {} prontos (falta algum arquivo/modelo do pacote?): {}", l.boards.len(), l.problems.join(" | ")),
    );
    r.info(&format!("pacote_{tag}_nome"), &format!("\"{}\" bloco {} amostras ({} us)", l.pkg.name, blk(), blk() as u64 * 1_000_000 / hz() as u64));
    let f = tick_freq();
    let sig = test_signal(blk() * 64);
    let mut out = vec![0.0f32; blk()];
    let budget = blk() as f64 * 1e6 / hz() as f64;
    let pkg = l.pkg;
    for (i, b) in l.boards.into_iter().enumerate() {
        let Some(mut b) = b else { continue };
        for k in 0..30 {
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut out);
        }
        let mut dt = vec![0u32; 100];
        for (k, d) in dt.iter_mut().enumerate() {
            let t0 = ticks();
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut out);
            *d = (ticks() - t0) as u32;
        }
        dt.sort_unstable();
        let us = |t: u32| t as f64 * 1e6 / f as f64;
        let (med, worst) = (us(dt[50]), us(dt[99]));
        let est = rigpkg::board_cost_us_at(&pkg.boards[i], pkg.block) * blk() as f32 / 64.0;
        let nm = format!("custo_{tag}_{}", i + 1);
        r.check(&nm, worst < budget, &format!("pior {worst:.0} us passa do bloco ({budget:.0} us)"));
        r.info(
            &format!("custo_{tag}_{}_medida", i + 1),
            &format!("\"{}\" medio {med:.1} us ({:.1}% do bloco) pior {worst:.1} us ({:.1}%), estimado {est:.0} us", b.name, 100.0 * med / budget, 100.0 * worst / budget),
        );
    }
    r.info(&format!("presets_{tag}"), "removido: o rig nao le nem grava presets (decisao do usuario, docs/MEMORIA_RIG.md secao 10)");
}

fn selftest(out: &str, extra: &[String]) {
    println!("rig selftest: resultados em {out}");
    let mut r = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut r);
    let mut buf = vec![0u8; 4096];
    if let Ok(n) = read_all("/pacote.txt", &mut buf) {
        r.info("pacote_sd", first_line(&String::from_utf8_lossy(&buf[..n])));
    }

    // 1) plugins presentes no cartao
    for name in ["gain", "nam", "ir"] {
        let path = format!("/plugins/{name}.plg");
        match ulib::fs::stat(&path) {
            Some((sz, false)) => {
                r.ok(&format!("plugin_{name}"));
                r.info(&format!("plugin_{name}_tamanho"), &format!("{sz} bytes"));
            }
            _ => r.fail(&format!("plugin_{name}"), &format!("{path} nao existe")),
        }
    }

    // 2) pacotes (rig.txt valido, boards montam, custo por bloco, presets)
    let mut found = 0;
    for (tag, dir) in [("rig", "/rig"), ("pb", "/pb"), ("dados", "/dados/rig")] {
        if ulib::fs::stat(&join(dir, "rig.txt")).is_some() {
            found += 1;
            selftest_package(&mut r, tag, dir);
        } else {
            r.info(&format!("pacote_{tag}"), &format!("sem {dir}/rig.txt (nao testado)"));
        }
    }
    for (i, dir) in extra.iter().enumerate() {
        found += 1;
        selftest_package(&mut r, &format!("x{}", i + 1), dir);
    }
    r.check("pacote_algum", found > 0, "nenhum rig.txt em /rig, /pb ou /dados/rig");

    // 3) USB/audio: descritores, diagnostico do driver, estado do fluxo
    let mut ub = vec![0u8; 24 * 1024];
    let usb = ulib::usb_list(&mut ub).to_string();
    let diag: Vec<&str> = usb.lines().filter(|l| l.contains("audio-diag")).collect();
    let _ = grava(&join(out, "audio-diag.txt"), diag.join("\n").as_bytes());
    let _ = grava(&join(out, "usb.txt"), usb.as_bytes());
    if diag.is_empty() {
        r.info("audio_usb", "nenhum aparelho de audio USB ligado (sem Quantum/Scarlett: nada a testar aqui)");
        r.manual("audio_loopback", "com a Quantum e o cabo Main 1 -> entrada 1: source /lead.sh (varredura do lead)");
    } else {
        r.info("audio_aparelho", first_line(diag.iter().find(|l| l.contains(" = ") || l.contains("desconhecido")).copied().unwrap_or("?")).trim_start_matches("audio-diag: "));
        for (nm, key, none) in [("saida", "SAIDA usara", "NENHUMA alternativa de SAIDA"), ("entrada", "ENTRADA usara", "NENHUMA alternativa de ENTRADA")] {
            let served = diag.iter().any(|l| l.contains(key));
            let refused = diag.iter().find(|l| l.contains(none)).is_some();
            let why = diag.iter().find(|l| l.contains("recusada")).copied().unwrap_or("veja audio-diag.txt");
            r.check(&format!("audio_{nm}_serve"), served && !refused, why);
        }
        let mut ib = vec![0u8; 2048];
        let info = ulib::audio_info(&mut ib).to_string();
        let _ = grava(&join(out, "audio-info.txt"), info.as_bytes());
        match accepted_rates(&info) {
            Some(v) => r.info("taxas_aceitas", &format!("{v:?} Hz (em uso: {} Hz)", current_rate(&info).unwrap_or(0))),
            None => r.info("taxas_aceitas", "desconhecidas (GET_RANGE do clock nao respondeu)"),
        }
        r.check("audio_ativo", !info.contains("nenhuma interface"), "aparelho presente mas a saida nao ficou ativa (veja audio-info.txt)");
        if !info.contains("nenhuma interface") {
            let num = |key: &str| {
                info.find(key).map(|i| info[i + key.len()..].chars().take_while(|c| c.is_ascii_digit()).fold(0u64, |a, c| a * 10 + (c as u64 - '0' as u64))).unwrap_or(0)
            };
            let (e, u) = (num("erros "), num("underruns "));
            r.check("audio_sem_erros", e == 0 && u == 0, &format!("erros {e}, underruns {u} desde o boot"));
            r.info("audio_estado", first_line(&info));
        }
        r.manual("audio_loopback", "cabo Main 1 -> entrada 1: source /lead.sh e /lead_t.sh (varredura do lead; resultados a mao)");
    }

    // 4) xHCI: controladoras e interrupters (o audio precisa de 2)
    let mut db = vec![0u8; 32 * 1024];
    let dm = ulib::dmesg(&mut db, 400).to_string();
    let xhci: Vec<&str> = dm.lines().filter(|l| l.contains("xHCI em")).collect();
    r.info("xhci_controladoras", &format!("{}", xhci.len()));
    for (i, l) in xhci.iter().enumerate() {
        let n = l
            .split(',')
            .find(|p| p.contains("interrupters"))
            .and_then(|p| p.trim().split(' ').next())
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        r.check(&format!("xhci_{}_interrupters", i + 1), n >= 2, &format!("{n} interrupters (o audio usa 2)"));
    }

    // 5) MIDI
    let mut mb = vec![0u8; 2048];
    let midi = ulib::midi_list(&mut mb).trim().replace('\n', " | ");
    if midi.is_empty() {
        r.info("midi", "nenhum dispositivo MIDI");
    } else {
        r.info("midi", &midi);
    }

    // 6) jitter do escalonador com core reservado e 2 processos de carga (como `rig jitter`)
    let mut pids = [0u64; 2];
    for p in pids.iter_mut() {
        *p = ulib::spawn("/bin/rig", "spin 3").unwrap_or(0);
    }
    ulib::sleep(300);
    let (c, max, loops) = jitter_phase(2, true);
    for p in pids {
        if p != 0 {
            ulib::wait(p);
        }
    }
    r.check("jitter_rt_50us", c[3] == 0, &format!("{} intervalos acima de 50 us (maior {max} us)", c[3]));
    r.info("jitter_rt", &format!("voltas {loops}, maior {max} us; >5us={} >10us={} >20us={} >50us={}", c[0], c[1], c[2], c[3]));

    // resultado: a primeira linha e o veredito
    let verdict = if r.total == r.pass {
        "OK"
    } else if r.pass == 0 {
        "FALHA"
    } else {
        "PARCIAL"
    };
    let mut text = format!("RESULTADO rig {verdict} {}/{}\n", r.pass, r.total);
    text.push_str(&h46_txt());
    for l in &r.lines {
        text.push_str(l);
        text.push('\n');
    }
    let ok = grava(&join(out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
    if !ok {
        println!("ERRO: nao consegui gravar {out}/resultado.txt");
    }
    println!("fim.");
}

// ---- taxas de amostragem (docs/AUDIO.md §10) ---------------------------------------------------

const TAXAS_DIR: &str = "/dados/testes/rig";

/// Taxas que o clock do aparelho declara (do `audio info`): so os numeros padrao, em ordem. `None` = sem aparelho/sem dado.
fn accepted_rates(info: &str) -> Option<Vec<u32>> {
    let line = info.lines().find(|l| l.contains("taxas aceitas pelo clock:"))?;
    let after = line.split("clock:").nth(1)?.trim();
    let list = after.split('(').next().unwrap_or("");
    let v: Vec<u32> = list.split_whitespace().filter_map(|t| t.parse().ok()).collect();
    if v.is_empty() { None } else { Some(v) }
}

/// Taxa em uso da saida ("audio: saida ativa a N Hz"), se houver.
fn current_rate(info: &str) -> Option<u32> {
    let i = info.find("saida ativa a ")?;
    info[i + "saida ativa a ".len()..].split_whitespace().next()?.parse().ok()
}

/// `rig taxas`: prepara a medida de todas as taxas aceitas. O kernel NORMAL fica sempre em 48 kHz; quem muda a taxa e mede
/// e o KERNEL-RIG (reinicia uma vez por taxa). Aqui so se grava o plano em /dados/testes/rig. `rig taxas limpa` cancela.
/// `rig taxas micro`: o plano do kernel-rig fica so com 96000 e 192000 (48 kHz ja e medido no kernel normal).
static TAXAS_MICRO: AtomicUsize = AtomicUsize::new(0);
/// `rig taxas lista=96000,88200,176400,192000`: o plano na ORDEM dada (indices em TAXAS_STD, 3 bits cada, +1; 0 = sem lista).
static TAXAS_LISTA: AtomicUsize = AtomicUsize::new(0);
const TAXAS_STD: [u32; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

fn taxas(limpa: bool) {
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(TAXAS_DIR);
    let go = format!("{TAXAS_DIR}/taxas.go");
    let cfg = format!("{TAXAS_DIR}/audio.cfg");
    if limpa {
        ulib::fs::remove(&go);
        ulib::fs::remove(&cfg);
        println!("rig taxas: plano cancelado (taxas.go e audio.cfg removidos); o proximo boot volta a 48 kHz");
        return;
    }
    let mut ib = vec![0u8; 4096];
    let info = ulib::audio_info(&mut ib).to_string();
    let Some(rates) = accepted_rates(&info) else {
        println!("INFO taxas: sem aparelho de audio USB ativo (ou o clock nao declarou as taxas): nada a preparar");
        return;
    };
    println!("rig taxas: o aparelho aceita: {rates:?} Hz");
    let micro = TAXAS_MICRO.load(Ordering::Relaxed) != 0;
    let lista: Vec<u32> = {
        let mut v = Vec::new();
        let mut m = TAXAS_LISTA.load(Ordering::Relaxed);
        while m != 0 {
            v.push(TAXAS_STD[(m & 7) - 1]);
            m >>= 3;
        }
        v
    };
    let pend: Vec<u32> = if !lista.is_empty() {
        for r in &lista {
            if !rates.contains(r) {
                println!("INFO taxas_{r}: N/A: a Quantum nao declara {r} Hz no GET_RANGE do clock (aceitas: {rates:?})");
            }
        }
        lista.iter().copied().filter(|r| rates.contains(r)).collect()
    } else {
        rates.iter().copied().filter(|r| if micro { matches!(*r, 96000 | 192000) } else { matches!(*r, 44100 | 48000 | 88200 | 96000 | 176400 | 192000) }).collect()
    };
    if micro {
        for r in [96000u32, 192000] {
            if !pend.contains(&r) {
                println!("INFO taxas_{}k: N/A: a Quantum nao declara {r} Hz no GET_RANGE do clock (aceitas: {rates:?})", r / 1000);
            }
        }
    }
    if pend.is_empty() {
        println!("INFO taxas: nenhuma taxa de 44,1 a 192 kHz declarada");
        return;
    }
    let mut state = String::from("pendentes:");
    for r in &pend {
        state.push_str(&format!(" {r}"));
    }
    state.push('\n');
    let header = format!("# taxas medidas pelo kernel-rig (uma por boot); plano: {pend:?}\n");
    let ok = grava(&go, state.as_bytes()) && grava(&cfg, format!("rate={}\n", pend[0]).as_bytes()) && grava(&format!("{TAXAS_DIR}/taxas.txt"), header.as_bytes());
    if !ok {
        println!("FALHA taxas: nao consegui gravar o plano em {TAXAS_DIR}");
        return;
    }
    println!("OK taxas_plano: {pend:?} Hz gravado em {TAXAS_DIR}/taxas.go (primeira taxa: {} Hz)", pend[0]);
    println!("MANUAL taxas: ligue o KERNEL-RIG (config-rig.txt) com a Quantum e o cabo Main 1 -> entrada 1; ele mede cada taxa sozinho e reinicia ate acabar");
    println!("MANUAL taxas: depois colha {TAXAS_DIR}/taxas.txt e volte o config-normal.txt (o kernel normal ignora a taxa pedida e fica em 48 kHz)");
}

// ---- PING entre nucleos (bloqueio12): custo e jitter de acordar a thread USB ----------------------

/// `rig ping <pasta> [pings=2000] [lead=1000]`: com a thread USB fixada no nucleo 3 (modo tardio) e o rig em rt (nucleo 2), mede em ns o ida e volta de um aviso do
/// nucleo 2 ao 3 e de volta, de 3 jeitos: volta real da thread (o polling de hoje: a resposta sai na proxima volta de `audio_service`), espera ativa por flag e flag +
/// SEV/WFE. So mede (nao muda a partida nem o regime de nenhuma rodada); IPI nao esta medido (exigiria SGI do GIC e tratador).
fn ping_run(out: &str, extra: &[String]) {
    let n: u64 = extra.iter().find_map(|a| a.strip_prefix("pings=")).and_then(|v| v.parse().ok()).unwrap_or(2000u64).clamp(100, 4096);
    let lead: u32 = extra.iter().find_map(|a| a.strip_prefix("lead=")).and_then(|v| v.parse().ok()).unwrap_or(1000u32);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let mut ib = vec![0u8; 4096];
    let info = ulib::audio_info(&mut ib).to_string();
    if info.contains("nenhuma interface") {
        res.info("ping", "sem aparelho de audio USB ativo: nada medido");
    } else {
        ulib::rt(true);
        let cpu = ulib::cpu();
        ulib::audio_latency(lead | ulib::audio::LATE_FLAG);
        ulib::sleep(500);
        let mut ok_all = true;
        for modo in [1u64, 2, 3, 4] {
            let r = ulib::audio_soak_val(31, modo << 32 | n);
            ok_all &= r == 0;
            ulib::sleep(50);
        }
        let mut tb = vec![0u8; 1024];
        let txt = ulib::audio_soak_text(32, &mut tb).to_string();
        ulib::audio_latency(0);
        ulib::rt(false);
        res.info("ping_config", &format!("{n} pings por modo (os 16 primeiros descartados), rig em rt no nucleo {cpu}, thread USB fixada no nucleo 3 em modo tardio com guarda {lead} us; so medida, fora das rodadas; nenhuma rodada de teste roda durante o ping"));
        res.info("ping_resultado", &format!("ida e volta nucleo 2 -> 3 -> 2 em ns (min, p50, p99, p999, max, media): {txt}"));
        res.info("ping_modos", "volta_real = a thread responde na proxima volta de audio_service (polling de hoje); flag_espera_ativa = a thread se dedica e gira lendo o flag; flag_ldaxr_wfe = como o anterior mas SEM SEV (a escrita no flag limpa o monitor exclusivo do LDAXR e acorda o WFE); flag_sev_wfe = a thread dorme em WFE e o nucleo 2 faz SEV");
        res.check("ping_respondeu", ok_all, "a thread USB respondeu nos 4 modos (se nao, o modo ficou 'sem_resposta' e o resto nao vale)");
    }
    let verdict = if res.total == res.pass { "OK" } else if res.pass == 0 { "FALHA" } else { "PARCIAL" };
    let mut text = format!("RESULTADO rig {verdict} {}/{}\n", res.pass, res.total);
    for l in &res.lines {
        text.push_str(l);
        text.push('\n');
    }
    let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
}

// ---- S1 INLINE: cadeia vazia DENTRO da thread de audio do kernel (docs/RIG.md 13.9) ---------------

/// `rig inline <pasta> [secs=5] [leads=1000,500,250,125]`: liga a PASSAGEM INLINE do motor de medida (modo 2 da malha: a thread de
/// audio copia a captura para a saida pacote a pacote, sem app, sem PRIME, sem syscall por bloco; porta so para o clique) e mede, por guarda
/// do modo tardio, T1 (clique -> 1o retorno, direto) e T2 (1o -> 2o retorno, pela passagem). O rig nao escreve audio nesse tempo.
fn inline_run(out: &str, extra: &[String]) {
    let secs = extra.iter().find_map(|a| a.strip_prefix("secs=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(5).clamp(3, 30);
    let leads: Vec<u32> = extra
        .iter()
        .find_map(|a| a.strip_prefix("leads="))
        .map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![1000, 500, 250, 125]);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let mut ib = vec![0u8; 4096];
    let info = ulib::audio_info(&mut ib).to_string();
    if info.contains("nenhuma interface") {
        res.info("inline", "sem aparelho de audio USB ativo: nada medido");
    } else {
        if let Some(l) = info.lines().find(|l| l.contains("taxas aceitas")) {
            res.info("taxas", l.trim());
        }
        if let Some(l) = info.lines().find(|l| l.contains("saida ativa")) {
            res.info("fluxo", l.trim());
        }
        ulib::rt(true);
        let mut alguma = false;
        for &lead in &leads {
            let before = ulib::audio_info(&mut ib).to_string();
            let (e0, u0) = (num_after_s(&before, "erros "), num_after_s(&before, "underruns "));
            ulib::audio_latency(lead | ulib::audio::LATE_FLAG);
            ulib::sleep(300);
            ulib::audio_soak_ctl(12, 2);
            ulib::audio_soak_ctl(0, 200);
            ulib::sleep(secs * 1000);
            ulib::audio_soak_ctl(1, 0);
            ulib::sleep(100);
            let mut pb = vec![0u8; 32768];
            let pares = ulib::audio_soak_text(13, &mut pb).to_string();
            ulib::audio_soak_ctl(12, 0);
            let after = ulib::audio_info(&mut ib).to_string();
            let (de, du) = (num_after_s(&after, "erros ").saturating_sub(e0), num_after_s(&after, "underruns ").saturating_sub(u0));
            let (mut t1, mut t2, mut acr) = (Vec::new(), Vec::new(), Vec::new());
            let (mut sem_d, mut sem_c) = (0usize, 0usize);
            for par in pares.split(';').filter(|p| !p.is_empty()) {
                let mut it = par.split(',');
                let a: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                let b: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                if a == 0 {
                    sem_d += 1;
                    continue;
                }
                t1.push(a);
                if b == 0 {
                    sem_c += 1;
                    continue;
                }
                t2.push(b);
                acr.push(b.saturating_sub(a));
            }
            for v in [&mut t1, &mut t2, &mut acr] {
                v.sort_unstable();
            }
            let st = |v: &[u32]| if v.is_empty() { String::from("N/A") } else { format!("min {} p50 {} p95 {} p99 {} max {} jitter {}", v[0], pct_exato(v, 0.5), pct_exato(v, 0.95), pct_exato(v, 0.99), v[v.len() - 1], v[v.len() - 1] - v[0]) };
            let ok = sem_d == 0 && sem_c == 0 && de == 0 && du == 0 && t2.len() >= 5;
            alguma |= ok;
            let eff = (lead / 125).clamp(1, 464) * 125;
            let l = format!(
                "lead {lead} us (efetivo {eff}) tardio: cliques {} (sem retorno direto {sem_d}, pela passagem {sem_c}); direto (us) {}; pela passagem (us) {}; acrescimo (us) {}; erros +{de} underruns +{du} => {}",
                t1.len() + sem_d,
                st(&t1),
                st(&t2),
                st(&acr),
                if ok { "ESTAVEL" } else { "INSTAVEL" }
            );
            println!("{l}");
            res.info("inline", &l);
        }
        ulib::audio_latency(0);
        ulib::rt(false);
        res.check("inline_algum_estavel", alguma, "nenhuma guarda estavel com a passagem inline");
    }
    let verdict = if res.total == res.pass { "OK" } else if res.pass == 0 { "FALHA" } else { "PARCIAL" };
    let mut text = format!("RESULTADO rig {verdict} {}/{}\n", res.pass, res.total);
    text.push_str(&h46_txt());
    for l in &res.lines {
        text.push_str(l);
        text.push('\n');
    }
    let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
}

// ---- R1b: sentinela do IN (docs/transport/RELATORIO_JANELA_IN_OUT.md) -------------------------------------------------------------

/// `rig sentinela <pasta> [janelas=10]`: liga a sentinela do IN no kernel (so leitura; drivers/transport_exp.rs), deixa ~2,1 s por janela
/// (16384 registros = ~2 s de pacotes) e mede, por pacote de captura: a FASE (us desde a ultima mudanca de MFINDEX vista) em que o 1o word e o
/// word do 4o quadro deixam de ser o padrao (= o dado apareceu na RAM), a fase do EVENTO (T1) e a diferenca evento - dado. Nada e escrito no
/// audio; o fluxo normal segue. Grava `<pasta>/sentinela.txt` (RESUMO + registros em CSV) e `resultado.txt`.
fn sentinela_run(out: &str, extra: &[String]) {
    let janelas = extra.iter().find_map(|a| a.strip_prefix("janelas=")).and_then(|v| v.parse::<usize>().ok()).unwrap_or(10).clamp(1, 60);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let mut ib = vec![0u8; 4096];
    let info = ulib::audio_info(&mut ib).to_string();
    let mut csv = String::from("# mf,dmf_dado,dmf_meio,fase_dado_us,fase_meio_us,fase_evento_us,evento_menos_dado_us,quadros\n");
    let (mut fd, mut fm, mut fe, mut de, mut dm): (Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut total, mut sem_dado, mut sem_meio, mut dmf_dist) = (0usize, 0usize, 0usize, [0usize; 4]);
    let mut freq = 0u64;
    if info.contains("nenhuma interface") {
        res.info("sentinela", "sem aparelho de audio USB ativo: nada medido");
    } else {
        if let Some(l) = info.lines().find(|l| l.contains("saida ativa")) {
            res.info("fluxo", l.trim());
        }
        let mut buf = vec![0u8; 256 * 1024];
        // A thread de audio so gira em laco ocupado (core 3) no modo de BAIXA LATENCIA; no normal acorda a cada ~10 ms e trata 80 eventos de uma vez
        // (a 1a colheita, #0235, mediu isso: 98,8% dos pacotes sem dado visto). Lead 3 ms conforme (sem modo tardio, nada escrito em TD entregue).
        ulib::audio_latency(3000);
        ulib::sleep(300);
        for _ in 0..janelas {
            ulib::audio_soak_ctl(23, 1);
            ulib::sleep(2100);
            ulib::audio_soak_ctl(23, 0);
            let mut tb = vec![0u8; 256];
            let t = ulib::audio_soak_text(25, &mut tb).to_string();
            let kv = |k: &str| -> u64 { t.split_whitespace().find_map(|w| w.strip_prefix(k)).and_then(|v| v.parse().ok()).unwrap_or(0) };
            freq = kv("freq=").max(1);
            let n = kv("n=") as usize;
            let tick_mf = (freq / 8000).max(1);
            let to_tenth_us = |ticks: u64| ((ticks * 10_000_000) / freq) as u32; // decimos de us
            let mut de_i = 0usize;
            while de_i < n {
                let got = ulib::audio_sent_bytes(&mut buf, de_i);
                if got < 32 {
                    break;
                }
                for r in buf[..got].chunks_exact(32) {
                    let w = |i: usize| u64::from_le_bytes(r[i * 8..i * 8 + 8].try_into().unwrap());
                    let (e1, e2, e3) = (w(1), w(2), w(3));
                    let mf = (e1 & 0x3FFF) as u32;
                    let dmf_d = ((e1 >> 14) & 3) as usize;
                    let dmf_m = ((e1 >> 16) & 3) as usize;
                    let (ok_d, ok_m) = ((e1 >> 18) & 1 != 0, (e1 >> 19) & 1 != 0);
                    let quadros = (e1 >> 20) & 0xFF;
                    let (ph_d, ph_m, ph_e) = (e2 & 0xFFFF_FFFF, e2 >> 32, e3);
                    total += 1;
                    if !ok_d {
                        sem_dado += 1;
                    }
                    if !ok_m {
                        sem_meio += 1;
                    }
                    if ok_d {
                        dmf_dist[dmf_d.min(3)] += 1;
                        let ev_dado = (ph_e + dmf_d as u64 * tick_mf).saturating_sub(ph_d);
                        fd.push(to_tenth_us(ph_d));
                        de.push(to_tenth_us(ev_dado));
                        if csv.len() < 300_000 {
                            csv.push_str(&format!(
                                "{mf},{dmf_d},{},{:.1},{:.1},{:.1},{:.1},{quadros}\n",
                                if ok_m { dmf_m as i64 } else { -1 },
                                to_tenth_us(ph_d) as f64 / 10.0,
                                if ok_m { to_tenth_us(ph_m) as f64 / 10.0 } else { -1.0 },
                                to_tenth_us(ph_e) as f64 / 10.0,
                                to_tenth_us(ev_dado) as f64 / 10.0
                            ));
                        }
                    }
                    if ok_m {
                        fm.push(to_tenth_us(ph_m));
                        dm.push(to_tenth_us((ph_e + dmf_m as u64 * tick_mf).saturating_sub(ph_m)));
                    }
                    fe.push(to_tenth_us(ph_e));
                }
                de_i += got / 32;
            }
        }
        ulib::audio_latency(0);
        for v in [&mut fd, &mut fm, &mut fe, &mut de, &mut dm] {
            v.sort_unstable();
        }
        let st = |nome: &str, v: &[u32]| {
            if v.is_empty() {
                format!("{nome} N/A")
            } else {
                format!(
                    "{nome} min {:.1} p1 {:.1} p50 {:.1} p99 {:.1} max {:.1} us",
                    v[0] as f64 / 10.0,
                    pct_exato(v, 0.01) as f64 / 10.0,
                    pct_exato(v, 0.5) as f64 / 10.0,
                    pct_exato(v, 0.99) as f64 / 10.0,
                    v[v.len() - 1] as f64 / 10.0
                )
            }
        };
        let linha = format!(
            "RESUMO sentinela: pacotes {total} (dado visto {}, meio visto {}; sem dado {sem_dado}, sem meio {sem_meio}); dmf do dado 0/1/2/3+: {}/{}/{}/{}; {}; {}; {}; {}; {}",
            total - sem_dado,
            total - sem_meio,
            dmf_dist[0],
            dmf_dist[1],
            dmf_dist[2],
            dmf_dist[3],
            st("fase_dado", &fd),
            st("fase_meio", &fm),
            st("fase_evento", &fe),
            st("evento_menos_dado", &de),
            st("evento_menos_meio", &dm)
        );
        println!("{linha}");
        res.info("sentinela", &linha);
        res.info("sentinela_clock", &format!("contador {freq} Hz; fase = ticks desde a ultima mudanca de MFINDEX vista pelo laco (resolucao ~ periodo do laco)"));
        res.check("sentinela_n", total >= 5_000, &format!("poucos pacotes medidos ({total})"));
        res.check("sentinela_dado_visto", total > 0 && sem_dado * 10 <= total, &format!("dado nao visto em {sem_dado} de {total} pacotes (laco lento ou padrao ausente)"));
        let _ = grava(&join(out, "sentinela.txt"), format!("{linha}\n{csv}").as_bytes());
    }
    let verdict = if res.total == res.pass { "OK" } else if res.pass == 0 { "FALHA" } else { "PARCIAL" };
    let mut text = format!("RESULTADO sentinela {verdict} {}/{}\n", res.pass, res.total);
    for l in &res.lines {
        text.push_str(l);
        text.push('\n');
    }
    let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
}

// ---- troca de taxa no kernel NORMAL (`rig taxa`) e diagnostico do fluxo (`rig diag`), docs/RIG.md 13.11 ----------------

/// Grava um arquivo de resultado de qualquer tamanho: ate 60 KiB numa chamada so (o kernel recusa acima disso, syscall FS op 9);
/// acima, em etapas (`ulib::fs::Writer`, so em /dados). No #0181 o resultado.txt do g0_192000 e todos os traco_*.txt passaram de
/// 60 KiB e nao foram gravados.
/// H-46 do #0213 (travamento recorrente de 46 a 47 ms): as ultimas 32 gravacoes do rig (instante em ms desde o boot, duracao em ms,
/// bytes) saem no resultado (`INFO gravacoes_dados`), ao lado dos intervalos > 5 ms da thread de audio do kernel (`INFO gap_audio`),
/// no mesmo relogio, para a colheita cruzar os dois.
static GRAV_T: [AtomicU64; 32] = [const { AtomicU64::new(0) }; 32];
static GRAV_D: [AtomicU64; 32] = [const { AtomicU64::new(0) }; 32];
static GRAV_N: AtomicUsize = AtomicUsize::new(0);
fn grava(path: &str, data: &[u8]) -> bool {
    let t0 = ulib::uptime_ms();
    let ok = grava0(path, data);
    let k = GRAV_N.fetch_add(1, Ordering::Relaxed) % 32;
    GRAV_T[k].store(t0, Ordering::Relaxed);
    GRAV_D[k].store(((ulib::uptime_ms() - t0) << 32) | (data.len() as u64 & 0xFFFF_FFFF), Ordering::Relaxed);
    ok
}
fn gravacoes_txt() -> String {
    let n = GRAV_N.load(Ordering::Relaxed);
    let mut t = format!("{n} gravacoes do rig; ultimas (ms_desde_boot:duracao_ms:bytes):");
    for i in n.saturating_sub(32)..n {
        let d = GRAV_D[i % 32].load(Ordering::Relaxed);
        t.push_str(&format!(" {}:{}:{}", GRAV_T[i % 32].load(Ordering::Relaxed), d >> 32, d & 0xFFFF_FFFF));
    }
    t
}
/// H-46: as duas linhas (gravacoes do rig e intervalos > 5 ms do audio, no mesmo relogio de ms desde o boot) que vao logo depois da
/// 1a linha de todo resultado do rig; a gravacao do proprio arquivo entra so na lista do proximo resultado.
fn h46_txt() -> String {
    let mut ib = vec![0u8; 2048];
    let t = ulib::audio_info(&mut ib).to_string();
    format!("INFO gravacoes_dados: {} (agora {} ms)\nINFO gap_audio: {}\n", gravacoes_txt(), ulib::uptime_ms(),
        t.lines().find(|l| l.contains("gaps>5ms")).map_or("nenhum intervalo > 5 ms desde o boot", |l| l.trim()))
}
fn grava0(path: &str, data: &[u8]) -> bool {
    if data.len() <= 60 * 1024 {
        return ulib::fs::write(path, data);
    }
    let _ = ulib::fs::remove(path);
    match ulib::fs::Writer::begin(path, data.len() as u64) {
        Some(mut w) => {
            for c in data.chunks(32 * 1024) {
                if !w.write(c) {
                    return false;
                }
            }
            w.finish()
        }
        // sem a particao exFAT (QEMU) nao ha gravacao em etapas: guarda ao menos os primeiros 60 KiB (o resto se perde)
        None => {
            let _ = ulib::fs::write(path, &data[..60 * 1024]);
            false
        }
    }
}

fn grava_res(out: &str, res: &Res) {
    let verdict = if res.total == res.pass { "OK" } else if res.pass == 0 { "FALHA" } else { "PARCIAL" };
    let mut text = format!("RESULTADO rig {verdict} {}/{}\n", res.pass, res.total);
    text.push_str(&h46_txt());
    for l in &res.lines {
        text.push_str(l);
        text.push('\n');
    }
    let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
}

/// Linha DIAG do kernel (op 18): taxa, GET_CUR, CS_CLOCK_VALID, pacotes IN/OUT, feedback, erros, underruns, pico por canal. Le e zera.
fn diag_kernel() -> String {
    // 4 KiB: com 1 KiB a lista dos primeiros eventos do cursor tardio (P4, #0179) saia cortada no meio
    let mut b = vec![0u8; 4096];
    ulib::audio_soak_text(18, &mut b).to_string()
}

/// `rig diag <pasta> [secs=2] [zera]`: espera `secs` e grava a linha DIAG. Sem `zera`, a linha cobre tudo desde a DIAG anterior (no
/// rig_192u, a abertura do `rig taxa`): as faixas e o PICO por canal incluem os cliques da varredura. Com `zera`, so os `secs` sem clique
/// (o pico vira o ruido de fundo: no #0175 deu c1=712, 0,0%).
fn diag_run(out: &str, extra: &[String]) {
    let secs = extra.iter().find_map(|a| a.strip_prefix("secs=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(2).clamp(1, 30);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    if extra.iter().any(|a| a == "zera") {
        let _ = diag_kernel();
    }
    ulib::sleep(secs * 1000);
    res.info("diag", &diag_kernel());
    grava_res(out, &res);
}

/// `rig taxa <pasta> hz=N`: pede a taxa N ao kernel (op 17; 0 = 48 kHz) e REINICIA o fluxo por inteiro (reset da porta + enumeracao, o mesmo
/// caminho do boot, que le a taxa pedida). Confere a taxa ativa e grava a DIAG de 2 s sem clique. O kernel normal so muda de taxa assim;
/// um boot novo sempre volta a 48 kHz. Taxa que o aparelho nao serve: o kernel fica em 48 kHz e isto vira FALHA (nao simula).
fn taxa_run(out: &str, extra: &[String]) {
    let hz = extra.iter().find_map(|a| a.strip_prefix("hz=")).and_then(|v| v.parse::<u32>().ok()).unwrap_or(48000);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let mut ib = vec![0u8; 4096];
    let antes = ulib::audio_info(&mut ib).to_string();
    if antes.contains("nenhuma interface") {
        res.info("taxa", "sem aparelho de audio USB ativo: nada feito");
        grava_res(out, &res);
        return;
    }
    if let Some(l) = antes.lines().find(|l| l.contains("taxas aceitas")) {
        res.info("taxas", l.trim());
    }
    ulib::audio_soak_ctl(17, if hz == 48000 { 0 } else { hz as u64 });
    let t0 = ulib::uptime_ms();
    let r = reiniciar_fluxo(true, String::new(), true);
    res.info("reinicio", &match &r { Ok(()) => format!("reinicio completo do fluxo em {} ms", ulib::uptime_ms() - t0), Err(e) => format!("FALHOU: {e}") });
    // assentamento: espera o fluxo ativo e a entrada andando (ate 5 s)
    let mut ativa = 0u32;
    let t1 = ulib::uptime_ms();
    while ulib::uptime_ms() - t1 < 5000 {
        let i = ulib::audio_info(&mut ib).to_string();
        ativa = current_rate(&i).unwrap_or(0);
        if ativa != 0 && i.contains("entrada:") && !i.contains("entrada: desligada") {
            break;
        }
        ulib::sleep(100);
    }
    ulib::sleep(1000);
    let _ = diag_kernel();
    ulib::sleep(2000);
    let d = diag_kernel();
    res.info("taxa_ativa", &format!("pedida {hz} Hz, ativa {ativa} Hz, {} amostras por microquadro", ativa.div_ceil(8000)));
    res.info("diag_abertura", &d);
    {
        // P3: fase da abertura (op 10, gravado no start() do fluxo): MFINDEX das campainhas e dos 1os eventos, filas e feedback iniciais
        let mut b = vec![0u8; 2048];
        res.info("abertura_fase", ulib::audio_soak_text(10, &mut b));
    }
    res.check("taxa", r.is_ok() && ativa == hz, &format!("pedida {hz} Hz, ativa {ativa} Hz (o kernel volta a 48 kHz se o aparelho ou o pacote nao servem)"));
    grava_res(out, &res);
}

// ---- P3: boots independentes (docs/ENVELOPE_OPERACIONAL_XHCI.md) --------------------------------

/// Le um arquivo de texto pequeno (vazio se nao existe).
fn le_txt(path: &str) -> String {
    let mut b = vec![0u8; 24 * 1024];
    match ulib::read_file(path, &mut b) {
        Some(n) => String::from_utf8_lossy(&b[..n]).into_owned(),
        None => String::new(),
    }
}

/// Lista do `atrasos=` como texto "a,b,c". `atrasos=@/caminho` le a lista de um arquivo (numeros separados por virgula, espaco ou
/// linha; `#` comenta ate o fim da linha): o `sh` corta argumento de script em 48 bytes e linha expandida em 256 sem avisar (#0184), e a
/// grade da LCPC (39 cargas) nao cabe na linha.
fn lista_atrasos(extra: &[String]) -> Option<String> {
    let v = extra.iter().find_map(|a| a.strip_prefix("atrasos="))?;
    let Some(path) = v.strip_prefix('@') else { return Some(String::from(v)) };
    let txt = le_txt(path);
    let itens: Vec<&str> = txt.lines().map(|l| l.split('#').next().unwrap_or("")).flat_map(|l| l.split(|c: char| c == ',' || c.is_whitespace())).filter(|x| !x.is_empty()).collect();
    Some(itens.join(","))
}

/// Acrescenta uma linha ao log do P3 (o arquivo e pequeno: le e regrava).
/// Registro do p3boot: so no arquivo (a tela mostra so as linhas "n/N", docs/TESTES.md "Tela").
fn p3_log(out: &str, l: &str) {
    let path = join(out, "log.txt");
    let mut t = le_txt(&path);
    t.push_str(&format!("{} ms: {l}
", ulib::uptime_ms()));
    let _ = grava(&path, t.as_bytes());
}

/// Roda `/bin/rig <args>` como processo filho e espera (o mesmo `rig taxa`/`rig vivo` dos pacotes, um processo por medida).
fn rig_filho(args: &str) -> Option<i64> {
    let pid = ulib::spawn("/bin/rig", args)?;
    ulib::wait(pid)
}

/// `rig p3boot <pasta> pacote=NNNN [boots=10] [max=12] [secs=8]`: chamado pelo `/autostart` do pacote do P3. A cada boot: mede a
/// abertura do BOOT (48 kHz, sem reinicio) e depois reabre a 96, 192 e 48 kHz (`rig taxa`), cada uma com `rig vivo ... malha` na
/// guarda 0 e cadeia vazia; grava tudo em <pasta>/bNN e REINICIA o Pi. Protecoes (decisao do usuario, 2026-12-04):
/// - so age se o `/pacote.txt` for o pacote `pacote=` (outro pacote gravado depois = inerte, o `/autostart` que sobrar nao faz nada);
/// - a contagem de boots e gravada ANTES de medir: um travamento ou reboot no meio nao repete para sempre;
/// - para em `boots` boots (ou `max`, o teto) e com a marca `<pasta>/parar` (criada tambem se o audio nao aparecer);
/// - quando para, apenas termina: o kernel abre o menu (boot normal).
fn p3boot(out: &str, extra: &[String]) {
    let get = |k: &str, d: u64| extra.iter().find_map(|a| a.strip_prefix(k)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(d);
    let boots = get("boots=", 10).clamp(1, 30);
    let max = get("max=", 12).clamp(boots, 32);
    let secs = get("secs=", 8).clamp(3, 60);
    let pac = extra.iter().find_map(|a| a.strip_prefix("pacote=")).unwrap_or("");
    let pt = le_txt("/pacote.txt");
    if pac.is_empty() || !pt.lines().next().unwrap_or("").contains(&format!("#{pac}")) {
        println!("p3boot: o cartao nao e o pacote #{pac} do P3 ({}): nada a fazer", pt.lines().next().unwrap_or("sem /pacote.txt"));
        return;
    }
    if ulib::fs::stat("/dados").is_none() {
        println!("p3boot: /dados nao montado: nada a fazer (sem reinicio)");
        return;
    }
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    if ulib::fs::stat(&join(out, "parar")).is_some() {
        p3_log(out, "marca parar presente: sem medida e sem reinicio (boot normal)");
        return;
    }
    let k: u64 = le_txt(&join(out, "estado.txt")).trim().parse().unwrap_or(0);
    if k >= boots || k >= max {
        if ulib::fs::stat(&join(out, "fim.txt")).is_none() {
            let _ = grava(&join(out, "fim.txt"), format!("P3 boots concluidos: {k} de {boots} (teto {max})
").as_bytes());
            p3_log(out, &format!("concluido: {k} boots; daqui em diante boot normal"));
        }
        return;
    }
    let n = k + 1;
    // Tela: modo mudo (os `rig` filhos nao aparecem) e uma linha "n/N" por etapa, N = 4 etapas por boot x boots (docs/TESTES.md "Tela").
    // As mensagens dos drivers do kernel ainda aparecem.
    ulib::quiet(true);
    let total = 4 * boots;
    let tela = |etapa: u64, txt: &str| println!("{}/{total} boot {n} de {boots}: {txt}", (n - 1) * 4 + etapa);
    // a contagem vai ANTES de qualquer medida (protecao contra laco)
    let _ = grava(&join(out, "estado.txt"), format!("{n}
").as_bytes());
    p3_log(out, &format!("boot {n} de {boots}: iniciado"));
    // espera o audio do boot (ate 40 s)
    let mut ib = vec![0u8; 4096];
    let t0 = ulib::uptime_ms();
    let mut ok = false;
    while ulib::uptime_ms() - t0 < 40_000 {
        let i = ulib::audio_info(&mut ib).to_string();
        if current_rate(&i).unwrap_or(0) != 0 && i.contains("entrada:") && !i.contains("entrada: desligada") {
            ok = true;
            break;
        }
        ulib::sleep(250);
    }
    // `semaudio=1` so para o QEMU (o aparelho falso nao informa taxa): mede mesmo sem audio ativo
    if !ok && extra.iter().any(|a| a == "semaudio=1") {
        ok = true;
    }
    if !ok {
        let _ = grava(&join(out, "parar"), format!("boot {n}: sem audio USB ativo em 40 s
").as_bytes());
        p3_log(out, &format!("boot {n}: sem audio USB em 40 s: marca parar criada, sem reinicio"));
        println!("RESULTADO p3boot FALHOU: sem audio USB em 40 s no boot {n}; marca parar criada, sem reinicio");
        ulib::quiet(false);
        return;
    }
    let b = join(out, &format!("b{n:02}"));
    let _ = ulib::fs::mkdir(&b);
    ulib::sleep(3000);
    {
        // abertura do BOOT: o estado de inicio do fluxo (op 10) e a DIAG antes de qualquer reinicio
        let mut sb = vec![0u8; 2048];
        let f = ulib::audio_soak_text(10, &mut sb).to_string();
        let d = diag_kernel();
        let _ = grava(&join(&b, "abertura_boot.txt"), format!("INFO boot: {n} (uptime {} ms)
INFO abertura_fase: {f}
INFO diag_abertura: {d}
", ulib::uptime_ms()).as_bytes());
    }
    let vivo = |pasta: &str, blk: u32| format!("vivo {pasta} passa malha block={blk} secs={secs} lat=0t cadeia=vazia prime=0 fila=1");
    tela(1, "48 kHz, abertura do boot");
    let r0 = rig_filho(&vivo(&join(&b, "boot48"), 6));
    p3_log(out, &format!("boot {n}: abertura do boot (48 kHz) medida (codigo {r0:?})"));
    for (i, (hz, blk)) in [(96000u32, 12u32), (192000, 24), (48000, 6)].into_iter().enumerate() {
        tela(2 + i as u64, &format!("{} kHz, reabertura", hz / 1000));
        let rt = rig_filho(&format!("taxa {} hz={hz}", join(&b, &format!("t{hz}"))));
        let rv = rig_filho(&vivo(&join(&b, &format!("v{hz}")), blk));
        p3_log(out, &format!("boot {n}: {hz} Hz reaberto e medido (codigos {rt:?} {rv:?})"));
    }
    if n < boots {
        p3_log(out, &format!("boot {n}: reiniciando"));
        println!("RESULTADO p3boot: boot {n} de {boots} medido; reiniciando");
        ulib::sleep(1500);
        ulib::reboot();
    }
    let _ = grava(&join(out, "fim.txt"), format!("P3 boots concluidos: {n} de {boots}
").as_bytes());
    p3_log(out, &format!("boot {n}: ultimo boot medido; fim (sem reinicio)"));
    println!("RESULTADO p3boot OK {n}/{boots} boots");
    ulib::quiet(false);
}

// ---- varredura do lead sozinha (`rig lead`, docs/AUDIO.md §6 e docs/TESTES.md) ---------------------

fn ms3(us: u32) -> String {
    format!("{}.{:03}", us / 1000, us % 1000)
}

/// Uma linha RESUMO (mesmo formato do `audio lat`).
fn resumo_line(m: &ulib::audio::Measure) -> String {
    let tag = if m.late { " tardio" } else { "" };
    if m.n == 0 {
        return format!("RESUMO lead {}{tag}: NADA VOLTOU ({}/{} perdidos), erros +{}, underruns +{}, gap_audio {} us (>5ms: {}, >20ms: {})", ms3(m.eff_us), m.lost, m.rounds, m.errors, m.underruns, m.max_gap_us, m.gaps5, m.big_gaps);
    }
    let ms = |us: u32| us as f32 / 1000.0;
    let nivel = if m.pk_min > 0 || m.noise > 0 {
        format!(", pico {:.1}..{:.1} dBFS ({}..{}) ruido {:.1} dBFS ({}) margem {:.1} dB sobre o limiar de -42.9 dBFS", ulib::audio::dbfs(m.pk_min), ulib::audio::dbfs(m.pk_max), m.pk_min, m.pk_max, ulib::audio::dbfs(m.noise), m.noise, ulib::audio::dbfs(m.pk_min) - ulib::audio::dbfs(60_000))
    } else {
        String::new()
    };
    format!(
        "RESUMO lead {}{tag}: mediana {:.2} min {:.2} max {:.2} jitter {:.2} ms, perdas {}/{}, erros +{}, underruns +{}, gap_audio {} us (>5ms: {}, >20ms: {}){nivel}",
        ms3(m.eff_us),
        ms(m.med),
        ms(m.min),
        ms(m.max),
        ms(m.max - m.min),
        m.lost,
        m.rounds,
        m.errors,
        m.underruns,
        m.max_gap_us,
        m.gaps5,
        m.big_gaps
    )
}

/// Uma linha RESUMO lida de volta: (lead em us, tardio?, voltou?, estavel?, mediana em texto, jitter em texto).
fn parse_resumo(l: &str) -> Option<(u32, bool, bool, bool, String, String)> {
    let t: Vec<&str> = l.split_whitespace().collect();
    if t.len() < 5 || t[0] != "RESUMO" || t[1] != "lead" {
        return None;
    }
    let lead: f32 = t[2].trim_end_matches(':').parse().ok()?;
    let late = t[3] == "tardio:";
    let back = !l.contains("NADA VOLTOU");
    let val = |key: &str| t.iter().position(|x| *x == key).and_then(|i| t.get(i + 1)).map(|v| v.trim_end_matches(',').to_string());
    let stable = back
        && val("perdas").map_or(false, |v| v.starts_with("0/"))
        && val("erros").map_or(false, |v| v == "+0")
        && val("underruns").map_or(false, |v| v == "+0");
    let med = val("mediana").unwrap_or_default();
    let jit = val("jitter").unwrap_or_default();
    Some(((lead * 1000.0 + 0.5) as u32, late, back, stable, med, jit))
}

/// `rig lead <pasta> [modo=atual|tardio|todos] [carga] [n=<cliques>]`: varre o lead (passos de 125 us) com o cabo Main 1 ->
/// entrada 1 e grava as linhas RESUMO em `<pasta>/lead.txt` (acrescenta) e o veredito em `<pasta>/resultado.txt`. Sem Quantum
/// ou sem o clique voltando, so INFO/MANUAL (nunca FALHA). Para em ~52 s para caber no TS_LIMITE de 60 s.
fn lead(out: &str, extra: &[String]) {
    let started = ulib::uptime_ms();
    let (mut atual, mut tardio, mut carga, mut piso) = (true, true, false, false);
    let mut spins = 2usize;
    let mut inversa = false;
    let mut kernel = false; // medida dentro da thread de audio (core 3) em vez do laco de usuario
    let clicks = if extra.iter().any(|a| a == "modo=piso") { 25usize } else { 15usize }; // ~3,4 s por 15 cliques
    for a in extra {
        match a.as_str() {
            "modo=atual" => tardio = false,
            "modo=tardio" => atual = false,
            "modo=todos" => {}
            // explora o piso do tardio abaixo de 0,5 ms (mais cliques por passo)
            "modo=piso" => {
                atual = false;
                tardio = true;
                piso = true;
            }
            "carga" => carga = true,
            "kernel" => kernel = true,
            // ordem dos passos tardios invertida (do menor lead para o maior): separa "posicao na varredura" de "valor do lead"
            "inversa" => inversa = true,
            "carga3" => {
                carga = true;
                spins = 3;
            }
            _ => {}
        }
    }
    let lat_steps: &[u32] = if carga { &[2500, 2250] } else { &[3000, 2500, 2375, 2250, 2125, 2000] };
    let late_steps: &[u32] = if piso {
        &[500, 375, 250, 125]
    } else if carga {
        &[2500, 1500, 1000, 500]
    } else {
        &[2500, 2000, 1500, 1000, 750, 500, 375, 250, 125]
    };
    let mut plan: Vec<u32> = Vec::new();
    if atual {
        plan.extend_from_slice(lat_steps);
    }
    if tardio {
        if inversa {
            plan.extend(late_steps.iter().rev().map(|x| x | ulib::audio::LATE_FLAG));
        } else {
            plan.extend(late_steps.iter().map(|x| x | ulib::audio::LATE_FLAG));
        }
    }
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut lines: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut cut = false;
    // Esta thread fica rt (cores 2 e 3 reservados) A VARREDURA TODA e ANTES de criar a carga: assim a reserva nao oscila entre
    // os passos e os processos de carga nascem ja fora dos cores do audio.
    ulib::rt(true);
    // carga: 2 processos ocupando CPU durante a medida (como `rig jitter`)
    let mut pids = [0u64; 3];
    if carga {
        let secs = plan.len() as u64 * (clicks as u64 / 4 + 2) + 4;
        for p in pids.iter_mut().take(spins) {
            *p = ulib::spawn("/bin/rig", &format!("spin {secs}")).unwrap_or(0);
        }
        ulib::sleep(300);
    }
    println!("rig lead: {} passos, {clicks} cliques cada{}", plan.len(), if carga { ", com carga de CPU" } else { "" });
    for (k, arg) in plan.iter().enumerate() {
        if ulib::uptime_ms() - started > 52_000 {
            cut = true;
            notes.push(format!("cortado por tempo apos {k} de {} passos (TS_LIMITE)", plan.len()));
            break;
        }
        lines.push(format!("# passo {} (lead {} us{}) inicio t={} ms", k + 1, arg & !ulib::audio::LATE_FLAG, if arg & ulib::audio::LATE_FLAG != 0 { " tardio" } else { "" }, ulib::uptime_ms()));
        let mut m = if kernel {
            let mut ib = vec![0u8; 2048];
            if ulib::audio_info(&mut ib).contains("nenhuma interface") {
                ulib::audio::Measure { no_input: true, ..Default::default() }
            } else {
                measure_kernel(*arg, clicks)
            }
        } else {
            ulib::audio::loopback_measure(*arg, clicks, true)
        };
        if kernel {
            m.rounds = m.rounds.max(1);
        }
        if m.no_input {
            notes.push(String::from("INFO lead: sem entrada de audio (Quantum desligada ou sem alternativa de captura): nada medido"));
            lines.clear();
            break;
        }
        let mut line = resumo_line(&m);
        if kernel {
            line.push_str(" medida=kernel");
        }
        // NADA e impresso na tela durante a varredura (rolar o console e caro): as linhas saem todas no fim

        // primeiro passo (o mais folgado) sem retorno: o cabo nao esta ligado; os demais passos so gastariam tempo
        if k == 0 && m.n == 0 && m.peak < 60_000 && atual && (*arg & !ulib::audio::LATE_FLAG) >= 2500 {
            lines.push(line);
            notes.push(String::from("MANUAL lead: o clique nao voltou nem no lead mais folgado: confira o cabo Main 1 -> entrada 1 (ganho no minimo, entrada de linha)"));
            break;
        }
        lines.push(line);
    }
    {
        // os ultimos intervalos > 5 ms da thread de audio (instante em ms desde o boot), para comparar com os `# passo ... t=` acima
        let mut ib = vec![0u8; 2048];
        let t = ulib::audio_info(&mut ib).to_string();
        if let Some(l) = t.lines().find(|l| l.contains("gaps>5ms")) {
            notes.push(format!("gap_audio {}", l.trim()));
        }
    }
    if kernel {
        ulib::audio_latency(0);
    }
    ulib::rt(false);
    for p in pids {
        if p != 0 {
            ulib::wait(p);
        }
    }
    for l in lines.iter().filter(|l| l.starts_with("RESUMO")) {
        println!("{l}");
    }
    // acrescenta ao lead.txt
    let path = join(out, "lead.txt");
    let mut buf = vec![0u8; 24 * 1024];
    let mut all = match read_all(&path, &mut buf) {
        Ok(n) => String::from_utf8_lossy(&buf[..n]).to_string(),
        Err(_) => String::new(),
    };
    all.push_str(&format!("# topologia_usb: {}\n", topologia()));
    all.push_str(&format!("# rig lead{}{} modo={} cliques={clicks}{}\n", if carga { " carga" } else { "" }, if kernel { " medida=kernel" } else { "" }, if atual && tardio { "todos" } else if atual { "atual" } else { "tardio" }, if cut { " [cortado]" } else { "" }));
    for l in &lines {
        all.push_str(l);
        all.push('\n');
    }
    for n in &notes {
        all.push_str(&format!("# {n}\n"));
    }
    if all.len() > 20_000 {
        // o arquivo de texto cresce ate 24 KiB: guarda so o final (em limite de linha)
        let cut = all.len() - 14_000;
        let nl = all[cut..].find('\n').map_or(cut, |i| cut + i + 1);
        all = all[nl..].to_string();
    }
    let _ = grava(&path, all.as_bytes());
    // veredito, refeito a partir de tudo que ja esta no lead.txt (varias linhas de plano acumulam)
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let parsed: Vec<_> = all.lines().filter_map(parse_resumo).collect();
    for (name, late) in [("atual", false), ("tardio", true)] {
        let mine: Vec<_> = parsed.iter().filter(|p| p.1 == late).collect();
        if mine.is_empty() {
            continue;
        }
        let back_any = mine.iter().any(|p| p.2);
        let stable: Vec<_> = mine.iter().filter(|p| p.3).collect();
        match stable.iter().min_by_key(|p| p.0) {
            Some(b) => {
                res.ok(&format!("lead_estavel_{name}"));
                res.info(&format!("menor_lead_estavel_{name}"), &format!("{} ms (mediana {} ms, jitter {} ms)", ms3(b.0), b.4, b.5));
            }
            None if back_any => res.fail(&format!("lead_estavel_{name}"), "o clique volta, mas nenhum passo ficou sem perdas, erros e underruns (veja lead.txt)"),
            None => res.info(&format!("lead_{name}"), "o clique nao voltou em nenhum passo (sem cabo ou sem Quantum): nada a avaliar"),
        }
        if let Some(first_bad) = mine.iter().filter(|p| !p.2).max_by_key(|p| p.0) {
            res.info(&format!("limite_{name}"), &format!("nada volta a partir de {} ms para baixo", ms3(first_bad.0)));
        }
    }
    for n in &notes {
        if let Some(rest) = n.strip_prefix("MANUAL lead: ") {
            res.manual("lead", rest);
        } else if let Some(rest) = n.strip_prefix("INFO lead: ") {
            res.info("lead", rest);
        } else {
            res.info("lead", n);
        }
    }
    // Hipoteses desta rodada, ditas pelo proprio resultado
    let run: Vec<_> = lines.iter().filter_map(|l| parse_resumo(l)).collect();
    if piso {
        let stable_late: Vec<_> = run.iter().filter(|p| p.1 && p.3).collect();
        match stable_late.iter().min_by_key(|p| p.0) {
            Some(b) if b.0 < 500 => res.info("hipotese_piso", &format!("CONFIRMADA: o tardio fica estavel abaixo de 0,5 ms; menor lead estavel desta rodada {} ms (total {} ms)", ms3(b.0), b.4)),
            Some(b) => res.info("hipotese_piso", &format!("NAO CONFIRMADA: o menor lead estavel e {} ms (0,5 ms ou mais): abaixo disso instavel ou sem retorno", ms3(b.0))),
            None => res.info("hipotese_piso", "SEM DADO: nenhum passo estavel nesta rodada (sem cabo, sem Quantum ou instavel em todos)"),
        }
    }
    if carga {
        let late_run: Vec<_> = run.iter().filter(|p| p.1).collect();
        if late_run.is_empty() {
            res.info("hipotese_carga", "SEM DADO: nenhum passo tardio rodou");
        } else {
            let bad: Vec<String> = late_run.iter().filter(|p| !p.3).map(|p| ms3(p.0)).collect();
            if bad.is_empty() {
                res.info("hipotese_carga", "CONFIRMADA: a instabilidade do tardio sob carga SUMIU (todos os passos estaveis com 2 processos de carga)");
            } else {
                res.info("hipotese_carga", &format!("NAO CONFIRMADA: o tardio sob carga ainda falha em: {} ms (veja gap_audio nas linhas RESUMO: gap grande = a thread de audio parou)", bad.join(", ")));
            }
        }
    }
    res.manual("kernel_rig", "a medida do kernel-rig exige trocar o config.txt (config-rig.txt) e ligar com a Quantum: resultado em /dados/testes/rig/kernel-rig.txt");
    let verdict = if res.total == 0 {
        "OK"
    } else if res.total == res.pass {
        "OK"
    } else if res.pass == 0 {
        "FALHA"
    } else {
        "PARCIAL"
    };
    let mut text = format!("RESULTADO rig {verdict} {}/{}\n", res.pass, res.total);
    text.push_str(&h46_txt());
    for l in &res.lines {
        text.push_str(l);
        text.push('\n');
    }
    let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
    println!("fim.");
}

/// Primeiro numero depois de `key` no texto.
/// Campos do q_text do kernel ("anel min A media B max C | fila_pcm min D media E max F | n N (us)"): [A, B, C, D, E, F, N].
fn q_campos(t: &str) -> [u64; 7] {
    let (an, pc) = t.split_once("fila_pcm").unwrap_or((t, ""));
    [num_after_s(an, "min "), num_after_s(an, "media "), num_after_s(an, "max "), num_after_s(pc, "min "), num_after_s(pc, "media "), num_after_s(pc, "max "), num_after_s(pc, "| n ")]
}
/// Os 11 numeros do texto da op 22 (contadores por pacote; ver `usb_audio::pkt_text`), na ordem; None se o kernel nao tem a op.
fn pk_campos(t: &str) -> Option<[u64; 11]> {
    if !t.starts_with("IN ok ") {
        return None;
    }
    let mut v = [0u64; 11];
    let mut i = 0;
    for w in t.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()) {
        if i < 11 {
            v[i] = w.parse().unwrap_or(0);
        }
        i += 1;
    }
    if i < 11 { None } else { Some(v) }
}
/// Linha `varre_pacotes`: delta dos contadores no passo. Faltando = esperados pelo MFINDEX - concluidos (ok + erro), so IN
/// (1 pacote por microquadro na captura); OUT pendente = submetidos - concluidos (o anel adiante, nao e perda).
fn pk_delta(a: Option<[u64; 11]>, b: Option<[u64; 11]>) -> String {
    let (Some(a), Some(b)) = (a, b) else {
        return String::from("N/A (kernel sem a op 22 dos contadores por pacote)");
    };
    let d: Vec<i64> = (0..11).map(|i| b[i].wrapping_sub(a[i]) as i64).collect();
    if d[0] + d[1] == 0 && d[6] == 0 {
        // nenhum pacote passou pelo xHCI no passo (aparelho falso do QEMU, ou fluxo parado): contador parado nao e prova de integridade
        return String::from("N/A (contadores parados: nenhum pacote IN/OUT pelo xHCI neste passo)");
    }
    format!(
        "IN ok {} erro {} missed {} overrun {} esperados {} faltando {} | OUT submetidos {} concluidos {} pendentes {} erro {} missed {} underrun {}",
        d[0], d[1], d[2], d[3], d[4], d[4] - d[0] - d[1], d[5], d[6], d[5] - d[6], d[7], d[8], d[9]
    )
}
/// Soma das amostras da serie no formato do q_text (min dos min, max dos max, media ponderada por n).
fn q_soma(v: &[(u64, [u64; 7], usize, usize)]) -> String {
    let (mut amn, mut amx, mut asum, mut pmn, mut pmx, mut psum, mut n) = (u64::MAX, 0, 0, u64::MAX, 0, 0, 0);
    for (_, q, _, _) in v.iter().filter(|x| x.1[6] > 0) {
        amn = amn.min(q[0]);
        amx = amx.max(q[2]);
        asum += q[1] * q[6];
        pmn = pmn.min(q[3]);
        pmx = pmx.max(q[5]);
        psum += q[4] * q[6];
        n += q[6];
    }
    if n == 0 {
        return String::from("anel min 0 media 0 max 0 | fila_pcm min 0 media 0 max 0 | n 0");
    }
    format!("anel min {amn} media {} max {amx} | fila_pcm min {pmn} media {} max {pmx} | n {n} (us)", asum / n, psum / n)
}

fn num_after_s(text: &str, key: &str) -> u64 {
    let Some(i) = text.find(key) else { return 0 };
    text[i + key.len()..].chars().take_while(|c| c.is_ascii_digit()).fold(0u64, |a, c| a * 10 + (c as u64 - '0' as u64))
}

/// `rig vivo <pasta> [secs=20] [lat=..] [block=..]`: roda o rig AO VIVO (o mesmo laco do app, sem a tela de teclas) por alguns
/// segundos, com o pacote de /rig (ou /dados/rig), e conta perdas, erros, underruns, custo por bloco e o maior intervalo da
/// thread de audio. Com `lat=` padrao (tardio 1,0 ms) isto testa o FLUXO CONTINUO no modo tardio, que a varredura de cliques
/// nao cobre. Sem aparelho de audio e so INFO (nunca FALHA).
// ---- vigia do `vivo` -----------------------------------------------------------------------
// O teste nunca pode depender do usuario nem ficar preso: uma thread vigia espera `secs + folga` e, se o laco principal nao
// terminou, grava um resultado.txt de FALHA com a FASE em que ele parou (0 inicio, 1 pacote carregado, 2 rig ligado, 3 no laco,
// 4 laco terminado, 5 resultado gravado), os blocos feitos e as perdas, e encerra o programa (docs/RIG.md §10).
static WD_PHASE: AtomicUsize = AtomicUsize::new(0);
static WD_BLOCKS: AtomicUsize = AtomicUsize::new(0);
static WD_LOST: AtomicUsize = AtomicUsize::new(0);
// Onde o laco esta (para o relatorio do vigia): 10 ler captura, 11 gerador, 12 cadeia, 13 saida, 14 fim do pump, 20 MIDI, 21 tela, 22 voltou
static WD_WHERE: AtomicUsize = AtomicUsize::new(0);
// heartbeat do laco principal: voltas, instante (ms) da ultima volta e mascara dos nucleos em que rodou
static WD_T3: AtomicUsize = AtomicUsize::new(0); // instante (ms) em que o laco comecou
static WD_T0: AtomicUsize = AtomicUsize::new(0); // instante (ms) em que o vivo comecou
static WD_ITER: AtomicUsize = AtomicUsize::new(0);
static WD_LASTMS: AtomicUsize = AtomicUsize::new(0);
static WD_CORES: AtomicUsize = AtomicUsize::new(0);
static WD_SECS: AtomicUsize = AtomicUsize::new(0);
// prazo (s) que o vigia USOU na ultima volta (0 = o vigia nao rodou): o varre confere a cada passo que e o prazo do passo (#0191)
static WD_VISTO: AtomicUsize = AtomicUsize::new(0);
static WD_OUT_LEN: AtomicUsize = AtomicUsize::new(0);
static WD_OUT: [core::sync::atomic::AtomicU8; 128] = [const { core::sync::atomic::AtomicU8::new(0) }; 128];
static WD_STACK: ulib::thread::Stack<16384> = ulib::thread::Stack::new();
// Plano de medida dos bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md, M4/M7): nucleo do laco antes de `rt(true)`, depois, e por segundo (a thread do vigia
// le estes atomicos se o laco travar; 255 = ainda nao medido).
static WD_CPU_PRE: AtomicUsize = AtomicUsize::new(255);
static WD_CPU_POS: AtomicUsize = AtomicUsize::new(255);
static WD_CPU_N: AtomicUsize = AtomicUsize::new(0);
static WD_CPU_S: [core::sync::atomic::AtomicU8; 130] = [const { core::sync::atomic::AtomicU8::new(0) }; 130];

/// Nivel da instrumentacao do laco (plano de bloqueios, exigencia 4: medir a interferencia da PROPRIA instrumentacao): 0 = minima (so os contadores
/// baratos do bloco: soma, pior, violacoes; nenhum cronometro em volta de `capture::read` nem de `audio_write`); 1 = a de sempre (histogramas do custo do
/// bloco e das 2 syscalls); 2 = completa (1 + fase dos picos, excesso da escrita, tempo acima da mediana). `instr=` em `rig vivo`/`rig memlaco`.
static INSTR: AtomicUsize = AtomicUsize::new(1);

fn instr() -> usize {
    INSTR.load(Ordering::Relaxed)
}

/// Modulos (em blocos) usados para ver se os picos do custo se repetem num ciclo (microquadros, particoes da IR, rebase do NAM).
const KS: [usize; 7] = [3, 6, 8, 16, 32, 64, 128];

/// Estado da instrumentacao completa (nivel 2): tudo em vetores de tamanho fixo, alocado uma vez no `Rig::new` (zero alocacao no laco).
struct Fase {
    ew: u64,           // media movel do custo do bloco (x64)
    n_blk: u64,
    n_pico: u64,
    blk_ph10: [u32; 16], // todos os blocos: posicao do inicio dentro do tick de 10 ms do escalonador (16 faixas)
    pico_ph10: [u32; 16],
    blk_vl: [u32; 8], // posicao dentro da volta do laco (0,5 ms, 8 faixas)
    pico_vl: [u32; 8],
    pico_rd6: [u32; 6], // quadros mod 6 da ultima leitura da captura (posicao no pacote de microquadro de 6 quadros)
    pico_mod: [[u32; 128]; 7],
    pico_int: [u32; 16], // intervalo entre picos, em blocos, por potencia de 2
    last_pico: u64,
    w_floor: u64, // menor audio_write visto (ticks), depois das 8 primeiras
    hist_wx: Hist, // excesso de cada audio_write sobre o piso
    wex: [u32; 4], // escritas com excesso > 2, 5, 20, 100 us
    w_ph10: [u32; 16], // faixa do tick de 10 ms das escritas com excesso > 5 us
    hic_n: u64,        // leituras da captura acima de 10 us (a thread ficou fora da CPU ou a syscall foi interrompida)
    hic_sum: u64,
    hic_ph10: [u32; 16],
}

impl Fase {
    fn new() -> Self {
        Fase { ew: 0, n_blk: 0, n_pico: 0, blk_ph10: [0; 16], pico_ph10: [0; 16], blk_vl: [0; 8], pico_vl: [0; 8], pico_rd6: [0; 6], pico_mod: [[0; 128]; 7], pico_int: [0; 16],
               last_pico: 0, w_floor: 0, hist_wx: Hist::new(), wex: [0; 4], w_ph10: [0; 16], hic_n: 0, hic_sum: 0, hic_ph10: [0; 16] }
    }
}

/// Custo de uma leitura do contador (ns), medido pelo proprio rig (100 000 pares de leituras): a instrumentacao e feita de leituras do contador.
fn calibra_ticks() -> f64 {
    let f = tick_freq().max(1);
    let t0 = ticks();
    let mut acc = 0u64;
    for _ in 0..100_000 {
        acc = acc.wrapping_add(ticks());
    }
    let dt = ticks().wrapping_sub(t0);
    core::hint::black_box(acc);
    dt as f64 * 1e9 / f as f64 / 100_000.0
}

fn faixas(v: &[u32], pico: bool) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ") + if pico { "" } else { "" }
}

/// uptime em `hh:mm:ss` (para os logs dos testes: ver ha quanto tempo algo esta parado).
fn hms(ms: u64) -> String {
    let s = ms / 1000;
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
}

/// Liga o controle pedido por `ctrl=`: (thread de controle criada, Deck para consultar DENTRO do laco). Compartilhado por `vivo` e `memlaco`.
fn ctrl_inicia(ctrl: &str) -> (bool, Option<app::Deck>) {
    VCTRL_PARAR.store(false, Ordering::Relaxed);
    VCTRL_FIM.store(false, Ordering::Relaxed);
    VCTRL_VOLTAS.store(0, Ordering::Relaxed);
    VCTRL_CORES.store(0, Ordering::Relaxed);
    let th = ctrl == "thread" && ulib::thread::spawn(&VCTRL_STACK, vivo_ctrl, 0).is_some();
    let d = if ctrl == "laco" { Some(app::Deck::new()) } else { None };
    (th, d)
}

/// `ctrl=laco`: uma consulta de teclado + D6 DENTRO do laco do audio (o comportamento antigo). Devolve se consultou.
fn ctrl_laco(d: &mut Option<app::Deck>) -> bool {
    match d.as_mut() {
        Some(d) => {
            d.tick(|| app::show_icons(&[(app::MENU_POS, app::ICON_MENU)]));
            let _ = ulib::try_getchar();
            let _ = d.press();
            true
        }
        None => false,
    }
}

/// Encerra o controle (apaga as teclas do D6 e espera a thread de controle, ate 3 s).
fn ctrl_encerra(th: bool, d: Option<app::Deck>) {
    if let Some(d) = d {
        d.finish();
    }
    if th {
        VCTRL_PARAR.store(true, Ordering::Relaxed);
        let tw = ulib::uptime_ms();
        while !VCTRL_FIM.load(Ordering::Acquire) && ulib::uptime_ms() - tw < 3000 {
            ulib::sleep(10);
        }
    }
}

fn ctrl_txt(ctrl: &str, th: bool, laco_voltas: u64) -> String {
    match ctrl {
        "thread" => format!("thread de controle (teclado+D6, nao-RT) {}; {} voltas (1 a cada ~20 ms), nucleos vistos {:#06b}", if th { "criada" } else { "NAO foi criada" }, VCTRL_VOLTAS.load(Ordering::Relaxed), VCTRL_CORES.load(Ordering::Relaxed)),
        "laco" => format!("teclado e D6 consultados DENTRO do laco do audio: {laco_voltas} voltas (comportamento antigo, so para comparar)"),
        _ => String::from("nem teclado nem D6 consultados durante a rodada"),
    }
}

/// A cada segundo de laco (`t0` = inicio), guarda o nucleo em `WD_CPU_S`. `prox` = proximo segundo a amostrar.
/// Le o texto da sonda da fila de saida (op 15 do soak): "anel min A media B max C | fila_pcm min D media E max F | n N (us)".
/// Devolve (n, anel min, anel media, anel max, pcm min, pcm media, pcm max) em us; None se nao der para ler.
fn parse_fila_q(t: &str) -> Option<(u64, u64, u64, u64, u64, u64, u64)> {
    let v: Vec<u64> = t.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect();
    if v.len() < 7 {
        return None;
    }
    Some((v[6], v[0], v[1], v[2], v[3], v[4], v[5]))
}

/// Soma uma janela da sonda ao agregado da rodada (n, anel min, anel soma ponderada por n, anel max, pcm min, pcm soma, pcm max).
fn q_agrega(a: &mut (u64, u64, u64, u64, u64, u64, u64), q: (u64, u64, u64, u64, u64, u64, u64)) {
    if q.0 == 0 {
        return;
    }
    a.0 += q.0;
    a.1 = a.1.min(q.1);
    a.2 += q.2 * q.0;
    a.3 = a.3.max(q.3);
    a.4 = a.4.min(q.4);
    a.5 += q.5 * q.0;
    a.6 = a.6.max(q.6);
}

/// O agregado da rodada no mesmo formato do texto do kernel.
fn fila_q_texto(a: &(u64, u64, u64, u64, u64, u64, u64)) -> String {
    if a.0 == 0 {
        return String::from("anel min 0 media 0 max 0 | fila_pcm min 0 media 0 max 0 | n 0 (us)");
    }
    format!("anel min {} media {} max {} | fila_pcm min {} media {} max {} | n {} (us)", a.1, a.2 / a.0, a.3, a.4, a.5 / a.0, a.6, a.0)
}

fn amostra_cpu_s(prox: &mut u64, t0: u64) {
    if *prox < 130 && ulib::uptime_ms() - t0 >= *prox * 1000 {
        let k = WD_CPU_N.load(Ordering::Relaxed);
        if k < 130 {
            WD_CPU_S[k].store(ulib::cpu() as u8, Ordering::Relaxed);
            WD_CPU_N.store(k + 1, Ordering::Relaxed);
        }
        *prox += 1;
    }
}

/// Nucleos por segundo como texto: "0s:2 1s:2 ..." (so os 130 primeiros).
fn cpu_por_s_txt() -> String {
    let n = WD_CPU_N.load(Ordering::Relaxed).min(130);
    let mut t = String::new();
    for i in 0..n {
        if !t.is_empty() {
            t.push(' ');
        }
        t.push_str(&format!("{}s:{}", i, WD_CPU_S[i].load(Ordering::Relaxed)));
    }
    if t.is_empty() { String::from("nenhuma amostra") } else { t }
}

/// `ctrl=` do `rig vivo` (plano de medida dos bloqueios, G1): `off` (padrao, como era) nao consulta teclado nem D6; `thread` = a thread de controle
/// do app (D6 + teclado numa thread nao-RT, nunca no laco); `laco` = consulta teclado e D6 DENTRO do laco do audio, a cada volta (o comportamento
/// ANTIGO do `app::run`, so para comparar). Menu/`q` nao param o `vivo`: a consulta so existe para medir o custo.
static VCTRL_PARAR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static VCTRL_FIM: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static VCTRL_VOLTAS: AtomicU64 = AtomicU64::new(0);
static VCTRL_CORES: AtomicUsize = AtomicUsize::new(0);
static VCTRL_STACK: ulib::thread::Stack<32768> = ulib::thread::Stack::new();

fn vivo_ctrl(_: usize) {
    let mut deck = app::Deck::new();
    while !VCTRL_PARAR.load(Ordering::Relaxed) {
        deck.tick(|| app::show_icons(&[(app::MENU_POS, app::ICON_MENU)]));
        let _ = ulib::try_getchar();
        let _ = deck.press();
        VCTRL_VOLTAS.fetch_add(1, Ordering::Relaxed);
        VCTRL_CORES.fetch_or(1 << (ulib::cpu().min(7) as usize), Ordering::Relaxed);
        ulib::sleep(20);
    }
    deck.finish();
    VCTRL_FIM.store(true, Ordering::Release);
    ulib::thread::exit_thread();
}

fn vivo_vigia(_: usize) {
    // Cada fase tem o SEU prazo (o settle de uso antes do laco pode levar 30 s com reinicios do fluxo: contar o prazo do laco desde o
    // inicio do vivo gerou falso "travou" no #0152, com o laco ainda rodando: 5860 blocos = 7,8 s de laco, 28 s desde o inicio).
    //   fases 0-2 (carga, settle, ligar o rig): 120 s desde o inicio; fase 3 (laco): secs + 8 s desde a entrada no laco; fase 4: 10 s.
    let t0 = ulib::uptime_ms();
    loop {
        let ph = WD_PHASE.load(Ordering::Relaxed);
        if ph >= 5 {
            return; // terminou normalmente
        }
        // relido a cada volta: o varre arma o prazo POR PASSO (seg + 30 s). Lido uma vez so (secs= do vivo, padrao 20 s), o
        // vigia cortava todo passo com seg > 20 em 28 s (#0191: vivo_travou nas 3 aberturas com seg=30, blocos 224163 = 28 s)
        let secs = WD_SECS.load(Ordering::Relaxed) as u64;
        WD_VISTO.store(secs as usize, Ordering::Relaxed);
        let now = ulib::uptime_ms();
        let estourou = match ph {
            3 => now.saturating_sub(WD_T3.load(Ordering::Relaxed) as u64) > (secs + 8) * 1000,
            4 => now.saturating_sub(WD_T3.load(Ordering::Relaxed) as u64) > (secs + 18) * 1000,
            _ => now - t0 > 120_000,
        };
        if estourou {
            break;
        }
        ulib::sleep(250);
    }
    if WD_PHASE.load(Ordering::Relaxed) >= 5 {
        return;
    }
    let n = WD_OUT_LEN.load(Ordering::Relaxed).min(128);
    let bytes: Vec<u8> = WD_OUT[..n].iter().map(|b| b.load(Ordering::Relaxed)).collect();
    let out = String::from_utf8(bytes).unwrap_or_else(|_| String::from("/dados/testes/rig"));
    let mut text = format!(
        "RESULTADO rig FALHA 0/1
FALHA vivo_travou: o laco nao terminou em {} s (fase {} de 5: 0 inicio, 1 pacote carregado, 2 rig ligado, 3 no laco, 4 laco terminado), local {} (10 ler captura, 11 gerador, 12 cadeia, 13 saida, 14 fim do pump, 22 voltou ao laco; 20 e 21, MIDI e tela, nao existem mais), blocos {}, perdas {}
",
        WD_SECS.load(Ordering::Relaxed) + 8,
        WD_PHASE.load(Ordering::Relaxed),
        WD_WHERE.load(Ordering::Relaxed),
        WD_BLOCKS.load(Ordering::Relaxed),
        WD_LOST.load(Ordering::Relaxed)
    );
    // heartbeat do laco: quando foi a ultima volta (ms desde o inicio do laco), quantas voltas, em que nucleos rodou
    let beat = format!(
        "INFO vigia_laco: ultima volta do laco ha {} ms (voltas {}, ultimo bloco {}, nucleos vistos {:#06b}); thread vigia no nucleo {}\n",
        ulib::uptime_ms().saturating_sub(WD_LASTMS.load(Ordering::Relaxed) as u64),
        WD_ITER.load(Ordering::Relaxed),
        WD_BLOCKS.load(Ordering::Relaxed),
        WD_CORES.load(Ordering::Relaxed),
        ulib::cpu()
    );
    text.push_str(&beat);
    text.push_str(&format!(
        "INFO vigia_nucleos: {} | nucleo do laco antes de rt(true) {} e depois {} (255 = nao medido); por segundo de laco: {}\n",
        hms(ulib::uptime_ms()),
        WD_CPU_PRE.load(Ordering::Relaxed),
        WD_CPU_POS.load(Ordering::Relaxed),
        cpu_por_s_txt()
    ));
    text.push_str(&format!("INFO gravacoes_dados: {} (agora {} ms)\n", gravacoes_txt(), ulib::uptime_ms()));
    // 1) grava ja o essencial (se o audio_info abaixo prender numa trava do kernel, isto fica)
    let _ = grava(&join(&out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
    // 2) acrescenta o estado do kernel (filas, travas, operacoes pendentes, intervalos da thread de audio)
    let mut ib = vec![0u8; 2048];
    let info = ulib::audio_info(&mut ib).to_string();
    for l in info.lines().take(40) {
        text.push_str("INFO kernel_audio: ");
        text.push_str(l.trim());
        text.push('\n');
    }
    let _ = grava(&join(&out, "resultado.txt"), text.as_bytes());
    ulib::audio_latency(0); // o laco preso nao chamou on_exit: devolve o modo de baixa latencia do kernel
    ulib::audio_soak_ctl(40, 0); // e desliga as variantes experimentais (kernel com exp_ablacao; sem ela o pedido e ignorado)
    ulib::exit(0);
}

/// SETTLE de uso (docs/AUDIO.md 26.6): o round trip do fluxo recem-iniciado cai num de varios patamares (1513 a 1888 us no 1o inicio por boot; reinicios
/// leves: ~89% em 1638/39, o resto 1763/64). Alvo: p50 do clique alinhado <= `ASSENTA_ALVO_US`. Mede 5 s; se passou do alvo, reinicia o fluxo (reinicio leve) e
/// mede de novo, ate `ASSENTA_TENT` reinicios. Se continuar acima, PARA e mantem o fluxo ("patamar +1 degrau"). Sem retorno no loopback (nenhum clique volta)
/// nao reinicia nada: so avisa. So medicao + reinicio leve; nao mexe no caminho de producao do audio. Devolve a linha de resultado.
const ASSENTA_ALVO_US: u64 = 1700; // 1639 us (patamar aceito) + 60 us de tolerancia, como o settle do `rig inicios`
const ASSENTA_TENT: u64 = 4;

fn assentar_fluxo() -> String {
    let arg = 125 | ulib::audio::LATE_FLAG;
    let t0 = ulib::uptime_ms();
    let (mut tries, mut last) = (0u64, 0u64);
    loop {
        let (cn, _lost, p50, _p99, _mn, _mx, _w) = medir_inicio(5, arg, false);
        if cn == 0 {
            return format!("assentar: sem retorno no loopback (nenhum clique voltou); fluxo mantido como esta, sem reiniciar ({} ms)", ulib::uptime_ms() - t0);
        }
        last = p50;
        if p50 <= ASSENTA_ALVO_US {
            return format!("assentar: OK, round trip {p50} us (alvo <= {ASSENTA_ALVO_US} us) com {tries} reinicio(s), {} ms", ulib::uptime_ms() - t0);
        }
        if tries >= ASSENTA_TENT {
            return format!("assentar: patamar +1 degrau mantido, round trip {last} us (alvo <= {ASSENTA_ALVO_US} us) apos {tries} reinicios, {} ms", ulib::uptime_ms() - t0);
        }
        tries += 1;
        if let Err(e) = reiniciar_fluxo(false, String::new(), false) {
            return format!("assentar: reinicio {tries} falhou ({e}); fluxo mantido, round trip {last} us");
        }
        ulib::sleep(1500);
    }
}

// ---- modo MALHA: latencia real pela cadeia (clique do kernel; docs/RIG.md 13) ------------------

/// Percentil exato de um vetor ORDENADO (posto = ceil(n * p)).
fn pct_exato(v: &[u32], p: f64) -> u32 {
    if v.is_empty() {
        return 0;
    }
    let x = v.len() as f64 * p;
    let r0 = x as usize;
    let rank = (if (r0 as f64) < x { r0 + 1 } else { r0 }).clamp(1, v.len());
    v[rank - 1]
}

/// Patamares: valores ordenados, um patamar novo onde a distancia ate o vizinho passa de 62 us (metade do degrau de microquadro USB, 125 us).
/// Devolve (minimo, maximo, contagem) de cada patamar, do menor para o maior.
fn patamares(sorted: &[u32]) -> Vec<(u32, u32, usize)> {
    let mut out: Vec<(u32, u32, usize)> = Vec::new();
    for &x in sorted {
        match out.last_mut() {
            Some(p) if x - p.1 <= 62 => {
                p.1 = x;
                p.2 += 1;
            }
            _ => out.push((x, x, 1)),
        }
    }
    out
}

/// Estatisticas de uma serie de latencias (us, em ordem de tempo) com as DUAS metricas de jitter separadas:
/// `jitter_dentro` = dispersao (maximo - minimo) DENTRO de um patamar (pior patamar e mediana dos patamares com >= 3 cliques);
/// `transicoes` = quantas vezes cliques consecutivos mudaram de patamar (saltos de ~125 us entre patamares de microquadro USB).
fn serie_txt(v: &[u32]) -> String {
    if v.is_empty() {
        return String::from("N/A (nenhum clique valido)");
    }
    let mut s = v.to_vec();
    s.sort_unstable();
    let pat = patamares(&s);
    let nivel = |x: u32| pat.iter().position(|p| x >= p.0 && x <= p.1).unwrap_or(0);
    let trans = v.windows(2).filter(|w| nivel(w[0]) != nivel(w[1])).count();
    let mut disp: Vec<u32> = pat.iter().filter(|p| p.2 >= 3).map(|p| p.1 - p.0).collect();
    disp.sort_unstable();
    let (dmax, dmed) = (disp.last().copied().unwrap_or(0), if disp.is_empty() { 0 } else { disp[disp.len() / 2] });
    let lista: Vec<String> = pat.iter().map(|p| format!("{}..{}(n={})", p.0, p.1, p.2)).collect();
    format!(
        "n {} min {} p50 {} p99 {} p99,9 {} max {} us; jitter_dentro_patamar: pior {} us, mediana {} us; transicoes_entre_patamares: {} em {} cliques ({} patamares: {})",
        s.len(),
        s[0],
        pct_exato(&s, 0.5),
        pct_exato(&s, 0.99),
        pct_exato(&s, 0.999),
        s[s.len() - 1],
        dmax,
        dmed,
        trans,
        v.len(),
        pat.len(),
        lista.join(" ")
    )
}

/// Decomposicao MEDIDA do round trip pela cadeia (por clique, em us). Todos os instantes vem do mesmo contador (o kernel exporta o do 1o retorno e
/// o do 2o; o rig registra os dele). Parcelas: `pick` = 1o retorno (kernel) ate o rig comecar o bloco; `coleta` = espera do bloco pela POSICAO da amostra
/// (N - k0 quadros, resolucao do pacote de 125 us); `sw` = pick - coleta (software do laco do rig: leitura da captura, escalonamento);
/// `proc_` = cadeia + ganhos do bloco; `wrt` = a chamada de escrita; `saida` = da escrita concluida ate o 2o retorno (fila de saida + USB + hardware + volta).
#[derive(Default)]
struct Decomp {
    pick: Vec<u32>,
    coleta: Vec<u32>,
    sw: Vec<u32>,
    proc_: Vec<u32>,
    wrt: Vec<u32>,
    saida: Vec<u32>,
    total: Vec<u32>,
}

/// `log`: (abriu, depois da cadeia, escrita, quadros do clique ate o fim do bloco). O ultimo campo ja vem com o tamanho do bloco em que o
/// clique entrou, para valer tambem com bloco variavel.
fn decompor(pairs: &str, log: &[(u64, u64, u64, u32)]) -> Decomp {
    let mut d = Decomp::default();
    for par in pairs.split(';').filter(|p| !p.is_empty()) {
        let mut it = par.split(',');
        let a: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let b: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let tabs: u64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        if a == 0 || b == 0 || tabs == 0 {
            continue;
        }
        // o rig que viu o 1o retorno logo depois do instante do kernel (0..20 ms)
        let Some(&(o, af, w, resto)) = log.iter().find(|&&(o, _, _, _)| o + 300 >= tabs && o < tabs + 20_000) else { continue };
        let pick = (o as i64 - tabs as i64).max(0) as u32;
        let coleta = resto * 1_000_000 / hz() as u32;
        d.pick.push(pick);
        d.coleta.push(coleta);
        d.sw.push(pick.saturating_sub(coleta));
        d.proc_.push(af.saturating_sub(o) as u32);
        d.wrt.push(w.saturating_sub(af) as u32);
        d.saida.push(b.saturating_sub((w as i64 - tabs as i64).max(0) as u32));
        d.total.push(b);
    }
    d
}

fn med_txt(v: &[u32]) -> String {
    if v.is_empty() {
        return String::from("N/A");
    }
    let mut s = v.to_vec();
    s.sort_unstable();
    format!("p50 {} (min {} max {})", pct_exato(&s, 0.5), s[0], s[s.len() - 1])
}

fn med_val(v: &[u32]) -> Option<u32> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_unstable();
    Some(pct_exato(&s, 0.5))
}

fn decomp_txt(d: &Decomp) -> String {
    format!(
        "{} cliques casados com o log do rig: [1] 1o retorno -> rig inicia o bloco {} us = [1a] espera do bloco (por posicao da amostra) {} us + [1b] software do laco {} us; [2] cadeia+ganhos {} us; [3] chamada de escrita {} us; [4] escrita -> 2o retorno (fila de saida + USB + hardware + volta) {} us; TOTAL {} us",
        d.total.len(),
        med_txt(&d.pick),
        med_txt(&d.coleta),
        med_txt(&d.sw),
        med_txt(&d.proc_),
        med_txt(&d.wrt),
        med_txt(&d.saida),
        med_txt(&d.total)
    )
}

/// Analisa os pares (T1 direto, T2 pela cadeia) do motor do kernel e registra as linhas e os checks do modo MALHA.
/// `viol`: blocos acima da janela; `perdas`: entrada+saida+erros+underruns.
fn malha_analise(res: &mut Res, pairs: &str, hist: &Hist, f: u64, viol: u64, perdas: u64, modo: &str, log: &[(u64, u64, u64, u32)]) {
    let mut t1: Vec<u32> = Vec::new();
    let mut t2: Vec<u32> = Vec::new();
    let mut acr: Vec<u32> = Vec::new(); // so com o clique valido nos dois retornos
    let (mut sem_cadeia, mut sem_direto) = (0usize, 0usize);
    for par in pairs.split(';').filter(|p| !p.is_empty()) {
        let mut it = par.split(',');
        let a: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let b: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        if a == 0 {
            sem_direto += 1;
            continue;
        }
        t1.push(a);
        if b == 0 {
            sem_cadeia += 1;
            continue;
        }
        t2.push(b);
        acr.push(b.saturating_sub(a));
    }
    let block = blk();
    let janela = block as f64 * 1e6 / hz() as f64;
    res.info("malha_direto", &format!("round trip DIRETO medido (escrita -> 1o retorno; com a fila de saida do rig ligado): {}", serie_txt(&t1)));
    res.info("malha_cadeia", &format!("round trip PELA CADEIA medido (1o retorno -> clique que voltou depois de captura, cadeia, saida e malha): {}", serie_txt(&t2)));
    res.info("malha_acrescimo", &format!("ACRESCIMO medido da cadeia (T_cadeia - T_direto, por clique): {}", serie_txt(&acr)));
    let dec = decompor(pairs, log);
    res.info("malha_decomposicao", &decomp_txt(&dec));
    let med_acr = if acr.is_empty() {
        0
    } else {
        let mut s = acr.clone();
        s.sort_unstable();
        pct_exato(&s, 0.5)
    };
    // fase do clique no bloco e aleatoria: o acrescimo esperado vai de ~custo (clique chega no fim do bloco) a N/48 + custo (chega logo apos o inicio)
    let limite = janela + hist.max_us(f) + 250.0; // + 2 degraus de microquadro
    let acima = acr.iter().filter(|&&x| x as f64 > limite).count();
    res.info("malha_limite", &format!("limite do acrescimo = N/48 {janela:.1} + custo maximo {:.1} + 250 us = {limite:.0} us; cliques acima do limite: {acima} de {} (acima = o clique foi detectado por outro criterio ou ha atraso alem do bloco)", hist.max_us(f), acr.len()));
    let calc = janela + hist.avg_us(f);
    res.info("malha_calculado", &format!("acrescimo CALCULADO (nao medido) = coleta do bloco {janela:.1} us + custo medio {:.2} us = {calc:.1} us; medido (mediana) {med_acr} us", hist.avg_us(f)));
    res.info("malha_custo", &format!("custo por bloco MEDIDO: {}; blocos acima da janela de {janela:.1} us (violacoes de deadline): {viol}", hist.texto(f)));
    res.info("malha_jitter_def", "jitter_dentro_patamar = dispersao (max-min) dentro de UM patamar de latencia; transicoes_entre_patamares = mudancas de patamar de ~125 us (microquadro USB) entre cliques consecutivos; sao metricas distintas");
    let (a, b, c) = (t1.len() + sem_direto, t2.len(), sem_cadeia);
    res.check("malha_cliques", t2.len() >= 5, &format!("cliques validos pela cadeia {b} de {a} (sem retorno direto {sem_direto}, sem retorno pela cadeia {c}): a malha nao mediu"));
    res.check("malha_sem_perda_clique", sem_cadeia == 0 && sem_direto == 0, &format!("cliques perdidos: {sem_direto} no retorno direto, {sem_cadeia} pela cadeia (zero cliques perdidos e o criterio)"));
    res.check("malha_sem_deadline", viol == 0, &format!("{viol} blocos acima da janela de {janela:.1} us: a cadeia nao cabe em N={block} neste cenario"));
    let pr = |v: &[u32], p: f64| {
        let mut s = v.to_vec();
        s.sort_unstable();
        pct_exato(&s, p)
    };
    res.info(
        "malha_tabela",
        &format!(
            "modo={modo} N={block} cliques={} direto_p50={} cadeia_p50={} cadeia_p99={} cadeia_p999={} cadeia_max={} acr_p50={} acr_p99={} acr_p999={} acr_max={} custo_med_us={:.2} custo_p99_us={:.2} custo_p999_us={:.2} custo_max_us={:.2} calculado_us={calc:.1} violacoes={viol} perdas={perdas}",
            t2.len(),
            pr(&t1, 0.5),
            pr(&t2, 0.5),
            pr(&t2, 0.99),
            pr(&t2, 0.999),
            pr(&t2, 1.0),
            pr(&acr, 0.5),
            pr(&acr, 0.99),
            pr(&acr, 0.999),
            pr(&acr, 1.0),
            hist.avg_us(f),
            hist.pct(0.99),
            hist.pct(0.999),
            hist.max_us(f)
        ),
    );
}

// ---- varredura do lead com a cadeia (docs/RIG.md 13.3) -----------------------------------------

/// Dispersao dentro do pior patamar (max - min), transicoes entre patamares (em ordem de tempo) e numero de patamares.
fn dispersao(v: &[u32]) -> (u32, usize, usize) {
    if v.is_empty() {
        return (0, 0, 0);
    }
    let mut s = v.to_vec();
    s.sort_unstable();
    let pat = patamares(&s);
    let nivel = |x: u32| pat.iter().position(|p| x >= p.0 && x <= p.1).unwrap_or(0);
    let trans = v.windows(2).filter(|w| nivel(w[0]) != nivel(w[1])).count();
    let pior = pat.iter().filter(|p| p.2 >= 3).map(|p| p.1 - p.0).max().unwrap_or(0);
    (pior, trans, pat.len())
}

/// Linha de um passo da varredura: totais pela cadeia, direto, acrescimo e jitter (as duas metricas), mais o criterio de estabilidade.
struct PassoLead {
    /// passo de aquecimento (fora do resumo A/B) e numero do par
    aq: bool,
    par: usize,
    lat: u64,
    eff: u64,
    texto: String,
    ok: bool,
    t2_p50: u32,
    t2_p99: u32,
    t1_p50: u32,
    acr_p50: u32,
    jit_dentro: u32,
    trans: usize,
    dec: Decomp,
    fila: String,
    /// 0 = bloco fixo (S1), 1 = bloco variavel (S2)
    bm: usize,
    /// atraso sintetico da cadeia no passo (ns por chamada) e se o passo foi do refino da transicao
    atr: u64,
    refino: bool,
    /// orcamento medido pelo traco no passo (folga min, folga p1, orcamento da cadeia p1, p50, n), ver `TracoWs::orc`
    orc: Option<(i64, i64, i64, i64, usize)>,
}

/// Varre o adiantamento (lead) do rig em passos de `passo` us, de `ini` para baixo, ate o primeiro passo instavel (underrun, erro, perda,
/// violacao de deadline ou clique perdido). Cada passo mede por `seg` s com a malha fechada pela cadeia. Devolve os passos (o ultimo pode ser a falha).

// ---- traco T0-T10 (etapa 5 do P2, docs/DSP_BLOCO_VARIAVEL.md) -------------------------------------------------------------------------
// O kernel grava eventos (drivers/traco.rs) e o rig grava, por bloco, os instantes do lado dele. Aqui os dois se casam pelo INDICE DO QUADRO:
// o 1o quadro de cada bloco e seguido do pacote IN que o trouxe ate o pacote OUT que o levou.
// OBSERVADO: T1 (pacote IN tratado pela thread de audio), T2 (leitura do app), T3-T7 (rig), T7e (fim da escrita), T8 (quadro posto num
// pacote ja entregue ao controlador), T10 (conclusao do pacote OUT tratada), e o MFINDEX lido em T1, T8 e T10.
// INFERIDO: o inicio de cada microquadro (fase ajustada nos pares instante x MFINDEX, com a incerteza informada). T0 (fim da transferencia
// IN no barramento) e T9 (servico do pacote OUT) NAO sao observaveis: so o microquadro em que o evento foi visto.

/// Base de alinhamento tirada no inicio da janela de integridade: indice do kernel do 1o quadro do rig na captura e na fila PCM.
#[derive(Default, Clone, Copy)]
struct TracoBase {
    cap0: u32,
    pcm0: u64,
    pulo0: u64,
    sil0: u64,
}

fn traco_kv(t: &str, k: &str) -> u64 {
    t.split_whitespace().find_map(|w| w.strip_prefix(k)).and_then(|v| v.parse().ok()).unwrap_or(0)
}

fn traco_estado() -> String {
    let mut b = vec![0u8; 512];
    ulib::audio_soak_text(21, &mut b).to_string()
}

fn traco_base(fila_len: usize) -> TracoBase {
    let t = traco_estado();
    TracoBase {
        cap0: (traco_kv(&t, "cap_rd=") as u32).wrapping_sub(fila_len as u32),
        pcm0: traco_kv(&t, "pcm_in="),
        pulo0: traco_kv(&t, "cap_pulo="),
        sil0: traco_kv(&t, "pcm_silencio="),
    }
}

/// Percentil por posto (como `pct_exato`), para i64 ja ordenado.
fn pct_i64(v: &[i64], q: f64) -> i64 {
    let x = v.len() as f64 * q;
    let r0 = x as usize;
    v[(if (r0 as f64) < x { r0 + 1 } else { r0 }).clamp(1, v.len()) - 1]
}

fn st_txt(v: &mut Vec<i64>) -> String {
    if v.is_empty() {
        return String::from("N/A");
    }
    v.sort_unstable();
    let p = |q: f64| pct_i64(v, q);
    format!("p50 {} p99 {} p99,9 {} max {} min {} (n {})", p(0.5), p(0.99), p(0.999), v[v.len() - 1], v[0], v.len())
}

/// Area de trabalho do traco, alocada UMA vez por varredura: o alocador do rig e de ponteiro (nunca libera), entao nada aqui pode
/// alocar muito por passo (no QEMU, 17 passos com alocacao por passo esgotaram os 56 MiB).
struct TracoWs {
    buf: Vec<u8>,
    /// (tipo, instante, mf, x, a, b)
    ev: Vec<(u8, u64, u32, u32, u64, u64)>,
    unw: Vec<(u64, i64)>,
    k: [Vec<i64>; 5],
    d: [Vec<i64>; 15],
    csv: String,
    /// blocos casados do passo: (T1 em ticks, T10 em ticks, fase de T1 no microquadro em us ou -1), para o rtl_cliques.csv
    bl: Vec<(u64, u64, i64)>,
    /// Orcamento do ultimo passo analisado (us): (folga T8-T7e min, p1, orcamento da cadeia p1, p50, n). None = sem blocos casados.
    orc: Option<(i64, i64, i64, i64, usize)>,
}

/// rtl_cliques.csv (Lab, RTL_DECOMP_CRITERIOS; gestora 2026-12-07 11:42): UM REGISTRO POR CLIQUE dentro da janela do traco, com as MESMAS
/// amostras do inicio ao fim (docs/AUDITORIA_TRACO.md secao 3). O par do kernel da (direto a, cadeia b, instante do 1o retorno em us desde o
/// boot). T1 = evento IN tratado que trouxe o 1o retorno (o ultimo IN ate o instante da deteccao); T10 = conclusao do pacote OUT do bloco do rig
/// que comecou nesse IN (ou no IN anterior mais proximo); T1' = IN tratado que trouxe o 2o retorno. Tudo RELATIVO ao 1o retorno.
/// residual = T1' - T10: o trecho NAO instrumentado (T10 -> barramento -> interface -> conversores -> cabo -> IN tratado).
const CLIQ_CAB: &str = "# rtl_cliques: um registro por clique na janela do traco (docs/AUDITORIA_TRACO.md 3). Tempos em us; t1_us, t10_us e t1_ret2_us RELATIVOS ao 1o retorno (instante_us, us desde o boot); rt_us = cadeia_us = 2o retorno - 1o retorno (round trip pela cadeia do rig; lat2 do kernel); direto_us = emissao -> 1o retorno; residual_us = t1_ret2_us - t10_us (trecho nao instrumentado); fase_us = fase de T1 no microquadro (-1 = sem ajuste); nucleo_rig_ini/fim = nucleo do laco do rig lido no inicio e no fim do passo (nao controlado: sem afinidade, decisao do usuario); nucleo_audio = 3 FIXADO pelo kernel (AUDIO_CORE, src/task/mod.rs), declarado, nao lido
boot,abertura,taxa_hz,modo,bloco,guarda_us,passo,nucleo_rig_ini,nucleo_rig_fim,nucleo_audio,clique,rt_us,t1_us,t10_us,fase_us,instante_us,direto_us,cadeia_us,t1_ret2_us,residual_us
";

fn traco_cliques(ws: &TracoWs, pares: &str, pre: &str) -> (String, usize, usize) {
    use core::fmt::Write;
    let f = tick_freq() as f64;
    let us = |t: u64| t as f64 * 1e6 / f;
    let ev = &ws.ev;
    let e_in = &ev[ev.partition_point(|e| e.0 < 1)..ev.partition_point(|e| e.0 <= 1)];
    let mut out = String::new();
    let (mut k, mut fora) = (0usize, 0usize);
    let mut linhas = 0usize;
    for par in pares.split(';').filter(|p| !p.is_empty()) {
        k += 1;
        let mut it = par.split(',').map(|x| x.trim().parse::<u64>().unwrap_or(0));
        let (a, b, tabs) = (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0));
        // a = emissao -> 1o retorno (direto); b = 1o -> 2o retorno (lat2 do kernel = o round trip pela cadeia do rig); 0 = nao detectado
        if a == 0 || b == 0 || tabs == 0 {
            continue;
        }
        let ret1 = tabs as f64;
        let ret2 = ret1 + b as f64;
        // ultimo IN tratado ate a deteccao (a deteccao roda na thread de audio logo depois do IN): ate 250 us antes, senao fora da janela
        let ate = |t: f64| e_in.partition_point(|e| us(e.1) <= t + 2.0);
        let i1 = ate(ret1);
        let i2 = ate(ret2);
        if i1 == 0 || i2 == 0 {
            fora += 1;
            continue;
        }
        let (t1, t1r) = (e_in[i1 - 1].1, e_in[i2 - 1].1);
        if ret1 - us(t1) > 250.0 || ret2 - us(t1r) > 250.0 {
            fora += 1;
            continue;
        }
        // bloco do rig que comecou no IN do 1o retorno (ou no IN anterior mais proximo, ate 1 ms antes)
        let j = ws.bl.partition_point(|x| x.0 <= t1);
        if j == 0 || us(t1) - us(ws.bl[j - 1].0) > 1000.0 {
            fora += 1;
            continue;
        }
        let (_, t10, fase) = ws.bl[j - 1];
        let (r1, r10, rr) = (us(t1) - ret1, us(t10) - ret1, us(t1r) - ret1);
        let _ = writeln!(out, "{pre},{k},{},{r1:.1},{r10:.1},{fase},{tabs},{a},{b},{rr:.1},{:.1}", b, rr - r10);
        linhas += 1;
    }
    (out, linhas, fora)
}

// ---- n46: blocos longos (~46 ms) x CONDICAO de escalonamento (lab/docs/NUCLEO46_CRITERIOS.md v6; gestora/Lab 2026-12-07) -----------
// Sem mudar o escalonador (decisao do usuario): a CONDICAO e o fator e o nucleo real e covariavel. O que o escalonador faz com cada uma
// (src/task/mod.rs): nao_rt_sem_fluxo = sem thread rt nem audio fixado: qualquer nucleo 0-3 (e a condicao do `rig sim` do #0219);
// rt_sem_fluxo = este processo rt, sem fluxo: reserva rt nos nucleos 2-3; rt_com_fluxo = rt com o fluxo aberto (passagem so no kernel,
// modo tardio): a thread de audio fixada no 3 e o resto em 0-2. Observadores = 2 threads NAO fixadas e nao rt lendo CNTPCT.

static N46_FIM: AtomicUsize = AtomicUsize::new(0);
/// Lacunas >= 125 us de cada observador: (instante do fim em ticks, duracao em ticks, nucleo lido no fim). Escrito so pelo dono.
static mut N46_GAPS: [Vec<(u64, u64, u64)>; 2] = [Vec::new(), Vec::new()];
/// Amostras de nucleo dos observadores (1 a cada ~1 ms de cada observador), por nucleo.
static N46_COB: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static N46_STK: [ulib::thread::Stack<32768>; 2] = [ulib::thread::Stack::new(), ulib::thread::Stack::new()];
static N46_VIVOS: AtomicUsize = AtomicUsize::new(0);

fn n46_obs(i: usize) {
    let f = tick_freq();
    let lim = f * 125 / 1_000_000;
    let ms = f / 1000;
    let g = unsafe { &mut (*(&raw mut N46_GAPS))[i] };
    let mut ant = ticks();
    let mut prox = ant + ms;
    while N46_FIM.load(Ordering::Relaxed) == 0 {
        let t = ticks();
        let d = t - ant;
        if d >= lim && g.len() < g.capacity() {
            g.push((t, d, ulib::cpu()));
        }
        if t >= prox {
            N46_COB[(ulib::cpu() as usize).min(3)].fetch_add(1, Ordering::Relaxed);
            prox = t + ms;
        }
        ant = ticks();
    }
    N46_VIVOS.fetch_sub(1, Ordering::Relaxed);
}

/// Acrescenta `linhas` ao csv (cria com o cabecalho se nao existe). Fora do trecho medido.
fn n46_csv(path: &str, cab: &str, linhas: &str) {
    let mut b = vec![0u8; 8 << 20];
    let mut txt = match read_file(path, &mut b) {
        Some(n) if n > 0 && n < b.len() => String::from_utf8_lossy(&b[..n]).into_owned(),
        _ => String::from(cab),
    };
    txt.push_str(linhas);
    let _ = grava(path, txt.as_bytes());
}

const N46_EXEC: &str = "boot,boot_unix,plano,board,condicao,observadores,nucleo_real_ini,nucleo_real_fim,nucleo_dominante,frac_nucleo_dominante,duracao_s,blocos,ordem_no_boot,cartao_id,versao,desde_boot_s_inicio,n_gt125us,n_gt1ms,n_gt5ms,n_gt10ms,n_ge40ms,obs_cobertura,maior_lacuna_us_nucleo,pior_us,fluxo,eventos_1a10ms_cortados,ticks_ini,ticks_fim,irqs_ini,irqs_fim,espurias_ini,espurias_fim,audio_nucleo_ini,audio_nucleo_fim,audio_trocas_nucleo,tardio_pulos,tardio_concluidos,ticks_c3_janela,irqs_c3_janela,obs_n,laco\n";
const N46_EV: &str = "boot,plano,board,condicao,observadores,nucleo_real,inicio_cntpct,duracao_us,desde_boot_s,desde_plano_s,observadores_max_us,atividade_grav_cntpct\n";
const N46_1S: &str = "boot,plano,board,condicao,observadores,t_s,nucleo_real,ticks_c0,ticks_c1,ticks_c2,ticks_c3,irqs_c0,irqs_c1,irqs_c2,irqs_c3,espurias_c0,espurias_c1,espurias_c2,espurias_c3,audio_nucleo,audio_trocas_nucleo,tardio_pulos,tardio_concluidos\n";

/// `rig n46 <saida> <pacote> board=ir8def cond=nao_rt_sem_fluxo|rt_sem_fluxo|rt_com_fluxo obs=com|sem secs=600 plano=P ordem=N boot=A
/// [csv=/dados/testes/nucleo46] [dmesg=arquivo]`: UMA execucao. Grava em <csv>/nucleo46_{execucoes,eventos,nucleo_1s}.csv e em
/// <saida>/n_ge40ms.txt a contagem de eventos >= 40 ms (o roteiro escolhe a board da variante sem observadores por ela).
fn n46_run(out: &str, extra: &[String]) {
    let get = |k: &str| extra.iter().find_map(|a| a.strip_prefix(k)).map(|v| v.to_string());
    let pk = extra.iter().find(|a| !a.contains('=')).cloned().unwrap_or_else(|| String::from("/testes/longos/pk"));
    let board = if extra.iter().any(|a| a == "laco=vazio") { String::from("N/D") } else { get("board=").unwrap_or_else(|| String::from("ir8def")) };
    let cond = get("cond=").unwrap_or_else(|| String::from("nao_rt_sem_fluxo"));
    // observadores: com = 2 (como o nucleo46), sem = 0, ou o numero (escada E1 = 1, E2 = 2)
    let n_pedidos: usize = match get("obs=").as_deref() {
        Some("sem") | Some("0") => 0,
        Some("1") => 1,
        _ => 2,
    };
    let obs = n_pedidos > 0;
    // escada E0 (gestora 23:36): laco=vazio = o laco cronometrado sem DSP (so o par de leituras do CNTPCT); sem board
    let vazio = get("laco=").as_deref() == Some("vazio");
    let secs = get("secs=").and_then(|v| v.parse::<u64>().ok()).unwrap_or(600).clamp(1, 3600);
    let plano = get("plano=").unwrap_or_else(|| String::from("matriz"));
    let ordem = get("ordem=").unwrap_or_else(|| String::from("0"));
    let boot = get("boot=").unwrap_or_else(|| String::from("N/D"));
    let csvd = get("csv=").unwrap_or_else(|| String::from("/dados/testes/nucleo46"));
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(&csvd);
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    let boot_unix = ulib::clock::now().saturating_sub(ulib::uptime_ms() / 1000);
    // cartao: tamanho e rotulo da linha do sdhci no dmesg (o serial do volume FAT nao e lido pelo kernel: N/D)
    let mut cartao = String::from("N/D");
    if let Some(dm) = get("dmesg=") {
        let mut b = vec![0u8; 256 * 1024];
        if let Some(n) = read_file(&dm, &mut b) {
            let t = String::from_utf8_lossy(&b[..n.min(b.len())]).into_owned();
            if let Some(l) = t.lines().find(|l| l.contains("cartao de ") && l.contains(" MiB")) {
                let mib = l.split("cartao de ").nth(1).and_then(|r| r.split(' ').next()).unwrap_or("?");
                let rot = l.split("FAT32 ").nth(1).unwrap_or("").replace(',', " ").replace('"', "");
                cartao = format!("{mib} MiB {} serial N/D", rot.trim());
            }
        }
    }
    let versao = {
        let mut b = vec![0u8; 512];
        read_file("/pacote.txt", &mut b).map(|n| String::from_utf8_lossy(&b[..n.min(512)]).lines().next().unwrap_or("").replace(',', " ")).unwrap_or_else(|| String::from("N/D"))
    };
    let mut bo = None;
    if !vazio {
        let l = match load_package(&pk) {
            Ok(l) => l,
            Err(e) => {
                res.check("n46_pacote", false, &format!("pacote {pk}: {e}"));
                grava_res(out, &res);
                return;
            }
        };
        let Some(i) = l.pkg.boards.iter().position(|b| b.name == board) else {
            res.check("n46_board", false, &format!("board {board} nao esta no pacote {pk}"));
            grava_res(out, &res);
            return;
        };
        let Some(b) = l.boards.into_iter().nth(i).flatten() else {
            res.check("n46_board", false, &format!("board {board} com erro no pacote"));
            grava_res(out, &res);
            return;
        };
        bo = Some(b);
    }
    let f = tick_freq();
    let sig = test_signal(blk() * 64);
    let mut outb = vec![0.0f32; blk()];
    // condicao
    let mut fluxo = String::from("nao");
    if cond != "nao_rt_sem_fluxo" {
        ulib::rt(true);
    }
    if cond == "rt_com_fluxo" {
        let mut ib = vec![0u8; 4096];
        let info = ulib::audio_info(&mut ib).to_string();
        if info.contains("nenhuma interface") {
            fluxo = String::from("N/D sem interface de audio");
        } else {
            // passagem so no kernel (como `rig inline`): modo tardio, guarda 1 ms, a thread de audio fixada no 3
            ulib::audio_latency(1000 | ulib::audio::LATE_FLAG);
            ulib::sleep(300);
            ulib::audio_soak_ctl(12, 2);
            ulib::audio_soak_ctl(0, 200);
            ulib::sleep(500);
            fluxo = String::from("passagem inline guarda 1000 us");
        }
    }
    // observadores
    N46_FIM.store(0, Ordering::Relaxed);
    for c in N46_COB.iter() {
        c.store(0, Ordering::Relaxed);
    }
    for k in 0..2 {
        let g = unsafe { &mut (*(&raw mut N46_GAPS))[k] };
        g.clear();
        if g.capacity() < 200_000 {
            g.reserve_exact(200_000);
        }
    }
    let mut n_obs = 0;
    if obs {
        for k in 0..n_pedidos {
            N46_VIVOS.fetch_add(1, Ordering::Relaxed);
            if ulib::thread::spawn(&N46_STK[k], n46_obs, k).is_some() {
                n_obs += 1;
            } else {
                N46_VIVOS.fetch_sub(1, Ordering::Relaxed);
            }
        }
        ulib::sleep(200);
    }
    if let Some(b) = bo.as_mut() {
        for k in 0..30 {
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut outb);
        }
    }
    let lim = [f * 125 / 1_000_000, f / 1000, f * 5 / 1000, f * 10 / 1000, f * 40 / 1000];
    let mut hist = [0u64; 5];
    // eventos >= 1 ms: os de 1 a 10 ms ate 4096 por execucao (o resto so conta em eventos_1a10ms_cortados); os >= 10 ms (e entao
    // TODOS os >= 40 ms) sempre, com espaco reservado para 1 a cada 10 ms da execucao inteira (gestora 23:14)
    let mut evs: Vec<(u64, u64, u64)> = Vec::with_capacity(4096 + secs as usize * 100 + 16);
    let (mut n_1a10, mut cortados) = (0usize, 0u64);
    let mut amostras: Vec<(u64, u64, [u64; 16])> = Vec::with_capacity(secs as usize + 16);
    // contadores por nucleo (ticks/IRQs/espurias, so leitura): no inicio, a cada 1 s (fora do trecho cronometrado) e no fim
    let cc_ini = ulib::core_counters16();
    let (mut nb, mut pior) = (0u64, 0u64);
    let up0_ms = ulib::uptime_ms();
    let cpu_ini = ulib::cpu();
    let t_ini = ticks();
    let fim = t_ini + secs * f;
    let mut prox_s = t_ini + f;
    let mut k = 0usize;
    loop {
        let t0 = ticks();
        if t0 >= fim {
            break;
        }
        if let Some(b) = bo.as_mut() {
            b.process(&sig[(k % 64) * blk()..(k % 64) * blk() + blk()], &mut outb);
        } else {
            core::hint::black_box(&mut outb); // E0: a mesma chamada sem DSP
        }
        let dd = ticks() - t0;
        nb += 1;
        k += 1;
        pior = pior.max(dd);
        if dd >= lim[0] {
            for (h, &lm) in hist.iter_mut().zip(lim.iter()) {
                if dd >= lm {
                    *h += 1;
                }
            }
            // o nucleo e lido FORA do trecho cronometrado e so quando o bloco passou de 1 ms
            if dd >= lim[3] {
                if evs.len() < evs.capacity() {
                    evs.push((t0, dd, ulib::cpu()));
                }
            } else if dd >= lim[1] {
                if n_1a10 < 4096 {
                    n_1a10 += 1;
                    evs.push((t0, dd, ulib::cpu()));
                } else {
                    cortados += 1;
                }
            }
        }
        if t0 >= prox_s {
            let cc = ulib::core_counters16().unwrap_or([u64::MAX; 16]);
            amostras.push(((t0 - t_ini) / f, ulib::cpu(), cc));
            prox_s += f;
        }
    }
    let t_fim = ticks();
    let cc_fim = ulib::core_counters16();
    let cpu_fim = ulib::cpu();
    N46_FIM.store(1, Ordering::Relaxed);
    let t_esp = ulib::uptime_ms();
    while N46_VIVOS.load(Ordering::Relaxed) > 0 && ulib::uptime_ms() - t_esp < 2000 {
        ulib::sleep(10);
    }
    if cond == "rt_com_fluxo" && fluxo.starts_with("passagem") {
        ulib::audio_soak_ctl(1, 0);
        ulib::sleep(100);
        ulib::audio_soak_ctl(12, 0);
        ulib::audio_latency(0);
    }
    ulib::rt(false);
    // ---- analise (fora da medida)
    let us = |t: u64| t * 1_000_000 / f;
    let dur_s = (t_fim - t_ini) as f64 / f as f64;
    let mut cont = [0usize; 4];
    for &(_, c, _) in &amostras {
        cont[(c as usize).min(3)] += 1;
    }
    let (dom, ndom) = cont.iter().enumerate().max_by_key(|x| *x.1).map(|(i, &n)| (i, n)).unwrap_or((0, 0));
    let frac = if amostras.is_empty() { 0.0 } else { ndom as f64 / amostras.len() as f64 };
    let gaps = unsafe { &*(&raw const N46_GAPS) };
    let janela = f * 5 / 1000;
    // maior lacuna por nucleo FORA das janelas dos eventos >= 40 ms (+-5 ms)
    let ev40: Vec<(u64, u64)> = evs.iter().filter(|e| e.1 >= lim[4]).map(|e| (e.0.saturating_sub(janela), e.0 + e.1 + janela)).collect();
    let mut maior = [0u64; 4];
    for g in gaps.iter() {
        for &(te, d, c) in g {
            let ti = te - d;
            if !ev40.iter().any(|&(a, z)| ti < z && te > a) {
                let m = &mut maior[(c as usize).min(3)];
                *m = (*m).max(d);
            }
        }
    }
    let cob = (0..4).map(|c| format!("{c}:{}", N46_COB[c].load(Ordering::Relaxed))).collect::<Vec<_>>().join("|");
    let mlac = if n_obs == 0 { String::from("N/D") } else { (0..4).map(|c| format!("{c}:{}", us(maior[c]))).collect::<Vec<_>>().join("|") };
    let cobs = if n_obs == 0 { String::from("N/D") } else { cob };
    let obs_txt = if !obs { "sem" } else if n_obs != n_pedidos { "com_falhou" } else if n_pedidos == 1 { "1" } else { "com" };
    let n40 = hist[4];
    // contadores "c0|c1|c2|c3" (N/D num kernel sem a syscall 50)
    let ccs = |v: &Option<[u64; 16]>, k: usize| v.map_or(String::from("N/D"), |a| (0..4).map(|c| a[k * 4 + c].to_string()).collect::<Vec<_>>().join("|"));
    let ccx = format!(
        "{cortados},{},{},{},{},{},{}",
        ccs(&cc_ini, 0),
        ccs(&cc_fim, 0),
        ccs(&cc_ini, 1),
        ccs(&cc_fim, 1),
        ccs(&cc_ini, 2),
        ccs(&cc_fim, 2)
    );
    // PRODUTO (thread de audio real, lida por ela mesma; contadores do kernel, so leitura): nucleo dela no inicio/fim, trocas de nucleo,
    // pulos da janela do tardio (prazo perdido) e pacotes ja concluidos na janela da execucao, ticks/IRQs do nucleo 3 na janela
    let nd = |x: u64| if x == u64::MAX { String::from("N/D") } else { x.to_string() };
    let dif = |k: usize| match (cc_ini, cc_fim) {
        (Some(a), Some(z)) if a[k] != u64::MAX && z[k] != u64::MAX => z[k].wrapping_sub(a[k]).to_string(),
        _ => String::from("N/D"),
    };
    let a_ini = cc_ini.map_or(String::from("N/D"), |a| nd(a[12]));
    let a_fim = cc_fim.map_or(String::from("N/D"), |a| nd(a[12]));
    let prod = format!("{a_ini},{a_fim},{},{},{},{},{},{n_obs},{}", dif(13), dif(14), dif(15), dif(3), dif(7), if vazio { "vazio" } else { "dsp" });
    let exec = format!(
        "{boot},{boot_unix},{plano},{board},{cond},{obs_txt},{cpu_ini},{cpu_fim},{dom},{frac:.3},{dur_s:.1},{nb},{ordem},{cartao},{versao},{:.1},{},{},{},{},{},{cobs},{mlac},{},{fluxo},{ccx},{prod}\n",
        up0_ms as f64 / 1000.0,
        hist[0],
        hist[1],
        hist[2],
        hist[3],
        hist[4],
        us(pior)
    );
    let mut evtxt = String::new();
    for &(t0, dd, c) in &evs {
        let (a, z) = (t0.saturating_sub(janela), t0 + dd + janela);
        let om = if n_obs == 0 {
            String::from("N/D")
        } else {
            let mut v = Vec::new();
            for (oi, g) in gaps.iter().enumerate() {
                // a maior lacuna do observador que cruza a janela; o nucleo e o lido no fim dela
                let m = g.iter().filter(|&&(te, d, _)| te - d < z && te > a).max_by_key(|x| x.1);
                v.push(match m {
                    Some(&(_, d, cc)) => format!("{}:{cc}:{}", oi + 1, us(d)),
                    None => format!("{}:-:0", oi + 1),
                });
            }
            v.join("|")
        };
        let tb = t0 as f64 / f as f64;
        evtxt.push_str(&format!("{boot},{plano},{board},{cond},{obs_txt},{c},{t0},{},{tb:.3},{:.3},{om},\n", us(dd), (t0 - t_ini) as f64 / f as f64));
    }
    let mut s1 = String::new();
    for (t, c, cc) in &amostras {
        let v = cc.iter().map(|&x| if x == u64::MAX { String::from("N/D") } else { x.to_string() }).collect::<Vec<_>>().join(",");
        s1.push_str(&format!("{boot},{plano},{board},{cond},{obs_txt},{t},{c},{v}\n"));
    }
    n46_csv(&join(&csvd, "nucleo46_execucoes.csv"), N46_EXEC, &exec);
    n46_csv(&join(&csvd, "nucleo46_eventos.csv"), N46_EV, &evtxt);
    n46_csv(&join(&csvd, "nucleo46_nucleo_1s.csv"), N46_1S, &s1);
    let _ = grava(&join(out, "n_ge40ms.txt"), format!("{n40}\n").as_bytes());
    res.info(
        "n46",
        &format!(
            "boot {boot} {plano} {board} {cond} observadores {obs_txt}: {n40} blocos >= 40 ms em {dur_s:.1} s ({nb} blocos, pior {:.2} ms); nucleo {cpu_ini} no inicio, {cpu_fim} no fim, dominante {dom} ({:.0}%); fluxo {fluxo}",
            us(pior) as f64 / 1000.0,
            frac * 100.0
        ),
    );
    res.info(
        "n46_produto",
        &format!(
            "thread de audio no nucleo {a_ini} -> {a_fim}, trocas de nucleo {}, pulos do tardio {}, concluidos {}; nucleo 3 na janela: ticks +{}, IRQs +{}",
            dif(13),
            dif(14),
            dif(15),
            dif(3),
            dif(7)
        ),
    );
    res.check("n46_rodou", nb > 0 && n_obs == n_pedidos, &format!("{nb} blocos; observadores {n_obs}/{n_pedidos}"));
    res.check("n46_fluxo", cond != "rt_com_fluxo" || fluxo.starts_with("passagem"), &format!("fluxo: {fluxo}"));
    grava_res(out, &res);
}

/// Capacidade do anel do kernel (drivers/traco.rs).
const TRACO_CAP: usize = 65536;

impl TracoWs {
    fn new() -> Self {
        TracoWs {
            buf: vec![0u8; 64 * 1024],
            ev: Vec::with_capacity(TRACO_CAP),
            unw: Vec::with_capacity(TRACO_CAP),
            k: core::array::from_fn(|_| Vec::with_capacity(TRACO_CAP)),
            d: core::array::from_fn(|_| Vec::with_capacity(16384)),
            csv: String::with_capacity(640 * 1024),
            bl: Vec::with_capacity(16384),
            orc: None,
        }
    }
}

/// Le o traco do kernel, casa com os blocos do rig e devolve o resumo de uma linha; o arquivo (rotulo + um bloco por linha + resumo)
/// fica em `ws.csv`.
fn traco_analise(ws: &mut TracoWs, blocos: &[[u64; 7]], base: TracoBase, rotulo: &str) -> String {
    use core::fmt::Write;
    let f = tick_freq() as f64;
    let us = |t: u64| t as f64 * 1e6 / f;
    let est = traco_estado();
    let n = traco_kv(&est, "n=") as usize;
    ws.ev.clear();
    let mut de = 0usize;
    while de < n {
        let k = ulib::audio_traco_bytes(&mut ws.buf, de);
        if k < 32 {
            break;
        }
        for i in 0..k / 32 {
            let w = |j: usize| u64::from_le_bytes(ws.buf[i * 32 + j * 8..i * 32 + j * 8 + 8].try_into().unwrap());
            let h = w(1);
            let tipo = (h >> 56) as u8;
            if (1..=5).contains(&tipo) && ws.ev.len() < ws.ev.capacity() {
                ws.ev.push((tipo, w(0), ((h >> 32) & 0x3FFF) as u32, h as u32, w(2), w(3)));
            }
        }
        de += k / 32;
    }
    ws.ev.sort_unstable_by_key(|e| (e.0, e.1));
    let ev = &ws.ev;
    let faixa = |tp: u8| ev.partition_point(|e| e.0 < tp)..ev.partition_point(|e| e.0 <= tp);
    let (e_in, e_out, e_fill, e_rd, e_wr) = (&ev[faixa(1)], &ev[faixa(2)], &ev[faixa(3)], &ev[faixa(4)], &ev[faixa(5)]);
    // MFINDEX desenrolado (14 bits = 2,048 s), em ordem de tempo
    ws.unw.clear();
    for e in e_in.iter().chain(e_out.iter()).chain(e_fill.iter()) {
        ws.unw.push((e.1, e.2 as i64));
    }
    ws.unw.sort_unstable();
    let (mut prev, mut acc) = (-1i64, 0i64);
    for x in ws.unw.iter_mut() {
        let m = x.1;
        if prev >= 0 && m < prev && prev - m > 8192 {
            acc += 16384;
        }
        prev = m;
        x.1 = m + acc;
    }
    let unw = &ws.unw;
    // O relogio do xHCI pode andar alguns ppm diferente do contador da CPU: x = t - 125 m ganha uma reta (deriva), tirada por minimos
    // quadrados. Sem deriva, cada resto cai em [fase, fase + 125); a fase estimada e o MENOR resto (evento visto logo apos a virada do
    // microquadro). A largura dos restos (ideal perto de 125 us + latencia da leitura do MFINDEX) e a qualidade do ajuste.
    let (mut sm, mut sx, mut smm, mut smx) = (0f64, 0f64, 0f64, 0f64);
    let nn = unw.len() as f64;
    for &(t, m) in unw.iter() {
        let (mm, x) = (m as f64, us(t) - 125.0 * m as f64);
        sm += mm;
        sx += x;
        smm += mm * mm;
        smx += mm * x;
    }
    let den = nn * smm - sm * sm;
    let deriva = if unw.len() > 10 && den.abs() > 1e-9 { (nn * smx - sm * sx) / den } else { 0.0 };
    let (mut rmin, mut rmax) = (f64::MAX, f64::MIN);
    for &(t, m) in unw.iter() {
        let r = us(t) - 125.0 * m as f64 - deriva * m as f64;
        rmin = rmin.min(r);
        rmax = rmax.max(r);
    }
    let fase_ok = unw.len() > 10;
    let (fase, inc, per) = (rmin, if fase_ok { rmax - rmin } else { 0.0 }, 125.0 + deriva);
    let fase_de = |t: u64| -> i64 {
        if !fase_ok {
            return -1;
        }
        let x = us(t) - fase;
        let k = (x / per) as i64;
        let mut r = x - k as f64 * per;
        if r < 0.0 {
            r += per;
        }
        r as i64
    };
    let mf_un = |t: u64, m: u32| -> i64 {
        let i = unw.partition_point(|x| x.0 < t).min(unw.len().saturating_sub(1));
        let r = unw.get(i).map(|x| x.1).unwrap_or(m as i64);
        let mut v = r - (r & 0x3FFF) + m as i64;
        if v - r > 8192 {
            v -= 16384;
        } else if r - v > 8192 {
            v += 16384;
        }
        v
    };
    // posicoes relativas as bases (captura em modulo 2^32)
    let rel32 = |x: u64, b: u32| (x as u32).wrapping_sub(b) as i32 as i64;
    let [k_in, k_rd, k_wr, k_fill, k_done] = &mut ws.k;
    k_in.clear();
    k_in.extend(e_in.iter().map(|e| rel32(e.4, base.cap0)));
    k_rd.clear();
    k_rd.extend(e_rd.iter().map(|e| rel32(e.4, base.cap0)));
    k_wr.clear();
    k_wr.extend(e_wr.iter().map(|e| e.4 as i64 - base.pcm0 as i64));
    k_fill.clear();
    k_fill.extend(e_fill.iter().map(|e| e.4 as i64 - base.pcm0 as i64));
    k_done.clear();
    k_done.extend(e_out.iter().map(|e| e.4 as i64));
    let acha = |v: &[i64], q: i64| v.partition_point(|&a| a <= q);
    let t_min = ev.iter().map(|e| e.1).min().unwrap_or(0);
    let t_max = ev.iter().map(|e| e.1).max().unwrap_or(0);
    for d in ws.d.iter_mut() {
        d.clear();
    }
    let csv = &mut ws.csv;
    csv.clear();
    let _ = writeln!(csv, "{rotulo}");
    csv.push_str("# p n | T1 T2 T3 T4 T5 T6 T7 T7e T8 T10 (us desde o 1o evento) | mf_T1 mf_T8 mf_T10 | s s-done fase_T7 fase_T8\n");
    let (mut casados, mut fora) = (0usize, 0usize);
    ws.bl.clear();
    let r = |t: u64| (us(t) - us(t_min)) as i64;
    for b in blocos {
        let (t3, t4, t5, t6, t7) = (b[0], b[1], b[2], b[3], b[4]);
        let (p, nq, wq) = ((b[5] >> 16) as i64, (b[5] & 0xFFFF) as i64, b[6] as i64);
        if t3 < t_min || t7 > t_max || nq == 0 {
            fora += 1;
            continue;
        }
        let (i1, i2, i7, i8) = (acha(k_in, p), acha(k_rd, p), acha(k_wr, wq), acha(k_fill, wq));
        if i1 >= e_in.len() || i2 >= e_rd.len() || i7 >= e_wr.len() || i8 >= e_fill.len() {
            fora += 1;
            continue;
        }
        let (e1, e2, e7, e8) = (e_in[i1], e_rd[i2], e_wr[i7], e_fill[i8]);
        let s = e8.5;
        let i10 = k_done.partition_point(|&d| d <= s as i64);
        if i10 >= e_out.len() {
            fora += 1;
            continue;
        }
        let e10 = e_out[i10];
        casados += 1;
        if ws.bl.len() < ws.bl.capacity() {
            ws.bl.push((e1.1, e10.1, fase_de(e1.1)));
        }
        let (m1, m8, m10) = (mf_un(e1.1, e1.2), mf_un(e8.1, e8.2), mf_un(e10.1, e10.2));
        let vals = [
            r(e2.1) - r(e1.1),
            r(t3) - r(e2.1),
            r(t5) - r(t4),
            r(t7) - r(t5),
            r(e7.1) - r(t7),
            r(e8.1) - r(e7.1),
            r(e10.1) - r(e8.1),
            r(e10.1) - r(e1.1),
            m10 - m8,
            (e8.3 >> 16) as i64,
            fase_de(e1.1),
            fase_de(t7),
            fase_de(e8.1),
            // orcamento (item 6). No #0181 o FILL veio ~4 us DEPOIS da escrita (o modo tardio poe o quadro no pacote na propria escrita)
            // e o pacote saiu no microquadro SEGUINTE (T10 - T8 = 1 microquadro): o FILL nao e prazo. O prazo INFERIDO e o fim do
            // microquadro em que o quadro foi posto (fase de T8): folga = (T8 - T7e) + (125 - fase(T8)); orcamento da cadeia = [T5-T4] + folga.
            // E um teto: nao desconta a antecipacao com que o xHCI le o pacote (nao observavel); o atraso sintetico (item 7) mede o real.
            if fase_ok { (r(t5) - r(t4)) + (r(e8.1) - r(e7.1)) + (per as i64 - fase_de(e8.1)) } else { -1 },
            if fase_ok { (r(e8.1) - r(e7.1)) + (per as i64 - fase_de(e8.1)) } else { -1 },
        ];
        for (d, v) in ws.d.iter_mut().zip(vals) {
            if d.len() < d.capacity() {
                d.push(v);
            }
        }
        if casados <= 3000 {
            let _ = writeln!(
                csv,
                "{p} {nq} | {} {} {} {} {} {} {} {} {} {} | {m1} {m8} {m10} | {s} {} {} {}",
                r(e1.1), r(e2.1), r(t3), r(t4), r(t5), r(t6), r(t7), r(e7.1), r(e8.1), r(e10.1), e8.3 >> 16, vals[11], vals[12]
            );
        }
    }
    let est2 = traco_estado();
    let hist = |v: &[i64]| {
        let mut h = [0u32; 5];
        for &x in v {
            if x >= 0 {
                h[(x / 25).clamp(0, 4) as usize] += 1;
            }
        }
        format!("0-24:{} 25-49:{} 50-74:{} 75-99:{} 100-124:{}", h[0], h[1], h[2], h[3], h[4])
    };
    // distribuicao de valores inteiros pequenos: ordena e conta corridas, sem vetor auxiliar
    let dist = |v: &mut Vec<i64>| {
        v.sort_unstable();
        let mut s = String::new();
        let mut i = 0;
        while i < v.len() && s.len() < 400 {
            let x = v[i];
            let j = v.partition_point(|&y| y <= x);
            let _ = write!(s, "{}{}:{}", if s.is_empty() { "" } else { " " }, x, j - i);
            i = j;
        }
        if s.is_empty() { String::from("N/A") } else { s }
    };
    let [d21, d32, d54, d75, d77e, d87e, d108, d101, dmf, ahead, f1, f7, f8, dorc, dprazo] = &mut ws.d;
    // lado de baixo da distribuicao (o que importa para o orcamento): min, p0,1, p1, p50
    let baixo = |v: &mut Vec<i64>| -> String {
        if v.is_empty() {
            return String::from("N/A");
        }
        v.sort_unstable();
        format!("min {} p0,1 {} p1 {} p50 {} (n {})", v[0], pct_i64(v, 0.001), pct_i64(v, 0.01), pct_i64(v, 0.5), v.len())
    };
    dprazo.retain(|&x| x >= 0);
    dorc.retain(|&x| x >= 0);
    let orc_txt = format!(
        "ORCAMENTO INFERIDO (us, por bloco; teto, sem a antecipacao do xHCI): folga escrita -> fim do microquadro em que o quadro foi posto [T8-T7e]+(125-fase T8) {}; orcamento da cadeia [T5-T4]+folga {}",
        baixo(dprazo), baixo(dorc)
    );
    ws.orc = if dprazo.is_empty() { None } else { Some((dprazo[0], pct_i64(dprazo, 0.01), pct_i64(dorc, 0.01), pct_i64(dorc, 0.5), dprazo.len())) };
    let resumo = format!(
        "janela {} ms, eventos IN {} OUT {} FILL {} RD {} WR {}{}; blocos casados {} de {} (fora da janela ou sem par {}); fase do microquadro inferida (largura dos restos {:.0} us, deriva {:+.4} us por microquadro); \
OBSERVADO (us): [T2-T1] IN tratado -> app leu {}; [T3-T2] leu -> bloco comeca {}; [T5-T4] cadeia {}; [T7-T5] saida pronta -> escrita {}; [T7e-T7] chamada de escrita {}; \
[T8-T7e] escrita -> quadro posto no pacote OUT {}; [T10-T8] posto -> conclusao do pacote tratada {}; [T10-T1] total {}; \
microquadros entre o posto (T8) e a conclusao vista (T10): {}; pacotes a frente do ultimo concluido no T8: {}; \
INFERIDO (fase no microquadro, us): T1 {}; T7 {}; T8 {}; T0 e T9 nao observaveis; captura pulada {} quadros, silencio inventado na saida {} quadros",
        ((us(t_max) - us(t_min)) / 1000.0) as i64,
        e_in.len(), e_out.len(), e_fill.len(), e_rd.len(), e_wr.len(),
        if traco_kv(&est2, "cheio_t=") != 0 { " (anel cheio)" } else { "" },
        casados, blocos.len(), fora, inc, deriva,
        st_txt(d21), st_txt(d32), st_txt(d54), st_txt(d75), st_txt(d77e), st_txt(d87e), st_txt(d108), st_txt(d101),
        dist(dmf), dist(ahead), hist(f1), hist(f7), hist(f8),
        traco_kv(&est2, "cap_pulo=").saturating_sub(base.pulo0),
        traco_kv(&est2, "pcm_silencio=").saturating_sub(base.sil0),
    );
    let resumo = format!("{resumo}; {orc_txt}");
    let _ = writeln!(csv, "RESUMO: {resumo}");
    resumo
}

/// Prazo do vigia de um passo (s): max(4 x seg, seg + 30). Regra do usuario 2026-12-05 14:22: nenhum limite sem base medida, padrao
/// >= 4x o esperado. Medido: o passo dura seg + ~0,4 s (#0192, passos de 30 s); o vigia so pega laco parado, nao encurta passo.
fn prazo_passo(seg: u64) -> usize {
    (seg as usize * 4).max(seg as usize + 30)
}

/// Custo dos contadores por pacote (Core fase 1) medido NO Pi: o mesmo trabalho que o kernel faz por evento IN (leitura do contador
/// arquitetural + 1 contagem pelo codigo + troca do instante anterior + soma do tempo), 1.000.000 de vezes, em estaticas proprias.
/// Mede a instrucao com a linha de cache quente (o kernel faz o mesmo numa interrupcao; o custo real la pode ser maior se a linha
/// estiver fria: limite declarado). Por OUT: 1 contagem no push + 1 soma por evento (menos que o IN).
fn custo_contadores(res: &mut Res) {
    use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static A: AtomicU64 = AtomicU64::new(0);
    static T: AtomicU64 = AtomicU64::new(0);
    static E: AtomicU64 = AtomicU64::new(0);
    const N: u64 = 1_000_000;
    let mut melhor = u64::MAX;
    for _ in 0..3 {
        let t0 = ticks();
        for _ in 0..N {
            A.fetch_add(1, Relaxed);
            let t = ticks();
            let ant = T.swap(t, Relaxed);
            E.fetch_add(t.wrapping_sub(ant), Relaxed);
        }
        melhor = melhor.min(ticks().wrapping_sub(t0));
    }
    let ns = melhor as f64 * 1e9 / ulib::util::tick_freq().max(1) as f64 / N as f64;
    res.info("custo_contadores", &format!("{ns:.1} ns por evento IN (melhor de 3 x {N}, cache quente; 1 microquadro = 125000 ns: {:.4}% por pacote IN)", ns * 100.0 / 125000.0));
}

fn varre_lead(rig: &mut Rig, extra: &[String], modo: &str, res: &mut Res, out_dir: &str) -> Vec<PassoLead> {
    custo_contadores(res);
    let mut parcial = String::new();
    let get = |k: &str, d: u64| extra.iter().find_map(|a| a.strip_prefix(k)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(d);
    let n = blk() as u64;
    let janela_us = n * 1_000_000 / hz() as u64;
    // `ini=0` (com `min=0`) roda SO a guarda 0 (o P2 mede cada guarda em separado); antes o inicio tinha piso de 125 us
    let ini = get("ini=", ((2000 + janela_us) / 125 + 1) * 125);
    let passo = get("passo=", 125).max(125);
    // `ac=1` (AutoConfig, docs/AUTOCONFIG_PROPOSTA.md): instrumentacao EXTRA so com a opcao (os passos do #0189/#0191 nao mudam):
    // passo de ate 450 s (o kernel guarda 2048 pares de clique por passo, ~465 s a ~4,4 cliques/s), aquecimento com duracao propria
    // (`seg_aq=`), linha `varre_antes` (acumulo herdado e fila de saida no acomodar, ANTES do passo), cliques brutos em `cliques_<passo>.txt`
    // e linha `varre_ac` (quadros a mais/a menos na saida e tempo fora do bloco).
    let ac = get("ac=", 0) != 0;
    let seg = if ac { get("seg=", 6).clamp(3, 450) } else { get("seg=", 6).clamp(3, 30) };
    let seg_aq = if ac { get("seg_aq=", seg).clamp(3, 450) } else { seg };
    // `serie=1` (so com `ac=1`; AutoConfig 0.3): a fila do anel/PCM e o acumulo na entrada amostrados 1 vez por segundo ao longo do
    // passo, em `fila_<passo>.txt` (pico transitorio x ocupacao residual). O q_text zera ao ler: a linha `fila de saida` do passo passa a ser
    // a soma das amostras (mesmo formato, mesmo intervalo). Desligada por padrao: os passos do #0189/#0192 nao mudam.
    let serie = ac && get("serie=", 0) != 0;
    // `min=0` inclui a GUARDA 0 (modo tardio com 0 pacote de guarda: o kernel aceita LATE_FLAG com lead 0)
    let minimo = get("min=", 125);
    let f = tick_freq();
    let mut ib = vec![0u8; 2048];
    let mut out: Vec<PassoLead> = Vec::new();
    let mut lat = ini;
    // `bloco=ab`: cada lead roda `rodadas=` pares fixo/variavel (S1, S2, S1, S2...) na MESMA abertura do fluxo; senao, um passo no modo escolhido
    let ab = BLOCO.load(Ordering::Relaxed) == 2;
    let rodadas = get("rodadas=", 2).clamp(1, 8) as usize;
    // `traco=1` (etapa 5 do P2): em cada passo, 1,2 s de traco T0-T10 a partir de 2 s do inicio; `traco=0` e o controle sem instrumento
    let traco = get("traco=", 0) != 0;
    // rtl_cliques.csv: boot = instante do boot (s unix, relogio do sistema - uptime), abertura = `abertura=` do roteiro ou o ms do boot em que
    // esta abertura do fluxo comecou (cada `rig vivo` e uma abertura; cliques da mesma abertura NAO sao replicas)
    let boot_id = ulib::clock::now().saturating_sub(ulib::uptime_ms() / 1000);
    let abertura_id = get("abertura=", ulib::uptime_ms());
    let mut cliq_csv = String::from(CLIQ_CAB);
    let (mut cliq_n, mut cliq_fora) = (0usize, 0usize);
    if traco && rig.tb.capacity() < 16384 {
        rig.tb = Vec::with_capacity(16384);
    }
    let mut passo_k = 0usize;
    let mut ws = if traco { Some(TracoWs::new()) } else { None };
    // `progresso=1`: publica cada passo na tela do plano de testes (`ulib::passo`, docs/TESTES.md "Tela"); o roteiro conta 1 passo por passo
    // do plano. (`tela=` ja e outra opcao: desenhar a tela dentro do laco.)
    let progresso = get("progresso=", 0) != 0;
    // `ordem=alt`: os pares alternam a ordem (S1 S2, S2 S1, ...); `aquece=1`: um passo de aquecimento antes do 1o par, fora da comparacao
    // (no #0178 o 1o passo herdava a fila do inicio e ficava +750 a +1000 us acima; e era sempre o S1)
    let alt = extra.iter().any(|a| a == "ordem=alt");
    let aquece = get("aquece=", 0) != 0;
    // (modo do bloco, aquecimento, par, atraso sintetico em ns)
    let atr_fixo = ATRASO_NS.load(Ordering::Relaxed);
    let mut plano: Vec<(usize, bool, usize, u64)> = Vec::new();
    if ab {
        if aquece {
            plano.push((0, true, 0, atr_fixo));
        }
        for r in 0..rodadas {
            let o = if alt && r % 2 == 1 { [1, 0] } else { [0, 1] };
            plano.push((o[0], false, r + 1, atr_fixo));
            plano.push((o[1], false, r + 1, atr_fixo));
        }
    } else {
        plano.push((BLOCO.load(Ordering::Relaxed).min(1), false, 0, atr_fixo));
    }
    // `atrasos=0,5,10,...` (us; item 7 do P2): varredura do atraso sintetico da cadeia no MESMO lead. Para cada atraso, um passo de cada
    // modo (S1 e S2 com `bloco=ab`, ordem alternada de um atraso para o outro com `ordem=alt`), depois do aquecimento. Em seguida
    // `refino=R` passos por modo (padrao 3) bisseccionam a PRIMEIRA transicao: o ultimo atraso com o mesmo patamar do atraso 0 e o primeiro
    // que muda (cadeia p50 >= patamar do atraso 0 + 62 us, ou passo instavel). Sem transicao na lista o refino so publica os R passos.
    // O numero de passos e fixo: 1 (aquecimento) + atrasos x modos + R x modos, para o `#passos` do roteiro.
    let lista = lista_atrasos(extra);
    let atrasos: Vec<u64> = lista
        .as_deref()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).map(|u| (u.clamp(0.0, 10_000.0) * 1000.0) as u64).collect())
        .unwrap_or_default();
    let refino_n = if atrasos.is_empty() { 0 } else { get("refino=", 3).min(8) as usize };
    let modos: Vec<usize> = if ab { vec![0, 1] } else { vec![BLOCO.load(Ordering::Relaxed).min(1)] };
    if !atrasos.is_empty() {
        plano.clear();
        if aquece {
            plano.push((modos[0], true, 0, 0));
        }
        for (i, &a) in atrasos.iter().enumerate() {
            if modos.len() == 2 && alt && i % 2 == 1 {
                plano.push((1, false, 0, a));
                plano.push((0, false, 0, a));
            } else {
                for &m in modos.iter() {
                    plano.push((m, false, 0, a));
                }
            }
        }
    }
    let n_grosso = plano.len();
    let mut n_tracos = 0usize; // arquivos traco_* gravados (o roteiro confere: colhidos = previstos)
    let (mut vig_ok, mut vig_n, mut vig_min, mut vig_max) = (0usize, 0usize, usize::MAX, 0usize); // prazo visto pelo vigia no fim de cada passo
    let n_previstos = n_grosso + if atrasos.is_empty() { 0 } else { refino_n * modos.len() };
    if !atrasos.is_empty() {
        // o roteiro confere estes numeros (ckeq): lista cortada no caminho (sh, arquivo) vira FALHA, nao passo a menos calado
        res.info("varre_plano", &format!("atrasos lidos {} ({}); passos previstos {} (aquecimento {} + atrasos x modos {} + refino x modos {})", atrasos.len(), lista.as_deref().unwrap_or(""), n_previstos, if aquece { 1 } else { 0 }, atrasos.len() * modos.len(), refino_n * modos.len()));
    }
    // refino: (modo, ultimo atraso igual, primeiro diferente, passos que faltam); `ref_i` = item em curso
    let mut refs: Vec<(usize, u64, u64, usize)> = Vec::new();
    let mut ref_i = 0usize;
    let fmt_us = |ns: u64| format!("{}.{}", ns / 1000, ns % 1000 / 100);
    while lat >= minimo {
      let mut falhou = false;
      let mut ip = 0usize;
      while ip < plano.len() {
        let (bm, aq, par, atr) = plano[ip];
        let refino = ip >= n_grosso;
        ip += 1;
        BLOCO.store(bm, Ordering::Relaxed);
        ATRASO_NS.store(atr, Ordering::Relaxed);
        let atr_txt = if atrasos.is_empty() && atr == 0 { String::new() } else { format!(" atraso {} us{}", fmt_us(atr), if refino { " (refino)" } else { "" }) };
        if progresso {
            let qual = if aq { String::from("aquecimento") } else if par > 0 { format!("par {par} de {rodadas}, {}", if bm == 1 { "S2" } else { "S1" }) } else { String::from(if bm == 1 { "S2" } else { "S1" }) };
            if atrasos.is_empty() {
                ulib::passo(&format!("{} kHz, guarda {lat} us{}: {qual}", hz() / 1000, if traco { ", com traco" } else { ", controle" }));
            } else {
                ulib::passo(&format!("{} kHz,{atr_txt}: {qual}", hz() / 1000));
            }
        }
        let tag = if !ab && bm == 0 && atr_txt.is_empty() {
            String::new()
        } else {
            format!(" bloco {}{}{atr_txt}", if bm == 1 && s2_possivel() { "var" } else if bm == 1 { "s2na" } else { "fixo" }, if aq { " aquecimento".to_string() } else if par > 0 { format!(" par {par}") } else { String::new() })
        };
        zera_dist(&BL_HIST);
        zera_dist(&RD_HIST);
        // vigia por PASSO (o #0163 morreu no vigia global com a varredura ainda andando): cada passo tem max(4 x seg, seg + 30 s)
        let passo_t0 = ulib::uptime_ms();
        WD_T3.store(passo_t0 as usize, Ordering::Relaxed);
        let seg_passo = if aq { seg_aq } else { seg };
        WD_SECS.store(prazo_passo(seg_passo), Ordering::Relaxed);
        let arg = lat as u32 | ulib::audio::LATE_FLAG;
        // entre passos o rig ficou parado (analise + gravar varre_parcial.txt): a captura acumulou. Descartar ANTES de bombear de novo, senao o
        // acomodar le tudo de uma vez e o atraso fica na fila de saida o passo inteiro (docs/RIG.md 13.10). Fora da medida: nao e descarte no laco.
        {
            let mut rd = [0i32; 1024];
            for _ in 0..512 {
                match ulib::capture::read(&mut rd) {
                    Some(k) if k > 0 => {}
                    _ => break,
                }
            }
            rig.inq.clear();
        }
        ulib::audio_latency(arg);
        // acomoda: o rig segue bombeando 400 ms com o lead novo (dormir deixaria a saida sem dados)
        let t = ulib::uptime_ms();
        while ulib::uptime_ms() - t < 400 {
            rig.on_tick();
        }
        let mut rd = [0i32; 1024];
        for _ in 0..64 {
            match ulib::capture::read(&mut rd) {
                Some(k) if k > 0 => {}
                _ => break,
            }
        }
        // acumulo na entrada do rig herdado do passo anterior/da partida: medido e informado; o rearme descarta so o excesso acima de 1 bloco
        let herdado = rig.inq.len();
        let desc = herdado.saturating_sub(blk());
        if desc > 0 {
            rig.inq.drain(..desc);
        }
        rig.inq_max = 0;
        rig.lost_in = 0;
        rig.lost_out = 0;
        rig.hist = Hist::new();
        rig.viol = 0;
        rig.viol_curta = 0;
        rig.viol_mf = 0;
        rig.click_log.clear();
        rig.open_us = 0;
        rig.after_us = 0;
        rig.gate_open = 0;
        rig.gate_cool = 0;
        rig.pk_abert.clear();
        rig.pk_cur = None;
        rig.click_left = 0;
        rig.click_next_ms = 0;
        if ac {
            // estado das filas ANTES do passo: o acumulo herdado (acima) e a fila de saida durante o acomodar (q_text zera ao ler, entao a
            // fila informada depois do passo passa a cobrir so o passo)
            let mut qb = vec![0u8; 256];
            let q0 = ulib::audio_soak_text(15, &mut qb).to_string();
            res.info("varre_antes", &format!("lead {lat} us{tag} passo {}: acumulo herdado {} us (descartado {} us); fila de saida no acomodar (400 ms, us): {q0}", passo_k + 1, herdado * 1_000_000 / hz(), desc * 1_000_000 / hz()));
        }
        let fila_ig = rig.inq.clone();
        rig.ig.zera(&fila_ig);
        let tbase = traco_base(fila_ig.len());
        let mut tr_fase = 0u8; // 0 esperando, 1 gravando, 2 feito
        passo_k += 1;
        // nucleo do laco do rig no inicio do passo (rtl_cliques.csv; o do fim e lido na analise do traco, depois da medida)
        let cpu_ini = ulib::cpu();
        let before = ulib::audio_info(&mut ib).to_string();
        let (e0, u0) = (num_after_s(&before, "erros "), num_after_s(&before, "underruns "));
        ulib::audio_soak_ctl(12, 1);
        ulib::audio_soak_ctl(0, 200);
        let t0 = ulib::uptime_ms();
        let (w0, k0) = (rig.tot_work, ticks());
        // contadores por pacote do kernel (Core fase 1, op 22; acumulados: o passo e o delta). Kernel antigo: texto vazio = N/A.
        let mut pkb = vec![0u8; 512];
        let pk0 = pk_campos(ulib::audio_soak_text(22, &mut pkb));
        let mut serie_v: Vec<(u64, [u64; 7], usize, usize)> = Vec::new();
        let mut serie_buf = if serie { vec![0u8; 256] } else { Vec::new() };
        let mut serie_prox = 1000u64;
        if serie {
            let _ = ulib::audio_soak_text(15, &mut serie_buf); // zera: a 1a amostra cobre so o 1o segundo do passo
        }
        while ulib::uptime_ms() - t0 < seg_passo * 1000 {
            rig.on_tick();
            if serie {
                let dt = ulib::uptime_ms() - t0;
                if dt >= serie_prox {
                    serie_prox += 1000;
                    let q = q_campos(ulib::audio_soak_text(15, &mut serie_buf));
                    serie_v.push((dt, q, rig.inq.len(), rig.inq_max));
                }
            }
            if traco {
                let dt = ulib::uptime_ms() - t0;
                if tr_fase == 0 && dt >= 2000 {
                    rig.tb.clear();
                    ulib::audio_soak_ctl(19, 1);
                    rig.tb_on = true;
                    tr_fase = 1;
                } else if tr_fase == 1 && dt >= 3200 {
                    rig.tb_on = false;
                    ulib::audio_soak_ctl(19, 0);
                    tr_fase = 2;
                }
            }
            WD_BLOCKS.store(rig.tot_blocks as usize, Ordering::Relaxed);
            WD_LASTMS.store(ulib::uptime_ms() as usize, Ordering::Relaxed);
        }
        ulib::audio_soak_ctl(1, 0);
        let visto = WD_VISTO.load(Ordering::Relaxed);
        vig_n += 1;
        vig_ok += (visto == prazo_passo(seg_passo)) as usize;
        vig_min = vig_min.min(visto);
        vig_max = vig_max.max(visto);
        let (w1, k1) = (rig.tot_work, ticks());
        let (ig_seq, ig_igual, ig_txt) = rig.ig.relatorio(&rig.inq, rig.lost_in, rig.lost_out, CADEIA.load(Ordering::Relaxed) == 1, hz() as u64);
        let ac_txt = if ac {
            let (rc, pr_, es) = (rig.ig.recebidos as i64, rig.ig.processados as i64, rig.ig.escritos as i64);
            let dentro = if k1 > k0 { 100.0 * w1.saturating_sub(w0) as f64 / k1.wrapping_sub(k0) as f64 } else { 0.0 };
            Some(format!("quadros a mais na saida (escritos - processados) {}; sem destino (recebidos - processados - na fila) {}; tempo dentro do bloco {:.2}% fora {:.2}% (laco, leitura, escrita, espera); duplicacao x insercao: nao distinguiveis (hash por posicao, entrada analogica)", es - pr_, rc - pr_ - rig.inq.len() as i64, dentro, 100.0 - dentro))
        } else {
            None
        };
        rig.ig.on = false;
        let mut pb = vec![0u8; 32768];
        let pares = ulib::audio_soak_text(13, &mut pb).to_string();
        let mut qb = vec![0u8; 256];
        let mut fila = ulib::audio_soak_text(15, &mut qb).to_string();
        if serie {
            // o resto do ultimo segundo entra como a ultima amostra; a linha do passo vira a soma de todas (mesmo formato)
            serie_v.push((ulib::uptime_ms() - t0, q_campos(&fila), rig.inq.len(), rig.inq_max));
            fila = q_soma(&serie_v);
            let us = |q: usize| q as u64 * 1_000_000 / hz() as u64;
            let mut st = format!("# lead {lat} us{tag} passo {}: fila amostrada 1/s (us; cada linha cobre o intervalo desde a anterior)
t_ms,anel_min,anel_media,anel_max,fila_pcm_min,fila_pcm_media,fila_pcm_max,n,acumulo_us,acumulo_max_us
", passo_k);
            for (t, q, a, am) in serie_v.iter() {
                st.push_str(&format!("{t},{},{},{},{},{},{},{},{},{}
", q[0], q[1], q[2], q[3], q[4], q[5], q[6], us(*a), us(*am)));
            }
            let _ = grava(&join(out_dir, &format!("fila_{passo_k:03}.txt")), st.as_bytes());
            let pm: Vec<u64> = serie_v.iter().filter(|x| x.1[6] > 0).map(|x| x.1[5]).collect();
            res.info("varre_serie", &format!("lead {lat} us{tag} passo {passo_k}: {} amostras; fila_pcm max no 1o s {} us, no ultimo s {} us, maior {} us (fila_{passo_k:03}.txt)", serie_v.len(), pm.first().copied().unwrap_or(0), pm.last().copied().unwrap_or(0), pm.iter().max().copied().unwrap_or(0)));
        }
        let pk1 = pk_campos(ulib::audio_soak_text(22, &mut pkb));
        ulib::audio_soak_ctl(12, 0);
        let after = ulib::audio_info(&mut ib).to_string();
        let (de, du) = (num_after_s(&after, "erros ").saturating_sub(e0), num_after_s(&after, "underruns ").saturating_sub(u0));
        let (mut t1, mut t2, mut acr) = (Vec::new(), Vec::new(), Vec::new());
        let (mut sem_d, mut sem_c) = (0usize, 0usize);
        for par in pares.split(';').filter(|p| !p.is_empty()) {
            let mut it = par.split(',');
            let a: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let b: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            if a == 0 {
                sem_d += 1;
                continue;
            }
            t1.push(a);
            if b == 0 {
                sem_c += 1;
                continue;
            }
            t2.push(b);
            acr.push(b.saturating_sub(a));
        }
        let pr = |v: &[u32], p: f64| {
            let mut s = v.to_vec();
            s.sort_unstable();
            pct_exato(&s, p)
        };
        let eff = (lat / 125).clamp(0, 464) * 125;
        let (jit, trans, npat) = dispersao(&t2);
        let perdas = rig.lost_in as u64 + rig.lost_out as u64;
        let viol_crit = if CRIT_MF.load(Ordering::Relaxed) { rig.viol_mf } else { rig.viol };
        let ok = de == 0 && du == 0 && perdas == 0 && viol_crit == 0 && sem_d == 0 && sem_c == 0 && t2.len() >= 5 && ig_seq && ig_igual != Some(false);
        let texto = format!(
            "lead {lat} us{tag} (efetivo {eff}): cliques {} (sem retorno direto {sem_d}, pela cadeia {sem_c}); direto min {} p50 {} p95 {} p99 {} max {}; pela cadeia min {} p50 {} p95 {} p99 {} p99,9 {} max {}; acrescimo p50 {} p99 {}; jitter_dentro_patamar (pior, cadeia) {jit} us, transicoes_entre_patamares {trans} ({npat} patamares); custo por bloco P99,9 {:.1} us max {:.1} us medio {:.2} us; violacoes {}; erros +{de} underruns +{du} perdas {perdas}; duracao do passo {} ms; violacoes em chamada curta (n < N) {}, do microquadro (custo > max(n, N) / taxa) {}, criterio {} => {}",
            t2.len(),
            pr(&t1, 0.0),
            pr(&t1, 0.5),
            pr(&t1, 0.95),
            pr(&t1, 0.99),
            pr(&t1, 1.0),
            pr(&t2, 0.0),
            pr(&t2, 0.5),
            pr(&t2, 0.95),
            pr(&t2, 0.99),
            pr(&t2, 0.999),
            pr(&t2, 1.0),
            pr(&acr, 0.5),
            pr(&acr, 0.99),
            rig.hist.pct(0.999),
            rig.hist.max_us(f),
            rig.hist.avg_us(f),
            rig.viol,
            ulib::uptime_ms().saturating_sub(passo_t0),
            rig.viol_curta,
            rig.viol_mf,
            if CRIT_MF.load(Ordering::Relaxed) { "microquadro" } else { "chamada" },
            if ok { "ESTAVEL" } else { "INSTAVEL" }
        );
        let dec = decompor(&pares, &rig.click_log);
        let dtxt = decomp_txt(&dec);
        let acum = format!(
            "lead {lat} us{tag}: acumulo na entrada do rig: herdado {} us (descartado no rearme {} us), maior durante o passo {} us (1 bloco = {} us; acima disso o rig esta atrasado e vira latencia)",
            herdado * 1_000_000 / hz(),
            desc * 1_000_000 / hz(),
            rig.inq_max * 1_000_000 / hz(),
            blk() * 1_000_000 / hz()
        );
        res.info("varre", &texto);
        res.info("varre_decomp", &format!("lead {lat} us{tag}: {dtxt}; fila de saida (us, na escrita): {fila}"));
        res.info("varre_blocos", &format!("lead {lat} us{tag}: quadros por bloco executado {}; quadros por leitura da captura {}", dist_txt(&BL_HIST), dist_txt(&RD_HIST)));
        res.info("varre_acumulo", &acum);
        res.info("varre_integridade", &format!("lead {lat} us{tag}: {ig_txt}"));
        {
            let ld = LAT_DECL.load(core::sync::atomic::Ordering::Relaxed);
            res.info("varre_latencia", &format!("lead {lat} us{tag} passo {passo_k}: declarada {ld} amostras ({:.1} us a {} Hz; ja contida no round trip medido)", ld as f64 * 1e6 / hz() as f64, hz()));
        }
        {
            res.info("varre_pacotes", &format!("lead {lat} us{tag} passo {passo_k}: {}", pk_delta(pk0, pk1)));
        }
        if let Some(t) = ac_txt.as_deref() {
            res.info("varre_ac", &format!("lead {lat} us{tag} passo {passo_k}: {t}"));
            // cliques brutos (1o e 2o retorno por clique, us; 0 = sem retorno) para percentis agrupados entre passos
            let _ = grava(&join(out_dir, &format!("cliques_{passo_k:03}.txt")), format!("# lead {lat} us{tag} passo {passo_k}: direto,cadeia por clique (us)
{}
", pares.replace(';', "
")).as_bytes());
            if rig.gate {
                if let Some(r) = rig.pk_cur.take() {
                    rig.pk_abert.push(r);
                }
                let f = hz() as f64;
                let qus = |q: u32| if q == u32::MAX { String::from("N/A") } else { format!("{:.0}", q as f64 * 1e6 / f) };
                let mut t = format!("# lead {lat} us{tag} passo {passo_k}: saida da cadeia por abertura da porta (porta {} quadros = {:.2} ms; ganho de medida {:.1} dB)
# saida_pico_dbfs,saida_pico_us,saida_acima_limiar_us,aberta_us,ret2_max_dbfs,ret2_cruza_us,ret2_pico_dbfs (us contados da abertura;
# saida = depois do ganho de medida e do teto de -3,1 dBFS; ret2 = ENTRADA depois de 1,2 ms da abertura: maior pico, 1a amostra
# > -42,9 dBFS e pico no 1 ms seguinte; N/A = nunca)
", porta_q(), porta_q() as f64 * 1e3 / f, db_amp(f32::from_bits(SAIDA_G.load(Ordering::Relaxed))));
                for r in &rig.pk_abert {
                    t.push_str(&format!("{:.1},{},{},{},{:.1},{},{}\n", db_amp(r.pk), qus(r.q_pk), qus(r.q_lim), qus(r.q), db_amp(r.in_max), qus(r.in_cruza),
                        if r.in_cruza == u32::MAX { String::from("N/A") } else { format!("{:.1}", db_amp(r.in_pk)) }));
                }
                let _ = grava(&join(out_dir, &format!("picos_{passo_k:03}.txt")), t.as_bytes());
                let ord = |mut v: Vec<f32>| {
                    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
                    v
                };
                let pk = ord(rig.pk_abert.iter().map(|r| db_amp(r.pk)).collect());
                let r2 = ord(rig.pk_abert.iter().map(|r| db_amp(r.in_max)).collect());
                let nunca = rig.pk_abert.iter().filter(|r| r.q_lim == u32::MAX).count();
                let sem2 = rig.pk_abert.iter().filter(|r| r.in_cruza == u32::MAX).count();
                if !pk.is_empty() {
                    res.info("varre_pico", &format!("lead {lat} us{tag} passo {passo_k}: por abertura da porta ({} aberturas, porta {:.2} ms, ganho de medida {:.1} dB, teto -3,1 dBFS): saida da cadeia pico min {:.1} p50 {:.1} max {:.1} dBFS (sem amostra acima de -42,9 dBFS: {nunca}); 2o retorno na entrada pico min {:.1} p50 {:.1} max {:.1} dBFS (sem passar de -42,9 dBFS: {sem2})",
                        pk.len(), porta_q() as f64 * 1e3 / f, db_amp(f32::from_bits(SAIDA_G.load(Ordering::Relaxed))), pk[0], pk[pk.len() / 2], pk[pk.len() - 1], r2[0], r2[r2.len() / 2], r2[r2.len() - 1]));
                }
            }
        }
        let mut orc = None;
        if traco {
            rig.tb_on = false;
            ulib::audio_soak_ctl(19, 0);
            if let Some(ws) = ws.as_mut() {
                ws.orc = None;
                let resumo = traco_analise(ws, &rig.tb, tbase, &format!("lead {lat} us{tag} passo {passo_k}"));
                // LATE_JUMPS do passo (so leitura do `audio info`: "pulos da janela N", zerado quando o tardio e religado; se nao
                // zerou, desconta o valor do passo anterior). Com guarda 0 o kernel nao conta pulo por construcao (P4: done <= cursor
                // < safe e vazio); os atrasos em pacote ja concluido (LATE_DONE) so saem no diag do kernel.
                static LJ_ANT: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
                let mut ib = vec![0u8; 4096];
                let info = ulib::audio_info(&mut ib).to_string();
                let num = |k: &str| info.split(k).nth(1).and_then(|r| r.trim_start().split(|c: char| !c.is_ascii_digit()).next()).and_then(|v| v.parse::<u32>().ok());
                let lj_txt = match num("pulos da janela") {
                    Some(v) => {
                        let ant = LJ_ANT.swap(v, Ordering::Relaxed);
                        format!("LATE_JUMPS {}; fila minima do tardio {} pacotes", if v >= ant { v - ant } else { v }, num("fila minima").map_or(String::from("N/A"), |m| m.to_string()))
                    }
                    None => String::from("LATE_JUMPS N/A (audio info sem o modo tardio)"),
                };
                res.info("varre_traco", &format!("lead {lat} us{tag} passo {passo_k}: {resumo}; {lj_txt}"));
                if !aq {
                    let pre = format!("{boot_id},{abertura_id},{},{},{},{lat},{passo_k},{cpu_ini},{},3", hz(), if bm == 1 { "S2" } else { "S1" }, n, ulib::cpu());
                    let (txt, nl, nf) = traco_cliques(ws, &pares, &pre);
                    cliq_csv.push_str(&txt);
                    cliq_n += nl;
                    cliq_fora += nf;
                    let _ = grava(&join(out_dir, "rtl_cliques.csv"), cliq_csv.as_bytes());
                }
                if grava(&join(out_dir, &format!("traco_{lat}_{passo_k:02}.txt")), ws.csv.as_bytes()) {
                    n_tracos += 1;
                }
                orc = ws.orc;
            }
        }
        parcial.push_str(&format!("{texto}
{dtxt}; fila {fila}
{acum}
"));
        let _ = grava(&join(out_dir, "varre_parcial.txt"), parcial.as_bytes());
        println!("{texto}
  {dtxt}; fila {fila}");
        let p = PassoLead { bm, aq, par, atr, refino, orc, lat, eff, dec, fila, texto, ok, t2_p50: pr(&t2, 0.5), t2_p99: pr(&t2, 0.99), t1_p50: pr(&t1, 0.5), acr_p50: pr(&acr, 0.5), jit_dentro: jit, trans };
        falhou |= !ok && !aq;
        out.push(p);
        // refino da transicao do atraso: no fim da lista grossa, acha a 1a transicao de cada modo; depois, um passo por vez (bisseccao)
        if refino_n > 0 && ip == plano.len() {
            // referencia = o passo do atraso 0 do modo (mesmo instavel: entao so a latencia conta, nao o estado)
            // passo sem cliques pela cadeia (p50 0) nao prova o mesmo patamar: conta como mudanca
            let muda = |q: &PassoLead, base: (u32, bool)| q.t2_p50 == 0 || (!q.ok && base.1) || q.t2_p50 >= base.0 + 62;
            let base_de = |m: usize| out.iter().find(|q| q.bm == m && !q.aq && !q.refino && q.atr == 0 && q.t2_p50 > 0).map(|q| (q.t2_p50, q.ok));
            if refino {
                // resultado do passo de refino que acabou de rodar
                let ultimo = out.last().unwrap();
                if let (Some(r), Some(b)) = (refs.get_mut(ref_i), base_de(bm)) {
                    if muda(ultimo, b) {
                        r.2 = atr;
                    } else {
                        r.1 = atr;
                    }
                }
            } else {
                for &m in modos.iter() {
                    let mut g: Vec<&PassoLead> = out.iter().filter(|q| q.bm == m && !q.aq && !q.refino).collect();
                    g.sort_by_key(|q| q.atr);
                    let ach = base_de(m).and_then(|b| g.iter().position(|q| muda(q, b)).filter(|&i| i > 0).map(|i| (g[i - 1].atr, g[i].atr)));
                    match ach {
                        Some((lo, hi)) => refs.push((m, lo, hi, refino_n)),
                        None => {
                            res.info("varre_refino", &format!("bloco {}: sem transicao na lista de atrasos (ou sem passo de atraso 0 com cliques): refino nao roda", if m == 1 { "var" } else { "fixo" }));
                            if progresso {
                                for k in 0..refino_n {
                                    ulib::passo(&format!("{} kHz, refino {} {}/{refino_n}: sem transicao, nao roda", hz() / 1000, if m == 1 { "S2" } else { "S1" }, k + 1));
                                }
                            }
                        }
                    }
                }
            }
            while let Some(r) = refs.get_mut(ref_i) {
                if r.3 > 0 && r.2 > r.1 + 200 {
                    r.3 -= 1;
                    let meio = (r.1 + r.2) / 2 / 100 * 100;
                    plano.push((r.0, false, 0, meio));
                    break;
                }
                // acabou (ou o intervalo ja esta abaixo de 0,2 us): os passos que sobraram so sao publicados
                if progresso {
                    for k in 0..r.3 {
                        ulib::passo(&format!("{} kHz, refino {}: intervalo ja resolvido ({})", hz() / 1000, if r.0 == 1 { "S2" } else { "S1" }, refino_n - r.3 + k + 1));
                    }
                }
                r.3 = 0;
                ref_i += 1;
            }
        }
      }
        if falhou && !extra.iter().any(|a| a == "continua") {
            break;
        }
        if lat < passo {
            break;
        }
        lat -= passo;
    }
    ATRASO_NS.store(atr_fixo, Ordering::Relaxed);
    if !atrasos.is_empty() {
        // vigia=OK: em todo passo o vigia usava o prazo do passo (seg + 30 s); o roteiro confere (`grep vigia=OK`)
        let vig = if vig_ok == vig_n && vig_n > 0 { "OK" } else { "FALHA" };
        if traco {
            res.info("varre_rtl_cliques", &format!("{cliq_n} cliques na janela do traco gravados em rtl_cliques.csv ({cliq_fora} fora da janela ou sem bloco casado); boot {boot_id}, abertura {abertura_id}"));
        }
        let feitos = format!("passos executados {} de {} previstos; atrasos lidos {} (conta={}/{}/{}); tracos gravados {} (tracos={}); prazo do vigia {}..{} s em {}/{} passos (vigia={vig})", out.len(), n_previstos, atrasos.len(), out.len(), n_previstos, atrasos.len(), n_tracos, n_tracos, if vig_min == usize::MAX { 0 } else { vig_min }, vig_max, vig_ok, vig_n);
        res.info("varre_feitos", &feitos);
        // o resumo do atraso vai tambem para <pasta>/atraso.txt (o resultado.txt passa dos 16 KB que o `grep` do sh le)
        // 1a linha: contagem conferida pelo roteiro (`ck ... grep conta=FEITOS/PREVISTOS/ATRASOS`)
        let mut atxt = format!("INFO varre_feitos: {}\n", feitos);
        for &m in modos.iter() {
            let nome = if m == 1 { "var (S2)" } else { "fixo (S1)" };
            let mut g: Vec<&PassoLead> = out.iter().filter(|q| q.bm == m && !q.aq).collect();
            g.sort_by_key(|q| q.atr);
            let mut tab = String::new();
            for q in g.iter() {
                let o = q.orc.map_or(String::from("N/A"), |o| format!("{} {} {}", o.0, o.1, o.2));
                tab.push_str(&format!(
                    "{}{}{}: {} cadeia p50 {} p99 {} direto p50 {} folga_ate_fim_do_mf min/p1, orc_p1 {o}",
                    if tab.is_empty() { "" } else { "; " },
                    fmt_us(q.atr),
                    if q.refino { "r" } else { "" },
                    if q.ok { "estavel" } else { "INSTAVEL" },
                    q.t2_p50,
                    q.t2_p99,
                    q.t1_p50
                ));
            }
            res.info("varre_atraso", &format!("{} kHz N={n} lead {} bloco {nome} (atraso us: estado, latencias us, orcamento do traco us; r = refino): {tab}", hz() / 1000, ini));
            let base = g.iter().find(|q| q.atr == 0 && !q.refino && q.t2_p50 > 0).map(|q| (q.t2_p50, q.ok));
            let muda = |q: &&PassoLead| base.map_or(true, |b| q.t2_p50 == 0 || (!q.ok && b.1) || q.t2_p50 >= b.0 + 62);
            let primeiro = g.iter().find(|q| muda(q));
            let ultimo_igual = primeiro.and_then(|p| g.iter().filter(|q| q.atr < p.atr && !muda(q)).last()).or_else(|| if primeiro.is_none() { g.last() } else { None });
            let prev = g.iter().find(|q| q.atr == 0 && !q.refino).and_then(|q| q.orc);
            let medido = match (ultimo_igual, primeiro) {
                (Some(a), Some(b)) => format!(
                    "ultimo atraso no patamar do atraso 0: {} us; primeiro que muda: {} us ({})",
                    fmt_us(a.atr),
                    fmt_us(b.atr),
                    if b.t2_p50 == 0 { "sem cliques pela cadeia".to_string() } else if b.t2_p50 < base.map_or(0, |x| x.0) + 62 { "instavel no mesmo patamar".to_string() } else { format!("cadeia p50 {} -> {} us{}", base.map_or(0, |x| x.0), b.t2_p50, if b.ok { "" } else { ", instavel" }) }
                ),
                (Some(a), None) => format!("nenhuma transicao ate {} us (o maior da lista)", fmt_us(a.atr)),
                (None, Some(b)) => format!("ja muda no primeiro atraso ({} us) ou falta o passo do atraso 0", fmt_us(b.atr)),
                _ => String::from("N/A"),
            };
            res.info(
                "varre_orcamento",
                &format!(
                    "{} kHz N={n} bloco {nome}: MEDIDO pela varredura (referencia = atraso 0{}): {medido}; PREVISTO (teto inferido) pelo traco no atraso 0 (folga escrita -> fim do microquadro do quadro posto, us): {}",
                    hz() / 1000,
                    match base { Some((_, true)) => "", Some((_, false)) => ", que ficou INSTAVEL: so a latencia conta", None => ", ausente" },
                    prev.map_or(String::from("N/A (sem traco)"), |o| format!("min {} p1 {}; orcamento da cadeia p1 {} p50 {} (n {})", o.0, o.1, o.2, o.3, o.4))
                ),
            );
            let k = res.lines.len();
            for l in res.lines[k.saturating_sub(2)..].iter() {
                atxt.push_str(l);
                atxt.push_str("\n");
            }
        }
        let _ = grava(&join(out_dir, "atraso.txt"), atxt.as_bytes());
        if ab {
            BLOCO.store(2, Ordering::Relaxed);
        }
    }
    let janela = n as f64 * 1e6 / hz() as f64;
    // piso = ultimo passo estavel ANTES do primeiro instavel (descendo); com `continua` os passos abaixo da falha tambem rodam e sao listados
    let first_bad = out.iter().position(|p| !p.ok);
    let piso = match first_bad {
        Some(0) => None,
        Some(i) => out.get(i - 1),
        None => out.last(),
    };
    if let Some(i) = first_bad {
        let abaixo: Vec<String> = out[i..].iter().map(|p| format!("{} us {}", p.lat, if p.ok { "estavel" } else { "instavel" })).collect();
        res.info("varre_quebra", &format!("modo={modo} N={n}: primeiro passo instavel em {} us; daqui para baixo: {}", out[i].lat, abaixo.join(", ")));
    }
    match piso {
        Some(p) => {
            let falha = first_bad.map(|i| out[i].lat);
            let margem = falha.map_or(String::from("N/A (a varredura chegou ao minimo sem falhar)"), |l| format!("{} us acima do primeiro passo instavel ({l} us)", p.lat - l));
            res.info("varre_piso", &format!("modo={modo} N={n}: menor lead ESTAVEL {} us (efetivo {}); margem {margem}; N/48 = {janela:.0} us", p.lat, p.eff));
            res.info(
                "varre_tabela",
                &format!("modo={modo} N={n} lead_piso_us={} direto_p50={} cadeia_p50={} cadeia_p99={} acr_p50={} jitter_dentro={} transicoes={} falha_em_us={}", p.lat, p.t1_p50, p.t2_p50, p.t2_p99, p.acr_p50, p.jit_dentro, p.trans, falha.map_or(String::from("N/A"), |l| l.to_string())),
            );
        }
        None => res.info("varre_piso", &format!("modo={modo} N={n}: NENHUM lead estavel desde {ini} us (primeiro passo ja instavel)")),
    }
    if let Some(p) = piso {
        // a resposta em uma frase: minimo com a cadeia, e quanto dele e a cadeia (acrescimo medido contra o direto no mesmo lead)
        let d = &p.dec;
        let (pk, co, sw, pr_, wr, sa) = (med_val(&d.pick), med_val(&d.coleta), med_val(&d.sw), med_val(&d.proc_), med_val(&d.wrt), med_val(&d.saida));
        let f1 = |v: Option<u32>| v.map_or(String::from("N/A"), |x| x.to_string());
        res.info(
            "varre_resposta",
            &format!(
                "modo={modo} N={n}: com a cadeia o minimo estavel e {:.2} ms (p50; p99 {:.2} ms; lead {} us); direto no mesmo lead {:.2} ms; acrescimo {:.2} ms = coleta do bloco {} us + software do laco {} us + cadeia {} us + escrita {} us + (fila de saida na volta {} us, idem no direto)",
                p.t2_p50 as f64 / 1000.0,
                p.t2_p99 as f64 / 1000.0,
                p.lat,
                p.t1_p50 as f64 / 1000.0,
                p.acr_p50 as f64 / 1000.0,
                f1(co),
                f1(sw),
                f1(pr_),
                f1(wr),
                f1(sa)
            ),
        );
        let _ = pk;
        res.info("varre_evitavel", &format!("sondagem da fila de saida no piso: {}; o lead minimo estavel ({} us) vs 1 pacote (125 us) e o que ainda se pode espremer", p.fila, p.lat));
    }
    if ab && atrasos.is_empty() {
        // resumo A/B por lead: medianas dos passos fixo x variavel (cada passo ja e um p50 de cliques); diferenca = var - fixo
        let mut leads: Vec<u64> = out.iter().map(|p| p.lat).collect();
        leads.dedup();
        // o resumo A/B vai tambem para <pasta>/ab.txt: o resultado.txt da varredura A/B passa dos 16 KB que o `grep` do sh le
        let mut abtxt = String::new();
        for l in leads {
            let med = |bm: usize, f: &dyn Fn(&PassoLead) -> u32| {
                let mut v: Vec<u32> = out.iter().filter(|p| p.lat == l && p.bm == bm && p.ok && !p.aq).map(|p| f(p)).collect();
                v.sort_unstable();
                if v.is_empty() { None } else { Some(v[v.len() / 2]) }
            };
            let txt = |o: Option<u32>| o.map_or(String::from("N/A"), |x| x.to_string());
            let dif = |a: Option<u32>, b: Option<u32>| match (a, b) { (Some(a), Some(b)) => format!("{:+}", b as i64 - a as i64), _ => String::from("N/A") };
            let (c0, c1) = (med(0, &|p| p.t2_p50), med(1, &|p| p.t2_p50));
            let (a0, a1) = (med(0, &|p| p.acr_p50), med(1, &|p| p.acr_p50));
            let (d0, d1) = (med(0, &|p| p.t1_p50), med(1, &|p| p.t1_p50));
            let est = |bm: usize| format!("{}/{}", out.iter().filter(|p| p.lat == l && p.bm == bm && p.ok && !p.aq).count(), out.iter().filter(|p| p.lat == l && p.bm == bm && !p.aq).count());
            // diferencas PAREADAS S2 - S1 por par (o efeito e quantizado em 125 us: a mediana de poucos pares nao o descreve; conte os pares)
            let mut pares_txt = Vec::new();
            for r in 1..=out.iter().map(|p| p.par).max().unwrap_or(0) {
                let a = out.iter().find(|p| p.lat == l && p.par == r && p.bm == 0 && !p.aq);
                let b = out.iter().find(|p| p.lat == l && p.par == r && p.bm == 1 && !p.aq);
                if let (Some(a), Some(b)) = (a, b) {
                    let ok = a.ok && b.ok;
                    pares_txt.push(format!(
                        "par {r} ({}): cadeia {:+} acrescimo {:+} direto {:+}{}",
                        if out.iter().position(|p| core::ptr::eq(p, a)) < out.iter().position(|p| core::ptr::eq(p, b)) { "S1 S2" } else { "S2 S1" },
                        b.t2_p50 as i64 - a.t2_p50 as i64,
                        b.acr_p50 as i64 - a.acr_p50 as i64,
                        b.t1_p50 as i64 - a.t1_p50 as i64,
                        if ok { "" } else { " (instavel)" }
                    ));
                }
            }
            res.info(
                "varre_ab",
                &format!(
                    "lead {l} us N={n}: fixo (S1) cadeia p50 {} acrescimo p50 {} direto p50 {} estaveis {}; variavel (S2) cadeia p50 {} acrescimo p50 {} direto p50 {} estaveis {}; S2 - S1 (diferenca das medianas): cadeia {} us, acrescimo {} us; pareado S2 - S1 (us): {}",
                    txt(c0), txt(a0), txt(d0), est(0), txt(c1), txt(a1), txt(d1), est(1), dif(c0, c1), dif(a0, a1), if pares_txt.is_empty() { String::from("N/A") } else { pares_txt.join("; ") }
                ),
            );
            if let Some(l) = res.lines.last() {
                abtxt.push_str(l);
                abtxt.push_str("\n");
            }
        }
        let _ = grava(&join(out_dir, "ab.txt"), abtxt.as_bytes());
        BLOCO.store(2, Ordering::Relaxed);
    }
    res.check("varre_piso_achado", piso.is_some(), &format!("nenhum passo estavel a partir de {ini} us: o ponto de partida ja falha"));
    out
}

fn vivo(out: &str, extra: &[String], lat_us: u32) {
    let secs: u64 = extra.iter().find_map(|a| a.strip_prefix("secs=")).and_then(|v| v.parse().ok()).unwrap_or(20u64).clamp(5, 120); // ate 120 s (P1 de docs/DSP_BLOCO_VARIAVEL.md: 60 s por guarda)
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    // vigia: arma antes de qualquer coisa que possa prender
    let ob = out.as_bytes();
    let ol = ob.len().min(128);
    for (i, b) in ob[..ol].iter().enumerate() {
        WD_OUT[i].store(*b, Ordering::Relaxed);
    }
    WD_OUT_LEN.store(ol, Ordering::Relaxed);
    WD_SECS.store(secs as usize, Ordering::Relaxed);
    WD_PHASE.store(0, Ordering::Relaxed);
    WD_T0.store(ulib::uptime_ms() as usize, Ordering::Relaxed);
    let _ = ulib::thread::spawn(&WD_STACK, vivo_vigia, 0);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let mut ib = vec![0u8; 2048];
    let before = ulib::audio_info(&mut ib).to_string();
    let finish = |res: Res| {
        WD_PHASE.store(5, Ordering::Relaxed);
        let verdict = if res.total == 0 || res.total == res.pass {
            "OK"
        } else if res.pass == 0 {
            "FALHA"
        } else {
            "PARCIAL"
        };
        let mut text = format!("RESULTADO rig {verdict} {}/{}\n", res.pass, res.total);
        text.push_str(&h46_txt());
        for l in &res.lines {
            text.push_str(l);
            text.push('\n');
        }
        let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
        println!("{}", text.trim_end());
    };
    if before.contains("nenhuma interface") {
        res.info("vivo", "sem aparelho de audio USB ativo: o rig ao vivo nao foi testado");
        finish(res);
        return;
    }
    // `reabre=1` (varredura de aberturas do autoconf, docs/P99_POR_ABERTURA.md): reabre o fluxo USB (reinicio leve, a partir do modo
    // do boot) ANTES de medir, para a chamada nascer numa abertura nova; sem isto a chamada herda a abertura da anterior
    if extra.iter().any(|a| a == "reabre=1") {
        let t0 = ulib::uptime_ms();
        let l = match reiniciar_fluxo(false, String::new(), true) {
            Ok(()) => format!("ok em {} ms", ulib::uptime_ms() - t0),
            Err(e) => format!("FALHOU ({e}) em {} ms", ulib::uptime_ms() - t0),
        };
        res.info("reabre", &l);
        println!("reabre: {l}");
        ulib::sleep(1500);
    }
    if !extra.iter().any(|a| a == "assentar=off") {
        let l = assentar_fluxo();
        res.info("assentar", &l);
        println!("{l}");
    }
    // `passa`: pacote de passa-direto (so ganho e volume; sem NAM nem IR) para medir apenas o round trip
    // `pb`: toca o pacote gerado pelo PluginBoard em /pb (modo LOPS), com NAM e IR de verdade
    let dir = if let Some(d) = pacote_de(extra) {
        d
    } else if extra.iter().any(|a| a == "passa") && ulib::fs::stat("/testes/rig/passa/rig.txt").is_some() {
        String::from("/testes/rig/passa")
    } else if extra.iter().any(|a| a == "pb") && ulib::fs::stat("/pb/rig.txt").is_some() {
        String::from("/pb")
    } else {
        find_package()
    };
    if let Some(e) = extra.iter().find_map(|a| a.strip_prefix("estagio=")).and_then(|v| v.parse::<usize>().ok()) {
        if e == 1 || e == 2 {
            RIG_ALT.store(e, Ordering::Relaxed);
        }
    }
    // /pb completo (ou com a IR) so existe em 16/32/64/128: a IR particiona em potencia de 2 (16..128). Em 48/256/512 diz N/A explicito.
    let ov_blk = BLK_OVERRIDE.load(Ordering::Relaxed);
    let alt_e = RIG_ALT.load(Ordering::Relaxed);
    if extra.iter().any(|a| a == "malha") && dir == "/pb" && alt_e != 1 && matches!(ov_blk, 48 | 256 | 512) {
        res.info("malha_tabela", &format!("modo=pb N={ov_blk} N/A: a IR so aceita 16/32/64/128 (o NAM sozinho sai como modo=pb-nam)"));
        finish(res);
        return;
    }
    let l = match load_package(&dir) {
        Ok(l) if l.boards.iter().any(|b| b.is_some()) => l,
        Ok(_) => {
            res.info("vivo", &format!("nenhum board pronto em {dir}: nada testado"));
            finish(res);
            return;
        }
        Err(e) => {
            res.info("vivo", &format!("pacote de {dir} nao carregou ({e}): nada testado"));
            finish(res);
            return;
        }
    };
    WD_PHASE.store(1, Ordering::Relaxed);
    let (e0, u0) = (num_after_s(&before, "erros "), num_after_s(&before, "underruns "));
    // GUARDA do braco de guarda (bloqueio13, e): `sync=N` com N>>4 = 1/2/3 -> guarda 500/250/125 us (so REDUZ a guarda de 1000 us; 0 = a de sempre)
    let sync_v = extra.iter().find_map(|a| a.strip_prefix("sync=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    let guarda_cod = sync_v >> 4 & 3;
    // bit 6 (64) = GUARDA ZERO (bloqueio14): tardio com lead 0 (`LEAD_PACKETS` = 0, `lead_max` = 0: o audio vai ao 1o pacote depois do `done`)
    let lat_us = if sync_v & 64 != 0 { ulib::audio::LATE_FLAG } else { lat_us };
    let lat_us = match guarda_cod {
        1 => 500 | ulib::audio::LATE_FLAG,
        2 => 250 | ulib::audio::LATE_FLAG,
        3 => 125 | ulib::audio::LATE_FLAG,
        _ => lat_us,
    };
    let mut rig = Rig::new(&dir, l, lat_us);
    if let Some(t) = rig.aviso_midi() {
        res.info("midi_ignorado", &t);
    }
    let ctrl = extra.iter().find_map(|a| a.strip_prefix("ctrl=")).unwrap_or("off").to_string();
    // `instr=0|1|2`: nivel da instrumentacao do laco (padrao 1 = a de sempre); ver `INSTR`
    INSTR.store(extra.iter().find_map(|a| a.strip_prefix("instr=")).and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).min(2), Ordering::Relaxed);
    let cal_ns = calibra_ticks();
    WD_CPU_N.store(0, Ordering::Relaxed);
    WD_CPU_PRE.store(ulib::cpu() as usize, Ordering::Relaxed);
    let t_on_start = ulib::uptime_ms();
    // `nucleo=guarda`: repete rt(false)/rt(true) ate cair no nucleo 2 ANTES da baixa latencia (achado do #0276: no nucleo 3 o laco travava em 43 de 54
    // rodadas); `ordem=lat_antes`: teste de H1 (audio_latency antes de rt(true)). Sem os argumentos, o de sempre (docs/PLANO_MEDIDA_BLOQUEIO.md).
    let guarda: u8 = (extra.iter().any(|a| a == "nucleo=guarda")) as u8;
    let lat_antes = extra.iter().any(|a| a == "ordem=lat_antes");
    let recupera: u64 = extra.iter().find_map(|a| a.strip_prefix("recupera=")).and_then(|v| v.parse().ok()).unwrap_or(0);
    RECUP_US.store(if recupera == 1 { 2000 } else { recupera }, Ordering::Relaxed);
    ESPERA.store(extra.iter().any(|a| a == "partida=espera") as usize, Ordering::Relaxed);
    // `sync=N`: bits 0-1 = sincronia de partida (1 = H1 so 3->2, 2 = H2 so 2->3, 3 = H os dois); bit 2 (4) = disparo 3->2 no regime por WFE+SEV (HW);
    // bit 3 (8) = por LDAXR+WFE sem SEV (HL). (O r.sh so repassa 2 argumentos extras, por isso tudo vai num numero.)
    let sync_raw: u64 = extra.iter().find_map(|a| a.strip_prefix("sync=")).and_then(|v| v.parse().ok()).unwrap_or(0) & 15;
    let sync_mask = sync_raw & 3;
    let esp_modo: u64 = if sync_raw & 4 != 0 { 1 } else if sync_raw & 8 != 0 { 2 } else { 0 };
    ESPERA_MODO.store(esp_modo as usize, Ordering::Relaxed);
    // sempre explicito: modo do kernel (1 WFE+SEV, 2 LDAXR+WFE, 3 = polling, SO MEDIDA: o carimbo da 1a leitura com dado vale para TODOS os bracos) e zera as estatisticas
    // bit 7 (128) do sync= = WFE SEM o evento periodico do timer (rede de seguranca nao essencial: o SEV fica no registrador de evento do nucleo, entao nao ha acordada perdida)
    ulib::audio_soak_ctl(34, (if esp_modo == 0 { 3 } else { esp_modo }) | if sync_v & 128 != 0 { 1 << 8 } else { 0 });
    SYNC_MASK.store(sync_mask as usize, Ordering::Relaxed);
    SYNC_RES[0].store(0, Ordering::Relaxed);
    SYNC_RES[1].store(0, Ordering::Relaxed);
    ulib::audio_soak_ctl(28, sync_mask); // sempre explicito (como a op 27): uma rodada sem `sync=` desliga a sincronia da anterior
    let trava_mede = extra.iter().any(|a| a == "trava=mede"); // mede espera e posse da trava da fila PCM nos 2 lados (kernel: audio_soak_ctl op 27); so mede, nao muda nada
    ulib::audio_soak_ctl(27, trava_mede as u64); // sempre explicito: uma rodada sem `trava=mede` zera e desliga a medida da rodada anterior
    let fora3 = extra.iter().any(|a| a == "nucleo=fora3"); // GH3: sai do nucleo 3 depois de ligar tudo (guarda_fora3)
    rig.on_start_modo(guarda, lat_antes, fora3); // aqui o rig vira rt (cores 2 e 3 reservados): a carga, se pedida, nasce DEPOIS
    WD_CPU_POS.store(ulib::cpu() as usize, Ordering::Relaxed);
    {
        let modo = if fora3 { if lat_antes { "ordem=lat_antes + nucleo=fora3" } else { "padrao + nucleo=fora3" } } else if lat_antes { "ordem=lat_antes (audio_latency ANTES de rt(true))" } else if guarda == 1 { "nucleo=guarda" } else { "padrao (rt(true) e depois audio_latency, sem guarda)" };
        let n = GUARDA_TENT.load(Ordering::Relaxed);
        let trilha: Vec<String> = (0..n.min(GUARDA_TRILHA.len())).map(|i| format!("{}", GUARDA_TRILHA[i].load(Ordering::Relaxed))).collect();
        let fim = match GUARDA_OK.load(Ordering::Relaxed) { 1 => if fora3 { "saiu do nucleo 3 (ou ja nao estava nele)" } else { "caiu no nucleo 2" }, 0 => "ESGOTOU as tentativas (segue no nucleo atual)", _ => "guarda nao usada" };
        res.info("vivo_guarda", &format!("{} | modo {modo}; tentativas {n} (nucleo visto a cada uma: {}); {fim}; nucleo depois de ligar tudo {}", hms(ulib::uptime_ms()), trilha.join(","), ulib::cpu()));
        if guarda == 1 && !lat_antes {
            res.check("vivo_guarda_nucleo2", GUARDA_OK.load(Ordering::Relaxed) == 1, &format!("a guarda nao conseguiu o nucleo 2 em {GUARDA_MAX} tentativas"));
        }
    }
    WD_PHASE.store(2, Ordering::Relaxed);
    let (ctrl_thread, mut deck_laco) = ctrl_inicia(&ctrl);
    let mut laco_ctrl_voltas = 0u64;
    // ---- variantes EXPERIMENTAIS de ablacao (plano de bloqueios, fase 2): so com o argumento explicito; sem ele o vivo e o de sempre ----
    // `aquece=1` (K1): poe 1 bloco de silencio na saida ANTES do laco, para a alocacao do buffer PCM (1a escrita do boot) nao cair na 1a volta
    // (custo: +1 bloco de silencio na fila = +1 bloco de latencia fixa; so no experimento). `kexp=N` (kernel com `exp_ablacao`): bit 0 = sonda
    // q_probe desligada, bit 1 = fila PCM SPSC sem trava. `aquece_dsp=S`: S segundos de laco antes de medir (caches, paginas, NAM/IR aquecidos).
    let kexp: u32 = extra.iter().find_map(|a| a.strip_prefix("kexp=")).and_then(|v| v.parse().ok()).unwrap_or(0);
    if kexp != 0 {
        ulib::audio_soak_ctl(40, kexp as u64);
        let mut kb = vec![0u8; 2048];
        let st = ulib::audio_info(&mut kb).to_string();
        let lin = st.lines().find(|l| l.contains("exp_ablacao")).map(|l| l.trim().to_string());
        res.info("vivo_kexp", &format!("{} | kexp={kexp}: {}", hms(ulib::uptime_ms()), lin.clone().unwrap_or_else(|| String::from("kernel SEM exp_ablacao"))));
        res.check("vivo_kexp_ok", lin.is_some(), "kexp pedido, mas o kernel nao foi compilado com exp_ablacao (pacote experimental errado)");
    }
    if extra.iter().any(|a| a == "aquece=1") {
        let z = vec![0i32; 2 * blk()];
        let ta = ticks();
        let ac = ulib::audio_write(&z);
        res.info("vivo_aquece_k1", &format!("{} | escrita de aquecimento ({} quadros aceitos de {}): {:.2} us (a 1a do boot paga a alocacao do buffer PCM)", hms(ulib::uptime_ms()), ac, blk(), (ticks().wrapping_sub(ta)) as f64 * 1e6 / tick_freq().max(1) as f64));
    }
    let aquece_dsp: u64 = extra.iter().find_map(|a| a.strip_prefix("aquece_dsp=")).and_then(|v| v.parse().ok()).unwrap_or(0).min(60);
    // `fonte=teste`: injeta o sinal de teste (-20 dBFS) na cadeia e deixa a SAIDA MUDA (sem ruido nem realimentacao no loopback)
    let fonte_teste = extra.iter().any(|a| a == "fonte=teste");
    if fonte_teste {
        rig.inject = true;
        rig.mute = true;
    }
    let malha = extra.iter().any(|a| a == "malha");
    if malha {
        rig.gate = true; // so o clique do kernel passa pela cadeia ate a saida
    }
    if malha && extra.iter().any(|a| a == "varre") {
        // aquecimento + dreno antes da varredura (a 1a volta paga custos de primeira vez que virariam degrau na fila de saida)
        let aq = ticks();
        rig.on_tick();
        let aquece_us = (ticks() - aq) * 1_000_000 / tick_freq().max(1);
        rig.drena_entrada();
        res.info(
            "laco_voltas_longas",
            &format!(
                "{}; volta de aquecimento antes do dreno {} us (a varredura mede por passo; voltas longas no laco nao sao listadas aqui)",
                "tela no laco: nao (a tela foi removida do rig; `tela=` e ignorado)",
                aquece_us
            ),
        );
        res.info("varre_taxa", &format!("taxa do fluxo {} Hz, bloco {} amostras = {} us", hz(), blk(), blk() * 1_000_000 / hz()));
        // varredura do lead (docs/RIG.md 13.3): o vigia ganha o tempo de todos os passos
        let n = blk() as u64;
        let ini = extra.iter().find_map(|a| a.strip_prefix("ini=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(((2000 + n * 1_000_000 / hz() as u64) / 125 + 1) * 125);
        let passo = extra.iter().find_map(|a| a.strip_prefix("passo=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(125).max(125);
        let seg = extra.iter().find_map(|a| a.strip_prefix("seg=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(6).clamp(3, 30);
        let modos = if BLOCO.load(Ordering::Relaxed) == 2 { 2 } else { 1 };
        let n_atr = lista_atrasos(extra).map(|v| v.split(',').count());
        let sub = match n_atr {
            // varredura do atraso: aquecimento + atrasos x modos + refino x modos
            Some(k) => 1 + (k + extra.iter().find_map(|a| a.strip_prefix("refino=")).and_then(|v| v.parse::<usize>().ok()).unwrap_or(3).min(8)) * modos,
            None if modos == 2 => 2 * extra.iter().find_map(|a| a.strip_prefix("rodadas=")).and_then(|v| v.parse::<usize>().ok()).unwrap_or(2).clamp(1, 8),
            None => 1,
        };
        WD_SECS.store((ini / passo + 2) as usize * sub * (seg as usize + 3) + 30, Ordering::Relaxed);
        WD_T3.store(ulib::uptime_ms() as usize, Ordering::Relaxed);
        WD_PHASE.store(3, Ordering::Relaxed);
        let modo = if dir != "/pb" { "passa" } else if RIG_ALT.load(Ordering::Relaxed) == 1 { "pb-nam" } else { "pb" };
        varre_lead(&mut rig, extra, modo, &mut res, out);
        WD_PHASE.store(4, Ordering::Relaxed);
        rig.on_exit();
        finish(res);
        return;
    }
    let carga = extra.iter().any(|a| a == "carga");
    let mut pids = [0u64; 2];
    if carga {
        for p in pids.iter_mut() {
            *p = ulib::spawn("/bin/rig", &format!("spin {}", secs + 3)).unwrap_or(0);
        }
        ulib::sleep(300);
    }
    let mut rd = [0i32; 1024];
    while let Some(n) = ulib::capture::read(&mut rd) {
        if n == 0 {
            break;
        }
    }
    if malha {
        ulib::audio_soak_ctl(12, 1); // o motor do kernel le a captura por um cursor proprio (o rig segue lendo pelo dele)
        ulib::audio_soak_ctl(0, 200); // um clique a cada 200 ms
    }
    // aquecimento: a 1a volta paga custos de primeira vez (QEMU: ~3 ms) que virariam degrau; ela roda ANTES do dreno
    let aq = ticks();
    rig.on_tick();
    let aquece_us = (ticks() - aq) * 1_000_000 / tick_freq().max(1);
    if aquece_dsp > 0 {
        let ta = ulib::uptime_ms();
        while ulib::uptime_ms() - ta < aquece_dsp * 1000 {
            rig.on_tick();
        }
        // o que o aquecimento acumulou nao conta na medida
        rig.hist = Hist::new();
        rig.hist_r = Hist::new();
        rig.hist_w = Hist::new();
        rig.w_np = 0;
        rig.tot_blocks = 0;
        rig.tot_work = 0;
        rig.tot_worst = 0;
        rig.viol = 0;
        rig.viol_curta = 0;
        rig.viol_mf = 0;
        rig.lost_in = 0;
        rig.lost_out = 0;
        *rig.fase = Fase::new();
    }
    rig.drena_entrada();
    let mut qb = vec![0u8; 256];
    let _ = ulib::audio_soak_text(15, &mut qb); // zera a sonda da fila de saida
    let t0 = ulib::uptime_ms();
    rig.t_laco = t0;
    rig.degraus.clear();
    WD_T3.store(ulib::uptime_ms() as usize, Ordering::Relaxed);
    WD_PHASE.store(3, Ordering::Relaxed);
    let trava = extra.iter().any(|a| a == "trava=teste"); // so para testar o vigia: o laco prende depois de 3 s
    // maiores voltas do laco (sonda do degrau: quanto tempo o rig ficou sem ler a captura, e quando)
    let fq = tick_freq().max(1);
    let mut voltas: Vec<(u64, u64, u8)> = Vec::new(); // (us desde o inicio, duracao us, nucleo ao fim da volta)
    let tk0 = ticks();
    let mut prox_s = 0u64; // proximo segundo de laco a amostrar o nucleo
    // log das voltas dos primeiros 100 ms (GH2: a perda de entrada do b6 nasce aqui): so entram as voltas em que algo muda (nucleo, volta > 300 us,
    // acumulo, perda). (us desde o inicio, nucleo, duracao us, maior acumulo us, perdas de entrada)
    let mut log100: Vec<(u64, u8, u64, u64, u64, u64)> = Vec::new();
    let mut nv100 = 0u64;
    let mut ult100 = (9u8, 0u64, 0u64);
    let mut rd_ant = RD_N.load(Ordering::Relaxed);
    // atraso na saida ao longo da rodada: audio escrito pelo rig e ainda nao tocado, RELATIVO ao inicio do laco (um salto fixo = latencia que nao se recupera)
    let mut ib2 = vec![0u8; 2048];
    let esc0 = rig.ig.escritos as i64;
    let toc0 = num_after_s(&ulib::audio_info(&mut ib2).to_string(), "quadros tocados ") as i64;
    marca_init(6);
    let mut prox_a = 50u64;
    let mut a_frente: Vec<(u64, i64)> = Vec::new();
    // fila de saida ABSOLUTA (HB, bloqueio10): a sonda do kernel (op 15: audio a frente do ultimo pacote concluido `anel` + esperando na fila PCM)
    // lida a cada 10 ms nos primeiros 500 ms e a cada 1 s depois; cada leitura zera a sonda, entao o agregado da rodada e refeito aqui.
    // (t ms, n voltas da thread de audio na janela, anel min, anel media, anel max, pcm min, pcm media, pcm max) em us
    let mut prox_q = 10u64;
    let mut q_amostras: Vec<(u64, u64, u64, u64, u64, u64, u64, u64)> = Vec::new();
    let mut q_agg = (0u64, u64::MAX, 0u64, 0u64, u64::MAX, 0u64, 0u64); // (n, anel min, anel soma, anel max, pcm min, pcm soma, pcm max)
    // por amostra (10 ms ate 500 ms, 1 s depois): (t ms, quadros lidos da captura, fila de entrada do rig em quadros, quadros escritos pelo rig, entrada do kernel media, max, tocados, silencio inventado)
    let mut s3: Vec<(u64, u64, u64, u64, u64, u64, u64, u64)> = Vec::new();
    let mut marcos_txt: Option<String> = None;
    let mut fim_txt: Option<String> = None; // op 26 de novo ao fim da rodada (a trava da rodada inteira)
    let mut estagio_txt: Option<String> = None; // op 10 (carimbos do fluxo no boot), lida junto com os marcos // marcos do kernel (op 26), lidos UMA vez aos ~600 ms (antes de qualquer set_latency de saida)
    let mut mb26 = vec![0u8; 2048];
    while ulib::uptime_ms() - t0 < secs * 1000 {
        let va = ticks();
        rig.on_tick();
        // ctrl=laco: o comportamento antigo (teclado e D6 consultados em toda volta do laco do audio)
        laco_ctrl_voltas += ctrl_laco(&mut deck_laco) as u64;
        let dv = (ticks() - va) * 1_000_000 / fq;
        if dv > 700 && voltas.len() < 24 {
            voltas.push(((va - tk0) * 1_000_000 / fq, dv, ulib::cpu() as u8));
        }
        let tu = (va - tk0) * 1_000_000 / fq;
        if tu < 100_000 {
            nv100 += 1;
            let c = ulib::cpu() as u8;
            let (iq, pl) = (rig.inq_max as u64 * 1_000_000 / hz() as u64, rig.lost_in as u64);
            let q = RD_N.load(Ordering::Relaxed).wrapping_sub(rd_ant); // quadros lidos da captura nesta volta (normal: ~24 a 48 kHz)
            if log100.len() < 96 && (c != ult100.0 || dv > 700 || iq != ult100.1 || pl != ult100.2 || q > 100) {
                log100.push((tu, c, dv, iq, pl, q));
            }
            ult100 = (c, iq, pl);
        }
        rd_ant = RD_N.load(Ordering::Relaxed);
        if trava && ulib::uptime_ms() - t0 > 3000 {
            loop {
                core::hint::spin_loop();
            }
        }
        WD_BLOCKS.store(rig.tot_blocks as usize, Ordering::Relaxed);
        WD_LOST.store((rig.lost_in + rig.lost_out) as usize, Ordering::Relaxed);
        let it = WD_ITER.fetch_add(1, Ordering::Relaxed);
        WD_LASTMS.store(ulib::uptime_ms() as usize, Ordering::Relaxed);
        if it % 64 == 0 {
            WD_CORES.fetch_or(1 << (ulib::cpu().min(7) as usize), Ordering::Relaxed);
        }
        amostra_cpu_s(&mut prox_s, t0);
        let el = ulib::uptime_ms() - t0;
        if el >= prox_a && a_frente.len() < 128 {
            let toc = num_after_s(&ulib::audio_info(&mut ib2).to_string(), "quadros tocados ") as i64;
            let d = (rig.ig.escritos as i64 - esc0) - (toc - toc0);
            a_frente.push((el, d * 1_000_000 / hz() as i64));
            prox_a = if el < 1000 { el / 100 * 100 + 100 } else { el / 1000 * 1000 + 1000 };
        }
        if el >= prox_q && q_amostras.len() < 170 {
            let qt = ulib::audio_soak_text(15, &mut qb).to_string();
            if let Some(q) = parse_fila_q(&qt) {
                q_agrega(&mut q_agg, q);
                q_amostras.push((el, q.0, q.1, q.2, q.3, q.4, q.5, q.6));
                let x = parse_fila_x(&qt);
                s3.push((el, RD_N.load(Ordering::Relaxed), rig.inq.len() as u64, rig.ig.escritos, x.1, x.2, x.3, x.4));
            }
            prox_q = if el < 500 { el / 10 * 10 + 10 } else { el / 1000 * 1000 + 1000 };
        }
        if el >= 600 && marcos_txt.is_none() {
            marcos_txt = Some(ulib::audio_soak_text(26, &mut mb26).to_string());
            let mut b10 = vec![0u8; 3072];
            estagio_txt = Some(ulib::audio_soak_text(10, &mut b10).to_string());
        }
    }
    fim_txt = Some(ulib::audio_soak_text(26, &mut mb26).to_string());
    WD_PHASE.store(4, Ordering::Relaxed);
    let cpu_fim = ulib::cpu();
    ctrl_encerra(ctrl_thread, deck_laco.take());
    if let Some(q) = parse_fila_q(ulib::audio_soak_text(15, &mut qb)) {
        q_agrega(&mut q_agg, q);
    }
    let fila_saida = fila_q_texto(&q_agg);
    let tela_txt = format!(
        "{}; volta de aquecimento antes do dreno {} us",
        "tela no laco: nao (a tela foi removida do rig; `tela=` e ignorado)",
        aquece_us
    );
    let voltas_txt: Vec<String> = voltas.iter().map(|&(t, d, c)| format!("{} ms: {} us [nucleo {}]", t / 1000, d, c)).collect();
    let mut pares = String::new();
    if malha {
        ulib::audio_soak_ctl(1, 0);
        let mut pb = vec![0u8; 32768];
        pares = ulib::audio_soak_text(13, &mut pb).to_string();
        ulib::audio_soak_ctl(12, 0);
    }
    // le o estado ANTES de sair (on_exit zera o modo e as estatisticas da thread de audio)
    let after = ulib::audio_info(&mut ib).to_string();
    let (lost_in, lost_out, blocks, work, worst) = (rig.lost_in, rig.lost_out, rig.tot_blocks, rig.tot_work, rig.tot_worst);
    let pre_peak = rig.pre_peak;
    let (clip, out_samples) = (rig.clip, rig.out_samples);
    let linhas_instr = rig.instr_linhas(secs, cal_ns); // antes de os histogramas serem retirados do rig
    let (hist, viol) = (core::mem::replace(&mut rig.hist, Hist::new()), rig.viol);
    let (hist_r, hist_w) = (core::mem::replace(&mut rig.hist_r, Hist::new()), core::mem::replace(&mut rig.hist_w, Hist::new()));
    let click_log = core::mem::take(&mut rig.click_log);
    let degraus = core::mem::take(&mut rig.degraus);
    rig.t_laco = 0;
    rig.on_exit();
    if kexp != 0 {
        ulib::audio_soak_ctl(40, 0); // variantes experimentais desligadas ao fim da rodada
    }
    for p in pids {
        if p != 0 {
            ulib::wait(p);
        }
    }
    let f = tick_freq() as f64;
    let (de, du) = (num_after_s(&after, "erros ").saturating_sub(e0), num_after_s(&after, "underruns ").saturating_sub(u0));
    let gap = num_after_s(&after, "maior intervalo entre voltas ");
    let big = num_after_s(&after, "acima de 20 ms: ");
    let gaps5 = num_after_s(&after, "acima de 5 ms: ");
    let budget = blk() as f64 * 1e6 / hz() as f64;
    let (avg_us, worst_us) = if blocks > 0 { (work as f64 * 1e6 / f / blocks as f64, worst as f64 * 1e6 / f) } else { (0.0, 0.0) };
    let lat_txt = if lat_us == 0 { "58 ms normal".to_string() } else { format!("{:.3} ms{}", (lat_us & !ulib::audio::LATE_FLAG) as f32 / 1000.0, if lat_us & ulib::audio::LATE_FLAG != 0 { " tardio" } else { " atual" }) };
    res.info("vivo_config", &format!("{secs} s, pacote {dir}, taxa {} Hz, bloco {} amostras, adiantamento {lat_txt}{}", hz(), blk(), if carga { ", com 2 processos de carga" } else { "" }));
    res.info("vivo_custo", &format!("{blocks} blocos, medio {avg_us:.1} us ({:.1}% do bloco), pior {worst_us:.1} us ({:.1}%)", 100.0 * avg_us / budget, 100.0 * worst_us / budget));
    res.check("vivo_blocos", blocks > 0, "nenhum bloco processado (a captura nao entregou amostras?)");
    if fonte_teste {
        res.info("vivo_fonte", "sinal de teste interno (serra + ruido, ~-20 dBFS) na cadeia; saida muda");
        res.check("vivo_cadeia_sinal", pre_peak > 1e-4, &format!("a saida da cadeia ficou muda (pico {pre_peak:.5}): o DSP nao produziu som com sinal na entrada"));
        res.info("vivo_pico_cadeia", &format!("{pre_peak:.4} ({:.1} dBFS)", ulib::audio::dbfs((pre_peak * 8_388_607.0) as u32)));
        res.check("vivo_custo_com_sinal", avg_us > 5.0, &format!("custo medio {avg_us:.1} us: baixo demais para NAM/IR rodando de verdade"));
    }
    res.info("vivo_clip", &format!("{clip} de {out_samples} amostras de saida acima de 0 dBFS antes do corte duro (pico da cadeia {pre_peak:.3}{}); a saida fisica satura nelas, sem limitador", if clip == 0 { ", sem saturacao" } else { "" }));
    res.info(
        "acumulo_entrada",
        &format!(
            "maior acumulo na fila de entrada do rig {} us (1 bloco = {} us; acima de 1 bloco o rig ficou atrasado e o atraso vira latencia fixa: nao ha recuperacao)",
            rig.inq_max * 1_000_000 / hz(),
            blk() * 1_000_000 / hz()
        ),
    );
    {
        // cada degrau e um atraso do laco (a captura acumulou, os blocos sairam de uma vez) que fica para sempre na fila PCM: a latencia so sobe
        let dg: Vec<String> = degraus.iter().map(|&(t, q)| format!("{} ms: {} us", t, q as u64 * 1_000_000 / hz() as u64)).collect();
        res.info(
            "laco_voltas_longas",
            &format!(
                "{tela_txt}; voltas do laco do rig acima de 700 us (uma volta normal = 0,5 ms de leitura + MIDI [+ tela a cada 500 ms]; instante desde o inicio -> duracao; o rig nao leu a captura nesse tempo): {}",
                if voltas_txt.is_empty() { String::from("nenhuma") } else { voltas_txt.join("; ") }
            ),
        );
        res.info(
            "acumulo_degraus",
            &format!(
                "subidas do acumulo de entrada acima de 2 blocos durante o laco (instante desde o inicio -> atraso que passa a ficar na fila de saida): {}",
                if dg.is_empty() { String::from("nenhuma") } else { dg.join("; ") }
            ),
        );
    }
    {
        let m: Vec<u64> = RD_MOD.iter().map(|x| x.load(Ordering::Relaxed)).collect();
        let tot: u64 = m.iter().sum();
        let n = blk() as u64;
        res.info(
            "fase_bloco_pacote",
            &format!(
                "bloco {n} amostras = {} pacote(s) de 6 quadros ({}): leituras da captura por quadros mod 6 = [{} {} {} {} {} {}] de {tot} ({} quadros); fase do bloco no pacote (blocos x N mod 6) fixa em 0 so se N for multiplo de 6 e o 1o bloco abrir em fronteira de pacote",
                if n % 6 == 0 { format!("{}", n / 6) } else { format!("{:.2}", n as f64 / 6.0) },
                if n % 6 == 0 { "ALINHADO" } else { "NAO alinhado" },
                m[0], m[1], m[2], m[3], m[4], m[5], RD_N.load(Ordering::Relaxed)
            ),
        );
    }
    {
        let mut d = String::new();
        for (q, c) in RD_HIST.iter().enumerate() {
            let c = c.load(Ordering::Relaxed);
            if c > 0 {
                d.push_str(&format!("{}{q}:{c}", if d.is_empty() { "" } else { " " }));
            }
        }
        res.info("leituras_dist", &format!("quadros por leitura da captura desde o dreno (quadros:leituras): {}", if d.is_empty() { String::from("N/A") } else { d }));
        res.info("blocos_dist", &format!("bloco {}: quadros por bloco EXECUTADO pela cadeia desde o dreno (quadros:blocos): {}", if bloco_var() { "VARIAVEL (S2)" } else { "fixo (S1)" }, dist_txt(&BL_HIST)));
    }
    res.info("fila_saida", &format!("audio a frente do ultimo pacote concluido (anel) e esperando na fila PCM entre o rig e o anel, amostrado a cada volta da thread de audio: {fila_saida}; dreno da entrada antes do laco: {}", if DRENO.load(Ordering::Relaxed) == 0 { "DESLIGADO (dreno=0)" } else { "ligado" }));
    res.info("vivo_tempos", &format!("antes do laco {} ms (carga do pacote, settle do fluxo, ligar o rig); laco {} ms", (WD_T3.load(Ordering::Relaxed) as u64).saturating_sub(WD_T0.load(Ordering::Relaxed) as u64), ulib::uptime_ms().saturating_sub(WD_T3.load(Ordering::Relaxed) as u64)));
    res.info("vivo_nucleos", &format!("laco do vivo visto nos nucleos (mascara, bit 0 = nucleo 0) {:#06b}; o core 3 e exclusivo da thread de audio", WD_CORES.load(Ordering::Relaxed)));
    {
        let l: Vec<String> = log100.iter().map(|&(t, c, d, q, p, r)| format!("{t}:{c}:{d}:{q}:{p}:{r}")).collect();
        let trocas = log100.windows(2).filter(|w| w[0].1 != w[1].1).count();
        let maior = log100.iter().map(|x| x.2).max().unwrap_or(0);
        res.info(
            "vivo_log100ms",
            &format!(
                "{} voltas nos primeiros 100 ms do laco; {} trocas de nucleo; maior volta {} us; entradas (us desde o inicio:nucleo:volta us:maior acumulo us:perdas de entrada:quadros lidos na volta; so as voltas em que algo muda [nucleo, volta > 700 us, acumulo, perda, leitura > 100 quadros], ate 96): {}",
                nv100,
                trocas,
                maior,
                if l.is_empty() { String::from("nenhuma") } else { l.join(" ") }
            ),
        );
    }
    {
        let l: Vec<String> = a_frente.iter().map(|&(t, d)| format!("{}.{:02}s:{:+}", t / 1000, t % 1000 / 10, d)).collect();
        let (ev, q) = (RECUP_EV.load(Ordering::Relaxed), RECUP_Q.load(Ordering::Relaxed));
        let t1: Vec<String> = (0..(ev as usize).min(RECUP_T.len())).map(|i| format!("{} ms", RECUP_T[i].load(Ordering::Relaxed))).collect();
        res.info(
            "vivo_atraso_por_s",
            &format!(
                "atraso da saida em us (escrito e ainda nao tocado, relativo ao inicio do laco; instante:valor, a cada 100 ms no 1o segundo e depois a cada 1 s): {} | recuperacao (G2): {}; {} evento(s), {} quadros descartados ({} us); instantes: {}",
                l.join(" "),
                if RECUP_US.load(Ordering::Relaxed) == 0 { String::from("desligada") } else { format!("ligada, limiar {} us", RECUP_US.load(Ordering::Relaxed)) },
                ev,
                q,
                q * 1_000_000 / hz() as u64,
                if t1.is_empty() { String::from("nenhum") } else { t1.join(", ") }
            ),
        );
    }
    {
        // M2/M3 (bloqueio10): fila de saida absoluta, janelas de 10 ms ate 500 ms e de 1 s depois (t ms:n voltas do audio:anel min:anel media:pcm media, us)
        let l: Vec<String> = q_amostras.iter().map(|&(t, n, amn, amd, _, _, pmd, _)| format!("{t}:{n}:{amn}:{amd}:{pmd}")).collect();
        res.info(
            "vivo_fila_abs",
            &format!(
                "fila de saida ABSOLUTA (audio a frente do ultimo pacote concluido `anel` + esperando na fila PCM; sonda do kernel lida pelo rig; entrada = instante ms:n voltas da thread de audio na janela:anel min:anel media:pcm media, em us; janelas de 10 ms ate 500 ms e de 1 s depois; a leitura do rig a cada 10 ms e a unica intrusao): {}",
                if l.is_empty() { String::from("nenhuma") } else { l.join(" ") }
            ),
        );
        // HB: o nivel de partida e real? (anel + pcm medios na janela de 0 a 10 ms, 90 a 100 ms, 490 a 500 ms e a ultima; o nivel relativo vem de vivo_atraso_por_s)
        let tot = |x: &(u64, u64, u64, u64, u64, u64, u64, u64)| x.3 + x.6;
        let em = |ms: u64| q_amostras.iter().find(|x| x.0 >= ms).map(|x| format!("{}", tot(x))).unwrap_or_else(|| String::from("N/A"));
        let ult = q_amostras.last().map(|x| format!("{}", tot(x))).unwrap_or_else(|| String::from("N/A"));
        let rel100 = a_frente.iter().find(|x| x.0 >= 100).map(|x| format!("{:+}", x.1)).unwrap_or_else(|| String::from("N/A"));
        let rel_fim = a_frente.last().map(|x| format!("{:+}", x.1)).unwrap_or_else(|| String::from("N/A"));
        let nuc0 = log100.first().map(|x| x.1 as i64).unwrap_or(-1);
        res.info(
            "vivo_partida",
            &format!(
                "HB nivel de partida: nucleo antes de rt(true) {}, depois {}, no 1o instante do laco {}; adiantamento efetivo (anel+pcm medios, us) em ~10 ms {}, ~100 ms {}, ~500 ms {}, ultima janela {}; nivel relativo a t0 (vivo_atraso_por_s) em 0,1 s {} us e no fim {} us",
                WD_CPU_PRE.load(Ordering::Relaxed),
                WD_CPU_POS.load(Ordering::Relaxed),
                nuc0,
                em(10),
                em(100),
                em(490),
                ult,
                rel100,
                rel_fim
            ),
        );
        // P0 (inicializacao): instantes das etapas relativos ao 1o instante do laco (tk0; negativo = antes), com o nucleo em cada uma
        let etapas = ["rt(true) ini", "rt(true) fim", "audio_latency ini", "audio_latency fim", "folga escrita", "dreno feito", "esc0/toc0 lidos"];
        let it: Vec<String> = etapas
            .iter()
            .enumerate()
            .map(|(i, n)| format!("{n} {:+} us [nucleo {}]", (INIT_T[i].load(Ordering::Relaxed) as i64 - tk0 as i64) * 1_000_000 / fq as i64, INIT_C[i].load(Ordering::Relaxed)))
            .collect();
        let prim2 = log100.iter().find(|x| x.1 == 2).map(|x| format!("{} us", x.0)).unwrap_or_else(|| String::from("N/A (nao no 2 nos 100 ms)"));
        res.info(
            "vivo_init_instantes",
            &format!(
                "etapas da inicializacao relativas ao 1o instante do laco (ticks do contador; sem espera nem trava): {}; 1a volta do laco no nucleo 2 em {prim2}; sonda da fila de saida ANTES da folga (n {}, anel media {} us, pcm media {} us)",
                it.join("; "),
                INIT_FILA[0].load(Ordering::Relaxed),
                INIT_FILA[1].load(Ordering::Relaxed),
                INIT_FILA[2].load(Ordering::Relaxed)
            ),
        );
        // bloqueio11: marcos do KERNEL na partida da baixa latencia, relativos ao 1o instante do laco (mesmo contador); negativo = antes
        {
            let mt = marcos_txt.clone().unwrap_or_default();
            let nomes = ["set_latency chamado", "thread de audio viu low", "kpin_audio retornou", "1a volta fixada", "1o fill_late", "1a campainha com pacotes", "1o consumo da fila PCM", "fila PCM vista nao vazia", "1a audio_service concluida", "ultimo sono do modo normal"];
            let l: Vec<String> = (0..nomes.len())
                .map(|i| {
                    let (t, c, v) = marco_k(&mt, i);
                    if t == 0 { format!("{}: nao ocorreu", nomes[i]) } else { format!("{} {:+} us [nucleo {c}, v {v}]", nomes[i], (t as i64 - tk0 as i64) * 1_000_000 / fq as i64) }
                })
                .collect();
            let esp = if ESPERA.load(Ordering::Relaxed) == 1 { format!("; partida=espera: rig esperou {} ms pelo 1o fill_late ({})", ESPERA_RES[0].load(Ordering::Relaxed), if ESPERA_RES[1].load(Ordering::Relaxed) == 1 { "apareceu" } else { "ESGOTOU 500 ms" }) } else { String::new() };
            res.info("vivo_marcos_kernel", &format!("marcos de kernel da partida (cntpct, sem trava; v: 1 = us desde o ultimo sono, 4 = quadros na fila PCM, 5 = pacotes no anel, 6 = quadros levados, 7 = us na fila PCM, 8 = 1 se fez algo): {}{esp}", l.join("; ")));
        }
        {
            let mut eb2 = vec![0u8; 2048];
            let t = ulib::audio_soak_text(35, &mut eb2).to_string();
            ulib::audio_soak_ctl(34, 0); // desliga o evento do timer (no nucleo de quem chama) e o carimbo
            res.info("vivo_espera", &format!("disparo 3->2 no regime: {t}; (despertar = do inicio da publicacao do lote pela thread USB ate o rig ter o 1o dado na mao, medido na leitura da captura em TODOS os bracos; por_prazo = a espera acabou por prazo de ~50 us, sem dado; H-EVSTREAM-HW: se o intervalo entre acordadas for ~4,7 us o timer acorda; se so 1 acordada por lote, so o SEV acorda)"));
            // CSV por clique (bloqueio13, H-USB-FASE / onde estao os ~1,5 ms): escrita -> saida submetida -> captura -> deteccao
            let mut cb = vec![0u8; 24 * 1024];
            let csv = ulib::audio_soak_text(36, &mut cb).to_string();
            if csv.lines().count() > 1 {
                let _ = grava0(&join(out, "cliques.csv"), csv.as_bytes());
                res.info("vivo_cliques_csv", &format!("{} cliques exportados em cliques.csv (seq,res,tw_us,tw_ts_us,tw_tc_us,tw_td_us)", csv.lines().count() - 1));
            }
        }
        // bloqueio12: sincronia de partida entre os nucleos 3 e 2 (so aparece com `sync=`; instantes relativos ao 1o instante do laco)
        if SYNC_MASK.load(Ordering::Relaxed) != 0 {
            let mt = fim_txt.clone().or_else(|| marcos_txt.clone()).unwrap_or_default();
            let nm = ["PRONTO_OUT (1a volta completa fixada no nucleo 3)", "PRONTO_IN (1a captura valida depois do PRONTO_OUT)", "PRIME (rig: silencio escrito e dreno feito)"];
            let l: Vec<String> = (0..3)
                .map(|i| {
                    let (t, c, v) = marco_k(&mt, 12 + i);
                    let _ = v;
                    if t == 0 { format!("{}: nao ocorreu", nm[i]) } else { format!("{} {:+} us [nucleo {c}]", nm[i], (t as i64 - tk0 as i64) * 1_000_000 / fq as i64) }
                })
                .collect();
            let m = SYNC_MASK.load(Ordering::Relaxed);
            res.info(
                "vivo_sincronia",
                &format!(
                    "sincronia sync={m} ({}): o rig esperou o estado {} us, epoca {} ({}; guarda-corpo de 500 ms so detecta falha, nao ha espera fixa); {}; a thread USB so consome a PCM depois do PRIME: {}; descarte do dreno antes do laco e o de sempre (so amostras anteriores ao laco)",
                    match m { 1 => "H1: so 3->2, o rig espera PRONTO_IN", 2 => "H2: so 2->3, o pedido e aplicado pela thread, o rig espera PRONTO_OUT e declara PRIME", _ => "H: nos dois sentidos" },
                    SYNC_RES[0].load(Ordering::Relaxed),
                    SYNC_RES[2].load(Ordering::Relaxed),
                    if SYNC_RES[1].load(Ordering::Relaxed) == 1 { "estado chegou" } else { "ESGOTOU" },
                    l.join("; "),
                    if m & 2 != 0 { "sim" } else { "nao (H1)" }
                ),
            );
            res.check("vivo_sincronia_estado", SYNC_RES[1].load(Ordering::Relaxed) == 1, "o estado de sincronia chegou antes do guarda-corpo de 500 ms");
        }
        // bloqueio11 (diretriz do usuario): os 14 eventos da sequencia de partida com o MESMO contador, o estado IN/DSP/OUT Ready e a evolucao das filas
        {
            let mt = marcos_txt.clone().unwrap_or_default();
            let et = estagio_txt.clone().unwrap_or_default();
            let rel = |t: u64| (t as i64 - tk0 as i64) * 1_000_000 / fq as i64;
            let m48 = |k: &str| num_chave(&et, k) & 0xFFFF_FFFF_FFFF; // carimbos do fluxo: cntpct nos 48 bits baixos (mf nos altos)
            let fr = num_chave(&mt, "freq=");
            let nota = if fr != 0 && fr != fq as u64 { format!(" [ATENCAO: freq do kernel {fr} diferente da do rig {fq}]") } else { String::new() };
            let ev_k = |i: usize| marco_k(&mt, i);
            let ev_s = |t: u64, c: String, nome: &str| if t == 0 { format!("{nome}: nao ocorreu") } else { format!("{nome} {:+} us [{c}]", rel(t)) };
            let (k4, k5, k6, k10, k11) = (ev_k(4), ev_k(5), ev_k(6), ev_k(10), ev_k(11));
            let ln = |k: (u64, u64, u64), nome: &str| ev_s(k.0, format!("nucleo {}", k.1), nome);
            let rg = |i: usize, nome: &str| ev_s(RIG_T[i].load(Ordering::Relaxed), format!("nucleo {}", RIG_C[i].load(Ordering::Relaxed)), nome);
            let it = |i: usize, nome: &str| ev_s(INIT_T[i].load(Ordering::Relaxed), format!("nucleo {}", INIT_C[i].load(Ordering::Relaxed)), nome);
            let l = vec![
                ev_s(num_chave(&mt, "thread_t0="), String::from("boot"), "1 init da thread USB (boot)"),
                ev_s(m48("t_cap_db="), String::from("fluxo"), "2 prep USB IN: 1a campainha da captura (boot)"),
                ev_s(m48("t_out_db="), String::from("fluxo"), "3 prep USB OUT: 1a campainha da saida (boot)"),
                ln(k10, "4 1a captura valida apos set_latency (e 5: 1a escrita na fila de entrada, mesma volta de on_cap)"),
                it(0, "6 init do rig: inicio de on_start_modo"),
                it(1, "7 rt(true) concluido"),
                rg(0, "8 1a leitura da fila de entrada pelo rig"),
                rg(1, "9 1o processamento (bloco)"),
                it(4, "10a 1a escrita na fila PCM: folga de SILENCIO"),
                rg(2, "10b 1a escrita REAL na fila PCM (laco)"),
                ln(k6, "11 1a leitura da fila PCM pela thread USB (1o consumo com quadros)"),
                ln(k5, "12 1a submissao USB OUT (campainha com pacotes novos)"),
                ln(k11, "13 1a conclusao de transferencia OUT (controlador; NAO e reproducao pelo DAC)"),
            ];
            // regime estavel: a 1a janela a partir da qual adiantamento total (anel + pcm) fica a menos de 1000 us do valor final e nao sai mais
            let tot = |x: &(u64, u64, u64, u64, u64, u64, u64, u64)| x.3 + x.6;
            let fim = q_amostras.last().map(tot).unwrap_or(0);
            let est = (0..q_amostras.len()).find(|&i| q_amostras[i..].iter().all(|x| x.1 > 0 && (tot(x) as i64 - fim as i64).abs() < 1000)).map(|i| q_amostras[i].0);
            let est_txt = match est { Some(ms) => format!("14 regime estavel (adiantamento total a menos de 1000 us do final {fim} us, sem sair): a partir de ~{ms} ms"), None => String::from("14 regime estavel: nao atingido (ou janela sem voltas do audio depois dele)") };
            res.info("vivo_sequencia", &format!("sequencia de partida, instantes us relativos ao 1o instante do laco (mesmo cntpct; negativo = antes; 'boot' = do inicio do fluxo, antes desta rodada){nota}: {}; {est_txt}; folga de silencio escrita pelo rig: {} blocos; voltas da thread USB sem rodar audio_service por AUDIO_HOLD: {}", l.join("; "), PRIME.load(Ordering::Relaxed), num_chave(&mt, "hold_voltas=")));
            // H-INOUT PRIMEIRO (diretriz): a assimetria IN x OUT DENTRO do nucleo 3, com o mesmo contador. Boot = carimbos do inicio do fluxo; rodada = marcos depois de set_latency
            {
                let d = |a: u64, b: u64| if a == 0 || b == 0 { String::from("n/d") } else { format!("{:+} us", (b as i64 - a as i64) * 1_000_000 / fq as i64) };
                let (cap_db, out_db, fb_db, cap_ev, out_ev, fb_ev) = (m48("t_cap_db="), m48("t_out_db="), m48("t_fb_db="), m48("t_cap_ev1="), m48("t_out_ev1="), m48("t_fb_ev1="));
                let tt = |t: u64| if t == 0 { String::from("n/d") } else { format!("{:+} us", rel(t)) };
                let (m5, m6, m10, m11, m3, m8) = (ev_k(5).0, ev_k(6).0, ev_k(10).0, ev_k(11).0, ev_k(3).0, ev_k(8).0);
                res.info("vivo_assimetria", &format!(
                    "H-INOUT dentro do nucleo 3 (mesmo contador; relativo ao 1o instante do laco): FLUXO (carimbos do inicio do fluxo; podem ser de antes da rodada): IN prep (1a campainha captura) {}, OUT prep (1a campainha saida) {}, feedback prep {}, IN 1a conclusao {}, OUT 1a conclusao {}, feedback 1a conclusao {}; OUT prep menos IN prep {}; OUT 1a conclusao menos IN 1a conclusao {}. RODADA (depois de set_latency): IN 1a captura valida {}, OUT 1a submissao {}, OUT 1a conclusao {}, 1o consumo da PCM {}; 1a volta fixada {}, 1a audio_service {}; OUT submissao menos IN valida {}; 1o consumo da PCM menos IN valida {}; OUT conclusao menos IN valida {}; GAP_SKIP engoliu {} us na 1a volta depois da troca de modo",
                    tt(cap_db), tt(out_db), tt(fb_db), tt(cap_ev), tt(out_ev), tt(fb_ev), d(cap_db, out_db), d(cap_ev, out_ev),
                    tt(m10), tt(m5), tt(m11), tt(m6), tt(m3), tt(m8), d(m10, m5), d(m10, m6), d(m10, m11), num_chave(&mt, "gap_pulado_us=")));
            }
            // trava da fila PCM (so com `trava=mede`): espera e posse por lado, nos 600 ms da partida e na rodada inteira; ticks do contador convertidos em ns
            if trava_mede {
                let so = |t: &str| t.find(" trava_lado").map(|i| t[i..].trim().to_string()).unwrap_or_else(|| String::from("sem medida"));
                res.info("vivo_trava_pcm", &format!("trava da fila PCM (SpinLock; lado0 = rig escrevendo no nucleo 2, lado1 = thread USB levando quadros no 3, lado2 = thread USB lendo a ocupacao no 3; p99 = limite superior do balde de potencia de 2 de ticks; resolucao 1 tick = {} ns; a propria medida soma 2 leituras do contador por chamada): 0 a 600 ms: {} || rodada inteira: {}", 1_000_000_000 / fq as u64, so(&mt), so(&fim_txt.clone().unwrap_or_default())));
            }
            // prontidao (hipotese de trabalho, a validar): IN = captura valida no kernel E 1a leitura pelo rig; DSP = 1o bloco processado no nucleo 2; OUT = thread em modo tardio (4) E campainha (5) E conclusao (11) E 1o consumo (6)
            let t = |a: u64| if a == 0 { None } else { Some(rel(a)) };
            let in_r = [t(k10.0), t(RIG_T[0].load(Ordering::Relaxed))];
            let dsp_r = t(RIG_T[1].load(Ordering::Relaxed));
            let out_r = [t(k4.0), t(k5.0), t(k11.0), t(k6.0)];
            let maxo = |v: &[Option<i64>]| if v.iter().any(|x| x.is_none()) { None } else { v.iter().flatten().max().copied() };
            let (in_t, out_t) = (maxo(&in_r), maxo(&out_r));
            let f = |x: Option<i64>| x.map(|v| format!("{v:+} us")).unwrap_or_else(|| String::from("nao atingido"));
            let ordem = { let mut o = vec![("IN", in_t), ("DSP", dsp_r), ("OUT", out_t)]; o.retain(|x| x.1.is_some()); o.sort_by_key(|x| x.1); o.iter().map(|x| x.0).collect::<Vec<_>>().join(" < ") };
            res.info("vivo_prontidao", &format!("IN Ready {} (1a captura valida {} e 1a leitura do rig {}); DSP Ready {} (1o bloco processado, nucleo {}); OUT Ready {} (thread em modo tardio {}, campainha {}, conclusao OUT {}, 1o consumo da fila PCM {}); ordem em que ficaram prontos: {}; a 1a volta da thread USB (marco 3) NAO e usada como OUT Ready",
                f(in_t), f(in_r[0]), f(in_r[1]), f(dsp_r), RIG_C[1].load(Ordering::Relaxed), f(out_t), f(out_r[0]), f(out_r[1]), f(out_r[2]), f(out_r[3]), if ordem.is_empty() { String::from("n/d") } else { ordem }));
            // evolucao das filas nos 500 ms: cada 10 ms ate 100 ms, depois cada 50 ms; (anel us, pcm us, entrada do kernel quadros, entrada do rig quadros, lidos da captura, escritos pelo rig, tocados, silencio inventado)
            let (toc_0, sil_0) = s3.first().map(|x| (x.6, x.7)).unwrap_or((0, 0)); // tocados e silencio sao contadores do kernel desde o boot: mostrados relativos a 1a amostra (10 ms)
            let ev: Vec<String> = q_amostras
                .iter()
                .zip(s3.iter())
                .filter(|(q, _)| q.0 <= 100 || (q.0 <= 500 && q.0 % 50 < 10))
                .map(|(q, x)| format!("{}ms[n{} anel{} pcm{} ek{} er{} lidos{} esc{} toc{} sil{}]", q.0, q.1, q.3, q.6, x.4, x.2, x.1, x.3, x.6.saturating_sub(toc_0), x.7.saturating_sub(sil_0)))
                .collect();
            res.info("vivo_evolucao", &format!("evolucao nos 500 ms (n = voltas da thread USB na janela; anel e pcm = us medios; ek = entrada do kernel em quadros; er = fila de entrada do rig em quadros; lidos/esc = quadros ACUMULADOS lidos da captura e escritos pelo rig; toc/sil = quadros acumulados a partir da 1a amostra de 10 ms: tocados (quadros reais tirados da fila PCM; incluem a folga de silencio escrita pelo rig) e silencio INVENTADO pelo kernel por falta de dado): {}", ev.join(" ")));
        }
        // M1/M4: os eventos conhecidos com instante e duracao; o instante do gap do kernel e aproximado pelas janelas de 10 ms em que a thread de audio quase nao deu voltas
        let mut ns: Vec<u64> = q_amostras.iter().filter(|x| x.0 <= 500 && x.0 >= 20).map(|x| x.1).collect();
        ns.sort_unstable();
        let med = if ns.is_empty() { 0 } else { ns[ns.len() / 2] };
        let janelas: Vec<String> = q_amostras.iter().filter(|x| x.0 <= 500 && x.0 >= 20 && x.1 * 2 < med).map(|x| format!("{} ms (n {} contra mediana {med})", x.0, x.1)).collect();
        let trocas: Vec<String> = log100.windows(2).filter(|w| w[0].1 != w[1].1).map(|w| format!("{}->{} em {} us", w[0].1, w[1].1, w[1].0)).collect();
        let grandes: Vec<String> = voltas.iter().filter(|v| v.1 >= 2000).map(|&(t, d, c)| format!("{} ms: {} us [nucleo {}]", t / 1000, d, c)).collect();
        let rec: Vec<String> = (0..(RECUP_EV.load(Ordering::Relaxed) as usize).min(RECUP_T.len())).map(|i| format!("{} ms", RECUP_T[i].load(Ordering::Relaxed))).collect();
        res.info(
            "vivo_eventos",
            &format!(
                "M4 eventos da rodada (instante desde o inicio do laco): inicio no nucleo {nuc0}{}; trocas de nucleo nos 100 ms: {}; voltas do rig >= 2 ms: {}; gap do kernel: maior {gap} us (acima de 5 ms {gaps5}), janelas de 10 ms ate 500 ms sem voltas do audio: {}; recuperacoes (G2): {}",
                if nuc0 == 3 { " (troca do nucleo 3: padrao do evento de perda)" } else { "" },
                if trocas.is_empty() { String::from("nenhuma") } else { trocas.join(", ") },
                if grandes.is_empty() { String::from("nenhuma") } else { grandes.join(", ") },
                if janelas.is_empty() { String::from("nenhuma") } else { janelas.join(", ") },
                if rec.is_empty() { String::from("nenhuma") } else { rec.join(", ") }
            ),
        );
    }
    res.info(
        "vivo_nucleo_por_s",
        &format!(
            "{} (uptime do fim) | nucleo do laco antes de rt(true) {}, depois {}, no fim {}; por segundo de laco: {}",
            hms(ulib::uptime_ms()),
            WD_CPU_PRE.load(Ordering::Relaxed),
            WD_CPU_POS.load(Ordering::Relaxed),
            cpu_fim,
            cpu_por_s_txt()
        ),
    );
    res.info(
        "vivo_ctrl",
        &format!(
            "ctrl={ctrl}: {}",
            ctrl_txt(&ctrl, ctrl_thread, laco_ctrl_voltas)
        ),
    );
    {
        let q = |i: usize| rig.w_prim[i] as f64 * 1e6 / f;
        let n = rig.w_np;
        let resto = if n > 1 { (1..n).map(q).fold(0.0, |a: f64, b| if b > a { b } else { a }) } else { 0.0 };
        res.info(
            "vivo_primeira_escrita",
            &format!(
                "{} | `audio_write` das {n} primeiras escritas da rodada (us): {}; maior das seguintes {resto:.2} us (a 1a de um BOOT aloca ~150 KiB do buffer PCM dentro do spinlock; nas rodadas seguintes do mesmo boot o buffer ja existe)",
                hms(ulib::uptime_ms()),
                (0..n).map(|i| format!("{:.2}", q(i))).collect::<Vec<_>>().join(" ")
            ),
        );
    }
    let _ = t_on_start;
    res.info("vivo_gap_audio", &format!("maior intervalo {gap} us (acima de 5 ms: {gaps5}, acima de 20 ms: {big})"));
    res.check("vivo_sem_gaps_5ms", gaps5 == 0, &format!("a thread de audio ficou parada mais de 5 ms em {gaps5} voltas (maior {gap} us): risco para o audio continuo"));
    let clean = lost_out == 0 && lost_in == 0 && de == 0 && du == 0;
    res.info("vivo_custo_dist", &format!("custo por bloco: {}; violacoes de deadline (bloco acima da janela): {viol}", hist.texto(f as u64)));
    res.info("vivo_syscalls_dist", &format!("syscalls do caminho do audio: leitura da captura (por chamada): {}; escrita da saida `audio_write` (por bloco, inclui o spinlock do PCM): {}", hist_r.texto(f as u64), hist_w.texto(f as u64)));
    for (n, t) in &linhas_instr {
        res.info(n, t);
    }
    if let Some(t) = fj_texto() {
        res.info("vivo_threads", &t);
    }
    if malha {
        malha_analise(&mut res, &pares, &hist, tick_freq(), viol, (lost_in + lost_out) as u64 + de + du, if dir != "/pb" { "passa" } else if alt_e == 1 { "pb-nam" } else if alt_e == 2 { "pb-nam+caixa" } else { "pb" }, &click_log);
    }
    res.check("vivo_sem_perdas", clean, &format!("perdas entrada {lost_in} saida {lost_out}, erros +{de}, underruns +{du}"));
    let verdict = if clean { "CONFIRMADA: o fluxo continuo do rig no modo escolhido ficou sem perdas, erros nem underruns" } else { "NAO CONFIRMADA: houve perdas, erros ou underruns no fluxo continuo (veja vivo_sem_perdas e vivo_gap_audio)" };
    res.info("hipotese_vivo", verdict);
    finish(res);
}

// ---- mapa das portas USB (`rig portas`, docs/AUDIO.md §14) -------------------------------------

/// Porta raiz lida do `usb_list`: controlador ("usbN"), tag ("xhciN@end"), numero, texto do PORTSC e se ha algo conectado.
struct PortSt {
    usb: String,
    tag: String,
    port: u32,
    text: String,
    conn: bool,
}

/// Dispositivo enumerado numa porta raiz, com o contador de relatorios HID (D6).
struct DevSt {
    usb: String,
    tag: String,
    port: u32,
    desc: String,
    reports: u32,
}

/// Posicao fisica numerada pela ORDEM DE CHEGADA do D6 (a ordem em que o usuario o pluga, da porta ao lado do power ate a ponta oposta).
struct Pos {
    usb: String,
    tag: String,
    port: u32,
    speed: String,
    enumerou: bool,
    reports: u32,
    repeticoes: u32,
}

/// Tabela "posicao fisica (ordem do usuario) -> controlador/porta".
fn mapa_text(order: &[Pos]) -> String {
    let mut s = String::from("== MAPA: posicao fisica (ordem em que o D6 foi plugado) -> controlador e porta ==
");
    if order.is_empty() {
        s.push_str("(nenhuma posicao ainda: plugue o D6 na porta ao lado do power)
");
    }
    for (i, p) in order.iter().enumerate() {
        let rep = if p.repeticoes > 0 { format!(" (repetida {}x: mesma porta, nao e posicao nova)", p.repeticoes) } else { String::new() };
        if p.reports > 0 {
            s.push_str(&format!("posicao {} -> {} {} porta {}  VID:PID 3142:0007 (D6)  {}  tecla OK ({} relatorios){rep}
", i + 1, p.usb, p.tag, p.port, p.speed, p.reports));
        } else if p.enumerou {
            s.push_str(&format!("posicao {} -> {} {} porta {}  VID:PID 3142:0007 (D6)  {}  sem tecla (conectou em {} porta {}){rep}
", i + 1, p.usb, p.tag, p.port, p.speed, p.usb, p.port));
        } else {
            s.push_str(&format!("posicao {} -> {} {} porta {}  sem enumerar, sem tecla (conectou em {} porta {}){rep}
", i + 1, p.usb, p.tag, p.port, p.usb, p.port));
        }
    }
    s
}

/// `resultado.txt` incremental (primeira linha `RESULTADO usb_portas OK n/n`): vale mesmo se o prazo cortar o roteiro.
fn write_portas_result(out: &str, order: &[Pos], why: &str) {
    let n = order.len();
    let mut t = format!("RESULTADO usb_portas OK {n}/{n}
INFO situacao: {why}
");
    for l in mapa_text(order).lines().skip(1) {
        t.push_str(&format!("INFO mapa: {l}
"));
    }
    let _ = grava(&join(out, "resultado.txt"), t.as_bytes());
}

fn speed_of(text: &str) -> String {
    text.split("(PORTSC").next().unwrap_or("").trim().to_string()
}

fn parse_usb(txt: &str) -> (Vec<PortSt>, Vec<DevSt>) {
    let mut ports = Vec::new();
    let mut devs = Vec::new();
    for l in txt.lines() {
        let Some(sp) = l.find(' ') else { continue };
        let (usb, rest) = (&l[..sp], l[sp + 1..].trim());
        if !usb.starts_with("usb") || !rest.starts_with("xhci") {
            continue;
        }
        let Some(sp2) = rest.find(' ') else { continue };
        let (tag, body) = (&rest[..sp2], rest[sp2 + 1..].trim());
        if let Some(t) = body.strip_prefix("portas: ") {
            for ent in t.split(" | ") {
                let Some(r) = ent.strip_prefix("p") else { continue };
                let Some(eq) = r.find("=") else { continue };
                let Ok(port) = r[..eq].parse::<u32>() else { continue };
                let text = r[eq + 1..].to_string();
                ports.push(PortSt { usb: usb.to_string(), tag: tag.to_string(), port, conn: !text.starts_with("livre"), text });
            }
        } else if let Some(r) = body.strip_prefix("porta ") {
            let port: u32 = r.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0);
            let desc = r.splitn(2, ": ").nth(1).unwrap_or(r);
            let mark = " [relatorios HID: ";
            let (desc, reports) = match desc.find(mark) {
                Some(i) => {
                    let tail = &desc[i + mark.len()..];
                    let n: u32 = tail.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0);
                    let werr = tail.split("escrita: ").nth(1).map(|s| s.trim_end_matches(']').to_string());
                    let d = match werr {
                        Some(w) => format!("{} (erros de escrita no D6: {w})", &desc[..i]),
                        None => desc[..i].to_string(),
                    };
                    (d, n)
                }
                None => (desc.to_string(), 0),
            };
            devs.push(DevSt { usb: usb.to_string(), tag: tag.to_string(), port, desc, reports });
        }
    }
    (ports, devs)
}

/// `rig portas <pasta> [limite=900]`: mapa das portas USB ao vivo (docs/AUDIO.md §14). NAO tem janela de tempo: espera o usuario.
/// Mostra a tabela de TODAS as portas dos DOIS controladores (PORTSC: conectado/habilitado/velocidade, mesmo se a enumeracao
/// falhar) e, a cada mudanca (conectou, desconectou, enumerou, relatorio do D6), imprime na hora o controlador, a porta e o
/// dispositivo, regravando `portas.txt` a CADA evento. Termina com `q` ou Esc no teclado do Pi 500, ou no limite de seguranca
/// (`limite=` segundos, padrao 900).
fn portas(out: &str, extra: &[String]) {
    let limite: u64 = extra.iter().find_map(|a| a.strip_prefix("limite=")).and_then(|v| v.parse().ok()).unwrap_or(900u64).clamp(30, 3600);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    write_portas_result(out, &[], "iniciado, esperando o D6");
    println!("rig portas: mapa das portas USB, ao vivo (sem contagem: o roteiro ESPERA voce)");
    println!("  Plugue o D6 numa porta, comecando pela que fica AO LADO do conector de energia (power); aperte UMA tecla do D6.");
    println!("  A cada mudanca aparece aqui, na hora, o controlador (usb0/usb1), a porta e o que chegou. Depois passe para a proxima porta.");
    println!("  Para TERMINAR: tecla q ou Esc no teclado do Pi 500 (limite de seguranca: {limite} s).");
    let t0 = ulib::uptime_ms();
    let mut events: Vec<(u64, String)> = Vec::new();
    // (usb, tag, porta, relatorios HID no total)
    let mut d6: Vec<(String, String, u32, u32)> = Vec::new();
    let mut prev_ports: Vec<PortSt> = Vec::new();
    let mut prev_devs: Vec<DevSt> = Vec::new();
    let mut first = true;
    let mut ub = vec![0u8; 24 * 1024];
    let mut ib = vec![0u8; 4096];
    let mut keys = 0u32;
    let mut order: Vec<Pos> = Vec::new();
    // portas ja conectadas na primeira leitura e que NAO sao o D6 (teclado, etc.): nunca viram posicao
    let mut baseline: Vec<(String, u32)> = Vec::new();
    // (tag, porta, instante em que ficou conectada sem enumerar)
    let mut pend: Vec<(String, u32, u64)> = Vec::new();
    let done_why;
    loop {
        let now = ulib::uptime_ms() - t0;
        let txt = ulib::usb_list(&mut ub).to_string();
        let (ports, devs) = parse_usb(&txt);
        let mut new_ev: Vec<String> = Vec::new();
        for p in &ports {
            let changed = match prev_ports.iter().find(|o| o.tag == p.tag && o.port == p.port) {
                Some(o) => o.text != p.text,
                None => true,
            };
            if !changed || (first && !p.conn) {
                continue;
            }
            let has_dev = devs.iter().any(|d| d.tag == p.tag && d.port == p.port);
            let st = if !p.conn {
                format!("porta {} VAZIA ({})", p.port, p.text)
            } else if has_dev {
                format!("porta {} conectada: {}", p.port, p.text)
            } else {
                format!("conectado em {} porta {}, sem enumerar ainda ({})", p.usb, p.port, p.text)
            };
            new_ev.push(format!("{} {}: {st}", p.usb, p.tag));
        }
        for d in &devs {
            match prev_devs.iter().find(|o| o.tag == d.tag && o.port == d.port) {
                None => new_ev.push(format!("{} {} porta {}: ENUMEROU: {}", d.usb, d.tag, d.port, d.desc)),
                Some(o) if o.desc != d.desc => new_ev.push(format!("{} {} porta {}: dispositivo mudou: {}", d.usb, d.tag, d.port, d.desc)),
                Some(o) if d.reports > o.reports => {
                    new_ev.push(format!("{} {} porta {}: >>> D6 enviou relatorio HID (total {}): a tecla chegou por AQUI", d.usb, d.tag, d.port, d.reports));
                }
                _ => {}
            }
            if d.reports > 0 {
                match d6.iter_mut().find(|e| e.1 == d.tag && e.2 == d.port) {
                    Some(e) => e.3 = e.3.max(d.reports),
                    None => d6.push((d.usb.clone(), d.tag.clone(), d.port, d.reports)),
                }
            }
        }
        // posicoes por ordem de chegada
        let n_before = order.len();
        let mut changed_map = false;
        if first {
            for p in ports.iter().filter(|p| p.conn) {
                if !devs.iter().any(|d| d.tag == p.tag && d.port == p.port && d.desc.contains("D6")) {
                    baseline.push((p.tag.clone(), p.port));
                }
            }
        }
        for d in devs.iter().filter(|d| d.desc.contains("D6")) {
            let speed = ports.iter().find(|p| p.tag == d.tag && p.port == d.port).map(|p| speed_of(&p.text)).unwrap_or_default();
            let new_enum = !prev_devs.iter().any(|o| o.tag == d.tag && o.port == d.port);
            match order.iter_mut().find(|q| q.tag == d.tag && q.port == d.port) {
                Some(q) => {
                    if new_enum && !first {
                        q.repeticoes += 1;
                        changed_map = true;
                        new_ev.push(format!("{} {} porta {}: D6 REPLUGADO na mesma porta (repeticao, nao e posicao nova)", d.usb, d.tag, d.port));
                    }
                    if !q.enumerou {
                        q.enumerou = true;
                        changed_map = true;
                    }
                    if d.reports > q.reports {
                        q.reports = d.reports;
                        changed_map = true;
                    }
                    if !speed.starts_with("livre") && !speed.is_empty() {
                        q.speed = speed;
                    }
                }
                None => {
                    order.push(Pos { usb: d.usb.clone(), tag: d.tag.clone(), port: d.port, speed, enumerou: true, reports: d.reports, repeticoes: 0 });
                    new_ev.push(format!("POSICAO {} = {} {} porta {} (o D6 enumerou aqui)", order.len(), d.usb, d.tag, d.port));
                }
            }
        }
        // conectou algo que nao enumerou (e nao e o teclado de antes): vira posicao "sem enumerar" depois de 3 s
        for p in ports.iter().filter(|p| p.conn) {
            let has_dev = devs.iter().any(|d| d.tag == p.tag && d.port == p.port);
            let known = order.iter().any(|q| q.tag == p.tag && q.port == p.port) || baseline.iter().any(|(t, n)| *t == p.tag && *n == p.port);
            if has_dev || known {
                pend.retain(|(t, n, _)| !(*t == p.tag && *n == p.port));
                continue;
            }
            match pend.iter().find(|(t, n, _)| *t == p.tag && *n == p.port) {
                None => pend.push((p.tag.clone(), p.port, now)),
                Some((_, _, since)) if now.saturating_sub(*since) >= 3000 => {
                    order.push(Pos { usb: p.usb.clone(), tag: p.tag.clone(), port: p.port, speed: speed_of(&p.text), enumerou: false, reports: 0, repeticoes: 0 });
                    new_ev.push(format!("POSICAO {} = {} {} porta {} (conectou mas NAO enumerou)", order.len(), p.usb, p.tag, p.port));
                    pend.retain(|(t, n, _)| !(*t == p.tag && *n == p.port));
                }
                _ => {}
            }
        }
        pend.retain(|(t, n, _)| ports.iter().any(|p| p.conn && p.tag == *t && p.port == *n));
        if order.len() != n_before || changed_map {
            changed_map = true;
        }
        for o in &prev_devs {
            if !devs.iter().any(|d| d.tag == o.tag && d.port == o.port) {
                new_ev.push(format!("{} {} porta {}: dispositivo SAIU: {}", o.usb, o.tag, o.port, o.desc));
            }
        }
        // tecla do teclado do Pi 500: q/Esc encerra; as outras so sao registradas (o D6 tambem gera teclas)
        let mut quit = false;
        while let Some(c) = ulib::try_getchar() {
            if c == b'q' || c == 27 {
                quit = true;
                break;
            }
            keys += 1;
            new_ev.push(format!("tecla {c:#04x} recebida pelo sistema (teclado ou D6)"));
        }
        if !new_ev.is_empty() || first {
            for e in &new_ev {
                println!("  +{:>3}.{} s  {e}", now / 1000, (now % 1000) / 100);
                events.push((now, e.clone()));
            }
            // tabela ao vivo de TODAS as portas dos dois controladores
            println!("  --- portas agora (+{}.{} s) ---", now / 1000, (now % 1000) / 100);
            for p in &ports {
                let who = match devs.iter().find(|d| d.tag == p.tag && d.port == p.port) {
                    Some(d) => d.desc.clone(),
                    None if p.conn => String::from("conectado, SEM enumerar"),
                    None => String::new(),
                };
                println!("  {} {} porta {}: {}  {}", p.usb, p.tag, p.port, p.text, who);
            }
            println!("{}", mapa_text(&order).trim_end());
            write_portas_file(out, &events, &ports, &devs, &d6, false);
            let _ = grava(&join(out, "mapa.txt"), mapa_text(&order).as_bytes());
            let _ = grava("/dados/testes/usb_portas/mapa.txt", mapa_text(&order).as_bytes());
            write_portas_result(out, &order, "em andamento (regravado a cada evento)");
        }
        let _ = changed_map;
        first = false;
        prev_ports = ports;
        prev_devs = devs;
        if quit {
            done_why = String::from("encerrado por tecla (q/Esc)");
            break;
        }
        if ulib::uptime_ms() - t0 >= limite * 1000 {
            done_why = format!("limite de seguranca de {limite} s");
            break;
        }
        ulib::sleep(100);
    }
    println!("rig portas: {done_why}");
    write_portas_file(out, &events, &prev_ports, &prev_devs, &d6, true);
    println!("
{}", mapa_text(&order).trim_end());
    let _ = grava(&join(out, "mapa.txt"), mapa_text(&order).as_bytes());
    let _ = grava("/dados/testes/usb_portas/mapa.txt", mapa_text(&order).as_bytes());

    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    for l in mapa_text(&order).lines().skip(1) {
        res.info("mapa", l);
    }
    res.info("fim_da_espera", &format!("{done_why}; {} eventos, {keys} teclas; portas.txt tem tudo", events.len()));
    for (usb, tag, port, n) in &d6 {
        res.info(&format!("d6_{usb}_porta{port}"), &format!("{tag}: {n} relatorio(s) HID do D6 por esta porta (funciona para o D6)"));
    }
    if d6.is_empty() {
        res.manual("d6", "nenhum relatorio HID do D6 chegou: se plugou, veja em portas.txt se a porta aparece 'conectado, sem enumerar' (so energia/USB 2)");
    }
    for p in prev_ports.iter().filter(|p| p.conn && !prev_devs.iter().any(|d| d.tag == p.tag && d.port == p.port)) {
        res.info(&format!("sem_enumerar_{}_porta{}", p.usb, p.port), &format!("{}: conectado mas nao enumerou ({})", p.tag, p.text));
    }
    match ulib::audio_info(&mut ib).lines().find_map(|l| l.trim().strip_prefix("controlador: ")) {
        Some(p) => res.info("audio_controlador", p),
        None => res.info("audio_controlador", "nenhuma interface de audio ativa (Quantum desligada, como combinado)"),
    }
    res.manual("rotulos", "anote o rotulo fisico de cada par (usbN porta P) visto acima e informe; com o mapa escolhe-se onde a Quantum fica sozinha");
    let mut text = format!("RESULTADO usb_portas OK {0}/{0}\n", order.len());
    for l in &res.lines {
        text.push_str(l);
        text.push('\n');
    }
    let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
    println!("{}", text.trim_end());
    println!("fim.");
}

/// Regrava `portas.txt` inteiro (eventos ate agora + tabela atual): chamada a CADA evento, entao o arquivo vale mesmo sem terminar.
fn write_portas_file(out: &str, events: &[(u64, String)], ports: &[PortSt], devs: &[DevSt], d6: &[(String, String, u32, u32)], fim: bool) {
    let mut f = String::from(if fim { "# rig portas (FINAL)\n\n== eventos (tempo relativo) ==\n" } else { "# rig portas (parcial, regravado a cada evento)\n\n== eventos (tempo relativo) ==\n" });
    if events.is_empty() {
        f.push_str("(nenhum evento ainda)\n");
    }
    for (rel, e) in events {
        f.push_str(&format!("+{}.{:03} s  {e}\n", rel / 1000, rel % 1000));
    }
    f.push_str("\n== estado de TODAS as portas dos dois controladores ==\n");
    for p in ports {
        let who = devs.iter().find(|d| d.tag == p.tag && d.port == p.port).map(|d| d.desc.clone()).unwrap_or_else(|| if p.conn { String::from("conectado, SEM enumerar") } else { String::new() });
        f.push_str(&format!("{} {} porta {}: {}  {}\n", p.usb, p.tag, p.port, p.text, who));
    }
    f.push_str("\n== D6: relatorios HID por controlador/porta ==\n");
    for (usb, tag, port, n) in d6 {
        f.push_str(&format!("{usb} {tag} porta {port}: {n} relatorios\n"));
    }
    let _ = grava(&join(out, "portas.txt"), f.as_bytes());
}

// ---- teste de resistencia do round trip (`rig soak`, docs/AUDIO.md §16) ---------------------------

/// Valor de `chave=` num texto "a=1 b=2".
/// Valor textual de `chave=` (ate o proximo espaco), p.ex. `ini_ep=1,1,1`.
fn kvs(text: &str, key: &str) -> String {
    let k = format!("{key}=");
    match text.find(&k) {
        Some(i) => text[i + k.len()..].split_whitespace().next().unwrap_or("").to_string(),
        None => String::from("?"),
    }
}

fn kv(text: &str, key: &str) -> u64 {
    let k = format!("{key}=");
    let Some(i) = text.find(&k) else { return 0 };
    text[i + k.len()..].chars().take_while(|c| c.is_ascii_digit()).fold(0u64, |a, c| a * 10 + (c as u64 - '0' as u64))
}

/// `rig soak <pasta> [min=30] [limite=SEGUNDOS]`: round trip CONTINUO por `min` minutos com 3 processos `rig spin` ocupando os
/// outros nucleos e a medida feita DENTRO da thread de audio (core 3 exclusivo; lead 125 us, modo tardio). A cada minuto grava
/// uma linha em `<pasta>/soak.txt` (arquivo pequeno, reescrito a cada minuto para sobreviver a queda) e, no fim, o veredito
/// contra a meta de aceite em `resultado.txt`. `limite` (segundos) encurta `min` para caber no limite do runner.
fn soak(out: &str, extra: &[String]) {
    let mut mins: u64 = extra.iter().find_map(|a| a.strip_prefix("min=")).and_then(|v| v.parse().ok()).unwrap_or(30u64).clamp(1, 180);
    let limite: Option<u64> = extra.iter().find_map(|a| a.strip_prefix("limite=")).and_then(|v| v.parse().ok());
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let finish = |res: Res| {
        let verdict = if res.total == 0 || res.total == res.pass {
            "OK"
        } else if res.pass == 0 {
            "FALHA"
        } else {
            "PARCIAL"
        };
        let mut text = format!("RESULTADO rig {verdict} {}/{}\n", res.pass, res.total);
        text.push_str(&h46_txt());
        for l in &res.lines {
            text.push_str(l);
            text.push('\n');
        }
        let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
        println!("{}", text.trim_end());
    };
    let mut ib = vec![0u8; 2048];
    if ulib::audio_info(&mut ib).contains("nenhuma interface") {
        res.info("soak", "sem aparelho de audio USB ativo: o teste de resistencia nao foi feito");
        finish(res);
        return;
    }
    if let Some(l) = limite {
        let cabe = l.saturating_sub(40) / 60; // margem de 40 s para preparar e fechar
        if cabe < mins {
            res.info("soak_limite", &format!("limite de {l} s: duracao reduzida de {mins} para {} min", cabe.max(1)));
            mins = cabe.max(1);
        }
    }
    let total_s = mins * 60;
    println!("rig soak: {mins} min, lead 125 us (tardio), 3 processos de carga, medida dentro da thread de audio (core 3)");
    // `tick=on`: mantem o tick ligado no core de audio (experimento: separa o efeito de desligar o tick)
    let keep_tick = extra.iter().any(|a| a == "tick=on");
    // `conforme=<lead_us>` (docs/transport R2a/R2b): SEM modo tardio: cada TD OUT entra no anel JA COM os dados (posse respeitada; nada e
    // escrito depois da entrega) e o lead de submissao e o valor pedido (minimo 1000 us = 8 pacotes). Sem o parametro: o soak de sempre.
    let conforme: Option<u32> = extra.iter().find_map(|a| a.strip_prefix("conforme=")).and_then(|v| v.parse().ok());
    let arg = match conforme {
        Some(us) => us.clamp(1000, 58_000) | if keep_tick { ulib::audio::KEEP_TICK_FLAG } else { 0 },
        None => 125 | ulib::audio::LATE_FLAG | if keep_tick { ulib::audio::KEEP_TICK_FLAG } else { 0 },
    };
    // PADRAO: o clique so e escrito logo depois de o MFINDEX do xHCI mudar (inicio de um microquadro): sem o jitter de fase da escrita
    // (docs/AUDIO.md §22). `alinhar=off` volta a medida SEM alinhamento (referencia).
    let alinhar = !extra.iter().any(|a| a == "alinhar=off");
    ulib::audio_soak_ctl(7, alinhar as u64);
    ulib::audio_soak_ctl(8, 0); // a pre-verificacao usa cliques; o modo continuo so liga depois dela
    let continuo = extra.iter().any(|a| a == "modo=continuo");
    ulib::audio_latency(arg);
    ulib::sleep(500);
    // `reabrir=1` (docs/transport 7.6, transport_e): REINICIA o fluxo com o lead JA definido, sem a queda ao vivo 464->lead: o novo
    // fluxo nasce com a fila e o IOC do modo pedido. (Um `rig taxa` antes nao serve: o processo termina e `owner_gone` volta ao modo normal.)
    if conforme.is_some() && extra.iter().any(|a| a == "reabrir=1") {
        let r = reiniciar_fluxo(true, String::new(), false);
        println!("  reabertura no lead {} us: {}", arg & 0xFFFF, match &r { Ok(()) => "ok".to_string(), Err(e) => format!("FALHOU: {e}") });
        ulib::sleep(3000);
    }
    // PRE-VERIFICACAO do loopback (~6 s): 10+ cliques antes de gastar os minutos; distingue "sem retorno por cabo/ganho" de
    // "captura parada" e de "deteccao com sinal presente" (regressao)
    let packets = |t: &str| -> u64 { t.find("entrada: ").map(|i| t[i + 9..].chars().take_while(|c| c.is_ascii_digit()).fold(0u64, |a, c| a * 10 + (c as u64 - '0' as u64))).unwrap_or(0) };
    // limiar: 60 000 (-42,9 dBFS, o mesmo do audio lat); se o sinal estiver FRACO (clique perdido mas acima do ruido), o soak o BAIXA
    // (metade do pico visto, nunca abaixo de 4x o ruido) e diz isso: a margem sobre o limiar importa (ganho da entrada no minimo).
    // `limiar=N`: limiar inicial em contagens (so para teste: forca o caminho do limiar adaptativo)
    let mut thr: u32 = extra.iter().find_map(|a| a.strip_prefix("limiar=")).and_then(|v| v.parse().ok()).unwrap_or(60_000u32);
    let mut adaptado = false;
    let mut info0 = String::new();
    let mut info1 = String::new();
    let mut pw = String::new();
    for attempt in 0..2 {
        ulib::audio_soak_ctl(6, thr as u64);
        let _ = ulib::audio_info(&mut ib); // zera os picos da captura
        info0 = ulib::audio_info(&mut ib).to_string();
        ulib::audio_soak_ctl(0, 100); // 1 clique a cada 100 ms
        ulib::sleep(3500);
        let mut pbuf = vec![0u8; 512];
        pw = ulib::audio_soak_text(2, &mut pbuf).to_string();
        info1 = ulib::audio_info(&mut ib).to_string();
        ulib::audio_soak_ctl(1, 0);
        if kv(&pw, "n") > 0 || attempt == 1 {
            break;
        }
        let (lostpk, noise) = (kv(&pw, "perdido_pico"), kv(&pw, "ruido"));
        if lostpk > noise * 3 && lostpk < thr as u64 {
            thr = ((lostpk / 2).max(noise * 4).max(200)) as u32;
            adaptado = true;
            continue;
        }
        break;
    }
    let _ = grava(&join(out, "audio-info.txt"), format!("# audio info ANTES da pre-verificacao\n{info0}\n# audio info DEPOIS da pre-verificacao (10+ cliques)\n{info1}\n").as_bytes());
    let (pn, plost) = (kv(&pw, "n"), kv(&pw, "perdidos"));
    let (pk0, pk1) = (packets(&info0), packets(&info1));
    let mut peaks = String::new();
    let mut maxpeak = 0u64;
    for c in 1..=6 {
        let k = format!("c{c}=");
        if let Some(i) = info1.find(&k) {
            let v: u64 = info1[i + k.len()..].chars().take_while(|ch| ch.is_ascii_digit()).fold(0u64, |a, ch| a * 10 + (ch as u64 - '0' as u64));
            maxpeak = maxpeak.max(v);
            peaks.push_str(&format!("c{c}={v}% "));
        }
    }
    let peaks = if peaks.is_empty() { String::from("sem sinal de captura") } else { peaks.trim_end().to_string() };
    let (pkmin, pkmax, noise, lostpk) = (kv(&pw, "pk_min") as u32, kv(&pw, "pk_max") as u32, kv(&pw, "ruido") as u32, kv(&pw, "perdido_pico") as u32);
    let db = ulib::audio::dbfs;
    res.info("soak_preverif", &format!("{pn} cliques voltaram, {plost} perdidos; pacotes de captura +{} (de {pk0} para {pk1}); pico da entrada por canal: {peaks}; tick no core 3: {}; escrita do clique {}", pk1.saturating_sub(pk0), if keep_tick { "LIGADO (tick=on)" } else { "desligado" }, if alinhar { "ALINHADA ao microquadro (MFINDEX)" } else { "sem alinhamento" }));
    res.info("soak_nivel", &format!("ruido de fundo max {noise} ({:.1} dBFS); clique que voltou: pico min {pkmin} ({:.1} dBFS) max {pkmax} ({:.1} dBFS); clique perdido: pico max {lostpk} ({:.1} dBFS); limiar {thr} ({:.1} dBFS){}", db(noise), db(pkmin), db(pkmax), db(lostpk), db(thr), if adaptado { " ADAPTADO (sinal fraco): a latencia mede o instante em que o clique passa por este limiar, ate alguns us antes que a -42,9 dBFS" } else { "" }));
    if pn > 0 {
        let margem = db(pkmin) - db(thr);
        res.info("soak_margem", &format!("margem do clique mais fraco sobre o limiar: {margem:.1} dB; sobre o ruido: {:.1} dB", db(pkmin) - db(noise)));
        if margem < 6.0 {
            res.manual("ganho", &format!("sinal perto do limiar (margem {margem:.1} dB < 6 dB): suba um pouco o ganho da entrada 1 (cada +6 dB dobra o nivel) ou o volume da saida; o teste segue com limiar {thr}"));
        }
        // `so=preverif` (E-prod, gestora: verificacao inicial "retorno do clique"): so a pre-verificacao (~6 s), sem o soak nem os spins
        if extra.iter().any(|a| a == "so=preverif") {
            // `minimo=N` (bloqueio12): o loopback so vale com >= N cliques de volta e 0 perdidos (o plano pede 33); senao FALHA e o teste nao roda
            let minimo: u64 = extra.iter().find_map(|a| a.strip_prefix("minimo=")).and_then(|v| v.parse().ok()).unwrap_or(0);
            // taxa comparavel (bloqueio13): o clique sai a cada 100 ms (10/s); 34 em 3,7 s e 85 em 8,7 s sao a MESMA taxa (9,2 e 9,8/s) e a contagem sozinha nao distingue cabo ruim
            let dur_s = pk1.saturating_sub(pk0) as f64 * 125e-6;
            let taxa = if dur_s > 0.0 { pn as f64 / dur_s } else { 0.0 };
            let margem_ok = pn > 0 && db(pkmin) - db(thr) >= 6.0;
            res.info("soak_taxa", &format!("{pn} cliques em {dur_s:.2} s de captura = {taxa:.2} cliques/s (esperado ~10/s, 1 a cada 100 ms; criterio >= 9,0/s, 0 perdidos, margem do mais fraco >= 6 dB sobre o limiar; o minimo de contagem {minimo} sozinho nao distingue cabo ruim)"));
            if minimo > 0 && !(pn >= minimo && plost == 0 && taxa >= 9.0 && margem_ok) {
                res.check("soak_preverif_minimo", false, &format!("{pn} cliques voltaram ({taxa:.2}/s) e {plost} perdidos: o plano exige >= {minimo}, >= 9,0/s, 0 perdidos e margem >= 6 dB no loopback (cabo Main 1 -> entrada 1)"));
                ulib::audio_latency(0);
                finish(res);
                return;
            }
            res.ok("soak_retorno");
            ulib::audio_latency(0);
            finish(res);
            return;
        }
    } else {
        let alive = pk1 > pk0 + 50;
        if !alive {
            res.fail("soak_captura_parada", "nenhum pacote de captura novo na pre-verificacao: a captura parou (REGRESSAO do driver/xHCI, nao o cabo)");
        } else if maxpeak >= 20 {
            res.fail("soak_deteccao", &format!("a entrada teve pico de {maxpeak}% mas nenhum clique foi detectado: REGRESSAO da deteccao (limiar/canal)"));
        } else if lostpk as u64 > noise as u64 * 3 {
            res.manual("sinal_fraco", &format!("o clique volta MUITO fraco: pico {lostpk} ({:.1} dBFS), {:.1} dB acima do ruido ({noise}, {:.1} dBFS), abaixo do limiar {thr} ({:.1} dBFS) e nem o limiar adaptado detectou: suba o ganho da entrada 1 e o volume da saida", db(lostpk), db(lostpk) - db(noise), db(noise), db(thr)));
        } else {
            res.manual("cabo", &format!("nenhum clique voltou e a entrada ficou SEM SINAL (pico do canal 0 {lostpk} = {:.1} dBFS, ruido {noise}; por canal: {peaks}): confira o cabo Main 1 -> entrada 1; a captura esta VIVA, nao e regressao", db(lostpk)));
        }
        res.info("soak", "abortado cedo (pre-verificacao): nenhum minuto foi gasto");
        ulib::audio_latency(0);
        finish(res);
        println!("fim.");
        return;
    }
    ulib::audio_soak_ctl(6, thr as u64); // o limiar (padrao ou adaptado) vale para o teste inteiro
    let mut pids = [0u64; 4];
    for p in pids.iter_mut().take(3) {
        *p = ulib::spawn("/bin/rig", &format!("spin {}", total_s + 25)).unwrap_or(0);
    }
    // `sd=on`: um 4o processo escreve e le /dados sem parar durante o soak (o SD e lido/escrito por PIO com a CPU presa e IRQs desligadas)
    let sd_on = extra.iter().any(|a| a == "sd=on");
    if sd_on {
        let _ = ulib::fs::remove("/dados/testes/rig_sdload.txt");
        pids[3] = ulib::spawn("/bin/rig", &format!("sdload {}", total_s + 10)).unwrap_or(0);
        res.info("soak_sd", &format!("carga de SD ligada: processo {} escreve e le /dados sem parar durante {} s (nucleos 0/1, junto dos 3 spins)", pids[3], total_s + 10));
    }
    ulib::sleep(500);
    // `modo=continuo`: sem clique; o motor escreve um ruido binario conhecido a cada quadro recebido e mede o atraso por correlacao
    ulib::audio_soak_ctl(8, continuo as u64);
    res.info("soak_modo", if continuo { "CONTINUO: PRBS escrito a cada quadro recebido, atraso por correlacao em janelas de 100 ms (cada janela vale por 1 amostra; 'cliques' = janelas), sem clique e sem alinhamento artificial" } else { "clique discreto (alinhado ao microquadro, salvo alinhar=off)" });
    ulib::audio_soak_ctl(0, 200); // 1 clique a cada 200 ms (como o audio lat)
    let topo = topologia();
    let t0 = ulib::uptime_ms();
    let mut lines: Vec<String> = Vec::new();
    let mut mins_done = 0u64;
    let mut max_p50 = 0u64;
    let mut max_jit = 0u64;
    let mut bad_min: Vec<u64> = Vec::new(); // minutos com percentis incoerentes (p50 > p99 ou p99 > max)
    let mut buf = vec![0u8; 512];
    for m in 1..=mins {
        while ulib::uptime_ms() - t0 < m * 60_000 {
            ulib::sleep(500);
        }
        let w = ulib::audio_soak_text(2, &mut buf).to_string();
        let (n, lost, mn, p50, p99, mx) = (kv(&w, "n"), kv(&w, "perdidos"), kv(&w, "min"), kv(&w, "p50"), kv(&w, "p99"), kv(&w, "max"));
        let jit = mx.saturating_sub(mn);
        max_p50 = max_p50.max(p50);
        max_jit = max_jit.max(jit);
        mins_done = m;
        if !(p50 <= p99 && p99 <= mx) {
            bad_min.push(m);
        }
        let line = format!(
            "m{m:02} n={n} perdidos={lost} min={mn}us p50={p50}us p99={p99}us max={mx}us jitter={jit}us erros={} underruns={} gap_max={}us gaps5={} pico_min={:.1}dBFS ruido={:.1}dBFS fb={:.5}..{:.5}",
            kv(&w, "erros"),
            kv(&w, "underruns"),
            kv(&w, "gap_max"),
            kv(&w, "gaps5"),
            ulib::audio::dbfs(kv(&w, "pk_min") as u32),
            ulib::audio::dbfs(kv(&w, "ruido") as u32),
            kv(&w, "fb_min") as f32 / 65536.0,
            kv(&w, "fb_max") as f32 / 65536.0
        );
        println!("{line}");
        lines.push(line);
        // arquivo pequeno, reescrito a cada minuto (sobrevive a queda): so as ultimas 40 linhas
        let keep = lines.len().saturating_sub(40);
        let mut text = format!("# rig soak: {mins} min, lead 125 us tardio, 3 spins; medida dentro da thread de audio (core 3), CNTPCT_EL0\n# topologia_usb: {topo}\n# p50/p99/max de cada linha = o MINUTO (exatos, histograma de 1 us); RESUMO GLOBAL = o conjunto inteiro\n# minuto {m} de {mins}\n");
        for l in &lines[keep..] {
            text.push_str(l);
            text.push('\n');
        }
        let _ = grava(&join(out, "soak.txt"), text.as_bytes());
    }
    let all = ulib::audio_soak_text(3, &mut buf).to_string();
    let mut tb = vec![0u8; 1024];
    let trace = ulib::audio_soak_text(4, &mut tb).to_string();
    let mut xb = vec![0u8; 1024];
    let ext = ulib::audio_soak_text(5, &mut xb).to_string(); // extremos globais: P99,9, maior latencia e o minuto, cliques > 3 ms
    let info_fim = ulib::audio_info(&mut ib).to_string();
    if conforme.is_some() {
        // transport_d (docs/transport): a saida OUT esta fluindo? Em #0237 os leads <= 2000 us deixaram "quadros tocados" e "de silencio" PARADOS e
        // nenhum evento de OUT chegou (so IN e feedback). Eventos de OUT = eventos - pacotes de entrada (IOC em todo pacote IN) - leituras de feedback.
        let g = |t: &str, k: &str| -> f64 { t.lines().find_map(|l| num_apos(l, k)).unwrap_or(0.0) };
        let d = |k: &str| g(&info_fim, k) - g(&info1, k);
        let (tocados, silencio) = (d("quadros tocados "), d("de silencio "));
        let out_ev = d("eventos ") - d("entrada: ") - d("feedback: ");
        res.info("saida_fluxo", &format!("no soak: quadros tocados +{tocados:.0}, de silencio +{silencio:.0}, eventos de OUT +{out_ev:.0} (eventos - entrada - feedback)"));
        res.check("saida_tocados_cresceu", tocados + silencio > 0.0, &format!("quadros tocados +{tocados:.0} e de silencio +{silencio:.0}: a fila OUT nao foi alimentada (queue_out parado)"));
        res.check("saida_eventos_out", out_ev > 0.0, &format!("eventos de OUT +{out_ev:.0}: o xHC nao concluiu nenhum TD de saida"));
    }
    ulib::audio_soak_ctl(1, 0);
    ulib::audio_latency(0);
    for p in pids {
        if p != 0 {
            ulib::wait(p);
        }
    }
    if sd_on {
        let mut sb = vec![0u8; 512];
        match read_all("/dados/testes/rig_sdload.txt", &mut sb) {
            Ok(n) => res.info("soak_sd_resultado", String::from_utf8_lossy(&sb[..n]).trim()),
            Err(e) => res.info("soak_sd_resultado", &format!("sem resultado da carga de SD ({e})")),
        }
    }
    let _ = grava(&join(out, "audio-info.txt"), format!("# audio info ANTES da pre-verificacao\n{info0}\n# audio info DEPOIS da pre-verificacao (10+ cliques)\n{info1}\n# audio info NO FIM do soak ({mins_done} min)\n{info_fim}\n").as_bytes());
    // veredito contra a meta de aceite
    let (n, lost, mn, p50, p99, mx) = (kv(&all, "n"), kv(&all, "perdidos"), kv(&all, "min"), kv(&all, "p50"), kv(&all, "p99"), kv(&all, "max"));
    let (errs, unds, gap, gaps5) = (kv(&all, "erros"), kv(&all, "underruns"), kv(&all, "gap_max"), kv(&all, "gaps5"));
    res.info("soak_total", &format!("{mins_done} min, {n} cliques; p50 {p50} us, p99 {p99} us, min {mn} us, max {mx} us"));
    let (p999, exato, max_g, max_seq, max_min, big) = (kv(&ext, "p999"), kv(&ext, "p999_exato") == 1, kv(&ext, "max"), kv(&ext, "max_seq"), kv(&ext, "max_minuto"), kv(&ext, "acima_3ms"));
    res.info("soak_p999", &format!("{p999} us ({})", if exato { "exato: o clique de ordem ceil(n x 0,001) entre os maiores" } else { "aproximado pelo histograma de 25 us" }));
    res.info("soak_max_global", &format!("{max_g} us no clique #{max_seq}, minuto {max_min}"));
    res.info("soak_acima_3ms", &format!("{big} cliques acima de 3 ms"));
    for l in ext.lines().filter(|l| l.starts_with("grande ")) {
        res.info("soak_clique_grande", l);
    }
    for l in ext.lines().filter(|l| l.starts_with("top ")) {
        res.info("soak_top", l);
    }
    // linha de resumo GLOBAL ao final do soak.txt (alem das linhas por minuto)
    {
        let keep = lines.len().saturating_sub(40);
        let mut text = format!("# rig soak: {mins} min, lead 125 us tardio, 3 spins; medida dentro da thread de audio (core 3), CNTPCT_EL0\n# topologia_usb: {topo}\n# FIM: {mins_done} min completos\n");
        for l in &lines[keep..] {
            text.push_str(l);
            text.push('\n');
        }
        let (gpk, gnz) = (kv(&all, "pk_min") as u32, kv(&all, "ruido") as u32);
        text.push_str(&format!("# RESUMO GLOBAL: n={n} perdidos={lost} min={mn}us p50={p50}us p99={p99}us p999={p999}us max_global={max_g}us (clique #{max_seq}, minuto {max_min}) acima_3ms={big} erros={} underruns={} gap_max={}us gaps5={} pico_min={:.1}dBFS ({gpk}) ruido_max={:.1}dBFS ({gnz}) limiar={:.1}dBFS ({}) margem={:.1}dB fb={:.5}..{:.5}\n", kv(&all, "erros"), kv(&all, "underruns"), kv(&all, "gap_max"), kv(&all, "gaps5"), ulib::audio::dbfs(gpk), ulib::audio::dbfs(gnz), ulib::audio::dbfs(kv(&all, "limiar") as u32), kv(&all, "limiar"), ulib::audio::dbfs(gpk) - ulib::audio::dbfs(kv(&all, "limiar") as u32), kv(&all, "fb_min") as f32 / 65536.0, kv(&all, "fb_max") as f32 / 65536.0));
        for l in ext.lines().filter(|l| l.starts_with("grande ")) {
            text.push_str(&format!("# {l}\n"));
        }
        let _ = grava(&join(out, "soak.txt"), text.as_bytes());
    }
    res.info("soak_maior_gap_audio", &format!("{gap} us (voltas acima de 5 ms: {gaps5})"));
    res.info("soak_medida", "dentro da thread de audio (core 3, sem laco de medida separado); relogio CNTPCT_EL0; limiar e clique iguais aos do audio lat; ver docs/AUDIO.md §16");
    // coerencia: todos os percentis saem do MESMO conjunto (histograma exato de 1 us), entao p50 <= p99 <= p99,9 <= max sempre
    res.check("soak_coerencia", p50 <= p99 && p99 <= p999 && p999 <= max_g && bad_min.is_empty(), &format!("percentis incoerentes (erro de medida): p50 {p50}, p99 {p99}, p99,9 {p999}, max {max_g}; minutos {:?}", bad_min));
    res.check("soak_duracao", mins_done >= mins, &format!("so {mins_done} de {mins} minutos"));
    res.check("soak_lead_125us", true, "");
    res.check("soak_mediana_menor_2ms", n > 0 && p50 < 2000 && max_p50 < 2000, &format!("p50 geral {p50} us, pior p50 por minuto {max_p50} us (meta < 2000 us)"));
    res.check("soak_jitter_baixo", n > 0 && max_jit <= 500, &format!("maior (max - min) em um minuto: {max_jit} us (meta <= 500 us)"));
    res.check("soak_perdas_zero", lost == 0, &format!("{lost} cliques perdidos de {}", n + lost));
    res.check("soak_erros_underruns_zero", errs == 0 && unds == 0, &format!("erros {errs}, underruns {unds}"));
    res.check("soak_gap_audio_5ms", gap < 5000 && gaps5 == 0, &format!("maior gap {gap} us, {gaps5} voltas acima de 5 ms"));
    res.manual("soak_repetibilidade", "comparar com a outra execucao (rig_soak2): mesmo resultado em duas execucoes seguidas");
    for l in trace.lines() {
        res.info("rastreio", l);
    }
    finish(res);
    println!("fim.");
}

/// Variante nova da varredura: a medida roda DENTRO da thread de audio (core 3), sem laco de medida no espaco de usuario
/// (docs/AUDIO.md §16/§17). Este programa so troca o lead, espera e le o resultado.
fn measure_kernel(arg: u32, clicks: usize) -> ulib::audio::Measure {
    let late = arg & ulib::audio::LATE_FLAG != 0;
    let lead_us = arg & !ulib::audio::LATE_FLAG;
    let eff_us = if lead_us == 0 { 0 } else { (lead_us / 125).clamp(if late { 1 } else { 8 }, 464) * 125 };
    ulib::audio_latency(arg);
    ulib::sleep(300);
    ulib::audio_soak_ctl(0, 200);
    ulib::sleep(clicks as u64 * 200 + 300);
    let mut buf = vec![0u8; 512];
    let w = ulib::audio_soak_text(2, &mut buf).to_string();
    ulib::audio_soak_ctl(1, 0);
    let (n, lost) = (kv(&w, "n") as u32, kv(&w, "perdidos") as u32);
    ulib::audio::Measure {
        eff_us,
        late,
        rounds: n + lost,
        lost,
        errors: kv(&w, "erros") as u32,
        underruns: kv(&w, "underruns") as u32,
        peak: 0,
        n,
        med: kv(&w, "p50") as u32,
        min: kv(&w, "min") as u32,
        max: kv(&w, "max") as u32,
        no_input: false,
        max_gap_us: kv(&w, "gap_max") as u32,
        big_gaps: 0,
        gaps5: kv(&w, "gaps5") as u32,
        pk_min: kv(&w, "pk_min") as u32,
        pk_max: kv(&w, "pk_max") as u32,
        noise: kv(&w, "ruido") as u32,
    }
}

// ---- topologia USB nos resultados (regra do usuario: sempre registrar em qual xHCI cada dispositivo esta) ----------

/// Todos os dispositivos USB enumerados agora, com controlador (usbN + endereco do xHCI), porta, nome, VID:PID e velocidade:
/// "usb0 xhci0@0x1f00200000 porta 2 = MIDI #0 Quantum ES 2 (194f:0609) (high-speed); usb1 ... = teclado ...".
fn topologia() -> String {
    let mut ub = vec![0u8; 24 * 1024];
    let usb = ulib::usb_list(&mut ub).to_string();
    let v: Vec<String> = usb
        .lines()
        .filter(|l| l.starts_with("usb") && l.contains("xhci") && !l.contains(" portas: "))
        .map(|l| l.replacen(": ", " = ", 1))
        .collect();
    if v.is_empty() {
        String::from("nenhum dispositivo USB enumerado")
    } else {
        v.join("; ")
    }
}

/// Acrescenta `INFO topologia_usb` e, se a topologia mudou desde a ultima vez que um roteiro rig rodou, `MANUAL topologia_mudou`.
fn topo_info(res: &mut Res) {
    let t = topologia();
    res.info("topologia_usb", &t);
    // mapa fisico medido com o `usb_portas` (docs/AUDIO.md §14); texto fixo, fora da comparacao de topologia
    res.info("mapa_fisico", "posicao 1 (ao lado do power) = usb0 xhci0@0x1f00200000 porta 1; posicao 2 (meio) = usb1 xhci1@0x1f00300000 porta 1; posicao 3 (ponta, mais longe do power) = usb0 xhci0@0x1f00200000 porta 2; teclado interno do Pi 500 = usb1 xhci1 porta 2; Quantum sozinha no usb0: posicao 3 com a posicao 1 VAZIA");
    let path = "/dados/testes/rig_topologia.txt";
    let mut buf = vec![0u8; 2048];
    if let Ok(n) = read_all(path, &mut buf) {
        let prev = String::from_utf8_lossy(&buf[..n]).trim().to_string();
        if prev != t {
            res.manual("topologia_mudou", &format!("antes: {prev} | agora: {t}"));
        }
    }
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = grava(path, t.as_bytes());
}

// ---- distribuicao dos patamares entre INICIOS do fluxo e SETTLE (`rig inicios`, docs/AUDIO.md §25) -------------------------------

/// Pede o reinicio do fluxo (reset real da porta da interface de audio) e espera a interface voltar. `true` se voltou.
/// Duracao do ultimo reinicio (relogio do rig, e a medida pelo kernel), em ms.
static REST_MS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static REST_KMS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// `reinicio=anel`: o reinicio leve tambem recomeca o anel de eventos 1 (posicao 0, ciclo 1; ERSTBA reprogramado).
static REINICIO_ANEL: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0); // 0 nada, 2 anel, 3 endpoints (campainha vazia), 4 os dois

fn reiniciar_fluxo(porta: bool, trace: String, normal: bool) -> Result<(), String> {
    if normal {
        // volta ao modo do BOOT (normal, fila de 464 pacotes) antes de reiniciar: o novo fluxo nasce nas mesmas condicoes do 1o inicio
        ulib::audio_latency(0);
        ulib::sleep(300);
    }
    let mut b = vec![0u8; 1024];
    let mut ult_etapa = u64::MAX;
    println!("  [reinicio] a: lendo o estado (op 10)");
    let s0 = ulib::audio_soak_text(10, &mut b).to_string();
    println!("  [reinicio] b: pedindo o reinicio ao kernel (op 9)");
    let (ok0, f0) = (kv(&s0, "reinicios_ok"), kv(&s0, "reinicios_falha"));
    ulib::audio_soak_ctl(9, if REINICIO_ANEL.load(Ordering::Relaxed) != 0 && !porta { REINICIO_ANEL.load(Ordering::Relaxed) } else { porta as u64 });
    println!("  [reinicio] c: pedido aceito; esperando a thread USB");
    let t0 = ulib::uptime_ms();
    while ulib::uptime_ms() - t0 < 12_000 {
        ulib::sleep(100);
        let s = ulib::audio_soak_text(10, &mut b).to_string();
        let et = kv(&s, "etapa");
        let nova = et != ult_etapa;
        if nova {
            println!("  [reinicio] etapa {et}: {} ({} ms)", etapa_nome(et), ulib::uptime_ms() - t0);
        }
        if nova && !trace.is_empty() {
            // a etapa vai para o arquivo a cada mudanca: se o sistema congelar, o ultimo valor mostra onde
            let _ = grava(&trace, format!("{} (etapa {et}) a {} ms do pedido
", etapa_nome(et), ulib::uptime_ms() - t0).as_bytes());
        }
        if nova {
            ult_etapa = et;
        }
        if kv(&s, "reinicios_falha") > f0 {
            return Err(format!("o kernel reportou FALHA no reinicio (etapa {})", etapa_nome(kv(&s, "etapa"))));
        }
        if kv(&s, "reinicios_ok") > ok0 && kv(&s, "pendente") == 0 && kv(&s, "ativo") == 1 {
            REST_MS.store(ulib::uptime_ms() - t0, Ordering::Relaxed);
            REST_KMS.store(kv(&s, "ultimo_ms"), Ordering::Relaxed);
            println!("  [reinicio] concluido em {} ms (kernel {} ms; espera da trava do audio {} us)", ulib::uptime_ms() - t0, kv(&s, "ultimo_ms"), kv(&s, "espera_us"));
            return Ok(());
        }
    }
    let s = ulib::audio_soak_text(10, &mut b).to_string();
    Err(format!("travou em: {} (sem resposta em 12 s; ativo={}, pendente={})", etapa_nome(kv(&s, "etapa")), kv(&s, "ativo"), kv(&s, "pendente")))
}

fn etapa_nome(e: u64) -> &'static str {
    match e {
        10 => "Stop Endpoint da saida (comando ao xHC)",
        11 => "Stop Endpoint do feedback",
        12 => "Stop Endpoint da captura",
        20 => "Set TR Dequeue da saida",
        21 => "Set TR Dequeue do feedback",
        22 => "Set TR Dequeue da captura",
        31 => "SET_CUR da taxa",
        32 => "SET_INTERFACE alt N da saida",
        33 => "SET_INTERFACE alt N da captura",
        1 => "desfazendo o dispositivo (detach)",
        2 => "SET_INTERFACE alt 0 / reset da porta",
        3 => "enumerando/ligando o audio",
        4 => "pronto (o fluxo voltou, mas sem confirmar)",
        _ => "antes de comecar (a thread USB nao pegou o pedido)",
    }
}

/// Mede `secs` segundos (cliques alinhados a cada 200 ms, ou o modo continuo): `(n, perdidos, p50, p99, min, max, aquecimento)`.
fn medir_inicio(secs: u64, arg: u32, continuo: bool) -> (u64, u64, u64, u64, u64, u64, String) {
    ulib::audio_soak_ctl(1, 0);
    ulib::audio_soak_ctl(7, 1);
    ulib::audio_soak_ctl(8, 0);
    ulib::audio_latency(arg);
    ulib::sleep(400);
    ulib::audio_soak_ctl(6, 60_000);
    ulib::audio_soak_ctl(8, continuo as u64);
    ulib::audio_soak_ctl(0, 200);
    ulib::sleep(secs * 1000);
    let mut b = vec![0u8; 1024];
    let all = ulib::audio_soak_text(3, &mut b).to_string();
    let mut xb = vec![0u8; 1024];
    let ext = ulib::audio_soak_text(5, &mut xb).to_string();
    ulib::audio_soak_ctl(1, 0);
    let warm = ext.lines().find(|l| l.starts_with("aquecimento")).map(|l| l.split(": ").nth(1).unwrap_or("").to_string()).unwrap_or_default();
    (kv(&all, "n"), kv(&all, "perdidos"), kv(&all, "p50"), kv(&all, "p99"), kv(&all, "min"), kv(&all, "max"), warm)
}

/// `rig trocas <pasta> [n=10] [ctrl=5] [seg=30]` (docs/transport, H6): o degrau do round trip tardio muda quando o MODO e trocado ao vivo, SEM reiniciar o fluxo
/// e SEM o processo terminar? Linha de base + `n` ciclos V1 (tardio -> normal 0,5 s -> tardio, como a entrada de um soak) + `ctrl` ciclos V2 (so rechamar o tardio, sem
/// passar pelo normal). Em cada ciclo: p50 do clique alinhado (`seg` s) e o estado do kernel antes/depois (op 10: reinicios_ok, out_q, pushed-done, MFINDEX mod 8) para
/// mostrar que o fluxo NAO reiniciou. So le contadores; nao muda driver, DSP, blocos nem bufferizacao.
fn trocas(out: &str, extra: &[String]) {
    let geti = |k: &str, d: u64| extra.iter().find_map(|a| a.strip_prefix(k)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(d);
    let n = geti("n=", 10).clamp(1, 30);
    let c = geti("ctrl=", 5).min(30);
    let seg = geti("seg=", 30).clamp(10, 120);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let finish = |res: Res| {
        let mut text = String::from("RESULTADO usb_trocas OK 0/0\n");
        for l in &res.lines {
            text.push_str(l);
            text.push('\n');
        }
        let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
        println!("{}", text.trim_end());
        println!("fim.");
    };
    let mut ib = vec![0u8; 2048];
    if ulib::audio_info(&mut ib).contains("nenhuma interface") {
        res.info("trocas", "sem aparelho de audio USB ativo: nada medido");
        finish(res);
        return;
    }
    let arg = 125 | ulib::audio::LATE_FLAG;
    let t_ini = ulib::uptime_ms();
    res.info("trocas_config", &format!("linha de base + {n} ciclos V1 (tardio -> normal 0,5 s -> tardio) + {c} ciclos V2 (so rechamar o tardio); {seg} s de clique alinhado por medida; processo unico, sem reiniciar o fluxo, sem carga"));
    let mut sb = vec![0u8; 2048];
    let mut estado = |sb: &mut Vec<u8>| -> String {
        let s = ulib::audio_soak_text(10, sb).to_string();
        format!("reinicios_ok={} out_q={} pushed_menos_done={} mf_mod8={}", kv(&s, "reinicios_ok"), kv(&s, "out_q"), kv(&s, "ag_pushed").saturating_sub(kv(&s, "ag_done")), kv(&s, "mf_agora") % 8)
    };
    let mut prev: u64 = 0;
    let mut niveis: Vec<(String, u64)> = Vec::new();
    let (mut mud1, mut mud2) = (0u64, 0u64);
    for j in 0..=(n + c) {
        let v = if j == 0 { "base" } else if j <= n { "V1" } else { "V2" };
        let antes = estado(&mut sb);
        if v == "V1" {
            ulib::audio_latency(0);
            ulib::sleep(500);
        }
        println!("[{}s] [troca {j} {v}] medindo {seg} s", (ulib::uptime_ms() - t_ini) / 1000);
        let (cn, lost, pk, p99, _mn, mx, _w) = medir_inicio(seg, arg, false);
        let depois = estado(&mut sb);
        let mudou = j > 0 && pk != 0 && prev != 0 && (pk as i64 - prev as i64).abs() > 60;
        if mudou {
            if v == "V1" { mud1 += 1 } else { mud2 += 1 }
        }
        res.info("troca", &format!("troca {j} {v}: p50_us={pk} p99_us={p99} max_us={mx} perdidos={lost} cliques={cn} nivel_anterior_us={prev} mudou={} | antes: {antes} | depois: {depois}", if j == 0 { "-" } else if mudou { "sim" } else { "nao" }));
        niveis.push((v.to_string(), pk));
        if pk != 0 {
            prev = pk;
        }
    }
    ulib::audio_soak_ctl(1, 0);
    ulib::audio_latency(0);
    let lista = |v: &str| niveis.iter().filter(|(t, _)| t == v).map(|(_, p)| p.to_string()).collect::<Vec<_>>().join(" ");
    res.info("trocas_resumo", &format!("base: {} | V1 ({n}): {} -> {mud1} mudancas | V2 ({c}): {} -> {mud2} mudancas (mudanca = |p50 - p50 anterior| > 60 us; criterio no teste.sh)", lista("base"), lista("V1"), lista("V2")));
    finish(res);
}

/// Uma linha de `usb_list`-like da op 10: valor de `chave=` (numerico) do texto de estado do fluxo.
struct Ini {
    k: u64,
    pk: u64,
    pc: u64,
    jk: u64,
    jc: u64,
    st: String,
    dmf_db: i64,
    dmf_ev: i64,
    fb1: u64,
    fb2: u64,
}

/// Diferenca de MFINDEX (14 bits, microquadros) `b - a` no intervalo -8192..8191.
fn dmf(a: u64, b: u64) -> i64 {
    let d = (b as i64 - a as i64).rem_euclid(16384);
    if d >= 8192 { d - 16384 } else { d }
}

/// `rig inicios <pasta> [inicios=12] [seg=20] [settle=6]`: reinicia o fluxo da interface N vezes (por padrao reinicio LEVE alt 0 -> alt N; reset=porta faz o reset real) e, em CADA inicio, mede
/// o patamar com o clique alinhado E, no mesmo inicio, no modo continuo (`seg` s cada), junto com a instrumentacao do inicio do fluxo
/// (MFINDEX da captura e da saida, ocupacao das filas, anel de eventos, feedback no inicio e depois). A tabela mostra cada patamar como
/// degrau inteiro de 125 us + resido sobre o minimo do metodo, e agrupa os degraus por cada variavel de inicio (docs/AUDIO.md §25.6).
/// Depois roda o SETTLE (reiniciar ate o patamar minimo do clique, maximo 8 tentativas).
fn inicios(out: &str, extra: &[String]) {
    let geti = |k: &str, d: u64| extra.iter().find_map(|a| a.strip_prefix(k)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(d);
    let n = geti("inicios=", 12).clamp(2, 40);
    let seg = geti("seg=", 20).clamp(5, 120);
    let m = geti("settle=", 6).min(20);
    // bisseccao do travamento do #0118/#0123 (docs/AUDIO.md §25.10): arq=on grava arquivos DURANTE a tabela (padrao: so no fim);
    // cont=off pula o continuo; carga=off sem os 3 spins
    let arq = extra.iter().any(|a| a == "arq=on");
    let cont = !extra.iter().any(|a| a == "cont=off");
    let carga = !extra.iter().any(|a| a == "carga=off");
    let boot = extra.iter().any(|a| a == "boot=on"); // anexa a /dados/testes/boots.txt o patamar do 1o inicio deste boot (distribuicao entre boots)
    let normal = extra.iter().any(|a| a == "reinicio=normal"); // reinicia no modo normal (como o boot) e so depois liga o modo tardio para medir
    REINICIO_ANEL.store(if extra.iter().any(|a| a == "reinicio=anel") { 2 } else if extra.iter().any(|a| a == "reinicio=ep") { 3 } else if extra.iter().any(|a| a == "reinicio=anel+ep") { 4 } else { 0 }, Ordering::Relaxed);
    let porta = extra.iter().any(|a| a == "reset=porta"); // padrao: reinicio LEVE (alt 0 -> alt N, mesma enumeracao); reset=porta faz o reset real da porta
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let finish = |res: Res| {
        let mut text = String::from("RESULTADO usb_inicios OK 0/0\n");
        for l in &res.lines {
            text.push_str(l);
            text.push('\n');
        }
        let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
        println!("{}", text.trim_end());
        println!("fim.");
    };
    let mut ib = vec![0u8; 2048];
    if ulib::audio_info(&mut ib).contains("nenhuma interface") {
        res.info("inicios", "sem aparelho de audio USB ativo: nada medido");
        finish(res);
        return;
    }
    let t_ini = ulib::uptime_ms();
    let arg = 125 | ulib::audio::LATE_FLAG;
    let total_s = n * (2 * seg + 12) + m * 70 + 60;
    println!("rig inicios: {n} inicios, em cada um {seg} s de clique alinhado + {seg} s de continuo; depois {m} ensaios de SETTLE; 3 processos de carga");
    res.info("inicios_config", &format!("{n} inicios; por inicio {seg} s de clique alinhado e {seg} s de continuo; settle {m} ensaios; carga 3 spins; reinicio {}", if porta { "por RESET DA PORTA" } else { "LEVE (alt 0 -> alt N, sem reset)" }));
    let mut pids = [0u64; 3];
    for p in pids.iter_mut().filter(|_| carga) {
        *p = ulib::spawn("/bin/rig", &format!("spin {total_s}")).unwrap_or(0);
    }
    ulib::sleep(500);
    let mut tab: Vec<Ini> = Vec::new();
    let mut txt = format!("# rig inicios: {n} inicios; clique alinhado e continuo no MESMO inicio ({seg} s cada)\n");
    let mut sb = vec![0u8; 2048];
    let mut pre = String::new();
    for k in 1..=n {
        println!("[{}s] [inicio {k}] reiniciando o fluxo", (ulib::uptime_ms() - t_ini) / 1000);
        if arq {
            let _ = grava(&join(out, "etapa.txt"), format!("inicio {k}: pedindo o reinicio do fluxo\n").as_bytes());
        }
        if k > 1 {
            pre = ulib::audio_soak_text(10, &mut sb).to_string(); // estado do fluxo ANTES do reinicio
        }
        let rr = if k > 1 { reiniciar_fluxo(porta, if arq { join(out, "etapa.txt") } else { String::new() }, normal) } else { Ok(()) };
        println!("[{}s] [inicio {k}] reinicio concluido; assentando 1,5 s", (ulib::uptime_ms() - t_ini) / 1000);
        if k > 1 && rr.is_ok() {
            let rl = format!("inicio {k}: reinicio leve levou {} ms (relogio do rig), {} ms (medido pelo kernel); {} s desde o comeco do teste", REST_MS.load(Ordering::Relaxed), REST_KMS.load(Ordering::Relaxed), (ulib::uptime_ms() - t_ini) / 1000);
            res.info("reinicio", &rl);
            txt.push_str(&rl);
            txt.push(char::from(10));
        }
        if let Err(e) = rr {
            let l = format!("inicio {k}: travou em {e}; parando a tabela");
            println!("{l}");
            res.info("inicio", &l);
            txt.push_str(&l);
            txt.push('\n');
            break;
        }
        ulib::sleep(1500); // deixa o fluxo assentar antes de medir
        let st = ulib::audio_soak_text(10, &mut sb).to_string(); // instrumentacao do inicio + feedback ~1,5 s depois
        println!("[{}s] [inicio {k}] medindo o clique alinhado ({seg} s)", (ulib::uptime_ms() - t_ini) / 1000);
        let (cn, lost, pk, p99, mnk, mxk, warm) = medir_inicio(seg, arg, false);
        let (cn2, lost2, pc, p99c, mnc, mxc, _w) = if cont {
            println!("[{}s] [inicio {k}] medindo o continuo ({seg} s)", (ulib::uptime_ms() - t_ini) / 1000);
            medir_inicio(seg, arg, true)
        } else {
            (cn, lost, pk, p99, mnk, mxk, String::new())
        };
        println!("[{}s] [inicio {k}] medidas prontas", (ulib::uptime_ms() - t_ini) / 1000);
        let st2 = ulib::audio_soak_text(10, &mut sb).to_string();
        let (mcdb, modb) = (kv(&st, "mf_cap_db"), kv(&st, "mf_out_db"));
        let (mce, moe) = (kv(&st, "mf_cap_ev1"), kv(&st, "mf_out_ev1"));
        let fbf = |v: u64| v as f32 / 65536.0;
        let (sk, sc) = ((pk * 48 + 500) / 1000, (pc * 48 + 500) / 1000); // latencia em amostras inteiras de 48 kHz (so medicao)
        let (skm, scm, pkm) = (sk % 6, sc % 6, pk % 125);
        let (dsm, dsmm) = (sc as i64 - sk as i64, (sc as i64 - sk as i64).rem_euclid(6));
        let l = if cn == 0 || cn2 == 0 {
            format!("inicio {k}: SEM RETORNO (clique n={cn} perdidos {lost}; continuo n={cn2} perdidos {lost2})")
        } else {
            format!(
                "inicio {k}: clique p50 = {pk} us (p99 {p99}, jitter {}) | continuo p50 = {pc} us (p99 {p99c}, jitter {}) | cont-clique = {} us | fase da amostra (48 kHz, 6 por microquadro): clique {sk} amostras (mod 6 = {skm}, {pkm} us dentro do microquadro), continuo {sc} amostras (mod 6 = {scm}), cont-clique {dsm} amostras (mod 6 = {dsmm}) | aquecimento clique {warm}\n    inicio do fluxo: MFINDEX captura(db) {mcdb}, saida(db) {modb}, saida-captura {} microquadros; 1o evento captura {mce}, saida {moe}, saida-captura {} microquadros; fila de saida {} pacotes, captura pendente {} pacotes, anel de eventos na posicao {}; feedback nominal {:.5}, primeiro {:.5}, ~1,5 s depois {:.5}, ao fim {:.5}",
                mxk.saturating_sub(mnk),
                mxc.saturating_sub(mnc),
                pc as i64 - pk as i64,
                dmf(mcdb, modb),
                dmf(mce, moe),
                kv(&st, "out_q"),
                kv(&st, "cap_pend"),
                kv(&st, "ev_pos"),
                fbf(kv(&st, "fb0")),
                fbf(kv(&st, "fb_primeiro")),
                fbf(kv(&st, "fb_agora")),
                fbf(kv(&st2, "fb_agora"))
            )
        };
        let dma_l = format!(
            "    pool de DMA: usado {} de {} KiB, {} KiB em reuso (deve ESTABILIZAR de um inicio para o outro)",
            kv(&st2, "dma_usado") / 1024,
            kv(&st2, "dma_total") / 1024,
            kv(&st2, "dma_reuso") / 1024
        );
        let est_l = format!(
            "    estado: ANTES do reinicio ep(saida,fb,cap)={} anel de eventos(pos,ciclo)={} pushed={} done={}; NO INICIO ep={} anel de eventos={} aneis enq,ciclo (saida,fb,cap)={}; ~1,5 s depois ep={} ev={} slot={}; ao fim ep={} ev={} slot={}",
            kvs(&pre, "ag_ep"),
            kvs(&pre, "ag_ev"),
            kvs(&pre, "ag_pushed"),
            kvs(&pre, "ag_done"),
            kvs(&st, "ini_ep"),
            kvs(&st, "ini_ev"),
            kvs(&st, "ini_aneis"),
            kvs(&st, "ag_ep"),
            kvs(&st, "ag_ev"),
            kvs(&st, "ag_slot"),
            kvs(&st2, "ag_ep"),
            kvs(&st2, "ag_ev"),
            kvs(&st2, "ag_slot")
        );
        println!("{l}\n{dma_l}\n{est_l}");
        res.info("estado", est_l.trim());
        res.info("inicio", &l.replace('\n', " // "));
        // fase fina (docs/transport 7.9): carimbos (contador | MFINDEX<<48) das campainhas e dos 1os eventos deste inicio + patamar do clique
        res.info(
            "fase_fina",
            &format!(
                "inicio {k}: patamar_clique_us={pk} p99_us={p99} max_us={mxk} perdidos={lost} cliques={cn} freq={} fb_db={} cap_db={} out_db={} fb_ev1={} cap_ev1={} out_ev1={}",
                kv(&st, "freq"),
                kv(&st, "t_fb_db"),
                kv(&st, "t_cap_db"),
                kv(&st, "t_out_db"),
                kv(&st, "t_fb_ev1"),
                kv(&st, "t_cap_ev1"),
                kv(&st, "t_out_ev1")
            ),
        );
        res.info("dma", dma_l.trim());
        txt.push_str(&l);
        txt.push('\n');
        txt.push_str(&dma_l);
        txt.push('\n');
        txt.push_str(&est_l);
        txt.push('\n');
        if arq {
            println!("[{}s] [inicio {k}] gravando resultado.txt e inicios.txt parciais", (ulib::uptime_ms() - t_ini) / 1000);
            inicios_parcial(out, &res);
            let _ = grava(&join(out, "inicios.txt"), txt.as_bytes());
            println!("[{}s] [inicio {k}] gravado", (ulib::uptime_ms() - t_ini) / 1000);
        }
        if cn > 0 && cn2 > 0 {
            tab.push(Ini {
                k,
                pk,
                pc,
                jk: mxk.saturating_sub(mnk),
                jc: mxc.saturating_sub(mnc),
                st: st.clone(),
                dmf_db: dmf(mcdb, modb),
                dmf_ev: dmf(mce, moe),
                fb1: kv(&st, "fb_agora"),
                fb2: kv(&st2, "fb_agora"),
            });
        }
    }
    if boot {
        let f = "/dados/testes/boots.txt";
        let mut rb = vec![0u8; 16384];
        let mut old = ulib::read_file(f, &mut rb).map(|k| String::from_utf8_lossy(&rb[..k]).to_string()).unwrap_or_default();
        let nb = old.lines().filter(|l| l.starts_with("boot ")).count() + 1;
        let l = match tab.first() {
            Some(t) => format!("boot {nb}: 1o inicio (sem reinicio) clique p50 {} us, continuo p50 {} us; reinicios leves seguintes: {}", t.pk, t.pc, tab.iter().skip(1).map(|t| format!("{}/{}", t.pk, t.pc)).collect::<Vec<_>>().join(" ")),
            None => format!("boot {nb}: SEM RETORNO no 1o inicio"),
        };
        println!("{l}");
        res.info("boot", &l);
        old.push_str(&l);
        old.push(char::from(10));
        let _ = grava(f, old.as_bytes());
    }
    // patamares como "degrau inteiro de 125 us + residuo" sobre o minimo de cada metodo
    if !tab.is_empty() {
        let (mk, mc) = (tab.iter().map(|t| t.pk).min().unwrap(), tab.iter().map(|t| t.pc).min().unwrap());
        let off = tab.iter().map(|t| t.pc as i64 - t.pk as i64).min().unwrap();
        let offs_re: Vec<i64> = tab.iter().filter(|t| t.k > 1).map(|t| t.pc as i64 - t.pk as i64).collect();
        let off1 = tab.iter().find(|t| t.k == 1).map(|t| t.pc as i64 - t.pk as i64);
        let l = format!(
            "minimo do clique {mk} us, minimo do continuo {mc} us; diferenca continuo - clique: menor {off} us; no 1o inicio {:?} us; nos reinicios {:?} (min {:?}, max {:?}): NAO e constante entre os instrumentos, so reportada",
            off1,
            offs_re,
            offs_re.iter().min(),
            offs_re.iter().max()
        );
        println!("{l}");
        res.info("metodos", &l);
        txt.push_str(&l);
        txt.push('\n');
        let mut grupos_k: Vec<(i64, i64, Vec<u64>)> = Vec::new(); // (dmf_db, degrau do clique)
        for t in &tab {
            let dk = (t.pk as i64 - mk as i64 + 62) / 125;
            let rk = t.pk as i64 - mk as i64 - dk * 125;
            let dc = (t.pc as i64 - mc as i64 + 62) / 125;
            let rc = t.pc as i64 - mc as i64 - dc * 125;
            let l = format!(
                "inicio {}: clique {} us = minimo + {dk} degrau(s) de 125 us (residuo {rk:+} us); continuo {} us = minimo + {dc} degrau(s) de 125 us (residuo {rc:+} us); saida-captura(campainha) {} mu, (1o evento) {} mu, fb {:.5}->{:.5}",
                t.k, t.pk, t.pc, t.dmf_db, t.dmf_ev, t.fb1 as f32 / 65536.0, t.fb2 as f32 / 65536.0
            );
            println!("{l}");
            res.info("degrau", &l);
            txt.push_str(&l);
            txt.push('\n');
            match grupos_k.iter_mut().find(|g| g.0 == t.dmf_db && g.1 == dk) {
                Some(g) => g.2.push(t.k),
                None => grupos_k.push((t.dmf_db, dk, alloc_vec(t.k))),
            }
            let _ = (&t.st, t.jk, t.jc);
        }
        // o degrau depende da diferenca de MFINDEX entre os toques de campainha? (se sim, o deslocamento vem do instante do inicio)
        grupos_k.sort();
        for (d, dk, ks) in &grupos_k {
            let l = format!("saida-captura(campainha) = {d} microquadros -> degrau do clique {dk}: inicios {ks:?}");
            println!("{l}");
            res.info("degrau_x_campainha", &l);
            txt.push_str(&l);
            txt.push('\n');
        }
        let mut keys: Vec<u64> = tab.iter().map(|t| (t.pk - mk + 62) / 125).collect();
        keys.sort_unstable();
        keys.dedup();
        for key in &keys {
            let c = tab.iter().filter(|t| (t.pk - mk + 62) / 125 == *key).count();
            let l = format!("patamar do clique = minimo + {key} degrau(s): {c} de {} inicios ({}%)", tab.len(), 100 * c / tab.len());
            println!("{l}");
            res.info("patamar", &l);
            txt.push_str(&l);
            txt.push('\n');
        }
    }
    let alvo = tab.iter().map(|t| t.pk).min().unwrap_or(0);
    // SETTLE: reinicia ate o p50 de uma medida curta ficar no patamar minimo (alvo + 60 us), no maximo 8 tentativas
    if alvo > 0 && m > 0 {
        let (mut ok_n, mut tent_tot, mut tent_max, mut t_tot) = (0u64, 0u64, 0u64, 0u64);
        for e in 1..=m {
            let t0 = ulib::uptime_ms();
            let mut tries = 0u64;
            let mut last = 0u64;
            let mut got = false;
            while tries < 4 && ulib::uptime_ms() - t_ini < 1_000_000 {
                tries += 1;
                if let Err(er) = reiniciar_fluxo(porta, String::new(), normal) {
                    let l = format!("settle {e}: travou em {er}");
                    println!("{l}");
                    txt.push_str(&l);
                    txt.push('\n');
                    break;
                }
                ulib::sleep(1500);
                let (cn, _lost, p50, _p99, _mn, _mx, _w) = medir_inicio(5, arg, false);
                last = p50;
                if cn > 0 && p50 <= alvo + 60 {
                    got = true;
                    break;
                }
            }
            let dt = ulib::uptime_ms() - t0;
            let l = format!(
                "settle {e}: {} em {tries} tentativa(s), {dt} ms, ultimo p50 {last} us (alvo {alvo} us)",
                if got { "CHEGOU ao patamar minimo" } else { "NAO chegou" }
            );
            println!("{l}");
            res.info("settle", &l);
            txt.push_str(&l);
            txt.push('\n');
            if got {
                ok_n += 1;
            }
            tent_tot += tries;
            tent_max = tent_max.max(tries);
            t_tot += dt;
        }
        let l = format!("settle resumo: {ok_n}/{m} chegaram ao minimo; tentativas medias {:.1}, maximo {tent_max}; tempo medio {} ms", tent_tot as f32 / m as f32, t_tot / m);
        println!("{l}");
        res.info("settle_resumo", &l);
        txt.push_str(&l);
        txt.push('\n');
    }
    for p in pids {
        if p != 0 {
            ulib::wait(p);
        }
    }
    let _ = grava(&join(out, "inicios.txt"), txt.as_bytes());
    ulib::audio_latency(0);
    finish(res);
}

/// `resultado.txt` PARCIAL (primeira linha `RESULTADO usb_inicios OK 0/0` + o que ja foi medido): regravado a cada inicio, antes do reset
/// seguinte, para um defeito no meio da rodada nao perder os dados.
fn inicios_parcial(out: &str, res: &Res) {
    let mut text = String::from("RESULTADO usb_inicios OK 0/0\nINFO situacao: parcial (regravado a cada inicio)\n");
    for l in &res.lines {
        text.push_str(l);
        text.push('\n');
    }
    let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
}

// ---- DSP em etapas (`rig dsp`, docs/AUDIO.md §26): custo por bloco + A/B no mesmo boot -------------------------------------------

/// Histograma do custo por bloco (em ticks do contador): classes de 0,25 us ate 2048 us; o ultimo recebe o excesso. Era ate 512 us:
/// no #0213 o P99,9 do D8 (8 cadeias) saturava em 512,0 com orcamento de 500/1000 us em bloco 24/48 (o maximo seguia certo).
struct Hist {
    bins: Vec<u32>,
    n: u64,
    sum: u64,
    max: u64,
}

impl Hist {
    fn new() -> Self {
        Hist { bins: vec![0; 8192], n: 0, sum: 0, max: 0 }
    }
    fn add(&mut self, dt: u64, f: u64) {
        let q = (dt.saturating_mul(4_000_000) / f.max(1)) as usize;
        self.bins[q.min(8191)] += 1;
        self.n += 1;
        self.sum += dt;
        self.max = self.max.max(dt);
    }
    fn merge(&mut self, o: &Hist) {
        for (a, b) in self.bins.iter_mut().zip(&o.bins) {
            *a += *b;
        }
        self.n += o.n;
        self.sum += o.sum;
        self.max = self.max.max(o.max);
    }
    /// Percentil `p` (0..1) em us, pelo limite superior da classe.
    fn pct(&self, p: f64) -> f64 {
        if self.n == 0 {
            return 0.0;
        }
        let alvo = ((self.n as f64 * p) as u64 + 1).min(self.n);
        let mut cum = 0u64;
        for (i, b) in self.bins.iter().enumerate() {
            cum += *b as u64;
            if cum >= alvo {
                return (i as f64 + 1.0) * 0.25;
            }
        }
        2048.0
    }
    fn avg_us(&self, f: u64) -> f64 {
        if self.n == 0 { 0.0 } else { self.sum as f64 * 1e6 / f as f64 / self.n as f64 }
    }
    fn max_us(&self, f: u64) -> f64 {
        self.max as f64 * 1e6 / f as f64
    }
    fn texto(&self, f: u64) -> String {
        format!("{} blocos, medio {:.2} us, P99 {:.2} us, P99,9 {:.2} us, maximo {:.2} us", self.n, self.avg_us(f), self.pct(0.99), self.pct(0.999), self.max_us(f))
    }
}

fn carrega_plugin(id: &str) -> Result<Module, String> {
    let path = format!("/plugins/{}.plg", id.rsplit('.').next().unwrap_or(id));
    let entry = ulib::plugin_load(&path).ok_or_else(|| format!("{path}: o kernel nao carregou o modulo (veja dmesg)"))?;
    let f: extern "C" fn() -> *const lops::PluginTable = unsafe { core::mem::transmute(entry) };
    let m = unsafe { Module::from_table(f()) }.map_err(|e| format!("{path}: modulo recusado ({e:?})"))?;
    if m.desc.id != id {
        return Err(format!("{path}: e o plugin {}, nao {id}", m.desc.id));
    }
    Ok(m)
}

/// Um segmento do A/B: liga o clique alinhado do kernel (como `medir_inicio`) e, durante `secs` s, um laco de usuario le a captura e processa
/// blocos com a etapa (`inst`) ou so os copia (sinal puro), MEDINDO cada bloco e DESCARTANDO a saida (sem realimentacao pelo cabo).
/// Devolve (clique n, perdidos, p50, p99, min, max, blocos perdidos na entrada); `cores` recebe a mascara dos nucleos vistos.
fn segmento_dsp(secs: u64, arg: u32, mut inst: Option<&mut Instance>, h: &mut Hist, cores: &mut u32) -> (u64, u64, u64, u64, u64, u64, u64) {
    ulib::audio_soak_ctl(1, 0);
    ulib::audio_soak_ctl(7, 1);
    ulib::audio_soak_ctl(8, 0);
    ulib::audio_latency(arg);
    ulib::sleep(400);
    ulib::audio_soak_ctl(6, 60_000);
    ulib::audio_soak_ctl(8, 0);
    ulib::audio_soak_ctl(0, 200);
    let f = tick_freq();
    let b = blk();
    // ATENCAO: este laco NAO le a captura (`capture::read`): o motor do soak (clique alinhado, nucleo 3) consome a MESMA fila de captura
    // e, se o laco de usuario a esvaziasse, o clique nunca seria detectado (n=0, tudo "perdido"). O sinal vem do gerador interno, no ritmo
    // de 48 kHz (um bloco a cada b/48000 s), e o que se mede e o custo por bloco e o efeito do laco no round trip do kernel.
    let sig = test_signal(b * 64);
    let mut x = vec![0f32; b];
    let mut y = vec![0f32; b];
    let per = (f * b as u64 / 48_000).max(1);
    let fim = ticks() + secs * f;
    let mut next = ticks();
    let mut k = 0usize;
    let mut voltas = 0u32;
    *cores |= 1 << (ulib::cpu().min(7) as u32);
    while ticks() < fim {
        voltas = voltas.wrapping_add(1);
        if voltas % 4096 == 1 {
            *cores |= 1 << (ulib::cpu().min(7) as u32);
        }
        if ticks() < next {
            core::hint::spin_loop();
            continue;
        }
        next += per;
        let off = (k % 64) * b;
        k += 1;
        x.copy_from_slice(&sig[off..off + b]);
        let t0 = ticks();
        match inst.as_mut() {
            Some(i) => {
                i.process(&x, &mut y).unwrap();
            }
            None => y.copy_from_slice(&x),
        }
        let dt = ticks().wrapping_sub(t0);
        core::hint::black_box(&y);
        h.add(dt, f);
    }
    let lost_in = 0u64;
    let mut sb = vec![0u8; 1024];
    let all = ulib::audio_soak_text(3, &mut sb).to_string();
    ulib::audio_soak_ctl(1, 0);
    (kv(&all, "n"), kv(&all, "perdidos"), kv(&all, "p50"), kv(&all, "p99"), kv(&all, "min"), kv(&all, "max"), lost_in)
}

/// `rig dsp <pasta> [etapa=ganho] [secs=10] [reps=3] [nucleo=2|1] [block=64] [ganho=6]`: A/B no MESMO boot entre o sinal puro e a etapa
/// (`reps` vezes: puro, etapa, puro, etapa...). Mede em cada segmento a latencia/jitter/perdas do round trip (clique alinhado do kernel, nucleo 3),
/// o custo por bloco da etapa (media, P99, maximo por histograma) e registra os nucleos do laco. `nucleo=2` marca o processo rt (nucleo 2);
/// `nucleo=1` o deixa fora da reserva (nucleos 0/1).
fn dsp(out: &str, extra: &[String]) {
    let geti = |k: &str, d: u64| extra.iter().find_map(|a| a.strip_prefix(k)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(d);
    let gets = |k: &str, d: &str| extra.iter().find_map(|a| a.strip_prefix(k)).map(|v| v.to_string()).unwrap_or_else(|| d.to_string());
    let secs = geti("secs=", 10).clamp(5, 60);
    let reps = geti("reps=", 3).clamp(1, 10);
    let nucleo = geti("nucleo=", 2);
    let block = geti("block=", 64);
    let etapa = gets("etapa=", "ganho");
    let ganho_db: f32 = gets("ganho=", "6").parse().unwrap_or(6.0);
    if ![16, 32, 64, 128].contains(&block) {
        println!("block deve ser 16, 32, 64 ou 128");
        return;
    }
    BLK.store(block as usize, Ordering::Relaxed);
    let _ = ulib::fs::mkdir("/dados/testes");
    let _ = ulib::fs::mkdir(out);
    let mut res = Res { lines: Vec::new(), pass: 0, total: 0 };
    topo_info(&mut res);
    let finish = |res: Res| {
        // veredito CALCULADO dos checks (regra da infraestrutura: zero cliques = FALHA, nunca OK)
        let verdict = if res.total == 0 || res.total == res.pass { "OK" } else if res.pass == 0 { "FALHA" } else { "PARCIAL" };
        let mut text = format!("RESULTADO dsp {verdict} {}/{}\n", res.pass, res.total);
        for l in &res.lines {
            text.push_str(l);
            text.push('\n');
        }
        let _ = grava(&join(out, "resultado.txt"), text.as_bytes());
        println!("{}", text.trim_end());
        println!("fim.");
    };
    let mut ib = vec![0u8; 2048];
    if ulib::audio_info(&mut ib).contains("nenhuma interface") {
        res.info("dsp", "sem aparelho de audio USB ativo: nada medido");
        finish(res);
        return;
    }
    if !extra.iter().any(|a| a == "assentar=off") {
        let l = assentar_fluxo();
        res.info("assentar", &l);
        println!("{l}");
    }
    let f = tick_freq();
    // a etapa: modulo + instancia (vive ate o fim da funcao)
    let (modulo, mut inst): (Option<Module>, Option<Instance>) = match etapa.as_str() {
        "pura" => (None, None),
        "ganho" => match carrega_plugin("com.leanos.gain") {
            Ok(m) => match m.instance(&HOST, RATE, block as u32) {
                Ok(mut i) => {
                    let _ = i.set_param(0, ganho_db);
                    (Some(m), Some(i))
                }
                Err(e) => {
                    res.info("dsp", &format!("nao criou a instancia do ganho ({e:?})"));
                    finish(res);
                    return;
                }
            },
            Err(e) => {
                res.info("dsp", &e);
                finish(res);
                return;
            }
        },
        outra => {
            res.info("dsp", &format!("etapa desconhecida \"{outra}\" (use pura ou ganho)"));
            finish(res);
            return;
        }
    };
    let memoria = inst.as_ref().map(|i| i.memory()).unwrap_or(0);
    let _ = &modulo;
    if nucleo == 2 {
        ulib::rt(true);
    }
    let arg = 125 | ulib::audio::LATE_FLAG;
    let cfg = format!(
        "etapa {etapa}{}; {reps} repeticoes de {secs} s por lado (puro, etapa, puro, etapa...); bloco {block} amostras = {:.3} ms; laco de usuario {}; memoria da etapa {memoria} bytes; soak alinhado no nucleo 3 (core de audio exclusivo)",
        if etapa == "ganho" { format!(" ({ganho_db} dB)") } else { String::new() },
        block as f32 / 48.0,
        if nucleo == 2 { "rt (rt() pedido; com o core 3 fixado ao audio a reserva dos cores 2/3 nao vale: o laco roda nos cores 0-2)" } else { "geral (sem rt, cores 0-2)" }
    );
    println!("rig dsp: {cfg}");
    res.info("dsp_config", &cfg);
    let mut h_puro = Hist::new();
    let mut h_etapa = Hist::new();
    let (mut lat_puro, mut lat_etapa): (Vec<u64>, Vec<u64>) = (Vec::new(), Vec::new());
    let (mut perd_puro, mut perd_etapa) = (0u64, 0u64);
    let mut cores_tot = 0u32;
    for r in 1..=reps {
        for lado in 0..2 {
            let nome = if lado == 0 { "puro" } else { etapa.as_str() };
            let usa = lado == 1 && inst.is_some();
            let before = ulib::audio_info(&mut ib).to_string();
            let (e0, u0) = (num_after_s(&before, "erros "), num_after_s(&before, "underruns "));
            println!("[dsp] repeticao {r}/{reps}: {nome} ({secs} s)");
            let mut h = Hist::new();
            let mut cores = 0u32;
            let (cn, lost, p50, p99, mn, mx, lost_in) = segmento_dsp(secs, arg, if usa { inst.as_mut() } else { None }, &mut h, &mut cores);
            let after = ulib::audio_info(&mut ib).to_string();
            let (de, du) = (num_after_s(&after, "erros ").saturating_sub(e0), num_after_s(&after, "underruns ").saturating_sub(u0));
            let gap = num_after_s(&after, "maior intervalo entre voltas ");
            let l = format!(
                "rep {r} {nome}: clique p50 {p50} us (p99 {p99}, jitter {} us, n {cn}, perdidos {lost}); custo por bloco: {}; blocos perdidos na entrada {lost_in}; erros +{de}, underruns +{du}; maior intervalo da thread de audio {gap} us; nucleos vistos {:#06b}",
                mx.saturating_sub(mn),
                h.texto(f),
                cores
            );
            println!("{l}");
            res.info("dsp_seg", &l);
            // regra: zero cliques detectados = medida INVALIDA (FALHA, nunca OK); cliques perdidos tambem
            res.check(&format!("dsp_clique_rep{r}_{nome}"), cn > 0 && lost == 0, &format!("cliques detectados {cn}, perdidos {lost}: medida do round trip INVALIDA"));
            cores_tot |= cores;
            if lado == 0 {
                h_puro.merge(&h);
                if cn > 0 {
                    lat_puro.push(p50);
                }
                perd_puro += lost + lost_in + de + du;
            } else {
                h_etapa.merge(&h);
                if cn > 0 {
                    lat_etapa.push(p50);
                }
                perd_etapa += lost + lost_in + de + du;
            }
        }
    }
    ulib::audio_latency(0);
    ulib::rt(false);
    let med = |v: &mut Vec<u64>| {
        v.sort_unstable();
        if v.is_empty() { None } else { Some(v[v.len() / 2]) }
    };
    let (mp, me) = (med(&mut lat_puro), med(&mut lat_etapa));
    // ausencia de medicao = N/A, nunca 0; valor MEDIDO separado do CALCULADO
    let na = |v: Option<u64>| v.map_or(String::from("N/A (nenhum clique detectado)"), |x| format!("{x} us"));
    let l = format!("RESUMO puro: latencia p50 MEDIDA (mediana das repeticoes) {} {:?}; custo por bloco MEDIDO (so copia): {}; perdas+erros+underruns {perd_puro}", na(mp), lat_puro, h_puro.texto(f));
    println!("{l}");
    res.info("dsp_resumo", &l);
    let l = format!("RESUMO {etapa}: latencia p50 MEDIDA (mediana) {} {:?}; custo por bloco MEDIDO: {}; perdas+erros+underruns {perd_etapa}", na(me), lat_etapa, h_etapa.texto(f));
    println!("{l}");
    res.info("dsp_resumo", &l);
    let custo_p99 = h_etapa.pct(0.99);
    let custo_max = h_etapa.max_us(f);
    let janela = block as f64 * 1e6 / hz() as f64;
    let l = match (mp, me) {
        (Some(a), Some(b)) => format!("DIFERENCA MEDIDA do round trip so de transporte (etapa - puro; o clique do kernel NAO passa pela cadeia, entao NAO e latencia de DSP): {} us", b as i64 - a as i64),
        _ => String::from("DIFERENCA MEDIDA do round trip so de transporte (sem a cadeia na malha, nao e latencia de DSP): N/A (falta clique detectado em puro ou na etapa)"),
    };
    println!("{l}");
    res.info("dsp_acrescimo_medido", &l);
    let l = format!(
        "ACRESCIMO de latencia CALCULADO (nao medido) = coleta do bloco {janela:.1} us + custo P99 {custo_p99:.2} us = {:.1} us (pior caso com o maximo {custo_max:.2} us: {:.1} us); o custo P99 ocupa {:.1}% da janela de {janela:.1} us do bloco ({}), maximo {:.1}%",
        janela + custo_p99,
        janela + custo_max,
        100.0 * custo_p99 / janela,
        if custo_p99 < janela { "cabe" } else { "NAO cabe: precisa de bloco maior" },
        100.0 * custo_max / janela
    );
    println!("{l}");
    res.info("dsp_acrescimo_calculado", &l);
    let l = format!("nucleos em que o laco rodou (mascara de bits, 1 = nucleo 0): {:#06b}; o soak/transporte roda no nucleo 3", cores_tot);
    println!("{l}");
    res.info("dsp_nucleos", &l);
    // nucleo configurado x efetivo: o core 3 e exclusivo do audio (nao pode aparecer) e o laco tem de ter sido visto em algum core
    res.check("dsp_nucleo_efetivo", cores_tot & 0b1000 == 0 && cores_tot != 0, &format!("mascara de nucleos vista {:#06b}: o laco nao pode rodar no core 3 (exclusivo do audio)", cores_tot));
    res.info("dsp_nucleo_explicacao", "pedir nucleo=2 NAO fixa o laco no core 2: com a thread de audio fixada no core 3 o escalonador deixa os demais processos (rt ou nao) nos cores 0-2 (src/task/mod.rs, pin_live); a mascara acima diz onde o laco foi visto");
    finish(res);
}

fn alloc_vec(k: u64) -> Vec<u64> {
    let mut v = Vec::new();
    v.push(k);
    v
}

/// Processo de carga de SD (`rig soak ... sd=on`): em laco, grava um arquivo de 2 MiB em /dados e o le de volta, ate `secs` segundos.
/// Grava o resumo em /dados/testes/rig_sdload.txt (MiB escritos/lidos e a maior chamada).
fn sdload(secs: u64) {
    let _ = ulib::fs::mkdir("/dados/testes");
    let path = "/dados/testes/rig_sdload.bin";
    let blk = vec![0xA5u8; 64 * 1024];
    let mut rb = vec![0u8; 64 * 1024];
    let end = ulib::uptime_ms() + secs * 1000;
    let (mut wr, mut rd, mut loops, mut worst, mut fails) = (0u64, 0u64, 0u32, 0u64, 0u32);
    while ulib::uptime_ms() < end {
        let _ = ulib::fs::remove(path);
        let t0 = ulib::uptime_ms();
        let Some(mut w) = ulib::fs::Writer::begin(path, 2 * 1024 * 1024) else {
            fails += 1;
            ulib::sleep(200);
            continue;
        };
        let mut ok = true;
        for _ in 0..32 {
            let t = ulib::uptime_ms();
            ok &= w.write(&blk);
            worst = worst.max(ulib::uptime_ms() - t);
            wr += 64;
        }
        if !(ok && w.finish()) {
            fails += 1;
        }
        if let Some(mut r) = ulib::fs::Reader::open(path) {
            loop {
                let t = ulib::uptime_ms();
                let n = r.read(&mut rb);
                worst = worst.max(ulib::uptime_ms() - t);
                match n {
                    Some(n) if n > 0 => rd += n as u64 / 1024,
                    _ => break,
                }
            }
        } else {
            fails += 1;
        }
        loops += 1;
        let _ = t0;
    }
    let _ = ulib::fs::remove(path);
    let t = format!("sdload: {loops} voltas de 2 MiB, {} MiB escritos, {} MiB lidos, maior chamada {worst} ms, falhas {fails}
", wr / 1024, rd / 1024);
    let _ = grava("/dados/testes/rig_sdload.txt", t.as_bytes());
}

/// Processo de carga do teste de jitter: gira ate `secs` segundos.
fn spin(secs: u64) {
    let end = ulib::uptime_ms() + secs * 1000;
    let mut v = 0u64;
    while ulib::uptime_ms() < end {
        for _ in 0..1000 {
            v = core::hint::black_box(v + 1);
        }
    }
}

// ---- medida do heap do rig (docs/MEMORIA_RIG.md) ---------------------------------------------

// ---- laco do app: teclado e D6 FORA da thread de audio -----------------------------------------
// Regra do usuario (2026-12-14): nada bloqueante na thread de audio. O `app::run` consultava o D6 (`deck.tick`, `deck.press`) e o teclado
// (`try_getchar`, syscalls) a cada volta do laco; aqui essa consulta mora numa thread de controle (nao-rt, criada ANTES do `on_start`, que e
// quando a thread do rig vira rt) e a thread de audio so le um atomico por volta.

static PARAR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static CTRL_FIM: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static CTRL_STACK: ulib::thread::Stack<32768> = ulib::thread::Stack::new();

/// Thread de controle: Menu (D6 ou F-tecla) e `q` pedem para parar; ao parar, apaga as teclas do D6 (`Deck::finish`) e avisa.
fn controle(_: usize) {
    let mut deck = app::Deck::new();
    // `parar=S` na linha de comando: para sozinho depois de S s (prova do encerramento no QEMU, sem teclado); a espera fica NESTA thread
    let parar_ms = args().split_whitespace().find_map(|w| w.strip_prefix("parar=")).and_then(|v| v.parse::<u64>().ok()).map(|s| s * 1000);
    let t0 = ulib::uptime_ms();
    while !PARAR.load(Ordering::Relaxed) {
        if parar_ms.is_some_and(|m| ulib::uptime_ms() - t0 >= m) {
            PARAR.store(true, Ordering::Relaxed);
            break;
        }
        deck.tick(|| app::show_icons(&[(app::MENU_POS, app::ICON_MENU)]));
        if let Some(c) = ulib::try_getchar() {
            if app::fkey_pos(c) == Some(app::MENU_POS) || app::Deck::is_quit(c) {
                PARAR.store(true, Ordering::Relaxed);
                break;
            }
        }
        if deck.press() == Some(app::MENU_POS) {
            PARAR.store(true, Ordering::Relaxed);
            break;
        }
        ulib::sleep(20);
    }
    deck.finish();
    CTRL_FIM.store(true, Ordering::Release);
    ulib::thread::exit_thread();
}

/// Roda o rig: a thread atual so gira o laco do audio (`on_tick`) e olha `PARAR` (1 leitura atomica por volta).
fn roda(rig: &mut Rig) {
    PARAR.store(false, Ordering::Relaxed);
    CTRL_FIM.store(false, Ordering::Relaxed);
    let tem_ctrl = ulib::thread::spawn(&CTRL_STACK, controle, 0).is_some();
    rig.on_start();
    while !PARAR.load(Ordering::Relaxed) {
        rig.on_tick();
    }
    rig.on_exit();
    PARAR.store(true, Ordering::Relaxed);
    // o audio ja parou: aqui pode esperar a thread de controle apagar as teclas
    let t0 = ulib::uptime_ms();
    while tem_ctrl && !CTRL_FIM.load(Ordering::Acquire) && ulib::uptime_ms() - t0 < 3000 {
        ulib::sleep(10);
    }
}

/// Mesma forma da sonda `q_probe` do kernel (`usb_audio.rs`): 7 operacoes atomicas relaxadas (fetch_min/max/add) por chamada, em dois grupos de
/// campos da mesma linha de cache. So para o microbench `rig atomicos` (plano de bloqueios, K2); nao toca o kernel.
#[repr(align(64))]
struct LinhaSonda {
    qmin: core::sync::atomic::AtomicU32,
    qmax: core::sync::atomic::AtomicU32,
    qsum: AtomicU64,
    pmin: core::sync::atomic::AtomicU32,
    pmax: core::sync::atomic::AtomicU32,
    psum: AtomicU64,
    qn: core::sync::atomic::AtomicU32,
}
static LINHA_SONDA: LinhaSonda = LinhaSonda {
    qmin: core::sync::atomic::AtomicU32::new(u32::MAX),
    qmax: core::sync::atomic::AtomicU32::new(0),
    qsum: AtomicU64::new(0),
    pmin: core::sync::atomic::AtomicU32::new(u32::MAX),
    pmax: core::sync::atomic::AtomicU32::new(0),
    psum: AtomicU64::new(0),
    qn: core::sync::atomic::AtomicU32::new(0),
};
static ATOM_PARAR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static ATOM_CORE: AtomicUsize = AtomicUsize::new(255);
static ATOM_STACK: ulib::thread::Stack<16384> = ulib::thread::Stack::new();

#[inline(never)]
fn sonda_atomica(anel: u32, pcm: u32) {
    let l = &LINHA_SONDA;
    l.qmin.fetch_min(anel, Ordering::Relaxed);
    l.qmax.fetch_max(anel, Ordering::Relaxed);
    l.qsum.fetch_add(anel as u64, Ordering::Relaxed);
    l.pmin.fetch_min(pcm, Ordering::Relaxed);
    l.pmax.fetch_max(pcm, Ordering::Relaxed);
    l.psum.fetch_add(pcm as u64, Ordering::Relaxed);
    l.qn.fetch_add(1, Ordering::Relaxed);
}

/// Thread que disputa a MESMA linha de cache (imita o nucleo 3 escrevendo a sonda enquanto o rig a le/escreve): so roda a sonda sem parar.
fn atomicos_disputa(_: usize) {
    ATOM_CORE.store(ulib::cpu() as usize, Ordering::Relaxed);
    let mut i = 0u32;
    while !ATOM_PARAR.load(Ordering::Relaxed) {
        sonda_atomica(i & 1023, (i >> 3) & 1023);
        i = i.wrapping_add(1);
    }
    ulib::thread::exit_thread();
}

/// `rig atomicos [seg=S] [arq=<arquivo>]` (K2 do plano de bloqueios, docs/PLANO_MEDIDA_BLOQUEIO.md): custo de UMA chamada de 7 operacoes atomicas
/// (a forma do `q_probe` do kernel), (a) sozinha e (b) com outra thread disputando a mesma linha de cache. Cada chamada e cronometrada (histograma
/// de 0,25 us; a resolucao do contador e ~18 ns, por isso tambem sai a media por lote de 1000 chamadas). Ordem de grandeza; NAO mede o kernel.
fn atomicos(extra: &[String]) {
    let seg: u64 = extra.iter().find_map(|a| a.strip_prefix("seg=")).and_then(|v| v.parse().ok()).unwrap_or(5u64).clamp(1, 60);
    let arq = extra.iter().find_map(|a| a.strip_prefix("arq=")).map(|v| v.to_string());
    let f = tick_freq().max(1);
    let mut log = String::new();
    let mut medir = |rot: &str, log: &mut String| {
        let mut h = Hist::new();
        let (mut lotes, mut lote_ticks, mut n) = (0u64, 0u64, 0u64);
        let t0 = ulib::uptime_ms();
        let nuc = ulib::cpu();
        while ulib::uptime_ms() - t0 < seg * 1000 {
            let tl = ticks();
            for k in 0..1000u32 {
                let t = ticks();
                sonda_atomica(k & 1023, (k >> 2) & 1023);
                h.add(ticks().wrapping_sub(t), f);
            }
            lote_ticks += ticks().wrapping_sub(tl);
            lotes += 1;
            n += 1000;
        }
        let ns = lote_ticks as f64 * 1e9 / f as f64 / n.max(1) as f64;
        let l = format!("{} INFO atomicos_{rot}: 7 operacoes atomicas por chamada, {seg} s, nucleo do medidor {nuc} (inclui o custo do cronometro, ~2 leituras do contador): {} ; media por lote de 1000 {ns:.1} ns ({lotes} lotes, N={n})", hms(ulib::uptime_ms()), h.texto(f));
        println!("{l}");
        log.push_str(&l);
        log.push('\n');
    };
    medir("sozinha", &mut log);
    ATOM_PARAR.store(false, Ordering::Relaxed);
    if ulib::thread::spawn(&ATOM_STACK, atomicos_disputa, 0).is_some() {
        ulib::sleep(200);
        medir("disputada", &mut log);
        ATOM_PARAR.store(true, Ordering::Relaxed);
        ulib::sleep(100);
        let l = format!("{} INFO atomicos_disputante: a outra thread rodou no nucleo {} (255 = nao mediu); medidor e disputante no MESMO nucleo nao disputam a linha em paralelo", hms(ulib::uptime_ms()), ATOM_CORE.load(Ordering::Relaxed));
        println!("{l}");
        log.push_str(&l);
        log.push('\n');
    } else {
        let l = String::from("INFO atomicos_disputada: nao consegui criar a thread de disputa");
        println!("{l}");
        log.push_str(&l);
        log.push('\n');
    }
    log.push_str("RESULTADO atomicos OK 1/1\n");
    println!("RESULTADO atomicos OK 1/1");
    if let Some(a) = arq {
        let _ = grava(&a, log.as_bytes());
    }
}

/// `rig kexp <mascara>` (EXPERIMENTAL, QEMU/PC): liga as variantes do kernel `exp_ablacao` (bit 0 = q_probe desligada, bit 1 = fila PCM SPSC), roda o
/// autoteste da fila no kernel e mostra a linha `exp_ablacao` do `audio_info`. Sem a feature no kernel diz isso. Termina desligando tudo (mascara 0).
fn kexp_cmd(mascara: u64) {
    let mut kb = vec![0u8; 2048];
    ulib::audio_soak_ctl(40, mascara);
    ulib::audio_soak_ctl(41, 0);
    let st = ulib::audio_info(&mut kb).to_string();
    match st.lines().find(|l| l.contains("exp_ablacao")) {
        Some(l) => println!("KEXP mascara={mascara}: {}", l.trim()),
        None => println!("KEXP mascara={mascara}: kernel SEM exp_ablacao (variantes indisponiveis)"),
    }
    ulib::audio_soak_ctl(40, 0);
    let st = ulib::audio_info(&mut kb).to_string();
    if let Some(l) = st.lines().find(|l| l.contains("exp_ablacao")) {
        println!("KEXP desligado: {}", l.trim());
    }
}

/// Bytes ja entregues pelo alocador do rig (o `NEXT` do bump: nunca diminui). Leitura, sem instrumento novo.
fn heap_usado() -> usize {
    NEXT.load(Ordering::Relaxed)
}

/// `rig memlaco <pasta> [seg=S] [block=N] [arq=<arquivo>]`: o laco do rig (`on_tick`: so o pump) por S segundos, sem aparelho de audio
/// (QEMU/PC: o sinal vem do gerador interno do rig). Informa o heap por bloco e por volta, o custo por bloco, a maior volta e as voltas acima
/// de 700 us. So leitura; nao grava nada (salvo `arq=`, as linhas MEM em arquivo). Sucede o `rig memmidi` (docs/MEMORIA_RIG.md, secao 10).
fn memlaco(dir: &str, extra: &[String]) {
    let seg: u64 = extra.iter().find_map(|a| a.strip_prefix("seg=")).and_then(|v| v.parse().ok()).unwrap_or(5u64).clamp(1, 600);
    let mut log = String::new();
    macro_rules! mlog {
        ($($a:tt)*) => {{
            let l = format!($($a)*);
            println!("{l}");
            log.push_str(&l);
            log.push('\n');
        }};
    }
    match load_package(dir) {
        Ok(l) => {
            let mut rig = Rig::new(dir, l, 0);
            if let Some(t) = rig.aviso_midi() {
                mlog!("MEM midi_ignorado: {t}");
            }
            let (f, bl) = (rig.f.max(1), blk());
            mlog!("MEM config: bloco {bl} quadros a {} Hz ({} us), heap do rig {} KiB (bump), {} boards", hz(), bl as u64 * 1_000_000 / hz() as u64, HEAP_SIZE >> 10, rig.boards.len());
            mlog!("MEM heap_apos_montar: {} bytes ({} KiB)", heap_usado(), heap_usado() >> 10);
            let aq = ticks();
            rig.on_tick(); // volta de aquecimento (custos de primeira vez), fora da medida como no `vivo`
            let aquece_us = (ticks() - aq) * 1_000_000 / f;
            rig.drena_entrada();
            rig.tot_blocks = 0;
            rig.tot_worst = 0;
            rig.hist = Hist::new();
            rig.hist_r = Hist::new();
            rig.viol = 0;
            let ctrl = extra.iter().find_map(|a| a.strip_prefix("ctrl=")).unwrap_or("off").to_string();
            INSTR.store(extra.iter().find_map(|a| a.strip_prefix("instr=")).and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).min(2), Ordering::Relaxed);
            let cal_ns = calibra_ticks();
            rig.hist = Hist::new(); // o historico de blocos do aquecimento nao conta
            WD_CPU_N.store(0, Ordering::Relaxed);
            let (ctrl_th, mut deck_laco) = ctrl_inicia(&ctrl);
            let (h0, t0) = (heap_usado(), ulib::uptime_ms());
            let (mut voltas, mut longas, mut maior, mut laco_ctrl, mut prox_s) = (0u64, 0u64, 0u64, 0u64, 0u64);
            while ulib::uptime_ms() - t0 < seg * 1000 {
                let va = ticks();
                rig.on_tick();
                laco_ctrl += ctrl_laco(&mut deck_laco) as u64;
                let dv = (ticks() - va) * 1_000_000 / f;
                voltas += 1;
                longas += (dv > 700) as u64;
                maior = maior.max(dv);
                amostra_cpu_s(&mut prox_s, t0);
            }
            // o heap do laco e medido ANTES de formatar texto (as linhas MEM abaixo alocam no bump e nao sao do laco)
            let (dh, db, dt) = (heap_usado() - h0, rig.tot_blocks, ulib::uptime_ms() - t0);
            ctrl_encerra(ctrl_th, deck_laco.take());
            for (n, t) in rig.instr_linhas(seg, cal_ns) {
                mlog!("MEM {n}: {t}");
            }
            mlog!("MEM ctrl: {} | ctrl={ctrl}: {}", hms(ulib::uptime_ms()), ctrl_txt(&ctrl, ctrl_th, laco_ctrl));
            mlog!("MEM nucleo_por_s: {}", cpu_por_s_txt());
            mlog!("MEM laco: {voltas} voltas e {db} blocos em {dt} ms (aquecimento {aquece_us} us): heap +{dh} bytes ({} bytes por bloco; {} bytes por volta; {} bytes por minuto)", dh as u64 / db.max(1), dh as u64 / voltas.max(1), dh as u64 * 60_000 / dt.max(1));
            mlog!("MEM laco_custo: custo por bloco: {}; violacoes de prazo {}", rig.hist.texto(f), rig.viol);
            mlog!("MEM laco_captura: leitura da captura por chamada (syscall lock-free): {}", rig.hist_r.texto(f));
            mlog!("MEM laco_voltas: maior volta {maior} us; voltas acima de 700 us: {longas} (QEMU, indicativo)");
            mlog!("MEM heap_final: {} bytes ({} KiB de {} KiB)", heap_usado(), heap_usado() >> 10, HEAP_SIZE >> 10);
        }
        Err(e) => mlog!("MEM ERRO: {e}"),
    }
    if let Some(arq) = extra.iter().find_map(|a| a.strip_prefix("arq=")) {
        let _ = grava(arq, log.as_bytes());
    }
}

fn main() {
    {
        // taxa do fluxo em uso (o kernel normal pode estar fora de 48 kHz depois de `rig taxa`)
        let mut ib = vec![0u8; 4096];
        if let Some(r) = current_rate(ulib::audio_info(&mut ib)) {
            if r >= 8000 {
                TAXA_HZ.store(r as usize, Ordering::Relaxed);
            }
        }
    }
    let mut sim_mode = false;
    let mut selftest_mode = false;
    let mut lead_mode = false;
    let mut inline_mode = false;
    let mut ping_mode = false;
    let mut sentinela_mode = false;
    let mut n46_mode = false;
    let mut taxa_mode = false;
    let mut diag_mode = false;
    let mut vivo_mode = false;
    let mut p3boot_mode = false;
    let mut portas_mode = false;
    let mut soak_mode = false;
    let mut memlaco_mode = false;
    let mut atomicos_mode = false;
    let mut kexp_mode = false;
    let mut guarda_mode = false;
    let mut taxas_mode: Option<bool> = None;
    let mut positional: Vec<String> = Vec::new();
    let mut dir: Option<String> = None;
    let mut runs = 400usize;
    let mut sim_resultado: Option<String> = None;
    let mut sim_base: Option<String> = None;
    let mut sim_rotulo = String::from("plugins_custo");
    // Padrao: modo TARDIO com guarda de 1,0 ms (docs/AUDIO.md §11: estavel sem carga ate 0,5 ms). `lat=2.5a` = modo atual (fallback).
    let mut lat_us = 1000u32 | ulib::audio::LATE_FLAG;
    let mut jit: Option<u64> = None;
    let mut spin_secs: Option<u64> = None;
    let mut sdload_secs: Option<u64> = None;
    let mut inicios_mode = false;
    let mut trocas_mode = false;
    let mut dsp_mode = false;
    let mut assentar_cli = false; // `rig assentar`: no rig interativo, faz o settle antes de abrir (precisa do loopback)
    let mut prev = "";
    let mut sim_hz: Option<usize> = None;
    for t in args().split(' ').filter(|t| !t.is_empty()) {
        // `rig sim ... hz=192000`: a taxa do fluxo para o custo (multitaxa; nao toca no aparelho). Nao consome o token (o `rig taxa hz=` o le)
        if let Some(v) = t.strip_prefix("hz=") {
            sim_hz = v.parse().ok().filter(|&h| matches!(h, 48000 | 96000 | 192000));
        }
        if let Some(v) = t.strip_prefix("tempo=") {
            SIM_TEMPO_S.store(v.parse().unwrap_or(0).min(3600), Ordering::Relaxed);
            continue;
        }
        if t == "jitter" {
            jit = Some(5);
        } else if prev == "jitter" && t.parse::<u64>().is_ok() {
            jit = t.parse().ok();
        } else if t == "dsp" {
            dsp_mode = true; // `rig dsp <pasta> [etapa=ganho] [secs=10] [reps=3] [nucleo=2|1] [block=64]`: A/B puro x etapa (docs/AUDIO.md §26)
        } else if t == "assentar" {
            assentar_cli = true;
        } else if t == "trocas" {
            trocas_mode = true; // `rig trocas <pasta> [n=10] [ctrl=5] [seg=30]`: H6, troca de modo ao vivo x degrau
        } else if t == "inicios" {
            inicios_mode = true; // `rig inicios <pasta> [inicios=12] [seg=40] [settle=6]`: patamares entre inicios do fluxo e SETTLE (docs/AUDIO.md §25)
        } else if t == "sdload" {
            sdload_secs = Some(10);
        } else if prev == "sdload" && t.parse::<u64>().is_ok() {
            sdload_secs = t.parse().ok();
        } else if t == "spin" {
            spin_secs = Some(5);
        } else if prev == "spin" && t.parse::<u64>().is_ok() {
            spin_secs = t.parse().ok();
        } else if t == "sim" {
            sim_mode = true;
        } else if t == "taxas" {
            taxas_mode = Some(false);
        } else if t == "micro" && taxas_mode.is_some() {
            TAXAS_MICRO.store(1, Ordering::Relaxed); // `rig taxas micro`: so 96 e 192 kHz (bloco = 1 microframe, docs/RIG.md 13.9)
        } else if let (Some(v), true) = (t.strip_prefix("lista="), taxas_mode.is_some()) {
            // `rig taxas lista=96000,88200,...`: plano na ordem dada (so taxas padrao)
            let mut m = 0usize;
            for (k, r) in v.split(',').filter_map(|x| x.parse::<u32>().ok()).enumerate().take(6) {
                if let Some(i) = TAXAS_STD.iter().position(|&x| x == r) {
                    m |= (i + 1) << (3 * k);
                }
            }
            TAXAS_LISTA.store(m, Ordering::Relaxed);
        } else if t == "limpa" && taxas_mode.is_some() {
            taxas_mode = Some(true);
        } else if t == "soak" {
            soak_mode = true; // `rig soak <pasta> [min=30] [limite=S]`: teste de resistencia do round trip (docs/AUDIO.md §16)
        } else if t == "memlaco" {
            memlaco_mode = true; // `rig memlaco <pasta> [seg=S] [block=N] [arq=<arquivo>]`: heap por bloco/volta e custo do laco (docs/MEMORIA_RIG.md)
        } else if t == "guarda" {
            guarda_mode = true; // `rig guarda [n=10]`: roda a guarda do nucleo 2 n vezes (sem audio) e mostra tentativas e nucleo final
        } else if t == "kexp" {
            kexp_mode = true; // `rig kexp <mascara>`: variantes experimentais do kernel (exp_ablacao)
        } else if t == "atomicos" {
            atomicos_mode = true; // `rig atomicos [seg=S] [arq=<arquivo>]`: custo das 7 operacoes atomicas do `q_probe` (K2, docs/PLANO_MEDIDA_BLOQUEIO.md)
        } else if t == "portas" {
            portas_mode = true; // `rig portas <pasta>`: mapa das portas USB (docs/AUDIO.md §14)
        } else if t == "p3boot" {
            p3boot_mode = true; // `rig p3boot <pasta> pacote=NNNN [boots=10]`: boots independentes do P3 (via /autostart)
        } else if t == "vivo" {
            vivo_mode = true; // `rig vivo <pasta> [secs=20]`: o rig ao vivo por alguns segundos, com contagem de perdas
        } else if t == "taxa" && !taxa_mode {
            taxa_mode = true; // `rig taxa <pasta> hz=N`: troca a taxa no kernel normal (reinicio completo do fluxo), docs/RIG.md 13.11
        } else if t == "diag" {
            diag_mode = true; // `rig diag <pasta> [secs=2]`: linha DIAG do fluxo
        } else if t == "n46" {
            n46_mode = true; // `rig n46 <saida> <pacote> board= cond= obs= secs= ...`: blocos longos x condicao (lab NUCLEO46)
        } else if t == "sentinela" {
            sentinela_mode = true; // `rig sentinela <pasta> [janelas=10]`: fase do dado IN na RAM (R1b, docs/transport)
        } else if t == "ping" {
            ping_mode = true; // `rig ping <pasta> [pings=2000]`: custo e jitter de acordar a thread USB (nucleo 3) a partir do nucleo 2 (bloqueio12)
        } else if t == "inline" {
            inline_mode = true; // `rig inline <pasta> [secs=5] [leads=...]`: cadeia vazia na thread de audio (docs/RIG.md 13.9)
        } else if t == "lead" {
            lead_mode = true; // `rig lead <pasta> [modo=atual|tardio] [carga]`: varredura do lead sozinha (docs/TESTES.md)
        } else if t == "selftest" {
            selftest_mode = true; // `rig selftest <pasta>`: autoteste para o /testes.sh (docs/TESTES.md)
        } else if t.starts_with("hz=") && sim_mode {
            // ja lido acima (sim_hz); no `rig sim` nao e a pasta do pacote
        } else if let Some(v) = t.strip_prefix("n=") {
            runs = v.parse().unwrap_or(400).clamp(10, 20000);
        } else if let Some(v) = t.strip_prefix("resultado=") {
            sim_resultado = Some(v.to_string()); // `rig sim <pacote> n=6000 resultado=<pasta>`: grava <pasta>/resultado.txt (docs/TESTES.md)
        } else if let Some(v) = t.strip_prefix("base=") {
            sim_base = Some(v.to_string()); // comparativo com o resultado.txt de outra rodada (plugins_custo_alt)
        } else if let Some(v) = t.strip_prefix("rotulo=") {
            sim_rotulo = v.to_string(); // nome da sessao na linha RESULTADO (padrao plugins_custo)
        } else if let Some(v) = t.strip_prefix("prime=") {
            PRIME.store(v.parse().unwrap_or(PRIME_BLOCKS).min(4), Ordering::Relaxed);
        } else if t.starts_with("tela=") || t.starts_with("grava_s=") {
            // aceitos e IGNORADOS: a tela e a gravacao de presets foram removidas do rig (sessoes antigas ainda passam esses tokens)
        } else if let Some(v) = t.strip_prefix("dreno=") {
            DRENO.store(v.parse().unwrap_or(1), Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("fila=") {
            FILA.store(v.parse().unwrap_or(0).min(32), Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("bloco=") {
            BLOCO.store(match v { "var" => 1, "ab" => 2, _ => 0 }, Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("saida=") {
            SAIDA_ORIG.store(v == "original", Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("porta_ms=") {
            PORTA_US.store((v.parse::<f64>().unwrap_or(0.0).clamp(0.0, 100.0) * 1000.0) as usize, Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("saida_db=") {
            // dB inteiros, sem libm: 10^(1/20) por dB
            let d = v.parse::<i32>().unwrap_or(0).clamp(-40, 40);
            let mut g = 1.0f32;
            for _ in 0..d.unsigned_abs() {
                g = if d > 0 { g * 1.122_018_5 } else { g / 1.122_018_5 };
            }
            SAIDA_G.store(g.to_bits(), Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("cadeia=") {
            CADEIA.store(match v { "vazia" => 1, "ganho" => 2, _ => 0 }, Ordering::Relaxed);
            VAR_PACOTE.store(v == "pacote", Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("atraso_por=") {
            ATRASO_PROP.store(v == "quadro", Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("crit=") {
            CRIT_MF.store(v == "mf", Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("atraso=") {
            // atraso sintetico da cadeia em us por chamada (aceita decimais), ver ATRASO_NS
            ATRASO_NS.store((v.parse::<f64>().unwrap_or(0.0).clamp(0.0, 10_000.0) * 1000.0) as u64, Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("block=") {
            BLK_OVERRIDE.store(v.parse().unwrap_or(0), Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("lat=") {
            // aceita decimais (lat=2.5); sufixo `t` (lat=2.5t) liga o modo TARDIO (fila de silencio, audio escrito por cima)
            let (num, late) = match (v.strip_suffix('a'), v.strip_suffix('t')) {
                (Some(n), _) => (n, false), // `a` = modo atual
                (_, Some(n)) => (n, true),
                _ => (v, true), // sem sufixo: tardio (padrao)
            };
            let us = (num.parse::<f32>().unwrap_or(1.0).clamp(0.0, 58.0) * 1000.0) as u32;
            // `lat=0t` (sufixo explicito) = modo tardio com GUARDA 0; `lat=0` sem sufixo continua sendo o modo normal (58 ms)
            lat_us = if us == 0 && !v.ends_with('t') { 0 } else { us | if late { ulib::audio::LATE_FLAG } else { 0 } };
        } else {
            dir = Some(t.to_string());
            positional.push(t.to_string());
        }
        prev = t;
    }
    if let Some(s) = spin_secs {
        spin(s);
        return;
    }
    if let Some(s) = sdload_secs {
        sdload(s);
        return;
    }
    if let Some(s) = jit {
        jitter(s.clamp(1, 60));
        return;
    }
    if dsp_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig_dsp"));
        dsp(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if trocas_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig_trocas"));
        trocas(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if inicios_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig_inicios"));
        inicios(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if soak_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig_soak"));
        soak(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if guarda_mode {
        let n: usize = extra_args_n(&positional);
        let mut soma = 0usize;
        let mut ok = 0usize;
        for i in 0..n {
            GUARDA_OK.store(2, Ordering::Relaxed);
            ulib::rt(true);
            guarda_nucleo();
            let (t, o) = (GUARDA_TENT.load(Ordering::Relaxed), GUARDA_OK.load(Ordering::Relaxed));
            println!("GUARDA volta {i}: tentativas {t}, {} (nucleo final {})", if o == 1 { "caiu no nucleo 2" } else { "ESGOTOU" }, ulib::cpu());
            soma += t;
            ok += (o == 1) as usize;
            ulib::rt(false);
        }
        println!("RESULTADO guarda {} de {n} no nucleo 2; media de {:.1} tentativas", ok, soma as f32 / n.max(1) as f32);
        return;
    }
    if kexp_mode {
        kexp_cmd(positional.first().and_then(|v| v.parse().ok()).unwrap_or(0));
        return;
    }
    if atomicos_mode {
        atomicos(&positional);
        return;
    }
    if memlaco_mode {
        let d = positional.first().cloned().unwrap_or_else(find_package);
        memlaco(&d, &positional[1.min(positional.len())..]);
        return;
    }
    if portas_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/usb_portas"));
        portas(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if p3boot_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/p3_boots"));
        p3boot(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if vivo_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        vivo(&out, &positional[1.min(positional.len())..], lat_us);
        return;
    }
    if taxa_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        taxa_run(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if diag_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        diag_run(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if n46_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/n46"));
        n46_run(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if sentinela_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        sentinela_run(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if ping_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        ping_run(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if inline_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        inline_run(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if lead_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        lead(&out, &positional[1.min(positional.len())..]);
        return;
    }
    if let Some(limpa) = taxas_mode {
        taxas(limpa);
        return;
    }
    if selftest_mode {
        let out = positional.first().cloned().unwrap_or_else(|| String::from("/dados/testes/rig"));
        selftest(&out, &positional[1.min(positional.len())..]);
        return;
    }
    let dir = dir.unwrap_or_else(find_package);
    if sim_mode {
        if let Some(h) = sim_hz {
            TAXA_HZ.store(h, Ordering::Relaxed);
        }
        sim(&dir, runs, sim_resultado.as_deref(), sim_base.as_deref(), &sim_rotulo);
        println!("fim.");
        return;
    }
    print!("\x0c");
    println!("rig: montando o pacote de {dir} ...");
    match load_package(&dir) {
        Ok(l) => {
            if l.boards.iter().all(|b| b.is_none()) {
                println!("nenhum board pronto:");
                for p in &l.problems {
                    println!("  {p}");
                }
                ulib::sleep(4000);
                return;
            }
            {
                let mut ib = vec![0u8; 4096];
                if let Some(rt) = current_rate(ulib::audio_info(&mut ib)) {
                    if rt != 48000 {
                        println!("rig: a interface esta a {rt} Hz e o rig so processa 48000 Hz (o kernel normal sempre usa 48 kHz)");
                        ulib::sleep(4000);
                        return;
                    }
                }
            }
            if assentar_cli {
                println!("{}", assentar_fluxo()); // opt-in: precisa do loopback Main 1 -> entrada 1
            }
            let mut rig = Rig::new(&dir, l, lat_us);
            // Descarta o que a captura juntou enquanto o pacote carregava (audio velho; sem isso contava como perda de entrada).
            while let Some(n) = ulib::capture::read(&mut rig.rd) {
                if n == 0 {
                    break;
                }
            }
            roda(&mut rig);
        }
        Err(e) => {
            println!("ERRO: {e}");
            println!("(o pacote fica em {dir}/rig.txt; veja docs/RIG.md)");
            ulib::sleep(5000);
        }
    }
}
