//! netdemo: exemplo de app que usa a pilha TCP/IP compartilhada (/LIB/NET).
//!
//! Mostra a rede (placa, MAC, IP do DHCP, gateway, DNS) e faz, sem bloquear: resolver um nome (DNS),
//! pingar o gateway e um GET HTTP simples (porta 80) no endereço escolhido, mostrando o começo da
//! resposta. D6: GET | DNS | Ping | Info; teclado: g, d, p, i e `t` para digitar outro endereço
//! (`host[:porta][/caminho]`). Com os argumentos `auto <host[:porta]> <caminho>` ele faz o GET sozinho e
//! sai. Com `selftest <pasta> [http=host[:porta]/caminho] [ping=IP]` roda o AUTOTESTE (docs/TESTES.md): verifica a
//! biblioteca, a placa/driver, o link, o DHCP, ping, TCP, UDP, DNS e um GET HTTP em até ~45 s, sem ninguém
//! (o que depende de cabo ou servidor ausente vira INFO/MANUAL, nunca FALHA) e grava `resultado.txt` e
//! `info.txt` na pasta (`/testes/rede/teste.sh` chama `netdemo selftest $1`).
//!
//! A linha abaixo é o que leva a biblioteca ao kernel e ao cartão: sem nenhum app escolhido que a
//! declare, o /LIB/NET nem é gravado.
//@ usa: net
#![no_std]
#![no_main]

use ulib::app::{self, App};
use ulib::net::{parse_ipv4, Dns, Net, Ping, Tcp};
use ulib::text::Text;
use ulib::{print, println};

ulib::entry!(main);

const POS_GET: usize = 0;
const POS_DNS: usize = 1;
const POS_PING: usize = 2;
const POS_INFO: usize = 3;
const ICONS: [(usize, &[u8]); 4] = [
    (POS_GET, ulib::icon!("netdemo/k0")),
    (POS_DNS, ulib::icon!("netdemo/k1")),
    (POS_PING, ulib::icon!("netdemo/k2")),
    (POS_INFO, ulib::icon!("netdemo/k3")),
];

const DEFAULT_TARGET: &str = "example.com/";
/// Tempo máximo de cada etapa (ms).
const STEP_MS: u64 = 8000;

enum Job {
    Idle,
    /// Resolvendo o nome; depois conecta (`get`) ou só mostra o IP.
    Resolving { q: i32, get: bool },
    Connecting { tcp: Tcp },
    /// Pedido enviado; lendo a resposta.
    Reading { tcp: Tcp },
    Pinging { id: i32 },
}

struct Demo {
    net: Option<Net>,
    job: Job,
    target: Text<96>,
    host: Text<64>,
    port: u16,
    path: Text<80>,
    t0: u64,
    auto: bool,
    quit: bool,
    editing: bool,
    announced: bool,
    resp: [u8; 4096],
    got: usize,
}

impl Demo {
    fn new() -> Self {
        let args = ulib::args();
        let mut auto = false;
        let mut target = Text::<96>::from_str(DEFAULT_TARGET);
        let mut it = args.split(' ').filter(|t| !t.is_empty());
        if it.next() == Some("auto") {
            auto = true;
            let host = it.next().unwrap_or("example.com");
            let path = it.next().unwrap_or("/");
            target = Text::from_str(host);
            target.push_str(path);
        }
        Demo {
            net: None,
            job: Job::Idle,
            target,
            host: Text::new(),
            port: 80,
            path: Text::new(),
            t0: 0,
            auto,
            quit: false,
            editing: false,
            announced: false,
            resp: [0; 4096],
            got: 0,
        }
    }

    fn info(&mut self) {
        let mut buf = [0u8; 1024];
        let Some(net) = self.net.as_mut() else { return };
        for line in net.info(&mut buf).lines() {
            println!("  {line}");
        }
    }

    /// Separa `host[:porta][/caminho]` do alvo atual.
    fn parse_target(&mut self) {
        let t = self.target.as_str();
        let (hostport, path) = match t.find('/') {
            Some(i) => (&t[..i], &t[i..]),
            None => (t, "/"),
        };
        let (host, port) = match hostport.split_once(':') {
            Some((h, p)) => (h, p.parse().unwrap_or(80)),
            None => (hostport, 80),
        };
        self.host = Text::from_str(host);
        self.port = port;
        self.path = Text::from_str(path);
    }

    fn start(&mut self, get: bool) {
        if !matches!(self.job, Job::Idle) {
            println!("[rede] ocupado; espere a operacao terminar.");
            return;
        }
        let ready = match self.net.as_mut() {
            Some(n) => n.configured(),
            None => {
                println!("[rede] sem rede neste sistema.");
                return;
            }
        };
        if !ready {
            println!("[rede] ainda sem IP (aguardando o DHCP).");
            return;
        }
        self.parse_target();
        self.t0 = ulib::uptime_ms();
        if let Some(ip) = parse_ipv4(self.host.as_str()) {
            if get {
                self.connect(ip);
            } else {
                println!("[rede] {} ja e um IP.", self.host.as_str());
            }
            return;
        }
        println!("[dns] resolvendo {}...", self.host.as_str());
        let host = self.host;
        match self.net.as_mut().and_then(|n| n.dns_start(host.as_str())) {
            Some(q) => self.job = Job::Resolving { q, get },
            None => println!("[dns] nao foi possivel iniciar a consulta."),
        }
    }

    fn connect(&mut self, ip: [u8; 4]) {
        println!("[tcp] conectando em {}.{}.{}.{}:{}...", ip[0], ip[1], ip[2], ip[3], self.port);
        let Some(net) = self.net.as_mut() else { return };
        match net.tcp_connect(ip, self.port) {
            Some(tcp) => {
                self.t0 = ulib::uptime_ms();
                self.job = Job::Connecting { tcp };
            }
            None => println!("[tcp] sem socket livre."),
        }
    }

    fn ping_gateway(&mut self) {
        if !matches!(self.job, Job::Idle) {
            return;
        }
        let Some(net) = self.net.as_mut() else { return };
        let mut buf = [0u8; 256];
        let gw = net.info(&mut buf).lines().find_map(|l| l.strip_prefix("gw=")).and_then(parse_ipv4);
        let Some(gw) = gw else {
            println!("[ping] sem gateway (DHCP ainda nao terminou).");
            return;
        };
        match net.ping_start(gw) {
            Some(id) => {
                println!("[ping] {}.{}.{}.{}...", gw[0], gw[1], gw[2], gw[3]);
                self.t0 = ulib::uptime_ms();
                self.job = Job::Pinging { id };
            }
            None => println!("[ping] nao foi possivel enviar."),
        }
    }

    fn finish(&mut self) {
        self.job = Job::Idle; // o Drop do socket fecha a conexão
        if self.auto {
            self.quit = true;
        }
    }

    fn show_response(&self) {
        let text = &self.resp[..self.got];
        println!("[http] {} bytes recebidos:", self.got);
        let mut lines = 0;
        for raw in text.split(|&b| b == b'\n') {
            if lines >= 14 {
                println!("  ...");
                break;
            }
            let mut line = Text::<80>::new();
            for &b in raw.iter().take(76) {
                if (0x20..0x7F).contains(&b) {
                    let one = [b];
                    line.push_str(core::str::from_utf8(&one).unwrap_or("."));
                }
            }
            if !line.is_empty() || lines < 3 {
                println!("  {}", line.as_str());
                lines += 1;
            }
        }
    }
}

impl App for Demo {
    fn icons(&self) -> &[(usize, &'static [u8])] {
        &ICONS
    }
    fn idle_ms(&self) -> u64 {
        5
    }
    fn text_input(&self) -> bool {
        self.editing
    }
    fn wants_exit(&self) -> bool {
        self.quit
    }

    fn on_start(&mut self) {
        app::header("Rede - exemplo da /LIB/NET", "D6: GET | DNS | Ping | Info.  Teclado: g d p i, t = outro endereco.");
        if !ulib::net::nic_present() {
            println!("Este sistema nao tem placa de rede (QEMU virt com virtio-net, ou driver da placa do Pi).");
            self.quit = self.auto;
            return;
        }
        match Net::open() {
            Ok(n) => {
                println!("Placa aberta; iniciando o DHCP...");
                self.net = Some(n);
            }
            Err(e) => {
                println!("ERRO: {e}");
                self.quit = self.auto;
            }
        }
    }

    fn on_char(&mut self, c: u8) {
        if self.editing {
            match c {
                b'\n' | b'\r' => {
                    self.editing = false;
                    println!("Alvo: {}", self.target.as_str());
                }
                0x08 | 0x7F => {
                    self.target.pop();
                }
                0x1B => self.editing = false,
                0x20..=0x7E => {
                    let one = [c];
                    self.target.push_str(core::str::from_utf8(&one).unwrap_or(""));
                }
                _ => {}
            }
            return;
        }
        match c {
            b'g' | b'G' => self.start(true),
            b'd' | b'D' => self.start(false),
            b'p' | b'P' => self.ping_gateway(),
            b'i' | b'I' => self.info(),
            b't' | b'T' => {
                self.target.clear();
                self.editing = true;
                print!("Novo alvo (host[:porta][/caminho]): ");
            }
            _ => {}
        }
    }

    fn on_press(&mut self, pos: usize) {
        match pos {
            POS_GET => self.start(true),
            POS_DNS => self.start(false),
            POS_PING => self.ping_gateway(),
            POS_INFO => self.info(),
            _ => {}
        }
    }

    fn on_tick(&mut self) -> bool {
        let Some(net) = self.net.as_mut() else { return false };
        net.poll();
        let elapsed = ulib::uptime_ms().saturating_sub(self.t0);
        if !self.announced && net.configured() {
            self.announced = true;
            println!("DHCP concluido:");
            self.info();
            if self.auto {
                self.start(true);
            }
            return true;
        }
        if self.auto && !self.announced && elapsed > 0 && ulib::uptime_ms() > 15_000 {
            println!("[auto] sem DHCP em 15 s.");
            self.quit = true;
            return false;
        }
        // Estado do trabalho atual. Move o job para fora para poder usar `self` livremente.
        match core::mem::replace(&mut self.job, Job::Idle) {
            Job::Idle => false,
            Job::Resolving { q, get } => {
                let r = self.net.as_mut().map_or(Dns::Failed, |n| n.dns_result(q));
                match r {
                    Dns::Ip(ip) => {
                        println!("[dns] {} = {}.{}.{}.{}", self.host.as_str(), ip[0], ip[1], ip[2], ip[3]);
                        if get {
                            self.connect(ip);
                        } else {
                            self.finish();
                        }
                    }
                    Dns::Failed => {
                        println!("[dns] falhou.");
                        self.finish();
                    }
                    Dns::Pending if elapsed > STEP_MS => {
                        println!("[dns] sem resposta em {} s.", STEP_MS / 1000);
                        self.finish();
                    }
                    Dns::Pending => self.job = Job::Resolving { q, get },
                }
                true
            }
            Job::Connecting { tcp } => {
                let st = tcp.state();
                if st.is_established() {
                    println!("[tcp] conectado; enviando GET {}", self.path.as_str());
                    let mut req = Text::<256>::new();
                    let _ = core::fmt::Write::write_fmt(
                        &mut req,
                        format_args!(
                            "GET {} HTTP/1.0\r\nHost: {}\r\nUser-Agent: LeanOS-netdemo\r\nConnection: close\r\n\r\n",
                            self.path.as_str(),
                            self.host.as_str()
                        ),
                    );
                    tcp.write(req.as_str().as_bytes());
                    self.got = 0;
                    self.t0 = ulib::uptime_ms();
                    self.job = Job::Reading { tcp };
                } else if st.is_closed() || elapsed > STEP_MS {
                    println!("[tcp] nao conectou ({}).", if st.is_closed() { "recusado" } else { "tempo esgotado" });
                    self.finish();
                } else {
                    self.job = Job::Connecting { tcp };
                }
                true
            }
            Job::Reading { tcp } => {
                if self.got < self.resp.len() {
                    if let Some(n) = tcp.read(&mut self.resp[self.got..]) {
                        self.got += n;
                    }
                }
                let st = tcp.state();
                let done = (!st.may_recv() && !st.can_recv()) || self.got >= self.resp.len() || elapsed > STEP_MS;
                if done {
                    self.show_response();
                    self.finish();
                } else {
                    self.job = Job::Reading { tcp };
                }
                true
            }
            Job::Pinging { id } => {
                let r = self.net.as_mut().map_or(Ping::Timeout, |n| n.ping_result(id));
                match r {
                    Ping::Rtt(us) => {
                        println!("[ping] resposta em {}.{} ms", us / 1000, (us % 1000) / 100);
                        self.finish();
                    }
                    Ping::Timeout => {
                        println!("[ping] sem resposta.");
                        self.finish();
                    }
                    Ping::Pending => self.job = Job::Pinging { id },
                }
                true
            }
        }
    }
}

// ------------------------------------------------------------------ autoteste (docs/TESTES.md)

/// Linhas do resultado: `OK nome`, `FALHA nome: motivo`, `INFO nome: valor`, `MANUAL nome: o que fazer`.
struct Report {
    body: Text<4096>,
    pass: u32,
    fail: u32,
}

impl Report {
    fn push(&mut self, line: &Text<200>) {
        self.body.push_str(line.as_str());
        self.body.push_str("\n");
        println!("{}", line.as_str());
    }

    fn mk(kind: &str, name: &str, detail: &str) -> Text<200> {
        let mut t = Text::<200>::new();
        let _ = if detail.is_empty() {
            core::fmt::Write::write_fmt(&mut t, format_args!("{kind} {name}"))
        } else {
            core::fmt::Write::write_fmt(&mut t, format_args!("{kind} {name}: {detail}"))
        };
        t
    }

    fn ok(&mut self, name: &str, detail: &str) {
        self.pass += 1;
        self.push(&Self::mk("OK", name, detail));
    }
    fn fail(&mut self, name: &str, why: &str) {
        self.fail += 1;
        self.push(&Self::mk("FALHA", name, why));
    }
    fn info(&mut self, name: &str, value: &str) {
        self.push(&Self::mk("INFO", name, value));
    }
    fn manual(&mut self, name: &str, what: &str) {
        self.push(&Self::mk("MANUAL", name, what));
    }
}

/// Valor de uma linha `chave=valor` do texto de `Net::info`.
fn kv<'a>(info: &'a str, key: &str) -> Option<&'a str> {
    info.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
}

/// A palavra que vem depois de `tok` (por exemplo `rx 3 tx 5`: `word_after(s, "rx ")` = "3").
fn word_after<'a>(s: &'a str, tok: &str) -> Option<&'a str> {
    let i = s.find(tok)? + tok.len();
    s[i..].split_whitespace().next()
}

fn ip_text(ip: [u8; 4]) -> Text<20> {
    let mut t = Text::<20>::new();
    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]));
    t
}

/// Deixa a pilha trabalhar por até `max_ms` ou até `done` ser verdadeiro. Retorna o tempo gasto.
fn wait_until(net: &mut Net, max_ms: u64, mut done: impl FnMut(&mut Net) -> bool) -> u64 {
    let t0 = ulib::uptime_ms();
    loop {
        net.poll();
        let el = ulib::uptime_ms() - t0;
        if done(net) || el >= max_ms {
            return el;
        }
        ulib::sleep(10);
    }
}

/// Como `wait_until`, mas SEM dormir: cede a CPU (`yield_now`) e consulta a pilha o mais rápido possível. Serve
/// para medir tempos curtos: `sleep(10)` só acorda a cada tick do escalonador (10 ms), e o ping no gateway
/// aparecia como 20 ms numa LAN gigabit (só granularidade da espera, não latência do driver).
fn spin_until(net: &mut Net, max_ms: u64, mut done: impl FnMut(&mut Net) -> bool) -> u64 {
    let t0 = ulib::uptime_ms();
    loop {
        net.poll();
        let el = ulib::uptime_ms() - t0;
        if done(net) || el >= max_ms {
            return el;
        }
        ulib::yield_now();
    }
}

/// `n` pings seguidos em `ip`, esperando girando (sem dormir). Retorna (respostas, mínimo, máximo) em µs.
fn ping_n(net: &mut Net, ip: [u8; 4], n: u32) -> (u32, u64, u64) {
    let (mut got, mut min, mut max) = (0u32, u64::MAX, 0u64);
    for _ in 0..n {
        let Some(id) = net.ping_start(ip) else { break };
        let mut res = Ping::Pending;
        spin_until(net, 3500, |nn| {
            res = nn.ping_result(id);
            res != Ping::Pending
        });
        if let Ping::Rtt(us) = res {
            got += 1;
            min = min.min(us);
            max = max.max(us);
        }
        ulib::sleep(30);
    }
    (got, if got > 0 { min } else { 0 }, max)
}

/// GET HTTP não bloqueante: resolve, conecta, envia e lê. Retorna a linha de status ou o motivo da falha.
fn http_get(net: &mut Net, host: &str, port: u16, path: &str, out: &mut [u8], got: &mut usize) -> Result<Text<96>, &'static str> {
    let ip = match parse_ipv4(host) {
        Some(ip) => ip,
        None => {
            let q = net.dns_start(host).ok_or("nao foi possivel iniciar a consulta DNS")?;
            let mut res = Dns::Pending;
            wait_until(net, 5000, |n| {
                res = n.dns_result(q);
                res != Dns::Pending
            });
            match res {
                Dns::Ip(ip) => ip,
                _ => return Err("o DNS nao resolveu o nome"),
            }
        }
    };
    let tcp = net.tcp_connect(ip, port).ok_or("sem socket TCP livre")?;
    wait_until(net, 5000, |_| {
        let st = tcp.state();
        st.is_established() || st.is_closed()
    });
    if !tcp.state().is_established() {
        return Err("a conexao TCP nao abriu em 5 s");
    }
    let mut req = Text::<256>::new();
    let _ = core::fmt::Write::write_fmt(
        &mut req,
        format_args!("GET {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: LeanOS-selftest\r\nConnection: close\r\n\r\n"),
    );
    tcp.write(req.as_str().as_bytes());
    *got = 0;
    wait_until(net, 8000, |_| {
        if *got < out.len() {
            if let Some(n) = tcp.read(&mut out[*got..]) {
                *got += n;
            }
        }
        let st = tcp.state();
        (!st.may_recv() && !st.can_recv()) || *got >= out.len()
    });
    if *got == 0 {
        return Err("nenhuma resposta do servidor em 8 s");
    }
    let first = out[..*got].split(|&b| b == b'\n').next().unwrap_or(&[]);
    let mut line = Text::<96>::new();
    for &b in first.iter().take(90) {
        if (0x20..0x7F).contains(&b) {
            let one = [b];
            line.push_str(core::str::from_utf8(&one).unwrap_or("."));
        }
    }
    if line.as_str().starts_with("HTTP/") { Ok(line) } else { Err("a resposta nao parece HTTP") }
}

fn selftest(dir: &str, http_arg: Option<&str>, ref_ping: Option<[u8; 4]>) {
    let mut r = Report { body: Text::new(), pass: 0, fail: 0 };
    let t0 = ulib::uptime_ms();
    let late = |t0: u64| ulib::uptime_ms() - t0 > 45_000;
    println!("[selftest rede] pasta {dir}");
    let mut raw_info = Text::<1024>::new();

    'run: {
        // 1) A placa existe e a biblioteca carrega.
        if !ulib::net::nic_present() {
            r.fail("nic_presente", "a syscall nic nao achou placa de rede neste sistema");
            break 'run;
        }
        r.ok("nic_presente", "");
        let mut net = match Net::open() {
            Ok(n) => n,
            Err(e) => {
                if e.contains("biblioteca") || e.contains("versao") {
                    r.fail("lib_net", e);
                } else {
                    r.ok("lib_net", "carregada e mapeada");
                    r.fail("placa_abre", e);
                }
                break 'run;
            }
        };
        r.ok("lib_net", "carregada e mapeada");
        r.ok("placa_abre", "");

        // 2) Driver e link. A Ethernet do Pi (gem-rp1) publica linhas `eth*`; a virtio-net, não.
        let mut buf = [0u8; 1024];
        let has_eth = net.info(&mut buf).lines().any(|l| l.starts_with("eth="));
        if has_eth {
            wait_until(&mut net, 10_000, |n| {
                let mut b = [0u8; 1024];
                let st = kv(n.info(&mut b), "eth").unwrap_or("");
                st.starts_with("ligada") || st.starts_with("FALHOU")
            });
        } else {
            net.poll();
        }
        raw_info.clear();
        raw_info.push_str(net.info(&mut buf));
        let info = raw_info.as_str();
        r.info("placa", kv(info, "placa").unwrap_or("?"));
        r.info("mac", kv(info, "mac").unwrap_or("?"));
        {
            // O texto da pilha passa de 96 bytes no Pi: se vier cortado, o teste acusa em vez de enganar.
            let mut n = Text::<24>::new();
            let _ = core::fmt::Write::write_fmt(&mut n, format_args!("{} bytes", info.len()));
            r.info("info_bytes", n.as_str());
        }
        let mut link_ok = !has_eth; // sem driver `eth*` (virtio) o link é do hospedeiro
        if has_eth {
            let gem = kv(info, "eth.gem").unwrap_or("");
            if !gem.contains("MID ") {
                r.fail("gem_responde", "a linha eth.gem esta ausente ou cortada no info.txt (bug do texto, nao do hardware)");
            } else {
                match word_after(gem, "MID ").and_then(|m| u32::from_str_radix(m.trim_start_matches("0x"), 16).ok()) {
                    Some(m) if m != 0 && m != 0xFFFF_FFFF => r.ok("gem_responde", word_after(gem, "MID ").unwrap_or("")),
                    _ => r.fail("gem_responde", "a GEM nao respondeu no barramento do RP1 (relogio/reset)"),
                }
            }
            if !gem.contains("PHY ") {
                r.fail("phy_responde", "a linha eth.gem esta cortada: nao da para ler o PHY");
            } else if gem.contains("PHY None") {
                r.fail("phy_responde", "nenhum PHY respondeu no MDIO (ETH_RST_N = GPIO 32 do RP1?)");
            } else {
                r.ok("phy_responde", "");
                r.info("phy_id", word_after(gem, "id ").unwrap_or("?"));
            }
            if let Some(g) = kv(info, "eth.gpio32") {
                r.info("eth_rst_n_gpio32", g);
            }
            let state = kv(info, "eth").unwrap_or("");
            if state.starts_with("ligada") {
                link_ok = true;
                r.ok("link", state.split_once(": ").map_or(state, |x| x.1));
            } else if state.starts_with("FALHOU") {
                r.fail("link", state);
            } else {
                r.info("link", "sem link em 10 s (cabo desligado ou parceiro sem gigabit)");
                r.manual("cabo", "ligue o Pi a um switch/roteador gigabit com DHCP e rode o teste de novo");
            }
        }
        if !link_ok {
            break 'run;
        }

        // 3) DHCP (se houver servidor).
        let t_dhcp = wait_until(&mut net, 15_000, |n| n.configured());
        raw_info.clear();
        raw_info.push_str(net.info(&mut buf));
        let info = raw_info.as_str();
        let configured = kv(info, "ip").is_some_and(|v| !v.starts_with("aguardando"));
        let mut tmp = Text::<40>::new();
        if configured {
            let _ = core::fmt::Write::write_fmt(&mut tmp, format_args!("{t_dhcp} ms"));
            r.ok("dhcp", tmp.as_str());
            r.info("ip", kv(info, "ip").unwrap_or("?"));
            r.info("ip_origem", kv(info, "ip_origem").unwrap_or("?"));
            let mut nb = Text::<24>::new();
            let _ = core::fmt::Write::write_fmt(&mut nb, format_args!("{} bytes", info.len()));
            r.info("info_bytes_dhcp", nb.as_str());
            r.info("gateway", kv(info, "gw").unwrap_or("(nenhum)"));
            r.info("dns_servidor", kv(info, "dns").unwrap_or("(nenhum)"));
        } else {
            r.info("dhcp", "sem servidor DHCP em 15 s");
        }

        // 4) Quadros: contadores do driver (só o gem-rp1 os publica).
        if let Some(t) = kv(info, "eth.trafego") {
            r.info("contadores", t);
            let n = |tok: &str| word_after(t, tok).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
            let (rx, tx) = (n("rx "), n("tx "));
            if tx > 0 {
                let mut d = Text::<24>::new();
                let _ = core::fmt::Write::write_fmt(&mut d, format_args!("tx={tx}"));
                r.ok("tx_quadros", d.as_str());
            } else {
                r.fail("tx_quadros", "link ligado mas nenhum quadro foi enviado (o DHCP deveria ter mandado)");
            }
            if rx > 0 {
                let mut d = Text::<24>::new();
                let _ = core::fmt::Write::write_fmt(&mut d, format_args!("rx={rx}"));
                r.ok("rx_quadros", d.as_str());
            } else {
                r.info("rx_quadros", "0 (nada chegou: sem outro aparelho respondendo na rede)");
            }
        }
        if !configured {
            r.manual("servidor_dhcp", "para testar DHCP, ping, DNS, UDP e TCP ligue o Pi a um roteador com DHCP");
            break 'run;
        }

        // 5) ARP + ICMP: ping no gateway.
        if let Some(gw) = kv(info, "gw").and_then(parse_ipv4) {
            // 4 pings: o MÍNIMO é o tempo do caminho (o resto é o roteador/o tick do escalonador).
            let (got, min, max) = ping_n(&mut net, gw, 4);
            if got > 0 {
                let mut d = Text::<40>::new();
                let _ = core::fmt::Write::write_fmt(&mut d, format_args!("{min} us"));
                r.ok("ping_gateway", d.as_str());
                let mut d2 = Text::<64>::new();
                let _ = core::fmt::Write::write_fmt(&mut d2, format_args!("{got}/4 respostas, min {min} us, max {max} us"));
                r.info("ping_rtts", d2.as_str());
            } else {
                r.fail("ping_gateway", "sem resposta do gateway em 3 s (ARP/ICMP)");
            }
            if let Some(refip) = ref_ping {
                let (g2, mn2, mx2) = ping_n(&mut net, refip, 4);
                let mut d3 = Text::<80>::new();
                let _ = core::fmt::Write::write_fmt(
                    &mut d3,
                    format_args!("{}: {g2}/4 respostas, min {mn2} us, max {mx2} us", ip_text(refip).as_str()),
                );
                r.info("ping_referencia", d3.as_str());
            }
            // 6) TCP: abre uma conexão na porta 80 do gateway. Conectar OU receber o RST prova a pilha TCP.
            if !late(t0) {
                if let Some(tcp) = net.tcp_connect(gw, 80) {
                    wait_until(&mut net, 4000, |_| {
                        let st = tcp.state();
                        st.is_established() || st.is_closed()
                    });
                    let st = tcp.state();
                    if st.is_established() {
                        r.ok("tcp_gateway_80", "conectou");
                    } else if st.is_closed() {
                        r.ok("tcp_gateway_80", "recusado (RST): a pilha TCP respondeu");
                    } else {
                        r.info("tcp_gateway_80", "sem resposta em 4 s");
                    }
                } else {
                    r.fail("tcp_gateway_80", "sem socket TCP livre");
                }
            }
        } else {
            r.info("ping_gateway", "sem gateway no DHCP");
        }

        // 7) UDP: um socket novo abre (o DNS abaixo usa UDP de verdade).
        match net.udp_bind(0) {
            Some(_) => r.ok("udp_bind", ""),
            None => r.fail("udp_bind", "nao abriu socket UDP"),
        }

        // 8) DNS e HTTP (internet; sem ela viram INFO, a menos que o alvo HTTP tenha sido pedido).
        if !late(t0) {
            let q = net.dns_start("example.com");
            let mut res = Dns::Pending;
            if let Some(q) = q {
                wait_until(&mut net, 5000, |n| {
                    res = n.dns_result(q);
                    res != Dns::Pending
                });
            }
            match res {
                Dns::Ip(ip) => {
                    let mut d = Text::<48>::new();
                    let _ = core::fmt::Write::write_fmt(&mut d, format_args!("example.com = {}", ip_text(ip).as_str()));
                    r.ok("dns", d.as_str());
                }
                _ => r.info("dns", "example.com nao resolveu em 5 s (sem internet?)"),
            }
        }
        if !late(t0) {
            let target = http_arg.unwrap_or("example.com/");
            let (hostport, path) = match target.find('/') {
                Some(i) => (&target[..i], &target[i..]),
                None => (target, "/"),
            };
            let (host, port) = match hostport.split_once(':') {
                Some((h, p)) => (h, p.parse().unwrap_or(80)),
                None => (hostport, 80),
            };
            let mut resp = [0u8; 2048];
            let mut got = 0usize;
            let res = http_get(&mut net, host, port, path, &mut resp, &mut got);
            match res {
                Ok(line) => {
                    r.ok("http_get", line.as_str());
                    // Começo da resposta, sem controles, para conferir o conteúdo.
                    let mut excerpt = Text::<1600>::new();
                    for &b in resp[..got.min(1500)].iter() {
                        let one = [if (0x20..0x7F).contains(&b) || b == b'\n' { b } else { b'.' }];
                        excerpt.push_str(core::str::from_utf8(&one).unwrap_or("."));
                    }
                    let mut path_out = Text::<96>::from_str(dir);
                    path_out.push_str("/http.txt");
                    ulib::fs::write(path_out.as_str(), excerpt.as_str().as_bytes());
                    // O corpo também vai para a tela (o teste do QEMU confere o conteúdo na serial).
                    println!("[selftest rede] http: {}", excerpt.as_str().lines().last().unwrap_or(""));
                }
                Err(why) if http_arg.is_some() => r.fail("http_get", why),
                Err(why) => r.info("http_get", why),
            }
        }
    }

    // Resultado: a primeira linha resume; os arquivos vão para a pasta do contrato.
    let verdict = if r.fail == 0 { "OK" } else if r.pass > 0 { "PARCIAL" } else { "FALHA" };
    let mut out = Text::<4400>::new();
    let _ = core::fmt::Write::write_fmt(
        &mut out,
        format_args!("RESULTADO rede {verdict} {}/{}\n{}", r.pass, r.pass + r.fail, r.body.as_str()),
    );
    let mut ms = Text::<24>::new();
    let _ = core::fmt::Write::write_fmt(&mut ms, format_args!("{} ms", ulib::uptime_ms() - t0));
    out.push_str("INFO duracao: ");
    out.push_str(ms.as_str());
    out.push_str("\n");
    println!("[selftest rede] RESULTADO rede {verdict} {}/{} ({})", r.pass, r.pass + r.fail, ms.as_str());
    ulib::fs::mkdir(dir); // a pasta normalmente já existe (o /testes.sh a cria)
    let mut p = Text::<96>::from_str(dir);
    p.push_str("/resultado.txt");
    if !ulib::fs::write(p.as_str(), out.as_str().as_bytes()) {
        println!("[selftest rede] nao foi possivel gravar {} (sem cartao ou pasta inexistente)", p.as_str());
    }
    let mut p2 = Text::<96>::from_str(dir);
    p2.push_str("/info.txt");
    ulib::fs::write(p2.as_str(), raw_info.as_str().as_bytes());
}

fn main() {
    // `netdemo selftest <pasta> [http=host[:porta]/caminho]`: autoteste sem interface (docs/TESTES.md).
    let args = ulib::args();
    let mut it = args.split(' ').filter(|t| !t.is_empty());
    if it.next() == Some("selftest") {
        let dir = it.next().unwrap_or("/dados/testes/rede");
        let (mut http, mut refp) = (None, None);
        for t in it {
            if let Some(v) = t.strip_prefix("http=") {
                http = Some(v);
            } else if let Some(v) = t.strip_prefix("ping=") {
                refp = parse_ipv4(v);
            }
        }
        selftest(dir, http, refp);
        return;
    }
    app::run(&mut Demo::new());
}

