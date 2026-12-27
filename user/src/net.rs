//! ulib::net: cliente da pilha TCP/IP compartilhada (/LIB/NET).
//!
//! A pilha de verdade (smoltcp: Ethernet, ARP, IPv4, ICMP, UDP, TCP, DHCP, DNS) fica em
//! `user/lib/net.rs`, é carregada pelo kernel UMA vez e compartilhada entre os programas (veja
//! `src/shlib.rs`). Ela só existe no kernel e no cartão se algum app escolhido declarar
//! `//@ usa: net`. O kernel só entrega a placa crua (syscall `nic`, um processo por vez); o estado
//! da pilha (endereço IP, sockets) é do processo que a abriu.
//!
//! Tudo sem bloquear: pergunte o estado e tente de novo; chame `Net::poll()` com frequência
//! (o `on_tick` de um app faz isso). Os `read/write` de `Tcp` já fazem `poll` por conta própria.
//!
//! ```ignore
//! //@ usa: net            <- no começo do arquivo do app
//! let mut net = ulib::net::Net::open()?;          // abre a placa e inicia o DHCP
//! while !net.configured() { net.poll(); ulib::sleep(10); }
//! let q = net.dns_start("example.com").unwrap();
//! // ... net.dns_result(q) -> Pending / Failed / Ip([a, b, c, d])
//! let tcp = net.tcp_connect([93, 184, 216, 34], 80).unwrap();
//! // ... tcp.state(), tcp.write(b"GET / HTTP/1.0\r\n\r\n"), tcp.read(&mut buf)
//! ```
//!
//! IPv4 aparece como `[u8; 4]`. Os sockets (`Tcp`, `Udp`) fecham sozinhos no `Drop`.

use crate::{sys, syscall6, ERR};

/// Versão da tabela de funções (a biblioteca e o cliente precisam concordar).
pub const API_VERSION: u32 = 1;

/// Tabela de funções exportada pela biblioteca (`extern "C"`, layout fixo). Ids de socket são
/// índices pequenos; negativo = erro. `ip` é u32 big-endian.
#[repr(C)]
pub struct NetApi {
    pub version: u32,
    pub size: u32,
    /// Abre a placa (exclusivo) e inicia o DHCP. 1 = ok.
    pub open: extern "C" fn() -> u32,
    pub close: extern "C" fn(),
    pub poll: extern "C" fn(),
    /// Texto de situação (placa, MAC, IP, gateway, DNS) no buffer; retorna os bytes.
    pub info: extern "C" fn(*mut u8, usize) -> usize,
    /// 1 se já tem endereço IP.
    pub configured: extern "C" fn() -> u32,
    pub tcp_connect: extern "C" fn(u32, u16) -> i32,
    pub tcp_listen: extern "C" fn(u16) -> i32,
    /// Estado (veja `TcpState`); u32::MAX se o id é inválido.
    pub tcp_state: extern "C" fn(i32) -> u32,
    pub tcp_send: extern "C" fn(i32, *const u8, usize) -> i32,
    /// Bytes lidos; 0 = nada agora (veja `may_recv` para saber se acabou).
    pub tcp_recv: extern "C" fn(i32, *mut u8, usize) -> i32,
    /// Outro lado: ip << 16 | porta (0 se não conectado).
    pub tcp_peer: extern "C" fn(i32) -> u64,
    pub tcp_close: extern "C" fn(i32),
    pub udp_bind: extern "C" fn(u16) -> i32,
    /// id, dados, tamanho, ip, porta
    pub udp_send: extern "C" fn(i32, *const u8, usize, u32, u16) -> i32,
    /// id, buffer, tamanho, meta (ip << 16 | porta). Bytes do datagrama; 0 = nenhum.
    pub udp_recv: extern "C" fn(i32, *mut u8, usize, *mut u64) -> i32,
    pub udp_close: extern "C" fn(i32),
    pub dns_start: extern "C" fn(*const u8, usize) -> i32,
    /// ip (>= 0) | -1 falhou | -2 pendente
    pub dns_result: extern "C" fn(i32) -> i64,
    pub ping_start: extern "C" fn(u32) -> i32,
    /// rtt em microssegundos | -1 sem resposta em 3 s | -2 pendente
    pub ping_result: extern "C" fn(i32) -> i64,
}

// ---- syscall `nic` do kernel (usadas pela biblioteca) ------------------------------------------

#[doc(hidden)]
pub fn sys_open() -> bool {
    syscall6(sys::NIC, 0, 0, 0, 0, 0, 0) != ERR
}

#[doc(hidden)]
pub fn sys_close() {
    syscall6(sys::NIC, 1, 0, 0, 0, 0, 0);
}

/// Texto "placa=..\nmac=..\n" da placa (None se não há placa).
#[doc(hidden)]
pub fn sys_info(buf: &mut [u8]) -> Option<usize> {
    let r = syscall6(sys::NIC, 2, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0);
    (r != ERR).then_some(r as usize)
}

/// Próximo quadro recebido (0 = nenhum). None se este processo não é o dono da placa.
#[doc(hidden)]
pub fn sys_recv(buf: &mut [u8]) -> Option<usize> {
    let r = syscall6(sys::NIC, 3, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0);
    (r != ERR).then_some(r as usize)
}

/// `net_wait`: espera ate `prazo_us` (<= 1000) por um quadro, dormindo em WFE no kernel. `Some(true)` = ha quadro, `Some(false)` = prazo;
/// `None` = o kernel nao tem a chamada (kernel antigo) ou este processo nao e o dono: quem chama cai no `yield_now` de antes.
#[doc(hidden)]
pub fn sys_wait(prazo_us: u64) -> Option<bool> {
    let r = syscall6(sys::NIC, 7, prazo_us, 0, 0, 0, 0);
    (r != ERR).then_some(r != 0)
}

#[doc(hidden)]
pub fn sys_send(frame: &[u8]) -> bool {
    syscall6(sys::NIC, 4, frame.as_ptr() as u64, frame.len() as u64, 0, 0, 0) != ERR
}

/// Lê um registrador de 32 bits do RP1 (endereço da CPU na janela 0x1F_0000_0000..+16 MiB). Diagnóstico.
#[doc(hidden)]
pub fn sys_peek(addr: u64) -> Option<u32> {
    let r = syscall6(sys::NIC, 5, addr, 0, 0, 0, 0);
    (r != ERR).then_some(r as u32)
}

/// Escreve um registrador de 32 bits do RP1. Diagnóstico: um valor errado pode derrubar o USB.
#[doc(hidden)]
pub fn sys_poke(addr: u64, value: u32) -> bool {
    syscall6(sys::NIC, 6, addr, value as u64, 0, 0, 0) != ERR
}

/// Há placa de rede neste sistema? (Não abre; serve para o app avisar o usuário.)
pub fn nic_present() -> bool {
    let mut b = [0u8; 8];
    sys_info(&mut b).is_some()
}

// ---- cliente -----------------------------------------------------------------------------------

/// Resultado de uma consulta DNS.
#[derive(Clone, Copy, PartialEq)]
pub enum Dns {
    Pending,
    Failed,
    Ip([u8; 4]),
}

/// Resultado de um ping.
#[derive(Clone, Copy, PartialEq)]
pub enum Ping {
    Pending,
    /// Sem resposta em 3 s.
    Timeout,
    /// Tempo de ida e volta em microssegundos.
    Rtt(u64),
}

/// Estado de um socket TCP.
#[derive(Clone, Copy, PartialEq)]
pub struct TcpState {
    raw: u32,
}

impl TcpState {
    pub fn is_closed(&self) -> bool {
        self.raw & 0xFF == 0
    }
    pub fn is_connecting(&self) -> bool {
        self.raw & 0xFF == 1
    }
    pub fn is_established(&self) -> bool {
        self.raw & 0xFF == 2
    }
    pub fn is_listening(&self) -> bool {
        self.raw & 0xFF == 4
    }
    /// Há bytes para ler agora.
    pub fn can_recv(&self) -> bool {
        self.raw & (1 << 8) != 0
    }
    pub fn can_send(&self) -> bool {
        self.raw & (1 << 9) != 0
    }
    /// O outro lado ainda pode mandar dados (falso depois que ele fechou e tudo foi lido).
    pub fn may_recv(&self) -> bool {
        self.raw & (1 << 10) != 0
    }
}

/// A pilha aberta neste processo. Ao sair de escopo (Drop) a placa é liberada.
pub struct Net {
    api: &'static NetApi,
}

impl Net {
    /// Carrega a biblioteca, abre a placa de rede e inicia o DHCP.
    pub fn open() -> Result<Net, &'static str> {
        let name = "net";
        let entry = syscall6(sys::LIB, 0, name.as_ptr() as u64, name.len() as u64, 0, 0, 0);
        if entry == ERR {
            return Err("biblioteca /LIB/NET indisponivel (o app precisa declarar '//@ usa: net')");
        }
        let get: extern "C" fn() -> *const NetApi = unsafe { core::mem::transmute(entry as usize) };
        let api = unsafe { &*get() };
        if api.version != API_VERSION || api.size as usize != core::mem::size_of::<NetApi>() {
            return Err("versao da biblioteca net incompativel com este programa");
        }
        if (api.open)() == 0 {
            return Err("sem placa de rede (ou ela esta em uso por outro programa)");
        }
        Ok(Net { api })
    }

    /// Deixa a pilha trabalhar (receber/enviar quadros, DHCP, retransmissões).
    pub fn poll(&mut self) {
        (self.api.poll)()
    }

    /// Já tem endereço IP (o DHCP terminou)?
    pub fn configured(&mut self) -> bool {
        (self.api.poll)();
        (self.api.configured)() != 0
    }

    /// Texto: `placa=`, `mac=`, `ip=`, `gw=` e `dns=` (uma informação por linha).
    pub fn info<'a>(&mut self, buf: &'a mut [u8]) -> &'a str {
        let n = (self.api.info)(buf.as_mut_ptr(), buf.len());
        core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("")
    }

    pub fn tcp_connect(&mut self, ip: [u8; 4], port: u16) -> Option<Tcp> {
        let id = (self.api.tcp_connect)(u32::from_be_bytes(ip), port);
        (id >= 0).then_some(Tcp { api: self.api, id })
    }

    /// Escuta na porta. Quando alguém conecta, o próprio socket passa a `is_established`.
    pub fn tcp_listen(&mut self, port: u16) -> Option<Tcp> {
        let id = (self.api.tcp_listen)(port);
        (id >= 0).then_some(Tcp { api: self.api, id })
    }

    /// `port` 0 = qualquer porta livre.
    pub fn udp_bind(&mut self, port: u16) -> Option<Udp> {
        let id = (self.api.udp_bind)(port);
        (id >= 0).then_some(Udp { api: self.api, id })
    }

    /// Começa a resolver `name` (registro A). Pergunte com `dns_result`.
    pub fn dns_start(&mut self, name: &str) -> Option<i32> {
        let id = (self.api.dns_start)(name.as_ptr(), name.len());
        (id >= 0).then_some(id)
    }

    pub fn dns_result(&mut self, id: i32) -> Dns {
        match (self.api.dns_result)(id) {
            -2 => Dns::Pending,
            r if r < 0 => Dns::Failed,
            r => Dns::Ip((r as u32).to_be_bytes()),
        }
    }

    pub fn ping_start(&mut self, ip: [u8; 4]) -> Option<i32> {
        let id = (self.api.ping_start)(u32::from_be_bytes(ip));
        (id >= 0).then_some(id)
    }

    pub fn ping_result(&mut self, id: i32) -> Ping {
        match (self.api.ping_result)(id) {
            -2 => Ping::Pending,
            r if r < 0 => Ping::Timeout,
            r => Ping::Rtt(r as u64),
        }
    }
}

impl Drop for Net {
    fn drop(&mut self) {
        (self.api.close)()
    }
}

/// Socket TCP. Fecha sozinho (FIN educado) no `Drop`.
pub struct Tcp {
    api: &'static NetApi,
    id: i32,
}

impl Tcp {
    pub fn state(&self) -> TcpState {
        (self.api.poll)();
        TcpState { raw: (self.api.tcp_state)(self.id) }
    }

    /// Envia o que couber; retorna quantos bytes foram aceitos (0 = buffer cheio).
    pub fn write(&self, data: &[u8]) -> Option<usize> {
        let r = (self.api.tcp_send)(self.id, data.as_ptr(), data.len());
        (r >= 0).then_some(r as usize)
    }

    /// Lê o que já chegou (0 = nada agora).
    pub fn read(&self, buf: &mut [u8]) -> Option<usize> {
        let r = (self.api.tcp_recv)(self.id, buf.as_mut_ptr(), buf.len());
        (r >= 0).then_some(r as usize)
    }

    /// (ip, porta) do outro lado.
    pub fn peer(&self) -> Option<([u8; 4], u16)> {
        let p = (self.api.tcp_peer)(self.id);
        (p != 0).then_some((((p >> 16) as u32).to_be_bytes(), p as u16))
    }
}

impl Drop for Tcp {
    fn drop(&mut self) {
        (self.api.tcp_close)(self.id)
    }
}

/// Socket UDP.
pub struct Udp {
    api: &'static NetApi,
    id: i32,
}

impl Udp {
    pub fn send_to(&self, ip: [u8; 4], port: u16, data: &[u8]) -> bool {
        (self.api.udp_send)(self.id, data.as_ptr(), data.len(), u32::from_be_bytes(ip), port) >= 0
    }

    /// Próximo datagrama: (bytes, ip, porta) de quem mandou; `None` se não há nenhum.
    pub fn recv_from(&self, buf: &mut [u8]) -> Option<(usize, [u8; 4], u16)> {
        (self.api.poll)();
        let mut meta = 0u64;
        let r = (self.api.udp_recv)(self.id, buf.as_mut_ptr(), buf.len(), &mut meta);
        (r > 0).then_some((r as usize, ((meta >> 16) as u32).to_be_bytes(), meta as u16))
    }
}

impl Drop for Udp {
    fn drop(&mut self) {
        (self.api.udp_close)(self.id)
    }
}

/// "a.b.c.d" -> IPv4.
pub fn parse_ipv4(s: &str) -> Option<[u8; 4]> {
    let mut out = [0u8; 4];
    let mut parts = s.split('.');
    for o in out.iter_mut() {
        *o = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}
