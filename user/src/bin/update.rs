//! update: atualizacao do LeanOS pela nuvem (docs/UPDATE.md, fase 2).
//!
//!   update check [url=host[:porta]/prefixo]            consulta latest/manifest.txt, confere a ASSINATURA Ed25519 e diz
//!                                                      o que mudaria em relacao ao que esta no cartao
//!   update apply [url=...] [stage=/dados/update]       baixa o que mudou para a pasta de staging, conferindo o SHA-256
//!                                                      de cada arquivo enquanto grava. NAO mexe no cartao (a troca A/B
//!                                                      com reboot e a fase 3). `stage=-` baixa e confere SEM gravar nada
//!                                                      (dry-run; e o que o teste do QEMU virt usa, que nao tem disco)
//!
//! O servidor vem do argumento `url=` ou da primeira linha `url=...` de `/update.cfg`. HTTP puro (o kernel nao tem TLS):
//! a seguranca esta na assinatura do manifesto (chave publica embutida: cloud/pkg-sign.pub) e no hash de cada arquivo.
//! `pub=<hexa>` troca a chave publica (so para testes). Sai com codigo 1 em qualquer falha.
//@ usa: net
#![no_std]
#![no_main]

use core::fmt::Write;
use ulib::net::{parse_ipv4, Dns, Net, Tcp};
use ulib::text::Text;
use ulib::{print, println, uptime_ms};
use updcore::{hex_encode, parse_head, Entry, Manifest, Sha256};

ulib::entry!(main);

/// Chave publica de assinatura (gerada por `pkg-publish.ps1 -Keygen`).
const PUB_HEX: &str = include_str!("../../../cloud/pkg-sign.pub");
const DEFAULT_STAGE: &str = "/dados/update";

/// Console enxuto (regra do usuario 2026-12-05): so ERRO (FALHA ...) e o RESULTADO final vao para a tela; o resto (progresso, OK/INFO por
/// arquivo, MANUAL) so aparece com `verbose` nos argumentos e fica nos arquivos (resultado.txt, progresso.txt, .log).
/// Enquanto true, `fecha_teste` grava o resultado mas NAO envia o retorno (a troca de kernel vem antes; o retorno segue no boot seguinte).
static SEM_RETORNO: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// `run_net` marca true quando o servidor NAO tem pacote mais novo ("em dia"): `auto` para ali, com sucesso, sem olhar o staging (que pode
/// guardar um pacote antigo e incompleto de outra rodada: foi o "FALHA staging ... codigo 13" do #0306).
static EM_DIA: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// So para teste (QEMU, `instalado=N`): finge o numero do pacote instalado.
static INSTALADO_TESTE: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
/// `update auto`/`autoboot`: as mensagens de etapa vao tambem para a TELA, com o uptime (a pessoa ve que o update comecou e onde esta).
static TELA: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static VERBOSO: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
macro_rules! eco {
    ($($a:tt)*) => {
        if VERBOSO.load(core::sync::atomic::Ordering::Relaxed) {
            ulib::logln!($($a)*)
        }
    };
}

/// Manifesto do pacote. Era 64 KiB e um manifesto maior era recusado no GET ("recusou o corpo"): hipotese H-mani para o "download falhou" dos
/// pacotes #0333/#0338 (552 arquivos ja ocupavam ~55 KB). Agora 256 KiB e o erro diz o tamanho.
const MANI_MAX: usize = 262144;
static mut MANI: [u8; MANI_MAX] = [0; MANI_MAX];
static mut CHUNK: [u8; 65536] = [0; 65536];
/// Pedaco grande so para ler arquivos da FAT de boot: la o kernel relê o PREFIXO do arquivo a cada `read_at` (custo quadratico no tamanho);
/// com pedacos de 16 KiB o hash do kernel de 3,6 MB leva ~260 s (#0186/#0188: o ab-ciclo travava aqui), com 1 MiB leva ~6 s.
static mut LISTA_RET: Text<32000> = Text::new();
static mut LOTE: [u8; 1 << 20] = [0; 1 << 20];

#[allow(static_mut_refs)]
fn mani_buf() -> &'static mut [u8; MANI_MAX] {
    unsafe { &mut MANI }
}
#[allow(static_mut_refs)]
fn chunk_buf() -> &'static mut [u8; 65536] {
    unsafe { &mut CHUNK }
}

type Res<T> = Result<T, &'static str>;
type Path = Text<300>;

fn path(args: core::fmt::Arguments) -> Path {
    let mut p = Path::new();
    let _ = p.write_fmt(args);
    p
}

struct Server {
    ip: [u8; 4],
    port: u16,
    host: Text<64>,
    prefix: Text<120>,
}

fn parse_url(url: &str) -> Res<(Text<64>, u16, Text<120>)> {
    let url = url.strip_prefix("http://").unwrap_or(url);
    let (hostport, prefix) = url.split_once('/').unwrap_or((url, ""));
    let (host, port) = match hostport.split_once(':') {
        Some((h, p)) => (h, p.parse().map_err(|_| "url: porta invalida")?),
        None => (hostport, 80),
    };
    if host.is_empty() || host.len() > 60 || prefix.len() > 100 {
        return Err("url: host ou prefixo invalido");
    }
    let (mut h, mut p) = (Text::<64>::new(), Text::<120>::new());
    h.push_str(host);
    p.push_str(prefix.trim_end_matches('/'));
    Ok((h, port, p))
}

// ------------------------------------------------------------------ log de falha do update (update_falha.log)
/// Diario curto em memoria (as ultimas ~12 KiB de eventos) gravado em /dados/testes/update_falha.log SO quando o update falha: etapa, arquivo
/// n/N, erro exato, HTTP, bytes recebidos/esperados, tentativas e tempos. Nunca leva URL, prefixo/token nem chave (o servidor aparece como
/// `<oculto>`). Termina em `fim`. Vai ao Pi-remoto pelo retorno (pasta /dados/testes) e ao cartao pela colheita.
const FLOG_MAX: usize = 12288;
static mut FLOG: [u8; FLOG_MAX] = [0; FLOG_MAX];
static mut FLOG_N: usize = 0;
static mut FOUT: [u8; 20480] = [0; 20480];
const FALHA_ARQ: &str = "/dados/testes/update_falha.log";
/// Fase do GET em curso e dados da ultima resposta (para a linha de erro).
static mut GET_FASE: &str = "";
static mut GET_STATUS: u16 = 0;
static mut GET_RECV: u64 = 0;
static mut GET_LEN: u64 = 0;
fn flog(a: core::fmt::Arguments) {
    let mut l = Text::<300>::new();
    let _ = write!(l, "{} ms ", uptime_ms());
    let _ = l.write_fmt(a);
    l.push_str("\n");
    unsafe {
        #[allow(static_mut_refs)]
        let b = &mut FLOG;
        let nb = l.as_str().as_bytes();
        if FLOG_N + nb.len() > FLOG_MAX {
            // descarta as linhas mais antigas (ate caber)
            let preciso = FLOG_N + nb.len() - FLOG_MAX;
            let corte = b[..FLOG_N].iter().enumerate().skip(preciso.saturating_sub(1)).find(|p| *p.1 == b'\n').map(|p| p.0 + 1).unwrap_or(FLOG_N);
            b.copy_within(corte..FLOG_N, 0);
            FLOG_N -= corte;
        }
        let k = nb.len().min(FLOG_MAX - FLOG_N);
        b[FLOG_N..FLOG_N + k].copy_from_slice(&nb[..k]);
        FLOG_N += k;
    }
}
/// Nome curto do arquivo pedido: `blobs/<12 primeiros hex>` (o prefixo/token do canal nunca entra).
fn rel_curto(rel: &str) -> Text<40> {
    let mut t = Text::<40>::new();
    t.push_str(if rel.len() > 19 && rel.starts_with("blobs/") { &rel[..18] } else if rel.len() > 39 { &rel[..39] } else { rel });
    t
}
/// Grava o diario no fim do /dados/testes/update_falha.log (guarda as ultimas ~16 KiB; cada falha e um bloco que termina em `fim`).
fn falha_log(passo: &str, causa: &str) {
    flog(format_args!("FALHA etapa={passo} causa={causa}"));
    #[allow(static_mut_refs)]
    let (o, f) = unsafe { (&mut FOUT, &FLOG[..FLOG_N]) };
    ulib::fs::mkdir("/dados/testes");
    let mut n = ulib::read_file(FALHA_ARQ, &mut o[..9000]).unwrap_or(0);
    if n > 8000 {
        let ini = o[..n].iter().enumerate().skip(n - 4000).find(|p| *p.1 == b'\n').map(|p| p.0 + 1).unwrap_or(n - 4000);
        o.copy_within(ini..n, 0);
        n -= ini;
    }
    #[allow(static_mut_refs)]
    let ip = unsafe { &IPINFO };
    let (y, mo, d, h, mi, se) = ulib::clock::civil(ulib::clock::now());
    let mut cab = Text::<400>::new();
    let _ = write!(cab, "=== update_falha v1: relogio {y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{se:02}, uptime {} ms, etapa {passo}, instalado #{:04}, servidor <oculto>\n", uptime_ms(), installed());
    let _ = write!(cab, "rede: {}\n", uma_linha(ip.as_str()).as_str());
    let blocos: [&[u8]; 3] = [cab.as_str().as_bytes(), f, b"fim\n"];
    for b in blocos {
        let k = b.len().min(o.len() - n);
        o[n..n + k].copy_from_slice(&b[..k]);
        n += k;
    }
    ulib::fs::write(FALHA_ARQ, &o[..n]);
    // `verbose` (QEMU, sem disco): o bloco desta falha tambem vai ao console
    let ini = n.saturating_sub(cab.len() + f.len() + 4);
    eco!("{}", core::str::from_utf8(&o[ini..n]).unwrap_or("(log com bytes invalidos)"));
}
/// Texto de varias linhas em uma so (separador ` | `).
fn uma_linha(t: &str) -> Text<320> {
    let mut o = Text::<320>::new();
    for l in t.lines() {
        if o.len() + l.len() + 3 < 300 {
            if !o.as_str().is_empty() {
                o.push_str(" | ");
            }
            o.push_str(l);
        }
    }
    o
}

/// Orcamento TOTAL de rede do `autoboot`/`coletar` (instante de uptime em ms; 0 = sem orcamento). Estourou: o passo em curso
/// falha com "prazo total esgotado" e o app sai com codigo 0 (o /testes.sh segue sem rede). Decisao do usuario 2026-12-16.
/// Orcamento do DOWNLOAD (segundos; 0 = o geral): `autoboot`/`auto gracioso` com `prazo_dl=N` (padrao 480). Renovado a cada arquivo concluido.
static GRACIOSO_DL: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static PRAZO_FIM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Passo em curso (para a linha "update: <passo> FALHOU (<causa>), seguindo sem rede").
static mut PASSO: &str = "iniciando";
fn passo(p: &'static str) {
    unsafe { PASSO = p };
    // Etapas grossas deixam um marcador no cartao ANTES de comecar: se o init da Ethernet travar sem retorno, o proximo boot diz onde parou.
    if RASTRO.load(core::sync::atomic::Ordering::Relaxed) && matches!(p, "abrir a rede" | "DHCP" | "DNS" | "manifesto" | "download" | "instalacao" | "envio (PUT)") {
        #[allow(static_mut_refs)]
        let ult = unsafe { &mut ETAPA_ULT };
        if *ult != p {
            *ult = p;
            let t = path(format_args!("{} ms (uptime) etapa: {p}\n", uptime_ms()));
            ulib::fs::mkdir("/dados/testes");
            ulib::fs::write(ETAPA_ARQ, t.as_str().as_bytes());
        }
    }
}
/// Diagnostico de rede (decisao do usuario 2026-12-16: "se a eth falhar precisamos diagnosticar"): ligado em `autoboot`/`coletar prazo=`.
static RASTRO: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static mut ETAPA_ULT: &str = "";
static mut T_INI: u64 = 0;
static mut IPINFO: Text<300> = Text::new();
const ETAPA_ARQ: &str = "/dados/testes/rede_etapa.txt";
const DIAG_ARQ: &str = "/dados/testes/rede_diag.txt";
static mut DBUF: [u8; 12000] = [0; 12000];
static mut KBUF: [u8; 16384] = [0; 16384];

/// Liga o rastro e, se o boot anterior parou no meio de uma etapa (marcador sem `fim`), registra no diagnostico onde foi.
fn rastro_inicio() {
    RASTRO.store(true, core::sync::atomic::Ordering::Relaxed);
    unsafe { T_INI = uptime_ms() };
    let mut b = [0u8; 160];
    if let Some(n) = ulib::read_file(ETAPA_ARQ, &mut b) {
        let t = core::str::from_utf8(&b[..n]).unwrap_or("").trim();
        if !t.is_empty() && !t.starts_with("fim") {
            let l = path(format_args!("BOOT ANTERIOR NAO TERMINOU: o ultimo marcador gravado foi [{t}] (a rede/o app travou ou o boot foi interrompido nessa etapa)\n"));
            diag_anexa(l.as_str());
        }
    }
}
fn rastro_fim(ok: bool) {
    if RASTRO.load(core::sync::atomic::Ordering::Relaxed) {
        let t = path(format_args!("fim {} ({} ms de app)\n", if ok { "ok" } else { "falhou" }, uptime_ms() - unsafe { T_INI }));
        ulib::fs::write(ETAPA_ARQ, t.as_str().as_bytes());
    }
}
fn diag_anexa(novo: &str) {
    #[allow(static_mut_refs)]
    let b = unsafe { &mut DBUF };
    ulib::fs::mkdir("/dados/testes");
    let mut n = ulib::read_file(DIAG_ARQ, &mut b[..8000]).unwrap_or(0);
    if n > 7000 {
        let ini = b[..n].iter().enumerate().skip(n - 3000).find(|p| *p.1 == b'\n').map(|p| p.0 + 1).unwrap_or(n - 3000);
        b.copy_within(ini..n, 0);
        n -= ini;
    }
    let nb = novo.as_bytes();
    let k = nb.len().min(b.len() - n);
    b[n..n + k].copy_from_slice(&nb[..k]);
    ulib::fs::write(DIAG_ARQ, &b[..n + k]);
}
/// Registra em /dados/testes/rede_diag.txt: hora/uptime, passo, tempo gasto, causa, estado da placa (link, velocidade/PHY, MAC, trafego,
/// erros), IP/gateway/DNS do DHCP e as linhas do dmesg sobre Ethernet/RP1/relogio. Coletado como os outros logs; na tela so 1 linha.
fn rede_diag(passo: &str, causa: &str) {
    #[allow(static_mut_refs)]
    let (k, ip) = unsafe { (&mut KBUF, &IPINFO) };
    let t0 = unsafe { T_INI };
    let up = uptime_ms();
    let mut t = Text::<3000>::new();
    let _ = write!(t, "=== uptime {} ms ({:02}:{:02}:{:02}); passo: {passo}; gasto no app: {} ms; causa: {causa}\n", up, up / 3_600_000, (up / 60_000) % 60, (up / 1000) % 60, up - t0);
    let mut raw = [0u8; 700];
    match ulib::net::sys_info(&mut raw) {
        Some(n) => {
            let _ = write!(t, "placa:\n{}", core::str::from_utf8(&raw[..n]).unwrap_or("(texto invalido)"));
        }
        None => t.push_str("placa: nenhuma (sys_info falhou)\n"),
    }
    if DL_ARQ.load(core::sync::atomic::Ordering::Relaxed) != 0 {
        let (ta, tb, fa, fb) = (DL_ARQ.load(core::sync::atomic::Ordering::Relaxed), DL_BYTES.load(core::sync::atomic::Ordering::Relaxed), DL_FEITO_ARQ.load(core::sync::atomic::Ordering::Relaxed), DL_FEITO_BYTES.load(core::sync::atomic::Ordering::Relaxed));
        let _ = write!(t, "download desta tentativa: {fa}/{ta} arquivos, {fb}/{tb} bytes (faltam {} arquivos, {} bytes; o que ja baixou fica no staging e a proxima tentativa continua)\n", ta - fa.min(ta), tb - fb.min(tb));
    }
    if ip.as_str().is_empty() {
        t.push_str("dhcp: sem endereco ate a falha\n");
    } else {
        let _ = write!(t, "dhcp ok:\n{}", ip.as_str());
    }
    let dm = ulib::dmesg(&mut k[..], 400);
    let mut n = 0;
    for l in dm.lines() {
        let tem = |w: &str| l.as_bytes().windows(w.len()).any(|x| x.eq_ignore_ascii_case(w.as_bytes()));
        if (tem("rede") || tem("eth") || tem("rp1") || tem("phy") || tem("link") || tem("rel") || tem("clock") || tem("gem")) && n < 14 {
            if t.len() + l.len() + 8 < 2900 {
                let _ = write!(t, "dmesg: {l}\n");
                n += 1;
            }
        }
    }
    t.push_str("\n");
    eco!("{}", t.as_str()); // com `verbose` (QEMU, sem disco) o diagnostico tambem vai ao console
    diag_anexa(t.as_str());
}
fn passo_atual() -> &'static str {
    unsafe { PASSO }
}
fn prazo_define(seg: u64) {
    PRAZO_FIM.store(uptime_ms() + seg * 1000, core::sync::atomic::Ordering::Relaxed);
}
fn prazo_estourou() -> bool {
    let f = PRAZO_FIM.load(core::sync::atomic::Ordering::Relaxed);
    f != 0 && uptime_ms() >= f
}
fn prazo_resta(max_ms: u64) -> u64 {
    let f = PRAZO_FIM.load(core::sync::atomic::Ordering::Relaxed);
    if f == 0 { max_ms } else { max_ms.min(f.saturating_sub(uptime_ms())) }
}
const PRAZO_ESGOTADO: &str = "prazo total de rede esgotado";

/// Modo gracioso: a falha vira uma linha curta e o app sai com 0 (o /testes.sh segue); fora dele, o codigo 1 de sempre.
fn sai_falha(gracioso: bool, passo: &str, causa: &str) -> ! {
    falha_log(passo, causa);
    if gracioso {
        rede_diag(passo, causa);
        rastro_fim(false);
        let t = uptime_ms() / 1000;
        println!("[{:02}:{:02}:{:02}] update: {passo} FALHOU ({causa}), seguindo sem rede (diagnostico em /dados/testes/rede_diag.txt)", t / 3600, (t / 60) % 60, t % 60);
        prog(format_args!("update: {passo} FALHOU ({causa}), seguindo sem rede"));
        ulib::exit(0);
    }
    ulib::exit(1)
}
fn tela_gracioso(gracioso: bool) {
    if gracioso {
        TELA.store(true, core::sync::atomic::Ordering::Relaxed);
        tela(format_args!("update: coleta iniciando (ate {} s no total)", PRAZO_FIM.load(core::sync::atomic::Ordering::Relaxed).saturating_sub(uptime_ms()) / 1000));
    }
}

/// Laco de rede sem dado nem quadro: dorme 1 tick (10 ms) em vez de yield_now, para a thread sair da fila de Ready e a idle
/// do nucleo rodar (antes a espera ativa mantinha o nucleo a 100% durante o download inteiro). Com dado, o laco nem chega aqui.
/// A thread so acorda no tick; o anel RX (16 a 64 quadros) cobre 10 ms ate ~2,4 MB/s.
fn ocioso() {
    ulib::sleep(1);
}

fn wait(net: &mut Net, max_ms: u64, mut done: impl FnMut(&mut Net) -> bool) -> bool {
    let t0 = uptime_ms();
    let max_ms = prazo_resta(max_ms);
    loop {
        net.poll();
        if done(net) {
            return true;
        }
        if uptime_ms() - t0 >= max_ms {
            return false;
        }
        ocioso();
    }
}

/// Poe no `update_falha.log` os contadores da placa (linha `eth.trafego`: quadros rx/tx, fila de TX cheia, TSR/RSR/NSR; RSR 0x4 = overrun do
/// anel de RX, 0x1 = sem buffer) no momento da falha, para separar perda no Pi de perda na rede.
fn flog_trafego(net: &mut Net) {
    let mut ib = [0u8; 1400];
    let txt = net.info(&mut ib);
    for l in txt.lines().filter(|l| l.starts_with("eth.trafego")) {
        flog(format_args!("placa na falha: {l}"));
    }
}

fn connect(net: &mut Net, url: &str) -> Res<Server> {
    let (host, port, prefix) = parse_url(url)?;
    let t_rede = uptime_ms();
    passo("DHCP");
    tela(format_args!("rede: aguardando DHCP (ate 60 s) para falar com {}", host.as_str()));
    prog(format_args!("rede: iniciando; dhcp: iniciando (espera ate 60 s) para falar com {}", host.as_str()));
    if !wait(net, 60_000, |n| n.configured()) {
        prog(format_args!("dhcp: FALHOU, sem endereco em 60 s"));
        flog(format_args!("DHCP: sem endereco apos {} ms", uptime_ms() - t_rede));
        return Err("sem rede: o DHCP nao configurou em 60 s");
    }
    tela(format_args!("rede: DHCP ok em {} ms", uptime_ms() - t_rede));
    flog(format_args!("DHCP: ok em {} ms", uptime_ms() - t_rede));
    {
        let mut ib = [0u8; 1400];
        let txt = net.info(&mut ib);
        #[allow(static_mut_refs)]
        let ipi = unsafe { &mut IPINFO };
        ipi.clear();
        for l in txt.lines().filter(|l| l.starts_with("ip=") || l.starts_with("gw=") || l.starts_with("dns=") || l.starts_with("eth.trafego")) {
            ipi.push_str(l);
            ipi.push_str("\n");
        }
        flog(format_args!("rede: {}", uma_linha(ipi.as_str()).as_str()));
    }
    let ip = match parse_ipv4(host.as_str()) {
        Some(ip) => ip,
        None => {
            passo("DNS");
            // ate 3 consultas de 8 s (o roteador do usuario deu `DNS FALHOU` logo depois de um DHCP de 11 s, #0377); se as 3 falharem, usa o
            // ultimo IP que resolveu (/dados/update/dns-cache.txt: `host a.b.c.d`), que o mesmo servidor tinha na ultima vez que funcionou.
            let mut achou: Option<[u8; 4]> = None;
            for tent in 1..=3 {
                let Some(q) = net.dns_start(host.as_str()) else {
                    flog(format_args!("DNS: nao iniciou a consulta (tentativa {tent})"));
                    continue;
                };
                let mut res = Dns::Pending;
                wait(net, 8000, |n| {
                    res = n.dns_result(q);
                    res != Dns::Pending
                });
                match res {
                    Dns::Ip(ip) => {
                        flog(format_args!("DNS: resolvido {}.{}.{}.{} em {} ms (tentativa {tent})", ip[0], ip[1], ip[2], ip[3], uptime_ms() - t_rede));
                        achou = Some(ip);
                        break;
                    }
                    _ => {
                        flog(format_args!("DNS: tentativa {tent} de 3 NAO resolveu ({}) apos {} ms", if res == Dns::Failed { "falha do resolvedor" } else { "sem resposta no prazo" }, uptime_ms() - t_rede));
                        flog_trafego(net);
                        eco!("AVISO DNS: tentativa {tent} de 3 nao resolveu");
                    }
                }
            }
            let mut cb = [0u8; 120];
            match achou {
                Some(ip) => {
                    ulib::fs::mkdir("/dados/update");
                    let t = path(format_args!("{} {}.{}.{}.{}\n", host.as_str(), ip[0], ip[1], ip[2], ip[3]));
                    ulib::fs::write("/dados/update/dns-cache.txt", t.as_str().as_bytes());
                    ip
                }
                None => {
                    let c = ulib::read_file("/dados/update/dns-cache.txt", &mut cb).and_then(|n| core::str::from_utf8(&cb[..n]).ok()).and_then(|t| {
                        let mut it = t.split_whitespace();
                        (it.next() == Some(host.as_str())).then(|| it.next().and_then(parse_ipv4)).flatten()
                    });
                    match c {
                        Some(ip) => {
                            flog(format_args!("DNS: falhou 3 vezes; usando o ultimo IP conhecido {}.{}.{}.{} (dns-cache.txt)", ip[0], ip[1], ip[2], ip[3]));
                            eco!("AVISO DNS falhou 3 vezes: usando o ultimo IP conhecido {}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);
                            ip
                        }
                        None => return Err("o DNS nao resolveu o servidor (3 tentativas, sem IP guardado)"),
                    }
                }
            }
        }
    };
    prog(format_args!("rede: servidor {}.{}.{}.{} porta {} resolvido, {} ms desde o inicio", ip[0], ip[1], ip[2], ip[3], port, uptime_ms() - t_rede));
    Ok(Server { ip, port, host, prefix })
}

/// GET `rel` (relativo ao prefixo). Entrega o corpo em pedacos a `body` (que devolve false para abortar) e retorna o
/// total de bytes do corpo. Exige status 200 e confere o Content-Length. Cada GET abre uma conexao (HTTP/1.0).
fn get(net: &mut Net, s: &Server, rel: &str, mut body: impl FnMut(&[u8]) -> bool) -> Res<u64> {
    // Ate 3 tentativas (2 repeticoes, 2 s entre elas) quando a conexao fecha SEM nenhum byte de cabecalho (visto no Pi logo apos o link
    // subir: "sem resposta HTTP do servidor"). Nesse caso o `body` ainda nao foi chamado, entao repetir e seguro.
    let mut tent = 0;
    loop {
        let t_t = uptime_ms();
        let r1 = get_uma_vez(net, s, rel, &mut body);
        let (g_fase, g_st, g_rx, g_len) = unsafe { (GET_FASE, GET_STATUS, GET_RECV, GET_LEN) };
        match &r1 {
            Ok(n) => flog(format_args!("GET {} ok: {} B em {} ms, HTTP {}", rel_curto(rel).as_str(), n, uptime_ms() - t_t, g_st)),
            Err(e) => flog(format_args!(
                "GET {} tentativa {} ERRO: {e}; fase={g_fase}; HTTP={g_st}; recebidos {g_rx}/{g_len} B; {} ms",
                rel_curto(rel).as_str(),
                tent + 1,
                uptime_ms() - t_t
            )),
        }
        if r1.is_err() {
            flog_trafego(net);
        }
        match r1 {
            Err("sem resposta HTTP do servidor") if tent < 2 && !prazo_estourou() => {
                tent += 1;
                prog(format_args!("GET {rel}: conexao fechou sem cabecalho; tentativa {} de 3 em 2 s", tent + 1));
                ulib::sleep(2000);
            }
            r => return r,
        }
    }
}

/// Erros de rede em que refazer o arquivo inteiro faz sentido (o resto, como SHA diferente ou disco, nao melhora tentando de novo).
/// Tempo sem NENHUM byte do servidor antes de desistir de um GET (era 15 s; o Pi viu 'parou de enviar' com ~13 KB/s no #0376).
const INATIVO_MS: u64 = 30_000;

fn retentavel(er: &str) -> bool {
    er.contains("parou de enviar") || er.contains("TCP nao abriu") || er.contains("sem resposta HTTP")
}

fn get_uma_vez(net: &mut Net, s: &Server, rel: &str, body: &mut impl FnMut(&[u8]) -> bool) -> Res<u64> {
    let t_ini = uptime_ms();
    unsafe {
        GET_FASE = "conectar";
        GET_STATUS = 0;
        GET_RECV = 0;
        GET_LEN = 0;
    }
    if prazo_estourou() {
        return Err(PRAZO_ESGOTADO);
    }
    passo("conexao TCP");
    let tcp: Tcp = net.tcp_connect(s.ip, s.port).ok_or("sem socket TCP livre")?;
    if !wait(net, 8000, |_| {
        let st = tcp.state();
        st.is_established() || st.is_closed()
    }) || !tcp.state().is_established()
    {
        return Err("a conexao TCP nao abriu");
    }
    let t_conn = uptime_ms();
    unsafe { GET_FASE = "enviar pedido" };
    if rel.starts_with("blobs/") {
        passo("download");
    }
    #[allow(static_mut_refs)]
    let faixa = unsafe { RANGE_REQ };
    let req = path(format_args!(
        "GET {}{}/{} HTTP/1.0\r\nHost: {}\r\nUser-Agent: LeanOS-update\r\n{}Connection: close\r\n\r\n",
        if s.prefix.as_str().is_empty() { "" } else { "/" },
        s.prefix.as_str(),
        rel,
        s.host.as_str(),
        match faixa {
            Some((a, b)) => path(format_args!("Range: bytes={a}-{b}\r\n")),
            None => path(format_args!("")),
        }
        .as_str()
    ));
    let bytes = req.as_str().as_bytes();
    let mut sent = 0;
    while sent < bytes.len() {
        net.poll();
        match tcp.write(&bytes[sent..]) {
            Some(n) if n > 0 => sent += n,
            _ => {
                if tcp.state().is_closed() {
                    return Err("o servidor fechou antes do pedido");
                }
                if prazo_estourou() {
                    return Err(PRAZO_ESGOTADO);
                }
                ocioso();
            }
        }
    }
    unsafe { GET_FASE = "aguardar cabecalho" };
    let chunk = chunk_buf();
    let mut filled = 0usize; // bytes do cabecalho acumulados em chunk
    let mut head = None;
    let mut total = 0u64;
    let mut last = uptime_ms();
    let t_pedido = last;
    let mut t_1o = 0u64;
    loop {
        net.poll();
        let room = if head.is_none() { &mut chunk[filled..] } else { &mut chunk[..] };
        let n = if room.is_empty() { Some(0) } else { tcp.read(room) };
        match n {
            Some(n) if n > 0 => {
                last = uptime_ms();
                if t_1o == 0 {
                    t_1o = last;
                }
                if head.is_none() {
                    filled += n;
                    if let Some(h) = parse_head(&chunk[..filled]) {
                        unsafe {
                            GET_STATUS = h.status;
                            GET_LEN = h.content_length.unwrap_or(0);
                            GET_FASE = "corpo";
                        }
                        if faixa.is_some() && h.status == 200 {
                            return Err(ERR_SEM_RANGE);
                        }
                        if h.status != if faixa.is_some() { 206 } else { 200 } {
                            return Err(if h.status == 404 { "HTTP 404: arquivo nao existe no servidor" } else { "HTTP diferente de 200" });
                        }
                        let first = &chunk[h.body_at..filled];
                        total += first.len() as u64;
                        unsafe { GET_RECV = total };
                        if !first.is_empty() && !body(first) {
                            return Err("gravacao/conferencia recusou o corpo");
                        }
                        head = Some(h);
                    } else if filled == chunk.len() {
                        return Err("cabecalho HTTP grande demais");
                    }
                } else {
                    total += n as u64;
                    unsafe { GET_RECV = total };
                    if !body(&chunk[..n]) {
                        return Err("gravacao/conferencia recusou o corpo");
                    }
                }
            }
            _ => {
                let st = tcp.state();
                if !st.may_recv() && !st.can_recv() {
                    break;
                }
                if uptime_ms() - last > INATIVO_MS {
                    return Err("o servidor parou de enviar (30 s)");
                }
                if prazo_estourou() {
                    return Err(PRAZO_ESGOTADO);
                }
                ocioso();
            }
        }
        if let Some(h) = &head {
            if let Some(len) = h.content_length {
                if total >= len {
                    break;
                }
            }
        }
    }
    {
        let fim = uptime_ms();
        let st = stats();
        st.gets += 1;
        st.conn_ms += t_conn - t_ini;
        if t_1o != 0 {
            st.ttfb_ms += t_1o - t_pedido;
            st.corpo_ms += fim - t_1o;
        }
    }
    let h = head.ok_or("sem resposta HTTP do servidor")?;
    if let Some(len) = h.content_length {
        if total != len {
            return Err("download incompleto (menos bytes que o Content-Length)");
        }
    }
    Ok(total)
}

/// Baixa o manifesto e a assinatura, confere a assinatura e devolve (texto do manifesto, tamanho).
fn fetch_manifest(net: &mut Net, s: &Server, pub_hex: &str, sig_out: &mut Text<160>) -> Res<usize> {
    let buf = mani_buf();
    let mut n = 0usize;
    get(net, s, "latest/manifest.txt", |c| {
        if n + c.len() > buf.len() {
            flog(format_args!("MANIFESTO MAIOR QUE O BUFFER: {} bytes recebidos e ainda chegando (limite {})", n, buf.len()));
            return false;
        }
        buf[n..n + c.len()].copy_from_slice(c);
        n += c.len();
        true
    })?;
    flog(format_args!("manifesto: {n} bytes"));
    sig_out.clear();
    let mut raw = [0u8; 160];
    let mut m = 0usize;
    get(net, s, "latest/manifest.sig", |c| {
        if m + c.len() > raw.len() {
            return false;
        }
        raw[m..m + c.len()].copy_from_slice(c);
        m += c.len();
        true
    })?;
    sig_out.push_str(core::str::from_utf8(&raw[..m]).map_err(|_| "assinatura nao e texto")?.trim());
    let t_v = uptime_ms();
    let valida = updcore::verify_manifest(&buf[..n], sig_out.as_str(), pub_hex);
    stats().verif_ms = uptime_ms() - t_v;
    flog(format_args!("verificar assinatura: {} ({} ms)", if valida { "OK" } else { "INVALIDA" }, stats().verif_ms));
    if !valida {
        return Err("ASSINATURA DO MANIFESTO INVALIDA: nada sera usado");
    }
    Ok(n)
}

/// Hash do arquivo local (None se nao existe ou nao e arquivo).
/// Hash do arquivo local (None se nao existe ou nao e arquivo). Arquivo grande da FAT de boot: o kernel relê o PREFIXO a cada `read_at` e,
/// no Pi, cada MiB de posicao custou ~20 s (#0003: 10,9 / 31,6 / 52,2 s para os pedacos 0/1/2 de 1 MiB), entao o arquivo e copiado ANTES
/// para o /dados numa unica passada do kernel (`ulib::fs::copy`) e o hash sai da copia (la `read_at` le so a faixa pedida). Sem /dados
/// ou se a copia falhar, cai na leitura em pedacos (lenta, mas correta).
fn local_hash(p: &str, expect_size: u64) -> Option<[u8; 32]> {
    // Tamanho diferente do esperado: o hash nunca vai bater; nao gasta a copia (nem arrisca travar nela, como o /bin/sh do #0200)
    if let Some((tam, false)) = ulib::fs::stat64(p) {
        if tam != expect_size {
            if expect_size > 64 * 1024 {
                prog(format_args!("hash: pulado ({p}: tamanho local {tam} diferente do esperado {expect_size}; o arquivo mudou)"));
            }
            return None;
        }
    }
    if !p.starts_with("/dados") && expect_size > 64 * 1024 {
        const TMP: &str = "/dados/update/hash.tmp";
        ulib::fs::mkdir("/dados/update");
        ulib::fs::remove(TMP);
        let t0 = ulib::uptime_ms();
        prog(format_args!("hash FAT: copiando {p} ({expect_size} bytes) para {TMP} (uma passada do kernel)"));
        if ulib::fs::copy(p, TMP) {
            prog(format_args!("hash FAT: copia em {} ms", ulib::uptime_ms() - t0));
            let h = hash_pedacos(TMP, expect_size, true);
            ulib::fs::remove(TMP);
            HASH_MS.fetch_add(ulib::uptime_ms() - t0, core::sync::atomic::Ordering::Relaxed);
            return h;
        }
        prog(format_args!("hash FAT: a copia para /dados falhou; leitura direta em pedacos"));
    }
    hash_pedacos(p, expect_size, !p.starts_with("/dados") && expect_size > 64 * 1024)
}

#[allow(static_mut_refs)]
fn hash_pedacos(p: &str, expect_size: u64, grande: bool) -> Option<[u8; 32]> {
    let mut r = ulib::fs::Reader::open(p)?;
    if r.size() != expect_size {
        return None;
    }
    if grande {
        prog(format_args!("hash: {p} ({expect_size} bytes) inicio"));
    }
    let mut h = Sha256::new();
    let chunk: &mut [u8] = if grande { unsafe { &mut LOTE[..] } } else { &mut chunk_buf()[..] };
    let (mut tot, mut k) = (0u64, 0u32);
    loop {
        let t0 = ulib::uptime_ms();
        let n = r.read(chunk)?;
        let t1 = ulib::uptime_ms();
        if n == 0 {
            break;
        }
        h.update(&chunk[..n]);
        if grande {
            tot += n as u64;
            prog(format_args!("hash: pedaco {k}: {n} bytes, leitura {} ms, SHA-256 {} ms, total {tot}", t1 - t0, ulib::uptime_ms() - t1));
            k += 1;
        }
    }
    if grande {
        prog(format_args!("hash: {p} pronto"));
    }
    Some(h.finish())
}

fn fmt_hash(h: &[u8; 32]) -> Text<64> {
    let mut b = [0u8; 64];
    let mut t = Text::<64>::new();
    t.push_str(hex_encode(h, &mut b));
    t
}

#[derive(Default)]
struct Plan {
    same: u32,
    changed: u32,
    new: u32,
    bytes: u64,
}

/// Compara cada arquivo do manifesto com o que esta no cartao; chama `each` para o que precisa baixar.
/// Download de arquivo grande em SEGMENTOS (HTTP Range, 1 MiB por padrao; `seg=N` muda): cada segmento vira um arquivo pequeno
/// `<blob>.sNNN` gravado por inteiro; se o prazo estourar, a proxima tentativa continua do primeiro segmento que falta (o Writer do /dados
/// descarta o arquivo todo se for interrompido). No fim os segmentos sao montados no blob, conferidos pelo SHA-256 e apagados.
static SEG_TAM: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(1 << 20);
static SEM_RANGE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static mut RANGE_REQ: Option<(u64, u64)> = None;
/// Servidor sem Range (o Worker de arquivos estaticos responde 200): o pacote publica os arquivos grandes TAMBEM em partes de 1 MiB
/// `blobs/<sha>.pNNN` (scripts/pkg_publish.py). Modo partes: cada segmento e um GET simples dessa parte (sem Range). `SEM_PARTES`: o
/// servidor nao tem as partes (404): volta ao arquivo inteiro.
static MODO_PARTES: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static SEM_PARTES: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
const ERR_SEM_RANGE: &str = "o servidor nao entende Range (respondeu 200)";
/// Perfil por segundo do arquivo em curso: bytes recebidos e ms gastos gravando no /dados (uma linha no diario ao fim do arquivo).
static mut PERFIL: [(u32, u32); 48] = [(0, 0); 48];
static mut PERFIL_T0: u64 = 0;
/// Uso de CPU de cada nucleo (%) no segundo anterior a cada amostra do perfil (mesma conta da barra do kernel: 100 - ocioso) e o
/// ultimo par (uptime, ticks ociosos) lido; serve para saber se o download ocupa so 1 nucleo ou os 4 (analise da vazao, 2026-12-27).
static mut PERFIL_CPU: [[u8; 4]; 48] = [[0; 4]; 48];
static mut CPU_ANT: (u64, [u64; 4]) = (0, [0; 4]);
static mut CPU_PS_FEITO: bool = false;
fn perfil_zera() {
    unsafe {
        PERFIL = [(0, 0); 48];
        PERFIL_CPU = [[0; 4]; 48];
        PERFIL_T0 = uptime_ms();
        CPU_ANT = (0, [0; 4]);
    }
}
fn perfil_amostra(bytes: usize, wr_ms: u64) {
    unsafe {
        let i = (((uptime_ms() - PERFIL_T0) / 1000) as usize).min(47);
        PERFIL[i].0 += bytes as u32;
        PERFIL[i].1 += wr_ms as u32;
        if let Some(st) = ulib::stats::read() {
            let ant = CPU_ANT;
            if ant.0 != 0 && st.uptime_ms > ant.0 + 900 {
                let dms = st.uptime_ms - ant.0;
                for c in 0..4 {
                    let ocioso = (st.idle[c].saturating_sub(ant.1[c])) * 1000 / st.tick_hz;
                    PERFIL_CPU[i][c] = 100u64.saturating_sub(ocioso * 100 / dms.max(1)).min(100) as u8;
                }
                CPU_ANT = (st.uptime_ms, st.idle);
            } else if ant.0 == 0 {
                CPU_ANT = (st.uptime_ms, st.idle);
            }
        }
    }
}
fn perfil_despeja(rotulo: &str) {
    let mut t = Text::<700>::new();
    let _ = write!(t, "perfil {rotulo} (s: KB recebidos/ms gravando):");
    unsafe {
        #[allow(static_mut_refs)]
        let pf = &PERFIL;
        let ult = pf.iter().rposition(|x| x.0 != 0).unwrap_or(0);
        for (i, x) in pf.iter().enumerate().take(ult + 1).take(40) {
            let _ = write!(t, " {i}:{}/{}", x.0 / 1024, x.1);
        }
    }
    prog(format_args!("{}", t.as_str()));
    let mut c = Text::<500>::new();
    let _ = write!(c, "cpu {rotulo} (s: % dos nucleos 0/1/2/3):");
    unsafe {
        #[allow(static_mut_refs)]
        let pc = &PERFIL_CPU;
        let ult = pc.iter().rposition(|x| x.iter().any(|&v| v != 0)).unwrap_or(0);
        for (i, x) in pc.iter().enumerate().take(ult + 1).take(40) {
            let _ = write!(c, " {i}:{}/{}/{}/{}", x[0], x[1], x[2], x[3]);
        }
        // uma vez por execucao: quem sao as threads, em que nucleo rodaram e quanta CPU gastaram (o mesmo do comando ps)
        if !CPU_PS_FEITO {
            CPU_PS_FEITO = true;
            prog(format_args!("{}", c.as_str()));
            let mut buf = [0u8; 1024];
            for l in ulib::ps(&mut buf).lines() {
                prog(format_args!("ps: {l}"));
            }
            return;
        }
    }
    prog(format_args!("{}", c.as_str()));
}

fn baixar_segmentado(net: &mut Net, s: &Server, e: &Entry, rel: &str, dest: &str, grava: bool) -> Res<()> {
    let partes = MODO_PARTES.load(core::sync::atomic::Ordering::Relaxed);
    let seg = SEG_TAM.load(core::sync::atomic::Ordering::Relaxed).max(1024); // em modo partes tem de ser o tamanho que o pkg_publish usou (1 MiB)
    let n = e.size.div_ceil(seg);
    let mut h = Sha256::new(); // so no dry-run (sem disco): confere a soma dos segmentos
    perfil_zera();
    let mut novos = 0u32;
    for k in 0..n {
        let (a, b) = (k * seg, ((k + 1) * seg).min(e.size) - 1);
        let len = b - a + 1;
        let sp = path(format_args!("{dest}.s{k:03}"));
        if grava {
            if ulib::fs::stat64(sp.as_str()).is_some_and(|(t, d)| !d && t == len) {
                continue; // retomada: este segmento ja foi baixado numa tentativa anterior
            }
            ulib::fs::remove(sp.as_str());
        }
        let mut w = if grava { Some(ulib::fs::Writer::begin(sp.as_str(), len).ok_or("nao consegui criar o segmento (pasta/espaco?)")?) } else { None };
        if !partes {
            unsafe { RANGE_REQ = Some((a, b)) };
        }
        let rel_seg = if partes { path(format_args!("{rel}.p{k:03}")) } else { path(format_args!("{rel}")) };
        let got = get(net, s, rel_seg.as_str(), |c| {
            if !grava {
                h.update(c);
            }
            let t = uptime_ms();
            let ok = w.as_mut().is_none_or(|w| w.write(c));
            perfil_amostra(c.len(), uptime_ms() - t);
            ok
        });
        unsafe { RANGE_REQ = None };
        match got {
            Ok(t) if t == len => {
                if w.take().is_some_and(|w| !w.finish()) {
                    return Err("falha ao concluir o segmento");
                }
            }
            Ok(_) => {
                if let Some(w) = w.take() {
                    w.abort();
                }
                return Err("segmento com tamanho diferente do pedido");
            }
            Err(er) => {
                if let Some(w) = w.take() {
                    w.abort();
                }
                return Err(er);
            }
        }
        novos += 1;
        DL_FEITO_BYTES.fetch_add(len, core::sync::atomic::Ordering::Relaxed);
        if GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed) != 0 {
            prazo_define(GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed).min(120));
        }
    }
    perfil_despeja(rel);
    if !grava {
        return if h.finish() == e.sha { Ok(()) } else { Err("arquivo baixado em segmentos nao confere com o manifesto: descartado") };
    }
    // montagem: segmentos -> blob (copia local), conferindo o SHA-256 do todo
    let t_m = uptime_ms();
    ulib::fs::remove(dest);
    let mut w = ulib::fs::Writer::begin(dest, e.size).ok_or("nao consegui criar o blob montado")?;
    let mut hh = Sha256::new();
    let chunk = chunk_buf();
    for k in 0..n {
        let sp = path(format_args!("{dest}.s{k:03}"));
        let Some(mut rd) = ulib::fs::Reader::open(sp.as_str()) else {
            w.abort();
            return Err("segmento sumiu antes da montagem");
        };
        loop {
            match rd.read(&mut chunk[..]) {
                Some(0) => break,
                Some(m) => {
                    hh.update(&chunk[..m]);
                    if !w.write(&chunk[..m]) {
                        w.abort();
                        return Err("falha gravando o blob montado");
                    }
                }
                None => {
                    w.abort();
                    return Err("falha lendo um segmento");
                }
            }
        }
    }
    let ok = hh.finish() == e.sha;
    for k in 0..n {
        ulib::fs::remove(path(format_args!("{dest}.s{k:03}")).as_str());
    }
    if !ok {
        w.abort();
        return Err("arquivo montado dos segmentos nao confere com o manifesto: segmentos descartados");
    }
    if !w.finish() {
        return Err("falha ao concluir o blob montado");
    }
    prog(format_args!("montagem de {} segmentos ({} novos nesta tentativa) em {} ms", n, novos, uptime_ms() - t_m));
    Ok(())
}

/// Manifesto INSTALADO (/instalado.txt, assinatura conferida): o que ele diz de cada arquivo dispensa copiar e fazer o hash do arquivo
/// local do cartao (no #0316 isso custava ~1,3 s por arquivo; so o que mudou entre pacotes precisa ser baixado).
static mut INST: [u8; MANI_MAX] = [0; MANI_MAX];
static mut INST_N: usize = 0;
static mut INST_CARREGADO: bool = false;
fn instalado_carrega(pub_hex: &str) {
    unsafe {
        if INST_CARREGADO {
            return;
        }
        INST_CARREGADO = true;
        #[allow(static_mut_refs)]
        let b = &mut INST;
        let Some(n) = ulib::read_file("/instalado.txt", &mut b[..]) else { return };
        if n >= b.len() {
            return; // truncado: nao confia
        }
        let mut sb = [0u8; 160];
        let Some(k) = ulib::read_file("/instalado.sig", &mut sb) else { return };
        let sig = core::str::from_utf8(&sb[..k]).unwrap_or("").trim();
        if updcore::verify_manifest(&b[..n], sig, pub_hex) {
            INST_N = n;
        }
    }
}
fn instalado_sha(rel: &str) -> Option<([u8; 32], u64)> {
    let n = unsafe { INST_N };
    if n == 0 {
        return None;
    }
    #[allow(static_mut_refs)]
    let t = core::str::from_utf8(unsafe { &INST[..n] }).ok()?;
    let m = Manifest::parse(t).ok()?;
    m.entries().flatten().find(|e| e.path == rel).map(|e| (e.sha, e.size))
}
/// Decisoes do `plan` por indice do manifesto (a 1a passada so conta; a 2a baixa sem refazer hashes): bit i de IGUAL / DIFERENTE.
static mut PL_IGUAL: [u8; 256] = [0; 256];
static mut PL_DIF: [u8; 256] = [0; 256];
/// Totais do download desta tentativa (arquivos e bytes a baixar, e o que ja foi): entram na linha de progresso e no rede_diag.txt.
static DL_ARQ: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
static DL_BYTES: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static DL_FEITO_ARQ: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
static DL_FEITO_BYTES: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

fn plan(m: &Manifest, mut each: impl FnMut(&Entry) -> Res<()>) -> Res<Plan> {
    let mut p = Plan::default();
    for (i, e) in m.entries().enumerate() {
        let e = e?;
        let (byte, bit) = (i / 8, 1u8 << (i % 8));
        #[allow(static_mut_refs)]
        let (ig, di) = unsafe { (&mut PL_IGUAL, &mut PL_DIF) };
        let ja_igual = i < 2048 && ig[byte] & bit != 0;
        let ja_dif = i < 2048 && di[byte] & bit != 0;
        let local = path(format_args!("/{}", e.path));
        let st = ulib::fs::stat64(local.as_str());
        let existe = st.is_some_and(|(_, dir)| !dir);
        let tam_ok = st.is_some_and(|(t, dir)| !dir && t == e.size);
        let mut changed = existe;
        let igual = if ja_igual {
            true
        } else if ja_dif {
            false
        } else if !existe {
            false
        } else if !tam_ok {
            false // tamanho diferente: o hash nunca bateria
        } else if instalado_sha(e.path).is_some_and(|(sha, tam)| sha == e.sha && tam == e.size) {
            true // o manifesto instalado (assinado) ja tinha este hash e o tamanho local confere
        } else {
            local_hash(local.as_str(), e.size) == Some(e.sha)
        };
        if i < 2048 {
            if igual {
                ig[byte] |= bit;
            } else {
                di[byte] |= bit;
            }
        }
        if igual {
            p.same += 1;
            continue;
        }
        if !existe {
            changed = false;
        }
        if changed { p.changed += 1 } else { p.new += 1 }
        p.bytes += e.size;
        each(&e)?;
    }
    Ok(p)
}

fn installed() -> u32 {
    let t = INSTALADO_TESTE.load(core::sync::atomic::Ordering::Relaxed);
    if t != 0 {
        return t;
    }
    let mut b = [0u8; 256];
    match ulib::read_file("/pacote.txt", &mut b) {
        Some(n) => updcore::pacote_instalado(core::str::from_utf8(&b[..n]).unwrap_or("")),
        None => 0,
    }
}

#[derive(Clone, Copy)]
struct Opts<'a> {
    url: Text<160>,
    stage: &'a str,
    pub_hex: &'a str,
    /// `forcar`: trata o pacote instalado como #0000 (so para o teste de rede: sempre baixa, em dry-run).
    forcar: bool,
    /// `grava` (so no selftest): alem do dry-run, faz `apply` REAL no staging (`stage=`, padrao /dados/update) e confere o resultado.
    grava: bool,
}

/// Imprime a linha de resultado e a guarda em `<stage>/ultimo.txt` (o relatorio de problema a le). Sem disco (`stage=-`)
/// ou sem pasta, so imprime.
fn resultado(o: &Opts, a: core::fmt::Arguments) {
    let mut t = Text::<240>::new();
    let _ = t.write_fmt(a);
    ulib::logln!("RESULTADO update: {}", t.as_str());
    guarda_ultimo(o, "RESULTADO update: ", t.as_str());
}

/// Grava `data` em `path` sem o limite de 60 KiB do `ulib::fs::write` (a syscall recusa mais que isso): no /dados usa o Writer em
/// pedacos de 32 KiB; fora dele (FAT de boot, ex.: /instalado.txt) grava num temporario do /dados e o kernel copia o arquivo inteiro.
fn grava_grande(path: &str, data: &[u8]) -> bool {
    if data.len() <= 60 * 1024 {
        return ulib::fs::write(path, data);
    }
    let destino = if path.starts_with("/dados") { path } else { "/dados/update/grande.tmp" };
    ulib::fs::mkdir("/dados/update");
    ulib::fs::remove(destino);
    let Some(mut w) = ulib::fs::Writer::begin(destino, data.len() as u64) else { return false };
    for c in data.chunks(32 * 1024) {
        if !w.write(c) {
            w.abort();
            return false;
        }
    }
    if !w.finish() {
        return false;
    }
    if destino == path {
        return true;
    }
    ulib::fs::remove(path);
    let ok = ulib::fs::copy(destino, path);
    ulib::fs::remove(destino);
    ok
}

fn guarda_ultimo(o: &Opts, prefixo: &str, texto: &str) {
    if o.stage == "-" {
        return;
    }
    let mut t = Text::<280>::new();
    let _ = write!(t, "{prefixo}{texto}\n");
    ulib::fs::mkdir(o.stage);
    let p = path(format_args!("{}/ultimo.txt", o.stage));
    ulib::fs::remove(p.as_str());
    ulib::fs::write(p.as_str(), t.as_str().as_bytes());
}

static mut RELATORIO: [u8; 12288] = [0; 12288];
static mut TMP: [u8; 4096] = [0; 4096];

#[allow(static_mut_refs)]
fn relatorio_buf() -> &'static mut [u8; 12288] {
    unsafe { &mut RELATORIO }
}
#[allow(static_mut_refs)]
fn tmp_buf() -> &'static mut [u8; 4096] {
    unsafe { &mut TMP }
}

/// `update report-problema [salvar] [nota=texto livre ate o fim da linha]`: monta um relatorio curto, MOSTRA o texto exato na
/// tela e, so com `salvar`, grava em /dados/relatorios/AAAAMMDD-HHMMSS.txt. NUNCA usa a rede, nao envia nada. Sem modelos, IR,
/// gravacoes, /dados, /state nem identificadores (MAC, IP, numero de serie sao removidos). Formato: docs/UPDATE.md.
fn relatorio_problema(o: &Opts, salvar: bool, nota: &str) -> Res<()> {
    let buf = relatorio_buf();
    let mut w = updcore::BufW::new(&mut buf[..]);
    let pacote = {
        let mut b = [0u8; 256];
        match ulib::read_file("/pacote.txt", &mut b) {
            Some(n) => {
                let t = core::str::from_utf8(&b[..n]).unwrap_or("");
                let mut s = Text::<120>::new();
                let primeira = t.lines().next().unwrap_or("?");
                let commit = t.lines().find_map(|l| l.strip_prefix("commit:")).unwrap_or("?").trim();
                let _ = write!(s, "{} (commit {})", primeira.trim_start_matches("pacote "), commit.split(' ').next().unwrap_or("?"));
                s
            }
            None => {
                let mut s = Text::<120>::new();
                s.push_str("desconhecido (sem /pacote.txt)");
                s
            }
        }
    };
    let (y, mo, d, h, mi, se) = ulib::clock::civil(ulib::clock::now());
    let _ = write!(w, "leanos-relatorio 1\ngerado: {y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{se:02}\npacote: {}\n", pacote.as_str());
    let _ = write!(w, "hardware:\n");
    updcore::redigir(ulib::sysinfo(&mut tmp_buf()[..1024]), &mut Indent::new(&mut w));
    let _ = write!(w, "usb:\n");
    updcore::redigir(ulib::usb_list(&mut tmp_buf()[..1024]), &mut Indent::new(&mut w));
    // ultimo update (guardado em <stage>/ultimo.txt)
    let ult = path(format_args!("{}/ultimo.txt", o.stage));
    let mut b = [0u8; 300];
    let ultimo = if o.stage == "-" { None } else { ulib::read_file(ult.as_str(), &mut b) };
    let _ = write!(w, "ultimo_update: ");
    match ultimo {
        Some(n) => updcore::limpar_nota(core::str::from_utf8(&b[..n]).unwrap_or(""), 280, &mut w),
        None => {
            let _ = write!(w, "(nenhum registrado)");
        }
    }
    let _ = write!(w, "\nnota: ");
    updcore::limpar_nota(nota, 200, &mut w);
    let _ = write!(w, "\nlog (ultimas linhas do kernel, filtradas):\n");
    updcore::redigir(ulib::dmesg(&mut tmp_buf()[..], 40), &mut Indent::new(&mut w));
    let texto = w.as_str();
    println!("----- relatorio (este e o texto exato) -----");
    print!("{texto}");
    println!("----- fim -----");
    if !salvar {
        ulib::logln!("RESULTADO relatorio: so mostrado; nada foi gravado nem enviado. Para salvar: update report-problema salvar [nota=...]");
        return Ok(());
    }
    let (y, mo, d, h, mi, se) = ulib::clock::civil(ulib::clock::now());
    ulib::fs::mkdir("/dados/relatorios");
    let dest = path(format_args!("/dados/relatorios/{y:04}{mo:02}{d:02}-{h:02}{mi:02}{se:02}.txt"));
    if !ulib::fs::write(dest.as_str(), texto.as_bytes()) {
        return Err("nao consegui salvar em /dados/relatorios (a particao DADOS esta montada?)");
    }
    ulib::logln!("RESULTADO relatorio: salvo em {} (nada foi enviado pela rede)", dest.as_str());
    Ok(())
}

/// Escritor que recua cada linha com dois espacos (blocos `hardware:`, `usb:`, `log:`).
struct Indent<'a, 'b>(&'a mut updcore::BufW<'b>, bool);
impl<'a, 'b> Indent<'a, 'b> {
    fn new(w: &'a mut updcore::BufW<'b>) -> Self {
        Indent(w, true)
    }
}
impl core::fmt::Write for Indent<'_, '_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for (i, parte) in s.split('\n').enumerate() {
            if i > 0 {
                self.0.write_str("\n")?;
                self.1 = true;
            }
            if !parte.is_empty() {
                if self.1 {
                    self.0.write_str("  ")?;
                    self.1 = false;
                }
                self.0.write_str(parte)?;
            }
        }
        Ok(())
    }
}

fn run(cmd: &str, o: &Opts) -> Res<()> {
    if !ulib::net::nic_present() {
        return Err("este sistema nao tem placa de rede");
    }
    let t_open = uptime_ms();
    // A init da Ethernet RP1 e do PHY acontece no KERNEL, antes de qualquer app: o uptime em que o app comeca e o teto do tempo ate o link.
    prog(format_args!("rede: app update comecou com uptime {} ms (o kernel ja tinha inicializado a Ethernet/PHY: ver 'link' no dmesg_boot)", t_open));
    let mut net = Net::open()?;
    prog(format_args!("rede: placa aberta pelo app em {} ms", uptime_ms() - t_open));
    run_net(cmd, o, &mut net)
}

/// Numeros do ultimo `run_net` (o autoteste os coloca no resultado.txt).
#[derive(Default, Clone, Copy)]
struct Stats {
    dns_ms: u64,
    manifesto_ms: u64,
    pacote: u32,
    arquivos: u32,
    baixados: u32,
    /// ja estavam no staging (retomada) e conferiram pelo SHA-256: nao precisaram baixar
    reusados: u32,
    bytes: u64,
    ms: u64,
    novos: u32,
    alterados: u32,
    iguais: u32,
    /// por GET, somados: conexao TCP, ate o 1o byte da resposta (latencia do servidor), corpo, e o numero de GETs
    gets: u32,
    conn_ms: u64,
    ttfb_ms: u64,
    corpo_ms: u64,
    verif_ms: u64,
}
static mut STATS: Stats = Stats { dns_ms: 0, manifesto_ms: 0, pacote: 0, arquivos: 0, baixados: 0, reusados: 0, bytes: 0, ms: 0, novos: 0, alterados: 0, iguais: 0, gets: 0, conn_ms: 0, ttfb_ms: 0, corpo_ms: 0, verif_ms: 0 };
#[allow(static_mut_refs)]
fn stats() -> &'static mut Stats {
    unsafe { &mut STATS }
}

/// `update vazao [n=10] [alvo=bin/update] [url=...]`: teste repetivel de REDE (docs/UPDATE_VAZAO.md, 15). Baixa `n` vezes o MESMO blob do
/// manifesto assinado (so em RAM, sem gravar nada: mede rede + smoltcp + hash, sem o disco), cada vez numa conexao nova, e dá por
/// download: KB/s, tempo de conexao, ate o 1o byte, corpo; no fim mediana/quartis/min/max, falhas e o veredito
/// (criterio: mediana >= 500 KB/s e nenhuma falha). O log `perfil` (ae11a68) leva o % dos 4 nucleos por segundo de cada download.
fn vazao(o: &Opts, args: &str) {
    let arg = |k: &str| args.split_whitespace().find_map(|t| t.strip_prefix(k));
    let n = arg("n=").and_then(|v| v.parse::<usize>().ok()).unwrap_or(10).clamp(1, 30);
    let alvo = arg("alvo=").unwrap_or("bin/update");
    let r = Net::open().and_then(|mut net| {
        let t_c = uptime_ms();
        let s = connect(&mut net, o.url.as_str())?;
        let dhcp_dns_ms = uptime_ms() - t_c;
        let mut sig = Text::<160>::new();
        let nm = fetch_manifest(&mut net, &s, o.pub_hex, &mut sig)?;
        let text = core::str::from_utf8(&mani_buf()[..nm]).map_err(|_| "manifesto nao e texto")?;
        let mut sha = Text::<80>::new();
        let mut tam = 0u64;
        for l in text.lines() {
            let mut it = l.split(' ');
            if it.next() == Some("arquivo") {
                let (h, sz, p) = (it.next().unwrap_or(""), it.next().unwrap_or("0"), it.next().unwrap_or(""));
                if p == alvo {
                    sha.push_str(h);
                    tam = sz.parse().unwrap_or(0);
                }
            }
        }
        if sha.as_str().is_empty() || tam == 0 {
            return Err("vazao: o alvo nao esta no manifesto (alvo=caminho)");
        }
        let rel = path(format_args!("blobs/{}", sha.as_str()));
        eco!("vazao: alvo {alvo} ({tam} B), {n} downloads; rede+DNS {dhcp_dns_ms} ms");
        let mut kbs = [0u64; 30];
        let mut falhas = 0usize;
        let mut ok = 0usize;
        for i in 0..n {
            let st0 = *stats();
            let t0 = uptime_ms();
            let mut h = Sha256::new();
            perfil_zera();
            let got = get(&mut net, &s, rel.as_str(), |c| {
                h.update(c);
                perfil_amostra(c.len(), 0);
                true
            });
            let dt = (uptime_ms() - t0).max(1);
            perfil_despeja(alvo);
            let st1 = *stats();
            let mut hs = [0u8; 64];
            match got {
                Ok(t) if t == tam && hex_encode(&h.finish(), &mut hs) == sha.as_str() => {
                    kbs[ok] = tam * 1000 / 1024 / dt;
                    eco!("vazao {}/{n}: {} KB/s ({tam} B em {dt} ms); conexao {} ms, 1o byte {} ms, corpo {} ms", i + 1, kbs[ok], st1.conn_ms - st0.conn_ms, st1.ttfb_ms - st0.ttfb_ms, st1.corpo_ms - st0.corpo_ms);
                    ok += 1;
                }
                Ok(t) => {
                    falhas += 1;
                    eco!("vazao {}/{n}: FALHA tamanho/SHA ({t} B de {tam})", i + 1);
                }
                Err(e) => {
                    falhas += 1;
                    eco!("vazao {}/{n}: FALHA {e} apos {dt} ms", i + 1);
                }
            }
        }
        let v = &mut kbs[..ok];
        v.sort_unstable();
        let (med, q1, q3, mn, mx) = if ok > 0 { (v[ok / 2], v[ok / 4], v[(ok * 3 / 4).min(ok - 1)], v[0], v[ok - 1]) } else { (0, 0, 0, 0, 0) };
        let bom = falhas == 0 && med >= 500;
        resultado(o, format_args!("rede_vazao {}: n={n} ok={ok} falhas={falhas}; mediana {med} KB/s, quartis {q1}-{q3}, min {mn}, max {mx} (alvo {alvo}, {tam} B; criterio: mediana >= 500 KB/s e 0 falha em {n}/{n})", if bom { "OK" } else { "FALHA" }));
        Ok(())
    });
    if let Err(e) = r {
        resultado(o, format_args!("rede_vazao FALHA: {e}"));
    }
}

fn run_net(cmd: &str, o: &Opts, net: &mut Net) -> Res<()> {
    let t_conn = uptime_ms();
    let s = connect(net, o.url.as_str())?;
    stats().dns_ms = uptime_ms() - t_conn;
    passo("manifesto");
    let mut sig = Text::<160>::new();
    let t_man = uptime_ms();
    let n = fetch_manifest(net, &s, o.pub_hex, &mut sig)?;
    stats().manifesto_ms = uptime_ms() - t_man;
    prog(format_args!("manifesto baixado e com assinatura conferida em {} ms", stats().manifesto_ms));
    let text = core::str::from_utf8(&mani_buf()[..n]).map_err(|_| "manifesto nao e texto")?;
    let m = Manifest::parse(text)?;
    let atual = if o.forcar { 0 } else { installed() };
    eco!("OK assinatura: manifesto do pacote #{:04} (commit {}, {} arquivos) confere com a chave publica", m.pacote, m.commit, m.count);
    stats().pacote = m.pacote;
    stats().arquivos = m.count as u32;
    eco!("INFO instalado: #{:04}", atual);
    tela(format_args!("servidor: pacote #{:04} (instalado #{:04})", m.pacote, atual));
    if m.pacote <= atual {
        tela(format_args!("update: em dia, seguindo"));
        resultado(o, format_args!("em dia (o pacote do servidor #{:04} nao e mais novo que o instalado #{:04})", m.pacote, atual));
        EM_DIA.store(true, core::sync::atomic::Ordering::Relaxed);
        return Ok(());
    }
    if cmd == "check" {
        let p = plan(&m, |_| Ok(()))?;
        eco!("INFO mudancas: {} novos, {} alterados, {} iguais; {} bytes a baixar", p.new, p.changed, p.same, p.bytes);
        resultado(o, format_args!("ha o pacote #{:04}; rode `update apply` para baixar", m.pacote));
        return Ok(());
    }
    passo("download");
    tela(format_args!("update: baixando o pacote #{:04} ({} arquivos no manifesto; so baixa o que mudou)", m.pacote, m.count));
    // apply: staging em o.stage (NAO mexe no cartao)
    let blobs = path(format_args!("{}/blobs", o.stage));
    let grava = o.stage != "-";
    if grava {
        ulib::fs::mkdir(o.stage);
        ulib::fs::mkdir(blobs.as_str());
        // pronto.txt some enquanto o staging nao esta completo
        ulib::fs::remove(path(format_args!("{}/pronto.txt", o.stage)).as_str());
    }
    // 1a passada (sem baixar): quantos arquivos/bytes faltam de verdade. O download tem orcamento PROPRIO (o prazo de 60 s vale para
    // rede/DHCP/DNS/manifesto): `prazo_dl=N` segundos (padrao 480), renovado a cada arquivo que termina.
    instalado_carrega(o.pub_hex);
    if GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed) != 0 {
        prazo_define(GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed));
    }
    let t_plano = uptime_ms();
    let pre = plan(&m, |e| {
        if !grava || local_hash(&path(format_args!("{}/blobs/{}", o.stage, fmt_hash(&e.sha).as_str())).as_str(), e.size) != Some(e.sha) {
            DL_ARQ.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            DL_BYTES.fetch_add(e.size, core::sync::atomic::Ordering::Relaxed);
        }
        Ok(())
    })?;
    tela(format_args!(
        "update: pacote #{:04}: {} iguais ao instalado, {} a baixar ({} KB) (plano em {} ms)",
        m.pacote,
        pre.same,
        DL_ARQ.load(core::sync::atomic::Ordering::Relaxed),
        DL_BYTES.load(core::sync::atomic::Ordering::Relaxed) / 1024,
        uptime_ms() - t_plano
    ));
    if GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed) != 0 {
        prazo_define(GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed));
    }
    let t0 = uptime_ms();
    let mut t_prog = t0;
    let mut baixados = 0u32;
    let mut reusados = 0u32;
    let mut bytes_baixados = 0u64;
    let p = plan(&m, |e| {
        let hx = fmt_hash(&e.sha);
        let dest = path(format_args!("{}/{}", blobs.as_str(), hx.as_str()));
        if grava && local_hash(dest.as_str(), e.size) == Some(e.sha) {
            reusados += 1;
            return Ok(()); // ja baixado antes (retomada)
        }
        let sem_range = SEM_RANGE.load(core::sync::atomic::Ordering::Relaxed);
        let partes_ok = sem_range && !SEM_PARTES.load(core::sync::atomic::Ordering::Relaxed);
        if (!sem_range || partes_ok) && e.size > SEG_TAM.load(core::sync::atomic::Ordering::Relaxed) {
            let t_seg = uptime_ms();
            let rel_g = path(format_args!("blobs/{}", hx.as_str()));
            match baixar_segmentado(net, &s, e, rel_g.as_str(), dest.as_str(), grava) {
                Ok(()) => {
                    baixados += 1;
                    bytes_baixados += e.size;
                    DL_FEITO_ARQ.store(baixados, core::sync::atomic::Ordering::Relaxed);
                    prog(format_args!("baixado {} em segmentos em {} ms ({} baixados, {} bytes no total)", e.path, uptime_ms() - t_seg, baixados, bytes_baixados));
                    return Ok(());
                }
                Err(ERR_SEM_RANGE) => {
                    SEM_RANGE.store(true, core::sync::atomic::Ordering::Relaxed);
                    MODO_PARTES.store(true, core::sync::atomic::Ordering::Relaxed);
                    prog(format_args!("servidor sem Range: tentando as partes de 1 MiB (blobs/<sha>.pNNN)"));
                    eco!("INFO servidor sem Range: tentando as partes de 1 MiB (blobs/<sha>.pNNN)");
                    let t_seg = uptime_ms();
                    match baixar_segmentado(net, &s, e, rel_g.as_str(), dest.as_str(), grava) {
                        Ok(()) => {
                            baixados += 1;
                            bytes_baixados += e.size;
                            DL_FEITO_ARQ.store(baixados, core::sync::atomic::Ordering::Relaxed);
                            prog(format_args!("baixado {} em partes de 1 MiB em {} ms ({} baixados, {} bytes no total)", e.path, uptime_ms() - t_seg, baixados, bytes_baixados));
                            eco!("INFO baixado {} em partes de 1 MiB em {} ms", e.path, uptime_ms() - t_seg);
                            return Ok(());
                        }
                        Err(er) if er.contains("404") => {
                            SEM_PARTES.store(true, core::sync::atomic::Ordering::Relaxed);
                            MODO_PARTES.store(false, core::sync::atomic::Ordering::Relaxed);
                            prog(format_args!("servidor sem as partes: baixando arquivos grandes de uma vez"));
                            eco!("INFO servidor sem as partes: baixando arquivos grandes de uma vez");
                        }
                        Err(er) => {
                            ulib::logln!("FALHA {}: {}", e.path, er);
                            return Err(er);
                        }
                    }
                }
                Err(er) => {
                    ulib::logln!("FALHA {}: {}", e.path, er);
                    return Err(er);
                }
            }
        }
        let n_ind = DL_FEITO_ARQ.load(core::sync::atomic::Ordering::Relaxed) + 1;
        let n_tot = DL_ARQ.load(core::sync::atomic::Ordering::Relaxed);
        // Ate 3 tentativas do ARQUIVO inteiro (o Worker nao serve Range): servidor que para de enviar, conexao que nao abre ou fecha sem
        // cabecalho nao derrubam a instalacao na 1a; cada tentativa recomeca o arquivo do zero (escrita e hash novos) e espera 2 s.
        let rel = path(format_args!("blobs/{}", hx.as_str()));
        let t_arq = uptime_ms();
        let st0 = *stats();
        let mut tent_arq = 0u32;
        let (mut w, got, mut h) = loop {
            let mut w = if grava {
                ulib::fs::remove(dest.as_str());
                Some(ulib::fs::Writer::begin(dest.as_str(), e.size).ok_or_else(|| {
                    flog(format_args!("blob {n_ind}/{n_tot} {}: gravar em staging FALHOU (nao criou o arquivo de {} B: pasta/espaco?)", e.path, e.size));
                    "nao consegui criar o arquivo de staging (pasta/espaco?)"
                })?)
            } else {
                None
            };
            let mut h = Sha256::new();
            if e.size >= 65536 {
                prog(format_args!("baixando {} ({} bytes){}", e.path, e.size, if tent_arq > 0 { " [nova tentativa]" } else { "" }));
            }
            flog(format_args!("blob {n_ind}/{n_tot} {} ({} B): baixando (tentativa {} de 3)", e.path, e.size, tent_arq + 1));
            perfil_zera();
            let got = get(net, &s, rel.as_str(), |c| {
                h.update(c);
                let t = uptime_ms();
                let ok = w.as_mut().is_none_or(|w| w.write(c));
                perfil_amostra(c.len(), uptime_ms() - t);
                ok
            });
            if let Err(er) = &got {
                if tent_arq < 2 && retentavel(er) && !prazo_estourou() {
                    if let Some(w) = w.take() {
                        w.abort();
                    }
                    tent_arq += 1;
                    flog(format_args!("blob {n_ind}/{n_tot} {}: {er}; nova tentativa {} de 3 em 2 s", e.path, tent_arq + 1));
                    prog(format_args!("{}: {er}; nova tentativa {} de 3", e.path, tent_arq + 1));
                    eco!("AVISO {}: {er}; nova tentativa {} de 3", e.path, tent_arq + 1);
                    ulib::sleep(2000);
                    continue;
                }
            }
            break (w, got, h);
        };
        if e.size >= 65536 {
            perfil_despeja(e.path);
        }
        match got {
            Ok(total) if total == e.size && h.finish() == e.sha => {
                if w.take().is_some_and(|w| !w.finish()) {
                    flog(format_args!("blob {n_ind}/{n_tot} {}: gravar em staging FALHOU ao concluir", e.path));
                    return Err("falha ao concluir o arquivo de staging");
                }
            }
            Ok(total) => {
                if let Some(w) = w.take() {
                    w.abort();
                }
                flog(format_args!("blob {n_ind}/{n_tot} {}: verificar SHA/tamanho FALHOU (recebidos {total} B, esperados {} B; SHA {})", e.path, e.size, if total == e.size { "diferente" } else { "nao calculado" }));
                ulib::logln!("FALHA {}: tamanho ou SHA-256 diferente do manifesto", e.path);
                return Err("arquivo baixado nao confere com o manifesto: descartado");
            }
            Err(er) => {
                if let Some(w) = w.take() {
                    w.abort();
                }
                flog(format_args!("blob {n_ind}/{n_tot} {}: FALHOU: {er}", e.path));
                ulib::logln!("FALHA {}: {}", e.path, er);
                return Err(er);
            }
        }
        flog(format_args!("blob {n_ind}/{n_tot} {}: ok, verificado, gravado no staging", e.path));
        baixados += 1;
        bytes_baixados += e.size;
        DL_FEITO_ARQ.store(baixados, core::sync::atomic::Ordering::Relaxed);
        DL_FEITO_BYTES.store(bytes_baixados, core::sync::atomic::Ordering::Relaxed);
        {
            // vazao deste arquivo: conexao TCP, ate o 1o byte (servidor/Worker) e corpo (rede + gravacao no /dados)
            let st1 = *stats();
            let (cn, tt, cp) = (st1.conn_ms - st0.conn_ms, st1.ttfb_ms - st0.ttfb_ms, st1.corpo_ms - st0.corpo_ms);
            if e.size >= 65536 {
                prog(format_args!("baixado {} em {} ms: conexao {} ms, 1o byte {} ms, corpo {} ms = {} KB/s ({} baixados, {} bytes no total)", e.path, uptime_ms() - t_arq, cn, tt, cp, e.size * 1000 / 1024 / cp.max(1), baixados, bytes_baixados));
            }
        }
        // novo orcamento a cada arquivo concluido: o download so estoura se parar de AVANCAR (cada tentativa deixa o staging maior)
        if GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed) != 0 {
            prazo_define(GRACIOSO_DL.load(core::sync::atomic::Ordering::Relaxed).min(120));
        }
        if uptime_ms() - t_prog >= 10_000 {
            t_prog = uptime_ms();
            let tot = DL_BYTES.load(core::sync::atomic::Ordering::Relaxed).max(1);
            let kbs = bytes_baixados * 1000 / 1024 / (uptime_ms() - t0).max(1);
            tela(format_args!("update: baixando {}/{} arquivos, {}/{} KB ({} KB/s)", baixados, DL_ARQ.load(core::sync::atomic::Ordering::Relaxed), bytes_baixados / 1024, tot / 1024, kbs));
        }
        eco!("OK baixado {} ({} bytes)", e.path, e.size);
        Ok(())
    })?;
    {
        let st = stats();
        st.baixados = baixados;
        st.reusados = reusados;
        st.bytes = bytes_baixados;
        st.ms = uptime_ms() - t0;
        st.novos = p.new as u32;
        st.alterados = p.changed as u32;
        st.iguais = p.same as u32;
    }
    if !grava {
        let ms = uptime_ms() - t0;
        eco!("INFO mudancas: {} novos, {} alterados, {} iguais", p.new, p.changed, p.same);
        eco!("INFO baixados: {} arquivos, {} bytes em {} ms", baixados, bytes_baixados, ms);
        resultado(o, format_args!("pacote #{:04} baixado e conferido (dry-run: nada foi gravado)", m.pacote));
        return Ok(());
    }
    ulib::fs::remove(path(format_args!("{}/manifest.txt", o.stage)).as_str());
    ulib::fs::remove(path(format_args!("{}/manifest.sig", o.stage)).as_str());
    // O manifesto passou de 60 KiB (62.647 bytes no #0369) e `ulib::fs::write` aceita ate 60 KiB por chamada: grava em pedacos.
    if !grava_grande(path(format_args!("{}/manifest.txt", o.stage)).as_str(), text.as_bytes())
        || !ulib::fs::write(path(format_args!("{}/manifest.sig", o.stage)).as_str(), sig.as_str().as_bytes())
    {
        flog(format_args!("gravar manifesto no staging FALHOU ({} bytes; espaco/pasta?)", text.len()));
        return Err("nao consegui gravar o manifesto no staging");
    }
    let pronto = path(format_args!("pacote {}\n", m.pacote));
    if !ulib::fs::write(path(format_args!("{}/pronto.txt", o.stage)).as_str(), pronto.as_str().as_bytes()) {
        return Err("nao consegui gravar pronto.txt");
    }
    let ms = uptime_ms() - t0;
    eco!("INFO mudancas: {} novos, {} alterados, {} iguais", p.new, p.changed, p.same);
    eco!("INFO baixados: {} arquivos, {} bytes em {} ms", baixados, bytes_baixados, ms);
    resultado(o, format_args!("pacote #{:04} baixado e conferido no staging (o cartao NAO foi alterado; a troca e a fase 3)", m.pacote));
    Ok(())
}

// ------------------------------------------------------------------ autoteste (docs/TESTES.md, sessao `update`)

/// Linhas do resultado.txt: `OK nome: detalhe`, `FALHA ...`, `INFO ...`, `MANUAL ...`.
struct Rel {
    corpo: Text<6000>,
    ok: u32,
    falha: u32,
}
impl Rel {
    fn linha(&mut self, tipo: &str, nome: &str, a: core::fmt::Arguments) {
        let mut t = Text::<760>::new();
        let _ = write!(t, "{tipo} {nome}");
        let mut d = Text::<700>::new();
        let _ = d.write_fmt(a);
        if !d.as_str().is_empty() {
            let _ = write!(t, ": {}", d.as_str());
        }
        if tipo == "FALHA" {
            ulib::logln!("{}", t.as_str());
        } else {
            eco!("{}", t.as_str());
        }
        self.corpo.push_str(t.as_str());
        self.corpo.push_str("\n");
    }
    fn ok(&mut self, n: &str, a: core::fmt::Arguments) {
        self.ok += 1;
        self.linha("OK", n, a);
    }
    fn falha(&mut self, n: &str, a: core::fmt::Arguments) {
        self.falha += 1;
        self.linha("FALHA", n, a);
    }
    fn info(&mut self, n: &str, a: core::fmt::Arguments) {
        self.linha("INFO", n, a);
    }
    fn manual(&mut self, n: &str, a: core::fmt::Arguments) {
        self.linha("MANUAL", n, a);
    }
}

fn kv<'a>(info: &'a str, key: &str) -> Option<&'a str> {
    info.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
}

/// `update selftest <pasta> [url=...]`: contra o servidor real, sem gravar nada no cartao (`stage=-`, `forcar`):
/// rede (placa/link/DHCP/gateway/DNS), manifesto assinado, download com SHA-256 conferido. Sem cabo/DHCP/internet o que
/// falta vira MANUAL/INFO, nunca FALHA. Grava `<pasta>/resultado.txt` e `<pasta>/info.txt`.
fn selftest(dir: &str, o: &Opts) {
    let t0 = uptime_ms();
    let mut r = Rel { corpo: Text::new(), ok: 0, falha: 0 };
    let mut info_txt = Text::<1024>::new();
    'run: {
        if o.url.as_str().is_empty() {
            r.falha("servidor", format_args!("sem url (use url=host/prefixo ou /update.cfg)"));
            break 'run;
        }
        r.info("servidor", format_args!("http://{}", o.url.as_str().trim_start_matches("http://")));
        if !ulib::net::nic_present() {
            r.manual("placa", format_args!("este sistema nao tem placa de rede (QEMU virt sem -Net?)"));
            break 'run;
        }
        let mut net = match Net::open() {
            Ok(n) => n,
            Err(e) => {
                r.falha("net_open", format_args!("{e}"));
                break 'run;
            }
        };
        // link + DHCP (ate 20 s)
        let t_dhcp = uptime_ms();
        let configurou = wait(&mut net, 20_000, |n| n.configured());
        let mut b = [0u8; 1024];
        let inf = net.info(&mut b);
        let _ = info_txt.write_str(inf);
        r.info("placa", format_args!("{}", kv(inf, "placa").unwrap_or("?")));
        r.info("eth", format_args!("{}", kv(inf, "eth").unwrap_or("(sem driver eth)")));
        if !configurou {
            r.info("dhcp", format_args!("sem IP em 20 s"));
            r.manual("rede", format_args!("sem link/DHCP: ligue o cabo do Pi ao switch/roteador com DHCP e rode de novo (nao e falha do update)"));
            break 'run;
        }
        r.ok("dhcp", format_args!("{} ms", uptime_ms() - t_dhcp));
        r.info("ip", format_args!("{} ({})", kv(inf, "ip").unwrap_or("?"), kv(inf, "ip_origem").unwrap_or("?")));
        r.info("gateway", format_args!("{}", kv(inf, "gw").unwrap_or("(nenhum)")));
        r.info("dns_servidor", format_args!("{}", kv(inf, "dns").unwrap_or("(nenhum)")));
        // 1) update check (DNS + TCP + manifesto + assinatura)
        let oc = Opts { url: o.url, stage: "-", pub_hex: o.pub_hex, forcar: true, grava: false };
        *stats() = Stats::default();
        match run_net("check", &oc, &mut net) {
            Ok(()) => {
                let st = *stats();
                r.ok("dns_e_conexao", format_args!("{} ms", st.dns_ms));
                r.info("manifesto_gets", format_args!("{} GETs: conexao {} ms, 1o byte {} ms, corpo {} ms; verificacao Ed25519 {} ms", st.gets, st.conn_ms, st.ttfb_ms, st.corpo_ms, st.verif_ms));
                r.ok("manifesto_assinado", format_args!("pacote #{:04}, {} arquivos, {} ms (Ed25519 confere com a chave embutida)", st.pacote, st.arquivos, st.manifesto_ms));
            }
            Err(e) => {
                let st = *stats();
                if st.pacote == 0 && (e.contains("DNS") || e.contains("TCP") || e.contains("conexao") || e.contains("servidor")) {
                    r.manual("internet", format_args!("{e} (sem internet ou servidor fora do ar; nao e falha do update)"));
                } else {
                    r.falha("update_check", format_args!("{e}"));
                }
                break 'run;
            }
        }
        // 2) update apply stage=- (baixa tudo, confere o SHA-256 de cada arquivo; nada e gravado)
        *stats() = Stats::default();
        match run_net("apply", &oc, &mut net) {
            Ok(()) => {
                let st = *stats();
                if st.baixados == st.arquivos && st.baixados > 0 {
                    r.ok("download_sha256", format_args!("{} arquivos, {} bytes, SHA-256 de todos conferido", st.baixados, st.bytes));
                } else {
                    r.falha("download_sha256", format_args!("baixou {} de {} arquivos", st.baixados, st.arquivos));
                }
                let kbs = if st.ms > 0 { st.bytes * 1000 / 1024 / st.ms } else { 0 };
                r.info("download_tempo", format_args!("{} ms ({} KiB/s)", st.ms, kbs));
                r.info("latencia_por_get", format_args!("{} GETs: conexao {} ms, 1o byte (servidor) {} ms, corpo {} ms (somas)", st.gets, st.conn_ms, st.ttfb_ms, st.corpo_ms));
                r.info("mudancas", format_args!("{} novos, {} alterados, {} iguais (contra o cartao)", st.novos, st.alterados, st.iguais));
            }
            Err(e) => r.falha("update_apply", format_args!("{e}")),
        }
        if !o.grava {
            r.info("cartao", format_args!("nada foi gravado (stage=-)"));
            break 'run;
        }
        // 3) apply REAL no staging (so a particao DADOS; o cartao FAT nao e tocado): grava, confere, retoma e relata
        let og = Opts { url: o.url, stage: o.stage, pub_hex: o.pub_hex, forcar: true, grava: true };
        *stats() = Stats::default();
        match run_net("apply", &og, &mut net) {
            Ok(()) => {
                let st = *stats();
                // staging de uma rodada anterior (2o `source /testes.sh`) conta como reaproveitado, nao como falha
                if st.baixados + st.reusados == st.arquivos && st.arquivos > 0 {
                    r.ok("apply_real", format_args!("{} arquivos no staging ({} baixados, {} reaproveitados da rodada anterior, {} bytes) em {} ms", st.arquivos, st.baixados, st.reusados, st.bytes, st.ms));
                } else {
                    r.falha("apply_real", format_args!("baixou {} e reaproveitou {} de {} arquivos", st.baixados, st.reusados, st.arquivos));
                }
                let mut b = [0u8; 64];
                let pr = path(format_args!("{}/pronto.txt", o.stage));
                match ulib::read_file(pr.as_str(), &mut b) {
                    Some(n) if core::str::from_utf8(&b[..n]).unwrap_or("").starts_with("pacote ") => r.ok("pronto_txt", format_args!("{}", core::str::from_utf8(&b[..n]).unwrap_or("").trim())),
                    _ => r.falha("pronto_txt", format_args!("pronto.txt ausente ou ilegivel em {}", o.stage)),
                }
                // ultimo.txt tem de sobreviver ao filtro de privacidade (C-01)
                let mut ub = [0u8; 300];
                let ult = path(format_args!("{}/ultimo.txt", o.stage));
                match ulib::read_file(ult.as_str(), &mut ub) {
                    Some(n) => {
                        let mut out = [0u8; 320];
                        let mut w = updcore::BufW::new(&mut out);
                        updcore::limpar_nota(core::str::from_utf8(&ub[..n]).unwrap_or(""), 280, &mut w);
                        if w.as_str().contains("RESULTADO update: pacote") {
                            r.ok("ultimo_update_c01", format_args!("sobrevive ao filtro: {}", w.as_str().trim()));
                        } else {
                            r.falha("ultimo_update_c01", format_args!("o filtro de privacidade descartou o ultimo.txt (C-01 de volta?)"));
                        }
                    }
                    None => r.falha("ultimo_update_c01", format_args!("ultimo.txt nao foi gravado")),
                }
            }
            Err(e) => r.falha("apply_real", format_args!("{e}")),
        }
        // 4) segundo apply: retomada (tudo ja esta no staging e confere pelo hash; nao baixa nada)
        *stats() = Stats::default();
        match run_net("apply", &og, &mut net) {
            Ok(()) => {
                let st = *stats();
                if st.baixados == 0 {
                    r.ok("retomada", format_args!("segundo apply nao baixou nada (staging conferido pelo SHA-256)"));
                } else {
                    r.falha("retomada", format_args!("baixou {} arquivos de novo", st.baixados));
                }
            }
            Err(e) => r.falha("retomada", format_args!("{e}")),
        }
        r.info("cartao", format_args!("FAT intocada; staging em {} (particao DADOS)", o.stage));
    }
    let veredito = if r.falha == 0 && r.ok > 0 { "OK" } else if r.ok > 0 { "PARCIAL" } else if r.falha == 0 { "PARCIAL" } else { "FALHA" };
    let mut out = Text::<3400>::new();
    let _ = write!(out, "RESULTADO update {veredito} {}/{}\n{}", r.ok, r.ok + r.falha, r.corpo.as_str());
    let _ = write!(out, "INFO duracao: {} ms\n", uptime_ms() - t0);
    ulib::logln!("[selftest update] RESULTADO update {veredito} {}/{}", r.ok, r.ok + r.falha);
    ulib::fs::mkdir(dir);
    let p = path(format_args!("{dir}/resultado.txt"));
    if !ulib::fs::write(p.as_str(), out.as_str().as_bytes()) {
        ulib::logln!("[selftest update] nao foi possivel gravar {} (sem cartao ou pasta inexistente)", p.as_str());
    }
    let p2 = path(format_args!("{dir}/info.txt"));
    ulib::fs::write(p2.as_str(), info_txt.as_str().as_bytes());
}

/// `update tryboot-teste <pasta>`: prova INOFENSIVA do mecanismo A/B (docs/UPDATE.md, fase 3, etapa 2a), em duas rodadas.
/// Rodada 1: grava `/tryboot.txt` (copia do `/config.txt`: MESMO kernel, nada muda) e reinicia com o flag tryboot.
/// Rodada 2 (depois do reinicio): confere que o firmware subiu em tryboot, apaga o `/tryboot.txt` e fecha o resultado.
/// Se o flag nao pegar, a rodada 2 diz FALHA. Em qualquer caso o proximo boot volta ao `config.txt` (o flag vale uma vez).
fn tryboot_teste(dir: &str) {
    const EST: &str = "/dados/update/tryboot-estado.txt";
    let mut sb = [0u8; 2048];
    let em_tryboot = ulib::sysinfo(&mut sb).contains("Tryboot   : sim");
    let mut eb = [0u8; 64];
    let pendente = ulib::read_file(EST, &mut eb).is_some();
    let mut r = Rel { corpo: Text::new(), ok: 0, falha: 0 };
    let mut reiniciar = false;
    if em_tryboot {
        if !pendente {
            r.info("tryboot", format_args!("este boot veio em tryboot sem teste pendente (limpando o que sobrou)"));
        }
        ulib::fs::remove("/tryboot.txt");
        ulib::fs::remove(EST);
        r.ok("tryboot_flag", format_args!("o firmware subiu com o flag tryboot (Tryboot: sim no sysinfo; /chosen/bootloader/tryboot)"));
        let mut t = [0u8; 8];
        if ulib::read_file("/tryboot.txt", &mut t).is_none() {
            r.ok("tryboot_txt_removido", format_args!("/tryboot.txt apagado: o proximo boot volta ao config.txt"));
        } else {
            r.falha("tryboot_txt_removido", format_args!("nao consegui apagar /tryboot.txt"));
        }
        r.info("proximo_boot", format_args!("o flag vale uma vez; um novo reinicio usa o config.txt"));
    } else if pendente {
        ulib::fs::remove("/tryboot.txt");
        ulib::fs::remove(EST);
        r.falha("tryboot_flag", format_args!("reiniciei com o flag e este boot NAO veio em tryboot (firmware ignorou o flag, o tag do mailbox falhou ou o reinicio o apagou); /tryboot.txt removido"));
    } else {
        static mut CFG: [u8; 4096] = [0; 4096];
        #[allow(static_mut_refs)]
        let cfg = unsafe { &mut CFG };
        match ulib::read_file("/config.txt", &mut cfg[..4000]) {
            None => r.falha("config_txt", format_args!("nao consegui ler /config.txt da FAT")),
            Some(n) => {
                let mut tb = Text::<4300>::new();
                let _ = write!(tb, "{}
# tryboot-teste do update: copia do config.txt (mesmo kernel; nada muda)
", core::str::from_utf8(&cfg[..n]).unwrap_or(""));
                ulib::fs::remove("/tryboot.txt");
                ulib::fs::mkdir("/dados/update");
                let gravou = ulib::fs::write("/tryboot.txt", tb.as_str().as_bytes());
                let mut rb = [0u8; 8];
                if gravou && ulib::read_file("/tryboot.txt", &mut rb).is_some() {
                    r.ok("tryboot_txt_gravado", format_args!("/tryboot.txt ({} bytes) = config.txt + comentario; mesmo kernel", tb.as_str().len()));
                    if ulib::fs::write(EST, b"fase1
") {
                        r.manual("reinicio", format_args!("reiniciando em 5 s com o flag tryboot; depois rode `source /testes.sh` de novo (fase 2 confere o resultado)"));
                        reiniciar = true;
                    } else {
                        ulib::fs::remove("/tryboot.txt");
                        r.falha("estado", format_args!("nao consegui gravar o estado em /dados/update (DADOS montada?); nao reiniciei"));
                    }
                } else {
                    ulib::fs::remove("/tryboot.txt");
                    r.falha("tryboot_txt_gravado", format_args!("nao consegui gravar /tryboot.txt na FAT"));
                }
            }
        }
    }
    let veredito = if r.falha > 0 { "FALHA" } else if reiniciar { "PARCIAL" } else { "OK" };
    let mut out = Text::<1200>::new();
    let _ = write!(out, "RESULTADO update_tryboot {veredito} {}/{}
{}", r.ok, r.ok + r.falha, r.corpo.as_str());
    ulib::logln!("[tryboot-teste] RESULTADO update_tryboot {veredito} {}/{}", r.ok, r.ok + r.falha);
    ulib::fs::mkdir(dir);
    let p = path(format_args!("{dir}/resultado.txt"));
    ulib::fs::write(p.as_str(), out.as_str().as_bytes());
    if reiniciar {
        ulib::sleep(5000);
        ulib::reboot_tryboot();
    }
}

// ------------------------------------------------------------------ fase 3, etapa 2b: instalacao A/B no cartao (FAT)
// A maquina de estados fica em `updcore::ab` (testada no PC, com queda de energia em cada passo); aqui so ficam o acesso ao
// cartao e a ligacao com o staging verificado. Este e o UNICO codigo (alem do sd-install.ps1 no PC) que grava a FAT.

/// Diario de progresso dos testes `ab-ciclo` e `hash-medida`: uma linha por etapa, com `uptime_ms`, ACUMULADO entre as rodadas (e reinicios) em
/// `/dados/update/progresso-acum.txt` (fora da pasta do teste: o runner move a pasta para `.ant` a cada `source /testes.sh`) e copiado inteiro
/// para `<pasta do teste>/progresso.txt` a cada linha. O `resultado.txt` so sai no fim da rodada; se o roteiro for cortado por tempo, e por
/// aqui que se ve ate onde chegou. `PROG_DIR` vazio = desligado. O passo 0 do ciclo (e o `hash-medida`) recomecam o acumulado.
const PROG_ACUM: &str = "/dados/update/progresso-acum.txt";
static mut PROG_DIR: Text<300> = Text::new();
static mut PBUF: [u8; 12288] = [0; 12288];
/// Tempo total gasto em hashes de arquivo grande da FAT neste processo (vai para a linha `duracao` do resultado).
static HASH_MS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Mensagem de etapa: no diario (`prog`, com o uptime em ms) e, no `auto`/`autoboot`, na tela como `[hh:mm:ss] ...`.
fn tela(a: core::fmt::Arguments) {
    if TELA.load(core::sync::atomic::Ordering::Relaxed) {
        let s = ulib::uptime_ms() / 1000;
        println!("[{:02}:{:02}:{:02}] {}", s / 3600, (s / 60) % 60, s % 60, a);
    }
    prog(a);
}

#[allow(static_mut_refs)]
fn prog(a: core::fmt::Arguments) {
    let dir = unsafe { PROG_DIR.as_str() };
    if dir.is_empty() {
        return;
    }
    let buf = unsafe { &mut PBUF };
    let mut n = ulib::read_file(PROG_ACUM, &mut buf[..11000]).unwrap_or(0);
    if n > 10000 {
        // muito longo: guarda so a metade final (a partir de uma quebra de linha)
        let ini = buf[..n].iter().enumerate().skip(n - 5000).find(|p| *p.1 == b'\n').map(|p| p.0 + 1).unwrap_or(n - 5000);
        buf.copy_within(ini..n, 0);
        n -= ini;
    }
    let mut l = Text::<800>::new();
    let _ = core::fmt::write(&mut l, format_args!("{} ms: ", ulib::uptime_ms()));
    let _ = core::fmt::write(&mut l, a);
    l.push_str("\n");
    let b = l.as_str().as_bytes();
    buf[n..n + b.len()].copy_from_slice(b);
    n += b.len();
    ulib::fs::mkdir("/dados/update");
    ulib::fs::write(PROG_ACUM, &buf[..n]);
    ulib::fs::mkdir(dir); // a pasta do teste pode ainda nao existir (o progresso vem antes do resultado.txt)
    let p = path(format_args!("{dir}/progresso.txt"));
    ulib::fs::write(p.as_str(), &buf[..n]);
}

/// A FAT do cartao pelo `ulib::fs` (caminhos minusculos, como manda o CLAUDE.md).
struct CartaoFs;

impl updcore::ab::Fs for CartaoFs {
    fn existe(&self, p: &str) -> bool {
        ulib::fs::stat(p).is_some()
    }
    fn ler(&self, p: &str, buf: &mut [u8]) -> Option<usize> {
        ulib::read_file(p, buf)
    }
    fn gravar(&mut self, p: &str, d: &[u8]) -> bool {
        ulib::fs::write(p, d)
    }
    fn remover(&mut self, p: &str) -> bool {
        ulib::fs::remove(p)
    }
    fn renomear(&mut self, de: &str, para: &str) -> bool {
        ulib::fs::rename(de, para)
    }
    fn copiar_conferido(&mut self, origem: &str, destino: &str, tam: u64, sha: &[u8; 32]) -> bool {
        let Some(mut r) = ulib::fs::Reader::open(origem) else { return false };
        if r.size() != tam {
            return false;
        }
        ulib::fs::remove(destino);
        if !destino.starts_with("/dados") {
            // A gravacao em etapas (Writer) so existe no /dados; na FAT de boot o kernel copia o arquivo inteiro de uma vez
            // (ate 16 MiB, de sobra para o kernel). Foi isto que o #0186 mostrou: sem esse ramo o kernel no slot B nao era gravado.
            prog(format_args!("copia FAT: {tam} bytes {origem} -> {destino}"));
            if !ulib::fs::copy(origem, destino) {
                prog(format_args!("copia FAT falhou"));
                return false;
            }
            prog(format_args!("copia FAT feita; conferindo o hash"));
            let ok = local_hash(destino, tam) == Some(*sha);
            if !ok {
                ulib::fs::remove(destino);
            }
            prog(format_args!("hash {}", if ok { "confere" } else { "DIFERENTE (arquivo removido)" }));
            return ok;
        }
        let Some(mut w) = ulib::fs::Writer::begin(destino, tam) else { return false };
        let chunk = chunk_buf();
        loop {
            match r.read(&mut chunk[..]) {
                Some(0) => break,
                Some(n) => {
                    if !w.write(&chunk[..n]) {
                        w.abort();
                        return false;
                    }
                }
                None => {
                    w.abort();
                    return false;
                }
            }
        }
        if !w.finish() {
            return false;
        }
        if local_hash(destino, tam) == Some(*sha) {
            true
        } else {
            ulib::fs::remove(destino);
            false
        }
    }
    fn hash_de(&self, p: &str, tam: u64) -> Option<[u8; 32]> {
        local_hash(p, tam)
    }
}

/// (este boot veio em tryboot?, linha de comando do kernel) segundo o sysinfo.
fn boot_atual() -> (bool, Text<512>) {
    let mut sb = [0u8; 2048];
    let info = ulib::sysinfo(&mut sb);
    let tb = info.contains("Tryboot   : sim");
    let mut ba = Text::<512>::new();
    if let Some(l) = info.lines().find_map(|l| l.strip_prefix("Bootargs  : ")) {
        ba.push_str(l.trim());
    }
    (tb, ba)
}

/// Le o manifesto e a assinatura do staging, confere a ASSINATURA e devolve o manifesto. O texto fica no buffer `mani_buf`.
fn staging_manifesto<'a>(o: &Opts) -> Res<Manifest<'a>> {
    let buf = mani_buf();
    let n = ulib::read_file(path(format_args!("{}/manifest.txt", o.stage)).as_str(), &mut buf[..]).ok_or("staging sem manifest.txt (rode `update apply` antes)")?;
    let mut sb = [0u8; 160];
    let m = ulib::read_file(path(format_args!("{}/manifest.sig", o.stage)).as_str(), &mut sb).ok_or("staging sem manifest.sig")?;
    let sig = core::str::from_utf8(&sb[..m]).map_err(|_| "assinatura nao e texto")?.trim();
    if !updcore::verify_manifest(&buf[..n], sig, o.pub_hex) {
        return Err("ASSINATURA DO MANIFESTO DO STAGING INVALIDA: nada sera instalado");
    }
    let text: &'a str = core::str::from_utf8(&buf[..n]).map_err(|_| "manifesto nao e texto")?;
    Manifest::parse(text)
}

fn blob_path(o: &Opts, e: &Entry) -> Path {
    path(format_args!("{}/blobs/{}", o.stage, fmt_hash(&e.sha).as_str()))
}

/// Arquivos que o `update` NAO instala no lugar (kernel pelo A/B, `config.txt` so pelo PC, imagem do rig) e o que fica por ultimo.
fn so_pelo_ab(p: &str) -> bool {
    matches!(p, "leanos.img" | "leanos-rig.img" | "config.txt" | "pacote.txt")
}

/// Staging COMPLETO: pronto.txt do mesmo pacote e, para cada arquivo, o blob confere o SHA-256 (ou o cartao ja tem o arquivo igual).
fn staging_completo(o: &Opts, m: &Manifest) -> Res<()> {
    let mut b = [0u8; 64];
    let n = ulib::read_file(path(format_args!("{}/pronto.txt", o.stage)).as_str(), &mut b).ok_or("staging sem pronto.txt (download incompleto)")?;
    let pr = core::str::from_utf8(&b[..n]).unwrap_or("");
    if pr.trim() != path(format_args!("pacote {}", m.pacote)).as_str() {
        return Err("pronto.txt de outro pacote que o manifesto do staging");
    }
    let ativo = updcore::ab::slot_ativo(&CartaoFs);
    for e in m.entries() {
        let e = e?;
        let no_staging = local_hash(blob_path(o, &e).as_str(), e.size) == Some(e.sha);
        let local = if e.path == "leanos.img" { Path::from_str(ativo.kernel()) } else { path(format_args!("/{}", e.path)) };
        let no_cartao = local_hash(local.as_str(), e.size) == Some(e.sha);
        if !no_staging && !no_cartao {
            ulib::logln!("FALHA staging: {} nao esta no staging com o SHA-256 certo", e.path);
            return Err("staging incompleto ou corrompido");
        }
    }
    Ok(())
}

fn mkdir_pais(p: &str) {
    // p = "/testes/a/b.sh": cria /testes e /testes/a
    let mut acc = Path::new();
    let mut it = p.trim_start_matches('/').split('/').peekable();
    while let Some(parte) = it.next() {
        if it.peek().is_none() {
            break;
        }
        let _ = write!(acc, "/{parte}");
        ulib::fs::mkdir(acc.as_str());
    }
}

/// Instala os arquivos do sistema do manifesto (bin/, lib/, plugins, testes...) por arquivo temporario + rename, `bin/update`
/// por ULTIMO, depois remove o que um pacote ANTERIOR assinado instalou e o novo nao tem (so bin/ e lib/), grava o manifesto
/// instalado e por fim o `pacote.txt`. Devolve quantos arquivos trocou. Pode ser repetido (retomada).
fn instalar_pacote(o: &Opts, m: &Manifest) -> Res<u32> {
    let mut fs = CartaoFs;
    let mut trocados = 0u32;
    for ultimo_passo in [false, true] {
        for e in m.entries() {
            let e = e?;
            if so_pelo_ab(e.path) || (e.path == "bin/update") != ultimo_passo {
                continue;
            }
            let dest = path(format_args!("/{}", e.path));
            if local_hash(dest.as_str(), e.size) == Some(e.sha) {
                continue;
            }
            mkdir_pais(dest.as_str());
            let blob = blob_path(o, &e);
            match updcore::ab::instalar_arquivo(&mut fs, blob.as_str(), dest.as_str(), e.size, &e.sha) {
                Ok(true) => {
                    trocados += 1;
                    eco!("OK instalado /{} ({} bytes)", e.path, e.size);
                }
                Ok(false) => {}
                Err(_) => {
                    ulib::logln!("FALHA ao instalar /{}", e.path);
                    return Err("falha ao instalar um arquivo (o kernel e o boot nao dependem dele; rode de novo)");
                }
            }
        }
    }
    // remocao do que um pacote anterior instalou: so bin/ e lib/, e so se o manifesto ANTIGO estiver assinado
    remover_obsoletos(o, m);
    // manifesto instalado (para a proxima remocao) e, por ultimo, o pacote.txt
    let (txt, sig) = (path(format_args!("{}/manifest.txt", o.stage)), path(format_args!("{}/manifest.sig", o.stage)));
    let mut sb = [0u8; 160];
    if let (Some(n), Some(k)) = (ulib::read_file(txt.as_str(), mani_buf()), ulib::read_file(sig.as_str(), &mut sb)) {
        ulib::fs::write("/instalado.sig", &sb[..k]);
        grava_grande("/instalado.txt", &mani_buf()[..n]);
    }
    for e in m.entries() {
        let e = e?;
        if e.path == "pacote.txt" && local_hash("/pacote.txt", e.size) != Some(e.sha) {
            let blob = blob_path(o, &e);
            if updcore::ab::instalar_arquivo(&mut fs, blob.as_str(), "/pacote.txt", e.size, &e.sha).is_err() {
                return Err("falha ao gravar /pacote.txt");
            }
        }
    }
    Ok(trocados)
}

fn remover_obsoletos(o: &Opts, novo: &Manifest) {
    static mut ANT: [u8; MANI_MAX] = [0; MANI_MAX];
    #[allow(static_mut_refs)]
    let ant = unsafe { &mut ANT };
    let Some(n) = ulib::read_file("/instalado.txt", &mut ant[..]) else { return };
    let mut sb = [0u8; 160];
    let Some(k) = ulib::read_file("/instalado.sig", &mut sb) else { return };
    let sig = core::str::from_utf8(&sb[..k]).unwrap_or("").trim();
    if !updcore::verify_manifest(&ant[..n], sig, o.pub_hex) {
        eco!("INFO obsoletos: manifesto instalado antes sem assinatura valida; nada removido");
        return;
    }
    let Ok(texto) = core::str::from_utf8(&ant[..n]) else { return };
    let Ok(velho) = Manifest::parse(texto) else { return };
    for e in velho.entries().flatten() {
        let area = e.path.starts_with("bin/") || e.path.starts_with("lib/");
        if !area || novo.entries().flatten().any(|x| x.path == e.path) {
            continue;
        }
        let p = path(format_args!("/{}", e.path));
        if ulib::fs::remove(p.as_str()) {
            eco!("OK removido {} (o pacote #{} instalou e o #{} nao tem mais)", p.as_str(), velho.pacote, novo.pacote);
        }
    }
}

/// Termina a atualizacao com o slot novo ja ativo: instala os arquivos do staging verificado e encerra o `pendente.txt`.
fn finalizar(o: &Opts, p: &updcore::ab::Pendente) -> Res<()> {
    if p.pacote == 0 {
        // ciclo de teste do A/B (`update ab-ciclo`): so troca de kernel, sem arquivos
        updcore::ab::concluir(&mut CartaoFs);
        return Ok(());
    }
    let m = staging_manifesto(o)?;
    if m.pacote != p.pacote {
        return Err("o staging e de outro pacote que o pendente");
    }
    staging_completo(o, &m)?;
    let n = instalar_pacote(o, &m)?;
    updcore::ab::concluir(&mut CartaoFs);
    resultado(o, format_args!("pacote #{:04} INSTALADO no cartao (kernel no slot {}, {} arquivos trocados)", m.pacote, p.alvo.letra(), n));
    Ok(())
}

// ------------------------------------------------------------------ fase 4: status anonimo opcional (DESLIGADO por padrao)
/// Valor de `chave=` no `/update.cfg`.
fn cfg_valor(chave: &str) -> Text<160> {
    let mut v = Text::<160>::new();
    let mut b = [0u8; 512];
    if let Some(n) = ulib::read_file("/update.cfg", &mut b) {
        let t = core::str::from_utf8(&b[..n]).unwrap_or("");
        for l in t.lines() {
            if let Some(x) = l.trim().strip_prefix(chave).and_then(|r| r.strip_prefix('=')) {
                v.push_str(x.trim());
                break;
            }
        }
    }
    v
}

/// Envia (SO se `ligado`) o status anonimo `s/<protocolo>/<pacote>/<resultado>` ao Worker de status (docs/UPDATE.md, fase 4):
/// versao do protocolo, numero do pacote e resultado; nada mais. Desligado: nao abre rede, nao conecta, so avisa.
fn report_enviar(url: &str, ligado: bool, pacote: u32, res: &str) {
    if !ligado {
        eco!("[report] desligado: nada foi enviado (para ligar: linha report=on em /update.cfg)");
        return;
    }
    if url.is_empty() {
        eco!("[report] ligado, mas sem report_url= em /update.cfg: nada foi enviado");
        return;
    }
    let mut b = [0u8; 40];
    let Some(rel) = updcore::status::caminho(pacote, res, &mut b) else {
        eco!("[report] resultado invalido: nada foi enviado");
        return;
    };
    if !ulib::net::nic_present() {
        eco!("[report] sem placa de rede: nada foi enviado");
        return;
    }
    let r = Net::open().and_then(|mut net| {
        let s = connect(&mut net, url)?;
        get(&mut net, &s, rel, |_| true)
    });
    match r {
        Ok(_) => eco!("[report] enviado: protocolo {} pacote #{:04} resultado {}", updcore::status::PROTO, pacote, res),
        Err(e) => eco!("[report] nao enviado: {e} (so o status; a atualizacao nao depende disso)"),
    }
}

/// Status automatico depois de uma atualizacao (so com `report=on` no /update.cfg).
fn report_auto(pacote: u32, res: &str) {
    if pacote == 0 {
        return; // ciclo de teste do A/B: nao e pacote
    }
    let ligado = cfg_valor("report").as_str() == "on";
    report_enviar(cfg_valor("report_url").as_str(), ligado, pacote, res);
}

/// `update report [report=on|off] [report_url=host[:porta]/prefixo] [pacote=N resultado=OK|FALHA|VOLTOU|PARCIAL]`: sem
/// `pacote=`/`resultado=` usa a ultima linha de `<stage>/ultimo.txt`. Desligado por padrao (a linha `report=on` do /update.cfg liga).
fn report_cmd(o: &Opts, args: &str) {
    let arg = |k: &str| args.split(' ').find_map(|t| t.strip_prefix(k).and_then(|r| r.strip_prefix('=')));
    let ligado = match arg("report") {
        Some("on") => true,
        Some(_) => false,
        None => cfg_valor("report").as_str() == "on",
    };
    let url = match arg("report_url") {
        Some(u) => Text::<160>::from_str(u),
        None => cfg_valor("report_url"),
    };
    let (pacote, res) = match (arg("pacote").and_then(|p| p.parse::<u32>().ok()), arg("resultado")) {
        (Some(p), Some(r)) => (p, r),
        _ => {
            let mut b = [0u8; 400];
            let n = ulib::read_file(path(format_args!("{}/ultimo.txt", o.stage)).as_str(), &mut b).unwrap_or(0);
            let t = core::str::from_utf8(&b[..n]).unwrap_or("");
            match t.lines().rev().find_map(updcore::status::do_ultimo) {
                Some(x) => x,
                None => {
                    eco!("[report] sem resultado para informar (nenhuma atualizacao registrada em {}/ultimo.txt)", o.stage);
                    return;
                }
            }
        }
    };
    report_enviar(url.as_str(), ligado, pacote, res);
}

/// `update ab-boot`: roda a cada boot COM `/pendente.txt` (o kernel o chama em segundo plano). Confirma o kernel novo, termina a
/// instalacao, ou registra que o kernel novo nao confirmou e o cartao ficou/voltou no kernel anterior.
fn ab_boot(o: &Opts) {
    let (tb, ba) = boot_atual();
    let mut fs = CartaoFs;
    match updcore::ab::ao_subir(&mut fs, tb, ba.as_str()) {
        updcore::ab::Acao::Nada => eco!("[ab-boot] nada pendente"),
        updcore::ab::Acao::Voltou(p) => {
            resultado(o, format_args!("VOLTOU: o kernel do pacote #{:04} (slot {}) nao confirmou; seguiu no kernel anterior, cartao intacto", p.pacote, p.alvo.letra()));
            report_auto(p.pacote, "VOLTOU");
        }
        updcore::ab::Acao::Confirmar(p) => {
            eco!("[ab-boot] boot em tryboot no slot {} (pacote #{:04}): confirmando", p.alvo.letra(), p.pacote);
            if updcore::ab::confirmar(&mut fs, p).is_err() {
                ulib::logln!("FALHA ab-boot: nao consegui trocar o slot ativo; o proximo boot normal volta ao kernel anterior");
                return;
            }
            let p2 = updcore::ab::Pendente { fase: updcore::ab::Fase::Instalando, ..p };
            match finalizar(o, &p2) {
                Ok(()) => report_auto(p.pacote, "OK"),
                Err(e) => {
                    resultado(o, format_args!("FALHA ao terminar o pacote #{:04}: {e} (kernel novo ja ativo; tento de novo no proximo boot)", p.pacote));
                    report_auto(p.pacote, "FALHA");
                }
            }
        }
        updcore::ab::Acao::Instalar(p) => {
            eco!("[ab-boot] retomando a instalacao do pacote #{:04}", p.pacote);
            match finalizar(o, &p) {
                Ok(()) => report_auto(p.pacote, "OK"),
                Err(e) => {
                    resultado(o, format_args!("FALHA ao terminar o pacote #{:04}: {e} (tento de novo no proximo boot)", p.pacote));
                    report_auto(p.pacote, "FALHA");
                }
            }
        }
    }
}

/// `update instalar [stage=/dados/update]`: aplica o pacote JA BAIXADO e verificado (`update apply`): kernel pelo A/B com
/// tryboot (reinicia sozinho; o proximo boot confirma ou volta) e os demais arquivos depois da confirmacao. Se o kernel do
/// pacote e o mesmo que ja roda, instala os arquivos direto, sem reiniciar.
fn instalar(o: &Opts) -> Res<()> {
    let r = instalar_i(o);
    if let Err(e) = &r {
        flog(format_args!("instalar FALHOU: {e}"));
    }
    r
}
fn instalar_i(o: &Opts) -> Res<()> {
    let m = staging_manifesto(o)?;
    staging_completo(o, &m)?;
    if m.pacote <= installed() && !o.forcar {
        eco!("INFO instalar: o cartao ja tem o pacote #{:04} ou um mais novo; nada a fazer (use `forcar` so em teste)", installed());
        return Ok(());
    }
    if let Some(p) = updcore::ab::ler_pendente(&CartaoFs) {
        let _ = p;
        return Err("ha uma atualizacao pendente (/pendente.txt); reinicie e espere o `ab-boot` terminar");
    }
    let mut kernel: Option<Entry> = None;
    for e in m.entries() {
        let e = e?;
        if e.path == "leanos.img" {
            kernel = Some(e);
        }
        if e.path == "config.txt" && local_hash("/config.txt", e.size) != Some(e.sha) {
            eco!("INFO instalar: o config.txt do pacote difere do do cartao; NAO aplico (so o PC grava o config.txt)");
        }
    }
    let ativo = updcore::ab::slot_ativo(&CartaoFs);
    let igual = kernel.is_none_or(|k| local_hash(ativo.kernel(), k.size) == Some(k.sha));
    if igual {
        tela(format_args!("update: instalando o pacote #{:04} (kernel igual; sem reiniciar)", m.pacote));
        let n = instalar_pacote(o, &m)?;
        resultado(o, format_args!("pacote #{:04} INSTALADO no cartao (kernel igual ao que roda; {} arquivos trocados; sem reiniciar)", m.pacote, n));
        report_auto(m.pacote, "OK");
        return Ok(());
    }
    let k = kernel.ok_or("sem kernel no manifesto")?;
    let alvo = updcore::ab::preparar(&mut CartaoFs, blob_path(o, &k).as_str(), k.size, &k.sha, m.pacote).map_err(|e| match e {
        updcore::ab::Erro::ConfigSemInclude => "o config.txt do cartao nao tem `include slot.txt`: grave o pacote com o novo config.txt pelo PC antes (o A/B nao funciona sem ele)",
        updcore::ab::Erro::SemConfig => "nao consegui ler o config.txt",
        updcore::ab::Erro::CopiaFalhou => "nao consegui gravar/conferir o kernel novo no slot inativo (cartao intacto)",
        updcore::ab::Erro::GravarFalhou(_) => "falha ao gravar um arquivo de controle (pendente/tryboot); cartao intacto",
    })?;
    tela(format_args!("update: instalando e reiniciando (kernel do pacote #{:04} no slot {}; tryboot em 5 s)", m.pacote, alvo.letra()));
    eco!("OK kernel do pacote #{:04} gravado e conferido no slot {} ({} bytes); reiniciando em 5 s com tryboot", m.pacote, alvo.letra(), k.size);
    resultado(o, format_args!("pacote #{:04}: kernel novo no slot {}; reiniciando em tryboot (se nao confirmar, volta sozinho ao anterior)", m.pacote, alvo.letra()));
    ulib::sleep(5000);
    rastro_fim(true); // o reinicio em tryboot e o fim normal desta etapa: sem isto o boot seguinte acusava "BOOT ANTERIOR NAO TERMINOU"
    ulib::reboot_tryboot();
}

// ------------------------------------------------------------------ canal de retorno de logs (DESLIGADO por padrao)
/// Uma requisicao HTTP/1.0 com corpo opcional; devolve (status, bytes do corpo da resposta copiados em `resp`).
fn http_req(net: &mut Net, s: &Server, metodo: &str, rel: &str, sig: &str, corpo: &[u8], resp: &mut [u8]) -> Res<(u16, usize)> {
    let tcp: Tcp = net.tcp_connect(s.ip, s.port).ok_or("sem socket TCP livre")?;
    if !wait(net, 8000, |_| {
        let st = tcp.state();
        st.is_established() || st.is_closed()
    }) || !tcp.state().is_established()
    {
        return Err("a conexao TCP nao abriu");
    }
    let cab = path(format_args!(
        "{metodo} {}{}/{rel} HTTP/1.0\r\nHost: {}\r\nUser-Agent: LeanOS-update\r\nx-sig: {sig}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        if s.prefix.as_str().is_empty() { "" } else { "/" },
        s.prefix.as_str(),
        s.host.as_str(),
        corpo.len()
    ));
    for parte in [cab.as_str().as_bytes(), corpo] {
        let mut sent = 0;
        let t0 = uptime_ms();
        while sent < parte.len() {
            net.poll();
            match tcp.write(&parte[sent..]) {
                Some(n) if n > 0 => sent += n,
                _ => {
                    if tcp.state().is_closed() || uptime_ms() - t0 > 15_000 {
                        return Err("o servidor fechou ou parou antes do fim do envio");
                    }
                    if prazo_estourou() {
                        return Err(PRAZO_ESGOTADO);
                    }
                    ocioso();
                }
            }
        }
    }
    let mut tot = 0usize;
    let mut last = uptime_ms();
    loop {
        net.poll();
        let n = if tot < resp.len() { tcp.read(&mut resp[tot..]) } else { Some(0) };
        match n {
            Some(n) if n > 0 => {
                tot += n;
                last = uptime_ms();
                // Resposta completa (cabecalho + Content-Length bytes de corpo): nao espera o servidor fechar a conexao.
                // Antes (ate #0288) o laco so saia no fechamento e, se o Worker deixava a conexao aberta, um 200 ja recebido
                // virava "o servidor nao respondeu (15 s)" mesmo com o arquivo gravado no Worker (hipotese H1, docs/UPDATE.md).
                if let Some(h) = updcore::parse_head(&resp[..tot]) {
                    if h.content_length.is_some_and(|cl| (tot - h.body_at) as u64 >= cl) {
                        break;
                    }
                }
            }
            _ => {
                let st = tcp.state();
                if !st.may_recv() && !st.can_recv() {
                    break;
                }
                if tot >= resp.len() && updcore::parse_head(&resp[..tot]).is_some() {
                    break; // buffer cheio com cabecalho valido: o status ja esta lido (nao espera 15 s)
                }
                if uptime_ms() - last > 15_000 {
                    // cabecalho valido ja recebido (sem Content-Length e sem fechamento): vale o que chegou
                    if updcore::parse_head(&resp[..tot]).is_some() {
                        break;
                    }
                    return Err("o servidor nao respondeu (15 s)");
                }
                if prazo_estourou() {
                    return Err(PRAZO_ESGOTADO);
                }
                ocioso();
            }
        }
    }
    let h = updcore::parse_head(&resp[..tot]).ok_or("sem resposta HTTP do servidor")?;
    let n = tot - h.body_at;
    resp.copy_within(h.body_at..tot, 0);
    Ok((h.status, n))
}

/// Rodada do retorno = numero do boot (o contador avanca quando o uptime volta atras; no mesmo boot regrava os mesmos nomes).
fn retorno_rodada() -> u64 {
    let mut rb = [0u8; 32];
    let (mut rod, ult) = ulib::read_file("/dados/update/retorno-n.txt", &mut rb)
        .and_then(|n| core::str::from_utf8(&rb[..n]).ok())
        .map(|t| {
            let mut it = t.split_whitespace().filter_map(|x| x.parse::<u64>().ok());
            (it.next().unwrap_or(0), it.next().unwrap_or(0))
        })
        .unwrap_or((0, 0));
    let agora = ulib::uptime_ms();
    if rod == 0 || agora < ult {
        rod = rod % 99 + 1;
    }
    ulib::fs::mkdir("/dados/update");
    ulib::fs::write("/dados/update/retorno-n.txt", path(format_args!("{rod} {agora}")).as_str().as_bytes());
    rod
}

/// Linha do diario do retorno: na tela so com `verbose` (tela minima) e sempre no diario acumulado (`prog`).
fn rlog(a: core::fmt::Arguments) {
    eco!("[retorno] {}", a);
    prog(a);
}

/// PUT de um arquivo no Worker de retorno, com HMAC. Ate 3 tentativas (1,5 s entre elas) quando a resposta nao chega; o 200 e aceito assim
/// que cabecalho + Content-Length chegam (sem esperar o servidor fechar: ver http_req).
fn retorno_put_id(net: &mut Net, s: &Server, chave: &[u8], id: &str, corpo: &[u8]) -> Res<()> {
    let mut hs = [0u8; 64];
    let shah = updcore::hex_encode(&updcore::sha256(corpo), &mut hs);
    let msg = path(format_args!("{id}\n{shah}"));
    let mut sg = [0u8; 64];
    let sig = updcore::hex_encode(&updcore::hmac_sha256(chave, msg.as_str().as_bytes()), &mut sg);
    let rel = path(format_args!("r/{id}"));
    let mut ult_erro: &'static str = "retorno: falha de rede";
    for tent in 1..=3 {
        // os cabecalhos de resposta da Cloudflare passam de 256 B (achado da sessao do rig, #0253): buffer maior
        let mut resp = [0u8; 2048];
        let t_put = ulib::uptime_ms();
        match http_req(net, s, "PUT", rel.as_str(), sig, corpo, &mut resp) {
            Ok((200, _)) => {
                rlog(format_args!("retorno: PUT {id} -> HTTP 200 em {} ms", ulib::uptime_ms() - t_put));
                return Ok(());
            }
            Ok((st, _)) => {
                rlog(format_args!("retorno: PUT {id} -> HTTP {st} em {} ms", ulib::uptime_ms() - t_put));
                return Err(if st == 401 { "retorno: assinatura recusada (HTTP 401)" } else if st == 429 { "retorno: limite diario do Worker (HTTP 429)" } else if st == 413 { "retorno: o Worker recusou por tamanho (HTTP 413: limite do pacote ou do arquivo)" } else { "retorno: o Worker recusou o arquivo" });
            }
            Err(e) => {
                rlog(format_args!("retorno: PUT {id} FALHOU apos {} ms (tentativa {tent}): {e}", ulib::uptime_ms() - t_put));
                ult_erro = e;
            }
        }
        // a resposta nao chegou (o arquivo pode ate ter sido gravado): reenviar e seguro, o Worker regrava os mesmos bytes no mesmo nome.
        // (Perguntar o tamanho guardado em outra conexao travou 15 s no QEMU logo depois de uma conexao fechada pelo servidor: nao vale o risco.)
        if prazo_estourou() {
            return Err(PRAZO_ESGOTADO);
        }
        ulib::sleep(1500);
    }
    Err(ult_erro)
}

/// Envia ao Worker de retorno os arquivos de resultado de `dir` (e o diario acumulado), filtrados. So com `retorno=on` no /update.cfg
/// e a chave de escrita em /retorno.key (so nos pacotes de teste). Nunca atrapalha o teste: qualquer erro so vira uma linha de aviso.
fn retorno_enviar(dir: &str) {
    let Some((pacote, rod)) = retorno_prepara(false) else { return };
    #[allow(static_mut_refs)]
    let lista = unsafe { &mut LISTA_RET };
    lista.clear();
    let mut lb = [0u8; 1200];
    if let Some(t) = ulib::fs::list(dir, &mut lb) {
        for l in t.lines() {
            let nome = l.split('\t').next().unwrap_or("");
            if updcore::retorno_nome_ok(nome) {
                lista.push_str(path(format_args!("{dir}/{nome}\t{nome}\n")).as_str());
            }
        }
    }
    lista.push_str("/dados/update/progresso-acum.txt\tprogresso-acum.txt\n");
    retorno_enviar_lista(lista, pacote, rod, 60_000);
}

/// `update retorno [raiz]` (padrao /dados/testes): envia TUDO o que e texto sob `raiz`, sem depender do cartao. Os arquivos viram blocos de
/// <= 60 KiB (`b0001.txt`, ...): cada bloco comeca com `#b <seq>` e traz entradas `@@ <caminho> <deslocamento> <tamanho> <sha16>\n<bytes>\n`
/// (o texto ja filtrado; arquivo grande vira varias partes em quebras de linha). Um `fim.txt` fecha com as contagens. O PC remonta a arvore
/// (`scripts\cf-log.ps1`) e confere o SHA-256 de cada arquivo. Pula `*.ant`, binarios, nomes fora do padrao e o que ja foi enviado
/// (/dados/update/retorno-ja.txt: `caminho sha16`, gravado so quando a rodada termina inteira). Nunca atrapalha o teste.
const RET_BLOCO: usize = 60 * 1024;
const RET_PARTE: usize = 56 * 1024;
const RET_ARQ_MAX: usize = 256 * 1024;
static mut BLOCO: [u8; RET_BLOCO] = [0; RET_BLOCO];
static mut JA: [u8; 512 * 1024] = [0; 512 * 1024];
static mut NIV: [[u8; 12288]; 6] = [[0; 12288]; 6];

struct Ret {
    net: Net,
    s: Server,
    chave: [u8; 80],
    chave_n: usize,
    pacote: u32,
    rod: u64,
    t0: u64,
    limite: u64,
    n: usize,
    seq: u32,
    arqs: u32,
    partes: u32,
    ja: u32,
    pulados: u32,
    bytes: u64,
    ja_n: usize,
    novo_ini: usize,
    erro: Option<&'static str>,
}

/// PUT assinado de um arquivo de texto ao Worker; devolve Ok(()) so com HTTP 200.
fn retorno_put(net: &mut Net, s: &Server, chave: &[u8], pacote: u32, rod: u64, nome: &str, corpo: &[u8]) -> Res<()> {
    let id = path(format_args!("{pacote:04}/{rod}/{nome}"));
    let mut hs = [0u8; 64];
    let shah = updcore::hex_encode(&updcore::sha256(corpo), &mut hs);
    let msg = path(format_args!("{}\n{}", id.as_str(), shah));
    let mut sg = [0u8; 64];
    let sig = updcore::hex_encode(&updcore::hmac_sha256(chave, msg.as_str().as_bytes()), &mut sg);
    let rel = path(format_args!("r/{}", id.as_str()));
    // Os cabecalhos de resposta da Cloudflare passam de 256 B: buffer pequeno faz o laco de leitura esperar 15 s (visto no #0253).
    let mut resp = [0u8; 2048];
    let t_put = ulib::uptime_ms();
    let res = http_req(net, s, "PUT", rel.as_str(), sig, corpo, &mut resp);
    match &res {
        Ok((st, _)) => prog(format_args!("retorno: PUT {nome} ({} bytes) -> HTTP {st} em {} ms", corpo.len(), ulib::uptime_ms() - t_put)),
        Err(e) => prog(format_args!("retorno: PUT {nome} FALHOU apos {} ms: {e}", ulib::uptime_ms() - t_put)),
    }
    let (st, _) = res?;
    match st {
        200 => Ok(()),
        401 => Err("retorno: assinatura recusada (HTTP 401)"),
        429 => Err("retorno: limite diario do Worker (HTTP 429)"),
        413 => Err("retorno: o Worker recusou por tamanho (HTTP 413)"),
        _ => Err("retorno: o Worker recusou o arquivo"),
    }
}

impl Ret {
    #[allow(static_mut_refs)]
    fn bloco() -> &'static mut [u8; RET_BLOCO] {
        unsafe { &mut BLOCO }
    }
    fn put(&mut self, nome: &str, corpo: &[u8]) -> Res<()> {
        if ulib::uptime_ms() - self.t0 > self.limite {
            return Err("retorno: tempo total esgotado (o teste nao depende disso)");
        }
        let chave = self.chave;
        retorno_put(&mut self.net, &self.s, &chave[..self.chave_n], self.pacote, self.rod, nome, corpo)
    }
    fn abre_bloco(&mut self) {
        let mut w = updcore::BufW::new(&mut Ret::bloco()[..]);
        let _ = write!(w, "#b {:04}\n", self.seq);
        self.n = w.n;
    }
    fn fecha_bloco(&mut self) -> Res<()> {
        if self.n <= 12 {
            return Ok(());
        }
        let nome = path(format_args!("b{:04}.txt", self.seq));
        let n = self.n;
        let b = Ret::bloco();
        let r = {
            let corpo: &[u8] = &b[..n];
            let chave = self.chave;
            if ulib::uptime_ms() - self.t0 > self.limite {
                Err("retorno: tempo total esgotado (o teste nao depende disso)")
            } else {
                retorno_put(&mut self.net, &self.s, &chave[..self.chave_n], self.pacote, self.rod, nome.as_str(), corpo)
            }
        };
        r?;
        self.bytes += n as u64;
        self.seq += 1;
        self.abre_bloco();
        Ok(())
    }
    /// Acrescenta uma entrada ao bloco corrente (fecha o bloco se nao couber).
    fn entrada(&mut self, hdr: &str, corpo: &[u8]) -> Res<()> {
        let tot = hdr.len() + corpo.len() + 1;
        if self.n + tot > RET_BLOCO {
            self.fecha_bloco()?;
        }
        let b = Ret::bloco();
        b[self.n..self.n + hdr.len()].copy_from_slice(hdr.as_bytes());
        self.n += hdr.len();
        b[self.n..self.n + corpo.len()].copy_from_slice(corpo);
        self.n += corpo.len();
        b[self.n] = b'\n';
        self.n += 1;
        Ok(())
    }
    #[allow(static_mut_refs)]
    fn ja_tem(&self, caminho: &str, sha16: &str) -> bool {
        let ja = unsafe { &JA[..self.novo_ini] };
        let t = core::str::from_utf8(ja).unwrap_or("");
        t.lines().any(|l| l.strip_prefix(caminho).and_then(|r| r.strip_prefix(' ')) == Some(sha16))
    }
    #[allow(static_mut_refs)]
    fn marca(&mut self, caminho: &str, sha16: &str) {
        let ja = unsafe { &mut JA };
        let linha = path(format_args!("{caminho} {sha16}\n"));
        let b = linha.as_str().as_bytes();
        if self.ja_n + b.len() <= ja.len() {
            ja[self.ja_n..self.ja_n + b.len()].copy_from_slice(b);
            self.ja_n += b.len();
        }
    }
}

fn ret_nome_ok(nome: &str) -> bool {
    let b = nome.as_bytes();
    !b.is_empty()
        && b.len() <= 80
        && !nome.starts_with('.')
        && b.iter().all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'.' | b'-' | b'+'))
        && [".txt", ".log", ".csv", ".tsv", ".json", ".md", ".sh", ".toml"].iter().any(|e| nome.ends_with(e))
        && ![".nbn", ".wav", ".key", ".bin", ".img", ".nbi"].iter().any(|x| nome.ends_with(x))
}

/// Le, filtra e empacota um arquivo; so texto UTF-8 sem bytes de controle (alem de \t \n \r).
#[allow(static_mut_refs)]
fn ret_arquivo(r: &mut Ret, caminho: &str) {
    let lote = unsafe { &mut LOTE };
    let (ent, sai) = lote.split_at_mut(RET_ARQ_MAX);
    let sai = &mut sai[..RET_ARQ_MAX];
    let Some((tam, false)) = ulib::fs::stat(caminho) else { return };
    if tam == 0 {
        return;
    }
    if tam as usize > RET_ARQ_MAX {
        r.pulados += 1;
        prog(format_args!("retorno: {caminho} grande demais ({tam} bytes): nao enviado"));
        return;
    }
    let Some(n) = ulib::read_file(caminho, &mut ent[..RET_ARQ_MAX]) else { return };
    if ent[..n].iter().any(|&c| c < 9 || (c > 13 && c < 32)) {
        r.pulados += 1;
        return;
    }
    let Ok(texto) = core::str::from_utf8(&ent[..n]) else {
        r.pulados += 1;
        return;
    };
    let mut w = updcore::BufW::new(&mut sai[..]);
    updcore::filtrar_retorno(texto, &mut w);
    let tamf = w.n;
    if tamf == 0 {
        return;
    }
    let mut hs = [0u8; 64];
    let sha = updcore::hex_encode(&updcore::sha256(&sai[..tamf]), &mut hs);
    let sha16 = &sha[..16];
    if r.ja_tem(caminho, sha16) {
        r.ja += 1;
        return;
    }
    let mut off = 0usize;
    while off < tamf {
        let mut fim = (off + RET_PARTE).min(tamf);
        if fim < tamf {
            // corta em quebra de linha; sem quebra, em fronteira de caractere
            if let Some(p) = sai[off..fim].iter().rposition(|&c| c == b'\n') {
                fim = off + p + 1;
            } else {
                while fim > off && (sai[fim] & 0xC0) == 0x80 {
                    fim -= 1;
                }
            }
        }
        let hdr = path(format_args!("@@ {caminho} {off} {} {sha16}\n", fim - off));
        if let Err(e) = r.entrada(hdr.as_str(), &sai[off..fim]) {
            r.erro = Some(e);
            return;
        }
        r.partes += 1;
        off = fim;
    }
    r.arqs += 1;
    r.marca(caminho, sha16);
}

#[allow(static_mut_refs)]
fn ret_anda(r: &mut Ret, dir: &str, nivel: usize) {
    if nivel >= 6 || r.erro.is_some() {
        return;
    }
    let buf = unsafe { &mut NIV[nivel] };
    let Some(t) = ulib::fs::list(dir, buf) else { return };
    for l in t.lines() {
        if r.erro.is_some() {
            return;
        }
        let nome = l.split('\t').next().unwrap_or("");
        match nome.strip_suffix('/') {
            Some(d) if d.ends_with(".ant") || d.starts_with('.') || d.is_empty() || d.contains(' ') => {}
            Some(d) => ret_anda(r, path(format_args!("{dir}/{d}")).as_str(), nivel + 1),
            None => {
                if nome.is_empty() || !ret_nome_ok(nome) {
                    if !nome.is_empty() {
                        r.pulados += 1;
                    }
                    continue;
                }
                ret_arquivo(r, path(format_args!("{dir}/{nome}")).as_str());
            }
        }
    }
}

#[allow(static_mut_refs)]
fn retorno_arvore(raiz: &str) {
    let Some((pacote, rod)) = retorno_prepara(true) else { return };
    let url = cfg_valor("retorno_url");
    let mut kb = [0u8; 80];
    let kn = ulib::read_file("/retorno.key", &mut kb).unwrap_or(0);
    let mut chave = [0u8; 80];
    let chave_n = core::str::from_utf8(&kb[..kn]).unwrap_or("").trim().len().min(80);
    chave[..chave_n].copy_from_slice(core::str::from_utf8(&kb[..kn]).unwrap_or("").trim().as_bytes()[..chave_n].as_ref());
    let net = match Net::open() {
        Ok(n) => n,
        Err(e) => {
            eco!("[retorno] nao enviado: {e} (o teste nao depende disso)");
            return;
        }
    };
    let mut net = net;
    let s = match connect(&mut net, url.as_str()) {
        Ok(s) => s,
        Err(e) => {
            eco!("[retorno] nao enviado: {e} (o teste nao depende disso)");
            return;
        }
    };
    let ja_buf = unsafe { &mut JA };
    let ja_n = ulib::read_file("/dados/update/retorno-ja.txt", &mut ja_buf[..]).unwrap_or(0);
    let mut r = Ret { net, s, chave, chave_n, pacote, rod, t0: ulib::uptime_ms(), limite: 900_000, n: 0, seq: 1, arqs: 0, partes: 0, ja: 0, pulados: 0, bytes: 0, ja_n, novo_ini: ja_n, erro: None };
    r.abre_bloco();
    // resumos soltos primeiro (2 PUTs): uma olhada rapida no PC sem remontar a arvore
    for (cam, nome) in [("/dados/testes/resumo.txt", "resumo.txt"), (PROG_ACUM, "progresso-acum.txt")] {
        let (ent, sai) = unsafe { &mut LOTE }.split_at_mut(RET_ARQ_MAX);
        if let Some(n) = ulib::read_file(cam, &mut ent[..16384]) {
            let mut w = updcore::BufW::new(&mut sai[..16384]);
            updcore::filtrar_retorno(core::str::from_utf8(&ent[..n]).unwrap_or(""), &mut w);
            let tam = w.n;
            let _ = r.put(nome, &sai[..tam]);
        }
    }
    ret_anda(&mut r, raiz, 0);
    if r.erro.is_none() {
        r.erro = r.fecha_bloco().err();
    }
    if r.erro.is_none() {
        let fim = path(format_args!("blocos {}\narquivos {}\npartes {}\nja_enviados {}\npulados {}\nbytes {}\n", r.seq - 1, r.arqs, r.partes, r.ja, r.pulados, r.bytes));
        r.erro = r.put("fim.txt", fim.as_str().as_bytes()).err();
    }
    match r.erro {
        None => {
            ulib::fs::mkdir("/dados/update");
            let ja = unsafe { &JA };
            ulib::fs::write("/dados/update/retorno-ja.txt", &ja[..r.ja_n]);
            eco!("[retorno] {} arquivo(s) em {} bloco(s) enviados (pacote #{pacote:04}, rodada {rod}); {} ja enviados antes; {} pulados", r.arqs, r.seq - 1, r.ja, r.pulados);
        }
        Some(e) => eco!("[retorno] nao concluido: {e} ({} arquivo(s) empacotados; o teste nao depende disso)", r.arqs),
    }
}

/// Confere a configuracao do retorno e devolve (pacote, rodada); `None` (com aviso) se desligado ou sem url/chave/placa.
fn retorno_prepara(falar: bool) -> Option<(u32, u64)> {
    if cfg_valor("retorno").as_str() != "on" {
        if falar {
            eco!("[retorno] desligado (retorno=on no /update.cfg)");
        }
        return None;
    }
    let url = cfg_valor("retorno_url");
    let mut kb = [0u8; 80];
    let kn = ulib::read_file("/retorno.key", &mut kb).unwrap_or(0);
    let chave_ok = !core::str::from_utf8(&kb[..kn]).unwrap_or("").trim().is_empty();
    if url.as_str().is_empty() || !chave_ok || !ulib::net::nic_present() {
        if falar {
            eco!("[retorno] ligado, mas sem retorno_url=, /retorno.key ou placa de rede: nada foi enviado");
        }
        return None;
    }
    let pacote = installed().min(9999);
    let rod = retorno_rodada();
    Some((pacote, rod))
}

/// Envia cada linha `caminho<TAB>nome` de `lista` ao Worker (PUT assinado, texto filtrado); para no primeiro erro ou em `limite_ms`.
fn retorno_enviar_lista(lista: &Text<32000>, pacote: u32, rod: u64, limite_ms: u64) {
    let url = cfg_valor("retorno_url");
    let mut kb = [0u8; 80];
    let kn = ulib::read_file("/retorno.key", &mut kb).unwrap_or(0);
    let chave = core::str::from_utf8(&kb[..kn]).unwrap_or("").trim().as_bytes();
    #[allow(static_mut_refs)]
    let lote = unsafe { &mut LOTE };
    let (ent, sai) = lote.split_at_mut(65536);
    let sai = &mut sai[..65536];
    let t_ret = ulib::uptime_ms();
    let r = Net::open().and_then(|mut net| {
        let s = connect(&mut net, url.as_str())?;
        let mut enviados = 0u32;
        for caminho in lista.as_str().lines() {
            if ulib::uptime_ms() - t_ret > limite_ms {
                return Err("retorno: tempo total esgotado (o teste nao depende disso)");
            }
            let (caminho, nome) = caminho.split_once('\t').unwrap_or((caminho, ""));
            if !updcore::retorno_nome_ok(nome) {
                continue;
            }
            let Some(n) = ulib::read_file(caminho, &mut ent[..60 * 1024]) else { continue };
            let texto = core::str::from_utf8(&ent[..n]).unwrap_or("");
            let mut w = updcore::BufW::new(&mut sai[..60 * 1024]);
            updcore::filtrar_retorno(texto, &mut w);
            let tam = w.n;
            let corpo = &sai[..tam];
            let id = path(format_args!("{pacote:04}/{rod}/{nome}"));
            prog(format_args!("retorno: PUT {nome} ({tam} bytes)"));
            retorno_put_id(&mut net, &s, chave, id.as_str(), corpo)?;
            enviados += 1;
        }
        Ok(enviados)
    });
    match r {
        Ok(n) => eco!("[retorno] {n} arquivo(s) enviados (pacote #{pacote:04}, rodada {rod})"),
        Err(e) => eco!("[retorno] nao enviado: {e} (o teste nao depende disso)"),
    }
}

/// `update batimento [fim=RESULTADO]` (docs/UPDATE_VAZAO.md, 13.1): envia o NOVO do diario de progresso dos testes
/// (/dados/testes/diario.log) ao Worker de retorno, em fatias `pNNNN.txt` de ate 8 KiB, so quando o `testes` chama (ponto seguro: fim de
/// sessao ou do plano). Cada fatia leva `#p NNNN off= len= ant=<sha16 da fatia anterior> sha=<sha16 desta>`. O cursor
/// (/dados/testes/diario.cur: `off seq ant ultimo_ms`) so avanca depois do HTTP 200; falha = a proxima chamada refaz a MESMA fatia (mesmo
/// seq e off; o conteudo pode ter crescido) e o Worker regrava o nome: idempotente. Com `fim=` manda tambem `fim.txt`
/// (`total= sha= fatias= resultado=`), que o `cf-log -Parcial` usa para dizer COMPLETO. Desligado: sem retorno=on, sem /retorno.key, sem
/// placa, ou `bat=off` no /update.cfg. No maximo 1 envio a cada 30 s (fora o fim) e 150 fatias por pacote. Nunca atrapalha o teste.
const BAT_FATIA: usize = 8192;
const BAT_MAX_FATIAS: u32 = 150;
static mut BAT_B: [u8; 56000 + 64] = [0; 56000 + 64];
static mut BAT_S: [u8; BAT_FATIA + 256] = [0; BAT_FATIA + 256];

fn batimento(args: &str) {
    if cfg_valor("bat").as_str() == "off" {
        return;
    }
    let fim = args.split_whitespace().find_map(|t| t.strip_prefix("fim="));
    // `demo` (QEMU sem disco): diario sintetico de 19200 bytes, cursor so na memoria, Worker falso do PC (chave= retorno_url=), pacote 0
    let demo = args.split_whitespace().any(|t| t == "demo");
    let (pacote, rod) = if demo { (0u32, 1u64) } else { match retorno_prepara(false) { Some(x) => x, None => return } };
    let total = if demo { 19200 } else { ulib::fs::stat("/dados/testes/diario.log").map(|x| x.0 as usize).unwrap_or(0) };
    if total == 0 {
        return;
    }
    // cursor: off seq ant ultimo_ms
    let mut cb = [0u8; 96];
    let cur = if demo { "" } else { ulib::read_file("/dados/testes/diario.cur", &mut cb).and_then(|n| core::str::from_utf8(&cb[..n]).ok()).unwrap_or("") };
    let mut it = cur.split_whitespace();
    let mut off = it.next().and_then(|x| x.parse::<usize>().ok()).unwrap_or(0);
    let mut seq = it.next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(1).max(1);
    let mut ant = [b'0'; 16];
    if let Some(a) = it.next().filter(|a| a.len() == 16) {
        ant.copy_from_slice(a.as_bytes());
    }
    let ult = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let agora = ulib::uptime_ms();
    if off > total {
        off = 0; // diario recomecou (plano novo)
        seq = 1;
        ant = [b'0'; 16];
    }
    if fim.is_none() && ult <= agora && agora - ult < 30_000 {
        return;
    }
    if off >= total && fim.is_none() {
        return;
    }
    let mut url = cfg_valor("retorno_url");
    let mut kb = [0u8; 80];
    let mut kn = ulib::read_file("/retorno.key", &mut kb).unwrap_or(0);
    if demo {
        let arg = |k: &str| args.split_whitespace().find_map(|t| t.strip_prefix(k)).unwrap_or("");
        url = Text::<160>::from_str(arg("retorno_url="));
        kn = arg("chave=").len().min(80);
        kb[..kn].copy_from_slice(&arg("chave=").as_bytes()[..kn]);
    }
    let chave = core::str::from_utf8(&kb[..kn]).unwrap_or("").trim().as_bytes();
    #[allow(static_mut_refs)]
    let bs = unsafe { &mut BAT_S };
    let r: Res<()> = Net::open().and_then(|mut net| {
        let srv = connect(&mut net, url.as_str())?;
        let mut feitas = 0;
        while off < total && seq <= BAT_MAX_FATIAS && feitas < 8 {
            let mut dados = [0u8; BAT_FATIA];
            let n = if demo { coleta_demo("diario.log", off, total, &mut dados) } else { ulib::fs::read_at("/dados/testes/diario.log", off as u64, &mut dados).unwrap_or(0) };
            if n == 0 {
                break;
            }
            let len = dados[..n].iter().rposition(|&b| b == b'\n').map(|i| i + 1).unwrap_or(0);
            if len == 0 {
                break; // linha ainda incompleta
            }
            let mut hs = [0u8; 64];
            let sha = updcore::hex_encode(&updcore::sha256(&dados[..len]), &mut hs);
            let cab = path(format_args!("#p {seq:04} off={off} len={len} ant={} sha={}\n", core::str::from_utf8(&ant).unwrap_or(""), &sha[..16]));
            let cb = cab.as_str().as_bytes();
            bs[..cb.len()].copy_from_slice(cb);
            bs[cb.len()..cb.len() + len].copy_from_slice(&dados[..len]);
            let id = path(format_args!("{pacote:04}/{rod}/p{seq:04}.txt"));
            retorno_put_id(&mut net, &srv, chave, id.as_str(), &bs[..cb.len() + len])?;
            // 200: o cursor avanca (e so agora)
            ant.copy_from_slice(&sha.as_bytes()[..16]);
            off += len;
            seq += 1;
            feitas += 1;
            if !demo {
                let c = path(format_args!("{off} {seq} {} {}", core::str::from_utf8(&ant).unwrap_or(""), ulib::uptime_ms()));
                ulib::fs::write("/dados/testes/diario.cur", c.as_str().as_bytes());
            }
        }
        if let Some(res) = fim {
            if off >= total {
                #[allow(static_mut_refs)]
                let bb = unsafe { &mut BAT_B };
                let n = if demo { coleta_demo("diario.log", 0, total, &mut bb[..56000]) } else { ulib::read_file("/dados/testes/diario.log", &mut bb[..56000]).unwrap_or(0) };
                let mut hs = [0u8; 64];
                let sha = updcore::hex_encode(&updcore::sha256(&bb[..n]), &mut hs);
                let corpo = path(format_args!("total={n} sha={} fatias={} resultado={res}\n", &sha[..16], seq - 1));
                let id = path(format_args!("{pacote:04}/{rod}/fim.txt"));
                retorno_put_id(&mut net, &srv, chave, id.as_str(), corpo.as_str().as_bytes())?;
            }
        }
        Ok(())
    });
    if let Err(e) = r {
        prog(format_args!("batimento: {e} (cursor mantido; o teste nao depende disso)"));
        eco!("[batimento] nao enviado: {e} (cursor mantido; o teste nao depende disso)");
    }
    if demo {
        eco!("[batimento] demo: {} de {} bytes enviados em {} fatia(s){}", off, total, seq - 1, if off >= total && fim.is_some() { ", fim.txt enviado" } else { "" });
        return;
    }
    // marca a hora da tentativa (limite de 30 s) sem mexer no resto do cursor
    let c = path(format_args!("{off} {seq} {} {}", core::str::from_utf8(&ant).unwrap_or(""), ulib::uptime_ms()));
    ulib::fs::write("/dados/testes/diario.cur", c.as_str().as_bytes());
}

// ------------------------------------------------------------------ coleta remota dos resultados de `testes` (sem cartao)
const RETORNO_URL_PADRAO: &str = "leanos-retorno.sergio-leal.workers.dev";
/// Tamanho maximo de um pacote de coleta enviado (o Worker aceita ate 64 KiB por arquivo).
const COLETA_PACOTE: usize = 60 * 1024;
/// Maximo de bytes de cada arquivo de teste na coleta (de um arquivo maior vai o FINAL, que e onde esta o veredito).
const COLETA_ARQ: usize = 48 * 1024;
static mut COLETA_LISTA: [u8; 65536] = [0; 65536];

/// Poe na lista (`rel\tcaminho\ttamanho\n`) os `.txt`/`.log` de `dir`, ate 4 niveis; pastas `.ant` ficam de fora.
fn coleta_varre(dir: &str, rel: &str, nivel: u32, lista: &mut updcore::BufW) {
    let mut b = [0u8; 8192];
    let Some(t) = ulib::fs::list(dir, &mut b) else { return };
    for l in t.lines() {
        let (nome, tam) = l.split_once('\t').unwrap_or((l, "0"));
        if let Some(sub) = nome.strip_suffix('/') {
            if nivel < 4 && !sub.ends_with(".ant") && !sub.starts_with('.') && sub.len() <= 60 {
                let d = path(format_args!("{dir}/{sub}"));
                let r = if rel.is_empty() { path(format_args!("{sub}")) } else { path(format_args!("{rel}/{sub}")) };
                coleta_varre(d.as_str(), r.as_str(), nivel + 1, lista);
            }
        } else if updcore::retorno_nome_ok(nome) {
            let _ = if rel.is_empty() {
                writeln!(lista, "{nome}\t{dir}/{nome}\t{}", tam.trim())
            } else {
                writeln!(lista, "{rel}/{nome}\t{dir}/{nome}\t{}", tam.trim())
            };
        }
    }
}

/// Conteudo sintetico do modo `demo` (linhas de 64 bytes, deterministicas pela posicao; a linha 0 de cada `resultado.txt` leva um byte
/// de controle para provar a sanitizacao; as linhas pares citam IP e MAC para provar o filtro).
fn coleta_demo(rel: &str, off: usize, tam: usize, buf: &mut [u8]) -> usize {
    const W: usize = 64;
    let fim = tam.min(off + buf.len());
    let mut lin_cache = usize::MAX;
    let mut l = [b'.'; W];
    for (i, b) in buf[..fim - off].iter_mut().enumerate() {
        let p = off + i;
        let (lin, col) = (p / W, p % W);
        if lin != lin_cache {
            lin_cache = lin;
            l = [b'.'; W];
            let t = path(format_args!("{lin:06} {}", if lin % 2 == 0 { "ip 10.1.2.3 mac dc:a6:32:01:02:03" } else { "linha de teste" }));
            let tb = t.as_str().as_bytes();
            let n = tb.len().min(W - 1);
            l[..n].copy_from_slice(&tb[..n]);
            if lin == 0 && rel.ends_with("resultado.txt") {
                l[1] = 0x1b;
            }
        }
        *b = if col == W - 1 { b'\n' } else { l[col] };
    }
    fim - off
}

/// `update coletar [dir=/dados/testes] [retorno_url=host[/prefixo]]`: manda ao Worker de retorno os resultados de `testes` (cada
/// `.txt`/`.log` de `dir` e de `/dados/update`, filtrados como o retorno de logs) em pacotes `colheita-NN.txt` de ate 60 KiB, que o
/// PC desfaz em pastas com `scripts\coletar-remoto.ps1` (mesmo layout de `testes-colher.ps1`). Os veredictos (`resultado.txt`,
/// `quando.txt`, `parcial.txt`, `resumo.txt`, `colheita.txt`) vao primeiro: se o limite do Worker cortar, o que falta e so detalhe.
/// Comando explicito: nao exige `retorno=on`, mas exige `/retorno.key` (so no cartao de testes). Nao grava nada no cartao.
fn coletar(args: &str) {
    let mut raiz = "/dados/testes";
    let mut url = cfg_valor("retorno_url");
    // `demo chave=<teste>`: so para o QEMU (scripts\qemu-update-test.ps1), que nao tem disco nem /retorno.key: arquivos sinteticos
    // e chave de TESTE na linha de comando (a chave de verdade nunca vai em argumento: so /retorno.key).
    let (mut demo, mut chave_demo) = (false, "");
    // `prazo=N`: orcamento TOTAL de rede em segundos e modo gracioso (usado pelo /testes.sh): qualquer falha vira uma linha
    // "update: <passo> FALHOU (<causa>), seguindo sem rede" e o codigo de saida e 0 (o fim do teste nunca fica preso aqui).
    let mut gracioso = false;
    for t in args.split(' ').filter(|t| !t.is_empty()) {
        if let Some(v) = t.strip_prefix("prazo=") {
            gracioso = true;
            rastro_inicio();
            prazo_define(v.parse::<u64>().unwrap_or(60).clamp(5, 600));
        } else if t == "demo" {
            demo = true;
        } else if let Some(v) = t.strip_prefix("chave=") {
            chave_demo = v;
        } else if let Some(v) = t.strip_prefix("dir=") {
            raiz = v;
        } else if let Some(v) = t.strip_prefix("retorno_url=") {
            url.clear();
            url.push_str(v);
        }
    }
    if url.as_str().is_empty() {
        url.push_str(RETORNO_URL_PADRAO);
    }
    let mut kb = [0u8; 80];
    let kn = if demo { 0 } else { ulib::read_file("/retorno.key", &mut kb).unwrap_or(0) };
    let chave = if demo { chave_demo.as_bytes() } else { core::str::from_utf8(&kb[..kn]).unwrap_or("").trim().as_bytes() };
    if chave.is_empty() {
        println!("coleta: sem /retorno.key neste cartao: nada foi enviado (a chave de escrita so fica no cartao de testes)");
        sai_falha(gracioso, "coleta", "sem /retorno.key");
    }
    if !ulib::net::nic_present() {
        println!("coleta: sem placa de rede: nada foi enviado");
        sai_falha(gracioso, "rede", "sem placa de rede");
    }
    let t0 = ulib::uptime_ms();
    let pacote = installed().min(9999);
    let rod = retorno_rodada();
    #[allow(static_mut_refs)]
    let (lista_buf, lote) = unsafe { (&mut COLETA_LISTA, &mut LOTE) };
    let mut lista = updcore::BufW::new(&mut lista_buf[..]);
    if demo {
        let _ = write!(lista, "sessao_a/resultado.txt\t-\t300\nsessao_a/saida.log\t-\t120000\nsessao_b_hist/r-1/resultado.txt\t-\t200\nsessao_c/saida.log\t-\t70000\nupdate_dados/progresso-acum.txt\t-\t900\n");
    } else {
        coleta_varre(raiz, "", 0, &mut lista);
        coleta_varre("/dados/update", "update_dados", 0, &mut lista);
    }
    let lista = lista.as_str();
    let total = lista.lines().count();
    if total == 0 {
        println!("coleta: nenhum .txt/.log em {raiz}: nada foi enviado (rode `testes` antes)");
        sai_falha(gracioso, "coleta", "nada a enviar");
    }
    let (ent, resto) = lote.split_at_mut(65536);
    let (filt, resto) = resto.split_at_mut(65536);
    let pac = &mut resto[..COLETA_PACOTE + 1024];
    passo("abrir a rede");
    tela_gracioso(gracioso);
    let r = Net::open().and_then(|mut net| {
        let s = connect(&mut net, url.as_str())?;
        passo("envio (PUT)");
        let (mut enviados, mut pacotes, mut bytes) = (0u32, 0u32, 0usize);
        let cab0 = path(format_args!("# leanos-colheita 1 pacote #{pacote:04} rodada {rod}\n"));
        let mut wn = cab0.as_str().len();
        pac[..wn].copy_from_slice(cab0.as_str().as_bytes());
        let mut no_pacote = 0u32;
        for passo in 0..2 {
            for l in lista.lines() {
                let mut c = l.split('\t');
                let (rel, cam, tam) = (c.next().unwrap_or(""), c.next().unwrap_or(""), c.next().and_then(|x| x.parse::<usize>().ok()).unwrap_or(0));
                let leaf = rel.rsplit('/').next().unwrap_or("");
                let veredito = matches!(leaf, "resultado.txt" | "quando.txt" | "parcial.txt" | "resumo.txt" | "colheita.txt");
                if veredito != (passo == 0) || tam == 0 {
                    continue;
                }
                let off = tam.saturating_sub(COLETA_ARQ);
                let lido = if demo { Some(coleta_demo(rel, off, tam, &mut ent[..COLETA_ARQ])) } else { ulib::fs::read_at(cam, off as u64, &mut ent[..COLETA_ARQ]) };
                let Some(n) = lido else { continue };
                let mut dados = &ent[..n];
                if off > 0 {
                    // comeca na primeira linha inteira (nunca no meio de um caractere UTF-8)
                    if let Some(i) = dados.iter().position(|&b| b == b'\n') {
                        dados = &dados[i + 1..];
                    }
                }
                let texto = match core::str::from_utf8(dados) {
                    Ok(t) => t,
                    Err(e) => core::str::from_utf8(&dados[..e.valid_up_to()]).unwrap_or(""),
                };
                let mut fw = updcore::BufW::new(&mut filt[..]);
                updcore::filtrar_retorno(texto, &mut fw);
                let fnn = fw.n;
                for b in filt[..fnn].iter_mut() {
                    if *b < 0x20 && !matches!(*b, b'\n' | b'\t' | b'\r') {
                        *b = b'?'; // o Worker recusa o pacote inteiro se houver byte de controle
                    }
                }
                let cab = path(format_args!("@@@ {rel} {fnn}\n"));
                if wn + cab.as_str().len() + fnn + 1 > COLETA_PACOTE && no_pacote > 0 {
                    pacotes += 1;
                    let id = path(format_args!("{pacote:04}/{rod}/colheita-{pacotes:02}.txt"));
                    retorno_put_id(&mut net, &s, chave, id.as_str(), &pac[..wn])?;
                    bytes += wn;
                    println!("coleta: {pacotes} pacote(s) enviado(s), {enviados}/{total} arquivos");
                    if pacotes >= 40 || ulib::uptime_ms() - t0 > 600_000 {
                        return Err("coleta: limite de 40 pacotes ou 10 min: o resto fica para outra rodada");
                    }
                    wn = cab0.as_str().len();
                    pac[..wn].copy_from_slice(cab0.as_str().as_bytes());
                    no_pacote = 0;
                }
                // o cabecalho declara os bytes que de fato seguem (o PC usa a contagem, nao as linhas)
                let cab = if wn + cab.as_str().len() + fnn + 1 > COLETA_PACOTE {
                    let max = COLETA_PACOTE - wn - 24;
                    let mut cut = max.min(fnn);
                    while cut > 0 && (filt[cut] & 0xC0) == 0x80 {
                        cut -= 1;
                    }
                    path(format_args!("@@@ {rel} {cut}\n"))
                } else {
                    cab
                };
                let declarado: usize = cab.as_str().trim_end().rsplit(' ').next().and_then(|x| x.parse().ok()).unwrap_or(0);
                pac[wn..wn + cab.as_str().len()].copy_from_slice(cab.as_str().as_bytes());
                wn += cab.as_str().len();
                pac[wn..wn + declarado].copy_from_slice(&filt[..declarado]);
                wn += declarado;
                pac[wn] = b'\n';
                wn += 1;
                no_pacote += 1;
                enviados += 1;
            }
        }
        if no_pacote > 0 {
            pacotes += 1;
            let id = path(format_args!("{pacote:04}/{rod}/colheita-{pacotes:02}.txt"));
            retorno_put_id(&mut net, &s, chave, id.as_str(), &pac[..wn])?;
            bytes += wn;
        }
        Ok((enviados, pacotes, bytes))
    });
    let seg = (ulib::uptime_ms() - t0) / 1000;
    match r {
        Ok((n, p, b)) => { rastro_fim(true); println!("RESULTADO coleta OK: {n}/{total} arquivos em {p} pacote(s), {b} bytes, {seg} s (pacote #{pacote:04}, rodada {rod})"); }
        Err(e) => {
            println!("RESULTADO coleta FALHA: {e} ({seg} s; pode repetir `update coletar`: reenviar so regrava os mesmos nomes)");
            sai_falha(gracioso, passo_atual(), e);
        }
    }
}

/// Fecha um teste de varias rodadas: grava `<dir>/resultado.txt` (veredito + o diario acumulado em `/dados/update/<nome>.log`).
fn fecha_teste(dir: &str, nome: &str, r: &Rel, veredito: &str, extra_ok: u32) {
    let log = path(format_args!("/dados/update/{nome}.log"));
    let mut ant = [0u8; 6000];
    let n = ulib::read_file(log.as_str(), &mut ant).unwrap_or(0);
    let mut tudo = Text::<7000>::new();
    tudo.push_str(core::str::from_utf8(&ant[..n]).unwrap_or(""));
    tudo.push_str(r.corpo.as_str());
    ulib::fs::mkdir("/dados/update");
    ulib::fs::write(log.as_str(), tudo.as_str().as_bytes());
    let mut out = Text::<7400>::new();
    let oks = tudo.as_str().lines().filter(|l| l.starts_with("OK ")).count() as u32 + extra_ok;
    let fs_ = tudo.as_str().lines().filter(|l| l.starts_with("FALHA ")).count();
    let veredito = if fs_ > 0 { "FALHA" } else { veredito };
    let _ = write!(out, "RESULTADO {nome} {veredito} {oks}/{}\n{}", oks as usize + fs_, tudo.as_str());
    ulib::logln!("[{nome}] RESULTADO {nome} {veredito} {oks}/{}", oks as usize + fs_);
    ulib::fs::mkdir(dir);
    ulib::fs::write(path(format_args!("{dir}/resultado.txt")).as_str(), out.as_str().as_bytes());
    if !SEM_RETORNO.load(core::sync::atomic::Ordering::Relaxed) {
        retorno_enviar(dir);
    }
}

/// `update ab-include-teste <pasta>` (4 rodadas, INOFENSIVO: mesmo kernel, o config.txt nao muda): descobre o que o firmware do Pi 500
/// aceita dentro do `tryboot.txt`, UMA variante por reinicio, separando as causas: (1) `cmdline=` direto (o kernel le
/// `leanos_slot=t` em /chosen/bootargs), (2) `include` de arquivo que existe, (3) `include` de arquivo que NAO existe. Cada rodada
/// confere a variante anterior (o boot veio em tryboot? o bootargs mudou?) e liga a seguinte. Variante que faz o firmware ignorar o
/// flag aparece como FALHA e as seguintes continuam. E o pre-requisito do A/B: sem `include` honrado o `config.txt` nao leva `include slot.txt`.
fn ab_include_teste(dir: &str) {
    const EST: &str = "/dados/update/ab-incl-estado.txt";
    const NOMES: [&str; 3] = ["cmdline_direto", "include_existente", "include_ausente"];
    let (tb, ba) = boot_atual();
    let mut eb = [0u8; 16];
    let v: usize = ulib::read_file(EST, &mut eb).and_then(|n| core::str::from_utf8(&eb[..n]).ok()).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let mut r = Rel { corpo: Text::new(), ok: 0, falha: 0 };
    if v == 0 {
        ulib::fs::remove("/dados/update/update_ab_include.log"); // rodada nova: o diario comeca vazio
    }
    let limpa = || {
        for f in ["/tryboot.txt", "/slot-teste.txt", "/slot-t.txt"] {
            ulib::fs::remove(f);
        }
    };
    if (1..=3).contains(&v) {
        limpa();
        let nome = NOMES[v - 1];
        let marca = ba.as_str().contains("leanos_slot=t");
        let (ok, txt) = match v {
            1 => (tb && marca, "tryboot.txt com `cmdline=slot-t.txt` direto: o kernel deve ler leanos_slot=t"),
            2 => (tb && marca, "tryboot.txt com `include slot-teste.txt` (arquivo existente, que traz cmdline=): o kernel deve ler leanos_slot=t"),
            _ => (tb, "tryboot.txt com `include naoexiste.txt` (arquivo ausente): o boot deve vir em tryboot"),
        };
        if ok {
            r.ok(nome, format_args!("{txt}: confirmado (tryboot={}, bootargs='{}')", tb, ba.as_str()));
        } else {
            r.falha(nome, format_args!("{txt}: NAO (tryboot={}, bootargs='{}'){}", tb, ba.as_str(), if !tb { "; o firmware ignorou o flag ou descartou o tryboot.txt" } else { "" }));
        }
    }
    let mut reiniciar = false;
    if v < 3 {
        static mut CFG: [u8; 4096] = [0; 4096];
        #[allow(static_mut_refs)]
        let cfg = unsafe { &mut CFG };
        match ulib::read_file("/config.txt", &mut cfg[..3900]) {
            None => r.falha("config_txt", format_args!("nao consegui ler /config.txt")),
            Some(n) => {
                let base = core::str::from_utf8(&cfg[..n]).unwrap_or("");
                let prox = v + 1;
                let extra = match prox {
                    1 => "cmdline=slot-t.txt\n",
                    2 => "include slot-teste.txt\n",
                    _ => "include naoexiste.txt\n",
                };
                let mut tb_txt = Text::<4300>::new();
                let _ = write!(tb_txt, "{base}\n# ab-include-teste do update (variante {prox}): so vale um boot\n{extra}");
                let mut fs = CartaoFs;
                use updcore::ab::Fs;
                ulib::fs::mkdir("/dados/update");
                let mut num = Text::<8>::new();
                let _ = write!(num, "{prox}\n");
                let gravou = fs.gravar("/slot-t.txt", b"leanos_slot=t\n")
                    && (prox != 2 || fs.gravar("/slot-teste.txt", b"cmdline=slot-t.txt\n"))
                    && fs.gravar(EST, num.as_str().as_bytes())
                    && fs.gravar("/tryboot.txt", tb_txt.as_str().as_bytes());
                if gravou {
                    r.manual("reinicio", format_args!("variante {} ({}): reiniciando em 5 s com o flag tryboot; depois rode `source /testes.sh` de novo", prox, NOMES[prox - 1]));
                    reiniciar = true;
                } else {
                    limpa();
                    ulib::fs::remove(EST);
                    r.falha("gravar", format_args!("nao consegui gravar os arquivos do teste; nada mudou"));
                }
            }
        }
    } else {
        ulib::fs::remove(EST);
        r.info("fim", format_args!("as 3 variantes foram testadas; arquivos temporarios removidos"));
    }
    let tudo_falha = r.falha > 0;
    let veredito = if reiniciar { if tudo_falha { "FALHA" } else { "PARCIAL" } } else if tudo_falha { "FALHA" } else { "OK" };
    fecha_teste(dir, "update_ab_include", &r, veredito, 0);
    if reiniciar {
        ulib::sleep(5000);
        ulib::reboot_tryboot();
    }
}

/// Registra no relatorio o estado do `/config.txt` do cartao (tamanho, 4 bytes do SHA-256, quantas linhas `include`). O teste NAO regrava o
/// config.txt (FAT sem troca atomica: um corte entre apagar e criar deixaria o cartao sem boot); o original volta com o proximo pacote do PC.
fn registra_config(r: &mut Rel, quando: &str) {
    use updcore::ab::Fs;
    let sz = ulib::fs::stat("/config.txt").map(|s| s.0).unwrap_or(0);
    let h = local_hash("/config.txt", sz);
    let mut buf = [0u8; 4096];
    let inc = CartaoFs.ler("/config.txt", &mut buf).and_then(|n| core::str::from_utf8(&buf[..n]).ok().map(|t| t.lines().filter(|l| l.trim_start().starts_with("include ")).count())).unwrap_or(0);
    match h {
        Some(h) => r.info("config_txt", format_args!("{quando}: {sz} bytes, sha256 {:02x}{:02x}{:02x}{:02x}.., {inc} linha(s) include; o `include slot.txt` PERMANECE no config.txt ate o proximo pacote gravado pelo PC (o original e este sem essa linha)", h[0], h[1], h[2], h[3])),
        None => r.info("config_txt", format_args!("{quando}: nao consegui ler /config.txt")),
    }
}

/// Procura arquivos `.novo` orfaos (restos de uma instalacao cortada) em /, /bin e /lib.
fn novos_orfaos() -> u32 {
    let mut n = 0;
    for d in ["/", "/bin", "/lib"] {
        let mut b = [0u8; 2048];
        if let Some(t) = ulib::fs::list(d, &mut b) {
            n += t.lines().filter(|l| l.split('\t').next().is_some_and(|nome| nome.ends_with(".novo"))).count() as u32;
        }
    }
    n
}

/// `update real <pasta> marca=<m>` (docs/UPDATE.md, fase 3, ATUALIZACAO REAL pelo Worker). Duas rodadas, `source /testes.sh` em cada:
/// rodada 1 (sem estado): `apply` baixa o pacote publicado no Worker, `instalar` grava o kernel novo no slot inativo e reinicia em tryboot;
/// rodada 2 (com estado): confere. `marca=real1` (rodada de SUCESSO): o kernel novo sobe, o ab-boot confirma, o slot ativo vira B, os arquivos de
/// bin/lib sao instalados, /pacote.txt avanca, nenhum `.novo` orfao. `marca=ruim` (rodada de FALHA): o kernel novo sobe mas NAO confirma
/// (sem ab-boot); a pessoa desliga e liga o Pi; o boot normal volta ao slot A e o ab-boot registra VOLTOU; /pacote.txt NAO avanca.
fn real(dir: &str, marca: &str, o: &Opts) {
    const NOME: &str = "update_real";
    let est = path(format_args!("/dados/update/real-{marca}.txt"));
    let ruim = marca == "ruim";
    #[allow(static_mut_refs)]
    unsafe {
        PROG_DIR.clear();
        PROG_DIR.push_str(dir);
    }
    let mut r = Rel { corpo: Text::new(), ok: 0, falha: 0 };
    let mut eb = [0u8; 64];
    let estado = ulib::read_file(est.as_str(), &mut eb).and_then(|n| core::str::from_utf8(&eb[..n]).ok()).map(|t| {
        let mut it = t.split_whitespace().filter_map(|x| x.parse::<u32>().ok());
        (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
    });
    let log = path(format_args!("/dados/update/{NOME}.log"));
    let Some((pacote, anterior, slot0)) = estado else {
        // ---- rodada 1: baixar e instalar
        ulib::fs::remove(PROG_ACUM);
        ulib::fs::remove(log.as_str());
        let ant = installed();
        prog(format_args!("real {marca}: rodada 1; pacote instalado #{ant}; baixando de {}", o.url.as_str()));
        let t0 = ulib::uptime_ms();
        if let Err(e) = run("apply", o) {
            r.falha("apply", format_args!("{e}"));
            fecha_teste(dir, NOME, &r, "FALHA", 0);
            return;
        }
        let pacote = match staging_manifesto(o) {
            Ok(m) => m.pacote,
            Err(e) => {
                r.falha("manifesto", format_args!("{e}"));
                fecha_teste(dir, NOME, &r, "FALHA", 0);
                return;
            }
        };
        prog(format_args!("real {marca}: pacote #{pacote} baixado e verificado em {} ms", ulib::uptime_ms() - t0));
        r.ok("apply", format_args!("pacote #{pacote} baixado e verificado em {} ms (instalado hoje: #{ant})", ulib::uptime_ms() - t0));
        if pacote <= ant {
            r.falha("pacote", format_args!("o Worker tem o pacote #{pacote}, nao mais novo que o do cartao (#{ant})"));
            fecha_teste(dir, NOME, &r, "FALHA", 0);
            return;
        }
        let mut sv = Text::<64>::new();
        let slot_ini = if updcore::ab::slot_ativo(&CartaoFs) == updcore::ab::Slot::B { 1 } else { 0 };
        let _ = write!(sv, "{pacote} {ant} {slot_ini}\n");
        ulib::fs::write(est.as_str(), sv.as_str().as_bytes());
        r.manual("reinicio", format_args!("instalando o kernel do pacote #{pacote} no slot inativo e reiniciando em tryboot; depois rode `source /testes.sh` de novo{}", if ruim { " (kernel ruim: ele NAO confirma; desligue e ligue o Pi e rode de novo)" } else { "" }));
        // o retorno pela rede fica para DEPOIS da troca: instalar() reinicia, e o diario acumulado vai no boot seguinte
        SEM_RETORNO.store(true, core::sync::atomic::Ordering::Relaxed);
        fecha_teste(dir, NOME, &r, "PARCIAL", 0);
        SEM_RETORNO.store(false, core::sync::atomic::Ordering::Relaxed);
        if let Err(e) = instalar(o) {
            ulib::fs::remove(est.as_str());
            let mut r2 = Rel { corpo: Text::new(), ok: 0, falha: 0 };
            r2.falha("instalar", format_args!("{e}"));
            fecha_teste(dir, NOME, &r2, "FALHA", 0);
            return;
        }
        // instalar() so volta sem reiniciar quando o kernel do pacote e igual ao que roda (ou o pacote ja esta instalado): nao e a troca real
        ulib::fs::remove(est.as_str());
        let mut r2 = Rel { corpo: Text::new(), ok: 0, falha: 0 };
        r2.falha("troca", format_args!("instalar() terminou sem reiniciar: o kernel do pacote #{pacote} e igual ao que roda (publique um pacote com marca diferente)"));
        fecha_teste(dir, NOME, &r2, "FALHA", 0);
        return;
    };
    // ---- rodada 2: conferir
    let (tb, ba) = boot_atual();
    let mut sb = [0u8; 2048];
    let info = ulib::sysinfo(&mut sb);
    let marca_rodando = info.lines().find_map(|l| l.strip_prefix("Marca     : ")).unwrap_or("").trim();
    let ativo = updcore::ab::slot_ativo(&CartaoFs);
    let (ini, outro) = if slot0 == 1 { (updcore::ab::Slot::B, updcore::ab::Slot::A) } else { (updcore::ab::Slot::A, updcore::ab::Slot::B) };
    prog(format_args!("real {marca}: rodada 2; marca rodando '{marca_rodando}', slot ativo {}, tryboot {tb}, pendente {}", ativo.letra(), updcore::ab::ler_pendente(&CartaoFs).is_some()));
    if ruim && marca_rodando == "ruim" {
        // ainda no kernel ruim (tryboot, nao confirma): pede o desligar/ligar e mantem o estado
        r.manual("desligar", format_args!("este e o kernel ruim (marca ruim, tryboot={tb}, bootargs '{}'): desligue e ligue o Pi e rode `source /testes.sh` de novo", ba.as_str()));
        fecha_teste(dir, NOME, &r, "PARCIAL", 0);
        return;
    }
    // espera o ab-boot do kernel (segundo plano) terminar de instalar/registrar
    for _ in 0..120 {
        if updcore::ab::ler_pendente(&CartaoFs).is_none() {
            break;
        }
        ulib::sleep(500);
    }
    let pend = updcore::ab::ler_pendente(&CartaoFs).is_some();
    if pend {
        r.falha("pendente", format_args!("o /pendente.txt continua depois de 60 s (o ab-boot nao terminou)"));
    } else {
        r.ok("pendente", format_args!("sem /pendente.txt"));
    }
    let inst = installed();
    let orf = novos_orfaos();
    if orf == 0 {
        r.ok("sem_orfaos", format_args!("nenhum .novo em /, /bin, /lib"));
    } else {
        r.falha("sem_orfaos", format_args!("{orf} arquivo(s) .novo orfao(s)"));
    }
    let mut parcial = false;
    if !ruim {
        if marca_rodando == marca {
            r.ok("marca", format_args!("o kernel rodando tem a marca '{marca}'"));
        } else {
            r.falha("marca", format_args!("marca rodando '{marca_rodando}', esperava '{marca}'"));
        }
        // A confirmacao acontece NO boot em tryboot (o flag so some no boot seguinte): nesse boot tryboot=true e o bootargs ja traz o slot
        // novo; a prova de que o slot ficou PERMANENTE e um 2o boot, normal (tryboot=false), com o mesmo bootargs.
        // O slot A no boot NORMAL e o padrao (sem /slot.txt, `kernel=leanos.img`): o bootargs nao traz `leanos_slot=` (ver
        // `Slot::de_bootargs`, "sem a marca = A"). So o tryboot e o slot B passam a marca no bootargs.
        let tem = if outro == updcore::ab::Slot::A && !tb {
            !ba.as_str().split_whitespace().any(|t| t == "leanos_slot=b")
        } else {
            ba.as_str().contains(if outro == updcore::ab::Slot::B { "leanos_slot=b" } else { "leanos_slot=a" })
        };
        if ativo == outro && tem {
            if tb {
                r.ok("slot", format_args!("confirmado no boot em tryboot: slot.txt aponta o slot {} e o bootargs traz leanos_slot={}", ativo.letra(), ativo.letra()));
                r.manual("segundo_boot", format_args!("falta provar que o slot ficou permanente: reinicie UMA vez (boot normal) e rode o mesmo comando de novo"));
                parcial = true;
            } else {
                r.ok("slot", format_args!("slot {} permanente: boot normal (tryboot=false), slot.txt e bootargs com leanos_slot={}", ativo.letra(), ativo.letra()));
            }
        } else {
            r.falha("slot", format_args!("slot ativo {} (esperava {}), bootargs com o slot esperado: {tem}, tryboot={tb}, bootargs '{}'", ativo.letra(), outro.letra(), ba.as_str()));
        }
        if inst == pacote {
            r.ok("pacote_instalado", format_args!("/pacote.txt = #{pacote}"));
        } else {
            r.falha("pacote_instalado", format_args!("/pacote.txt = #{inst}, esperava #{pacote}"));
        }
        if ulib::fs::stat("/instalado.txt").is_some() {
            r.ok("instalado_txt", format_args!("/instalado.txt gravado"));
        } else {
            r.falha("instalado_txt", format_args!("falta /instalado.txt"));
        }
    } else {
        if marca_rodando != "ruim" {
            r.ok("marca", format_args!("o kernel rodando NAO e o ruim (marca '{marca_rodando}')"));
        } else {
            r.falha("marca", format_args!("o kernel ruim continua rodando"));
        }
        if ativo == ini && !tb {
            r.ok("slot", format_args!("voltou ao slot {} do inicio, em boot normal", ini.letra()));
        } else {
            r.falha("slot", format_args!("slot ativo {}, tryboot={tb}", ativo.letra()));
        }
        if inst == anterior {
            r.ok("pacote_instalado", format_args!("/pacote.txt continua #{anterior} (o pacote ruim NAO foi instalado)"));
        } else {
            r.falha("pacote_instalado", format_args!("/pacote.txt = #{inst}, esperava #{anterior}"));
        }
        let mut ub = [0u8; 400];
        let ult = ulib::read_file("/dados/update/ultimo.txt", &mut ub).and_then(|n| core::str::from_utf8(&ub[..n]).ok()).unwrap_or("");
        if ult.contains("VOLTOU") {
            r.ok("voltou", format_args!("o app registrou VOLTOU (ultimo.txt)"));
        } else {
            r.falha("voltou", format_args!("ultimo.txt nao registra VOLTOU: '{}'", ult.trim()));
        }
    }
    let veredito = if r.falha > 0 { "FALHA" } else if parcial { "PARCIAL" } else { "OK" };
    if !parcial {
        ulib::fs::remove(est.as_str()); // PARCIAL guarda o estado para a conferencia do 2o boot
    }
    fecha_teste(dir, NOME, &r, veredito, 0);
}

/// `update hash-medida <pasta>`: UMA rodada curta (sem reinicio, sem escrita na FAT) so para MEDIR onde vai o tempo ao ler o kernel da FAT
/// de boot (docs/UPDATE.md): H-A custo ~ posicao (prefixo relido a cada read_at), H-B setor lento, H-C o caminho da copia e rapido.
/// Cada etapa vai para o resultado.txt (INFO com ms) e para o progresso.txt.
#[allow(static_mut_refs)]
fn hash_medida(dir: &str) {
    const NOME: &str = "update_hash";
    const KERNEL: &str = "/leanos.img";
    const TMP: &str = "/dados/update/medida.tmp";
    #[allow(static_mut_refs)]
    unsafe {
        PROG_DIR.clear();
        PROG_DIR.push_str(dir);
    }
    ulib::fs::remove(PROG_ACUM);
    ulib::fs::remove("/dados/update/update_hash.log");
    ulib::fs::mkdir("/dados/update");
    let mut r = Rel { corpo: Text::new(), ok: 0, falha: 0 };
    // 0) checks da SEMENTE (sem rede): o updater, a lib de rede, o include do A/B no config.txt e o update.cfg com a URL do Worker
    {
        use updcore::ab::Fs;
        let existe = |p: &str| ulib::fs::stat(p).is_some();
        if existe("/bin/update") { r.ok("semente_updater", format_args!("/bin/update presente")); } else { r.falha("semente_updater", format_args!("falta /bin/update")); }
        if existe("/lib/net") { r.ok("semente_net", format_args!("/lib/net presente")); } else { r.falha("semente_net", format_args!("falta /lib/net")); }
        let mut cb = [0u8; 4096];
        let inc = CartaoFs.ler("/config.txt", &mut cb).and_then(|n| core::str::from_utf8(&cb[..n]).ok().map(updcore::ab::config_com_include)).unwrap_or(false);
        if inc { r.ok("semente_include", format_args!("config.txt tem `include slot.txt`")); } else { r.falha("semente_include", format_args!("config.txt sem `include slot.txt`")); }
        let u = cfg_valor("url");
        if u.as_str().is_empty() {
            r.falha("semente_url", format_args!("falta /update.cfg com url="));
        } else {
            r.ok("semente_url", format_args!("update.cfg tem url={}", u.as_str()));
        }
    }
    let tam = ulib::fs::stat(KERNEL).map(|s| s.0 as u64).unwrap_or(0);
    prog(format_args!("hash-medida: {KERNEL} tem {tam} bytes"));
    r.info("kernel", format_args!("{KERNEL}: {tam} bytes"));
    // 1) SHA-256 em RAM
    let t0 = ulib::uptime_ms();
    let mut h = Sha256::new();
    h.update(unsafe { &LOTE[..256 * 1024] });
    let _ = h.finish();
    let d = ulib::uptime_ms() - t0;
    prog(format_args!("SHA-256 em RAM: 256 KiB em {d} ms"));
    r.info("sha_ram", format_args!("256 KiB em {d} ms"));
    // 2) sondas de read_at na FAT: 4 KiB em varias posicoes (separa custo por posicao de custo por setor)
    for pos in [0u64, 1 << 20, 2 << 20] {
        let t0 = ulib::uptime_ms();
        let n = ulib::fs::read_at(KERNEL, pos, unsafe { &mut LOTE[..4096] });
        let d = ulib::uptime_ms() - t0;
        prog(format_args!("sonda read_at FAT pos {pos} 4 KiB: {n:?} bytes em {d} ms"));
        r.info("read_at_fat", format_args!("pos {pos}, 4 KiB: {n:?} bytes em {d} ms"));
    }
    // 3) a mesma copia de uma passada, duas vezes (variacao)
    let mut copia_ok = false;
    for k in 0..2 {
        ulib::fs::remove(TMP);
        prog(format_args!("copia {k} FAT -> /dados: INICIANDO (se esta for a ultima linha do diario, a copia travou ou o app foi interrompido aqui)"));
        let t0 = ulib::uptime_ms();
        let ok = ulib::fs::copy(KERNEL, TMP);
        let d = ulib::uptime_ms() - t0;
        prog(format_args!("copia {k} FAT -> /dados: {} em {d} ms", if ok { "ok" } else { "FALHOU" }));
        if ok {
            r.info("copia_dados", format_args!("copia {k} ({tam} bytes) em {d} ms ({} KiB/s)", tam * 1000 / 1024 / d.max(1)));
            copia_ok = true;
        } else {
            r.falha("copia_dados", format_args!("copia {k} falhou"));
        }
    }
    // 4) hash da copia, por pedacos de 1 MiB lidos do /dados
    if copia_ok {
        let t0 = ulib::uptime_ms();
        let h = hash_pedacos(TMP, tam, true);
        let d = ulib::uptime_ms() - t0;
        match h {
            Some(_) => {
                r.ok("hash_da_copia", format_args!("SHA-256 da copia em /dados em {d} ms"));
            }
            None => r.falha("hash_da_copia", format_args!("nao consegui ler a copia")),
        }
    }
    ulib::fs::remove(TMP);
    // 5) leitura DIRETA do 1o MiB da FAT em um pedido de 1 MiB (o que o #0003 mediu em 10,9 s)
    let t0 = ulib::uptime_ms();
    let n = ulib::fs::read_at(KERNEL, 0, unsafe { &mut LOTE[..] });
    let d = ulib::uptime_ms() - t0;
    prog(format_args!("leitura direta FAT pos 0, 1 MiB: {n:?} bytes em {d} ms"));
    r.info("leitura_direta", format_args!("pos 0, 1 MiB: {n:?} bytes em {d} ms"));
    let veredito = if r.falha > 0 { "FALHA" } else { "OK" };
    fecha_teste(dir, NOME, &r, veredito, 0);
}

/// `update ab-ciclo <pasta>` (5 rodadas, `source /testes.sh` depois de cada reinicio): ciclo COMPLETO do A/B com o MESMO kernel nos
/// dois slots (A -> B -> A), usando as funcoes reais de `updcore::ab` e o `ab-boot` do kernel. Pre-requisito: `config.txt` do cartao
/// com `include slot.txt` (pacote gravado pelo PC) e `ab-include-teste` OK. Se qualquer rodada falhar, volta ao slot A.
fn ab_ciclo(dir: &str) {
    use updcore::ab::{self, Fs, Slot};
    const EST: &str = "/dados/update/ab-ciclo.txt";
    const NOME: &str = "update_ab_ciclo";
    // o ab-boot do kernel roda em segundo plano; espera ele terminar
    for _ in 0..20 {
        if ab::ler_pendente(&CartaoFs).is_none() {
            break;
        }
        ulib::sleep(500);
    }
    #[allow(static_mut_refs)]
    unsafe {
        PROG_DIR.clear();
        PROG_DIR.push_str(dir);
    }
    let (tb, ba) = boot_atual();
    let mut fs = CartaoFs;
    let ativo = ab::slot_ativo(&fs);
    let t_ini = ulib::uptime_ms();
    let mut eb = [0u8; 16];
    let passo = ulib::read_file(EST, &mut eb).and_then(|n| core::str::from_utf8(&eb[..n]).ok()).and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(0);
    let mut r = Rel { corpo: Text::new(), ok: 0, falha: 0 };
    let mut reboot: Option<bool> = None; // Some(true) = tryboot, Some(false) = normal
    let bad = |r: &mut Rel, n: &str, a: core::fmt::Arguments| {
        r.falha(n, a);
    };
    let tem_b = ba.as_str().contains("leanos_slot=b");
    let tem_a = ba.as_str().contains("leanos_slot=a");
    if passo == 0 {
        ulib::fs::remove(PROG_ACUM); // ciclo novo: o diario acumulado recomeca
    }
    prog(format_args!("ab-ciclo passo {passo}: tryboot={tb} slot ativo={} (uptime no inicio {t_ini} ms)", ativo.letra()));
    match passo {
        0 => {
            ulib::fs::remove("/dados/update/update_ab_ciclo.log");
            let mut cfg = [0u8; 4096];
            registra_config(&mut r, "no inicio (alterado pelo pacote)");
            prog(format_args!("config.txt registrado"));
            // medida isolada da velocidade do SHA-256 em memoria (sem cartao): separa "SHA lento" de "leitura da FAT lenta"
            #[allow(static_mut_refs)]
            {
                let t0 = ulib::uptime_ms();
                let mut h = Sha256::new();
                h.update(unsafe { &LOTE[..256 * 1024] });
                let _ = h.finish();
                prog(format_args!("SHA-256 em RAM: 256 KiB em {} ms", ulib::uptime_ms() - t0));
            }
            // sonda da leitura da FAT (um read_at de 4 KiB em duas posicoes): separa "custo cresce com a posicao" de "setor lento"
            #[allow(static_mut_refs)]
            for pos in [0u64, 1 << 20] {
                let t0 = ulib::uptime_ms();
                let n = ulib::fs::read_at("/leanos.img", pos, unsafe { &mut LOTE[..4096] });
                prog(format_args!("sonda read_at /leanos.img pos {pos} 4 KiB: {:?} bytes em {} ms", n, ulib::uptime_ms() - t0));
            }
            let cfg_ok = fs.ler("/config.txt", &mut cfg).and_then(|n| core::str::from_utf8(&cfg[..n]).ok().map(ab::config_com_include)).unwrap_or(false);
            if !cfg_ok {
                bad(&mut r, "config_include", format_args!("o config.txt do cartao nao tem `include slot.txt` (grave o pacote com o novo config.txt pelo PC)"));
            } else if ativo != Slot::A || tb {
                bad(&mut r, "ponto_de_partida", format_args!("esperava boot normal no slot A (ativo={}, tryboot={})", ativo.letra(), tb));
            } else {
                let sz = ulib::fs::stat("/leanos.img").map(|s| s.0).unwrap_or(0);
                match local_hash("/leanos.img", sz) {
                    None => bad(&mut r, "kernel_a", format_args!("nao consegui ler /leanos.img")),
                    Some(h) => match ab::preparar(&mut fs, "/leanos.img", sz, &h, 0) {
                        Ok(alvo) => {
                            r.ok("preparar_b", format_args!("kernel ({} bytes) copiado e conferido no slot {}; pendente.txt e tryboot.txt criados", sz, alvo.letra()));
                            fs.gravar(EST, b"1\n");
                            reboot = Some(true);
                        }
                        Err(e) => bad(&mut r, "preparar_b", format_args!("{e:?}")),
                    },
                }
            }
        }
        1 => {
            if tb && tem_b && ativo == Slot::B && ab::ler_pendente(&fs).is_none() && !fs.existe("/tryboot.txt") {
                r.ok("tryboot_slot_b", format_args!("subiu em tryboot no slot B (bootargs '{}'), o ab-boot confirmou: slot.txt criado, pendente e tryboot.txt apagados", ba.as_str()));
                fs.gravar(EST, b"2\n");
                reboot = Some(false);
            } else {
                bad(&mut r, "tryboot_slot_b", format_args!("tryboot={} bootargs='{}' ativo={} pendente={} tryboot.txt={}", tb, ba.as_str(), ativo.letra(), ab::ler_pendente(&fs).is_some(), fs.existe("/tryboot.txt")));
            }
        }
        2 => {
            if !tb && tem_b && ativo == Slot::B {
                r.ok("boot_normal_slot_b", format_args!("boot NORMAL (sem tryboot) subiu no slot B pelo include do config.txt (bootargs '{}')", ba.as_str()));
                let sz = ulib::fs::stat("/leanos-b.img").map(|s| s.0).unwrap_or(0);
                match local_hash("/leanos-b.img", sz) {
                    None => bad(&mut r, "kernel_b", format_args!("nao consegui ler /leanos-b.img")),
                    Some(h) => match ab::preparar(&mut fs, "/leanos-b.img", sz, &h, 0) {
                        Ok(alvo) => {
                            r.ok("preparar_a", format_args!("kernel conferido no slot {} (o slot ativo B nao foi tocado)", alvo.letra()));
                            fs.gravar(EST, b"3\n");
                            reboot = Some(true);
                        }
                        Err(e) => bad(&mut r, "preparar_a", format_args!("{e:?}")),
                    },
                }
            } else {
                bad(&mut r, "boot_normal_slot_b", format_args!("tryboot={} bootargs='{}' ativo={}: o include do config.txt NAO levou ao slot B", tb, ba.as_str(), ativo.letra()));
            }
        }
        3 => {
            if tb && tem_a && ativo == Slot::A && ab::ler_pendente(&fs).is_none() && !fs.existe("/slot.txt") {
                r.ok("tryboot_slot_a", format_args!("subiu em tryboot no slot A (bootargs '{}'), ab-boot confirmou: slot.txt apagado", ba.as_str()));
                fs.gravar(EST, b"4\n");
                reboot = Some(false);
            } else {
                bad(&mut r, "tryboot_slot_a", format_args!("tryboot={} bootargs='{}' ativo={} slot.txt={}", tb, ba.as_str(), ativo.letra(), fs.existe("/slot.txt")));
            }
        }
        _ => {
            if !tb && !tem_b && ativo == Slot::A {
                r.ok("boot_normal_slot_a", format_args!("boot normal de volta no slot A (bootargs '{}')", ba.as_str()));
            } else {
                bad(&mut r, "boot_normal_slot_a", format_args!("tryboot={} bootargs='{}' ativo={}", tb, ba.as_str(), ativo.letra()));
            }
        }
    }
    prog(format_args!("rodada pronta: falhas={} reiniciar={:?}", r.falha, reboot));
    let falhou = r.falha > 0;
    if falhou || reboot.is_none() {
        registra_config(&mut r, "no fim");
    }
    if falhou {
        // volta ao estado de partida: slot A ativo, sem restos
        for f in ["/tryboot.txt", "/pendente.txt", "/slot.txt", EST] {
            fs.remover(f);
        }
        r.info("limpeza", format_args!("voltei ao slot A (slot.txt, pendente e tryboot.txt removidos); /leanos-b.img fica no cartao"));
    } else if reboot.is_none() {
        for f in [EST, "/slot-a.txt", "/slot-b.txt", "/leanos-b.img"] {
            fs.remover(f);
        }
        r.info("limpeza", format_args!("ciclo terminado; /leanos-b.img e as marcas removidos"));
    } else {
        r.manual("reinicio", format_args!("reiniciando em 5 s ({}); depois rode `source /testes.sh` de novo", if reboot == Some(true) { "com tryboot" } else { "normal" }));
    }
    let dur = ulib::uptime_ms() - t_ini;
    r.info("duracao", format_args!("passo {passo}: {dur} ms de app nesta rodada, dos quais {} ms em hashes de arquivo grande da FAT (cada rodada e um boot; o diario completo esta em progresso.txt)", HASH_MS.load(core::sync::atomic::Ordering::Relaxed)));
    let veredito = if falhou { "FALHA" } else if reboot.is_some() { "PARCIAL" } else { "OK" };
    fecha_teste(dir, NOME, &r, veredito, 0);
    if let Some(t) = reboot {
        ulib::sleep(5000);
        if t { ulib::reboot_tryboot() } else { ulib::reboot() }
    }
}

fn main() {
    let args_all = ulib::args();
    VERBOSO.store(args_all.split(' ').any(|t| t == "verbose"), core::sync::atomic::Ordering::Relaxed);
    // `nota=` leva o resto da linha (texto livre da pessoa)
    let (args, nota) = match args_all.find("nota=") {
        Some(i) => (&args_all[..i], &args_all[i + 5..]),
        None => (args_all, ""),
    };
    let mut it = args.split(' ').filter(|t| !t.is_empty());
    let cmd = it.next().unwrap_or("");
    let mut o = Opts { url: Text::new(), stage: DEFAULT_STAGE, pub_hex: PUB_HEX, forcar: false, grava: false };
    for t in it {
        if let Some(v) = t.strip_prefix("url=") {
            o.url.clear();
            o.url.push_str(v);
        } else if let Some(v) = t.strip_prefix("seg=") {
            SEG_TAM.store(v.parse::<u64>().unwrap_or(1 << 20), core::sync::atomic::Ordering::Relaxed);
        } else if let Some(v) = t.strip_prefix("stage=") {
            o.stage = v;
        } else if let Some(v) = t.strip_prefix("pub=") {
            o.pub_hex = v;
        } else if t == "grava" {
            o.grava = true;
        } else if let Some(v) = t.strip_prefix("instalado=") {
            INSTALADO_TESTE.store(v.parse().unwrap_or(0), core::sync::atomic::Ordering::Relaxed);
        } else if t == "forcar" {
            o.forcar = true;
        }
    }
    if cmd == "vazao" {
        if o.url.as_str().is_empty() {
            o.url.push_str(cfg_valor("url").as_str());
        }
        vazao(&o, args);
        return;
    }
    if cmd == "batimento" {
        batimento(args);
        return;
    }
    if cmd == "coletar" {
        coletar(args);
        return;
    }
    if cmd == "report-problema" {
        let salvar = args.split(' ').any(|t| t == "salvar");
        if let Err(e) = relatorio_problema(&o, salvar, nota) {
            ulib::logln!("FALHA relatorio: {e}");
            ulib::exit(1);
        }
        return;
    }
    let selftest_dir = if matches!(cmd, "selftest" | "tryboot-teste" | "ab-include-teste" | "ab-ciclo" | "hash-medida" | "real" | "retorno") { args.split(' ').filter(|t| !t.is_empty()).nth(1).filter(|d| d.starts_with('/')) } else { None };
    if cmd == "ab-include-teste" {
        ab_include_teste(selftest_dir.unwrap_or("/dados/testes/update_ab_include"));
        return;
    }
    if cmd == "retorno" {
        retorno_arvore(selftest_dir.unwrap_or("/dados/testes"));
        return;
    }
    if cmd == "ab-ciclo-passo" {
        // so devolve o passo do ciclo como codigo de saida (o teste.sh escolhe o `tstep` da tela)
        let mut eb = [0u8; 16];
        let p = ulib::read_file("/dados/update/ab-ciclo.txt", &mut eb).and_then(|n| core::str::from_utf8(&eb[..n]).ok()).and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(0);
        ulib::exit(p as i64);
    }
    if cmd == "hash-medida" {
        hash_medida(selftest_dir.unwrap_or("/dados/testes/update_hash"));
        return;
    }
    if cmd == "ab-ciclo" {
        ab_ciclo(selftest_dir.unwrap_or("/dados/testes/update_ab_ciclo"));
        return;
    }
    if cmd == "tryboot-teste" {
        tryboot_teste(selftest_dir.unwrap_or("/dados/testes/update_tryboot"));
        return;
    }
    if cmd == "report" {
        report_cmd(&o, args);
        return;
    }
    if cmd == "ab-boot" {
        ab_boot(&o);
        return;
    }
    if matches!(cmd, "install" | "instalar") {
        if let Err(e) = instalar(&o) {
            ulib::logln!("FALHA update: {e}");
            guarda_ultimo(&o, "FALHA update: ", e);
            falha_log("instalar", e);
            ulib::exit(1);
        }
        return;
    }
    if cmd != "check" && cmd != "apply" && cmd != "selftest" && cmd != "real" && cmd != "auto" && cmd != "autoboot" {
        println!("uso: update check|apply [url=host[:porta]/prefixo] [stage=/dados/update] [verbose]   (sem verbose: so FALHA e RESULTADO na tela)");
        println!("     update auto [url=...]   baixa o pacote mais novo do servidor, confere e instala (apply + install; reinicia em tryboot se o kernel mudou)");
        println!("     update coletar [dir=/dados/testes]   manda os resultados de `testes` ao Worker de retorno (precisa de /retorno.key); o PC traz com coletar-remoto.ps1");
        println!("     update install [stage=/dados/update]   (apelido: instalar) aplica o pacote ja baixado e verificado: kernel pelo A/B (tryboot) e depois bin/lib");
        println!("     update ab-boot   (chamado pelo kernel quando ha /pendente.txt) confirma o kernel novo ou registra que voltou");
        println!("     update report-problema [salvar] [nota=texto livre]   mostra (e com `salvar` grava em /dados/relatorios) um relatorio; nao envia nada");
        ulib::exit(2);
    }
    if o.url.as_str().is_empty() {
        let mut b = [0u8; 256];
        if let Some(n) = ulib::read_file("/update.cfg", &mut b) {
            let t = core::str::from_utf8(&b[..n]).unwrap_or("");
            if let Some(v) = t.lines().find_map(|l| l.trim().strip_prefix("url=")) {
                o.url.push_str(v.trim());
            }
        }
    }
    if o.url.as_str().is_empty() {
        ulib::logln!("FALHA update: sem servidor (use url=host[:porta]/prefixo ou /update.cfg com a linha url=...)");
        ulib::exit(1);
    }
    if cmd == "real" {
        let marca = args.split(' ').find_map(|t| t.strip_prefix("marca=")).unwrap_or("real1");
        real(selftest_dir.unwrap_or("/dados/testes/update_real"), marca, &o);
        return;
    }
    if cmd == "auto" || cmd == "autoboot" {
        // um comando so para quem esta no Pi: baixa (apply) e instala (install). Sem pacote mais novo: "em dia", sem staging e sem reiniciar.
        // `autoboot` (chamado no INICIO do /testes.sh) so age com a linha `auto=on` no /update.cfg e NUNCA repete um pacote que ja
        // tentou e que nao confirmou (o A/B volta ao kernel antigo, que rodaria o autorun e tentaria o mesmo pacote para sempre).
        if cmd == "autoboot" && cfg_valor("auto").as_str() != "on" {
            return;
        }
        TELA.store(true, core::sync::atomic::Ordering::Relaxed);
        #[allow(static_mut_refs)]
        unsafe {
            PROG_DIR.clear();
            PROG_DIR.push_str("/dados/update");
        }
        tela(format_args!("update: iniciando ({})", if o.url.as_str().contains('/') { "canal teste" } else { "canal publico" }));
        // `autoboot` (testes.sh): ate 60 s de rede no total (rede, DHCP/DNS, conexao, manifesto, download); depois disso (ou em qualquer
        // falha) o teste segue com o kernel atual e o app sai com codigo 0. A instalacao local (hash/copia/A/B) fica fora do prazo.
        let gracioso = cmd == "autoboot" || args.split(' ').any(|t| t == "gracioso");
        if gracioso {
            rastro_inicio();
            GRACIOSO_DL.store(args.split(' ').find_map(|t| t.strip_prefix("prazo_dl=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(480).clamp(10, 1800), core::sync::atomic::Ordering::Relaxed);
            prazo_define(args.split(' ').find_map(|t| t.strip_prefix("prazo=")).and_then(|v| v.parse::<u64>().ok()).unwrap_or(60).clamp(5, 600));
        }
        passo("abrir a rede");
        let r = run("apply", &o).and_then(|_| {
            PRAZO_FIM.store(0, core::sync::atomic::Ordering::Relaxed);
            passo("instalacao");
            if EM_DIA.load(core::sync::atomic::Ordering::Relaxed) {
                return Ok(()); // em dia: termina com sucesso (codigo 0), sem verificar nem instalar o staging
            }
            if ulib::fs::stat(path(format_args!("{}/manifest.txt", o.stage)).as_str()).is_none() {
                return Ok(());
            }
            let n = staging_manifesto(&o)?.pacote;
            if n > installed() || o.forcar {
                const TENTADO: &str = "/dados/update/auto-tentado.txt";
                let mut tb = [0u8; 64];
                let ja = ulib::read_file(TENTADO, &mut tb)
                    .and_then(|k| core::str::from_utf8(&tb[..k]).ok())
                    .is_some_and(|t| t.split_whitespace().any(|x| x.parse::<u32>().ok() == Some(n)));
                if ja && cmd == "autoboot" && !o.forcar {
                    println!("RESULTADO update: pacote #{n:04} ja foi tentado e nao confirmou; nao repito (para tentar de novo: apague /dados/update/auto-tentado.txt)");
                    return Ok(());
                }
                ulib::fs::mkdir("/dados/update");
                ulib::fs::write(TENTADO, path(format_args!("{n}\n")).as_str().as_bytes());
            }
            instalar(&o)
        });
        if let Err(e) = r {
            println!("FALHA update: {e}");
            guarda_ultimo(&o, "FALHA update: ", e);
            sai_falha(gracioso, passo_atual(), e);
        }
        rastro_fim(true);
        return;
    }
    if cmd == "selftest" {
        selftest(selftest_dir.unwrap_or("/dados/testes/update"), &o);
        return;
    }
    if let Err(e) = run(cmd, &o) {
        ulib::logln!("FALHA update: {e}");
        guarda_ultimo(&o, "FALHA update: ", e);
        falha_log(passo_atual(), e);
        ulib::exit(1);
    }
}
