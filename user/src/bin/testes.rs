//! `testes [autorun]`: o executor do plano de testes (substitui /testes.sh + /testes/um.sh + `eachline`; docs/TESTES.md).
//!
//! Plano: /testes/lista.txt (SEM o limite de 1023 bytes do `eachline`; ate 64 KiB), uma sessao por linha: `sessao [limite=SEG] [args]`;
//! `#` e linhas vazias sao ignoradas. Cada sessao roda num `sh script LIMITE /testes/<sessao>/teste.sh /dados/testes/<sessao> args` (um
//! shell novo por sessao: tabela de variaveis e pilha zeradas) e o app tambem corta o shell se ele passar do limite + margem.
//! Arquivos por sessao iguais aos de antes (o testes-colher e o Lab nao mudam): resultado.txt, parcial.txt, quando.txt, dmesg.txt,
//! <sessao>.ant; e /dados/testes/resumo.txt. LOG: /dados/testes/autorun.log (mesmo arquivo e formato do /init.sh: uma linha por
//! evento com a data e a hora; o /init.sh abre um por boot, o anterior em autorun.log.ant), gravado a cada evento.
//! `testes autorun` (chamado pelo /init.sh): decide se roda (pacote, marcador, /dados/sem_autorun), contagem de 5 s e marcador
//! /dados/testes/autorun.txt SO com o plano inteiro rodado (sem PARCIAL). `testes` sem argumento: roda o plano, sem marcador.
//! Codigo de saida: 0 = rodou (qualquer veredito) ou decidiu nao rodar; 2 = ERRO DE EXECUCAO do app (plano ilegivel/grande demais, sh nao iniciou):
//! o /init.sh cai na ponte `source /testes.sh` e registra no log. `testes autorun simula_erro` sai com 2 (prova do fallback).
//! Tela minima: `n/N sessao` e a linha final `RESULTADO plano ...`; o detalhe fica no log e nos arquivos.
#![no_std]
#![no_main]

use core::fmt::Write;
use ulib::{clock, fs, println};

macro_rules! tp {
    ($($a:tt)*) => {
        println!("{} {}", hms().s(), format_args!($($a)*))
    };
}

ulib::entry!(main);

const PLANO_MAX: usize = 64 * 1024;
const LOG_MAX: usize = 56 * 1024; // fs::write grava ate 60 KiB por chamada
const LIMITE_PADRAO: u64 = 60;
const LIMITE_TETO: u64 = 86_400; // igual ao teto do tplano do sh
const MARGEM_S: u64 = 30; // o sh corta no limite; o app so mata o sh se ele nao cortar ate limite + margem

static mut PLANO: [u8; PLANO_MAX] = [0; PLANO_MAX];
static mut LOG: [u8; LOG_MAX] = [0; LOG_MAX];
static mut LOG_N: usize = 0;
static mut LOG_CHEIO: bool = false;
static mut ERRO_EXEC: bool = false;
static mut TMP: [u8; 4096] = [0; 4096];
static mut RES: [u8; 8192] = [0; 8192];
static mut ARR: [u8; 8192] = [0; 8192];
static mut RSM: [u8; 12 * 1024] = [0; 12 * 1024];

const LOG_ARQ: &str = "/dados/testes/autorun.log";

// ---- arquivo das sessoes de pacotes anteriores (gestora 2026-12-07 10:39: a colheita copiava 339 MB de pacotes antigos)
/// Pasta do arquivo: FORA de /dados/testes (o testes-colher so copia \testes); nada e apagado, tudo continua no cartao.
const ARQ_DIR: &str = "/dados/testes_arq";
/// O que fica sempre em /dados/testes: log e marcador do autorun e o que o /init.sh DESTE boot ja gravou antes de chamar o app.
const FICA: [&str; 8] = ["autorun.log", "autorun.log.ant", "autorun.txt", "autorun_env.txt", "dmesg_boot.txt", "autorun_sh_estado.bin", "diario.log", "diario.cur"];
const ARQ_PROF: usize = 6; // profundidade maxima de pastas na copia de reserva
static mut LST: [[u8; 16384]; ARQ_PROF + 1] = [[0; 16384]; ARQ_PROF + 1];
static mut ARQ_LOGS: usize = 0;

/// Escritor de texto em fatia fixa (buffers estaticos grandes: a pilha do app tem so 64 KiB).
struct SBuf<'a> {
    b: &'a mut [u8],
    n: usize,
}

impl Write for SBuf<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let k = s.len().min(self.b.len() - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
        Ok(())
    }
}

/// Escritor de texto em buffer fixo (sem alocacao).
struct Buf<const N: usize> {
    b: [u8; N],
    n: usize,
}

impl<const N: usize> Buf<N> {
    fn new() -> Self {
        Buf { b: [0; N], n: 0 }
    }
    fn s(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
}

impl<const N: usize> Write for Buf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let k = s.len().min(N - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
        Ok(())
    }
}

macro_rules! fmt {
    ($n:literal, $($a:tt)*) => {{
        let mut b = Buf::<$n>::new();
        let _ = write!(b, $($a)*);
        b
    }};
}

/// Prefixo de tela (pedido do usuario 2026-12-05): uptime `hh:mm:ss` em toda linha, para ver quanto tempo ficou parado.
fn hms() -> Buf<10> {
    let t = ulib::uptime_ms() / 1000;
    fmt!(10, "{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
}

fn agora() -> Buf<24> {
    let (y, mo, d, h, mi, s) = clock::civil(clock::now());
    fmt!(24, "{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

/// Carrega o log que o /init.sh ja abriu (se houver) para acrescentar sem perder as linhas dele.
fn log_inicia() {
    let buf = unsafe { &mut *(&raw mut LOG) };
    let n = ulib::read_file(LOG_ARQ, &mut buf[..LOG_MAX - 2048]).unwrap_or(0);
    unsafe { LOG_N = n };
}

/// Acrescenta uma linha `AAAA-MM-DD HH:MM:SS testes: texto` e regrava o arquivo inteiro (nao ha append no fs): o log
/// existe no cartao depois de cada evento, mesmo se o teste seguinte travar o sistema.
fn log(msg: &str) {
    let buf = unsafe { &mut *(&raw mut LOG) };
    let n = unsafe { LOG_N };
    let linha = fmt!(640, "{} testes: {}\n", agora().s(), msg);
    if n + linha.n > LOG_MAX - 128 {
        if unsafe { !LOG_CHEIO } {
            unsafe { LOG_CHEIO = true };
            let aviso = "LOG CHEIO (56 KiB): eventos seguintes nao gravados\n";
            if n + aviso.len() <= LOG_MAX {
                buf[n..n + aviso.len()].copy_from_slice(aviso.as_bytes());
                unsafe { LOG_N = n + aviso.len() };
                fs::write(LOG_ARQ, &buf[..n + aviso.len()]);
            }
        }
        return;
    }
    buf[n..n + linha.n].copy_from_slice(&linha.b[..linha.n]);
    unsafe { LOG_N = n + linha.n };
    if !fs::write(LOG_ARQ, &buf[..n + linha.n]) {
        tp!("ERRO testes: nao gravei {LOG_ARQ}");
    }
}

fn le(path: &str) -> Option<&'static str> {
    let b = unsafe { &mut *(&raw mut RES) };
    let n = ulib::read_file(path, b)?;
    core::str::from_utf8(&b[..n]).ok()
}

fn primeira_linha(t: &str) -> &str {
    t.lines().next().unwrap_or("")
}

/// Chave sem espacos: junta as palavras (o /init.sh faz o mesmo para comparar com o marcador).
fn sem_espacos(t: &str) -> Buf<256> {
    let mut b = Buf::<256>::new();
    for w in t.split_whitespace() {
        let _ = b.write_str(w);
    }
    b
}

/// Apaga arquivo ou pasta (recursivo, ate 4 niveis).
fn remove_tudo(path: &str, nivel: usize) {
    if nivel >= 4 {
        return;
    }
    if let Some((_, true)) = fs::stat(path) {
        let arr = unsafe { &mut *(&raw mut ARR) };
        let n = match ulib::readdir(path, arr) {
            Some(t) => t.len(),
            None => 0,
        };
        let mut copia = [0u8; 2048];
        let n = n.min(copia.len());
        copia[..n].copy_from_slice(&arr[..n]);
        for nome in core::str::from_utf8(&copia[..n]).unwrap_or("").lines() {
            let nome = nome.trim_end_matches('/');
            if nome.is_empty() {
                continue;
            }
            let filho = fmt!(256, "{}/{}", path, nome);
            remove_tudo(filho.s(), nivel + 1);
        }
    }
    fs::remove(path);
}

struct Linha<'a> {
    sessao: &'a str,
    limite: u64,
    /// texto do limite= como veio no plano, se foi ajustado ou invalido (nunca corta em silencio: vai ao log)
    ajuste: Buf<64>,
    resto: Buf<256>,
}

fn parse_linha(l: &str) -> Option<Linha<'_>> {
    let l = l.trim();
    if l.is_empty() || l.starts_with('#') {
        return None;
    }
    let mut it = l.split_whitespace();
    let sessao = it.next()?;
    let mut limite = LIMITE_PADRAO;
    let mut resto = Buf::<256>::new();
    let mut ajuste = Buf::<64>::new();
    for t in it {
        if let Some(v) = t.strip_prefix("limite=") {
            match v.parse::<u64>() {
                Ok(n) => {
                    limite = n.clamp(1, LIMITE_TETO);
                    if limite != n {
                        let _ = write!(ajuste, "limite={} ajustado para {} s (faixa 1..{})", v, limite, LIMITE_TETO);
                    }
                }
                Err(_) => {
                    let _ = write!(ajuste, "limite={} invalido: vale o padrao {} s", v, LIMITE_PADRAO);
                }
            }
            continue;
        }
        if resto.n > 0 {
            let _ = resto.write_str(" ");
        }
        let _ = resto.write_str(t);
    }
    Some(Linha { sessao, limite, ajuste, resto })
}

fn nome_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 48 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

#[derive(Clone, Copy, PartialEq)]
enum Veredito {
    Ok,
    Parcial,
    Falha,
}

fn pacote() -> Buf<96> {
    let mut b = Buf::<96>::new();
    let _ = b.write_str(le("/pacote.txt").map(primeira_linha).unwrap_or("sem_pacote"));
    b
}

/// Numero do pacote numa linha "pacote #0218 ..." (o que vem depois do 1o '#', so letras/digitos, em minusculas).
fn numero_pacote(t: &str) -> Buf<24> {
    let mut b = Buf::<24>::new();
    if let Some(i) = t.find('#') {
        for c in t[i + 1..].chars().take_while(|c| c.is_ascii_alphanumeric()).take(20) {
            let _ = b.write_char(c.to_ascii_lowercase());
        }
    }
    b
}

/// Move `src` para `dst`: rename (mesmo volume, sem copiar); se falhar, copia com verificacao do tamanho e so entao apaga a
/// origem (pastas: arquivo por arquivo, ate ARQ_PROF niveis). Devolve (movido, por_copia).
fn move_item(src: &str, dst: &str, pasta: bool, prof: usize) -> (bool, bool) {
    if fs::rename(src, dst) {
        return (true, false);
    }
    if !pasta {
        let ok = fs::copy(src, dst) && matches!((fs::stat64(src), fs::stat64(dst)), (Some((a, _)), Some((b, _))) if a == b);
        if ok {
            return (fs::remove(src), true);
        }
        let _ = fs::remove(dst); // copia incompleta: a origem fica intacta
        arq_log(fmt!(600, "arquivo: FALHOU copiar {src} (ficou em /dados/testes)").s());
        return (false, true);
    }
    if prof >= ARQ_PROF {
        arq_log(fmt!(600, "arquivo: FALHOU {src}: pastas fundas demais (ficou em /dados/testes)").s());
        return (false, true);
    }
    if fs::stat(dst).is_none() && !fs::mkdir(dst) {
        arq_log(fmt!(600, "arquivo: FALHOU criar {dst} (ficou {src})").s());
        return (false, true);
    }
    let lb = unsafe { &mut (*(&raw mut LST))[prof] };
    let Some(lista) = fs::list(src, lb) else {
        arq_log(fmt!(600, "arquivo: FALHOU listar {src}").s());
        return (false, true);
    };
    let mut tudo = true;
    for l in lista.lines() {
        let nome = l.split('\t').next().unwrap_or("");
        let (nome, dir) = match nome.strip_suffix('/') {
            Some(n) => (n, true),
            None => (nome, false),
        };
        if nome.is_empty() || nome == "." || nome == ".." {
            continue;
        }
        let a = fmt!(512, "{src}/{nome}");
        let b = fmt!(512, "{dst}/{nome}");
        tudo &= move_item(a.s(), b.s(), dir, prof + 1).0;
    }
    (tudo && fs::remove(src), true)
}

fn arq_log(m: &str) {
    // no maximo 20 linhas de falha (o log tem 56 KiB)
    if unsafe { ARQ_LOGS } < 20 {
        unsafe { ARQ_LOGS += 1 };
        log(m);
    }
}

/// Pacote novo no autorun: move tudo o que ficou em /dados/testes de pacotes ANTERIORES (pastas de sessao, .ant, resumo,
/// colheita...) para /dados/testes_arq/p<numero>/ (numero do pacote anterior, lido do colheita.txt). Fica so o que esta em FICA.
/// Se o colheita.txt for do MESMO pacote (rodada repetida por PARCIAL), nao mexe em nada (como antes: cada sessao se sobrepoe).
fn arquiva_anteriores() {
    let atual = numero_pacote(pacote().s());
    let ant = numero_pacote(le("/dados/testes/colheita.txt").unwrap_or(""));
    if ant.n > 0 && ant.s() == atual.s() {
        log(fmt!(200, "arquivo: colheita.txt e do mesmo pacote ({}): nada a arquivar", atual.s()).s());
        return;
    }
    let lb = unsafe { &mut (*(&raw mut LST))[0] };
    let Some(lista) = fs::list("/dados/testes", lb) else {
        log("arquivo: FALHOU listar /dados/testes: nada arquivado");
        return;
    };
    let mover = lista.lines().filter(|l| {
        let n = l.split('\t').next().unwrap_or("").trim_end_matches('/');
        !n.is_empty() && n != "." && n != ".." && !FICA.contains(&n)
    });
    if mover.clone().next().is_none() {
        log("arquivo: /dados/testes so tem o log e o marcador: nada a arquivar");
        return;
    }
    if fs::stat(ARQ_DIR).is_none() {
        fs::mkdir(ARQ_DIR);
    }
    let base = fmt!(40, "p{}", if ant.n > 0 { ant.s() } else { "sem_numero" });
    let mut destino = fmt!(96, "{ARQ_DIR}/{}", base.s());
    let mut k = 2;
    while fs::stat(destino.s()).is_some() && k < 100 {
        destino = fmt!(96, "{ARQ_DIR}/{}_{k}", base.s());
        k += 1;
    }
    if !fs::mkdir(destino.s()) {
        log(fmt!(200, "arquivo: FALHOU criar {}: nada arquivado", destino.s()).s());
        return;
    }
    let t0 = ulib::uptime_ms();
    let (mut ok, mut copia, mut falha) = (0usize, 0usize, 0usize);
    for l in mover {
        let nome = l.split('\t').next().unwrap_or("");
        let (nome, dir) = match nome.strip_suffix('/') {
            Some(n) => (n, true),
            None => (nome, false),
        };
        let a = fmt!(512, "/dados/testes/{nome}");
        let b = fmt!(512, "{}/{nome}", destino.s());
        match move_item(a.s(), b.s(), dir, 1) {
            (true, false) => ok += 1,
            (true, true) => copia += 1,
            _ => falha += 1,
        }
    }
    log(fmt!(400, "arquivo: {} item(ns) do pacote anterior [{}] movidos para {} ({} por rename, {} por copia verificada), {} falha(s) (ficaram em /dados/testes), {} ms",
        ok + copia, if ant.n > 0 { ant.s() } else { "sem numero" }, destino.s(), ok, copia, falha, ulib::uptime_ms() - t0).s());
}

/// Fim do plano: `update retorno /dados/testes` manda os resultados (texto filtrado) ao Worker de retorno, quando o /update.cfg liga
/// `retorno=on` e ha /retorno.key e rede. Nunca atrapalha o plano: sem /bin/update ou com erro/demora (corta em 1000 s) so registra no log.
fn envia_retorno() {
    if fs::stat("/bin/update").is_none() {
        log("retorno: sem /bin/update: nada enviado");
        return;
    }
    let Some(pid) = ulib::spawn("/bin/update", "retorno /dados/testes") else {
        log("retorno: nao iniciou /bin/update");
        return;
    };
    let fim = ulib::uptime_ms() + 1_000_000;
    let rc = loop {
        if let Some(c) = ulib::util::try_wait(pid) {
            break c;
        }
        if ulib::uptime_ms() > fim {
            ulib::kill(pid);
            let _ = ulib::wait(pid);
            break 124;
        }
        ulib::sleep(20);
    };
    log(fmt!(120, "retorno: update retorno terminou (codigo {rc})").s());
}

/// Batimento remoto (docs/UPDATE_VAZAO.md, 13.1): ponto seguro (fim de sessao ou do plano). `update batimento [fim=RESULTADO]` envia ao
/// Worker so o NOVO do diario (/dados/testes/diario.log) em fatias; prazo curto, uma tentativa, qualquer erro so vira linha no log.
/// Desligado sem retorno=on, sem /retorno.key ou com bat=off no /update.cfg (o proprio update decide e sai em silencio).
fn batimento(fim: &str) {
    if fs::stat("/bin/update").is_none() || fs::stat("/retorno.key").is_none() {
        return;
    }
    let args = if fim.is_empty() { fmt!(80, "batimento") } else { fmt!(80, "batimento fim={}", fim) };
    let Some(pid) = ulib::spawn("/bin/update", args.s()) else { return };
    let limite = ulib::uptime_ms() + if fim.is_empty() { 20_000 } else { 60_000 };
    loop {
        if ulib::util::try_wait(pid).is_some() {
            return;
        }
        if ulib::uptime_ms() > limite {
            ulib::kill(pid);
            let _ = ulib::wait(pid);
            log("batimento: passou do prazo, cortado (o teste nao depende disso)");
            return;
        }
        ulib::sleep(20);
    }
}

/// resumo.txt: pacote, hora, plano e uma linha por sessao do plano com resultado (igual ao resumo.sh).
fn resumo(plano: &str, extra: &str) {
    let mut b = SBuf { b: unsafe { &mut *(&raw mut RSM) }, n: 0 };
    let _ = writeln!(b, "pacote: {}", pacote().s());
    let _ = writeln!(b, "atualizado: {}", agora().s());
    let _ = write!(b, "plano:");
    for l in plano.lines().filter(|l| !l.trim().is_empty() && !l.trim().starts_with('#')) {
        let _ = write!(b, " {}", l.trim());
    }
    let _ = writeln!(b);
    let _ = writeln!(b, "log: /dados/testes/autorun.log (decisoes do autorun, cada linha do plano com o codigo de saida)");
    for l in plano.lines() {
        let Some(p) = parse_linha(l) else { continue };
        let r = fmt!(128, "/dados/testes/{}/resultado.txt", p.sessao);
        let q = fmt!(128, "/dados/testes/{}/quando.txt", p.sessao);
        let Some(res) = le(r.s()) else { continue };
        let prim = fmt!(200, "{}", primeira_linha(res));
        let quando = le(q.s()).map(primeira_linha).unwrap_or("");
        let _ = writeln!(b, "{} | {}", prim.s(), quando);
    }
    if !extra.is_empty() {
        let _ = writeln!(b, "{extra}");
    }
    fs::write("/dados/testes/resumo.txt", &b.b[..b.n]);
}

/// Assinatura do progresso de uma sessao: contador de passos do kernel (os filhos o avancam com `ulib::passo`), a listagem da pasta
/// da sessao (nomes e tamanhos) e a de cada SUBPASTA dela (um nivel abaixo). Mudou = houve progresso.
/// #0210/#0212: o autoconf escreve em `<sessao>/real/` (progresso.txt, fNNrMM/) e a pasta de topo nao muda por 20 min; olhando so o
/// topo o vigia avisou "sem progresso" 21 e 44 vezes com o plano avancando (H5 do Lab). Um nivel abaixo pega o progresso.txt do
/// autoconf, as pastas novas de cada degrau e os resultados do rig sim, sem varrer a arvore inteira.
fn progresso_sig(dir: &str) -> u64 {
    let mut h: u64 = 1469598103934665603 ^ ulib::quiet_get() as u64;
    let b = unsafe { &mut *(&raw mut TMP) };
    let Some(t) = fs::list(dir, b) else { return h };
    for c in t.bytes() {
        h = (h ^ c as u64).wrapping_mul(1099511628211);
    }
    // nomes das subpastas ("NOME/<tab>BYTES"), copiados antes de reusar o buffer; ate 16, nome ate 48 bytes
    let mut subs = [[0u8; 48]; 16];
    let mut lens = [0usize; 16];
    let mut k = 0;
    const TAB: char = '\x09';
    for l in t.lines() {
        let nome = l.split(TAB).next().unwrap_or("");
        if let Some(n) = nome.strip_suffix('/') {
            if k < 16 && !n.is_empty() && n.len() <= 48 {
                subs[k][..n.len()].copy_from_slice(n.as_bytes());
                lens[k] = n.len();
                k += 1;
            }
        }
    }
    for i in 0..k {
        let n = core::str::from_utf8(&subs[i][..lens[i]]).unwrap_or("");
        let sub = fmt!(200, "{}/{}", dir, n);
        if let Some(t) = fs::list(sub.s(), b) {
            for c in t.bytes() {
                h = (h ^ c as u64).wrapping_mul(1099511628211);
            }
        }
    }
    h
}

/// Tempo esperado por passo da sessao: linha `#passo_s S` no cabecalho do roteiro (primeiros 2 KB); padrao 30 s, faixa 10..3600.
fn passo_esperado_s(roteiro: &str) -> u64 {
    let mut b = [0u8; 2048];
    let n = ulib::read_file(roteiro, &mut b).unwrap_or(0);
    let t = core::str::from_utf8(&b[..n]).unwrap_or("");
    t.lines().find_map(|l| l.trim().strip_prefix("#passo_s ")?.trim().parse::<u64>().ok()).unwrap_or(30).clamp(10, 3600)
}

/// Roda UMA linha do plano. Devolve o veredito.
fn roda_sessao(p: &Linha, n: usize, total: usize) -> Veredito {
    let s = p.sessao;
    if !nome_ok(s) {
        log(fmt!(200, "linha do plano: nome de sessao invalido [{}]: nao roda", s).s());
        return Veredito::Falha;
    }
    let dir = fmt!(128, "/dados/testes/{}", s);
    let ant = fmt!(128, "/dados/testes/{}.ant", s);
    let roteiro = fmt!(128, "/testes/{}/teste.sh", s);
    ulib::quiet_steps(n as u32 - 1, total as u32);
    tp!("{}/{} {}", n, total, s);
    log(fmt!(400, "{}/{} sessao [{}]: limite {} s, args [{}], roteiro {}, pasta {}", n, total, s, p.limite, p.resto.s(), roteiro.s(), dir.s()).s());
    if p.ajuste.n > 0 {
        log(fmt!(200, "AVISO {}: {}", s, p.ajuste.s()).s());
    }
    remove_tudo(ant.s(), 0);
    if fs::stat(dir.s()).is_some() {
        fs::rename(dir.s(), ant.s());
        remove_tudo(dir.s(), 0);
    }
    fs::mkdir(dir.s());
    let mut motivo = "nao_gravou_resultado";
    let mut rc: i64 = 0;
    let tem_roteiro = fs::stat(roteiro.s()).is_some();
    if !tem_roteiro {
        motivo = "roteiro_ausente";
    } else {
        let args = fmt!(512, "script {} {} {} {}", p.limite, roteiro.s(), dir.s(), p.resto.s());
        match ulib::spawn("/bin/sh", args.s()) {
            None => {
                motivo = "nao_iniciou_sh";
                unsafe { ERRO_EXEC = true };
                rc = -1;
                log("ERRO: spawn do sh falhou");
            }
            Some(pid) => {
                ulib::state::set_foreground(pid);
                let fim = ulib::uptime_ms() + (p.limite + MARGEM_S) * 1000;
                let (mut prox_sig, mut ult_sig, mut ult_prog, mut hb_min, mut hb_aberto) = (0u64, 0u64, ulib::uptime_ms(), 0u64, false);
                // aviso na TELA so depois de 2x o tempo esperado por passo (`#passo_s S` no roteiro; padrao 30 s) e depois uma vez por
                // faixa dobrada (nam 90 s: 3, 6, 12 min...), na mesma linha; o autorun.log segue registrando cada minuto (gestora 10:01)
                let esperado_s = passo_esperado_s(roteiro.s());
                let mut tela_limiar_s = 2 * esperado_s;
                rc = loop {
                    if let Some(c) = ulib::util::try_wait(pid) {
                        break c;
                    }
                    if ulib::uptime_ms() > fim {
                        ulib::kill(pid);
                        let _ = ulib::wait(pid);
                        log(fmt!(160, "{}: o sh nao cortou no limite; app matou o sh (limite {} s + {} s)", s, p.limite, MARGEM_S).s());
                        break 124;
                    }
                    ulib::sleep(20);
                // sem progresso: mesma linha reescrita a cada minuto (retorno de carro, sem rolar a tela) e uma linha no log
                let agora_ms = ulib::uptime_ms();
                if agora_ms >= prox_sig {
                    prox_sig = agora_ms + 1000;
                    let sig = progresso_sig(dir.s());
                    if sig != ult_sig {
                        ult_sig = sig;
                        ult_prog = agora_ms;
                        hb_min = 0;
                        tela_limiar_s = 2 * esperado_s;
                        if hb_aberto {
                            println!();
                            hb_aberto = false;
                        }
                    } else {
                        let min = (agora_ms - ult_prog) / 60_000;
                        let parado_s = (agora_ms - ult_prog) / 1000;
                        if parado_s >= tela_limiar_s {
                            tela_limiar_s *= 2;
                            hb_aberto = true;
                            ulib::print!("\r{} {}: sem progresso ha {} min (esperado ~{} s por passo)          ", hms().s(), s, min.max(1), esperado_s);
                        }
                        if min >= 1 && min > hb_min {
                            hb_min = min;
                            log(fmt!(200, "{}/{} {}: sem progresso ha {} min, uptime {}, passo {} (nada mudou na pasta nem nas subpastas, contador de passos parado)", n, total, s, min, hms().s(), ulib::quiet_get()).s());
                        }
                    }
                }
                };
                ulib::state::set_foreground(0);
                if hb_aberto {
                    println!();
                }
            }
        }
    }
    let cortado = rc == 124;
    if cortado {
        motivo = "cortado_por_tempo";
    }
    let resf = fmt!(160, "{}/resultado.txt", dir.s());
    let parf = fmt!(160, "{}/parcial.txt", dir.s());
    let ok = le(resf.s()).map(|t| t.contains("RESULTADO ")).unwrap_or(false);
    if !ok && fs::stat(resf.s()).is_some() {
        fs::rename(resf.s(), parf.s());
    }
    if !ok {
        let t = fmt!(300, "RESULTADO {} FALHA 0/0\nFALHA roteiro: {} (codigo {}, limite {} s)\n", s, motivo, rc, p.limite);
        fs::write(resf.s(), &t.b[..t.n]);
    } else if cortado {
        let atual = le(resf.s()).unwrap_or("");
        let mut t = SBuf { b: unsafe { &mut *(&raw mut ARR) }, n: 0 };
        let _ = t.write_str(atual);
        if !atual.ends_with('\n') {
            let _ = t.write_str("\n");
        }
        let _ = writeln!(t, "FALHA roteiro: cortado_por_tempo (limite {} s; o resultado acima pode estar incompleto)", p.limite);
        fs::write(resf.s(), &t.b[..t.n]);
    }
    let qf = fmt!(160, "{}/quando.txt", dir.s());
    let q = fmt!(300, "{} | {} | limite {} s{}\n", agora().s(), pacote().s(), p.limite, if cortado { " | CORTADO POR TEMPO" } else { "" });
    fs::write(qf.s(), &q.b[..q.n]);
    let prim = le(resf.s()).map(primeira_linha).unwrap_or("");
    log(fmt!(500, "{}: terminou com codigo {} (124 = cortado por tempo); motivo se faltou resultado: {}; {}", s, rc, motivo, prim).s());
    if fs::stat("/bin/klog").is_some() {
        let a = fmt!(160, "{}/dmesg.txt", dir.s());
        if let Some(pid) = ulib::spawn("/bin/klog", a.s()) {
            let _ = ulib::wait(pid);
        }
    }
    let ok_txt = fmt!(160, "RESULTADO {} OK ", s);
    let parc_txt = fmt!(160, "RESULTADO {} PARCIAL ", s);
    let res = le(resf.s()).unwrap_or("");
    let v = if cortado || !ok {
        Veredito::Falha
    } else if res.contains(ok_txt.s()) {
        Veredito::Ok
    } else if res.contains(parc_txt.s()) {
        Veredito::Parcial
    } else {
        Veredito::Falha
    };
    v
}

fn main() {
    let autorun = ulib::args().split_whitespace().any(|a| a == "autorun");
    if fs::stat("/dados").is_none() {
        tp!("ERRO: /dados nao esta montado (particao DADOS): os testes nao rodam");
        return;
    }
    if fs::stat("/dados/testes").is_none() {
        fs::mkdir("/dados/testes");
    }
    log_inicia();
    log(fmt!(200, "inicio ({}): pacote [{}]", if autorun { "autorun" } else { "manual" }, pacote().s()).s());
    if ulib::args().split_whitespace().any(|a| a == "simula_erro") {
        log("simula_erro: saindo com codigo 2 (erro de execucao simulado, prova do fallback)");
        ulib::exit(2);
    }

    // ---- atualizacao A/B em curso (docs/UPDATE_VAZAO.md, 8): enquanto existir /pendente.txt o `ab-boot` ainda troca os arquivos
    // (o /pacote.txt e o ultimo); ler o pacote agora daria o pacote ANTERIOR. Espera ate 600 s; terminou = reinicia normal (o novo
    // boot roda o autorun com os arquivos novos); estourou = nao roda (codigo 0: sem fallback), o proximo boot decide.
    if autorun && fs::stat("/pendente.txt").is_some() {
        log("autorun: /pendente.txt existe (atualizacao A/B em curso): espero o ab-boot terminar (ate 600 s)");
        tp!("atualizacao em curso: autorun espera o ab-boot (ate 600 s)");
        let t0 = ulib::uptime_ms();
        let mut s = 0u64;
        let mut tecla = false;
        let mut dito = u64::MAX;
        while s < 600 && fs::stat("/pendente.txt").is_some() {
            // qualquer tecla (inclusive Ctrl+C) sai da espera e devolve o shell; a cada 5 s a tela diz que esta esperando
            if s / 5 != dito {
                dito = s / 5;
                tp!("aguardando o ab-boot terminar ({} s de ate 600; qualquer tecla ou Ctrl+C devolve o shell)", s);
            }
            for _ in 0..10 {
                if ulib::try_getchar().is_some() {
                    tecla = true;
                    break;
                }
                ulib::sleep(100);
            }
            if tecla {
                break;
            }
            s = (ulib::uptime_ms() - t0) / 1000;
        }
        if tecla {
            log(fmt!(200, "autorun: espera do ab-boot interrompida por tecla aos {} s: devolvo o shell (o ab-boot segue em segundo plano)", s).s());
            tp!("espera interrompida: shell liberado (o ab-boot segue em segundo plano)");
            return;
        }
        if fs::stat("/pendente.txt").is_some() {
            log("autorun: NAO roda: /pendente.txt continua depois de 600 s (o proximo boot decide)");
            return;
        }
        log(fmt!(200, "autorun: /pendente.txt sumiu em {} s: reinicio normal para rodar com os arquivos novos", s).s());
        ulib::reboot();
    }

    // ---- decisao do autorun (mesmas regras do /init.sh: nunca repete por duvida)
    let chave = {
        let p = le("/pacote.txt").unwrap_or("");
        let l = p.lines().find(|l| l.contains("montado:")).unwrap_or("");
        sem_espacos(l)
    };
    if autorun {
        if fs::stat("/dados/sem_autorun").is_some() {
            tp!("autorun desligado (/dados/sem_autorun); para rodar: testes");
            log("NAO roda: /dados/sem_autorun existe");
            return;
        }
        if chave.n == 0 {
            tp!("ERRO autorun: nao li o pacote (linha montado: do /pacote.txt): nao rodo; para rodar: testes");
            log(fmt!(200, "NAO roda: ERRO lendo a linha montado: do /pacote.txt (pacote [{}])", pacote().s()).s());
            return;
        }
        let marcador = match fs::stat("/dados/testes/autorun.txt") {
            None => fmt!(256, "nenhum"),
            Some(_) => match le("/dados/testes/autorun.txt") {
                Some(t) => {
                    let m = sem_espacos(primeira_linha(t));
                    if m.n == 0 {
                        tp!("ERRO autorun: marcador ilegivel: nao rodo; para rodar: testes");
                        log("NAO roda: ERRO lendo o marcador /dados/testes/autorun.txt (vazio)");
                        return;
                    }
                    fmt!(256, "{}", m.s())
                }
                None => {
                    tp!("ERRO autorun: nao li o marcador: nao rodo; para rodar: testes");
                    log("NAO roda: ERRO lendo o marcador /dados/testes/autorun.txt");
                    return;
                }
            },
        };
        if chave.s() == marcador.s() {
            tp!("testes do pacote ja rodaram; para repetir: testes");
            log(fmt!(300, "NAO roda: o pacote [{}] ja rodou (marcador [{}])", pacote().s(), marcador.s()).s());
            return;
        }
        log(fmt!(400, "pacote [{}] chave [{}] marcador [{}] rodar=1", pacote().s(), chave.s(), marcador.s()).s());
        // pacote novo: o que os pacotes anteriores deixaram em /dados/testes vai para /dados/testes_arq (fora da colheita)
        arquiva_anteriores();
    }

    // ---- plano
    let pl = unsafe { &mut *(&raw mut PLANO) };
    let n = match ulib::read_file("/testes/lista.txt", pl) {
        Some(n) => n,
        None => {
            tp!("ERRO testes: nao li /testes/lista.txt: nada rodou");
            log("ERRO: nao li /testes/lista.txt: nada rodou; marcador NAO gravado (erro de execucao: codigo 2)");
            ulib::exit(2);
        }
    };
    if n >= PLANO_MAX {
        tp!("ERRO testes: /testes/lista.txt passa de {} bytes: nada rodou", PLANO_MAX);
        log("ERRO: /testes/lista.txt acima de 64 KiB: nada rodou; marcador NAO gravado (erro de execucao: codigo 2)");
        ulib::exit(2);
    }
    let Ok(plano) = core::str::from_utf8(&pl[..n]) else {
        tp!("ERRO testes: /testes/lista.txt nao e texto");
        log("ERRO: /testes/lista.txt nao e texto UTF-8: nada rodou; marcador NAO gravado (erro de execucao: codigo 2)");
        ulib::exit(2);
    };
    let total = plano.lines().filter(|l| parse_linha(l).is_some()).count();
    log(fmt!(300, "plano lido: {} bytes, {} linha(s) de sessao", n, total).s());
    if total == 0 {
        tp!("ERRO testes: plano sem nenhuma linha de sessao: marcador NAO gravado");
        log("ERRO: plano sem linhas de sessao: marcador NAO gravado");
        resumo(plano, "autorun: plano incompleto: nenhuma linha de sessao: marcador NAO gravado");
        return;
    }
    if autorun {
        tp!("testes do pacote em 5 s (Ctrl+C cancela)");
        ulib::sleep(5000);
    }
    // carimbo da colheita (pacote + hora + sessoes do plano): a pasta /dados/testes guarda tambem o que a colheita ANTERIOR deixou
    // (sessoes que nao rodam neste plano); o report compara o quando.txt de cada pasta com este pacote e marca a herdada.
    {
        let mut nomes = Buf::<400>::new();
        for l in plano.lines() {
            if let Some(p) = parse_linha(l) {
                let _ = write!(nomes, "{} ", p.sessao);
            }
        }
        let c = fmt!(600, "{} | {} | sessoes: {}\n", agora().s(), pacote().s(), nomes.s());
        fs::write("/dados/testes/colheita.txt", &c.b[..c.n]);
    }
    // diario do batimento: um novo por plano (o anterior some; o cursor volta ao zero)
    fs::remove("/dados/testes/diario.log");
    fs::remove("/dados/testes/diario.cur");
    ulib::util::diario(fmt!(160, "inicio do plano: pacote [{}], {} sessao(oes)", pacote().s(), total).s());
    resumo(plano, "");
    ulib::quiet(true);
    ulib::quiet_steps(0, total as u32);
    let (mut feitas, mut falhas, mut parciais) = (0usize, 0usize, 0usize);
    for l in plano.lines() {
        let Some(p) = parse_linha(l) else { continue };
        let v = roda_sessao(&p, feitas + 1, total);
        feitas += 1;
        ulib::util::diario(fmt!(160, "sessao {}/{} {} fechou", feitas, total, p.sessao).s());
        batimento("");
        match v {
            Veredito::Ok => {}
            Veredito::Parcial => parciais += 1,
            Veredito::Falha => falhas += 1,
        }
        resumo(plano, "");
    }
    ulib::quiet(false);
    ulib::quiet_steps(0, 0); // a barra de status deixa de mostrar o passo (como o sh faz no tfim)
    let veredito = if falhas > 0 { "FALHA" } else if parciais > 0 { "PARCIAL" } else { "OK" };
    tp!("RESULTADO plano {} {}/{}", veredito, feitas - falhas - parciais, total);
    log(fmt!(300, "fim do plano: {} (rodadas {} de {}; falhas {}; parciais {})", veredito, feitas, total, falhas, parciais).s());
    ulib::util::diario(fmt!(160, "RESULTADO plano {} {}/{}", veredito, feitas - falhas - parciais, total).s());
    batimento(veredito);
    envia_retorno();
    if unsafe { ERRO_EXEC } {
        log("ERRO DE EXECUCAO: o sh nao iniciou numa sessao; marcador NAO gravado (codigo 2: o /init.sh cai na ponte source /testes.sh)");
        ulib::exit(2);
    }
    if !autorun {
        return;
    }
    if parciais > 0 {
        log("plano PARCIAL: marcador NAO gravado (roda de novo no proximo boot)");
        resumo(plano, "autorun: plano PARCIAL: marcador NAO gravado");
        return;
    }
    if feitas != total {
        log(fmt!(200, "plano incompleto: linhas rodadas {} de {}: marcador NAO gravado", feitas, total).s());
        resumo(plano, "autorun: plano incompleto: marcador NAO gravado");
        return;
    }
    if fs::write("/dados/testes/autorun.txt", chave.s().as_bytes()) {
        log(fmt!(300, "plano completo: linhas rodadas {} de {}: marcador [{}] gravado", feitas, total, chave.s()).s());
        resumo(plano, &fmt!(200, "autorun: plano completo: linhas rodadas {} de {}: marcador gravado", feitas, total).s());
    } else {
        log("ERRO: nao gravei o marcador /dados/testes/autorun.txt");
    }
}
