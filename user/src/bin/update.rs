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
    let t_ini = uptime_ms();
    let tcp: Tcp = net.tcp_connect(s.ip, s.port).ok_or("sem socket TCP livre")?;
    if !wait(net, 8000, |_| {
        let st = tcp.state();
        st.is_established() || st.is_closed()
    }) || !tcp.state().is_established()
    {
        return Err("a conexao TCP nao abriu");
    }
    let t_conn = uptime_ms();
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
    let t_v = uptime_ms();
    let valida = updcore::verify_manifest(&buf[..n], sig_out.as_str(), pub_hex);
    stats().verif_ms = uptime_ms() - t_v;
    if !valida {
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
    println!("RESULTADO update: {}", t.as_str());
    guarda_ultimo(o, "RESULTADO update: ", t.as_str());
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
        println!("RESULTADO relatorio: so mostrado; nada foi gravado nem enviado. Para salvar: update report-problema salvar [nota=...]");
        return Ok(());
    }
    let (y, mo, d, h, mi, se) = ulib::clock::civil(ulib::clock::now());
    ulib::fs::mkdir("/dados/relatorios");
    let dest = path(format_args!("/dados/relatorios/{y:04}{mo:02}{d:02}-{h:02}{mi:02}{se:02}.txt"));
    if !ulib::fs::write(dest.as_str(), texto.as_bytes()) {
        return Err("nao consegui salvar em /dados/relatorios (a particao DADOS esta montada?)");
    }
    println!("RESULTADO relatorio: salvo em {} (nada foi enviado pela rede)", dest.as_str());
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
    let mut net = Net::open()?;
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

fn run_net(cmd: &str, o: &Opts, net: &mut Net) -> Res<()> {
    let t_conn = uptime_ms();
    let s = connect(net, o.url.as_str())?;
    stats().dns_ms = uptime_ms() - t_conn;
    let mut sig = Text::<160>::new();
    let t_man = uptime_ms();
    let n = fetch_manifest(net, &s, o.pub_hex, &mut sig)?;
    stats().manifesto_ms = uptime_ms() - t_man;
    let text = core::str::from_utf8(&mani_buf()[..n]).map_err(|_| "manifesto nao e texto")?;
    let m = Manifest::parse(text)?;
    let atual = if o.forcar { 0 } else { installed() };
    println!("OK assinatura: manifesto do pacote #{:04} (commit {}, {} arquivos) confere com a chave publica", m.pacote, m.commit, m.count);
    stats().pacote = m.pacote;
    stats().arquivos = m.count as u32;
    println!("INFO instalado: #{:04}", atual);
    if m.pacote <= atual {
        resultado(o, format_args!("em dia (o pacote do servidor #{:04} nao e mais novo que o instalado #{:04})", m.pacote, atual));
        return Ok(());
    }
    if cmd == "check" {
        let p = plan(&m, |_| Ok(()))?;
        println!("INFO mudancas: {} novos, {} alterados, {} iguais; {} bytes a baixar", p.new, p.changed, p.same, p.bytes);
        resultado(o, format_args!("ha o pacote #{:04}; rode `update apply` para baixar", m.pacote));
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
    let mut reusados = 0u32;
    let mut bytes_baixados = 0u64;
    let p = plan(&m, |e| {
        let hx = fmt_hash(&e.sha);
        let dest = path(format_args!("{}/{}", blobs.as_str(), hx.as_str()));
        if grava && local_hash(dest.as_str(), e.size) == Some(e.sha) {
            reusados += 1;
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
        let got = get(net, &s, rel.as_str(), |c| {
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
        println!("INFO mudancas: {} novos, {} alterados, {} iguais", p.new, p.changed, p.same);
        println!("INFO baixados: {} arquivos, {} bytes em {} ms", baixados, bytes_baixados, ms);
        resultado(o, format_args!("pacote #{:04} baixado e conferido (dry-run: nada foi gravado)", m.pacote));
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
    resultado(o, format_args!("pacote #{:04} baixado e conferido no staging (o cartao NAO foi alterado; a troca e a fase 3)", m.pacote));
    Ok(())
}

// ------------------------------------------------------------------ autoteste (docs/TESTES.md, sessao `update`)

/// Linhas do resultado.txt: `OK nome: detalhe`, `FALHA ...`, `INFO ...`, `MANUAL ...`.
struct Rel {
    corpo: Text<3072>,
    ok: u32,
    falha: u32,
}
impl Rel {
    fn linha(&mut self, tipo: &str, nome: &str, a: core::fmt::Arguments) {
        let mut t = Text::<240>::new();
        let _ = write!(t, "{tipo} {nome}");
        let mut d = Text::<200>::new();
        let _ = d.write_fmt(a);
        if !d.as_str().is_empty() {
            let _ = write!(t, ": {}", d.as_str());
        }
        println!("{}", t.as_str());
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
    println!("[selftest update] RESULTADO update {veredito} {}/{}", r.ok, r.ok + r.falha);
    ulib::fs::mkdir(dir);
    let p = path(format_args!("{dir}/resultado.txt"));
    if !ulib::fs::write(p.as_str(), out.as_str().as_bytes()) {
        println!("[selftest update] nao foi possivel gravar {} (sem cartao ou pasta inexistente)", p.as_str());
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
    let mut sb = [0u8; 1024];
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
    println!("[tryboot-teste] RESULTADO update_tryboot {veredito} {}/{}", r.ok, r.ok + r.falha);
    ulib::fs::mkdir(dir);
    let p = path(format_args!("{dir}/resultado.txt"));
    ulib::fs::write(p.as_str(), out.as_str().as_bytes());
    if reiniciar {
        ulib::sleep(5000);
        ulib::reboot_tryboot();
    }
}

fn main() {
    let args_all = ulib::args();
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
        } else if let Some(v) = t.strip_prefix("stage=") {
            o.stage = v;
        } else if let Some(v) = t.strip_prefix("pub=") {
            o.pub_hex = v;
        } else if t == "grava" {
            o.grava = true;
        } else if t == "forcar" {
            o.forcar = true;
        }
    }
    if cmd == "report-problema" {
        let salvar = args.split(' ').any(|t| t == "salvar");
        if let Err(e) = relatorio_problema(&o, salvar, nota) {
            println!("FALHA relatorio: {e}");
            ulib::exit(1);
        }
        return;
    }
    let selftest_dir = if cmd == "selftest" || cmd == "tryboot-teste" { args.split(' ').filter(|t| !t.is_empty()).nth(1).filter(|d| d.starts_with('/')) } else { None };
    if cmd == "tryboot-teste" {
        tryboot_teste(selftest_dir.unwrap_or("/dados/testes/update_tryboot"));
        return;
    }
    if cmd != "check" && cmd != "apply" && cmd != "selftest" {
        println!("uso: update check|apply [url=host[:porta]/prefixo] [stage=/dados/update]");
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
        println!("FALHA update: sem servidor (use url=host[:porta]/prefixo ou /update.cfg com a linha url=...)");
        ulib::exit(1);
    }
    if cmd == "selftest" {
        selftest(selftest_dir.unwrap_or("/dados/testes/update"), &o);
        return;
    }
    if let Err(e) = run(cmd, &o) {
        println!("FALHA update: {e}");
        guarda_ultimo(&o, "FALHA update: ", e);
        ulib::exit(1);
    }
}
