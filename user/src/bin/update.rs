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
use ulib::{println, uptime_ms};
use updcore::{hex_encode, parse_head, Entry, Manifest, Sha256};

ulib::entry!(main);

/// Chave publica de assinatura (gerada por `pkg-publish.ps1 -Keygen`).
const PUB_HEX: &str = include_str!("../../../cloud/pkg-sign.pub");
const DEFAULT_STAGE: &str = "/dados/update";

static mut MANI: [u8; 65536] = [0; 65536];
static mut CHUNK: [u8; 16384] = [0; 16384];

#[allow(static_mut_refs)]
fn mani_buf() -> &'static mut [u8; 65536] {
    unsafe { &mut MANI }
}
#[allow(static_mut_refs)]
fn chunk_buf() -> &'static mut [u8; 16384] {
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

fn wait(net: &mut Net, max_ms: u64, mut done: impl FnMut(&mut Net) -> bool) -> bool {
    let t0 = uptime_ms();
    loop {
        net.poll();
        if done(net) {
            return true;
        }
        if uptime_ms() - t0 >= max_ms {
            return false;
        }
        ulib::yield_now();
    }
}

fn connect(net: &mut Net, url: &str) -> Res<Server> {
    let (host, port, prefix) = parse_url(url)?;
    if !wait(net, 20_000, |n| n.configured()) {
        return Err("sem rede: o DHCP nao configurou em 20 s");
    }
    let ip = match parse_ipv4(host.as_str()) {
        Some(ip) => ip,
        None => {
            let q = net.dns_start(host.as_str()).ok_or("nao foi possivel iniciar o DNS")?;
            let mut res = Dns::Pending;
            wait(net, 8000, |n| {
                res = n.dns_result(q);
                res != Dns::Pending
            });
            match res {
                Dns::Ip(ip) => ip,
                _ => return Err("o DNS nao resolveu o servidor"),
            }
        }
    };
    Ok(Server { ip, port, host, prefix })
}

/// GET `rel` (relativo ao prefixo). Entrega o corpo em pedacos a `body` (que devolve false para abortar) e retorna o
/// total de bytes do corpo. Exige status 200 e confere o Content-Length. Cada GET abre uma conexao (HTTP/1.0).
fn get(net: &mut Net, s: &Server, rel: &str, mut body: impl FnMut(&[u8]) -> bool) -> Res<u64> {
    let tcp: Tcp = net.tcp_connect(s.ip, s.port).ok_or("sem socket TCP livre")?;
    if !wait(net, 8000, |_| {
        let st = tcp.state();
        st.is_established() || st.is_closed()
    }) || !tcp.state().is_established()
    {
        return Err("a conexao TCP nao abriu");
    }
    let req = path(format_args!(
        "GET {}{}/{} HTTP/1.0\r\nHost: {}\r\nUser-Agent: LeanOS-update\r\nConnection: close\r\n\r\n",
        if s.prefix.as_str().is_empty() { "" } else { "/" },
        s.prefix.as_str(),
        rel,
        s.host.as_str()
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
                ulib::yield_now();
            }
        }
    }
    let chunk = chunk_buf();
    let mut filled = 0usize; // bytes do cabecalho acumulados em chunk
    let mut head = None;
    let mut total = 0u64;
    let mut last = uptime_ms();
    loop {
        net.poll();
        let room = if head.is_none() { &mut chunk[filled..] } else { &mut chunk[..] };
        let n = if room.is_empty() { Some(0) } else { tcp.read(room) };
        match n {
            Some(n) if n > 0 => {
                last = uptime_ms();
                if head.is_none() {
                    filled += n;
                    if let Some(h) = parse_head(&chunk[..filled]) {
                        if h.status != 200 {
                            return Err(if h.status == 404 { "HTTP 404: arquivo nao existe no servidor" } else { "HTTP diferente de 200" });
                        }
                        let first = &chunk[h.body_at..filled];
                        total += first.len() as u64;
                        if !first.is_empty() && !body(first) {
                            return Err("gravacao/conferencia recusou o corpo");
                        }
                        head = Some(h);
                    } else if filled == chunk.len() {
                        return Err("cabecalho HTTP grande demais");
                    }
                } else {
                    total += n as u64;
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
                if uptime_ms() - last > 15_000 {
                    return Err("o servidor parou de enviar (15 s)");
                }
                ulib::yield_now();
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
            return false;
        }
        buf[n..n + c.len()].copy_from_slice(c);
        n += c.len();
        true
    })?;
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
    if !updcore::verify_manifest(&buf[..n], sig_out.as_str(), pub_hex) {
        return Err("ASSINATURA DO MANIFESTO INVALIDA: nada sera usado");
    }
    Ok(n)
}

/// Hash do arquivo local (None se nao existe ou nao e arquivo).
fn local_hash(p: &str, expect_size: u64) -> Option<[u8; 32]> {
    let mut r = ulib::fs::Reader::open(p)?;
    if r.size() != expect_size {
        return None;
    }
    let mut h = Sha256::new();
    let chunk = chunk_buf();
    loop {
        let n = r.read(&mut chunk[..])?;
        if n == 0 {
            break;
        }
        h.update(&chunk[..n]);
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
fn plan(m: &Manifest, mut each: impl FnMut(&Entry) -> Res<()>) -> Res<Plan> {
    let mut p = Plan::default();
    for e in m.entries() {
        let e = e?;
        let local = path(format_args!("/{}", e.path));
        let existe = ulib::fs::stat(local.as_str()).is_some_and(|(_, dir)| !dir);
        if existe && local_hash(local.as_str(), e.size) == Some(e.sha) {
            p.same += 1;
            continue;
        }
        if existe { p.changed += 1 } else { p.new += 1 }
        p.bytes += e.size;
        each(&e)?;
    }
    Ok(p)
}

fn installed() -> u32 {
    let mut b = [0u8; 256];
    match ulib::read_file("/pacote.txt", &mut b) {
        Some(n) => updcore::pacote_instalado(core::str::from_utf8(&b[..n]).unwrap_or("")),
        None => 0,
    }
}

struct Opts<'a> {
    url: Text<160>,
    stage: &'a str,
    pub_hex: &'a str,
}

fn run(cmd: &str, o: &Opts) -> Res<()> {
    if !ulib::net::nic_present() {
        return Err("este sistema nao tem placa de rede");
    }
    let mut net = Net::open()?;
    let s = connect(&mut net, o.url.as_str())?;
    let mut sig = Text::<160>::new();
    let n = fetch_manifest(&mut net, &s, o.pub_hex, &mut sig)?;
    let text = core::str::from_utf8(&mani_buf()[..n]).map_err(|_| "manifesto nao e texto")?;
    let m = Manifest::parse(text)?;
    let atual = installed();
    println!("OK assinatura: manifesto do pacote #{:04} (commit {}, {} arquivos) confere com a chave publica", m.pacote, m.commit, m.count);
    println!("INFO instalado: #{:04}", atual);
    if m.pacote <= atual {
        println!("RESULTADO update: em dia (o pacote do servidor #{:04} nao e mais novo que o instalado #{:04})", m.pacote, atual);
        return Ok(());
    }
    if cmd == "check" {
        let p = plan(&m, |_| Ok(()))?;
        println!("INFO mudancas: {} novos, {} alterados, {} iguais; {} bytes a baixar", p.new, p.changed, p.same, p.bytes);
        println!("RESULTADO update: ha o pacote #{:04}; rode `update apply` para baixar", m.pacote);
        return Ok(());
    }
    // apply: staging em o.stage (NAO mexe no cartao)
    let blobs = path(format_args!("{}/blobs", o.stage));
    let grava = o.stage != "-";
    if grava {
        ulib::fs::mkdir(o.stage);
        ulib::fs::mkdir(blobs.as_str());
        // pronto.txt some enquanto o staging nao esta completo
        ulib::fs::remove(path(format_args!("{}/pronto.txt", o.stage)).as_str());
    }
    let t0 = uptime_ms();
    let mut baixados = 0u32;
    let mut bytes_baixados = 0u64;
    let p = plan(&m, |e| {
        let hx = fmt_hash(&e.sha);
        let dest = path(format_args!("{}/{}", blobs.as_str(), hx.as_str()));
        if grava && local_hash(dest.as_str(), e.size) == Some(e.sha) {
            return Ok(()); // ja baixado antes (retomada)
        }
        let mut w = if grava {
            ulib::fs::remove(dest.as_str());
            Some(ulib::fs::Writer::begin(dest.as_str(), e.size).ok_or("nao consegui criar o arquivo de staging (pasta/espaco?)")?)
        } else {
            None
        };
        let mut h = Sha256::new();
        let rel = path(format_args!("blobs/{}", hx.as_str()));
        let got = get(&mut net, &s, rel.as_str(), |c| {
            h.update(c);
            w.as_mut().is_none_or(|w| w.write(c))
        });
        match got {
            Ok(total) if total == e.size && h.finish() == e.sha => {
                if w.take().is_some_and(|w| !w.finish()) {
                    return Err("falha ao concluir o arquivo de staging");
                }
            }
            Ok(_) => {
                if let Some(w) = w.take() {
                    w.abort();
                }
                println!("FALHA {}: tamanho ou SHA-256 diferente do manifesto", e.path);
                return Err("arquivo baixado nao confere com o manifesto: descartado");
            }
            Err(er) => {
                if let Some(w) = w.take() {
                    w.abort();
                }
                println!("FALHA {}: {}", e.path, er);
                return Err(er);
            }
        }
        baixados += 1;
        bytes_baixados += e.size;
        println!("OK baixado {} ({} bytes)", e.path, e.size);
        Ok(())
    })?;
    if !grava {
        let ms = uptime_ms() - t0;
        println!("INFO mudancas: {} novos, {} alterados, {} iguais", p.new, p.changed, p.same);
        println!("INFO baixados: {} arquivos, {} bytes em {} ms", baixados, bytes_baixados, ms);
        println!("RESULTADO update: pacote #{:04} baixado e conferido (dry-run: nada foi gravado)", m.pacote);
        return Ok(());
    }
    ulib::fs::remove(path(format_args!("{}/manifest.txt", o.stage)).as_str());
    ulib::fs::remove(path(format_args!("{}/manifest.sig", o.stage)).as_str());
    if !ulib::fs::write(path(format_args!("{}/manifest.txt", o.stage)).as_str(), text.as_bytes())
        || !ulib::fs::write(path(format_args!("{}/manifest.sig", o.stage)).as_str(), sig.as_str().as_bytes())
    {
        return Err("nao consegui gravar o manifesto no staging");
    }
    let pronto = path(format_args!("pacote {}\n", m.pacote));
    if !ulib::fs::write(path(format_args!("{}/pronto.txt", o.stage)).as_str(), pronto.as_str().as_bytes()) {
        return Err("nao consegui gravar pronto.txt");
    }
    let ms = uptime_ms() - t0;
    println!("INFO mudancas: {} novos, {} alterados, {} iguais", p.new, p.changed, p.same);
    println!("INFO baixados: {} arquivos, {} bytes em {} ms", baixados, bytes_baixados, ms);
    println!("RESULTADO update: pacote #{:04} baixado e conferido em {} (o cartao NAO foi alterado; a troca e a fase 3)", m.pacote, o.stage);
    Ok(())
}

fn main() {
    let args = ulib::args();
    let mut it = args.split(' ').filter(|t| !t.is_empty());
    let cmd = it.next().unwrap_or("");
    let mut o = Opts { url: Text::new(), stage: DEFAULT_STAGE, pub_hex: PUB_HEX };
    for t in it {
        if let Some(v) = t.strip_prefix("url=") {
            o.url.clear();
            o.url.push_str(v);
        } else if let Some(v) = t.strip_prefix("stage=") {
            o.stage = v;
        } else if let Some(v) = t.strip_prefix("pub=") {
            o.pub_hex = v;
        }
    }
    if cmd != "check" && cmd != "apply" {
        println!("uso: update check|apply [url=host[:porta]/prefixo] [stage=/dados/update]");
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
        println!("FALHA update: sem servidor (use url=host[:porta]/prefixo ou /update.cfg com a linha url=...)");
        ulib::exit(1);
    }
    if let Err(e) = run(cmd, &o) {
        println!("FALHA update: {e}");
        ulib::exit(1);
    }
}
