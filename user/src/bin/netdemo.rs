//! netdemo: exemplo de app que usa a pilha TCP/IP compartilhada (/LIB/NET).
//!
//! Mostra a rede (placa, MAC, IP do DHCP, gateway, DNS) e faz, sem bloquear: resolver um nome (DNS),
//! pingar o gateway e um GET HTTP simples (porta 80) no endereço escolhido, mostrando o começo da
//! resposta. D6: GET | DNS | Ping | Info; teclado: g, d, p, i e `t` para digitar outro endereço
//! (`host[:porta][/caminho]`). Com os argumentos `auto <host[:porta]> <caminho>` ele faz o GET sozinho e
//! sai (é o que o teste do QEMU usa).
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
        let mut buf = [0u8; 256];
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

fn main() {
    app::run(&mut Demo::new());
}
