//! autoconf: o LeanOS descobre a propria configuracao de audio (docs/AUTOCONFIG_PROPOSTA.md, ok do usuario em 2026-12-05).
//!
//! Com o setup fixo (interface e taxa), mede sozinho, pelo `rig` como processo filho, os cenarios de bloco (S1 com N = 1, 2 e 4
//! microquadros; S2, bloco variavel) e de guarda, e SUGERE a configuracao com o criterio explicito abaixo. Nunca aplica sozinho:
//! `autoconf aplica <pasta>` grava a sugestao em /state/audio.cfg (e guarda a anterior como ultima boa). Sem chute: quando nao ha
//! evidencia suficiente a saida e "nao decidido".
//!
//! Uso: `autoconf [pasta] [taxa=192000] [meta=50] [lim=0] [tempo=90] [rapido=1] [simula=1]`
//!   pasta   onde gravar (padrao /dados/autoconfig/rNNN);
//!   taxa    taxa do setup (padrao: a ativa); se mudar, volta a original no fim;
//!   meta    orcamento minimo da carga de operacao, % do microquadro de 125 us (padrao 50);
//!   lim     limite absoluto de latencia da cadeia no p99 (us; 0 = sem limite);
//!   tempo   limite total em minutos (padrao 90);
//!   rapido  passos de 3 s (so para testar o procedimento no QEMU: nao decide nada real);
//!   simula  troca o rig por um modelo (testa a busca e a decisao sem audio; nunca grava sugestao aplicavel).
//!
//! Fases: 0 descoberta; 1 piso (guarda 625 -> 0 sem carga, por candidato; 625 e o passo de acomodacao, descartado);
//! 2 envelope (carga C2 em grade grossa + refino, na menor guarda que passou); 3 confirmacao (3 finalistas, 3 aberturas, 3 rodadas
//! seguidas na carga de operacao). Na tela so "n/N descricao" por medida e o resultado.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicUsize, Ordering};
use ulib::println;

ulib::entry!(main);

// ---- alocador: bloco fixo no .bss, sem liberar (o processo vive ~90 min e le ~100 resultados pequenos) ----
const HEAP_SIZE: usize = 24 << 20;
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

// ---- parametros calibrados (cada um com a origem; docs/AUTOCONFIG_PROPOSTA.md item 6) ----
/// Microquadro USB high-speed (us): a carga sintetica C2 e dada em us por microquadro (P2 do #0189: espera = carga x n/N por chamada).
const MF_US: f64 = 125.0;
/// Jitter maximo dentro do patamar da cadeia (us). Origem: #0189, pior jitter nos 216 passos validos = 6 us; margem ate 10.
const JITTER_MAX: i64 = 10;
/// Acumulo maximo na entrada do rig, em blocos de N quadros. Origem: #0189, maior acumulo num passo valido = 369 us (S1 a 123 us/mf,
/// 2,95 blocos de 125 us); 3 blocos aceita esse caso e recusa os 8000 us dos passos com perda (124 us/mf).
const ACUM_MAX_BLOCOS: f64 = 3.0;
/// Patamar da cadeia (us): o p50 anda em degraus de 1 microquadro (#0175-#0189). Entre aberturas, aceita-se 1 degrau (H6 do #0189).
const PATAMAR_US: i64 = 125;
/// Tolerancia de patamar (us). Origem: regra pre-registrada do #0184/#0189 (limite + 5 us).
const TOL_US: i64 = 5;
/// Margem entre o envelope e a carga de operacao: o maior entre 5% do microquadro e o passo do refino (proposta item 2.4).
const MARGEM_MIN_US: f64 = 6.25;
/// N minimo de cliques para o p99 entrar na decisao (correcao 4 do usuario, 2026-12-05: abaixo disso e exploratorio).
const N_P99: usize = 1000;
/// Grade grossa da carga (fracao do microquadro) e numero de pontos do refino.
const GRADE: [f64; 7] = [0.0, 0.50, 0.75, 0.88, 0.94, 0.97, 0.99];
const REFINO_PONTOS: usize = 3;

// ---- candidatos ----
#[derive(Clone, Copy, PartialEq)]
enum Modo {
    S1,
    S2,
}
#[derive(Clone)]
struct Cand {
    modo: Modo,
    /// microquadros por bloco (S1); no S2 o bloco e variavel e N so normaliza a carga (1 microquadro)
    nmf: usize,
    guarda: Option<i64>,
    piso_p50: Option<i64>,
    envelope: Option<f64>,
    refino_passo: f64,
    nota: String,
}
impl Cand {
    fn nome(&self) -> String {
        match self.modo {
            Modo::S1 => format!("S1 N={}mf", self.nmf),
            Modo::S2 => String::from("S2 (bloco variavel)"),
        }
    }
    fn chave(&self) -> String {
        match self.modo {
            Modo::S1 => format!("s1n{}", self.nmf),
            Modo::S2 => String::from("s2"),
        }
    }
}

// ---- um passo medido (uma linha `varre` do rig e as irmas) ----
#[derive(Clone, Default)]
struct Passo {
    guarda: i64,
    carga: f64,
    aquec: bool,
    cliques: i64,
    sem_ret: i64,
    p50: i64,
    p99: i64,
    max: i64,
    jitter: i64,
    erros: i64,
    underruns: i64,
    perdas: i64,
    seq_ok: bool,
    bit_ok: bool,
    recusados: i64,
    perd_ent: i64,
    acum_max: i64,
    anel_max: i64,
    fora_pct: Option<f64>,
    a_mais: Option<i64>,
    cadeia: Vec<i64>,
}
impl Passo {
    fn integro(&self) -> bool {
        self.cliques >= 5 && self.sem_ret == 0 && self.erros == 0 && self.underruns == 0 && self.perdas == 0 && self.seq_ok && self.bit_ok
            && self.recusados == 0 && self.perd_ent == 0 && self.a_mais.unwrap_or(0) == 0
    }
    /// motivo da reprovacao (vazio = passa) para o criterio de envelope
    fn reprova(&self, bloco_us: f64, lim: i64) -> String {
        let mut m = Vec::new();
        if !self.integro() {
            m.push(format!(
                "integridade (cliques {}, sem retorno {}, erros {}, underruns {}, perdas {}, sequencia {}, bit a bit {}, recusados {}, perdidos na entrada {}, a mais na saida {})",
                self.cliques, self.sem_ret, self.erros, self.underruns, self.perdas, ok(self.seq_ok), ok(self.bit_ok), self.recusados, self.perd_ent,
                self.a_mais.map_or(String::from("N/A"), |v| v.to_string())
            ));
        }
        if self.acum_max as f64 > ACUM_MAX_BLOCOS * bloco_us + TOL_US as f64 {
            m.push(format!("fila: acumulo {} us > {:.0} us ({} blocos)", self.acum_max, ACUM_MAX_BLOCOS * bloco_us, ACUM_MAX_BLOCOS));
        }
        if self.jitter > JITTER_MAX {
            m.push(format!("previsibilidade: jitter {} us > {} us", self.jitter, JITTER_MAX));
        }
        if lim > 0 && self.p99 > lim + TOL_US {
            m.push(format!("limite: p99 (exploratorio) {} us > {} us", self.p99, lim));
        }
        m.join("; ")
    }
}
fn ok(b: bool) -> &'static str {
    if b {
        "OK"
    } else {
        "FALHA"
    }
}

// ---- texto ----
fn num_apos(s: &str, k: &str) -> Option<i64> {
    let i = s.find(k)? + k.len();
    let r = s[i..].trim_start();
    let r = r.strip_prefix('+').unwrap_or(r);
    let neg = r.starts_with('-');
    let d: String = r.trim_start_matches('-').chars().take_while(|c| c.is_ascii_digit()).collect();
    let v: i64 = d.parse().ok()?;
    Some(if neg { -v } else { v })
}
fn f_apos(s: &str, k: &str) -> Option<f64> {
    let i = s.find(k)? + k.len();
    let d: String = s[i..].trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    d.parse().ok()
}
fn le(path: &str) -> String {
    let mut b = vec![0u8; 256 * 1024];
    match ulib::read_file(path, &mut b) {
        Some(n) => String::from_utf8_lossy(&b[..n]).into_owned(),
        None => String::new(),
    }
}
fn grava(path: &str, data: &str) -> bool {
    let d = data.as_bytes();
    if d.len() <= 60 * 1024 {
        return ulib::fs::write(path, d);
    }
    let _ = ulib::fs::remove(path);
    match ulib::fs::Writer::begin(path, d.len() as u64) {
        Some(mut w) => d.chunks(32 * 1024).all(|c| w.write(c)) && w.finish(),
        None => ulib::fs::write(path, &d[..60 * 1024]) && false,
    }
}

/// Le o resultado de uma chamada do rig: um Passo por linha `INFO varre:`, com as linhas irmas seguintes e os cliques brutos.
fn le_passos(dir: &str) -> Vec<Passo> {
    let txt = le(&format!("{dir}/resultado.txt"));
    let mut v: Vec<Passo> = Vec::new();
    for l in txt.lines() {
        if let Some(r) = l.strip_prefix("INFO varre: lead ") {
            let mut p = Passo::default();
            p.guarda = num_apos(r, "").unwrap_or(-1);
            p.aquec = r.contains(" aquecimento");
            p.carga = f_apos(r, " atraso ").unwrap_or(0.0);
            p.cliques = num_apos(r, "cliques ").unwrap_or(0);
            p.sem_ret = num_apos(r, ", pela cadeia ").unwrap_or(-1);
            if let Some(i) = r.find("pela cadeia min ") {
                let c = &r[i..];
                p.p50 = num_apos(c, " p50 ").unwrap_or(0);
                p.p99 = num_apos(c, " p99 ").unwrap_or(0);
                p.max = num_apos(c, " max ").unwrap_or(0);
            }
            p.jitter = num_apos(r, "jitter_dentro_patamar (pior, cadeia) ").unwrap_or(999);
            p.erros = num_apos(r, "erros ").unwrap_or(-1);
            p.underruns = num_apos(r, "underruns ").unwrap_or(-1);
            p.perdas = num_apos(r, "perdas ").unwrap_or(-1);
            p.perd_ent = -1;
            p.recusados = -1;
            v.push(p);
        } else if let Some(p) = v.last_mut() {
            if l.starts_with("INFO varre_integridade:") {
                p.seq_ok = l.contains("sequencia OK");
                p.bit_ok = l.contains("bit a bit sim");
                p.recusados = num_apos(l, "recusados pela saida ").unwrap_or(-1);
                p.perd_ent = num_apos(l, "perdidos na entrada ").unwrap_or(-1);
            } else if l.starts_with("INFO varre_acumulo:") {
                p.acum_max = num_apos(l, "maior durante o passo ").unwrap_or(i64::MAX);
            } else if l.starts_with("INFO varre_decomp:") {
                if let Some(i) = l.find("anel min ") {
                    p.anel_max = num_apos(&l[i..], " max ").unwrap_or(-1);
                }
            } else if l.starts_with("INFO varre_ac:") {
                p.a_mais = num_apos(l, "quadros a mais na saida (escritos - processados) ");
                p.fora_pct = f_apos(l, "% fora ").or_else(|| {
                    let i = l.find(" fora ")?;
                    f_apos(&l[i..], " fora ")
                });
                let k = num_apos(l, " passo ").unwrap_or(0);
                let cl = le(&format!("{dir}/cliques_{:03}.txt", k));
                for x in cl.lines().filter(|x| !x.starts_with('#')) {
                    if let Some((_, b)) = x.split_once(',') {
                        if let Ok(b) = b.trim().parse::<i64>() {
                            if b > 0 {
                                p.cadeia.push(b);
                            }
                        }
                    }
                }
            }
        }
    }
    v
}

/// Percentil por posicao (mesma regra do rig: indice arredondado de p x (n-1)).
fn pct(v: &[i64], p: f64) -> Option<i64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_unstable();
    let i = ((s.len() - 1) as f64 * p + 0.5) as usize;
    Some(s[i.min(s.len() - 1)])
}

// ---- execucao ----
struct Ctx {
    dir: String,
    hz: u32,
    rapido: bool,
    simula: bool,
    t0: u64,
    tempo_ms: u64,
    n_med: usize,
    n_med_max: usize,
    planejados: usize,
    executados: usize,
    colhidos: usize,
    log: String,
    csv: String,
}
impl Ctx {
    fn resta_ms(&self) -> u64 {
        self.tempo_ms.saturating_sub(ulib::uptime_ms() - self.t0)
    }
    fn nota(&mut self, s: &str) {
        self.log.push_str(s);
        self.log.push('\n');
        let _ = grava(&format!("{}/relatorio_parcial.txt", self.dir), &self.log);
    }
}

/// Uma medida = uma chamada do rig (uma abertura do fluxo). `cargas` vazio = varredura da guarda `g0` -> 0 sem carga.
fn medir(c: &mut Ctx, rot: &str, cand: &Cand, guarda: Option<i64>, cargas: &[f64], seg: u64, previstos: usize) -> Vec<Passo> {
    c.n_med += 1;
    c.planejados += previstos;
    ulib::passo(&format!("autoconf {}/{}: {rot}", c.n_med, c.n_med_max));
    let sub = format!("{}/m{:02}", c.dir, c.n_med);
    let _ = ulib::fs::mkdir(&sub);
    let passos = if c.simula {
        simula(cand, guarda, cargas, seg)
    } else {
        let n = cand.nmf * (c.hz as usize / 8000);
        let bloco = if cand.modo == Modo::S1 { "fixo" } else { "var" };
        let gtxt = match guarda {
            Some(g) => format!("ini={g} min={g}"),
            None => String::from("ini=625 min=0 passo=125"),
        };
        let mut a = format!("vivo {sub} passa malha varre block={n} seg={seg} {gtxt} cadeia=vazia prime=0 fila=1 continua bloco={bloco} traco=0 crit=mf refino=0 ac=1");
        if !cargas.is_empty() {
            let lista: Vec<String> = cargas.iter().map(|x| format!("{:.2}", x)).collect();
            let _ = grava(&format!("{sub}/l.txt"), &lista.join(" "));
            a.push_str(&format!(" aquece=1 seg_aq=5 atraso_por=quadro atrasos=@{sub}/l.txt"));
        }
        if a.len() > 255 {
            c.nota(&format!("ERRO: argumentos do rig com {} bytes (> 255): medida {} nao executada", a.len(), c.n_med));
            return Vec::new();
        }
        let _ = grava(&format!("{sub}/comando.txt"), &format!("rig {a}\n"));
        match ulib::spawn("/bin/rig", &a) {
            Some(pid) => {
                let _ = ulib::wait(pid);
            }
            None => c.nota("ERRO: nao consegui iniciar /bin/rig"),
        }
        le_passos(&sub)
    };
    let dados: Vec<&Passo> = passos.iter().filter(|p| !p.aquec).collect();
    c.executados += dados.len();
    c.colhidos += dados.iter().filter(|p| c.simula || p.a_mais.is_some()).count();
    for p in &dados {
        c.csv.push_str(&format!(
            "{},{},{},{},{:.2},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            c.n_med, cand.chave(), rot.replace(',', ";"), p.guarda, p.carga, p.cliques, p.p50, p.p99, p.max, p.jitter, p.perdas, p.underruns,
            ok(p.seq_ok), ok(p.bit_ok), p.acum_max, p.anel_max, p.fora_pct.map_or(String::from("N/A"), |v| format!("{v:.2}")), p.cadeia.len()
        ));
    }
    let _ = grava(&format!("{}/cenarios.csv", c.dir), &c.csv);
    if dados.len() != previstos {
        c.nota(&format!("AVISO: medida {} ({rot}): {} passos de dados, previstos {previstos}", c.n_med, dados.len()));
    }
    passos.into_iter().filter(|p| !p.aquec).collect()
}

/// Modelo para `simula=1` (testa a busca e a decisao sem audio): teto de 123 us/mf nos dois modos, S2 125 us abaixo do S1 sem carga,
/// guarda 0 aceita, N maior soma 1 microquadro por microquadro a mais no bloco. Numeros do #0189, so para exercitar o codigo.
fn simula(cand: &Cand, guarda: Option<i64>, cargas: &[f64], seg: u64) -> Vec<Passo> {
    let base = match cand.modo {
        Modo::S1 => 1375 + 125 * (cand.nmf as i64 - 1) * 2,
        Modo::S2 => 1250,
    };
    let mk = |g: i64, carga: f64| {
        let mut p = Passo { guarda: g, carga, cliques: (seg as i64 * 44) / 10, seq_ok: true, bit_ok: true, jitter: 3, a_mais: Some(0), fora_pct: Some(1.0), ..Default::default() };
        let ok = carga <= 123.0;
        p.perdas = if ok { 0 } else { 9000 };
        p.seq_ok = ok;
        p.p50 = base + if carga > 110.0 { 125 } else { 0 };
        p.p99 = p.p50 + 125;
        p.max = p.p99;
        p.acum_max = if ok { 250 } else { 8000 };
        p.anel_max = 250;
        let n = p.cliques as usize;
        p.cadeia = (0..n).map(|k| if k % 50 == 0 { p.p50 + 125 } else { p.p50 }).collect();
        p
    };
    if cargas.is_empty() {
        let mut v = Vec::new();
        let mut g = 625;
        while g >= 0 {
            v.push(mk(g, 0.0));
            g -= 125;
        }
        v
    } else {
        let g = guarda.unwrap_or(0);
        let mut v = vec![Passo { aquec: true, ..mk(g, 0.0) }];
        v.extend(cargas.iter().map(|&x| mk(g, x)));
        v
    }
}

fn duracao_medida(c: &Ctx, passos: usize, seg: u64) -> u64 {
    // ~2,7 s de pausa + acomodacao por passo; ~8 s para abrir o fluxo
    if c.simula {
        return 0;
    }
    passos as u64 * (seg * 1000 + 2700) + 8000
}

// ---- main ----
fn main() {
    let args = ulib::args();
    let mut it = args.split(' ').filter(|t| !t.is_empty());
    let primeiro = it.clone().next().unwrap_or("");
    if primeiro == "aplica" {
        let _ = it.next();
        aplica(it.next().unwrap_or(""));
        return;
    }
    let mut dir = String::new();
    let (mut taxa, mut meta, mut lim, mut tempo_min, mut rapido, mut simula_) = (0u32, 50.0f64, 0i64, 90u64, false, false);
    for t in it {
        if let Some(v) = t.strip_prefix("taxa=") {
            taxa = v.parse().unwrap_or(0);
        } else if let Some(v) = t.strip_prefix("meta=") {
            meta = v.parse().unwrap_or(50.0);
        } else if let Some(v) = t.strip_prefix("lim=") {
            lim = v.parse().unwrap_or(0);
        } else if let Some(v) = t.strip_prefix("tempo=") {
            tempo_min = v.parse().unwrap_or(90);
        } else if t == "rapido=1" {
            rapido = true;
        } else if t == "simula=1" {
            simula_ = true;
        } else if !t.contains('=') {
            dir = t.to_string();
        }
    }
    if dir.is_empty() {
        let _ = ulib::fs::mkdir("/dados/autoconfig");
        let mut k = 1;
        while ulib::fs::stat(&format!("/dados/autoconfig/r{k:03}")).is_some() {
            k += 1;
        }
        dir = format!("/dados/autoconfig/r{k:03}");
    }
    let _ = ulib::fs::mkdir(&dir);
    let mut ib = vec![0u8; 4096];
    let info0 = ulib::audio_info(&mut ib).to_string();
    let hz0 = info0.find("saida ativa a ").and_then(|i| info0[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
    let mut c = Ctx {
        dir: dir.clone(),
        hz: if taxa > 0 { taxa } else { hz0 },
        rapido,
        simula: simula_,
        t0: ulib::uptime_ms(),
        tempo_ms: tempo_min * 60_000,
        n_med: 0,
        n_med_max: 0,
        planejados: 0,
        executados: 0,
        colhidos: 0,
        log: String::new(),
        csv: String::from("medida,candidato,rotulo,guarda_us,carga_us_mf,cliques,cadeia_p50_us,cadeia_p99_exploratorio_us,cadeia_max_us,jitter_us,perdas,underruns,sequencia,bit_a_bit,acumulo_max_us,anel_max_us,fora_do_bloco_pct,cliques_brutos\n"),
    };
    let seg1 = if rapido { 3 } else { 20 };
    let seg2 = if rapido { 3 } else { 20 };
    let seg3 = if rapido { 3 } else { 100 };
    c.nota("# autoconf: o LeanOS descobre a propria configuracao de audio (docs/AUTOCONFIG_PROPOSTA.md)");
    c.nota(&format!("pasta {dir}; taxa pedida {} Hz (ativa no inicio {hz0} Hz); meta de orcamento {meta}% do microquadro; limite de latencia {}; tempo {tempo_min} min{}{}",
        c.hz, if lim > 0 { format!("p99 <= {lim} us") } else { String::from("nenhum") }, if rapido { "; RAPIDO (passos de 3 s: so testa o procedimento)" } else { "" }, if simula_ { "; SIMULA (modelo no lugar do rig: nao decide nada real)" } else { "" }));
    // FASE 0: descoberta e ultima boa
    let mut ub = vec![0u8; 2048];
    let lsusb = ulib::usb_list(&mut ub).to_string();
    let ultima_boa = le("/state/audio.cfg");
    c.nota(&format!("## fase 0: setup\naudio info: {}\nUSB:\n{}\nultima boa (/state/audio.cfg): {}", info0.lines().next().unwrap_or(""), lsusb.trim_end(), if ultima_boa.is_empty() { "(nenhuma)" } else { ultima_boa.trim() }));
    let mut mudou_taxa = false;
    if !c.simula && c.hz != hz0 && c.hz > 0 {
        let sub = format!("{dir}/taxa");
        let _ = ulib::fs::mkdir(&sub);
        if let Some(pid) = ulib::spawn("/bin/rig", &format!("taxa {sub} hz={}", c.hz)) {
            let _ = ulib::wait(pid);
        }
        mudou_taxa = true;
        let info1 = ulib::audio_info(&mut ib).to_string();
        let hz1 = info1.find("saida ativa a ").and_then(|i| info1[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
        c.nota(&format!("taxa trocada para {} Hz: ativa {hz1} Hz", c.hz));
        if hz1 != c.hz {
            fim(&mut c, None, "nao decidido: a taxa pedida nao ficou ativa", mudou_taxa, hz0);
            return;
        }
    }
    if c.hz < 8000 && !c.simula && c.rapido {
        // so para exercitar o procedimento (QEMU sem audio ativo): o rig roda no modo passa; nada disso decide algo real
        c.hz = 48000;
        c.nota("RAPIDO sem taxa ativa (QEMU?): usando 48000 Hz so para exercitar a busca; a sugestao nao vale");
    }
    if c.hz < 8000 && !c.simula {
        fim(&mut c, None, "nao decidido: sem audio USB ativo", false, hz0);
        return;
    }
    let mut cands = vec![
        Cand { modo: Modo::S2, nmf: 1, guarda: None, piso_p50: None, envelope: None, refino_passo: 0.0, nota: String::new() },
        Cand { modo: Modo::S1, nmf: 1, guarda: None, piso_p50: None, envelope: None, refino_passo: 0.0, nota: String::new() },
        Cand { modo: Modo::S1, nmf: 2, guarda: None, piso_p50: None, envelope: None, refino_passo: 0.0, nota: String::new() },
        Cand { modo: Modo::S1, nmf: 4, guarda: None, piso_p50: None, envelope: None, refino_passo: 0.0, nota: String::new() },
    ];
    // N de medidas previsto (para o n/N da tela): fase 1 = 1 por candidato; fase 2 = 2 por candidato; fase 3 = 3 finalistas x 3 aberturas
    c.n_med_max = cands.len() * 3 + 9;
    // FASE 1: piso (guarda)
    c.nota("## fase 1: piso (sem carga; guarda 625 -> 0 us em passos de 125; 625 e acomodacao, descartado)");
    for cand in cands.iter_mut() {
        let est = duracao_medida(&c, 6, seg1);
        if est > c.resta_ms() {
            cand.nota = String::from("fora: tempo acabou na fase 1");
            continue;
        }
        let ps = medir(&mut c, &format!("piso {}", cand.nome()), cand, None, &[], seg1, 6);
        let bloco_us = cand.nmf as f64 * MF_US;
        let mut boa: Option<(i64, i64)> = None;
        let mut linhas = Vec::new();
        // envelope descendo: a menor guarda tal que ela e todas as maiores (exceto a de acomodacao) passam
        let mut ps_ord: Vec<&Passo> = ps.iter().filter(|p| p.guarda <= 500).collect();
        ps_ord.sort_by(|a, b| b.guarda.cmp(&a.guarda));
        for p in &ps_ord {
            let r = p.reprova(bloco_us, lim);
            linhas.push(format!("  guarda {} us: cadeia p50 {} us, p99 (exploratorio, {} cliques) {} us, jitter {} us => {}", p.guarda, p.p50, p.cliques, p.p99, p.jitter, if r.is_empty() { String::from("passa") } else { format!("reprova: {r}") }));
            if r.is_empty() {
                boa = Some((p.guarda, p.p50));
            } else {
                break;
            }
        }
        match boa {
            Some((g, p50)) => {
                cand.guarda = Some(g);
                cand.piso_p50 = Some(p50);
            }
            None => cand.nota = String::from("fora: nenhuma guarda passou sem carga"),
        }
        c.nota(&format!("{}: {}\n{}", cand.nome(), match boa { Some((g, p)) => format!("menor guarda que passa {g} us (cadeia p50 {p} us)"), None => String::from("nenhuma guarda passou") }, linhas.join("\n")));
    }
    // FASE 2: envelope (grade grossa + refino) na guarda escolhida
    c.nota("## fase 2: envelope (carga C2 em us por microquadro, aplicada por quadro; grade grossa e refino entre o ultimo que passa e o 1o que reprova)");
    for cand in cands.iter_mut().filter(|k| k.guarda.is_some()) {
        let bloco_us = cand.nmf as f64 * MF_US;
        let grossa: Vec<f64> = GRADE.iter().map(|f| f * MF_US).collect();
        if duracao_medida(&c, grossa.len() + 1, seg2) > c.resta_ms() {
            cand.nota = String::from("fora: tempo acabou na fase 2");
            continue;
        }
        let ps = medir(&mut c, &format!("envelope {} (grade)", cand.nome()), cand, cand.guarda, &grossa, seg2, grossa.len());
        let env = |ps: &[Passo], linhas: &mut Vec<String>| -> (Option<f64>, Option<f64>) {
            let mut ult = None;
            let mut prim_falha = None;
            let mut v: Vec<&Passo> = ps.iter().collect();
            v.sort_by(|a, b| a.carga.partial_cmp(&b.carga).unwrap_or(core::cmp::Ordering::Equal));
            for p in v {
                let r = p.reprova(bloco_us, lim);
                linhas.push(format!("  carga {:.2} us/mf: cadeia p50 {} us, p99 (exploratorio) {} us, acumulo {} us, fora do bloco {} => {}", p.carga, p.p50, p.p99, p.acum_max, p.fora_pct.map_or(String::from("N/A"), |x| format!("{x:.1}%")), if r.is_empty() { String::from("passa") } else { format!("reprova: {r}") }));
                if prim_falha.is_none() {
                    if r.is_empty() {
                        ult = Some(p.carga);
                    } else {
                        prim_falha = Some(p.carga);
                    }
                }
            }
            (ult, prim_falha)
        };
        let mut linhas = Vec::new();
        let (ult, falha) = env(&ps, &mut linhas);
        let mut envelope = ult;
        let mut passo_ref = 0.0;
        if let (Some(a), Some(b)) = (ult, falha) {
            let ref_c: Vec<f64> = (1..=REFINO_PONTOS).map(|k| a + (b - a) * k as f64 / (REFINO_PONTOS + 1) as f64).collect();
            passo_ref = (b - a) / (REFINO_PONTOS + 1) as f64;
            if duracao_medida(&c, ref_c.len() + 1, seg2) <= c.resta_ms() {
                let mut ps2 = medir(&mut c, &format!("envelope {} (refino)", cand.nome()), cand, cand.guarda, &ref_c, seg2, ref_c.len());
                linhas.push(String::from("  refino:"));
                // o refino so sobe o envelope se TODOS os pontos ate ele passarem (envelope = maior carga com todas as menores passando)
                ps2.retain(|p| p.carga > a && p.carga < b);
                let (u2, _) = env(&ps2, &mut linhas);
                if let Some(u) = u2 {
                    envelope = Some(u);
                }
            } else {
                passo_ref = b - a;
                linhas.push(String::from("  refino nao feito: tempo"));
            }
        } else if ult.is_some() && falha.is_none() {
            linhas.push(String::from("  passou ate o topo da grade: o envelope e um limite inferior"));
        }
        cand.envelope = envelope;
        cand.refino_passo = passo_ref;
        c.nota(&format!("{} (guarda {} us): envelope {}\n{}", cand.nome(), cand.guarda.unwrap_or(-1), envelope.map_or(String::from("nenhum (nem a carga 0 passou)"), |e| format!("{e:.2} us/mf ({:.1}% do microquadro)", 100.0 * e / MF_US)), linhas.join("\n")));
    }
    // carga de operacao e meta
    let meta_us = meta / 100.0 * MF_US;
    let mut fin: Vec<Cand> = Vec::new();
    for cand in cands.iter_mut() {
        if let Some(e) = cand.envelope {
            let margem = MARGEM_MIN_US.max(cand.refino_passo);
            let op = (e - margem).max(0.0);
            if op + 1e-9 < meta_us {
                cand.nota = format!("fora: carga de operacao {op:.2} us/mf (envelope {e:.2} - margem {margem:.2}) abaixo da meta {meta_us:.2}");
            } else {
                fin.push(cand.clone());
            }
        }
    }
    // finalistas: maior envelope, depois menor piso, depois menor guarda, depois menor N, depois S2
    fin.sort_by(|a, b| {
        b.envelope.partial_cmp(&a.envelope).unwrap_or(core::cmp::Ordering::Equal)
            .then(a.piso_p50.cmp(&b.piso_p50))
            .then(a.guarda.cmp(&b.guarda))
            .then(a.nmf.cmp(&b.nmf))
            .then(((a.modo == Modo::S1) as u8).cmp(&((b.modo == Modo::S1) as u8)))
    });
    fin.truncate(3);
    c.nota(&format!("## candidatos\n{}", cands.iter().map(|k| format!("  {}: guarda {}, piso p50 {}, envelope {}{}", k.nome(), k.guarda.map_or(String::from("N/A"), |g| format!("{g} us")), k.piso_p50.map_or(String::from("N/A"), |g| format!("{g} us")), k.envelope.map_or(String::from("N/A"), |e| format!("{e:.2} us/mf")), if k.nota.is_empty() { String::new() } else { format!(" ({})", k.nota) })).collect::<Vec<_>>().join("\n")));
    if fin.is_empty() {
        fim(&mut c, None, "nao decidido: nenhum candidato atende a meta de orcamento com integridade, filas e previsibilidade", mudou_taxa, hz0);
        return;
    }
    // FASE 3: confirmacao (3 aberturas x 3 rodadas seguidas na carga de operacao)
    c.nota(&format!("## fase 3: confirmacao ({} finalistas; 3 aberturas x 3 rodadas de {seg3} s na carga de operacao; p99 agrupado com N >= {N_P99})", fin.len()));
    c.n_med_max = c.n_med + fin.len() * 3;
    let mut res: Vec<(Cand, f64, Option<i64>, usize, String)> = Vec::new();
    for cand in fin.iter() {
        let bloco_us = cand.nmf as f64 * MF_US;
        let e = cand.envelope.unwrap_or(0.0);
        let op = (e - MARGEM_MIN_US.max(cand.refino_passo)).max(0.0);
        let mut todos: Vec<i64> = Vec::new();
        let mut p50s: Vec<i64> = Vec::new();
        let mut motivo = String::new();
        let mut feitas = 0;
        for ab in 1..=3 {
            if duracao_medida(&c, 4, seg3) > c.resta_ms() {
                motivo = format!("tempo acabou na abertura {ab}");
                break;
            }
            let ps = medir(&mut c, &format!("confirma {} abertura {ab}", cand.nome()), cand, cand.guarda, &[op, op, op], seg3, 3);
            feitas += 1;
            for p in &ps {
                let r = p.reprova(bloco_us, lim);
                if !r.is_empty() && motivo.is_empty() {
                    motivo = format!("abertura {ab}, carga {op:.2}: {r}");
                }
                todos.extend_from_slice(&p.cadeia);
                p50s.push(p.p50);
            }
            if ps.len() == 3 && ps[2].p50 > ps[0].p50 + PATAMAR_US + TOL_US && motivo.is_empty() {
                motivo = format!("fila/latencia crescendo na abertura {ab}: p50 {} -> {} us", ps[0].p50, ps[2].p50);
            }
            if ps.len() == 3 && ps[2].acum_max > ps[0].acum_max + bloco_us as i64 && motivo.is_empty() {
                motivo = format!("acumulo crescendo na abertura {ab}: {} -> {} us", ps[0].acum_max, ps[2].acum_max);
            }
        }
        if motivo.is_empty() && feitas < 3 {
            motivo = String::from("menos de 3 aberturas");
        }
        if motivo.is_empty() {
            let (mn, mx) = (p50s.iter().min().copied().unwrap_or(0), p50s.iter().max().copied().unwrap_or(0));
            if mx - mn > PATAMAR_US + TOL_US {
                motivo = format!("previsibilidade: p50 entre {mn} e {mx} us nas aberturas (mais de 1 patamar)");
            }
        }
        let p99 = if todos.len() >= N_P99 { pct(&todos, 0.99) } else { None };
        if motivo.is_empty() && p99.is_none() {
            motivo = format!("N insuficiente para o p99: {} cliques (< {N_P99})", todos.len());
        }
        if motivo.is_empty() && lim > 0 && p99.unwrap_or(i64::MAX) > lim + TOL_US {
            motivo = format!("p99 {} us acima do limite {lim} us", p99.unwrap_or(0));
        }
        c.nota(&format!("{}: carga de operacao {op:.2} us/mf; {} cliques; p99 agrupado {}; p50 por rodada {:?} => {}", cand.nome(), todos.len(), p99.map_or(String::from("N/A"), |v| format!("{v} us")), p50s, if motivo.is_empty() { String::from("confirmado nesta rodada (3 aberturas)") } else { format!("sai: {motivo}") }));
        res.push((cand.clone(), op, p99, todos.len(), motivo));
    }
    let mut bons: Vec<&(Cand, f64, Option<i64>, usize, String)> = res.iter().filter(|r| r.4.is_empty()).collect();
    if bons.is_empty() {
        fim(&mut c, None, "nao decidido: nenhum finalista passou na confirmacao", mudou_taxa, hz0);
        return;
    }
    // escolha: menor p99 agrupado; desempate: maior envelope, menor guarda, menor N, S2
    bons.sort_by(|a, b| {
        a.2.cmp(&b.2)
            .then(b.0.envelope.partial_cmp(&a.0.envelope).unwrap_or(core::cmp::Ordering::Equal))
            .then(a.0.guarda.cmp(&b.0.guarda))
            .then(a.0.nmf.cmp(&b.0.nmf))
            .then(((a.0.modo == Modo::S1) as u8).cmp(&((b.0.modo == Modo::S1) as u8)))
    });
    let e = bons[0];
    let empate = bons.len() > 1 && bons[1].2 == e.2;
    let cfg = format!(
        "# sugestao do autoconf ({dir}); aplicar: autoconf aplica {dir}\nrate={}\nblock={}\nmodo={}\nguarda={}\ncarga_operacao_us_mf={:.2}\nenvelope_us_mf={:.2}\np99_cadeia_us={}\ncliques={}\nconfianca={}\n",
        c.hz, e.0.nmf * (c.hz as usize / 8000), if e.0.modo == Modo::S1 { "s1" } else { "s2" }, e.0.guarda.unwrap_or(0), e.1, e.0.envelope.unwrap_or(0.0),
        e.2.unwrap_or(0), e.3, if c.simula || c.rapido { "teste (simula/rapido: nao aplicavel)" } else { "media" }
    );
    let txt = format!("sugerido: {} com guarda {} us; carga de operacao {:.2} us/mf ({:.0}% do microquadro); p99 da cadeia {} us com {} cliques em 3 aberturas{}",
        e.0.nome(), e.0.guarda.unwrap_or(0), e.1, 100.0 * e.1 / MF_US, e.2.unwrap_or(0), e.3, if empate { " (empate no p99 com o 2o: decidido pelo desempate envelope > guarda > N > S2)" } else { "" });
    fim(&mut c, Some(cfg), &txt, mudou_taxa, hz0);
}

fn fim(c: &mut Ctx, cfg: Option<String>, veredito: &str, mudou_taxa: bool, hz0: u32) {
    if mudou_taxa && hz0 > 0 && !c.simula {
        let sub = format!("{}/taxa_volta", c.dir);
        let _ = ulib::fs::mkdir(&sub);
        if let Some(pid) = ulib::spawn("/bin/rig", &format!("taxa {sub} hz={hz0}")) {
            let _ = ulib::wait(pid);
        }
        c.nota(&format!("taxa devolvida a {hz0} Hz (ultima boa)"));
    }
    let conf = if cfg.is_some() && !c.simula && !c.rapido {
        "media (teto sem o Core: sem contadores de pacote IN/OUT a integridade so cobre a saida da cadeia; sem verificacao em outro boot)"
    } else if cfg.is_some() {
        "teste (simula ou rapido: o procedimento rodou, a sugestao nao vale para aplicar)"
    } else {
        "nenhuma (nao decidido)"
    };
    let matriz = format!(
        "medidas (chamadas do rig) {}; passos de dados planejados {} executados {} colhidos {} (com linha varre_ac e cliques brutos){}",
        c.n_med, c.planejados, c.executados, c.colhidos, if c.planejados == c.executados && c.executados == c.colhidos { "" } else { " => DIVERGE" }
    );
    let diverge = !(c.planejados == c.executados && c.executados == c.colhidos);
    let veredito = if diverge && cfg.is_some() { "nao decidido: a matriz divergiu (planejado x executado x colhido)" } else { veredito };
    let cfg = if diverge { None } else { cfg };
    c.nota(&format!(
        "## resultado\n{veredito}\nconfianca: {conf}\nmatriz: {matriz}\nduracao: {} s\nnao medido: contadores por pacote IN/OUT (Core, nao liberado); duplicacao x insercao (entrada analogica); verificacao em outro boot\n\
         nada foi aplicado: para aplicar, `autoconf aplica {}` (grava /state/audio.cfg e guarda a anterior em /state/audio_ultima_boa.cfg). Os apps ainda nao leem /state/audio.cfg.",
        (ulib::uptime_ms() - c.t0) / 1000, c.dir
    ));
    let _ = grava(&format!("{}/relatorio.txt", c.dir), &c.log);
    let _ = grava(&format!("{}/matriz.txt", c.dir), &format!("{matriz}\n"));
    if let Some(cf) = cfg {
        let _ = grava(&format!("{}/sugestao.cfg", c.dir), &cf);
    }
    println!("RESULTADO autoconf: {veredito}");
    ulib::passo(&format!("autoconf: {}", &veredito[..veredito.len().min(150)]));
}

/// `autoconf aplica <pasta>`: grava a sugestao em /state/audio.cfg, guardando a anterior. So aplica confianca "media".
fn aplica(dir: &str) {
    let s = le(&format!("{dir}/sugestao.cfg"));
    if s.is_empty() {
        println!("autoconf aplica: {dir}/sugestao.cfg nao existe (nao decidido?): nada aplicado");
        return;
    }
    if !s.contains("confianca=media") {
        println!("autoconf aplica: a sugestao nao tem confianca 'media' (teste ou baixa): nada aplicado");
        return;
    }
    let _ = ulib::fs::mkdir("/state");
    let ant = le("/state/audio.cfg");
    if !ant.is_empty() {
        let _ = grava("/state/audio_ultima_boa.cfg", &ant);
    }
    if grava("/state/audio.cfg", &s) {
        println!("autoconf aplica: /state/audio.cfg gravado (anterior em /state/audio_ultima_boa.cfg)");
    } else {
        println!("autoconf aplica: falhou ao gravar /state/audio.cfg");
    }
}
