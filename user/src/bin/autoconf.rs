//! autoconf: o LeanOS descobre a propria configuracao de audio (docs/AUTOCONFIG_PROPOSTA.md, ok do usuario em 2026-12-05; revisao
//! da secao 0 com ok da gestora as 12:03: cinco fronteiras, recuperabilidade eliminatoria, distancias no relatorio).
//!
//! Com o setup fixo (interface e taxa), mede sozinho, pelo `rig` como processo filho, os cenarios de bloco (S1 com N = 1, 2 e 4
//! microquadros; S2, bloco variavel) e de guarda, e SUGERE a configuracao com o criterio explicito abaixo. Nunca aplica sozinho:
//! `autoconf aplica <pasta>` grava a sugestao em /state/audio.cfg (e guarda a anterior como ultima boa). Sem chute: quando nao ha
//! evidencia suficiente a saida e "nao decidido".
//!
//! Uso: `autoconf [pasta] [taxa=192000] [meta=50] [lim=0] [tempo=75] [todos=1] [rapido=1] [simula=1]`
//!   pasta   onde gravar (padrao /dados/autoconfig/rNNN);
//!   taxa    taxa do setup (padrao: a ativa); se mudar, volta a original no fim;
//!   degrau  degrau da cadeia (D0 vazia, padrao; D1 ganho ... D4), so rotulo na linha 2 do relatorio (o Lab compara taxa x degrau);
//!   meta    orcamento minimo da carga de operacao, % do microquadro de 125 us (padrao 50);
//!   lim     limite absoluto de latencia da cadeia no p99 agrupado (us; 0 = sem limite);
//!   tempo   orcamento total em minutos (padrao 180 = 4x os ~45 min esperados; regra do usuario 2026-12-05 14:22);
//!   todos   candidatos S2 e S1 com N = 1, 2 e 4 microquadros (padrao: S2 e S1 N=1, o 1o prototipo, ~45 min com passos de 30 s);
//!   rapido  passos de 3 s (so para testar o procedimento no QEMU: nao decide nada real);
//!   exercita so com rapido=1 (QEMU, aparelho falso): os criterios ficam no relatorio mas nao eliminam, para as fases 2-4 rodarem
//!           com o rig de verdade; a sugestao e sempre "teste" (nunca aplicavel);
//!   simula  troca o rig por um modelo (testa a busca e a decisao sem audio; nunca grava sugestao aplicavel).
//!
//! Fases (na tela so "autoconf n/N descricao" por medida e o resultado):
//!   0 descoberta (taxa, USB, ultima boa);
//!   1 piso: guarda 625 -> 0 sem carga, por candidato (625 e acomodacao, descartado);
//!   2 fronteiras: carga C2 em grade grossa e refino de CADA fronteira (latencia, previsibilidade, agregacao, integridade) entre o
//!     ultimo ponto bom e o primeiro ruim;
//!   3 recuperacao (eliminatoria): carga 0, sobrecarga (1a carga com perda), 3 passos de carga 0, com a fila amostrada 1/s;
//!   4 confirmacao: ate 3 finalistas, 5 aberturas x 3 passos de 30 s na carga de operacao, com traco (decisao do usuario
//!     2026-12-05): previsibilidade DENTRO da abertura elimina; a dispersao ENTRE aberturas (p50 por abertura em microquadros:
//!     min, max, patamares) e medida, vira o atributo "sensivel a abertura" e desempata (menor ganha); so elimina
//!     relativamente: um finalista com mais de 1 patamar sai se outro finalista da mesma rodada tem 1 so.
//! Carga de operacao = (fronteira de agregacao) - margem; sem a agregacao medida, a integridade, com a confianca rebaixada.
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

// ---- alocador: bloco fixo no .bss, sem liberar (o processo vive ~75 min e le ~100 resultados pequenos) ----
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

// ---- parametros calibrados (cada um com a origem; docs/AUTOCONFIG_PROPOSTA.md item 6 e secao 0) ----
/// Microquadro USB high-speed (us): a carga sintetica C2 e dada em us por microquadro (P2 do #0189: espera = carga x n/N por chamada).
const MF_US: f64 = 125.0;
/// Jitter maximo dentro do patamar da cadeia (us). Origem: #0189, pior jitter nos 216 passos validos = 6 us; margem ate 10.
const JITTER_MAX: i64 = 10;
/// Acumulo maximo na entrada do rig, em blocos de N quadros. Origem: #0189, maior acumulo num passo valido = 369 us (S1 a 123 us/mf,
/// 2,95 blocos de 125 us); 3 blocos aceita esse caso e recusa os 8000 us dos passos com perda (124 us/mf).
const ACUM_MAX_BLOCOS: f64 = 3.0;
/// Patamar da cadeia (us): o p50 anda em degraus de 1 microquadro (#0175-#0192). Entre aberturas, aceita-se 1 degrau (H6 do #0189).
const PATAMAR_US: i64 = 125;
/// Fronteira de latencia: p50 da cadeia >= p50 da carga 0 + meio patamar (regra do refino do rig, #0189).
const LAT_DEGRAU_US: i64 = 62;
/// Tolerancia de patamar (us). Origem: regra pre-registrada do #0184/#0189 (limite + 5 us).
const TOL_US: i64 = 5;
/// Fronteira de agregacao (secao 0.1, proposta): blocos com mais de 1 microquadro de quadros acima de 1% das chamadas, ou chamadas por
/// microquadro abaixo de 90% das da carga 0. Origem: #0192, S2 com n > N em <= 0,008% ate 120 us/mf e 37-39% a 123.
const AGREG_FRAC_MAX: f64 = 0.01;
const AGREG_CPM_MIN: f64 = 0.90;
/// Margem entre a fronteira e a carga de operacao: o maior entre 5% do microquadro e a resolucao do refino (proposta item 2.4).
const MARGEM_MIN_US: f64 = 6.25;
/// N minimo de cliques para o p99 agrupado entrar na decisao (correcao 4 do usuario, 2026-12-05: abaixo disso e exploratorio).
const N_P99: usize = 1000;
/// Aberturas por finalista na confirmacao (decisao do usuario 2026-12-05: >= 5, para estimar a dispersao entre aberturas).
const N_ABERT: usize = 5;

/// Patamares do p50 por abertura: (numero de patamares distintos em degraus de 1 microquadro, min, max). Dois p50 no mesmo
/// patamar se diferem ate PATAMAR_US/2 + TOL_US (meio degrau).
fn patamares(v: &[i64]) -> (usize, i64, i64) {
    if v.is_empty() {
        return (0, 0, 0);
    }
    let mut w = v.to_vec();
    w.sort();
    let mut n = 1;
    let mut base = w[0];
    for &x in &w[1..] {
        if x - base > PATAMAR_US / 2 + TOL_US {
            n += 1;
            base = x;
        }
    }
    (n, w[0], w[w.len() - 1])
}
/// Grade grossa da carga (fracao do microquadro) e pontos do refino por fronteira; teto de pontos de refino por candidato.
const GRADE: [f64; 7] = [0.0, 0.50, 0.75, 0.88, 0.94, 0.97, 0.99];
const REFINO_PONTOS: usize = 3;
const REFINO_MAX: usize = 9;
/// Recuperacao: a fila PCM do passo volta ao nivel da carga 0 inicial + 1 bloco nas ultimas 5 amostras (1/s). Origem: #0192, fila PCM
/// maxima 109-114 us nos passos de carga 0 iniciais e 2375-2458 us depois do controle de 124 us/mf.
const RECUP_AMOSTRAS_FIM: usize = 5;
/// Rampa da sobrecarga (pre-registro da gestora 2026-12-05 19:05, para o #0201): sobrecarga = 1a carga com perda REAL (`integro()`
/// falso; acumulo de fila sozinho NAO conta). Tenta a 1a carga com perda da fase 2 (se houver) e depois 125 -> 127 -> 130 us/mf,
/// parando na primeira que perde; nenhuma perdeu = "nao medida" com o motivo. #0200: a 123,70 us/mf (fila 755 us > 375 us) e no
/// controle S1 N=4mf a 125,00 us/mf nada se perdeu e a recuperabilidade ficou nao medida.
const RAMPA_SOBRECARGA: [f64; 3] = [125.0, 127.0, 130.0];
/// Rampa do controle S1 N=4mf da camada 1 (ajuste do pre-registro, gestora 2026-12-06 06:24, ANTES de haver dado do 96 kHz): no
/// #0201 (48 kHz) o controle nao perdeu a 125, 127 nem 130 us/mf e a camada 1 ficou parcial.
const RAMPA_CONTROLE: [f64; 5] = [125.0, 127.0, 130.0, 140.0, 150.0];

// ---- candidatos ----
#[derive(Clone, Copy, PartialEq)]
enum Modo {
    S1,
    S2,
}
/// Uma fronteira: ultima carga boa (todas as menores tambem boas) e primeira ruim; `medida` = algum passo teve a metrica.
#[derive(Clone, Default)]
struct Fr {
    bom: Option<f64>,
    ruim: Option<f64>,
    medida: bool,
    motivo: String,
}
impl Fr {
    fn resolucao(&self) -> Option<f64> {
        Some(self.ruim? - self.bom?)
    }
}
#[derive(Clone)]
struct Cand {
    modo: Modo,
    /// microquadros por bloco (S1); no S2 o bloco e variavel e N so normaliza a carga (1 microquadro)
    nmf: usize,
    guarda: Option<i64>,
    piso_p50: Option<i64>,
    /// latencia, previsibilidade, agregacao, integridade
    fr: [Fr; 4],
    /// carga de operacao e a fronteira que a definiu
    op: Option<f64>,
    op_base: &'static str,
    margem: f64,
    /// recuperabilidade: Some(true/false) medida; None nao medida. `sobrecarga` = carga do controle negativo
    recupera: Option<bool>,
    sobrecarga: Option<f64>,
    recup_txt: String,
    nota: String,
    /// 1a carga da fase 2 com perda REAL (nao so fila): ponto de partida da sobrecarga da recuperacao
    perda1: Option<f64>,
}
const FR_NOMES: [&str; 4] = ["latencia", "previsibilidade", "agregacao", "integridade"];
impl Cand {
    fn novo(modo: Modo, nmf: usize) -> Cand {
        Cand { modo, nmf, guarda: None, piso_p50: None, fr: Default::default(), op: None, op_base: "", margem: 0.0, recupera: None, sobrecarga: None, recup_txt: String::new(), nota: String::new(), perda1: None }
    }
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
    fn integ(&self) -> &Fr {
        &self.fr[3]
    }
    fn agreg(&self) -> &Fr {
        &self.fr[2]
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
    npat: i64,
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
    /// agregacao: fracao das chamadas (S2: blocos executados; S1: leituras da captura) com mais de 1 microquadro de quadros, e chamadas
    /// por microquadro
    ag_frac: Option<f64>,
    cpm: Option<f64>,
    cadeia: Vec<i64>,
    /// round trip DIRETO (clique -> 1o retorno, sem a cadeia) p50 do passo, em us (0 = nao lido): separa o patamar do caminho USB do
    /// patamar da cadeia na varredura de aberturas (#0202: 0 reinicios em 26 chamadas e o direto em 5 patamares, H-g)
    direto_p50: i64,
    /// custo da cadeia por bloco no passo, P99,9 e max (us; -1 = nao lido): linha `INFO varre` do rig (degraus da cadeia)
    custo_p999: f64,
    /// latencia declarada da cadeia em amostras (ABI v2; -1 = rig nao informou)
    lat_decl: i64,
    custo_max: f64,
    /// custo medio por bloco (us) e blocos acima da janela (`violacoes` do rig) no passo; -1 = nao lido (linha de base 2026-12-09)
    custo_med: f64,
    viol_blocos: i64,
    /// serie da fila (rig serie=1): (t_ms, fila_pcm_max_us, acumulo_us) por segundo
    serie: Vec<(u64, i64, i64)>,
    /// contadores por pacote do kernel no passo (rig `varre_pacotes`, Core fase 1): IN erro, IN missed, IN overrun, IN faltando
    /// (esperados - concluidos), OUT erro, OUT underrun, OUT pendentes (submetidos - concluidos), IN esperados.
    /// None = kernel sem os contadores (integridade so pelo rig, confianca media).
    pk: Option<[i64; 8]>,
}
/// Passos de dados com / sem os contadores por pacote (decide a confianca da INTEGRIDADE: alta so com todos com contadores).
static PK_COM: AtomicUsize = AtomicUsize::new(0);
static PK_SEM: AtomicUsize = AtomicUsize::new(0);
impl Passo {
    /// Provas DIRETAS de perda nos contadores (eliminatorias): IN erro/missed/overrun 0, OUT erro/underrun 0, OUT submetidos =
    /// concluidos. O IN "faltando" e SO INFORMATIVO (decisao da gestora 2026-12-05 15:34): no #0198 deu 12-13 em 26/26 passos (~50 ppm),
    /// inclusive na carga 0, com zero erro e integridade bit a bit; H1 (relogio arquitetural x relogio de microquadro do xHCI) pendente.
    /// Quando H1 for decidida, volta ao criterio com o esperado correto.
    fn pk_ok(&self) -> bool {
        self.pk.map_or(true, |k| k[0] == 0 && k[1] == 0 && k[2] == 0 && k[4] == 0 && k[5] == 0 && k[6] == 0)
    }
    fn integro(&self) -> bool {
        self.cliques >= 5 && self.sem_ret == 0 && self.erros == 0 && self.underruns == 0 && self.perdas == 0 && self.seq_ok && self.bit_ok
            && self.recusados == 0 && self.perd_ent == 0 && self.a_mais.unwrap_or(0) == 0 && self.pk_ok()
    }
    fn txt_integ(&self) -> String {
        format!(
            "cliques {}, sem retorno {}, erros {}, underruns {}, perdas {}, sequencia {}, bit a bit {}, recusados {}, perdidos na entrada {}, a mais na saida {}, pacotes {}",
            self.cliques, self.sem_ret, self.erros, self.underruns, self.perdas, ok(self.seq_ok), ok(self.bit_ok), self.recusados, self.perd_ent,
            self.a_mais.map_or(String::from("N/A"), |v| v.to_string()),
            self.pk.map_or(String::from("N/A"), |k| format!("IN erro {} missed {} overrun {} faltando {} ({}; so informativo, H1 sustentada no #0200: faltando 0 em 26/26 pelo MFINDEX; hipotese, nao confirmacao) OUT erro {} underrun {} pendentes {}",
                k[0], k[1], k[2], k[3], if k[7] > 0 { format!("{:.1} ppm", k[3] as f64 * 1e6 / k[7] as f64) } else { String::from("ppm N/A") }, k[4], k[5], k[6]))
        )
    }
    /// motivo de reprovar na INTEGRIDADE (vazio = passa): integridade do rig ou acumulo na entrada
    fn reprova_integ(&self, bloco_us: f64) -> String {
        let mut m = Vec::new();
        if !self.integro() {
            m.push(format!("integridade ({})", self.txt_integ()));
        }
        if self.acum_max as f64 > ACUM_MAX_BLOCOS * bloco_us + TOL_US as f64 {
            m.push(format!("fila: acumulo {} us > {:.0} us ({} blocos)", self.acum_max, ACUM_MAX_BLOCOS * bloco_us, ACUM_MAX_BLOCOS));
        }
        m.join("; ")
    }
    /// motivo de reprovar no piso e na confirmacao (integridade + previsibilidade + limite do p99 por passo, exploratorio)
    fn reprova(&self, bloco_us: f64, lim: i64) -> String {
        let mut m = Vec::new();
        let r = self.reprova_integ(bloco_us);
        if !r.is_empty() {
            m.push(r);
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
/// Buffer de leitura unico (o alocador nao libera: 256 KB por leitura x 2 arquivos por passo esgotava o heap no QEMU, 2026-12-05)
struct Buf(UnsafeCell<[u8; 256 * 1024]>);
unsafe impl Sync for Buf {}
static LEITURA: Buf = Buf(UnsafeCell::new([0; 256 * 1024]));
fn le(path: &str) -> String {
    // processo de uma thread so: o buffer nunca e usado por duas leituras ao mesmo tempo
    let b = unsafe { &mut *LEITURA.0.get() };
    match ulib::read_file(path, b) {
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
/// Histograma do rig ("q:c q:c 63+:c" ou N/A) -> pares (quadros, chamadas); o balde 63+ conta como 63 (subestima os quadros).
fn hist(s: &str) -> Vec<(u64, u64)> {
    s.split_whitespace()
        .filter_map(|t| {
            let (q, c) = t.split_once(':')?;
            Some((q.trim_end_matches('+').parse().ok()?, c.trim_end_matches(';').parse().ok()?))
        })
        .collect()
}
/// (fracao das chamadas com mais de `limiar` quadros, chamadas por microquadro) de um histograma
fn agreg_de(h: &[(u64, u64)], limiar: u64, fpm: u64) -> Option<(f64, f64)> {
    let n: u64 = h.iter().map(|x| x.1).sum();
    let q: u64 = h.iter().map(|x| x.0 * x.1).sum();
    if n == 0 || q == 0 {
        return None;
    }
    let acima: u64 = h.iter().filter(|x| x.0 > limiar).map(|x| x.1).sum();
    Some((acima as f64 / n as f64, n as f64 * fpm as f64 / q as f64))
}

/// Le o resultado de uma chamada do rig: um Passo por linha `INFO varre:`, com as linhas irmas, os cliques brutos e a serie da fila.
/// `fpm` = quadros por microquadro; `leitura` = agregacao pelas leituras da captura (S1) em vez dos blocos executados (S2).
fn le_passos(dir: &str, fpm: u64, leitura: bool) -> Vec<Passo> {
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
            p.npat = r.find("transicoes_entre_patamares ").and_then(|i| num_apos(&r[i..], "(")).unwrap_or(99);
            p.erros = num_apos(r, "erros ").unwrap_or(-1);
            p.underruns = num_apos(r, "underruns ").unwrap_or(-1);
            p.perdas = num_apos(r, "perdas ").unwrap_or(-1);
            p.perd_ent = -1;
            p.recusados = -1;
            v.push(p);
        } else if let Some(p) = v.last_mut() {
            if l.starts_with("INFO varre_integridade:") {
                p.seq_ok = l.contains("sequencia OK");
                // com cadeia que nao e passa-direto (ganho, NAM) a comparacao bit a bit e N/A: nao reprova (degraus da cadeia)
                p.bit_ok = l.contains("bit a bit sim") || l.contains("bit a bit N/A");
                p.recusados = num_apos(l, "recusados pela saida ").unwrap_or(-1);
                p.perd_ent = num_apos(l, "perdidos na entrada ").unwrap_or(-1);
            } else if l.starts_with("INFO varre_pacotes:") {
                if !l.contains("N/A") {
                    let i = l.find("IN ok ").unwrap_or(0);
                    let o = l.find("| OUT").unwrap_or(0);
                    let (a, b) = (&l[i..], &l[o..]);
                    p.pk = Some([
                        num_apos(a, " erro ").unwrap_or(-1), num_apos(a, " missed ").unwrap_or(-1), num_apos(a, " overrun ").unwrap_or(-1),
                        num_apos(a, " faltando ").unwrap_or(i64::MAX / 4), num_apos(b, " erro ").unwrap_or(-1), num_apos(b, " underrun ").unwrap_or(-1),
                        num_apos(b, " pendentes ").unwrap_or(-1), num_apos(a, " esperados ").unwrap_or(0),
                    ]);
                }
            } else if l.starts_with("INFO varre_acumulo:") {
                p.acum_max = num_apos(l, "maior durante o passo ").unwrap_or(i64::MAX);
            } else if l.starts_with("INFO varre_decomp:") {
                if let Some(i) = l.find("anel min ") {
                    p.anel_max = num_apos(&l[i..], " max ").unwrap_or(-1);
                }
            } else if l.starts_with("INFO varre_blocos:") {
                let bl = l.split("quadros por bloco executado ").nth(1).and_then(|r| r.split(';').next()).unwrap_or("");
                let rd = l.split("quadros por leitura da captura ").nth(1).unwrap_or("");
                if let Some((f, c)) = agreg_de(&hist(if leitura { rd } else { bl }), fpm, fpm) {
                    p.ag_frac = Some(f);
                    p.cpm = Some(c);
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
                    // direto,cadeia[,instante]: o #0195 trouxe a 3a coluna e o split_once lia "cadeia,instante" (0 cliques na confirmacao)
                    if let Some(b) = x.split(',').nth(1) {
                        if let Ok(b) = b.trim().parse::<i64>() {
                            if b > 0 {
                                p.cadeia.push(b);
                            }
                        }
                    }
                }
                // serie da fila (so com serie=1): t_ms,anel_min,anel_media,anel_max,pcm_min,pcm_media,pcm_max,n,acumulo_us,acumulo_max_us
                for x in le(&format!("{dir}/fila_{:03}.txt", k)).lines().filter(|x| x.as_bytes().first().is_some_and(|b| b.is_ascii_digit())) {
                    let c: Vec<i64> = x.split(',').map(|y| y.trim().parse().unwrap_or(-1)).collect();
                    if c.len() >= 10 {
                        p.serie.push((c[0] as u64, c[6], c[8]));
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
    // posto mais proximo (nearest rank): posto = ceil(n * p), sem interpolacao; a MESMA definicao do rig (pct_exato), para o Lab
    // comparar sem conversao (percentil_def no relatorio)
    let mut s = v.to_vec();
    s.sort_unstable();
    let x = s.len() as f64 * p;
    let r0 = x as usize;
    let posto = (if (r0 as f64) < x { r0 + 1 } else { r0 }).clamp(1, s.len());
    Some(s[posto - 1])
}

// ---- fronteiras ----
enum Ver {
    Bom,
    Ruim(String),
    Na,
}
/// Percorre os passos em carga crescente: `bom` = maior carga com todas as menores boas; `ruim` = primeira carga ruim.
fn fronteira(ps: &[Passo], f: &dyn Fn(&Passo) -> Ver) -> Fr {
    let mut v: Vec<&Passo> = ps.iter().filter(|p| !p.aquec).collect();
    v.sort_by(|a, b| a.carga.partial_cmp(&b.carga).unwrap_or(core::cmp::Ordering::Equal));
    let mut fr = Fr::default();
    for p in v {
        match f(p) {
            Ver::Na => {}
            Ver::Bom => {
                fr.medida = true;
                if fr.ruim.is_none() {
                    fr.bom = Some(p.carga);
                }
            }
            Ver::Ruim(m) => {
                fr.medida = true;
                if fr.ruim.is_none() {
                    fr.ruim = Some(p.carga);
                    fr.motivo = format!("a {:.2} us/mf: {m}", p.carga);
                }
            }
        }
    }
    fr
}
fn fronteiras(ps: &[Passo], bloco_us: f64) -> [Fr; 4] {
    let base = ps.iter().filter(|p| !p.aquec).min_by(|a, b| a.carga.partial_cmp(&b.carga).unwrap_or(core::cmp::Ordering::Equal)).cloned().unwrap_or_default();
    let lat = fronteira(ps, &|p| {
        if p.cliques < 5 || p.p50 == 0 {
            Ver::Ruim(String::from("sem cliques pela cadeia"))
        } else if p.p50 >= base.p50 + LAT_DEGRAU_US {
            Ver::Ruim(format!("cadeia p50 {} us (carga 0: {} us)", p.p50, base.p50))
        } else {
            Ver::Bom
        }
    });
    let prev = fronteira(ps, &|p| {
        if p.jitter > JITTER_MAX {
            Ver::Ruim(format!("jitter dentro do patamar {} us > {JITTER_MAX} us", p.jitter))
        } else if p.npat > base.npat.max(1) {
            Ver::Ruim(format!("{} patamares no passo (carga 0: {})", p.npat, base.npat))
        } else {
            Ver::Bom
        }
    });
    let ag = fronteira(ps, &|p| match (p.ag_frac, p.cpm, base.cpm) {
        (Some(f), Some(c), Some(c0)) => {
            if f > AGREG_FRAC_MAX {
                Ver::Ruim(format!("{:.2}% das chamadas com mais de 1 microquadro (limiar {:.0}%)", 100.0 * f, 100.0 * AGREG_FRAC_MAX))
            } else if c < AGREG_CPM_MIN * c0 {
                Ver::Ruim(format!("chamadas por microquadro {c:.2} (carga 0: {c0:.2}; limiar {:.0}%)", 100.0 * AGREG_CPM_MIN))
            } else {
                Ver::Bom
            }
        }
        _ => Ver::Na,
    });
    let integ = fronteira(ps, &|p| {
        let r = p.reprova_integ(bloco_us);
        if r.is_empty() {
            Ver::Bom
        } else {
            Ver::Ruim(r)
        }
    });
    [lat, prev, ag, integ]
}
fn fr_txt(f: &Fr, op: Option<f64>) -> String {
    if !f.medida {
        return String::from("NAO MEDIDA");
    }
    let dist = |x: f64| op.map_or(String::new(), |o| format!("; distancia do ponto {:+.2} us/mf ({:+.1}% do microquadro)", x - o, 100.0 * (x - o) / MF_US));
    match (f.bom, f.ruim) {
        (Some(b), Some(r)) => format!("comeca entre {b:.2} e {r:.2} us/mf (resolucao {:.2}; {}){}", r - b, f.motivo, dist(b)),
        (Some(b), None) => format!("nao alcancada ate {b:.2} us/mf (limite inferior){}", dist(b).replace("distancia do ponto ", "distancia do ponto >= ")),
        (None, Some(_)) => format!("ja na menor carga medida ({})", f.motivo),
        (None, None) => String::from("NAO MEDIDA"),
    }
}

// ---- execucao ----
struct Ctx {
    dir: String,
    hz: u32,
    rapido: bool,
    simula: bool,
    /// exercita=1 (so com rapido=1): nada elimina, so para o procedimento inteiro rodar com o rig no QEMU
    exercita: bool,
    t0: u64,
    tempo_ms: u64,
    n_med: usize,
    n_med_max: usize,
    planejados: usize,
    executados: usize,
    colhidos: usize,
    series_prev: usize,
    series_col: usize,
    log: String,
    csv: String,
    /// patamares.txt: p50 e patamar (multiplos de 125 us) de CADA passo, em todas as aberturas (pedido da gestora 19:05: testar a
    /// H1 "faixa da camada 3 estreita" com dados)
    pat: String,
    /// linhas-chave (candidatos, distancias) para o resumo.txt: o grep do sh le so ~16 KB e o relatorio passa disso
    resumo: String,
    /// traco T0-T10 do rig (traco=1) nas proximas medidas: recuperacao e confirmacao (decidir H1 x H2 do #0195)
    traco: bool,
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
    fn fpm(&self) -> u64 {
        (self.hz as u64 / 8000).max(1)
    }
}

/// Uma medida = uma chamada do rig (uma abertura do fluxo). `cargas` vazio = varredura da guarda 625 -> 0 sem carga. `serie` liga a
/// amostragem da fila 1/s (rig serie=1).
fn medir(c: &mut Ctx, rot: &str, cand: &Cand, guarda: Option<i64>, cargas: &[f64], seg: u64, previstos: usize, serie: bool) -> Vec<Passo> {
    c.n_med += 1;
    c.n_med_max = c.n_med_max.max(c.n_med);
    c.planejados += previstos;
    if serie {
        c.series_prev += previstos;
    }
    ulib::passo(&format!("autoconf {}/{}: {rot}", c.n_med, c.n_med_max));
    let sub = format!("{}/m{:02}", c.dir, c.n_med);
    let _ = ulib::fs::mkdir(&sub);
    let passos = if c.simula {
        simula(cand, guarda, cargas, seg, serie)
    } else {
        let n = cand.nmf * c.fpm() as usize;
        let bloco = if cand.modo == Modo::S1 { "fixo" } else { "var" };
        let gtxt = match guarda {
            Some(g) => format!("ini={g} min={g}"),
            None => String::from("ini=625 min=0 passo=125"),
        };
        let mut a = format!("vivo {sub} passa malha varre block={n} seg={seg} {gtxt} cadeia=vazia prime=0 fila=1 continua bloco={bloco} traco={} crit=mf refino=0 ac=1", c.traco as u8);
        if serie {
            a.push_str(" serie=1");
        }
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
        le_passos(&sub, c.fpm(), cand.modo == Modo::S1)
    };
    let dados: Vec<Passo> = passos.into_iter().filter(|p| !p.aquec).collect();
    c.executados += dados.len();
    let com = dados.iter().filter(|p| p.pk.is_some()).count();
    PK_COM.fetch_add(com, Ordering::Relaxed);
    PK_SEM.fetch_add(dados.len() - com, Ordering::Relaxed);
    c.colhidos += dados.iter().filter(|p| c.simula || p.a_mais.is_some()).count();
    if serie {
        c.series_col += dados.iter().filter(|p| !p.serie.is_empty()).count();
    }
    for p in &dados {
        let fmax = p.serie.iter().map(|x| x.1).max();
        c.csv.push_str(&format!(
            "{},{},{},{},{:.2},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            c.n_med, cand.chave(), rot.replace(',', ";"), p.guarda, p.carga, p.cliques, p.p50, p.p99, p.max, p.jitter, p.npat, p.perdas, p.underruns,
            ok(p.seq_ok), ok(p.bit_ok), p.acum_max, p.anel_max, p.fora_pct.map_or(String::from("N/A"), |v| format!("{v:.2}")),
            p.ag_frac.map_or(String::from("N/A"), |v| format!("{:.3}", 100.0 * v)), p.cpm.map_or(String::from("N/A"), |v| format!("{v:.3}")),
            p.cadeia.len(), p.serie.len(), fmax.map_or(String::from("N/A"), |v| v.to_string())
        ));
    }
    let _ = grava(&format!("{}/cenarios.csv", c.dir), &c.csv);
    for (i, p) in dados.iter().enumerate() {
        c.pat.push_str(&format!("m{:02} {} {} {} {} {:.2} {} {} {}\n", c.n_med, cand.chave(), rot.replace(' ', "_"), i + 1, p.guarda, p.carga, p.p50,
            (p.p50 + PATAMAR_US / 2).div_euclid(PATAMAR_US), ok(p.integro())));
    }
    let _ = grava(&format!("{}/patamares.txt", c.dir), &c.pat);
    if dados.len() != previstos {
        c.nota(&format!("AVISO: medida {} ({rot}): {} passos de dados, previstos {previstos}", c.n_med, dados.len()));
    }
    dados
}

/// Modelo para `simula=1` (testa a busca e a decisao sem audio; numeros do #0189/#0192, so para exercitar o codigo):
/// teto de integridade 123 us/mf nos dois modos; S2 125 us abaixo do S1 sem carga; N maior soma 1 microquadro por microquadro a mais;
/// latencia sobe 1 patamar acima de 110 us/mf; agregacao a partir de 120 us/mf (38% das chamadas) e 98% acima de 123; depois da
/// sobrecarga, a fila PCM fica em 2400 us por 2 s e volta a 110 us (pico transitorio), exceto o S1 N=4mf, que fica alto e 1 patamar acima
/// (ocupacao residual: a recuperabilidade o elimina). O S1 N=4mf so perde acima de 126 us/mf (no #0200 nao perdeu a 125): a rampa
/// da sobrecarga passa por 125 (nao perde) e mede a 127.
fn simula(cand: &Cand, guarda: Option<i64>, cargas: &[f64], seg: u64, serie: bool) -> Vec<Passo> {
    let base = match cand.modo {
        Modo::S1 => 1375 + 125 * (cand.nmf as i64 - 1) * 2,
        Modo::S2 => 1250,
    };
    let residual = cand.modo == Modo::S1 && cand.nmf == 4;
    let mk = |g: i64, carga: f64, depois: bool| {
        let mut p = Passo { guarda: g, carga, cliques: (seg as i64 * 49) / 10, seq_ok: true, bit_ok: true, jitter: 3, npat: 1, a_mais: Some(0), fora_pct: Some(1.0), pk: Some([0, 0, 0, 0, 0, 0, 0, 240000]), ..Default::default() };
        let ok = carga <= if residual { 126.0 } else { 123.0 };
        p.perdas = if ok { 0 } else { 9000 };
        p.seq_ok = ok;
        p.recusados = 0;
        p.perd_ent = 0;
        p.npat = if ok { 1 } else { 3 };
        p.p50 = base + if carga > 110.0 || (depois && residual) { 125 } else { 0 };
        p.p99 = p.p50 + 125;
        p.max = p.p99;
        p.acum_max = if ok { 250 } else { 8000 };
        p.anel_max = 250;
        p.ag_frac = Some(if carga > 123.0 { 0.98 } else if carga > 120.0 { 0.38 } else { 0.0 });
        p.cpm = Some(if carga > 123.0 { 0.08 } else if carga > 120.0 { 0.85 } else { 1.0 });
        let n = p.cliques as usize;
        p.cadeia = (0..n).map(|k| if k % 50 == 0 { p.p50 + 125 } else { p.p50 }).collect();
        if serie {
            p.serie = (1..=seg).map(|s| {
                let f = if !ok { 2400 } else if depois && (residual || s <= 2) { 2400 } else { 110 };
                (s * 1000, f, 120)
            }).collect();
        }
        p
    };
    if cargas.is_empty() {
        let mut v = Vec::new();
        let mut g = 625;
        while g >= 0 {
            v.push(mk(g, 0.0, false));
            g -= 125;
        }
        v
    } else {
        let g = guarda.unwrap_or(0);
        let mut v = vec![Passo { aquec: true, ..mk(g, 0.0, false) }];
        let mut depois = false;
        for &x in cargas {
            v.push(mk(g, x, depois));
            depois |= x > 123.0;
        }
        v
    }
}

fn duracao_medida(c: &Ctx, passos: usize, seg: u64) -> u64 {
    // ~2,7 s de pausa + acomodacao por passo; ~8 s para abrir o fluxo; 5 s de aquecimento
    if c.simula {
        return 0;
    }
    passos as u64 * (seg * 1000 + 2700) + 16000
}

/// Recuperacao: passos [carga 0, sobrecarga, 0, 0, 0] na mesma abertura. Devolve (Some(recuperou) | None nao medida, texto).
fn avalia_recup(ps: &[Passo], bloco_us: f64) -> (Option<bool>, String) {
    if ps.len() < 5 {
        return (None, format!("nao medida: {} passos de {} previstos", ps.len(), 5));
    }
    let (base, sob) = (&ps[0], &ps[1]);
    if sob.integro() {
        return (None, format!("nao medida: o controle negativo ({:.2} us/mf) nao perdeu nada", sob.carga));
    }
    let mediana = |v: &[i64]| pct(v, 0.5);
    let nivel0 = mediana(&base.serie.iter().map(|x| x.1).collect::<Vec<_>>());
    let limiar = nivel0.map(|n| n + bloco_us as i64);
    let mut linhas = vec![format!(
        "carga 0 inicial: cadeia p50 {} us, fila PCM (mediana das amostras) {}; sobrecarga {:.2} us/mf (1a com perda real): perdas {}, fila PCM maior {}",
        base.p50,
        nivel0.map_or(String::from("N/A (sem serie)"), |n| format!("{n} us")),
        sob.carga,
        sob.perdas,
        sob.serie.iter().map(|x| x.1).max().map_or(String::from("N/A"), |m| format!("{m} us"))
    )];
    let mut ultimo = None;
    for (i, r) in ps[2..5].iter().enumerate() {
        let p50_ok = (r.p50 - base.p50).abs() <= TOL_US && r.cliques >= 5;
        let fs: Vec<i64> = r.serie.iter().map(|x| x.1).collect();
        let (fila_ok, ftxt) = match limiar {
            Some(lim) if !fs.is_empty() => {
                let fim = mediana(&fs[fs.len().saturating_sub(RECUP_AMOSTRAS_FIM)..]).unwrap_or(0);
                let pico = fs.iter().copied().max().unwrap_or(0);
                // tempo ate voltar: 1a amostra a partir da qual todas ficam <= limiar
                let volta = (0..fs.len()).find(|&k| fs[k..].iter().all(|&x| x <= lim)).map(|k| r.serie[k].0);
                let classe = if fim > lim { "ocupacao residual" } else if pico > lim { "pico transitorio" } else { "sem pico" };
                (Some(fim <= lim), format!("fila PCM pico {pico} us, nivel final {fim} us (limiar {lim} us) => {classe}{}", volta.map_or(String::new(), |t| format!(", volta em {:.1} s", t as f64 / 1000.0))))
            }
            _ => (None, String::from("fila: serie nao medida")),
        };
        linhas.push(format!("  recuperacao {}: cadeia p50 {} us ({}), integridade {}; {ftxt}", i + 1, r.p50, if p50_ok { "volta ao inicial" } else { "NAO volta" }, ok(r.integro())));
        ultimo = Some((p50_ok && r.integro(), fila_ok));
    }
    match ultimo {
        Some((true, Some(true))) => (Some(true), format!("recupera (sobrecarga {:.2} us/mf; 3o passo de carga 0 no estado inicial)\n{}", sob.carga, linhas.join("\n"))),
        Some((true, None)) => (Some(true), format!("recupera pela cadeia p50 (sobrecarga {:.2} us/mf); fila nao medida (confianca rebaixada)\n{}", sob.carga, linhas.join("\n"))),
        _ => (Some(false), format!("NAO recupera (sobrecarga {:.2} us/mf; 3o passo de carga 0 fora do estado inicial)\n{}", sob.carga, linhas.join("\n"))),
    }
}

/// Recuperabilidade com a rampa pre-registrada: para cada sobrecarga candidata ([perda1] + RAMPA_SOBRECARGA acima dela) mede
/// [0, sobrecarga, 0, 0, 0] numa abertura; a primeira em que a sobrecarga perde de verdade e avaliada por `avalia_recup`.
/// Devolve (recupera, texto, sobrecarga usada). Nenhuma perdeu (ou sem tempo) = (None, motivo, None).
fn recup_rampa(c: &mut Ctx, rot: &str, cand: &Cand, perda1: Option<f64>, rampa: &[f64], seg: u64, traco: bool) -> (Option<bool>, String, Option<f64>) {
    let bloco_us = cand.nmf as f64 * MF_US;
    let mut cargas: Vec<f64> = perda1.into_iter().collect();
    let base = perda1.unwrap_or(0.0);
    cargas.extend(rampa.iter().copied().filter(|&x| x > base + 1e-9));
    let mut tentou: Vec<String> = Vec::new();
    for x in cargas {
        if duracao_medida(c, 5, seg) > c.resta_ms() {
            tentou.push(format!("{x:.2} sem tempo"));
            break;
        }
        c.traco = traco;
        let ps = medir(c, &format!("{rot} sobrecarga {x:.2}"), cand, cand.guarda, &[0.0, x, 0.0, 0.0, 0.0], seg, 5, true);
        c.traco = false;
        match ps.get(1) {
            Some(sob) if !sob.integro() => {
                let (r, t) = avalia_recup(&ps, bloco_us);
                let pre = if tentou.is_empty() { String::new() } else { format!(" [antes: {}]", tentou.join(", ")) };
                let mut l = t.lines();
                let l1 = l.next().unwrap_or("").to_string();
                let resto: Vec<&str> = l.collect();
                return (r, format!("{l1}{pre}\n{}", resto.join("\n")), Some(x));
            }
            Some(_) => tentou.push(format!("{x:.2} nao perdeu")),
            None => tentou.push(format!("{x:.2} sem passos ({} de 5)", ps.len())),
        }
    }
    (None, format!("nao medida: nenhuma sobrecarga perdeu de verdade ({})", tentou.join(", ")), None)
}

// ---- main ----
// ---- varredura de aberturas (docs/P99_POR_ABERTURA.md; gestora 2026-12-06 08:02) ----------------------------------------------
// `autoconf <pasta> aberturas=10 [chamadas=2] [taxas=192000,96000,48000] [carga=62.5] [seg=15] [semente=N] [simula=1] [rapido=1]`
// Por taxa: `aberturas` REABERTURAS do fluxo USB (rig reabre=1, reinicio leve) x `chamadas` chamadas do rig na mesma abertura. Cada
// chamada mede S1 (N=1mf) e S2 PAREADOS na mesma abertura (rig bloco=ab ordem=alt), guarda 0, cadeia vazia, nas cargas 0 e `carga`
// (us/mf), sem assentar. A ordem das cargas e sorteada por chamada (semente no log); com ordem=alt isso sorteia quem vai primeiro em
// cada carga. No fim de cada taxa, 1 chamada ASSENTADA (reabre + assentar) para medir o assentar. Pre-registro (gestora 08:02): o
// veredito usa a CHAMADA como unidade (reabertura e boot registrados para a analise em 2 niveis), nunca o clique.
#[derive(Clone)]
struct RegAb {
    hz: u32,
    reab: usize,
    cham: usize,
    assentado: bool,
    /// 0 = S1 N=1mf, 1 = S2
    modo: usize,
    carga: f64,
    /// posicao do passo no par da mesma carga (0 = primeiro)
    pos: usize,
    p: Passo,
}

fn mediana(v: &[i64]) -> Option<i64> {
    pct(v, 0.5)
}
fn patamar(x: i64) -> i64 {
    (x + PATAMAR_US / 2).div_euclid(PATAMAR_US) * PATAMAR_US
}

/// Uma chamada do rig (ou do modelo, com simula). Devolve os passos de dados (sem aquecimento) com o modo e a posicao no par.
/// `fonte`: de onde vem a cadeia no rig (`passa cadeia=vazia` na varredura; `pacote=<pasta> cadeia=pacote` nos degraus com plugin).
fn chamada_ab(dir: &str, sub: &str, hz: u32, cargas: &[f64], seg: u64, reabre: bool, assentar: bool, simula: bool, rnd: &mut dyn FnMut() -> u64, nota: &mut String, fonte: &str) -> Vec<(usize, f64, usize, Passo)> {
    let _ = ulib::fs::mkdir(sub);
    let fpm = (hz as u64 / 8000).max(1);
    // bloco da cadeia em quadros (degraus `blocos=`); 0 = 1 microquadro
    let blk = match BLK_AB.load(Ordering::Relaxed) { 0 => fpm, b => b as u64 };
    AQ_P50.store(-1, Ordering::Relaxed);
    let mut out = Vec::new();
    let lista: Vec<String> = cargas.iter().map(|c| format!("{c:.2}")).collect();
    // `s1=1` (linha de base 2026-12-08): so S1 (bloco fixo), um passo por carga; senao S1 e S2 pareados (bloco=ab ordem=alt)
    let s1so = S1_SO.load(Ordering::Relaxed);
    let mut a = format!(
        "vivo {sub} {fonte} malha varre block={blk} seg={seg} ini=0 min=0 prime=0 fila=1 continua{} crit=mf refino=0 aquece=1 seg_aq=5 atraso_por=quadro atrasos={} ac=1",
        if s1so { "" } else { " bloco=ab ordem=alt" },
        lista.join(",")
    );
    if !assentar {
        a.push_str(" assentar=off");
    }
    if reabre {
        a.push_str(" reabre=1");
    }
    if simula {
        // modelo SO para exercitar o codigo: patamar sorteado por reabertura e por chamada; S1 1 patamar acima do S2 a 192 kHz
        let base = 1250 + 125 * (rnd() % 3) as i64 + if hz <= 48000 { 375 } else if hz <= 96000 { 125 } else { 0 };
        for (i, &c) in cargas.iter().enumerate() {
            let ordem: &[usize] = if S1_SO.load(Ordering::Relaxed) { &[0] } else if i % 2 == 1 { &[1, 0] } else { &[0, 1] };
            for (pos, &m) in ordem.iter().enumerate() {
                let v = base + if m == 0 && hz > 96000 { 125 } else { 0 } + if c > 0.0 && rnd() % 4 == 0 { 125 } else { 0 };
                let n = (seg as usize * 49) / 10;
                let p = Passo { carga: c, cliques: n as i64, sem_ret: 0, erros: 0, underruns: 0, perdas: 0, seq_ok: true, bit_ok: true, recusados: 0, perd_ent: 0, a_mais: Some(0),
                    p50: v, p99: v + 1, max: v + 2, direto_p50: v - 125, custo_p999: 3.0, custo_max: 4.0, cadeia: (0..n).map(|k| if k % 60 == 0 { v + 1 } else { v }).collect(), ..Default::default() };
                out.push((m, c, pos, p));
            }
        }
        nota.push_str(&format!("{sub}: simula (modelo), cargas {:?}\n", cargas));
        nota.push_str(&format!("{sub}: args do rig {} bytes{}\n", a.len(), if a.len() > 255 { " (ERRO: acima de 255)" } else { "" }));
        return out;
    }
    if a.len() > 255 {
        nota.push_str(&format!("ERRO: argumentos do rig com {} bytes (> 255) em {sub}: chamada nao executada\n", a.len()));
        return out;
    }
    let _ = grava(&format!("{sub}/comando.txt"), &format!("rig {a}\n"));
    match ulib::spawn("/bin/rig", &a) {
        Some(pid) => {
            let _ = ulib::wait(pid);
        }
        None => nota.push_str("ERRO: nao consegui iniciar /bin/rig\n"),
    }
    let txt = le(&format!("{sub}/resultado.txt"));
    for l in txt.lines() {
        if l.starts_with("INFO reabre:") || l.starts_with("INFO assentar:") || l.starts_with("FALHA") {
            nota.push_str(&format!("{sub}: {l}\n"));
        }
    }
    // o modo de cada passo vem da propria linha (`bloco var` = S2); le_passos devolve um Passo por linha `INFO varre: lead`, na ordem
    // `bloco s2na` (2): S2 pedido mas a cadeia tem plugin de bloco fixo (rodou fixo): o passo e descartado
    let modos: Vec<usize> = txt.lines().filter(|l| l.starts_with("INFO varre: lead ")).map(|l| if l.contains(" bloco var") { 1 } else if l.contains(" bloco s2na") { 2 } else { 0 }).collect();
    let diretos: Vec<i64> = txt.lines().filter(|l| l.starts_with("INFO varre: lead ")).map(|l| l.find("direto min ").and_then(|i| num_apos(&l[i..], " p50 ")).unwrap_or(0)).collect();
    let custos: Vec<(f64, f64)> = txt.lines().filter(|l| l.starts_with("INFO varre: lead ")).map(|l| {
        let f = |k: &str| l.find(k).and_then(|i| l[i + k.len()..].split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(-1.0);
        (f("custo por bloco P99,9 "), l.find("custo por bloco P99,9 ").map_or(-1.0, |i| { let r = &l[i..]; r.find(" max ").and_then(|j| r[j + 5..].split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(-1.0) }))
    }).collect();
    // latencia declarada da cadeia (rig: `INFO varre_latencia: ... declarada N amostras`), uma por passo na ordem dos `INFO varre: lead`
    let lats: Vec<i64> = txt.lines().filter(|l| l.starts_with("INFO varre_latencia: ")).map(|l| num_apos(l, "declarada ").unwrap_or(-1)).collect();
    // custo medio por bloco e blocos acima da janela (`... max X us medio Y us; violacoes N;`), um por passo
    let medios: Vec<(f64, i64)> = txt.lines().filter(|l| l.starts_with("INFO varre: lead ")).map(|l| {
        let f = |k: &str| l.find(k).and_then(|i| l[i + k.len()..].split(|c: char| c == ' ' || c == ';').next()?.parse::<f64>().ok());
        (f(" us medio ").unwrap_or(-1.0), f("; violacoes ").map_or(-1, |v| v as i64))
    }).collect();
    let ps = le_passos(sub, fpm, false);
    let mut vistos: Vec<usize> = vec![0; cargas.len()];
    let mut na_s2 = 0usize;
    for (i, mut p) in ps.into_iter().enumerate() {
        if p.aquec {
            // H6 do Lab (#0210/#0212: aquecimento com p50 > 3000 us em 11/16 rodadas, fora do CSV): o p50 do aquecimento vai para o CSV
            AQ_P50.store(p.p50, Ordering::Relaxed);
            continue;
        }
        let m = modos.get(i).copied().unwrap_or(0);
        if m == 2 {
            na_s2 += 1;
            continue;
        }
        p.direto_p50 = diretos.get(i).copied().unwrap_or(0);
        (p.custo_p999, p.custo_max) = custos.get(i).copied().unwrap_or((-1.0, -1.0));
        (p.custo_med, p.viol_blocos) = medios.get(i).copied().unwrap_or((-1.0, -1));
        p.lat_decl = lats.get(i).copied().unwrap_or(-1);
        let ci = cargas.iter().position(|c| (p.carga - c).abs() < 0.01).unwrap_or(0);
        let pos = vistos[ci];
        vistos[ci] += 1;
        out.push((m, p.carga, pos, p));
    }
    if na_s2 > 0 {
        nota.push_str(&format!("{sub}: S2 N/A em {na_s2} passos (a cadeia tem plugin de bloco fixo: o rig rodou fixo e o passo foi descartado)\n"));
    }
    let prev = if s1so { 1 } else { 2 } * cargas.len();
    if out.len() + na_s2 != prev {
        nota.push_str(&format!("AVISO: {sub}: {} passos de dados, previstos {prev}\n", out.len()));
    }
    let _ = dir;
    out
}

/// `s1=1` nos degraus: a `chamada_ab` mede so S1 (sem `bloco=ab ordem=alt`), um passo por carga (linha de base 2026-12-08).
static S1_SO: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Registro de UMA celula (linha de base, usuario 2026-12-08: "testes registrados"): o que a cadeia do degrau carrega, lido do
/// rig.txt do pacote (fora da medida): topologia (serie / paralelo com K ramos), quantos NAM/IR/plugins, o 1o modelo NAM e a 1a IR
/// (caminho, bytes, SHA-256) e o `size` do NAM; `taxa_dsp` do pacote. Campos CSV na ordem de `REG_CAB`.
const REG_CAB: &str = "topologia,ramos,n_nam,n_ir,n_plugins,nbn,nbn_bytes,nbn_sha256,nam_size,nbi,nbi_bytes,nbi_sha256,taxa_dsp,threads,saida_db,porta_ms,saida";
fn registro_celula(fonte: &str) -> String {
    let Some(dir) = fonte.split(' ').find_map(|t| t.strip_prefix("pacote=")) else {
        // D0/D1: sem pacote (passa-direto / ganho do rig)
        return format!("vazia,0,0,0,0,,,,,,,,,1,{}", medida_cel(fonte));
    };
    let txt = le(&format!("{dir}/rig.txt"));
    let linhas: Vec<&str> = txt.lines().map(|l| l.trim()).filter(|l| !l.starts_with('#')).collect();
    let ramos = linhas.iter().filter(|l| **l == "ramo").count();
    let plug: Vec<&str> = linhas.iter().copied().filter(|l| l.starts_with("plugin ")).collect();
    let n_nam = plug.iter().filter(|l| l.contains("com.leanos.nam")).count();
    let n_ir = plug.iter().filter(|l| l.contains("com.leanos.ir")).count();
    let arg = |id: &str, k: &str| plug.iter().filter(|l| l.contains(id)).find_map(|l| l.split_whitespace().find_map(|t| t.strip_prefix(k)).map(String::from));
    let arq = |rel: Option<String>| -> (String, String, String) {
        let Some(r) = rel else { return (String::new(), String::new(), String::new()) };
        let path = format!("{dir}/{r}");
        let (bytes, h) = sha_arquivo(&path).map_or((String::from("N/D"), String::from("N/D")), |(n, h)| (n.to_string(), h));
        (r, bytes, h)
    };
    let (nbn, nbn_b, nbn_h) = arq(arg("com.leanos.nam", "model="));
    let (nbi, nbi_b, nbi_h) = arq(arg("com.leanos.ir", "ir="));
    let size = arg("com.leanos.nam", "size=").unwrap_or_default();
    let tdsp = linhas.iter().find_map(|l| l.strip_prefix("taxa_dsp ")).unwrap_or("-").replace(' ', "_");
    // `threads 2` (fase 3): ramos em fork-join em 2 threads; sem a linha = 1
    let thr = linhas.iter().find_map(|l| l.strip_prefix("threads ")).map_or(String::from("1"), |v| v.trim().replace(',', ";"));
    format!("{},{ramos},{n_nam},{n_ir},{},{nbn},{nbn_b},{nbn_h},{size},{nbi},{nbi_b},{nbi_h},{tdsp},{thr},{}",
        if ramos > 0 { format!("paralelo{}", ramos + 1) } else { String::from("serie") }, plug.len(), medida_cel(fonte))
}

/// `saida_db,porta_ms,saida` da celula (lb1r; saida=original desde 2026-12-09 10:00): ganho de medida depois da cadeia (0 = sem) e porta do modo MALHA em ms (`96q` = 96 quadros, o de sempre).
fn medida_cel(fonte: &str) -> String {
    let v = |k: &str| fonte.split(' ').find_map(|t| t.strip_prefix(k)).map(String::from);
    format!("{},{},{}", v("saida_db=").unwrap_or_else(|| String::from("0")), v("porta_ms=").unwrap_or_else(|| String::from("96q")),
        v("saida=").unwrap_or_else(|| String::from("processada")))
}

/// Bytes e SHA-256 (hex) de um arquivo, lido em faixas (IRs grandes nao cabem no buffer de leitura).
fn sha_arquivo(path: &str) -> Option<(u64, String)> {
    let (tam, pasta) = ulib::fs::stat(path)?;
    if pasta {
        return None;
    }
    let b = unsafe { &mut *LEITURA.0.get() };
    let mut h = updcore::Sha256::new();
    let mut off = 0u64;
    while off < tam {
        let n = ulib::fs::read_at(path, off, &mut b[..])?;
        if n == 0 {
            break;
        }
        h.update(&b[..n]);
        off += n as u64;
    }
    let mut hx = [0u8; 64];
    Some((off, String::from(updcore::hex_encode(&h.finish(), &mut hx))))
}

/// Bloco da cadeia (quadros) da proxima `chamada_ab`; 0 = 1 microquadro (o padrao de sempre). So os degraus com `blocos=` mudam.
static BLK_AB: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
/// p50 (us) do passo de aquecimento da ultima `chamada_ab` (-1 = nao houve): H6 do Lab.
static AQ_P50: core::sync::atomic::AtomicI64 = core::sync::atomic::AtomicI64::new(-1);

/// Um passo dos degraus da cadeia: degrau (indice em `nomes`), rodada k, modo (0 S1, 1 S2), carga sintetica, posicao no par,
/// bloco da cadeia em quadros e p50 do aquecimento da mesma chamada.
struct RegDg {
    blk: u64,
    aq: i64,
    /// pulos da janela do tardio (LATE_JUMPS do kernel, syscall 50 [14], so leitura) durante a CHAMADA inteira (4 passos); -1 = N/D
    tardios: i64,
    d: usize,
    k: usize,
    modo: usize,
    carga: f64,
    pos: usize,
    p: Passo,
}

// `autoconf <pasta> degraus=D0,D1,D2a,D2b,D2c,D3 [chamadas=8] [carga=62.5] [seg=15] [nam=/testes/nam] [semente=N] [simula=1] [rapido=1]
// [historico=<pasta>]`: DEGRAUS DA CADEIA (decisao do usuario 2026-12-06 09:07, "NAM e depois IR com o melhor 48k"; docs/AUTOCONFIG_PROPOSTA.md).
// Na taxa ativa (NAM so a 48 kHz), guarda 0, bloco de 1 microquadro (6 quadros a 48 kHz, so blocos alinhados ao USB): cada chamada do
// rig mede S1 N=1mf e S2 PAREADOS (bloco=ab ordem=alt) nas cargas sinteticas 0 e `carga` (ordem sorteada), com a cadeia do degrau:
//   D0 vazia (passa-direto) | D1 ganho unitario | D2a NAM A2 Lite (size=0) | D2b NAM A2 Full (size=1) | D2c IR de caixa | D3 NAM Full + IR | D8 OITO cadeias NAM Full + IR,
//   pacotes em <nam>/lite, <nam>/full, <nam>/ir, <nam>/namir e <nam>/oito (IR em bloco alinhado: `Hib` do plugin ir, latencia zero).
// O S2 com plugin usa `cadeia=pacote` (rig: ate blk() quadros por chamada). A ordem dos degraus e sorteada em cada rodada (deriva do
// fluxo nao confunde com o degrau). Unidade do veredito = CHAMADA (pares S2-S1 e degrau - D0 da mesma rodada), nunca o clique.
fn degraus_cadeia(dir: &str, args: &str, simula: bool, rapido: bool) {
    let get = |k: &str| args.split(' ').find_map(|t| t.strip_prefix(k).map(String::from));
    let conhecidos = ["D0", "D1", "D2a", "D2b", "D2c", "D3", "D8"];
    // D2x/D4/D6 (#0214, fronteira): 2, 4 e 6 cadeias NAM Full + IR na mesma chamada (pacotes <nam>/dois, quatro, seis); fora da lista padrao
    // D0G (lb1r 2026-12-09): a MESMA cadeia vazia (0 plugins) com ganho de medida `d0_db=` (padrao 18 dB) depois da cadeia, para o
    // 2o retorno passar do limiar do kernel (a malha fisica perde ~23 dB)
    let extras = ["D2x", "D4", "D6", "D0G"];
    // degraus GENERICOS `Fxx` (teste de formatos de IR, docs/IR_FORMATOS.md): pacote <nam>/fxx (minusculo); o nome vive o processo todo
    let generico = |x: &str| x.len() >= 2 && x.len() <= 8 && x.starts_with('F') && x[1..].bytes().all(|b| b.is_ascii_alphanumeric());
    let nomes: Vec<&str> = get("degraus=").unwrap_or_default().split(',').filter_map(|x| {
        conhecidos.iter().chain(extras.iter()).find(|c| c.eq_ignore_ascii_case(x)).copied().or_else(|| if generico(x) { Some(&*alloc::boxed::Box::leak(String::from(x).into_boxed_str())) } else { None })
    }).collect();
    let base = if nomes.is_empty() { conhecidos.to_vec() } else { nomes };
    // `blocos=6,12,24,48` (quadros; P0 do usuario 2026-12-06 17:58): cada degrau roda em cada bloco, sorteados juntos na rodada; o degrau - D0
    // compara com o D0 do MESMO bloco. Sem `blocos=`, 1 microquadro (como sempre) e os nomes ficam iguais aos de antes.
    let blocos: Vec<u64> = get("blocos=").map(|v| v.split(',').filter_map(|x| x.trim().parse::<u64>().ok()).filter(|&b| (1..=256).contains(&b)).collect()).unwrap_or_default();
    let multi = !blocos.is_empty();
    let blocos = if multi { blocos } else { vec![0] };
    let itens: Vec<(usize, u64)> = blocos.iter().flat_map(|&b| (0..base.len()).map(move |i| (i, b))).collect();
    let nomes: Vec<String> = itens.iter().map(|&(i, b)| if multi { format!("{}b{b}", base[i]) } else { String::from(base[i]) }).collect();
    // D0 do mesmo bloco de cada item (degrau - D0 e LATENCIA)
    let d0_de = |di: usize| itens.iter().position(|&(i, b)| base[i] == "D0" && b == itens[di].1);
    let cham: usize = get("chamadas=").and_then(|v| v.parse().ok()).unwrap_or(8).clamp(1, 40);
    let carga: f64 = get("carga=").and_then(|v| v.parse().ok()).unwrap_or(62.5f64).clamp(0.0, 124.0);
    let seg: u64 = get("seg=").and_then(|v| v.parse().ok()).unwrap_or(if rapido { 3 } else { 15 }).clamp(2, 60);
    let nam = get("nam=").unwrap_or_else(|| String::from("/testes/nam"));
    let s1so = get("s1=").is_some_and(|v| v == "1");
    // passada=N (lb: a sequencia inteira roda 2 vezes no mesmo boot): so vai para a coluna `passada` do degraus.csv
    let passada: String = get("passada=").unwrap_or_default().chars().filter(|c| c.is_ascii_alphanumeric()).take(8).collect();
    S1_SO.store(s1so, Ordering::Relaxed);
    let historico = get("historico=");
    let mut ib = vec![0u8; 4096];
    let info0 = ulib::audio_info(&mut ib).to_string();
    let hz0 = info0.find("saida ativa a ").and_then(|i| info0[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
    let hz = if hz0 >= 8000 { hz0 } else { 48000 };
    let mut sem: u64 = get("semente=").and_then(|v| v.parse().ok()).unwrap_or(ulib::uptime_ms() ^ 0x9e37_79b9_7f4a_7c15);
    if sem == 0 {
        sem = 1;
    }
    let sem0 = sem;
    let mut rnd = move || {
        sem ^= sem << 13;
        sem ^= sem >> 7;
        sem ^= sem << 17;
        sem
    };
    // `porta_ms=N` (lb1r): porta do modo MALHA em tempo, repassada ao rig em todas as celulas
    let mut porta = get("porta_ms=").filter(|v| v.parse::<f64>().is_ok()).map_or(String::new(), |v| format!(" porta_ms={v}"));
    // `saida=original` e `saida_db=N` (decisao do usuario 2026-12-09 10:00): repassados ao rig em TODAS as celulas
    if get("saida=").is_some_and(|v| v == "original") {
        porta.push_str(" saida=original");
    }
    if let Some(v) = get("saida_db=").filter(|v| v.parse::<i32>().is_ok()) {
        porta.push_str(&format!(" saida_db={v}"));
    }
    let d0db: i32 = get("d0_db=").and_then(|v| v.parse().ok()).unwrap_or(18).clamp(0, 40);
    let fonte0 = |d: &str| -> String {
        match d {
            "D0" => String::from("passa cadeia=vazia"),
            "D0G" => format!("passa cadeia=vazia saida_db={d0db}"),
            "D1" => String::from("passa cadeia=ganho"),
            "D2a" => format!("pacote={nam}/lite cadeia=pacote"),
            "D2b" => format!("pacote={nam}/full cadeia=pacote"),
            "D2c" => format!("pacote={nam}/ir cadeia=pacote"),
            "D3" => format!("pacote={nam}/namir cadeia=pacote"),
            "D2x" => format!("pacote={nam}/dois cadeia=pacote"),
            "D4" => format!("pacote={nam}/quatro cadeia=pacote"),
            "D6" => format!("pacote={nam}/seis cadeia=pacote"),
            // `F...G` (lb1r): o pacote F... com o MESMO ganho de medida do D0G (controle: o ganho nao muda o round trip)
            g if g.len() > 2 && g.starts_with('F') && g.ends_with('G') => format!("pacote={nam}/{} cadeia=pacote saida_db={d0db}", g[..g.len() - 1].to_ascii_lowercase()),
            g if g.starts_with('F') => format!("pacote={nam}/{} cadeia=pacote", g.to_ascii_lowercase()),
            // OITO cadeias completas (NAM Full + IR) na mesma chamada do laco de audio: execucao CONJUNTA medida (P0b do usuario)
            _ => format!("pacote={nam}/oito cadeia=pacote"),
        }
    };
    let fonte = |d: &str| -> String { fonte0(d) + &porta };
    let t0 = ulib::uptime_ms();
    let total = cham * nomes.len();
    let fpm = (hz as u64 / 8000).max(1);
    let btxt = if multi { format!("blocos {:?} quadros (nomes Xb<quadros>)", blocos) } else { format!("bloco {fpm} quadros (1 microquadro)") };
    let mut nota = format!(
        "# degraus da cadeia (docs/AUTOCONFIG_PROPOSTA.md): {:?} x {cham} rodadas; taxa ativa {hz0} Hz; S1 e S2 pareados na mesma chamada (bloco=ab ordem=alt), guarda 0, {btxt}, cargas sinteticas 0 e {carga:.2} us/mf em ordem sorteada; ordem dos degraus sorteada por rodada; passos de {seg} s; pacotes NAM em {nam}; semente {sem0}{}\n",
        nomes, if simula { "; SIMULA (modelo: nao decide nada real)" } else { "" }
    );
    if hz != 48000 {
        nota.push_str(&format!("AVISO: o NAM so roda a 48 kHz e a taxa ativa e {hz} Hz: D2a/D2b nao carregam (N/A)\n"));
    }
    let mut regs: Vec<RegDg> = Vec::new();
    let mut n = 0usize;
    // progresso.txt (gestora 09:59): o que a tela mostra fica tambem em arquivo, regravado a cada passo (uptime, n/N, degrau, rodada)
    let up = || { let t = ulib::uptime_ms() / 1000; format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) };
    let mut prog = String::new();
    for k in 1..=cham {
        // Fisher-Yates com o mesmo gerador (semente no log)
        let mut ordem: Vec<usize> = (0..nomes.len()).collect();
        for i in (1..ordem.len()).rev() {
            let j = (rnd() % (i as u64 + 1)) as usize;
            ordem.swap(i, j);
        }
        nota.push_str(&format!("rodada {k}: ordem {}\n", ordem.iter().map(|&i| nomes[i].as_str()).collect::<Vec<_>>().join(" ")));
        for &di in &ordem {
            n += 1;
            ulib::passo(&format!("degraus {n}/{total}: {} rodada {k}", nomes[di]));
            // s1=1 com carga 0: um passo so (carga 0); senao o par de cargas de sempre
            let mut cargas = if s1so && carga <= 0.0 { vec![0.0] } else { vec![0.0, carga] };
            embaralha(&mut cargas, &mut rnd);
            let sub = format!("{dir}/{}r{k:02}", nomes[di].to_ascii_lowercase());
            BLK_AB.store(itens[di].1 as usize, Ordering::Relaxed);
            prog.push_str(&format!("{} degraus {n}/{total}: {} rodada {k}/{cham}, cargas {:?} us/mf, {}, pasta {sub}
", up(), nomes[di], cargas, if s1so { "so S1" } else { "S1/S2 alternados" }));
            let _ = grava(&format!("{dir}/progresso.txt"), &prog);
            // TODA chamada assenta (#0206: 47/47 chamadas com assentar=off sairam com OUT submetidos 0 e saida recusada; a unica
            // assentada teve OUT = IN e 72 cliques; H-out: sem o assentar o rig nao religa a saida que o processo anterior desligou)
            let lj = || ulib::core_counters16().map(|v| v[14]).filter(|&x| x != u64::MAX);
            let lj0 = lj();
            let ps = chamada_ab(dir, &sub, hz, &cargas, seg, false, true, simula, &mut rnd, &mut nota, &fonte(base[itens[di].0]));
            // E-prod (gestora 08:08): tardios = pulos do LATE_JUMPS do kernel na chamada (zera quando o modo tardio liga: delta saturado)
            let tardios = match (lj0, lj()) {
                (Some(a), Some(z)) => z.saturating_sub(a) as i64,
                _ => -1,
            };
            let aq = AQ_P50.load(Ordering::Relaxed);
            let blk = if itens[di].1 == 0 { fpm } else { itens[di].1 };
            for (m, c, pos, p) in ps {
                regs.push(RegDg { blk, aq, tardios, d: di, k, modo: m, carga: c, pos, p });
            }
        }
    }
    BLK_AB.store(0, Ordering::Relaxed);
    let nome = |m: usize| if m == 1 { "S2" } else { "S1" };
    let mut lin = String::from("# degrau rodada modo carga_us_mf posicao_no_par cliques cadeia_p50_us cadeia_p99_us cadeia_max_us patamar_p50_us patamar_p99_us integro direto_p50_us custo_p99_9_us custo_max_us\n");
    for g in &regs {
        lin.push_str(&format!("{} {} {} {:.2} {} {} {} {} {} {} {} {} {} {:.1} {:.1}\n", nomes[g.d], g.k, nome(g.modo), g.carga, g.pos + 1, g.p.cliques, g.p.p50, g.p.p99, g.p.max,
            patamar(g.p.p50), patamar(g.p.p99), ok(g.p.integro()), g.p.direto_p50, g.p.custo_p999, g.p.custo_max));
    }
    let _ = grava(&format!("{dir}/degraus.txt"), &lin);
    // degraus.csv: o formato do Lab (aberturas.csv) com nivel=chamada, abertura vazia, chamada = rodada, e a coluna `degrau` no fim
    let pac = le("/pacote.txt");
    let pnum: String = pac.lines().next().unwrap_or("").chars().filter(|c| c.is_ascii_digit()).collect();
    let boot = format!("p{}_{}", if pnum.is_empty() { String::from("x") } else { pnum }, t0);
    let mut csv = format!("taxa_hz,config,nivel,carga_us_mf,boot,abertura,chamada,n_cliques,p50_us,p99_us,integro,direto_p50_us,degrau,custo_p99_9_us,custo_max_us,lat_decl_am,bloco_quadros,aquec_p50_us,rt_p99_9_us,rt_max_us,erros,underruns,perdas,sem_retorno,recusados,tardios_chamada,pacote,commit,semente,seg,passada,{REG_CAB},custo_medio_us,blocos_tardios\n");
    // registro (linha de base 2026-12-08): pacote/commit do cartao e a cadeia de cada degrau (lido uma vez por degrau, depois das medidas)
    let campo = |k: &str| pac.lines().find_map(|l| l.strip_prefix(k)).map(|v| v.trim().replace(',', ";")).unwrap_or_else(|| String::from("N/D"));
    let (pac_id, commit) = (pac.lines().next().unwrap_or("N/D").trim().replace(',', ";"), campo("commit:"));
    let regcel: Vec<String> = (0..nomes.len()).map(|di| registro_celula(&fonte(base[itens[di].0]))).collect();
    for g in &regs {
        let v = &g.p.cadeia;
        csv.push_str(&format!("{hz},{},chamada,{:.2},{boot},,{},{},{},{},{},{},{},{:.1},{:.1},{},{},{},{},{},{},{},{},{},{},{}\n", if g.modo == 1 { "s2" } else { "s1n1" }, g.carga, g.k, v.len(),
            pct(v, 0.5).map_or(String::from("N/A"), |x| x.to_string()), pct(v, 0.99).map_or(String::from("N/A"), |x| x.to_string()), ok(g.p.integro()),
            if g.p.direto_p50 > 0 { g.p.direto_p50.to_string() } else { String::from("N/A") }, nomes[g.d], g.p.custo_p999, g.p.custo_max, if g.p.lat_decl >= 0 { g.p.lat_decl.to_string() } else { String::from("N/A") }, g.blk, if g.aq >= 0 { g.aq.to_string() } else { String::from("N/A") },
            pct(v, 0.999).map_or(String::from("N/A"), |x| x.to_string()), v.iter().max().map_or(String::from("N/A"), |x| x.to_string()),
            g.p.erros, g.p.underruns, g.p.perdas, g.p.sem_ret, g.p.recusados, if g.tardios >= 0 { g.tardios.to_string() } else { String::from("N/D") }));
        csv.pop();
        let med = if g.p.custo_med >= 0.0 { format!("{:.2}", g.p.custo_med) } else { String::from("N/D") };
        let vb = if g.p.viol_blocos >= 0 { g.p.viol_blocos.to_string() } else { String::from("N/D") };
        csv.push_str(&format!(",{pac_id},{commit},{sem0},{seg},{passada},{},{med},{vb}\n", regcel[g.d]));
    }
    let _ = grava(&format!("{dir}/degraus.csv"), &csv);
    let na = |x: Option<i64>| x.map_or(String::from("N/A"), |v| v.to_string());
    let mut res = String::new();
    // #0214: travamentos do laco e chamadas sem retorno no loopback contados na 1a linha (o grep do sh so le os primeiros 16 KB)
    let travou = nota.lines().filter(|l| l.contains("FALHA vivo_travou")).count();
    let semret = nota.lines().filter(|l| l.contains("sem retorno no loopback")).count();
    res.push_str(&format!("degraus da cadeia: {} passos de dados de {} previstos; {} nao integros; {} s; semente {sem0}; chamadas travadas (vivo_travou) {travou}; assentar sem retorno no loopback {semret}{}\n",
        regs.len(), total * if s1so { if carga > 0.0 { 2 } else { 1 } } else { 4 }, regs.iter().filter(|g| !g.p.integro()).count(), (ulib::uptime_ms() - t0) / 1000, if simula { "; SIMULA" } else { "" }));
    res.push_str("pre-registro: unidade = CHAMADA (S1 e S2 pareados na mesma chamada; degrau - D0 na mesma rodada); nunca o clique\n");
    for (di, dn) in nomes.iter().enumerate() {
        // carga=0 (E-prod): uma carga so, sem linhas repetidas
        let cs: &[f64] = if carga > 0.0 { &[0.0, carga] } else { &[0.0] };
        for &c in cs {
            let un = |m: usize| -> Vec<&RegDg> { regs.iter().filter(|g| g.d == di && g.modo == m && (g.carga - c).abs() < 0.01).collect() };
            let (s1, s2) = (un(0), un(1));
            for (m, v) in [(0usize, &s1), (1, &s2)] {
                let p99: Vec<i64> = v.iter().map(|g| g.p.p99).collect();
                let p50: Vec<i64> = v.iter().map(|g| g.p.p50).collect();
                let todos: Vec<i64> = v.iter().flat_map(|g| g.p.cadeia.iter().copied()).collect();
                let cmax = v.iter().map(|g| g.p.custo_max).fold(-1.0f64, f64::max);
                let soma = |f: fn(&Passo) -> i64| v.iter().map(|g| f(&g.p)).sum::<i64>();
                // tardios: um valor por CHAMADA (rodada), contado uma vez
                let mut tk: Vec<(usize, i64)> = Vec::new();
                for g in v.iter().filter(|g| g.tardios >= 0) {
                    if !tk.iter().any(|x| x.0 == g.k) {
                        tk.push((g.k, g.tardios));
                    }
                }
                let tard = if tk.is_empty() { String::from("N/D") } else { tk.iter().map(|x| x.1).sum::<i64>().to_string() };
                let c999: Vec<i64> = v.iter().filter(|g| g.p.custo_p999 >= 0.0).map(|g| (g.p.custo_p999 * 10.0) as i64).collect();
                res.push_str(&format!(
                    "{dn} carga {c:.2} {}: {} chamadas ({} integras); p50 mediana {} us; p99 por chamada min/mediana/max {}/{}/{} us; p99 agrupado {} us ({} cliques); custo da cadeia por bloco P99,9 mediana {} us, max {:.1} us\n",
                    nome(m), v.len(), v.iter().filter(|g| g.p.integro()).count(), na(mediana(&p50)), na(p99.iter().min().copied()), na(mediana(&p99)), na(p99.iter().max().copied()),
                    na(pct(&todos, 0.99)), todos.len(), mediana(&c999).map_or(String::from("N/A"), |x| format!("{:.1}", x as f64 / 10.0)), cmax
                ));
                // E-prod (gestora 08:08): a metrica simples de cada celula numa linha (tardios = da chamada inteira, S1 e S2 juntos)
                res.push_str(&format!(
                    "{dn} carga {c:.2} {} METRICA: round trip p50 {} us, p99 {} us, p99,9 {} us, pior {} us ({} cliques); custo do bloco P99,9 mediana {} us, pior {:.1} us; tardios {tard}; underruns {}, erros {}, perdas {}, sem retorno {}, recusados {}\n",
                    nome(m), na(pct(&todos, 0.5)), na(pct(&todos, 0.99)), na(pct(&todos, 0.999)), na(todos.iter().max().copied()), todos.len(),
                    mediana(&c999).map_or(String::from("N/A"), |x| format!("{:.1}", x as f64 / 10.0)), cmax,
                    soma(|p| p.underruns), soma(|p| p.erros), soma(|p| p.perdas), soma(|p| p.sem_ret), soma(|p| p.recusados)
                ));
            }
            let (mut menor, mut igual, mut maior) = (0, 0, 0);
            let mut difs: Vec<i64> = Vec::new();
            for a in &s1 {
                if let Some(b) = s2.iter().find(|b| b.k == a.k) {
                    let d = (patamar(b.p.p99) - patamar(a.p.p99)) / PATAMAR_US;
                    difs.push(d * PATAMAR_US);
                    if d < 0 { menor += 1 } else if d == 0 { igual += 1 } else { maior += 1 }
                }
            }
            let veredito = if menor + igual + maior == 0 { String::from("N/A (sem pares)") } else if menor > maior { String::from("S2 mais baixo") } else if maior > menor { String::from("S1 mais baixo") } else { String::from("empate") };
            res.push_str(&format!("{dn} carga {c:.2} PAREADO (S2 - S1 na mesma chamada, p99 em patamares): S2 menor {menor}, igual {igual}, maior {maior}; diferenca mediana {} us; veredito: {veredito}\n", na(mediana(&difs))));
            // custo do degrau: degrau - D0 na mesma rodada, mesmo modo e carga (p50 e p99 da chamada)
            if let Some(d0) = d0_de(di).filter(|&d0| d0 != di) {
                for m in 0..2 {
                    let (mut d50, mut d99) = (Vec::new(), Vec::new());
                    for a in regs.iter().filter(|g| g.d == di && g.modo == m && (g.carga - c).abs() < 0.01) {
                        if let Some(b) = regs.iter().find(|b| b.d == d0 && b.k == a.k && b.modo == m && (b.carga - c).abs() < 0.01) {
                            d50.push(a.p.p50 - b.p.p50);
                            d99.push(a.p.p99 - b.p.p99);
                        }
                    }
                    res.push_str(&format!("{dn} - D0 carga {c:.2} {} (mesma rodada): {} pares; p50 mediana {} us; p99 mediana {} us\n", nome(m), d50.len(), na(mediana(&d50)), na(mediana(&d99))));
                }
            }
        }
        // P0c: round trip da cadeia completa com a latencia DECLARADA (ABI v2). O round trip pela cadeia medido ja a contem (o plugin atrasa o
        // audio de verdade); a linha poe lado a lado o medido e o esperado D0 + declarada (carga 0), por modo.
        let lds: Vec<i64> = regs.iter().filter(|g| g.d == di && g.p.lat_decl >= 0).map(|g| g.p.lat_decl).collect();
        let ld = lds.iter().copied().max();
        let d0 = d0_de(di);
        let med = |d: usize, m: usize| mediana(&regs.iter().filter(|g| g.d == d && g.modo == m && g.carga.abs() < 0.01).map(|g| g.p.p50).collect::<Vec<i64>>());
        let ld_us = ld.map(|n| n * 1_000_000 / hz.max(1) as i64);
        let esp = |m: usize| d0.and_then(|d| med(d, m)).zip(ld_us).map(|(a, b)| a + b);
        res.push_str(&format!("{dn} LATENCIA: declarada {} amostras ({} us a {hz} Hz; min {} em {} passos); round trip pela cadeia carga 0 p50 mediana S1 {} / S2 {} us (medido, ja contem a declarada); D0 + declarada S1 {} / S2 {} us\n",
            na(ld), na(ld_us), na(lds.iter().copied().min()), lds.len(), na(med(di, 0)), na(med(di, 1)), na(esp(0)), na(esp(1))));
    }
    let _ = grava(&format!("{dir}/resumo.txt"), &res);
    let _ = grava(&format!("{dir}/relatorio.txt"), &format!("{nota}\n{res}"));
    if let Some(h) = historico {
        let alvo = copia_historico(dir, &h, "", &["degraus.txt", "degraus.csv", "resumo.txt", "relatorio.txt"]);
        ulib::passo(&format!("degraus: historico em {alvo}"));
    }
    ulib::passo(&format!("degraus: fim, {} passos, {} s", regs.len(), (ulib::uptime_ms() - t0) / 1000));
    prog.push_str(&format!("{} degraus: fim, {} passos de dados, {} s
", up(), regs.len(), (ulib::uptime_ms() - t0) / 1000));
    let _ = grava(&format!("{dir}/progresso.txt"), &prog);
}

/// Historico por rodada fora do rodizio `<sessao>.ant` do um.sh (higiene de colheita, gestora/Lab 2026-12-06 08:07): copia os
/// arquivos de resumo de `dir` para `<h>/<prefixo>p<NNNN>` (NNNN de /pacote.txt). Rodada que ja existe com o mesmo nome NAO e
/// sobrescrita: a nova vai para `_2`, `_3`... Devolve a pasta usada. Os dados brutos (mNN, cliques) ficam so na pasta da sessao.
fn copia_historico(dir: &str, h: &str, prefixo: &str, arquivos: &[&str]) -> String {
    let pac = le("/pacote.txt");
    let num: String = pac.lines().next().unwrap_or("").chars().filter(|c| c.is_ascii_digit()).collect();
    let base = format!("{h}/{prefixo}p{}", if num.is_empty() { String::from("sem_pacote") } else { num });
    let _ = ulib::fs::mkdir(h);
    let mut alvo = base.clone();
    let mut k = 2;
    while ulib::fs::stat(&alvo).is_some() {
        alvo = format!("{base}_{k}");
        k += 1;
    }
    let _ = ulib::fs::mkdir(&alvo);
    for f in arquivos {
        let t = le(&format!("{dir}/{f}"));
        if !t.is_empty() {
            let _ = grava(&format!("{alvo}/{f}"), &t);
        }
    }
    let _ = grava(&format!("{alvo}/origem.txt"), &format!("copiado de {dir}\n{}", pac));
    alvo
}

/// Fisher-Yates com o gerador da varredura (a ordem sorteada fica no log pela linha de cada passo).
// ---- AutoCfg do bloco 1 (lab/docs/PLANO_AUTOCFG_BLOCO1.md, congelado 2026-12-12) ----
// `autoconf <pasta> bloco1=A,B,D,F,G [nam=/testes/lbpk] [nam2=/testes/lbpk2] [seg_busca=10] [seg_sel=30] [semente=N] [passada=X]
// [simula=1] [rapido=1]`: o AutoCfg escolhe taxa, modo e `threads` por cenario. Fases: 0 calibracao do transporte por taxa e modo (D0 pareado
// S1/S2, 1 chamada por taxa), 1 busca inicial (10 s por candidata, com a poda do plano), 2 selecao (as 2 melhores aparentemente validas,
// 30 s), 3 validacao (2 passadas de 30 s da escolhida; 1 repeticao registrada por passada que falhar; 2 falhas seguidas = nao validada,
// passa-se a outra finalista). A ESCOLHA nao usa o clique da cadeia (decisao 3 do usuario): usa a validade (0 perdas, 0 underruns, 0 erros,
// 0 tardios, integridade) e a latencia ESTIMADA em operacao = transporte calibrado (D0) + latencia declarada da cadeia + atraso declarado
// do reamostrador. O round trip medido (clique) e gravado ao lado so para HA5. `threads 2` = escolher o pacote lbpk2 (mesmas celulas +
// `threads 2`; o rig nao muda); a linha `vivo_threads` do rig e lida (V1). Controles (config fixas no mesmo boot) sao do script do pacote.
struct B1 {
    dir: String,
    nam: String,
    nam2: String,
    simula: bool,
    sem: u64,
    nota: String,
    hz_ativa: u32,
    ib: Vec<u8>,
    n: usize,
    total: usize,
    prog: String,
    csv: String,
    trocas: usize,
    medidas: usize,
}
struct Res1 {
    m: acfgcore::Medida,
    falha: acfgcore::Falha,
    rt_p50: i64,
    direto_p50: i64,
    lat_decl: i64,
    dur_s: u64,
    v1: Option<acfgcore::V1>,
    sub: String,
}
impl B1 {
    fn rnd(&mut self) -> u64 {
        self.sem ^= self.sem << 13;
        self.sem ^= self.sem >> 7;
        self.sem ^= self.sem << 17;
        self.sem
    }
    fn hz_info(&mut self) -> u32 {
        let info = ulib::audio_info(&mut self.ib).to_string();
        info.find("saida ativa a ").and_then(|i| info[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0)
    }
    /// Garante a taxa de transporte (rig taxa); false = nao ficou ativa. Em simula nao troca nada.
    fn taxa(&mut self, hz: u32) -> bool {
        if self.simula || hz == self.hz_ativa {
            self.hz_ativa = hz;
            return true;
        }
        let sub = format!("{}/tx{}", self.dir, self.trocas + 1);
        let _ = ulib::fs::mkdir(&sub);
        if let Some(pid) = ulib::spawn("/bin/rig", &format!("taxa {sub} hz={hz}")) {
            let _ = ulib::wait(pid);
        }
        self.trocas += 1;
        let h1 = self.hz_info();
        self.nota.push_str(&format!("taxa {hz} Hz pedida: ativa {h1} Hz\n"));
        if h1 == hz {
            self.hz_ativa = hz;
            true
        } else {
            self.hz_ativa = h1;
            false
        }
    }
    /// Mede UMA candidata (1 passada de `seg` s). `modo_par`: devolve tambem o passo do outro modo (calibracao pareada).
    fn mede(&mut self, cen: acfgcore::Cenario, c: acfgcore::Cand, seg: u64, rot: &str, pareado: bool) -> (Res1, Option<Passo>) {
        use acfgcore::*;
        self.n += 1;
        let t0 = ulib::uptime_ms();
        let sub = format!("{}/{rot}", self.dir);
        ulib::passo(&format!("bloco1 {}/{}: {} {}", self.n, self.total, cen.nome(), c.nome()));
        self.prog.push_str(&format!("{} bloco1 {}/{}: {} {} {} s, pasta {sub}\n", uptxt(), self.n, self.total, cen.nome(), c.nome(), seg));
        let _ = grava(&format!("{}/progresso.txt", self.dir), &self.prog);
        let vazio = |sub: String, dur: u64| Res1 { m: Medida { passadas: 0, ..Default::default() }, falha: Falha::Detector, rt_p50: 0, direto_p50: 0, lat_decl: -1, dur_s: dur, v1: None, sub };
        if !self.taxa(c.hz) {
            return (vazio(sub, 0), None);
        }
        let fonte = match cen.celula() {
            None => String::from("passa cadeia=vazia saida_db=18"),
            Some(cel) => format!("pacote={}/{cel} cadeia=pacote saida_db=18", if c.threads >= 2 { &self.nam2 } else { &self.nam }),
        };
        // S1 so (bloco fixo, 1 microquadro) salvo S2 ou calibracao pareada (S1 e S2 na mesma chamada)
        S1_SO.store(!(c.s2 || pareado), Ordering::Relaxed);
        BLK_AB.store(0, Ordering::Relaxed);
        let lj = || ulib::core_counters16().map(|v| v[14]).filter(|&x| x != u64::MAX);
        let lj0 = lj();
        let mut nota = core::mem::take(&mut self.nota);
        let mut sem = self.sem;
        let mut rnd = || {
            sem ^= sem << 13;
            sem ^= sem >> 7;
            sem ^= sem << 17;
            sem
        };
        let ps = chamada_ab(&self.dir, &sub, c.hz, &[0.0], seg, false, true, self.simula, &mut rnd, &mut nota, &fonte);
        self.sem = sem;
        self.nota = nota;
        let late = match (lj0, lj()) {
            (Some(a), Some(z)) => z.saturating_sub(a) as i64,
            _ => -1,
        };
        self.medidas += 1;
        let dur = (ulib::uptime_ms() - t0) / 1000;
        let alvo = c.s2 as usize;
        let mut outro = None;
        let mut meu = None;
        for (m, _c, _pos, p) in ps {
            if m == alvo {
                meu = Some(p);
            } else if m <= 1 {
                outro = Some(p);
            }
        }
        let Some(p) = meu else { return (vazio(sub, dur), outro) };
        let longos = p.cadeia.iter().filter(|&&x| x > 3000).count() as i64;
        let tard = p.viol_blocos.max(0);
        let integra = p.integro();
        let m = Medida {
            passadas: 1,
            integras: integra as u32,
            perdas: p.perdas,
            underruns: p.underruns,
            erros: p.erros,
            tardios: tard,
            late_jumps: late,
            custo_med_us: p.custo_med.max(0.0),
            custo_p999_us: p.custo_p999.max(0.0),
            rt_p50_us: p.p50,
        };
        let falha = classifica_falha(p.perdas, p.underruns, p.erros, tard, p.cliques, longos, p.sem_ret, integra);
        let v1 = if c.threads >= 2 { le(&format!("{sub}/resultado.txt")).lines().find_map(parse_threads) } else { None };
        let r = Res1 { m, falha, rt_p50: p.p50, direto_p50: p.direto_p50, lat_decl: p.lat_decl, dur_s: dur, v1, sub };
        (r, outro)
    }
    fn linha(&mut self, cen: &str, fase: &str, c: acfgcore::Cand, seg: u64, r: &Res1, est: f64) {
        use acfgcore::*;
        let mot = motivos_invalida(&r.m).join("; ").replace(',', ";");
        let (v1d, v1n) = r.v1.as_ref().map_or((String::from("N/D"), String::from("N/D")), |v| (format!("{:.4}", v.fracao_distintos()), (v.principal[3] + v.auxiliar[3]).to_string()));
        let ind = if r.m.custo_p999_us > 0.0 { format!("{:.3}", indicador_margem(r.m.custo_p999_us, 125.0)) } else { String::from("N/D") };
        self.csv.push_str(&format!("{cen},{fase},{},{},{},{},{seg},{},{},{},{},{},{},{},{:.2},{:.1},{ind},{},{},{est:.1},{},{},{},{v1d},{v1n},{},{}\n",
            c.nome(), c.hz, if c.s2 { "S2" } else { "S1" }, c.threads, r.m.passadas, r.m.integras, r.m.perdas, r.m.underruns, r.m.erros, r.m.tardios, r.m.late_jumps,
            r.m.custo_med_us, r.m.custo_p999_us, r.rt_p50, r.direto_p50, if valida(&r.m) { "sim" } else { "nao" }, mot, r.falha.nome(), r.dur_s, r.sub));
    }
}
fn uptxt() -> String {
    let t = ulib::uptime_ms() / 1000;
    format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
}

fn bloco1(dir: &str, args: &str, simula: bool, rapido: bool) {
    use acfgcore::*;
    let get = |k: &str| args.split(' ').find_map(|t| t.strip_prefix(k).map(String::from));
    let mut cens: Vec<Cenario> = get("bloco1=").unwrap_or_default().split(',').filter_map(Cenario::de_texto).collect();
    if cens.is_empty() {
        cens = vec![Cenario::A, Cenario::B, Cenario::D, Cenario::F, Cenario::G];
    }
    let seg_busca: u64 = get("seg_busca=").and_then(|v| v.parse().ok()).unwrap_or(if rapido { 3 } else { 10 }).clamp(2, 60);
    let seg_sel: u64 = get("seg_sel=").and_then(|v| v.parse().ok()).unwrap_or(if rapido { 3 } else { 30 }).clamp(2, 60);
    let mut sem: u64 = get("semente=").and_then(|v| v.parse().ok()).unwrap_or(ulib::uptime_ms() ^ 0x9e37_79b9_7f4a_7c15);
    if sem == 0 {
        sem = 1;
    }
    let sem0 = sem;
    let t0 = ulib::uptime_ms();
    let mut b = B1 { dir: String::from(dir), nam: get("nam=").unwrap_or_else(|| String::from("/testes/lbpk")), nam2: get("nam2=").unwrap_or_else(|| String::from("/testes/lbpk2")),
        simula, sem, nota: String::new(), hz_ativa: 0, ib: vec![0u8; 4096], n: 0, total: 0, prog: String::new(), csv: String::new(), trocas: 0, medidas: 0 };
    let hz0 = b.hz_info();
    b.hz_ativa = if hz0 >= 8000 { hz0 } else { 48000 };
    let hz_ini = b.hz_ativa;
    // ordem dos cenarios sorteada pela semente (Fisher-Yates)
    for i in (1..cens.len()).rev() {
        let j = (b.rnd() % (i as u64 + 1)) as usize;
        cens.swap(i, j);
    }
    // taxas usadas pelas candidatas (calibracao 1 chamada pareada por taxa) e total previsto de medidas (sem repeticoes)
    let mut taxas: Vec<u32> = cens.iter().flat_map(|&c| candidatas(c).into_iter().map(|k| k.hz)).collect();
    taxas.sort_unstable();
    taxas.dedup();
    let ncand: usize = cens.iter().map(|&c| candidatas(c).len()).sum();
    b.total = taxas.len() + ncand + 4 * cens.len();
    let mut nota_cab = format!("# AutoCfg bloco 1 (plano congelado 2026-12-12): cenarios {:?}, semente {sem0}, busca {seg_busca} s, selecao/validacao {seg_sel} s, {} candidatas{}\n",
        cens.iter().map(|c| c.nome()).collect::<Vec<_>>(), ncand, if simula { "; SIMULA (modelo: nao decide nada real)" } else { "" });
    b.csv.push_str("cenario,fase,candidata,taxa_hz,modo,threads,seg,passadas,integras,perdas,underruns,erros,tardios,late_jumps,custo_med_us,custo_p999_us,margem_p999_sobre_125,rt_p50_us,direto_p50_us,est_lat_us,valida,motivos,falha,v1_distintos,v1_n3,duracao_s,pasta\n");

    // ---- fase 0: calibracao do transporte por taxa e modo (D0 pareado S1/S2) ----
    let tf0 = ulib::uptime_ms();
    let mut transp: Vec<(u32, bool, f64)> = Vec::new();
    for (i, &hz) in taxas.iter().enumerate() {
        let c = Cand { hz, s2: false, threads: 1 };
        let (r, outro) = b.mede(Cenario::A, c, seg_busca, &format!("c{i}"), true);
        b.linha("cal", "calibracao", c, seg_busca, &r, 0.0);
        if r.m.passadas > 0 {
            transp.push((hz, false, r.rt_p50 as f64));
        }
        if let Some(p) = outro {
            if p.p50 > 0 {
                transp.push((hz, true, p.p50 as f64));
            }
        }
    }
    let t_cal = (ulib::uptime_ms() - tf0) / 1000;
    let transporte = |hz: u32, s2: bool| transp.iter().find(|t| t.0 == hz && t.1 == s2).map(|t| t.2);
    // ---- fases 1 a 3 por cenario ----
    let (mut t_busca, mut t_sel, mut t_val) = (0u64, 0u64, 0u64);
    let mut escolhas = String::from("# cenario | configuracao selecionada | justificativa | latencia estimada (us) | round trip medido no loopback (us, so HA5) | custo medio / p99,9 (us) | tardios | perdas | alternativas medidas | classe\n");
    let mut por_cen = String::new();
    let (mut reps, mut nao_dec, mut valid_ok) = (0usize, 0usize, 0usize);
    let mut tcen: Vec<(Cenario, u64)> = Vec::new();
    for (ci, &cen) in cens.iter().enumerate() {
        let tc0 = ulib::uptime_ms();
        let mut cands = candidatas(cen);
        cands.sort_by_key(|k| (k.hz, k.threads, k.s2));
        // fase 1: busca inicial
        let tf = ulib::uptime_ms();
        let mut avs: Vec<Av> = Vec::new();
        for (i, &k) in cands.iter().enumerate() {
            let (r, _) = b.mede(cen, k, seg_busca, &format!("b{ci}{i}"), false);
            let hz_ef = if cen.celula().is_some() { k.hz } else { 48000 };
            let est = match transporte(k.hz, k.s2) {
                Some(t) => latencia_estimada_us(t, r.lat_decl, 48000, hz_ef),
                None => f64::MAX / 4.0,
            };
            b.linha(cen.nome(), "busca", k, seg_busca, &r, est);
            avs.push(Av { cand: k, m: r.m.clone(), est_us: est });
        }
        t_busca += (ulib::uptime_ms() - tf) / 1000;
        // fase 2: selecao (as 2 melhores aparentemente validas, 30 s)
        let tf = ulib::uptime_ms();
        let ord = ordena(&avs);
        let finalistas: Vec<usize> = ord.iter().copied().take(2).collect();
        let mut fin: Vec<Av> = Vec::new();
        let mut rtm: Vec<i64> = Vec::new();
        for (i, &ix) in finalistas.iter().enumerate() {
            let k = avs[ix].cand;
            let (r, _) = b.mede(cen, k, seg_sel, &format!("s{ci}{i}"), false);
            b.linha(cen.nome(), "selecao", k, seg_sel, &r, avs[ix].est_us);
            fin.push(Av { cand: k, m: r.m.clone(), est_us: avs[ix].est_us });
            rtm.push(r.rt_p50);
        }
        t_sel += (ulib::uptime_ms() - tf) / 1000;
        // fase 3: validacao (2 passadas; 1 repeticao registrada por passada que falhar); a outra finalista se a 1a nao validar
        let tf = ulib::uptime_ms();
        let ord2 = ordena(&fin);
        let mut escolhida: Option<usize> = None;
        let mut texto_val = String::new();
        for (oi, &fi) in ord2.iter().enumerate() {
            let k = fin[fi].cand;
            let mut ps: Vec<Passada> = Vec::new();
            for pa in 0..2 {
                let (r, _) = b.mede(cen, k, seg_sel, &format!("v{ci}{oi}{pa}"), false);
                b.linha(cen.nome(), "validacao", k, seg_sel, &r, fin[fi].est_us);
                let v = regra_repeticao(valida(&r.m), None);
                let v = if v == Passada::Repetir {
                    reps += 1;
                    let (r2, _) = b.mede(cen, k, seg_sel, &format!("v{ci}{oi}{pa}r"), false);
                    b.linha(cen.nome(), "validacao_repeticao", k, seg_sel, &r2, fin[fi].est_us);
                    texto_val.push_str(&format!("{} passada {} falhou ({}) e a repeticao {}; ", k.nome(), pa + 1, r.falha.nome(), if valida(&r2.m) { "passou" } else { "falhou tambem" }));
                    regra_repeticao(false, Some(valida(&r2.m)))
                } else {
                    v
                };
                ps.push(v);
            }
            if validacao_ok(&ps) {
                escolhida = Some(fi);
                break;
            }
            texto_val.push_str(&format!("{} nao validada; ", k.nome()));
        }
        t_val += (ulib::uptime_ms() - tf) / 1000;
        // resultado do cenario
        let alt: Vec<String> = avs.iter().map(|a| format!("{} est {:.0} us {}", a.cand.nome(), a.est_us, if valida(&a.m) { "valida" } else { "invalida" })).collect();
        match escolhida {
            Some(fi) => {
                valid_ok += 1;
                let a = &fin[fi];
                let rt = rtm[fi];
                let just = format!("0 perdas, 0 underruns, 0 erros, 0 tardios e integridade nas 2 passadas de {seg_sel} s{}; menor latencia estimada (grupo a menos de {REF_RELEVANTE_US:.0} us da melhor: simplicidade, margem, custo){}",
                    if texto_val.is_empty() { String::new() } else { format!(" ({})", texto_val.trim_end_matches("; ")) }, if cen.ramos() >= 2 { "; threads decidido pela medida" } else { "" });
                escolhas.push_str(&format!("{} | {} | {} | {:.1} | {} | {:.1} / {:.1} | {} | {} | {} | pendente (Lab, 3 boots)\n", cen.nome(), a.cand.nome(), just, a.est_us, rt, a.m.custo_med_us, a.m.custo_p999_us, a.m.tardios, a.m.perdas, alt.join("; ")));
            }
            None => {
                nao_dec += 1;
                escolhas.push_str(&format!("{} | NAO DECIDIDO | nenhuma candidata validou (zero tardios, 0 perdas, integridade): acima da capacidade; mantem a ultima boa{} | N/D | N/D | N/D | N/D | N/D | {} | pendente (Lab, 3 boots)\n",
                    cen.nome(), if texto_val.is_empty() { String::new() } else { format!(" ({})", texto_val.trim_end_matches("; ")) }, alt.join("; ")));
            }
        }
        por_cen.push_str(&format!("cenario {}: {} s\n", cen.nome(), (ulib::uptime_ms() - tc0) / 1000));
        tcen.push((cen, (ulib::uptime_ms() - tc0) / 1000));
    }
    if !simula && b.hz_ativa != hz_ini {
        b.taxa(hz_ini);
    }
    let t_tot = (ulib::uptime_ms() - t0) / 1000;
    let max_cen = tcen.iter().map(|t| t.1).max().unwrap_or(0);
    let alvo = |ok: bool| if ok { "dentro do alvo" } else { "ACIMA do alvo" };
    let met = format!(
        "# autocfg_metricas (medido: tempos do relogio do aparelho; as contagens sao do procedimento)\n\
         tempo_total_s {t_tot}\ncalibracao_s {t_cal}\nbusca_s {t_busca}\nselecao_s {t_sel}\nvalidacao_s {t_val}\n\
         candidatas {ncand}\nmedidas {}\ncalibracoes {}\ntrocas_de_taxa {}\nrepeticoes_de_validacao {reps}\ncenarios {}\ncenarios_validados {valid_ok}\ncenarios_nao_decididos {nao_dec}\n\
         {por_cen}\
         alvo_HA6_por_cenario_s {ALVO_CENARIO_S}: maior {max_cen} s ({})\nalvo_HA6_por_boot_s {ALVO_BOOT_S}: {t_tot} s ({})\n",
        b.medidas, taxas.len(), b.trocas, cens.len(), alvo(max_cen <= ALVO_CENARIO_S), alvo(t_tot <= ALVO_BOOT_S));
    let _ = grava(&format!("{dir}/autocfg_metricas.txt"), &met);
    let _ = grava(&format!("{dir}/bloco1.csv"), &b.csv);
    let _ = grava(&format!("{dir}/escolhas.txt"), &escolhas);
    nota_cab.push_str(&b.nota);
    let _ = grava(&format!("{dir}/progresso.txt"), &b.prog);
    let res = format!("{nota_cab}{escolhas}bloco1 AutoCfg: {} cenarios, {} validados, {} nao decididos, {} medidas em {t_tot} s\n", cens.len(), valid_ok, nao_dec, b.medidas);
    let _ = grava(&format!("{dir}/resumo.txt"), &res);
    println!("bloco1 AutoCfg: {} cenarios, {} validados, {} nao decididos, {} medidas em {t_tot} s", cens.len(), valid_ok, nao_dec, b.medidas);
}

fn embaralha(v: &mut [f64], rnd: &mut dyn FnMut() -> u64) {
    for i in (1..v.len()).rev() {
        let j = (rnd() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}

fn varredura_aberturas(dir: &str, args: &str, simula: bool, rapido: bool) {
    let get = |k: &str| args.split(' ').find_map(|t| t.strip_prefix(k).map(String::from));
    let reab: usize = get("aberturas=").and_then(|v| v.parse().ok()).unwrap_or(10).clamp(1, 40);
    let cham: usize = get("chamadas=").and_then(|v| v.parse().ok()).unwrap_or(2).clamp(1, 4);
    let carga: f64 = get("carga=").and_then(|v| v.parse().ok()).unwrap_or(62.5f64).clamp(0.0, 124.0);
    // 2o nivel de carga (gestora 08:08): perto da operacao, na 1a chamada de cada uma das `n2` primeiras reaberturas e na assentada
    let carga2: f64 = get("carga2=").and_then(|v| v.parse().ok()).unwrap_or(110.0f64).clamp(0.0, 124.0);
    let n2: usize = get("n2=").and_then(|v| v.parse().ok()).unwrap_or(reab).min(reab);
    let historico = get("historico=");
    let seg: u64 = get("seg=").and_then(|v| v.parse().ok()).unwrap_or(if rapido { 3 } else { 15 }).clamp(2, 60);
    let mut taxas: Vec<u32> = get("taxas=").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![192000, 96000, 48000]);
    let mut ib = vec![0u8; 4096];
    let info0 = ulib::audio_info(&mut ib).to_string();
    let hz0 = info0.find("saida ativa a ").and_then(|i| info0[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
    // `taxas=0`: so a taxa ativa, sem trocar (QEMU)
    let sem_troca = taxas.is_empty() || taxas == [0];
    if sem_troca {
        taxas = vec![if hz0 >= 8000 { hz0 } else { 48000 }];
    }
    let mut sem: u64 = get("semente=").and_then(|v| v.parse().ok()).unwrap_or(ulib::uptime_ms() ^ 0x9e37_79b9_7f4a_7c15);
    if sem == 0 {
        sem = 1;
    }
    let sem0 = sem;
    let mut rnd = move || {
        sem ^= sem << 13;
        sem ^= sem >> 7;
        sem ^= sem << 17;
        sem
    };
    let t0 = ulib::uptime_ms();
    let total = taxas.len() * (reab * cham + 1);
    let mut n = 0usize;
    let mut nota = format!(
        "# varredura de aberturas (docs/P99_POR_ABERTURA.md): taxas {:?}; {reab} reaberturas USB x {cham} chamadas por taxa + 1 chamada assentada; S1 N=1mf e S2 pareados na mesma abertura (bloco=ab ordem=alt), guarda 0, cadeia vazia, cargas 0 e {carga:.2} us/mf (+ {carga2:.2} us/mf numa chamada de cada uma das {n2} primeiras reaberturas, alternando 1a/2a, e na assentada) em ordem sorteada; passos de {seg} s; semente {sem0}{}\n# taxa ativa no inicio {hz0} Hz\n",
        taxas, if simula { "; SIMULA (modelo: nao decide nada real)" } else { "" }
    );
    let mut regs: Vec<RegAb> = Vec::new();
    for (ti, &hz) in taxas.iter().enumerate() {
        if !simula && !sem_troca && (hz != hz0 || ti > 0) {
            let sub = format!("{dir}/taxa{}", ti + 1);
            let _ = ulib::fs::mkdir(&sub);
            if let Some(pid) = ulib::spawn("/bin/rig", &format!("taxa {sub} hz={hz}")) {
                let _ = ulib::wait(pid);
            }
            let info1 = ulib::audio_info(&mut ib).to_string();
            let hz1 = info1.find("saida ativa a ").and_then(|i| info1[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
            nota.push_str(&format!("taxa {hz} Hz pedida: ativa {hz1} Hz\n"));
            if hz1 != hz {
                nota.push_str(&format!("ERRO: a taxa {hz} Hz nao ficou ativa: taxa pulada\n"));
                n += reab * cham + 1;
                continue;
            }
        }
        for r in 1..=reab {
            for k in 1..=cham {
                n += 1;
                ulib::passo(&format!("aberturas {n}/{total}: {} kHz, reabertura {r}, chamada {k}", hz / 1000));
                let mut cargas = vec![0.0, carga];
                // a chamada que leva a carga 2 alterna entre as reaberturas (Lab 08:23: senao carga e ordem da chamada se confundem)
                if k == (r - 1) % cham + 1 && r <= n2 && carga2 > 0.0 {
                    cargas.push(carga2);
                }
                embaralha(&mut cargas, &mut rnd);
                let sub = format!("{dir}/t{}r{r:02}c{k}", ti + 1);
                // assenta tambem aqui (como nos degraus, 8267de2): com assentar=off o rig nao religa a saida USB (#0206: OUT submetidos 0 em
                // 47/47 chamadas, 0 cliques); a reabertura (k == 1) continua sendo o que varia entre as chamadas desta serie
                for (m, c, pos, p) in chamada_ab(dir, &sub, hz, &cargas, seg, k == 1, true, simula, &mut rnd, &mut nota, "passa cadeia=vazia") {
                    regs.push(RegAb { hz, reab: r, cham: k, assentado: false, modo: m, carga: c, pos, p });
                }
            }
        }
        n += 1;
        ulib::passo(&format!("aberturas {n}/{total}: {} kHz, chamada assentada", hz / 1000));
        let mut cargas = vec![0.0, carga, carga2];
        embaralha(&mut cargas, &mut rnd);
        let sub = format!("{dir}/t{}as", ti + 1);
        for (m, c, pos, p) in chamada_ab(dir, &sub, hz, &cargas, seg, true, true, simula, &mut rnd, &mut nota, "passa cadeia=vazia") {
            regs.push(RegAb { hz, reab: 0, cham: 0, assentado: true, modo: m, carga: c, pos, p });
        }
    }
    // volta a taxa do inicio (o boot e sempre 48 kHz)
    if !simula && !sem_troca && hz0 >= 8000 && taxas.last().copied() != Some(hz0) {
        let sub = format!("{dir}/taxa_volta");
        let _ = ulib::fs::mkdir(&sub);
        if let Some(pid) = ulib::spawn("/bin/rig", &format!("taxa {sub} hz={hz0}")) {
            let _ = ulib::wait(pid);
        }
        nota.push_str(&format!("taxa de volta a {hz0} Hz\n"));
    }
    // ---- saidas: aberturas.txt (1 linha por passo) e resumo.txt ----
    let nome = |m: usize| if m == 1 { "S2" } else { "S1" };
    let mut lin = String::from("# taxa_hz reabertura chamada assentado modo carga_us_mf posicao_no_par cliques cadeia_p50_us cadeia_p99_us cadeia_max_us patamar_p50_us patamar_p99_us integro direto_p50_us\n");
    for g in &regs {
        lin.push_str(&format!("{} {} {} {} {} {:.2} {} {} {} {} {} {} {} {} {}\n", g.hz, g.reab, g.cham, if g.assentado { "sim" } else { "nao" }, nome(g.modo), g.carga, g.pos + 1, g.p.cliques,
            g.p.p50, g.p.p99, g.p.max, patamar(g.p.p50), patamar(g.p.p99), ok(g.p.integro()), g.p.direto_p50));
    }
    let _ = grava(&format!("{dir}/aberturas.txt"), &lin);
    // aberturas.csv no formato do Lab (lab/docs/VARREDURA_ABERTURAS.md, Lab 08:22): 1 linha por chamada (nivel=chamada) e 1 por
    // reabertura (nivel=reabertura: todos os cliques das chamadas dela juntos), por taxa x config x carga; a chamada assentada vai
    // como nivel=assentada. boot = id que so muda com reinicio real (pacote + uptime no inicio); abertura = id da reabertura dentro do
    // boot, IGUAL para S1 e S2 (pareamento); p50/p99 por posto mais proximo sobre os cliques brutos; integro OK|FALHA.
    let pac = le("/pacote.txt");
    let pnum: String = pac.lines().next().unwrap_or("").chars().filter(|c| c.is_ascii_digit()).collect();
    let boot = format!("p{}_{}", if pnum.is_empty() { String::from("x") } else { pnum }, t0);
    let cfgn = |m: usize| if m == 1 { "s2" } else { "s1n1" };
    let mut csv = String::from("taxa_hz,config,nivel,carga_us_mf,boot,abertura,chamada,n_cliques,p50_us,p99_us,integro,direto_p50_us\n");
    // direto_p50_us (coluna extra no fim, depois do formato do Lab): p50 do round trip direto da chamada; no nivel reabertura, a mediana
    // dos diretos das chamadas dela
    let linha = |csv: &mut String, hz: u32, m: usize, nivel: &str, c: f64, ab: &str, ch: &str, v: &[i64], int: bool, dir: Option<i64>| {
        csv.push_str(&format!("{hz},{},{nivel},{c:.2},{boot},{ab},{ch},{},{},{},{},{}\n", cfgn(m), v.len(),
            pct(v, 0.5).map_or(String::from("N/A"), |x| x.to_string()), pct(v, 0.99).map_or(String::from("N/A"), |x| x.to_string()), ok(int),
            dir.filter(|&d| d > 0).map_or(String::from("N/A"), |d| d.to_string())));
    };
    for g in &regs {
        let (nivel, ab, ch) = if g.assentado { ("assentada", String::from("as"), String::new()) } else { ("chamada", g.reab.to_string(), g.cham.to_string()) };
        linha(&mut csv, g.hz, g.modo, nivel, g.carga, &ab, &ch, &g.p.cadeia, g.p.integro(), Some(g.p.direto_p50));
    }
    for &hz in &taxas {
        for r in 1..=reab {
            for m in 0..2 {
                for &c in &[0.0, carga, carga2] {
                    let gs: Vec<&RegAb> = regs.iter().filter(|g| g.hz == hz && !g.assentado && g.reab == r && g.modo == m && (g.carga - c).abs() < 0.01).collect();
                    if gs.is_empty() {
                        continue;
                    }
                    let v: Vec<i64> = gs.iter().flat_map(|g| g.p.cadeia.iter().copied()).collect();
                    let ds: Vec<i64> = gs.iter().map(|g| g.p.direto_p50).filter(|&d| d > 0).collect();
                    linha(&mut csv, hz, m, "reabertura", c, &r.to_string(), "", &v, gs.iter().all(|g| g.p.integro()), mediana(&ds));
                }
            }
        }
    }
    let _ = grava(&format!("{dir}/aberturas.csv"), &csv);
    let mut res = String::new();
    res.push_str(&format!("varredura de aberturas: {} passos de dados de {} previstos; {} nao integros; {} s; semente {sem0}{}\n",
        regs.len(), taxas.len() * (reab * cham * 4 + n2 * 2 + 6), regs.iter().filter(|g| !g.p.integro()).count(), (ulib::uptime_ms() - t0) / 1000, if simula { "; SIMULA" } else { "" }));
    res.push_str("pre-registro: unidade = CHAMADA (S1 e S2 pareados na mesma abertura); reabertura e boot registrados; nunca o clique\n");
    for &hz in &taxas {
        for &c in &[0.0, carga, carga2] {
            let un = |m: usize| -> Vec<&RegAb> { regs.iter().filter(|g| g.hz == hz && !g.assentado && g.modo == m && (g.carga - c).abs() < 0.01).collect() };
            let (s1, s2) = (un(0), un(1));
            for (m, v) in [(0usize, &s1), (1, &s2)] {
                let p99: Vec<i64> = v.iter().map(|g| g.p.p99).collect();
                let p50: Vec<i64> = v.iter().map(|g| g.p.p50).collect();
                let mut hist: Vec<(i64, usize)> = Vec::new();
                for &x in &p99 {
                    let pt = patamar(x);
                    match hist.iter_mut().find(|h| h.0 == pt) {
                        Some(h) => h.1 += 1,
                        None => hist.push((pt, 1)),
                    }
                }
                hist.sort();
                // 2 niveis: chamadas da mesma reabertura com o mesmo patamar do p99
                let mut iguais = 0;
                let mut com_par = 0;
                for r in 1..=reab {
                    let pts: Vec<i64> = v.iter().filter(|g| g.reab == r).map(|g| patamar(g.p.p99)).collect();
                    if pts.len() >= 2 {
                        com_par += 1;
                        if pts.iter().all(|&x| x == pts[0]) {
                            iguais += 1;
                        }
                    }
                }
                let ass: Vec<String> = regs.iter().filter(|g| g.hz == hz && g.assentado && g.modo == m && (g.carga - c).abs() < 0.01).map(|g| format!("{}/{}", g.p.p50, g.p.p99)).collect();
                res.push_str(&format!(
                    "{} kHz carga {c:.2} {}: {} chamadas; p99 por chamada min/mediana/max {}/{}/{} us; p50 mediana {} us; patamares do p99 (us:chamadas) {}; mesma reabertura com o mesmo patamar {iguais} de {com_par}; assentada p50/p99 {}\n",
                    hz / 1000, nome(m), v.len(), p99.iter().min().map_or(String::from("N/A"), |x| x.to_string()), mediana(&p99).map_or(String::from("N/A"), |x| x.to_string()),
                    p99.iter().max().map_or(String::from("N/A"), |x| x.to_string()), mediana(&p50).map_or(String::from("N/A"), |x| x.to_string()),
                    hist.iter().map(|h| format!("{}:{}", h.0, h.1)).collect::<Vec<_>>().join(" "), if ass.is_empty() { String::from("N/A") } else { ass.join(" ") }
                ));
            }
            // pareado: S2 - S1 na MESMA chamada, em patamares do p99
            let (mut menor, mut igual, mut maior) = (0, 0, 0);
            let mut difs: Vec<i64> = Vec::new();
            let mut ordem: Vec<i64> = Vec::new();
            for a in &s1 {
                if let Some(b) = s2.iter().find(|b| b.reab == a.reab && b.cham == a.cham) {
                    let d = (patamar(b.p.p99) - patamar(a.p.p99)) / PATAMAR_US;
                    difs.push(d * PATAMAR_US);
                    if d < 0 { menor += 1 } else if d == 0 { igual += 1 } else { maior += 1 }
                    // efeito da ordem: p50 do 2o do par - p50 do 1o
                    let (pri, seg_): (&RegAb, &RegAb) = if a.pos == 0 { (*a, *b) } else { (*b, *a) };
                    ordem.push(seg_.p.p50 - pri.p.p50);
                }
            }
            res.push_str(&format!(
                "{} kHz carga {c:.2} PAREADO (S2 - S1 na mesma chamada, p99 em patamares): S2 menor {menor}, igual {igual}, maior {maior}; diferenca mediana {} us; ordem (2o - 1o do par, p50) mediana {} us\n",
                hz / 1000, mediana(&difs).map_or(String::from("N/A"), |x| x.to_string()), mediana(&ordem).map_or(String::from("N/A"), |x| x.to_string())
            ));
            let veredito = if menor + igual + maior == 0 { String::from("N/A (sem pares)") } else if menor > maior { String::from("S2 mais baixo") } else if maior > menor { String::from("S1 mais baixo") } else { String::from("empate") };
            res.push_str(&format!("veredito {} kHz carga {c:.2} (unidade = chamada, sinal dos pares): {veredito} ({menor} a {maior}, {igual} empates)\n", hz / 1000));
        }
    }
    let _ = grava(&format!("{dir}/resumo.txt"), &res);
    let _ = grava(&format!("{dir}/relatorio.txt"), &format!("{nota}\n{res}"));
    // historico fora do rodizio <sessao>.ant (gestora 08:07): resumo, relatorio e aberturas.txt em <historico>/p<NNNN> (de /pacote.txt)
    if let Some(h) = historico {
        let alvo = copia_historico(dir, &h, "", &["aberturas.txt", "aberturas.csv", "resumo.txt", "relatorio.txt"]);
        ulib::passo(&format!("aberturas: historico em {alvo}"));
    }
    ulib::passo(&format!("aberturas: fim, {} passos, {} s", regs.len(), (ulib::uptime_ms() - t0) / 1000));
}

// ---- RAMPA DE CARGA (gestora 08:55/09:02, criterio do Lab em lab/docs/CRITERIO_FOLGA.md) ----------------------------------------
// `autoconf <pasta> rampa=1 [guardas=0,125] [grosso=10] [fino=2] [max=124] [seg=30] [repet=5] [simula=1] [rapido=1] [historico=<pasta>]`
// Na taxa ativa, S2 (bloco variavel), bloco de 1 microquadro, cadeia vazia, a carga SINTETICA do rig (espera ocupada de X us por
// microquadro no laco, contador de 54 MHz; ferramenta de medida, nada novo no kernel) sobe em degraus a partir de X = 0. Cada degrau =
// UMA chamada do rig com `repet` passos de `seg` s no mesmo X (5 x 30 s = 150 s, ~1,2 M blocos a 8000 blocos/s). Passo grosso ate o
// 1o estouro, depois passo fino entre o ultimo X sem estouro e o 1o com estouro. Cada guarda recomeca em X = 0.
// ESTOURO no degrau (Lab §1) = qualquer um de: bloco tardio (violacoes do microquadro do rig: custo > prazo), pulo do tardio
// (LATE_JUMPS do kernel lido por uma thread vigia a cada 200 ms, so leitura), underrun, erro, perda, clique sem retorno, passo nao
// integro, ou bloco >= 40 ms (custo max). LATE_DONE (atraso em pacote ja concluido, o unico possivel com guarda 0) vai no CSV, sem
// entrar no criterio. Saidas: rampa.csv (uma linha por degrau), resumo.txt (X_ok e X_falha por guarda), progresso.txt.
static RJ_FIM: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static RJ_ACC: [core::sync::atomic::AtomicU64; 2] = [core::sync::atomic::AtomicU64::new(0), core::sync::atomic::AtomicU64::new(0)];
static RJ_STK: ulib::thread::Stack<16384> = ulib::thread::Stack::new();
static RJ_VIVA: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Vigia dos contadores do tardio (syscall 50 [14] LATE_JUMPS e [15] LATE_DONE, zerados pelo kernel quando o modo tardio e religado):
/// soma os segmentos entre zeragens. O que entrar entre a ultima leitura e uma zeragem (< 200 ms) se perde: limite declarado.
fn rj_vigia(_: usize) {
    let le16 = || ulib::core_counters16().map(|v| [v[14], v[15]]).filter(|v| v[0] != u64::MAX);
    let Some(mut ult) = le16() else {
        RJ_ACC[0].store(u64::MAX, Ordering::Relaxed);
        RJ_ACC[1].store(u64::MAX, Ordering::Relaxed);
        RJ_VIVA.store(false, Ordering::Relaxed);
        return;
    };
    let mut base = ult;
    let mut acc = [0u64; 2];
    loop {
        let fim = RJ_FIM.load(Ordering::Relaxed);
        ulib::sleep(200);
        if let Some(v) = le16() {
            for i in 0..2 {
                if v[i] < ult[i] {
                    acc[i] += ult[i].saturating_sub(base[i]);
                    base[i] = 0;
                }
                ult[i] = v[i];
            }
        }
        if fim {
            break;
        }
    }
    for i in 0..2 {
        RJ_ACC[i].store(acc[i] + ult[i].saturating_sub(base[i]), Ordering::Relaxed);
    }
    RJ_VIVA.store(false, Ordering::Relaxed);
}

/// Um degrau da rampa.
struct DegRampa {
    x: f64,
    fino: bool,
    passos: usize,
    dur_ms: i64,
    viol: i64,
    pulos: i64,
    concl: i64,
    underruns: i64,
    erros: i64,
    perdas: i64,
    sem_ret: i64,
    integros: usize,
    rt_p50: Option<i64>,
    rt_p99_9: Option<i64>,
    custo_p999: f64,
    custo_max: f64,
}

impl DegRampa {
    fn estouro(&self) -> bool {
        self.passos == 0 || self.viol != 0 || self.pulos > 0 || self.underruns != 0 || self.erros != 0 || self.perdas != 0 || self.sem_ret != 0
            || self.integros < self.passos || self.custo_max >= 40_000.0
    }
}

fn rampa_carga(dir: &str, args: &str, simula: bool, rapido: bool) {
    let get = |k: &str| args.split(' ').find_map(|t| t.strip_prefix(k).map(String::from));
    let guardas: Vec<i64> = get("guardas=").unwrap_or_else(|| String::from("0,125")).split(',').filter_map(|x| x.trim().parse().ok()).filter(|&g| (0..=2000).contains(&g)).collect();
    let grosso: f64 = get("grosso=").and_then(|v| v.parse().ok()).unwrap_or(10.0f64).clamp(1.0, 60.0);
    let fino: f64 = get("fino=").and_then(|v| v.parse().ok()).unwrap_or(2.0f64).clamp(0.5, grosso);
    let xmax: f64 = get("max=").and_then(|v| v.parse().ok()).unwrap_or(124.0f64).clamp(0.0, 124.0);
    let seg: u64 = get("seg=").and_then(|v| v.parse().ok()).unwrap_or(if rapido { 3 } else { 30 }).clamp(3, 30);
    let repet: usize = get("repet=").and_then(|v| v.parse().ok()).unwrap_or(if rapido { 1 } else { 5 }).clamp(1, 10);
    let historico = get("historico=");
    let mut ib = vec![0u8; 4096];
    let info0 = ulib::audio_info(&mut ib).to_string();
    let hz0 = info0.find("saida ativa a ").and_then(|i| info0[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
    let hz = if hz0 >= 8000 { hz0 } else { 48000 };
    let fpm = (hz as u64 / 8000).max(1);
    let t0 = ulib::uptime_ms();
    let pac = le("/pacote.txt");
    let pnum: String = pac.lines().next().unwrap_or("").chars().filter(|c| c.is_ascii_digit()).collect();
    let boot = format!("p{}_{}", if pnum.is_empty() { String::from("x") } else { pnum }, t0);
    let up = || {
        let t = ulib::uptime_ms() / 1000;
        format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    };
    let mut nota = format!(
        "# rampa de carga (lab/docs/CRITERIO_FOLGA.md): taxa ativa {hz0} Hz, S2, bloco {fpm} quadros (1 microquadro, prazo 125 us), cadeia vazia, guardas {:?} us, grade grossa {grosso} us/mf ate o 1o estouro e fina {fino} us/mf, X max {xmax}, {repet} passos de {seg} s por degrau; N nominal = duracao x 8000 blocos/s{}\n",
        guardas, if simula { "; SIMULA (modelo: nao decide nada real)" } else { "" }
    );
    let mut csv = String::from("boot,taxa_hz,estrategia,bloco_quadros,prazo_us,guarda_us,x_us_mf,fase,passos,duracao_s,n_blocos_nominal,blocos_tardios,pulos_tardio,concluidos_tardio,underruns,erros,perdas,sem_retorno,passos_integros,rt_p50_us,rt_p99_9_us,custo_bloco_p99_9_us,custo_bloco_max_us,estouro\n");
    let mut prog = String::new();
    let mut res = String::new();
    let mut n = 0usize;
    for &g in &guardas {
        let mut degs: Vec<DegRampa> = Vec::new();
        let (mut x_ok, mut x_falha): (Option<f64>, Option<f64>) = (None, None);
        // fila de X: grossa a partir de 0; o fino entra depois do 1o estouro
        let mut x = 0.0f64;
        let mut fase_fina = false;
        let mut fino_ate = 0.0f64;
        loop {
            if (!fase_fina && x > xmax + 1e-9) || (fase_fina && x >= fino_ate - 1e-9) {
                break;
            }
            n += 1;
            ulib::passo(&format!("rampa {n}: guarda {g} us, carga {x:.1} us/mf{}", if fase_fina { " (fino)" } else { "" }));
            let sub = format!("{dir}/g{g}_x{:05}", (x * 10.0 + 0.5) as i64);
            let _ = ulib::fs::mkdir(&sub);
            prog.push_str(&format!("{} rampa {n}: guarda {g} us, carga {x:.1} us/mf, {} x {seg} s, pasta {sub}\n", up(), repet));
            let _ = grava(&format!("{dir}/progresso.txt"), &prog);
            let d = if simula {
                // modelo SO para exercitar o codigo: estouro a partir de 120 - g/25 us/mf
                let est = x >= 120.0 - g as f64 / 25.0;
                DegRampa { x, fino: fase_fina, passos: repet, dur_ms: (repet as u64 * seg * 1000) as i64, viol: est as i64 * 3, pulos: 0, concl: 0, underruns: 0, erros: 0,
                    perdas: 0, sem_ret: 0, integros: repet, rt_p50: Some(1250), rt_p99_9: Some(1375), custo_p999: x + 3.0, custo_max: x + 9.0 }
            } else {
                let lista: Vec<String> = (0..repet).map(|_| format!("{x:.2}")).collect();
                let a = format!(
                    "vivo {sub} passa malha varre block={fpm} seg={seg} ini={g} min={g} cadeia=vazia prime=0 fila=1 continua bloco=var crit=mf refino=0 ac=1 aquece=1 seg_aq=5 atraso_por=quadro atrasos={}",
                    lista.join(",")
                );
                let _ = grava(&format!("{sub}/comando.txt"), &format!("rig {a}\n"));
                RJ_FIM.store(false, Ordering::Relaxed);
                RJ_VIVA.store(true, Ordering::Relaxed);
                let vigia = ulib::thread::spawn(&RJ_STK, rj_vigia, 0).is_some();
                if !vigia {
                    RJ_VIVA.store(false, Ordering::Relaxed);
                }
                match ulib::spawn("/bin/rig", &a) {
                    Some(pid) => {
                        let _ = ulib::wait(pid);
                    }
                    None => nota.push_str("ERRO: nao consegui iniciar /bin/rig\n"),
                }
                RJ_FIM.store(true, Ordering::Relaxed);
                let te = ulib::uptime_ms();
                while RJ_VIVA.load(Ordering::Relaxed) && ulib::uptime_ms() - te < 3000 {
                    ulib::sleep(50);
                }
                let lj = |i: usize| if !vigia { -1 } else { match RJ_ACC[i].load(Ordering::Relaxed) { u64::MAX => -1, v => v as i64 } };
                let txt = le(&format!("{sub}/resultado.txt"));
                let linhas: Vec<&str> = txt.lines().filter(|l| l.starts_with("INFO varre: lead ")).collect();
                let ps = le_passos(&sub, fpm, false);
                let mut d = DegRampa { x, fino: fase_fina, passos: 0, dur_ms: 0, viol: 0, pulos: lj(0), concl: lj(1), underruns: 0, erros: 0, perdas: 0, sem_ret: 0,
                    integros: 0, rt_p50: None, rt_p99_9: None, custo_p999: -1.0, custo_max: -1.0 };
                let mut todos: Vec<i64> = Vec::new();
                for (i, p) in ps.iter().enumerate() {
                    if p.aquec {
                        continue;
                    }
                    let l = linhas.get(i).copied().unwrap_or("");
                    d.passos += 1;
                    d.dur_ms += num_apos(l, "duracao do passo ").unwrap_or(0);
                    // violacoes do microquadro (custo > max(n, N) / taxa): bloco tardio
                    // sem a contagem na linha = -1 (conta como estouro: nunca "sem estouro" sem dado)
                    d.viol += num_apos(l, "/ taxa) ").unwrap_or(-1);
                    d.underruns += p.underruns;
                    d.erros += p.erros;
                    d.perdas += p.perdas;
                    d.sem_ret += p.sem_ret.max(0);
                    if p.integro() {
                        d.integros += 1;
                    }
                    todos.extend(p.cadeia.iter().copied());
                    let f = |k: &str| l.find(k).and_then(|j| l[j + k.len()..].split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(-1.0);
                    d.custo_p999 = d.custo_p999.max(f("custo por bloco P99,9 "));
                    let cm = l.find("custo por bloco P99,9 ").map_or(-1.0, |j| { let r = &l[j..]; r.find(" max ").and_then(|k| r[k + 5..].split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(-1.0) });
                    d.custo_max = d.custo_max.max(cm);
                }
                d.rt_p50 = pct(&todos, 0.5);
                d.rt_p99_9 = pct(&todos, 0.999);
                if d.passos != repet {
                    nota.push_str(&format!("AVISO: {sub}: {} passos de dados, previstos {repet}\n", d.passos));
                }
                for l in txt.lines().filter(|l| l.starts_with("FALHA")) {
                    nota.push_str(&format!("{sub}: {l}\n"));
                }
                d
            };
            let est = d.estouro();
            let na = |v: Option<i64>| v.map_or(String::from("N/A"), |x| x.to_string());
            let nd = |v: i64| if v < 0 { String::from("N/D") } else { v.to_string() };
            csv.push_str(&format!(
                "{boot},{hz},S2,{fpm},125,{g},{:.1},{},{},{:.1},{},{},{},{},{},{},{},{},{},{},{},{:.1},{:.1},{}\n",
                d.x, if d.fino { "fino" } else { "grosso" }, d.passos, d.dur_ms as f64 / 1000.0, d.dur_ms * 8, d.viol, nd(d.pulos), nd(d.concl), d.underruns, d.erros, d.perdas,
                d.sem_ret, d.integros, na(d.rt_p50), na(d.rt_p99_9), d.custo_p999, d.custo_max, if est { "sim" } else { "nao" }
            ));
            let _ = grava(&format!("{dir}/rampa.csv"), &csv);
            prog.push_str(&format!("{} rampa {n}: guarda {g} us, carga {x:.1} us/mf: estouro {}\n", up(), if est { "SIM" } else { "nao" }));
            let _ = grava(&format!("{dir}/progresso.txt"), &prog);
            degs.push(d);
            if est {
                if x_falha.is_none_or(|f| x < f) {
                    x_falha = Some(x);
                }
                if fase_fina {
                    break;
                }
                // 1o estouro na grade grossa: refina entre o ultimo X sem estouro e este
                fase_fina = true;
                fino_ate = x;
                x = x_ok.map_or(fino, |o| o + fino);
                continue;
            }
            // so conta como X_ok se TODOS os degraus abaixo foram sem estouro (cada guarda recomeca em 0)
            if degs.iter().all(|e| e.x > x || !e.estouro()) {
                x_ok = Some(x_ok.map_or(x, |o: f64| o.max(x)));
            }
            x += if fase_fina { fino } else { grosso };
        }
        let nmin = degs.iter().filter(|e| x_ok.is_some_and(|o| e.x <= o)).map(|e| e.dur_ms * 8).min();
        res.push_str(&format!(
            "guarda {g} us: X_ok {} us/mf, X_falha {} us/mf (resolucao {fino} us/mf); {} degraus; menor N nominal ate X_ok {}{}\n",
            x_ok.map_or(String::from("N/D"), |v| format!("{v:.1}")), x_falha.map_or(String::from("N/D (nenhum estouro ate o max)"), |v| format!("{v:.1}")), degs.len(),
            nmin.map_or(String::from("N/A"), |v| v.to_string()), if nmin.is_some_and(|v| v < 1_000_000) { " (< 1 000 000: SEM PROVA pelo criterio do Lab)" } else { "" }
        ));
    }
    let cab = format!("rampa de carga: {} degraus; {} s; boot {boot}{}\n", n, (ulib::uptime_ms() - t0) / 1000, if simula { "; SIMULA" } else { "" });
    let _ = grava(&format!("{dir}/resumo.txt"), &format!("{cab}{res}"));
    let _ = grava(&format!("{dir}/relatorio.txt"), &format!("{nota}\n{cab}{res}"));
    if let Some(h) = historico {
        let alvo = copia_historico(dir, &h, "rampa_", &["rampa.csv", "resumo.txt", "relatorio.txt"]);
        ulib::passo(&format!("rampa: historico em {alvo}"));
    }
    prog.push_str(&format!("{} rampa: fim, {n} degraus\n", up()));
    let _ = grava(&format!("{dir}/progresso.txt"), &prog);
    ulib::passo(&format!("rampa: fim, {n} degraus, {} s", (ulib::uptime_ms() - t0) / 1000));
}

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
    // degrau da cadeia (D0 vazia .. D4; docs: AutoConfig por degrau): vai na linha 2 do relatorio para o Lab comparar taxa x degrau
    let mut degrau = String::from("D0");
    let (mut taxa, mut meta, mut lim, mut tempo_min, mut rapido, mut simula_, mut todos, mut exercita) = (0u32, 50.0f64, 0i64, 180u64, false, false, false, false);
    for t in it {
        if let Some(v) = t.strip_prefix("taxa=") {
            taxa = v.parse().unwrap_or(0);
        } else if let Some(v) = t.strip_prefix("degrau=") {
            degrau = String::from(v);
        } else if let Some(v) = t.strip_prefix("meta=") {
            meta = v.parse().unwrap_or(50.0);
        } else if let Some(v) = t.strip_prefix("lim=") {
            lim = v.parse().unwrap_or(0);
        } else if let Some(v) = t.strip_prefix("tempo=") {
            tempo_min = v.parse().unwrap_or(180);
        } else if t == "rapido=1" {
            rapido = true;
        } else if t == "simula=1" {
            simula_ = true;
        } else if t == "exercita=1" {
            exercita = true;
        } else if t == "todos=1" {
            todos = true;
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
    if args.split(' ').any(|t| t.starts_with("aberturas=")) {
        varredura_aberturas(&dir, &args, simula_, rapido);
        return;
    }
    if args.split(' ').any(|t| t.starts_with("rampa=")) {
        rampa_carga(&dir, &args, simula_, rapido);
        return;
    }
    if args.split(' ').any(|t| t.starts_with("bloco1=")) {
        bloco1(&dir, &args, simula_, rapido);
        return;
    }
    if args.split(' ').any(|t| t.starts_with("degraus=")) {
        degraus_cadeia(&dir, &args, simula_, rapido);
        return;
    }
    let mut ib = vec![0u8; 4096];
    let info0 = ulib::audio_info(&mut ib).to_string();
    let hz0 = info0.find("saida ativa a ").and_then(|i| info0[i + 14..].split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
    let mut c = Ctx {
        dir: dir.clone(),
        hz: if taxa > 0 { taxa } else { hz0 },
        rapido,
        simula: simula_,
        exercita: exercita && rapido,
        t0: ulib::uptime_ms(),
        tempo_ms: tempo_min * 60_000,
        n_med: 0,
        n_med_max: 0,
        traco: false,
        planejados: 0,
        executados: 0,
        colhidos: 0,
        series_prev: 0,
        series_col: 0,
        log: String::new(),
        resumo: String::new(),
        pat: String::from("# medida candidato rotulo passo guarda_us carga_us_mf cadeia_p50_us patamar (p50/125, arredondado) integro\n"),
        csv: String::from("medida,candidato,rotulo,guarda_us,carga_us_mf,cliques,cadeia_p50_us,cadeia_p99_exploratorio_us,cadeia_max_us,jitter_us,patamares,perdas,underruns,sequencia,bit_a_bit,acumulo_max_us,anel_max_us,fora_do_bloco_pct,agregacao_pct_chamadas,chamadas_por_mf,cliques_brutos,amostras_fila,fila_pcm_max_us\n"),
    };
    // estabilidade por passo de 30 s em todas as fases (o mesmo passo do #0192)
    let seg1 = if rapido { 3 } else { 30 };
    let seg2 = if rapido { 3 } else { 30 };
    let seg3 = if rapido { 3 } else { 30 };
    c.nota("# autoconf: o LeanOS descobre a propria configuracao de audio (docs/AUTOCONFIG_PROPOSTA.md, secao 0)");
    c.nota(&format!("degrau {degrau}{}; taxa {} Hz; percentil_def=posto_mais_proximo (posto = ceil(n*p), sem interpolacao; igual ao rig); p99 por passo vem do rig, p99 agrupado e calculado aqui com a mesma definicao", if degrau == "D0" { " (cadeia vazia)" } else { "" }, c.hz));
    c.nota(&format!("pasta {dir}; taxa pedida {} Hz (ativa no inicio {hz0} Hz); meta de orcamento {meta}% do microquadro; limite de latencia {}; tempo {tempo_min} min; estabilidade por passo de {seg1} s (piso e fronteiras) e de {seg3} s (recuperacao e confirmacao){}{}",
        c.hz, if lim > 0 { format!("p99 agrupado <= {lim} us") } else { String::from("nenhum") }, if rapido { "; RAPIDO (passos de 3 s: so testa o procedimento)" } else { "" }, if simula_ { "; SIMULA (modelo no lugar do rig: nao decide nada real)" } else { "" }));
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
    if c.hz < 8000 && (c.simula || c.rapido) {
        // so para exercitar o procedimento (QEMU sem audio ativo): nada disso decide algo real
        c.hz = 48000;
        c.nota("sem taxa ativa (QEMU?): usando 48000 Hz so para exercitar a busca; a sugestao nao vale");
    }
    if c.hz < 8000 {
        fim(&mut c, None, "nao decidido: sem audio USB ativo", false, hz0);
        return;
    }
    let mut cands = vec![Cand::novo(Modo::S2, 1), Cand::novo(Modo::S1, 1)];
    if todos {
        cands.push(Cand::novo(Modo::S1, 2));
        cands.push(Cand::novo(Modo::S1, 4));
    }
    // N de medidas previsto (n/N da tela): piso, grade, refino e recuperacao por candidato + ate 3 finalistas x 3 aberturas
    c.n_med_max = cands.len() * 4 + 3 * cands.len().min(3);
    // FASE 1: piso (guarda)
    c.nota(&format!("## fase 1: piso (sem carga; guarda 625 -> 0 us em passos de 125; 625 e acomodacao, descartado; estabilidade por passo de {seg1} s)"));
    for cand in cands.iter_mut() {
        if duracao_medida(&c, 6, seg1) > c.resta_ms() {
            cand.nota = String::from("fora: tempo acabou na fase 1");
            continue;
        }
        let ps = medir(&mut c, &format!("piso {}", cand.nome()), cand, None, &[], seg1, 6, false);
        let bloco_us = cand.nmf as f64 * MF_US;
        let mut boa: Option<(i64, i64)> = None;
        let mut linhas = Vec::new();
        // descendo: a menor guarda tal que ela e todas as maiores (exceto a de acomodacao) passam
        let mut ps_ord: Vec<&Passo> = ps.iter().filter(|p| p.guarda <= 500).collect();
        ps_ord.sort_by(|a, b| b.guarda.cmp(&a.guarda));
        for p in &ps_ord {
            let r = p.reprova(bloco_us, 0);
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
            None if c.exercita => {
                // EXERCITA: segue com a maior guarda medida, so para as fases seguintes rodarem
                cand.guarda = ps_ord.first().map(|p| p.guarda).or(Some(625));
                cand.piso_p50 = ps_ord.first().map(|p| p.p50);
            }
            None => cand.nota = String::from("fora: nenhuma guarda passou sem carga"),
        }
        c.nota(&format!("{}: {}\n{}", cand.nome(), match boa { Some((g, p)) => format!("menor guarda que passa {g} us (cadeia p50 {p} us)"), None => String::from("nenhuma guarda passou") }, linhas.join("\n")));
    }
    // FASE 2: fronteiras (grade grossa + refino de cada fronteira) na guarda escolhida
    c.nota(&format!("## fase 2: fronteiras (carga C2 em us por microquadro, aplicada por quadro; grade grossa e {REFINO_PONTOS} pontos entre o ultimo bom e o 1o ruim de cada fronteira; estabilidade por passo de {seg2} s; p99 por passo exploratorio)"));
    for cand in cands.iter_mut().filter(|k| k.guarda.is_some()) {
        let bloco_us = cand.nmf as f64 * MF_US;
        let grossa: Vec<f64> = GRADE.iter().map(|f| f * MF_US).collect();
        if duracao_medida(&c, grossa.len(), seg2) > c.resta_ms() {
            cand.nota = String::from("fora: tempo acabou na fase 2");
            continue;
        }
        let mut ps = medir(&mut c, &format!("fronteiras {} (grade)", cand.nome()), cand, cand.guarda, &grossa, seg2, grossa.len(), false);
        let mut fr = fronteiras(&ps, bloco_us);
        // refino: pontos entre o ultimo bom e o 1o ruim de CADA fronteira, numa so abertura (uniao, sem repetir carga ja medida)
        let mut ref_c: Vec<f64> = Vec::new();
        for f in fr.iter() {
            if let (Some(a), Some(b)) = (f.bom, f.ruim) {
                for k in 1..=REFINO_PONTOS {
                    let x = ((a + (b - a) * k as f64 / (REFINO_PONTOS + 1) as f64) * 100.0 + 0.5) as i64;
                    let x = x as f64 / 100.0;
                    if !ref_c.iter().chain(grossa.iter()).any(|y| (y - x).abs() < 0.005) {
                        ref_c.push(x);
                    }
                }
            }
        }
        ref_c.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
        // teto de pontos: guarda os mais altos (as fronteiras de agregacao e integridade decidem a carga de operacao)
        if ref_c.len() > REFINO_MAX {
            ref_c.drain(..ref_c.len() - REFINO_MAX);
        }
        let mut linhas = Vec::new();
        if !ref_c.is_empty() {
            if duracao_medida(&c, ref_c.len(), seg2) <= c.resta_ms() {
                let ps2 = medir(&mut c, &format!("fronteiras {} (refino)", cand.nome()), cand, cand.guarda, &ref_c, seg2, ref_c.len(), false);
                ps.extend(ps2);
                fr = fronteiras(&ps, bloco_us);
            } else {
                linhas.push(String::from("  refino nao feito: tempo"));
            }
        }
        let mut v: Vec<&Passo> = ps.iter().collect();
        v.sort_by(|a, b| a.carga.partial_cmp(&b.carga).unwrap_or(core::cmp::Ordering::Equal));
        for p in v {
            linhas.push(format!("  carga {:.2} us/mf: cadeia p50 {} us, p99 (exploratorio, {} cliques) {} us, jitter {} us, {} patamares, agregacao {}, acumulo {} us, integridade {}",
                p.carga, p.p50, p.cliques, p.p99, p.jitter, p.npat,
                match (p.ag_frac, p.cpm) { (Some(f), Some(cp)) => format!("{:.2}% (chamadas/mf {cp:.2})", 100.0 * f), _ => String::from("N/A") },
                p.acum_max, if p.reprova_integ(bloco_us).is_empty() { "OK" } else { "FALHA" }));
        }
        // carga de operacao = fronteira de agregacao - margem (sem a agregacao medida: integridade, confianca rebaixada); nunca acima da integridade
        let (fonte, f_op) = if fr[2].medida && fr[2].bom.is_some() { ("agregacao", &fr[2]) } else { ("integridade", &fr[3]) };
        if let Some(b) = f_op.bom {
            let b = b.min(fr[3].bom.unwrap_or(b));
            cand.margem = MARGEM_MIN_US.max(f_op.resolucao().unwrap_or(0.0));
            cand.op = Some((b - cand.margem).max(0.0));
            cand.op_base = fonte;
        }
        cand.fr = fr;
        cand.perda1 = ps.iter().filter(|p| !p.aquec && !p.integro()).map(|p| p.carga).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))));
        let op = cand.op;
        c.nota(&format!("{} (guarda {} us): carga de operacao {}\n{}\n{}", cand.nome(), cand.guarda.unwrap_or(-1),
            op.map_or(String::from("nenhuma (nem a carga 0 passou)"), |o| format!("{o:.2} us/mf ({:.1}% do microquadro) = fronteira de {fonte} - margem {:.2}", 100.0 * o / MF_US, cand.margem)),
            (0..4).map(|i| format!("  fronteira de {}: {}", FR_NOMES[i], fr_txt(&cand.fr[i], op))).collect::<Vec<_>>().join("\n"),
            linhas.join("\n")));
    }
    // meta
    let meta_us = meta / 100.0 * MF_US;
    for cand in cands.iter_mut().filter(|k| k.nota.is_empty()) {
        match cand.op {
            Some(op) if op + 1e-9 >= meta_us => {}
            _ if c.exercita => {
                cand.op = Some(meta_us);
                cand.op_base = "exercita (carga = meta)";
            }
            Some(op) => cand.nota = format!("fora: carga de operacao {op:.2} us/mf abaixo da meta {meta_us:.2}"),
            None => cand.nota = String::from("fora: sem carga de operacao"),
        }
    }
    // FASE 3: recuperacao (eliminatoria): carga 0, sobrecarga (1a carga com perda), 3 passos de carga 0, fila amostrada 1/s
    c.nota(&format!("## fase 3: recuperacao (eliminatoria; carga 0, sobrecarga = 1a carga com perda REAL (fase 2, depois rampa {:?} us/mf ate perder), 3 passos de carga 0; fila PCM amostrada 1/s; estabilidade por passo de {seg3} s)", RAMPA_SOBRECARGA));
    for cand in cands.iter_mut().filter(|k| k.nota.is_empty()) {
        if duracao_medida(&c, 5, seg3) > c.resta_ms() {
            cand.recup_txt = String::from("nao medida: tempo");
            c.nota(&format!("{}: recuperacao nao medida (tempo)", cand.nome()));
            continue;
        }
        let snap = cand.clone();
        let (r, t, sob) = recup_rampa(&mut c, &format!("recuperacao {}", snap.nome()), &snap, snap.perda1, &RAMPA_SOBRECARGA, seg3, true);
        cand.sobrecarga = sob;
        cand.recupera = r;
        cand.recup_txt = t.lines().next().unwrap_or("").to_string();
        if r == Some(false) && !c.exercita {
            cand.nota = format!("fora: recuperabilidade ({})", cand.recup_txt);
        }
        c.nota(&format!("{} (1a perda real na fase 2: {}): {t}", cand.nome(), snap.perda1.map_or(String::from("nenhuma"), |x| format!("{x:.2} us/mf"))));
    }
    // finalistas (decisao do usuario 2026-12-05 20:25: a LATENCIA decide; pre-registro para o pacote de 96 kHz): menor piso p50
    // (a latencia conhecida antes da confirmacao), depois maior carga de operacao (folga), menor guarda, menor N, S2. Antes: maior
    // carga de operacao primeiro (um candidato de menor latencia podia ficar fora dos 3 finalistas).
    let mut fin: Vec<Cand> = cands.iter().filter(|k| k.nota.is_empty()).cloned().collect();
    fin.sort_by(|a, b| {
        a.piso_p50.unwrap_or(i64::MAX).cmp(&b.piso_p50.unwrap_or(i64::MAX))
            .then(b.op.partial_cmp(&a.op).unwrap_or(core::cmp::Ordering::Equal))
            .then(a.guarda.cmp(&b.guarda))
            .then(a.nmf.cmp(&b.nmf))
            .then(((a.modo == Modo::S1) as u8).cmp(&((b.modo == Modo::S1) as u8)))
    });
    fin.truncate(3);
    let cand_txt = format!("## candidatos\n{}", cands.iter().map(|k| format!("  {}: guarda {}, piso p50 {}, carga de operacao {}, recuperacao {}{}",
        k.nome(), k.guarda.map_or(String::from("N/A"), |g| format!("{g} us")), k.piso_p50.map_or(String::from("N/A"), |g| format!("{g} us")),
        k.op.map_or(String::from("N/A"), |e| format!("{e:.2} us/mf ({})", k.op_base)),
        match k.recupera { Some(true) => "recupera", Some(false) => "NAO recupera", None => "nao medida" },
        if k.nota.is_empty() { String::new() } else { format!(" ({})", k.nota) })).collect::<Vec<_>>().join("\n"));
    c.nota(&cand_txt);
    c.resumo.push_str(&cand_txt);
    c.resumo.push('\n');
    if fin.is_empty() {
        fim(&mut c, None, "nao decidido: nenhum candidato atende a meta com integridade, filas, previsibilidade e recuperacao", mudou_taxa, hz0);
        return;
    }
    // FASE 4: confirmacao (N_ABERT aberturas x 3 passos seguidos na carga de operacao, com traco)
    c.nota(&format!("## fase 4: confirmacao ({} finalistas; {N_ABERT} aberturas x 3 passos de {seg3} s na carga de operacao, traco T0-T10: estabilidade por passo de {seg3} s; previsibilidade DENTRO da abertura elimina; dispersao ENTRE aberturas medida (desempate; elimina so relativamente); p99 agrupado exploratorio, entra na decisao so com N >= {N_P99}; finalistas pelo menor piso p50; escolha: LATENCIA primeiro = menor p99 agrupado, depois menor p50 agrupado; folga so desempata (decisao do usuario 2026-12-05 20:25))", fin.len()));
    c.resumo.push_str("criterio de escolha: LATENCIA primeiro (decisao do usuario 2026-12-05 20:25): integras e recuperaveis; finalistas pelo menor piso p50; vence o menor patamar (125 us) do p99 agrupado, depois o do p50 agrupado; folga so desempata
");
    c.n_med_max = c.n_med + fin.len() * N_ABERT;
    c.traco = true;
    // (candidato, p99 agrupado, cliques, motivo de saida, p50 agrupado da cadeia na carga de operacao)
    let mut res: Vec<(Cand, Option<i64>, usize, String, Option<i64>)> = Vec::new();
    // dispersao entre aberturas por finalista: (patamares, min, max) do p50 por abertura (mediana dos 3 passos)
    let mut disp: Vec<(usize, i64, i64)> = Vec::new();
    for cand in fin.iter() {
        let bloco_us = cand.nmf as f64 * MF_US;
        let op = cand.op.unwrap_or(0.0);
        let mut todos: Vec<i64> = Vec::new();
        let mut p50s: Vec<i64> = Vec::new();
        let mut motivo = String::new();
        let mut feitas = 0;
        let mut p50_ab: Vec<i64> = Vec::new();
        for ab in 1..=N_ABERT {
            if duracao_medida(&c, 3, seg3) > c.resta_ms() {
                motivo = format!("tempo acabou na abertura {ab}");
                break;
            }
            let ps = medir(&mut c, &format!("confirma {} abertura {ab}", cand.nome()), cand, cand.guarda, &[op, op, op], seg3, 3, false);
            feitas += 1;
            for p in &ps {
                let r = p.reprova(bloco_us, 0);
                if !r.is_empty() && motivo.is_empty() {
                    motivo = format!("abertura {ab}, carga {op:.2}: {r}");
                }
                todos.extend_from_slice(&p.cadeia);
                p50s.push(p.p50);
            }
            let mut v: Vec<i64> = ps.iter().map(|p| p.p50).collect();
            v.sort();
            if !v.is_empty() {
                p50_ab.push(v[v.len() / 2]);
            }
            if ps.len() == 3 && ps[2].p50 > ps[0].p50 + PATAMAR_US + TOL_US && motivo.is_empty() {
                motivo = format!("fila/latencia crescendo na abertura {ab}: p50 {} -> {} us", ps[0].p50, ps[2].p50);
            }
            if ps.len() == 3 && ps[2].acum_max > ps[0].acum_max + bloco_us as i64 && motivo.is_empty() {
                motivo = format!("acumulo crescendo na abertura {ab}: {} -> {} us", ps[0].acum_max, ps[2].acum_max);
            }
        }
        if motivo.is_empty() && feitas < N_ABERT {
            motivo = format!("{feitas} aberturas (< {N_ABERT})");
        }
        // dispersao ENTRE aberturas: medida, nao elimina aqui (decisao do usuario 2026-12-05)
        let d = patamares(&p50_ab);
        let dl = format!("{}: p50 por abertura {:?} us; dispersao entre aberturas {:.1} microquadros ({} patamares, {}..{} us) => sensivel a abertura: {}",
            cand.nome(), p50_ab, (d.2 - d.1) as f64 / MF_US, d.0, d.1, d.2, if d.0 > 1 { "sim" } else { "nao" });
        c.nota(&dl);
        c.resumo.push_str(&dl);
        c.resumo.push('\n');
        disp.push(d);
        let p99 = if todos.len() >= N_P99 { pct(&todos, 0.99) } else { None };
        if motivo.is_empty() && p99.is_none() {
            motivo = format!("N insuficiente para o p99: {} cliques (< {N_P99})", todos.len());
        }
        if motivo.is_empty() && lim > 0 && p99.unwrap_or(i64::MAX) > lim + TOL_US {
            motivo = format!("p99 {} us acima do limite {lim} us", p99.unwrap_or(0));
        }
        if c.exercita && !motivo.is_empty() {
            c.nota(&format!("EXERCITA: {} sairia por: {motivo}", cand.nome()));
            motivo.clear();
        }
        c.nota(&format!("{}: carga de operacao {op:.2} us/mf; {} cliques; p99 agrupado (exploratorio) {}; p50 por passo {:?} => {}", cand.nome(), todos.len(), p99.map_or(String::from("N/A"), |v| format!("{v} us")), p50s, if motivo.is_empty() { String::from("passou nas 3 aberturas") } else { format!("sai: {motivo}") }));
        res.push((cand.clone(), p99, todos.len(), motivo, pct(&todos, 0.5)));
    }
    c.traco = false;
    // eliminacao RELATIVA pela dispersao: se algum finalista que passou tem 1 patamar so, os que passaram com mais de 1 saem
    let algum_estavel = res.iter().zip(disp.iter()).any(|(r, d)| r.3.is_empty() && d.0 <= 1);
    if algum_estavel && !c.exercita {
        for (r, d) in res.iter_mut().zip(disp.iter()) {
            if r.3.is_empty() && d.0 > 1 {
                r.3 = format!("sensivel a abertura ({} patamares) e outro finalista desta rodada tem 1 so", d.0);
                c.nota(&format!("{}: sai: {}", r.0.nome(), r.3));
            }
        }
    }
    let disp_de = |k: &Cand| fin.iter().position(|f| f.nome() == k.nome()).map(|i| disp[i]).unwrap_or((99, 0, 0));
    let mut bons: Vec<&(Cand, Option<i64>, usize, String, Option<i64>)> = res.iter().filter(|r| r.3.is_empty()).collect();
    if bons.is_empty() {
        c.n_med_max = c.n_med + 2;
        let (vt, _) = validacao(&mut c, fin.first(), None, false);
        c.nota(&vt);
        c.resumo.push_str(&vt);
        c.resumo.push('\n');
        fim(&mut c, None, "nao decidido: nenhum finalista passou na confirmacao", mudou_taxa, hz0);
        return;
    }
    // escolha (decisao do usuario 2026-12-05 20:25: entre as integras e recuperaveis vence a MENOR LATENCIA; folga e USB so
    // desempatam): menor p99 agrupado da cadeia na carga de operacao, depois menor p50 agrupado; desempate: menor dispersao entre
    // aberturas (variacao de latencia), maior distancia a agregacao, maior distancia a recuperacao, menor guarda, menor N, S2
    // latencia comparada em PATAMARES (multiplos de 125 us, arredondado): 1874 e 1875 us sao o mesmo patamar e empatam (no #0201
    // a 48 kHz S2 e S1 ficaram a 1 us; um desempate por us seria ruido). Sem valor = pior que qualquer patamar.
    let pat = |v: Option<i64>| v.map_or(i64::MAX, |x| (x + PATAMAR_US / 2).div_euclid(PATAMAR_US));
    let d_ag = |k: &Cand| k.agreg().bom.zip(k.op).map(|(b, o)| b - o).unwrap_or(-1.0);
    let d_rec = |k: &Cand| if k.recupera == Some(true) { k.sobrecarga.zip(k.op).map(|(s, o)| s - o).unwrap_or(-1.0) } else { -1.0 };
    bons.sort_by(|a, b| {
        pat(a.1).cmp(&pat(b.1))
            .then(pat(a.4).cmp(&pat(b.4)))
            .then({ let (x, y) = (disp_de(&a.0), disp_de(&b.0)); (x.2 - x.1).cmp(&(y.2 - y.1)) })
            .then(d_ag(&b.0).partial_cmp(&d_ag(&a.0)).unwrap_or(core::cmp::Ordering::Equal))
            .then(d_rec(&b.0).partial_cmp(&d_rec(&a.0)).unwrap_or(core::cmp::Ordering::Equal))
            .then(a.0.guarda.cmp(&b.0.guarda))
            .then(a.0.nmf.cmp(&b.0.nmf))
            .then(((a.0.modo == Modo::S1) as u8).cmp(&((b.0.modo == Modo::S1) as u8)))
    });
    let e = bons[0];
    let k = &e.0;
    let op = k.op.unwrap_or(0.0);
    let empate = bons.len() > 1 && pat(bons[1].1) == pat(e.1);
    let empate_p50 = empate && pat(bons[1].4) == pat(e.4);
    // fronteiras nao medidas rebaixam a confianca (nada de "nao medida = OK")
    let mut faltam: Vec<&str> = (0..4).filter(|&i| !k.fr[i].medida).map(|i| FR_NOMES[i]).collect();
    if k.recupera.is_none() || k.recup_txt.contains("fila nao medida") {
        faltam.push("recuperabilidade");
    }
    let dist = |f: &Fr| f.bom.map_or(String::from("N/A"), |b| format!("{:.2}", b - op));
    let distancias = format!(
        "## distancias do ponto escolhido ({}, guarda {} us, carga de operacao {op:.2} us/mf)\n{}\n  fronteira de recuperabilidade: {}",
        k.nome(), k.guarda.unwrap_or(0),
        (0..4).map(|i| format!("  fronteira de {}: {}", FR_NOMES[i], fr_txt(&k.fr[i], Some(op)))).collect::<Vec<_>>().join("\n"),
        match (k.recupera, k.sobrecarga) {
            (Some(true), Some(s)) => format!("recupera depois de {s:.2} us/mf: distancia do ponto >= {:+.2} us/mf (limite inferior: uma so sobrecarga testada)", s - op),
            (Some(false), _) => String::from("NAO recupera"),
            _ => format!("NAO MEDIDA ({})", k.recup_txt),
        }
    );
    c.nota(&distancias);
    c.resumo.push_str(&distancias);
    c.resumo.push('\n');
    let k_val = k.clone();
    let banda = { let d = disp_de(&k_val); Some((d.1, d.2, e.1)) };
    c.n_med_max = c.n_med + 4;
    let (vt, vcfg) = validacao(&mut c, Some(&k_val), banda, true);
    c.nota(&vt);
    c.resumo.push_str(&vt);
    c.resumo.push('\n');
    let conf_cfg = if c.simula || c.rapido { String::from("teste (simula/rapido: nao aplicavel)") } else if faltam.is_empty() { String::from("media") } else { format!("baixa (nao medida: {})", faltam.join(", ")) };
    let cfg = format!(
        "# sugestao do autoconf ({dir}); aplicar: autoconf aplica {dir}\nrate={}\nblock={}\nmodo={}\nguarda={}\ncarga_operacao_us_mf={:.2}\nfonte_carga_operacao={}\nenvelope_us_mf={:.2}\n\
         distancia_latencia_us_mf={}\ndistancia_previsibilidade_us_mf={}\ndistancia_agregacao_us_mf={}\ndistancia_integridade_us_mf={}\nrecupera_apos_us_mf={}\nsobrecarga_us_mf={}\n\
         p99_cadeia_us={}\ncliques={}\nconfianca={}\nconfianca_integridade={}\nsensivel_abertura={}\ndispersao_aberturas_mf={:.1}\n{}",
        c.hz, k.nmf * c.fpm() as usize, if k.modo == Modo::S1 { "s1" } else { "s2" }, k.guarda.unwrap_or(0), op, k.op_base, k.integ().bom.unwrap_or(0.0),
        dist(&k.fr[0]), dist(&k.fr[1]), dist(&k.fr[2]), dist(&k.fr[3]),
        if k.recupera == Some(true) { k.sobrecarga.map_or(String::from("N/A"), |s| format!("{s:.2}")) } else { String::from("N/A") },
        k.sobrecarga.map_or(String::from("N/A"), |s| format!("{s:.2}")),
        e.1.unwrap_or(0), e.2, conf_cfg, conf_integ(), if disp_de(k).0 > 1 { "sim" } else { "nao" }, (disp_de(k).2 - disp_de(k).1) as f64 / MF_US, vcfg
    );
    let txt = format!("sugerido: {} com guarda {} us; carga de operacao {op:.2} us/mf ({:.0}% do microquadro, fronteira de {} - margem {:.2}); p99 agrupado da cadeia {} us (exploratorio) com {} cliques em {N_ABERT} aberturas a {} Hz; sensivel a abertura: {} ({} patamares){}",
        k.nome(), k.guarda.unwrap_or(0), 100.0 * op / MF_US, k.op_base, k.margem, e.1.unwrap_or(0), e.2, c.hz,
        if disp_de(k).0 > 1 { "sim" } else { "nao" }, disp_de(k).0,
        if empate_p50 { " (empate no patamar do p99 e do p50 com o 2o: decidido pelo desempate dispersao entre aberturas > agregacao > recuperacao > guarda > N > S2)" } else if empate { " (empate no patamar do p99 com o 2o: decidido pelo patamar do p50 agrupado)" } else { "" });
    let _ = faltam;
    fim(&mut c, Some(cfg), &txt, mudou_taxa, hz0);
}

/// Validacao em camadas (usuario 2026-12-05 15:24, via gestora). Cada camada sai OK / FALHA / nao medido:
///   1 controles: com o candidato escolhido (ou o 1o finalista), 124 us/mf tem de dar INVALIDO, a carga 0 logo depois INTEGRA, e o
///     S1 N=4mf tem de ser RECUSADO pela recuperabilidade: o metodo precisa recusar o sabidamente ruim;
///   2 outro boot: a mesma busca (mesma taxa) num boot anterior, em /dados/autoconfig/escolhas.txt, escolheu o mesmo (modo, N, guarda)
///     ou esta diz "nao decidido";
///   3 dado independente: 2 aberturas reservadas (3 passos cada, na carga de operacao, com traco), medidas DEPOIS da escolha, ficam na
///     faixa da confirmacao (p50 entre o menor e o maior p50 por abertura +- meio patamar, p99 ate o da confirmacao + 1 patamar) e integras;
///   4 contadores por pacote do Core (confianca da integridade alta); 5 soak longo com a escolha (proxima etapa).
fn validacao(c: &mut Ctx, k: Option<&Cand>, banda: Option<(i64, i64, Option<i64>)>, decidido: bool) -> (String, String) {
    let seg = if c.rapido { 3 } else { 30 };
    let sn = |v: Option<bool>| match v { Some(true) => "sim", Some(false) => "NAO", None => "N/A" };
    let ver = |v: &[Option<bool>]| if v.iter().any(|x| *x == Some(false)) { "FALHA" } else if v.iter().any(|x| x.is_none()) { "nao medido (parcial)" } else { "OK" };
    let mut linhas: Vec<String> = Vec::new();
    let mut cfg: Vec<String> = Vec::new();
    // camada 1
    let mut base = k.cloned().unwrap_or_else(|| Cand::novo(Modo::S2, 1));
    if base.guarda.is_none() {
        base.guarda = Some(0);
    }
    let bloco = base.nmf as f64 * MF_US;
    let ps = medir(c, "validacao 1: controles 124 e 0", &base, base.guarda, &[124.0, 0.0], seg, 2, false);
    let inval = ps.first().map(|p| !p.reprova_integ(bloco).is_empty());
    let ok0 = ps.get(1).map(|p| p.reprova_integ(bloco).is_empty());
    let mut n4 = Cand::novo(Modo::S1, 4);
    n4.guarda = base.guarda;
    let (r4, t4, _) = recup_rampa(c, "validacao 1: controle S1 N=4mf", &n4, None, &RAMPA_CONTROLE, seg, false);
    let rec4 = r4.map(|x| !x);
    let v1 = ver(&[inval, ok0, rec4]);
    linhas.push(format!("camada 1 (controles, com {} guarda {} us): {v1}: 124 us/mf invalido {}; carga 0 integra depois {}; S1 N=4mf recusado pela recuperabilidade {} ({})",
        base.nome(), base.guarda.unwrap_or(0), sn(inval), sn(ok0), sn(rec4), t4.lines().next().unwrap_or("")));
    cfg.push(format!("validacao_1={v1}"));
    // camada 2
    let v2 = if c.simula || c.rapido {
        String::from("nao medido (simula/rapido nao entra no historico)")
    } else {
        let boot = ulib::clock::now().saturating_sub(ulib::uptime_ms() / 1000);
        let hist = "/dados/autoconfig/escolhas.txt";
        let _ = ulib::fs::mkdir("/dados/autoconfig");
        let antes = le(hist);
        let minha = match k { Some(x) if decidido => format!("{}/{}", x.chave(), x.guarda.unwrap_or(0)), _ => String::from("nao_decidido") };
        let ant = antes.lines().rev().find_map(|l| {
            let b: u64 = l.split("boot=").nth(1)?.split(' ').next()?.parse().ok()?;
            let t: u32 = l.split("taxa=").nth(1)?.split(' ').next()?.parse().ok()?;
            let e = l.split("escolha=").nth(1)?.split(' ').next()?.to_string();
            (t == c.hz && b.abs_diff(boot) > 120).then_some((b, e))
        });
        let mut novo = antes.clone();
        novo.push_str(&format!("boot={boot} taxa={} escolha={minha} pasta={}\n", c.hz, c.dir));
        let _ = grava(hist, &novo);
        match ant {
            None => String::from("nao medido (nenhuma busca desta taxa em outro boot ainda; esta ficou registrada)"),
            Some((_, e)) if minha == "nao_decidido" => format!("OK (esta diz nao decidido; o boot anterior escolheu {e})"),
            Some((_, e)) if e == minha => format!("OK (mesma escolha do boot anterior: {e})"),
            Some((_, e)) => format!("FALHA (boot anterior {e}, este {minha})"),
        }
    };
    linhas.push(format!("camada 2 (outro boot): {v2}"));
    cfg.push(format!("validacao_2={}", v2.split(' ').next().unwrap_or("")));
    // camada 3
    let v3 = match (k, banda) {
        (Some(x), Some((mn, mx, p99c))) if decidido => {
            let op = x.op.unwrap_or(0.0);
            let bl = x.nmf as f64 * MF_US;
            c.traco = true;
            let mut ps = Vec::new();
            for ab in 1..=2 {
                ps.extend(medir(c, &format!("validacao 3: abertura reservada {ab}"), x, x.guarda, &[op, op, op], seg, 3, false));
            }
            c.traco = false;
            let meio = PATAMAR_US / 2 + TOL_US;
            let integ = ps.len() == 6 && ps.iter().all(|p| p.reprova_integ(bl).is_empty());
            let p50s: Vec<i64> = ps.iter().map(|p| p.p50).collect();
            let faixa = !p50s.is_empty() && p50s.iter().all(|&v| v >= mn - meio && v <= mx + meio);
            let todos: Vec<i64> = ps.iter().flat_map(|p| p.cadeia.iter().copied()).collect();
            let p99 = pct(&todos, 0.99);
            let p99ok = match (p99, p99c) { (Some(a), Some(b)) => Some(a <= b + PATAMAR_US + TOL_US), _ => None };
            let v = ver(&[Some(ps.len() == 6), Some(integ), Some(faixa), p99ok]);
            format!("{v}: {} passos de 6; integros {}; p50 {:?} us na faixa {}..{} us +-{meio}: {}; p99 {} us (confirmacao {}): {}",
                ps.len(), sn(Some(integ)), p50s, mn, mx, sn(Some(faixa)), p99.map_or(String::from("N/A"), |v| v.to_string()),
                p99c.map_or(String::from("N/A"), |v| v.to_string()), sn(p99ok))
        }
        _ => String::from("nao medido (nada escolhido)"),
    };
    linhas.push(format!("camada 3 (dado independente: aberturas reservadas): {v3}"));
    cfg.push(format!("validacao_3={}", v3.split(':').next().unwrap_or("").split(' ').next().unwrap_or("")));
    let ci = conf_integ();
    let v4 = if ci.starts_with("alta") {
        format!("OK ({ci})")
    } else if ci.contains("faltando so informativo") {
        format!("parcial ({ci})")
    } else {
        format!("nao medido ({ci})")
    };
    linhas.push(format!("camada 4 (contadores do Core): {v4}"));
    cfg.push(format!("validacao_4={}", v4.split(' ').next().unwrap_or("")));
    linhas.push(String::from("camada 5 (soak longo com a escolha): nao medido (proxima etapa)"));
    cfg.push(String::from("validacao_5=nao"));
    (format!("## validacao em camadas\n{}", linhas.join("\n")), cfg.join("\n") + "\n")
}

/// Confianca do criterio de INTEGRIDADE: alta so se TODOS os passos de dados lidos trouxeram os contadores por pacote do kernel
/// (perda/erro de pacote visto no barramento, nao inferido); media se algum veio sem (integridade so pelo rig: cliques, sequencia,
/// bit a bit, filas).
fn conf_integ() -> String {
    let (com, sem) = (PK_COM.load(Ordering::Relaxed), PK_SEM.load(Ordering::Relaxed));
    if com > 0 && sem == 0 {
        // nao sobe a "alta" enquanto o faltando for so informativo (gestora 2026-12-05 15:34)
        format!("media (contadores de erro IN/OUT do kernel em {com} passos; integridade: faltando so informativo (H1 sustentada no #0200: faltando 0 em 26/26 pelo MFINDEX; hipotese, nao confirmacao))")
    } else if com == 0 {
        format!("media (sem contadores por pacote: kernel sem a op 22; {sem} passos so pela integridade do rig)")
    } else {
        format!("media (contadores em {com} passos, faltaram em {sem})")
    }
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
    let conf_cfg = cfg.as_deref().and_then(|s| s.lines().find_map(|l| l.strip_prefix("confianca="))).unwrap_or("").to_string();
    let conf = if cfg.is_none() {
        String::from("nenhuma (nao decidido)")
    } else if conf_cfg == "media" {
        String::from("media (teto sem o Core: sem contadores de pacote IN/OUT a integridade so cobre a saida da cadeia; sem o instante real do OUT no barramento; sem verificacao em outro boot)")
    } else {
        conf_cfg
    };
    let diverge = !(c.planejados == c.executados && c.executados == c.colhidos && c.series_prev == c.series_col);
    let matriz = format!(
        "medidas (chamadas do rig) {}; passos de dados planejados {} executados {} colhidos {} (com linha varre_ac e cliques brutos); series da fila previstas {} colhidas {}{}",
        c.n_med, c.planejados, c.executados, c.colhidos, c.series_prev, c.series_col, if diverge { " => DIVERGE" } else { "" }
    );
    let veredito = if diverge && cfg.is_some() { "nao decidido: a matriz divergiu (planejado x executado x colhido)" } else { veredito };
    let cfg = if diverge { None } else { cfg };
    c.nota(&format!(
        "## resultado\n{veredito}\nconfianca: {conf}\nmatriz: {matriz}\nduracao: {} s\nconfianca da integridade: {}\nnao medido: instante real do OUT no barramento (Core fase 2); duplicacao x insercao (entrada analogica); verificacao em outro boot\n\
         nada foi aplicado: para aplicar, `autoconf aplica {}` (so com confianca media; grava /state/audio.cfg e guarda a anterior em /state/audio_ultima_boa.cfg). Os apps ainda nao leem /state/audio.cfg.",
        conf_integ(), (ulib::uptime_ms() - c.t0) / 1000, c.dir
    ));
    let _ = grava(&format!("{}/relatorio.txt", c.dir), &c.log);
    let _ = grava(&format!("{}/matriz.txt", c.dir), &format!("{matriz}\n"));
    let _ = grava(&format!("{}/resumo.txt", c.dir), &format!("{veredito}\ntaxa: {} Hz\nconfianca: {conf}\nconfianca da integridade: {}\nmatriz: {matriz}\n{}", c.hz, conf_integ(), c.resumo));
    if let Some(cf) = cfg {
        let _ = grava(&format!("{}/sugestao.cfg", c.dir), &cf);
    }
    ulib::logln!("RESULTADO autoconf: {veredito}");
    // `historico=<pasta>`: copia o resumo desta rodada para <pasta>/real_<taxa>_p<NNNN> (nada sobrescreve rodada anterior)
    if let Some(h) = ulib::args().split(' ').find_map(|t| t.strip_prefix("historico=").map(String::from)) {
        let alvo = copia_historico(&c.dir, &h, &format!("real_{}_", c.hz), &["resumo.txt", "relatorio.txt", "matriz.txt", "cenarios.csv", "patamares.txt", "sugestao.cfg"]);
        ulib::passo(&format!("autoconf: historico em {alvo}"));
    }
    ulib::passo(&format!("autoconf: {}", &veredito[..veredito.len().min(150)]));
}

/// `autoconf aplica <pasta>`: grava a sugestao em /state/audio.cfg, guardando a anterior. So aplica confianca "media".
fn aplica(dir: &str) {
    let s = le(&format!("{dir}/sugestao.cfg"));
    if s.is_empty() {
        ulib::logln!("autoconf aplica: {dir}/sugestao.cfg nao existe (nao decidido?): nada aplicado");
        return;
    }
    if !s.contains("confianca=media") {
        ulib::logln!("autoconf aplica: a sugestao nao tem confianca 'media' (teste ou baixa): nada aplicado");
        return;
    }
    let _ = ulib::fs::mkdir("/state");
    let ant = le("/state/audio.cfg");
    if !ant.is_empty() {
        let _ = grava("/state/audio_ultima_boa.cfg", &ant);
    }
    if grava("/state/audio.cfg", &s) {
        ulib::logln!("autoconf aplica: /state/audio.cfg gravado (anterior em /state/audio_ultima_boa.cfg)");
    } else {
        ulib::logln!("autoconf aplica: falhou ao gravar /state/audio.cfg");
    }
}
