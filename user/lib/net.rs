//! net: a pilha TCP/IP compartilhada do LeanOS (vira /LIB/NET).
//!
//! smoltcp (ARP, IPv4, ICMP, UDP, TCP, DHCP e DNS) sem heap: todos os sockets e buffers são
//! arrays estáticos. É um ELF ligado na janela de bibliotecas (user/net.ld); o kernel o carrega uma
//! vez e mapeia as páginas de código/constantes (as mesmas na RAM) em cada programa que o pede;
//! .data/.bss (o estado da pilha) são privados de cada processo. O ponto de entrada devolve a
//! tabela de funções (`NetApi`, definida em `ulib::net`); os apps usam o cliente `ulib::net::Net`.
//!
//! A placa vem do kernel (syscall `nic`, quadros Ethernet crus, um processo por vez). Limites:
//! 4 sockets TCP (8 KiB por direção), 2 UDP, 1 consulta DNS por vez e 1 ping por vez.
//! Só entra no kernel/cartão se um app escolhido tiver `//@ usa: net` (build.rs, sd-stage.ps1).
#![no_std]
#![no_main]

use core::cell::UnsafeCell;
use smoltcp::iface::{Config, Interface, SocketHandle, SocketSet, SocketStorage};
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::socket::{dhcpv4, dns, icmp, tcp, udp};
use smoltcp::time::Instant;
use smoltcp::wire::{
    DnsQueryType, EthernetAddress, HardwareAddress, IpAddress, IpCidr, IpEndpoint, IpListenEndpoint, Ipv4Address,
    Ipv4Cidr,
};
use ulib::net::{sys_close, sys_info, sys_open, sys_recv, sys_send, NetApi, API_VERSION};
use ulib::util::{tick_freq, ticks};

const N_TCP: usize = 4;
const N_UDP: usize = 2;
const TCP_BUF: usize = 8192;
/// Buffer de RECEPCAO maior (janela TCP anunciada): com 8 KiB o download ficava limitado a ~janela/RTT (78-450 KB/s medidos no Pi, #0316).
/// Abaixo de 64 KiB: sem precisar de window scale.
const TCP_RX_BUF: usize = 60 * 1024;
const UDP_BUF: usize = 2048;
const UDP_PKTS: usize = 4;
const ICMP_BUF: usize = 256;
/// DHCP + DNS + ICMP + TCP + UDP.
const N_SOCKETS: usize = 3 + N_TCP + N_UDP;

// ------------------------------------------------------------------ armazenamento estático

struct Storage {
    sockets: [SocketStorage<'static>; N_SOCKETS],
    tcp_rx: [[u8; TCP_RX_BUF]; N_TCP],
    tcp_tx: [[u8; TCP_BUF]; N_TCP],
    udp_rx_meta: [[udp::PacketMetadata; UDP_PKTS]; N_UDP],
    udp_rx: [[u8; UDP_BUF]; N_UDP],
    udp_tx_meta: [[udp::PacketMetadata; UDP_PKTS]; N_UDP],
    udp_tx: [[u8; UDP_BUF]; N_UDP],
    icmp_rx_meta: [icmp::PacketMetadata; 2],
    icmp_rx: [u8; ICMP_BUF],
    icmp_tx_meta: [icmp::PacketMetadata; 2],
    icmp_tx: [u8; ICMP_BUF],
    dns_queries: [Option<dns::DnsQuery>; 1],
}

struct State {
    iface: Option<Interface>,
    sockets: Option<SocketSet<'static>>,
    dhcp: Option<SocketHandle>,
    dns: Option<SocketHandle>,
    icmp: Option<SocketHandle>,
    tcp: [Option<SocketHandle>; N_TCP],
    tcp_used: [bool; N_TCP],
    udp: [Option<SocketHandle>; N_UDP],
    udp_used: [bool; N_UDP],
    open: bool,
    ip: Option<Ipv4Cidr>,
    gateway: Option<Ipv4Address>,
    dns_servers: [Option<Ipv4Address>; 3],
    next_port: u16,
    dns_query: Option<dns::QueryHandle>,
    ping: Option<(u16, i64)>, // ident, instante do envio (us)
    /// Identificador do socket ICMP (0 = ainda não ligado; o socket é ligado uma vez só).
    icmp_ident: u16,
}

struct Global<T>(UnsafeCell<T>);
// Cada processo tem a sua cópia (.bss privado) e o programa tem uma thread só.
unsafe impl<T> Sync for Global<T> {}

static STORAGE: Global<Storage> = Global(UnsafeCell::new(Storage {
    sockets: [SocketStorage::EMPTY; N_SOCKETS],
    tcp_rx: [[0; TCP_RX_BUF]; N_TCP],
    tcp_tx: [[0; TCP_BUF]; N_TCP],
    udp_rx_meta: [[udp::PacketMetadata::EMPTY; UDP_PKTS]; N_UDP],
    udp_rx: [[0; UDP_BUF]; N_UDP],
    udp_tx_meta: [[udp::PacketMetadata::EMPTY; UDP_PKTS]; N_UDP],
    udp_tx: [[0; UDP_BUF]; N_UDP],
    icmp_rx_meta: [icmp::PacketMetadata::EMPTY; 2],
    icmp_rx: [0; ICMP_BUF],
    icmp_tx_meta: [icmp::PacketMetadata::EMPTY; 2],
    icmp_tx: [0; ICMP_BUF],
    dns_queries: [None],
}));

static STATE: Global<State> = Global(UnsafeCell::new(State {
    iface: None,
    sockets: None,
    dhcp: None,
    dns: None,
    icmp: None,
    tcp: [None; N_TCP],
    tcp_used: [false; N_TCP],
    udp: [None; N_UDP],
    udp_used: [false; N_UDP],
    open: false,
    ip: None,
    gateway: None,
    dns_servers: [None; 3],
    next_port: 49152,
    dns_query: None,
    ping: None,
    icmp_ident: 0,
}));

/// Estende o empréstimo de um array estático (cada um é usado por um único socket).
fn leak<T: ?Sized>(r: &mut T) -> &'static mut T {
    unsafe { core::mem::transmute(r) }
}

fn st() -> &'static mut State {
    unsafe { &mut *STATE.0.get() }
}

fn now() -> Instant {
    Instant::from_micros(now_us())
}

fn now_us() -> i64 {
    (ticks() as u128 * 1_000_000 / tick_freq().max(1) as u128) as i64
}

// ------------------------------------------------------------------ placa -> smoltcp

struct Phy;

struct Rx {
    buf: [u8; 1536],
    len: usize,
}
struct Tx;

impl RxToken for Rx {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.buf[..self.len])
    }
}

impl TxToken for Tx {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let mut buf = [0u8; 1536];
        let len = len.min(buf.len());
        let r = f(&mut buf[..len]);
        sys_send(&buf[..len]);
        r
    }
}

impl Device for Phy {
    type RxToken<'a> = Rx;
    type TxToken<'a> = Tx;

    fn receive(&mut self, _ts: Instant) -> Option<(Rx, Tx)> {
        let mut rx = Rx { buf: [0; 1536], len: 0 };
        let n = sys_recv(&mut rx.buf).filter(|&n| n > 0)?;
        rx.len = n;
        Some((rx, Tx))
    }

    fn transmit(&mut self, _ts: Instant) -> Option<Tx> {
        Some(Tx)
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut c = DeviceCapabilities::default();
        c.medium = Medium::Ethernet;
        c.max_transmission_unit = 1514;
        c
    }
}

fn parse_mac(info: &str) -> Option<[u8; 6]> {
    let line = info.lines().find_map(|l| l.strip_prefix("mac="))?;
    let mut mac = [0u8; 6];
    let mut parts = line.split(':');
    for b in mac.iter_mut() {
        *b = u8::from_str_radix(parts.next()?, 16).ok()?;
    }
    Some(mac)
}

// ------------------------------------------------------------------ funções exportadas

extern "C" fn open() -> u32 {
    let s = st();
    if s.open {
        return 1;
    }
    let mut info = [0u8; 256];
    let Some(n) = sys_info(&mut info) else { return 0 };
    let Some(mac) = core::str::from_utf8(&info[..n]).ok().and_then(parse_mac) else { return 0 };
    if !sys_open() {
        return 0;
    }
    let mut phy = Phy;
    let mut config = Config::new(HardwareAddress::Ethernet(EthernetAddress(mac)));
    config.random_seed = ticks();
    let iface = Interface::new(config, &mut phy, now());

    let g = unsafe { &mut *STORAGE.0.get() };
    // Sockets: os buffers apontam para arrays estáticos (`'static`).
    // Reabrir a rede no MESMO processo (open, close, open): o armazenamento estático ainda guarda os sockets da abertura
    // anterior e o `add` dava "adding a socket to a full SocketSet" (visto no Pi com o app update: apply e depois o retorno).
    for slot in g.sockets.iter_mut() {
        *slot = SocketStorage::EMPTY;
    }
    let mut set = SocketSet::new(leak(&mut g.sockets[..]));
    s.dhcp = Some(set.add(dhcpv4::Socket::new()));
    s.dns = Some(set.add(dns::Socket::new(&[], leak(&mut g.dns_queries[..]))));
    s.icmp = Some(set.add(icmp::Socket::new(
        icmp::PacketBuffer::new(leak(&mut g.icmp_rx_meta[..]), leak(&mut g.icmp_rx[..])),
        icmp::PacketBuffer::new(leak(&mut g.icmp_tx_meta[..]), leak(&mut g.icmp_tx[..])),
    )));
    for i in 0..N_TCP {
        let rx = tcp::SocketBuffer::new(leak(&mut g.tcp_rx[i][..]));
        let tx = tcp::SocketBuffer::new(leak(&mut g.tcp_tx[i][..]));
        s.tcp[i] = Some(set.add(tcp::Socket::new(rx, tx)));
        s.tcp_used[i] = false;
    }
    for i in 0..N_UDP {
        let rx = udp::PacketBuffer::new(leak(&mut g.udp_rx_meta[i][..]), leak(&mut g.udp_rx[i][..]));
        let tx = udp::PacketBuffer::new(leak(&mut g.udp_tx_meta[i][..]), leak(&mut g.udp_tx[i][..]));
        s.udp[i] = Some(set.add(udp::Socket::new(rx, tx)));
        s.udp_used[i] = false;
    }
    s.sockets = Some(set);
    s.iface = Some(iface);
    s.open = true;
    s.ip = None;
    s.gateway = None;
    s.dns_servers = [None; 3];
    s.dns_query = None;
    s.ping = None;
    s.icmp_ident = 0;
    1
}

extern "C" fn close() {
    let s = st();
    if s.open {
        s.open = false;
        s.iface = None;
        s.sockets = None;
        sys_close();
    }
}

/// Copia o evento DHCP para fora do socket antes de mexer no resto da pilha.
enum Dh {
    Conf(Ipv4Cidr, Option<Ipv4Address>, [Option<Ipv4Address>; 3]),
    Lost,
    Nothing,
}

extern "C" fn poll() {
    let s = st();
    if !s.open {
        return;
    }
    let (Some(iface), Some(set), Some(dhcp), Some(dnsh)) = (s.iface.as_mut(), s.sockets.as_mut(), s.dhcp, s.dns) else { return };
    iface.poll(now(), &mut Phy, set);
    let ev = match set.get_mut::<dhcpv4::Socket>(dhcp).poll() {
        Some(dhcpv4::Event::Configured(c)) => {
            let mut servers = [None; 3];
            for (slot, d) in servers.iter_mut().zip(c.dns_servers.iter()) {
                *slot = Some(*d);
            }
            Dh::Conf(c.address, c.router, servers)
        }
        Some(dhcpv4::Event::Deconfigured) => Dh::Lost,
        None => Dh::Nothing,
    };
    match ev {
        Dh::Conf(address, router, servers) => {
            iface.update_ip_addrs(|a| {
                a.clear();
                let _ = a.push(IpCidr::Ipv4(address));
            });
            match router {
                Some(r) => {
                    let _ = iface.routes_mut().add_default_ipv4_route(r);
                }
                None => {
                    iface.routes_mut().remove_default_ipv4_route();
                }
            }
            let mut list = [IpAddress::Ipv4(Ipv4Address::UNSPECIFIED); 3];
            let mut n = 0;
            for d in servers.iter().flatten() {
                list[n] = IpAddress::Ipv4(*d);
                n += 1;
            }
            set.get_mut::<dns::Socket>(dnsh).update_servers(&list[..n]);
            s.ip = Some(address);
            s.gateway = router;
            s.dns_servers = servers;
        }
        Dh::Lost => {
            iface.update_ip_addrs(|a| a.clear());
            iface.routes_mut().remove_default_ipv4_route();
            s.ip = None;
            s.gateway = None;
            s.dns_servers = [None; 3];
        }
        Dh::Nothing => {}
    }
}

extern "C" fn configured() -> u32 {
    st().ip.is_some() as u32
}

/// Escreve texto formatado num buffer fixo (sem alocar).
struct Out<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl core::fmt::Write for Out<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let n = s.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}

extern "C" fn info(buf: *mut u8, len: usize) -> usize {
    use core::fmt::Write;
    let buf = unsafe { core::slice::from_raw_parts_mut(buf, len) };
    let mut out = Out { buf, len: 0 };
    // O texto do kernel (placa, MAC e as linhas eth* do driver do Pi) passa de 300 bytes: com 96 as linhas
    // eth.* saíam cortadas no meio (bug visto no 1º teste real no Pi, pacote #0039).
    let mut raw = [0u8; 1024];
    if let Some(n) = sys_info(&mut raw) {
        let _ = out.write_str(core::str::from_utf8(&raw[..n]).unwrap_or(""));
    }
    let s = st();
    match s.ip {
        Some(ip) => {
            let _ = writeln!(out, "ip={ip}");
            // A pilha não tem IP fixo nem de reserva: o endereço só pode vir do DHCP.
            let _ = writeln!(out, "ip_origem=dhcp");
        }
        None => {
            let _ = writeln!(out, "ip=aguardando DHCP");
        }
    }
    if let Some(g) = s.gateway {
        let _ = writeln!(out, "gw={g}");
    }
    for d in s.dns_servers.iter().flatten() {
        let _ = writeln!(out, "dns={d}");
    }
    out.len
}

fn ephemeral() -> u16 {
    let s = st();
    let p = s.next_port;
    s.next_port = if p >= 65000 { 49152 } else { p + 1 };
    p
}

fn ip4(ip: u32) -> Ipv4Address {
    let b = ip.to_be_bytes();
    Ipv4Address::new(b[0], b[1], b[2], b[3])
}

fn octets(a: IpAddress) -> u32 {
    match a {
        IpAddress::Ipv4(v) => u32::from_be_bytes(v.octets()),
    }
}

fn tcp_handle(id: i32) -> Option<SocketHandle> {
    let s = st();
    let i = usize::try_from(id).ok().filter(|&i| i < N_TCP && s.tcp_used[i])?;
    s.tcp[i]
}

fn udp_handle(id: i32) -> Option<SocketHandle> {
    let s = st();
    let i = usize::try_from(id).ok().filter(|&i| i < N_UDP && s.udp_used[i])?;
    s.udp[i]
}

fn free_tcp() -> Option<usize> {
    st().tcp_used.iter().position(|u| !u)
}

extern "C" fn tcp_connect(ip: u32, port: u16) -> i32 {
    let s = st();
    let (Some(iface), Some(set)) = (s.iface.as_mut(), s.sockets.as_mut()) else { return -1 };
    if s.ip.is_none() {
        return -1;
    }
    let Some(i) = free_tcp() else { return -1 };
    let h = s.tcp[i].unwrap();
    let local = ephemeral();
    let sock = set.get_mut::<tcp::Socket>(h);
    sock.abort();
    if sock.connect(iface.context(), IpEndpoint::new(IpAddress::Ipv4(ip4(ip)), port), local).is_err() {
        return -1;
    }
    s.tcp_used[i] = true;
    i as i32
}

extern "C" fn tcp_listen(port: u16) -> i32 {
    let s = st();
    let Some(set) = s.sockets.as_mut() else { return -1 };
    let Some(i) = free_tcp() else { return -1 };
    let sock = set.get_mut::<tcp::Socket>(s.tcp[i].unwrap());
    sock.abort();
    if port == 0 || sock.listen(IpListenEndpoint { addr: None, port }).is_err() {
        return -1;
    }
    s.tcp_used[i] = true;
    i as i32
}

extern "C" fn tcp_state(id: i32) -> u32 {
    let s = st();
    let (Some(h), Some(set)) = (tcp_handle(id), s.sockets.as_mut()) else { return u32::MAX };
    let sock = set.get::<tcp::Socket>(h);
    use tcp::State::*;
    let state = match sock.state() {
        Closed | TimeWait => 0,
        SynSent | SynReceived => 1,
        Established => 2,
        Listen => 4,
        _ => 3,
    };
    state | (sock.can_recv() as u32) << 8 | (sock.can_send() as u32) << 9 | (sock.may_recv() as u32) << 10
}

extern "C" fn tcp_send(id: i32, data: *const u8, len: usize) -> i32 {
    let s = st();
    let (Some(h), Some(set)) = (tcp_handle(id), s.sockets.as_mut()) else { return -1 };
    let data = unsafe { core::slice::from_raw_parts(data, len) };
    let r = set.get_mut::<tcp::Socket>(h).send_slice(data).map(|n| n as i32).unwrap_or(-1);
    poll();
    r
}

extern "C" fn tcp_recv(id: i32, buf: *mut u8, len: usize) -> i32 {
    poll();
    let s = st();
    let (Some(h), Some(set)) = (tcp_handle(id), s.sockets.as_mut()) else { return -1 };
    let sock = set.get_mut::<tcp::Socket>(h);
    if !sock.can_recv() {
        return 0;
    }
    let buf = unsafe { core::slice::from_raw_parts_mut(buf, len) };
    sock.recv_slice(buf).map(|n| n as i32).unwrap_or(-1)
}

extern "C" fn tcp_peer(id: i32) -> u64 {
    let s = st();
    let (Some(h), Some(set)) = (tcp_handle(id), s.sockets.as_mut()) else { return 0 };
    match set.get::<tcp::Socket>(h).remote_endpoint() {
        Some(ep) => (octets(ep.addr) as u64) << 16 | ep.port as u64,
        None => 0,
    }
}

extern "C" fn tcp_close(id: i32) {
    let s = st();
    let (Some(h), Some(set)) = (tcp_handle(id), s.sockets.as_mut()) else { return };
    let sock = set.get_mut::<tcp::Socket>(h);
    // Fechamento educado (FIN) se a conexão está de pé; senão, só solta o socket. O FIN
    // sai nos próximos `poll`; o slot volta a ficar livre na hora e, ao ser reutilizado,
    // `abort` limpa o que sobrou.
    if matches!(sock.state(), tcp::State::Established | tcp::State::CloseWait) {
        sock.close();
        poll();
    } else {
        sock.abort();
    }
    s.tcp_used[id as usize] = false;
}

extern "C" fn udp_bind(port: u16) -> i32 {
    let s = st();
    let Some(set) = s.sockets.as_mut() else { return -1 };
    let Some(i) = s.udp_used.iter().position(|u| !u) else { return -1 };
    let port = if port == 0 { ephemeral() } else { port };
    let sock = set.get_mut::<udp::Socket>(s.udp[i].unwrap());
    sock.close();
    if sock.bind(port).is_err() {
        return -1;
    }
    s.udp_used[i] = true;
    i as i32
}

extern "C" fn udp_send(id: i32, data: *const u8, len: usize, ip: u32, port: u16) -> i32 {
    let s = st();
    let (Some(h), Some(set)) = (udp_handle(id), s.sockets.as_mut()) else { return -1 };
    let data = unsafe { core::slice::from_raw_parts(data, len) };
    let ep = IpEndpoint::new(IpAddress::Ipv4(ip4(ip)), port);
    let r = set.get_mut::<udp::Socket>(h).send_slice(data, ep).map(|_| len as i32).unwrap_or(-1);
    poll();
    r
}

extern "C" fn udp_recv(id: i32, buf: *mut u8, len: usize, meta: *mut u64) -> i32 {
    poll();
    let s = st();
    let (Some(h), Some(set)) = (udp_handle(id), s.sockets.as_mut()) else { return -1 };
    let buf = unsafe { core::slice::from_raw_parts_mut(buf, len) };
    match set.get_mut::<udp::Socket>(h).recv_slice(buf) {
        Ok((n, m)) => {
            unsafe { *meta = (octets(m.endpoint.addr) as u64) << 16 | m.endpoint.port as u64 };
            n as i32
        }
        Err(_) => 0,
    }
}

extern "C" fn udp_close(id: i32) {
    let s = st();
    let (Some(h), Some(set)) = (udp_handle(id), s.sockets.as_mut()) else { return };
    set.get_mut::<udp::Socket>(h).close();
    s.udp_used[id as usize] = false;
}

extern "C" fn dns_start(name: *const u8, len: usize) -> i32 {
    let s = st();
    let (Some(iface), Some(set), Some(dnsh)) = (s.iface.as_mut(), s.sockets.as_mut(), s.dns) else { return -1 };
    if s.ip.is_none() || s.dns_query.is_some() {
        return -1;
    }
    let Ok(name) = core::str::from_utf8(unsafe { core::slice::from_raw_parts(name, len) }) else { return -1 };
    match set.get_mut::<dns::Socket>(dnsh).start_query(iface.context(), name, DnsQueryType::A) {
        Ok(q) => {
            s.dns_query = Some(q);
            1
        }
        Err(_) => -1,
    }
}

extern "C" fn dns_result(id: i32) -> i64 {
    poll();
    let s = st();
    let (Some(set), Some(dnsh), Some(q)) = (s.sockets.as_mut(), s.dns, s.dns_query) else { return -1 };
    if id != 1 {
        return -1;
    }
    match set.get_mut::<dns::Socket>(dnsh).get_query_result(q) {
        Ok(addrs) => {
            s.dns_query = None;
            addrs.iter().next().map_or(-1, |a| octets(*a) as i64)
        }
        Err(dns::GetQueryResultError::Pending) => -2,
        Err(_) => {
            s.dns_query = None;
            -1
        }
    }
}

fn icmp_checksum(data: &[u8]) -> u16 {
    let mut sum = 0u32;
    for c in data.chunks(2) {
        sum += (c[0] as u32) << 8 | *c.get(1).unwrap_or(&0) as u32;
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

extern "C" fn ping_start(ip: u32) -> i32 {
    let s = st();
    let (Some(set), Some(h)) = (s.sockets.as_mut(), s.icmp) else { return -1 };
    if s.ip.is_none() || s.ping.is_some() {
        return -1;
    }
    let sock = set.get_mut::<icmp::Socket>(h);
    if s.icmp_ident == 0 {
        let ident = ((ticks() & 0xFFFF) as u16).max(1);
        if sock.bind(icmp::Endpoint::Ident(ident)).is_err() {
            return -1;
        }
        s.icmp_ident = ident;
    }
    let ident = s.icmp_ident;
    let mut pkt = [0u8; 40];
    pkt[0] = 8; // echo request
    pkt[4..6].copy_from_slice(&ident.to_be_bytes());
    pkt[6..8].copy_from_slice(&1u16.to_be_bytes());
    for (i, b) in pkt[8..].iter_mut().enumerate() {
        *b = i as u8;
    }
    let c = icmp_checksum(&pkt);
    pkt[2..4].copy_from_slice(&c.to_be_bytes());
    if sock.send_slice(&pkt, IpAddress::Ipv4(ip4(ip))).is_err() {
        return -1;
    }
    s.ping = Some((ident, now_us()));
    poll();
    1
}

extern "C" fn ping_result(id: i32) -> i64 {
    poll();
    let s = st();
    let (Some(set), Some(h), Some((ident, sent))) = (s.sockets.as_mut(), s.icmp, s.ping) else { return -1 };
    if id != 1 {
        return -1;
    }
    let sock = set.get_mut::<icmp::Socket>(h);
    let mut buf = [0u8; 128];
    while sock.can_recv() {
        if let Ok((len, _)) = sock.recv_slice(&mut buf) {
            if len >= 8 && buf[0] == 0 && u16::from_be_bytes([buf[4], buf[5]]) == ident {
                s.ping = None;
                return (now_us() - sent).max(1);
            }
        }
    }
    if now_us() - sent > 3_000_000 {
        s.ping = None;
        return -1;
    }
    -2
}

// ------------------------------------------------------------------ ponto de entrada

static API: NetApi = NetApi {
    version: API_VERSION,
    size: core::mem::size_of::<NetApi>() as u32,
    open,
    close,
    poll,
    info,
    configured,
    tcp_connect,
    tcp_listen,
    tcp_state,
    tcp_send,
    tcp_recv,
    tcp_peer,
    tcp_close,
    udp_bind,
    udp_send,
    udp_recv,
    udp_close,
    dns_start,
    dns_result,
    ping_start,
    ping_result,
};

/// Ponto de entrada do ELF: devolve a tabela de funções.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.net_entry")]
pub extern "C" fn net_entry() -> *const NetApi {
    &API
}
