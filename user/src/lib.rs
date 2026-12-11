//! ulib: a "libc" mínima dos programas do LeanOS.

#![no_std]

use core::arch::asm;
use core::fmt::{self, Write};
use core::sync::atomic::{AtomicUsize, Ordering};

pub mod app;
pub mod clock;
pub mod audio;
pub mod fs;
pub mod hud;
pub mod gfx;
pub mod net;
pub mod layout;
pub mod log;
pub mod registry;
pub mod capture;
pub mod redirect;
pub mod state;
pub mod stats;
pub mod text;
pub mod thread;
pub mod util;

pub mod sys {
    //! Números das syscalls (iguais aos de src/syscall.rs no kernel).
    pub const EXIT: u64 = 0;
    pub const WRITE: u64 = 1;
    pub const YIELD: u64 = 2;
    pub const SLEEP: u64 = 3;
    pub const GETPID: u64 = 4;
    pub const UPTIME: u64 = 5;
    pub const CPU: u64 = 6;
    pub const READFILE: u64 = 7;
    pub const READDIR: u64 = 8;
    pub const SPAWN: u64 = 9;
    pub const GETCHAR: u64 = 10;
    pub const WAIT: u64 = 11;
    pub const PS: u64 = 12;
    pub const KILL: u64 = 13;
    pub const REBOOT: u64 = 14;
    pub const SYSINFO: u64 = 15;
    pub const USB_LIST: u64 = 16;
    pub const MIDI_READ: u64 = 17;
    pub const MIDI_LIST: u64 = 18;
    pub const DECK: u64 = 19;
    pub const DMESG: u64 = 20;
    pub const SCREEN: u64 = 21;
    pub const DISPLAY: u64 = 22;
    pub const FS: u64 = 23;
    pub const STATE: u64 = 24;
    pub const LIB: u64 = 40;
    pub const THREAD_SPAWN: u64 = 44;
    pub const THREAD_EXIT: u64 = 46;
    pub const AUDIO_READ: u64 = 43;
    pub const GFX: u64 = 41;
    pub const STATS: u64 = 42;
    pub const NIC: u64 = 30;
    pub const RT: u64 = 25;
    pub const AUDIO_WRITE: u64 = 26;
    pub const AUDIO_INFO: u64 = 27;
    pub const PLUGIN: u64 = 45;
    pub const AUDIO_LAT: u64 = 47;
    pub const AUDIO_SOAK: u64 = 48;
    pub const QUIET: u64 = 49;
    pub const CORE_COUNT: u64 = 50;
}

/// Contadores por nucleo do kernel, SO LEITURA e sem firmware: [ticks c0..c3, IRQs c0..c3, espurias c0..c3]. None num kernel antigo.
pub fn core_counters() -> Option<[u64; 12]> {
    core_counters16().map(|v| {
        let mut a = [0u64; 12];
        a.copy_from_slice(&v[..12]);
        a
    })
}

/// Os 12 de `core_counters` + [12]/[13] reservados (u64::MAX), [14] pulos da
/// janela do tardio (LATE_JUMPS), [15] pacotes ja concluidos (LATE_DONE). Num kernel so com os 12, [12..16] = u64::MAX (N/D).
pub fn core_counters16() -> Option<[u64; 16]> {
    let mut v = [u64::MAX; 16];
    let r = syscall(sys::CORE_COUNT, v.as_mut_ptr() as u64, core::mem::size_of_val(&v) as u64);
    if r == ERR || (r as usize) < 96 { None } else { Some(v) }
}

/// Segundo monitor ligado e livre para programas? Retorna (largura, altura).
pub fn display2_size() -> Option<(u32, u32)> {
    let r = syscall6(sys::DISPLAY, 1, 0, 0, 0, 0, 0);
    (r != ERR).then_some(((r & 0xFFFF) as u32, ((r >> 16) & 0xFFFF) as u32))
}

/// Preenche um retângulo do segundo monitor com a cor 0xRRGGBB.
pub fn display2_fill(x: u32, y: u32, w: u32, h: u32, rgb: u32) -> bool {
    let rect = x as u64 | (y as u64) << 16 | (w as u64) << 32 | (h as u64) << 48;
    syscall6(sys::DISPLAY, 2, rgb as u64, rect, 0, 0, 0) != ERR
}

/// Desenha linhas de pixels BGRX (32 bits) a partir da linha `y`; `width` pixels por linha.
pub fn display2_blit(y: u32, width: u32, pixels: &[u8]) -> bool {
    syscall6(sys::DISPLAY, 3, y as u64 | (width as u64) << 16, pixels.as_ptr() as u64, pixels.len() as u64, 0, 0) != ERR
}

/// Escreve texto (fonte 8x8 ampliada `scale` vezes) no segundo monitor, em pixels.
pub fn display2_text(x: u32, y: u32, scale: u32, text: &str, fg: u32, bg: u32) -> bool {
    syscall6(sys::DISPLAY, 4, text.as_ptr() as u64, text.len() as u64,
             x as u64 | (y as u64) << 16 | (scale as u64) << 32, fg as u64, bg as u64) != ERR
}

#[inline(always)]
fn syscall6(n: u64, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
    let ret;
    unsafe {
        asm!("svc #0", inlateout("x0") a0 => ret, in("x1") a1, in("x2") a2, in("x3") a3,
             in("x4") a4, in("x5") a5, in("x8") n, options(nostack));
    }
    ret
}

/// Guarda uma cópia da tela atual (o menu faz isso ao voltar de um aplicativo).
pub fn screen_snapshot() -> bool {
    syscall4(sys::SCREEN, 0, 0, 0, 0) != ERR
}

/// Mostra de novo a cópia guardada.
pub fn screen_restore() -> bool {
    syscall4(sys::SCREEN, 1, 0, 0, 0) != ERR
}

/// (largura, altura) da cópia guardada.
pub fn screen_size() -> Option<(u32, u32)> {
    let r = syscall4(sys::SCREEN, 2, 0, 0, 0);
    (r != ERR).then_some(((r & 0xFFFF) as u32, ((r >> 16) & 0xFFFF) as u32))
}

/// Grava a cópia guardada no cartão como BMP (SCRnnnnn.BMP). `progress` recebe a
/// porcentagem durante a gravação. Retorna o número do arquivo.
pub fn screen_save(mut progress: impl FnMut(u32)) -> Result<u32, &'static str> {
    if syscall4(sys::SCREEN, 3, 0, 0, 0) == ERR {
        return Err("nao foi possivel criar o arquivo");
    }
    loop {
        let pct = syscall4(sys::SCREEN, 4, 0, 0, 0);
        if pct == ERR {
            return Err("erro ao gravar no cartao");
        }
        progress(pct as u32);
        if pct >= 100 {
            break;
        }
        yield_now(); // dá a vez a outros programas entre os pedaços
    }
    let n = syscall4(sys::SCREEN, 5, 0, 0, 0);
    if n == ERR { Err("erro ao concluir o arquivo") } else { Ok(n as u32) }
}

/// Texto do último erro de captura de tela.
pub fn screen_error<'a>(buf: &'a mut [u8]) -> &'a str {
    let r = syscall4(sys::SCREEN, 6, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
    if r == ERR { "" } else { core::str::from_utf8(&buf[..r as usize]).unwrap_or("") }
}

/// Últimas `lines` linhas do log do kernel (mensagens do boot e dos drivers).
pub fn dmesg<'a>(buf: &'a mut [u8], lines: usize) -> &'a str {
    let r = syscall4(sys::DMESG, buf.as_mut_ptr() as u64, buf.len() as u64, lines as u64, 0);
    if r == ERR {
        return "";
    }
    // O corte pode cair no meio de um caractere UTF-8: pula até o primeiro byte válido.
    let bytes = &buf[..r as usize];
    let start = (0..bytes.len().min(4)).find(|&i| core::str::from_utf8(&bytes[i..]).is_ok()).unwrap_or(0);
    core::str::from_utf8(&bytes[start..]).unwrap_or("")
}

/// O D6 (FIFINE AmpliGame, 15 teclas com tela) está conectado?
pub fn deck_present() -> bool {
    syscall4(sys::DECK, 0, 0, 0, 0) == 1
}

/// Apaga todas as teclas.
pub fn deck_clear() {
    syscall4(sys::DECK, 1, 0, 0, 0);
}

/// Envia um JPEG 100x100 (girado 180 graus) para a tecla `pos` (0 = canto
/// superior esquerdo, linha a linha). Só aparece depois de `deck_commit`.
pub fn deck_image(pos: usize, jpeg: &[u8]) -> bool {
    syscall4(sys::DECK, 2, pos as u64, jpeg.as_ptr() as u64, jpeg.len() as u64) != ERR
}

/// Mostra o que foi enviado.
pub fn deck_commit() {
    syscall4(sys::DECK, 3, 0, 0, 0);
}

pub fn deck_brightness(pct: u8) {
    syscall4(sys::DECK, 4, pct as u64, 0, 0);
}

/// Próxima tecla: (posição 0-14, apertada?). `None` se não há evento.
pub fn deck_event() -> Option<(usize, bool)> {
    let r = syscall4(sys::DECK, 5, 0, 0, 0);
    (r != ERR).then_some(((r & 0xFF) as usize, r & 0x100 != 0))
}

/// Quantos pacotes o kernel ainda não enviou ao aparelho.
pub fn deck_pending() -> usize {
    syscall4(sys::DECK, 6, 0, 0, 0) as usize
}

fn text_syscall<'a>(n: u64, buf: &'a mut [u8]) -> &'a str {
    let r = syscall(n, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == ERR { "" } else { core::str::from_utf8(&buf[..r as usize]).unwrap_or("") }
}

/// Dispositivos USB conectados, um por linha.
pub fn usb_list<'a>(buf: &'a mut [u8]) -> &'a str {
    text_syscall(sys::USB_LIST, buf)
}

/// Dispositivos MIDI ("N: nome" por linha).
pub fn midi_list<'a>(buf: &'a mut [u8]) -> &'a str {
    text_syscall(sys::MIDI_LIST, buf)
}

/// Evento MIDI: de qual dispositivo e a mensagem (status, dado1, dado2).
#[derive(Clone, Copy)]
pub struct MidiEvent {
    pub device: u8,
    pub status: u8,
    pub data1: u8,
    pub data2: u8,
}

/// Lê os eventos MIDI pendentes (não bloqueia). Retorna quantos vieram.
pub fn midi_read(events: &mut [MidiEvent]) -> usize {
    let mut raw = [0u8; 256];
    let max = (events.len() * 4).min(raw.len());
    let r = syscall(sys::MIDI_READ, raw.as_mut_ptr() as u64, max as u64);
    if r == ERR {
        return 0;
    }
    let n = r as usize / 4;
    for (i, e) in events.iter_mut().take(n).enumerate() {
        let p = &raw[i * 4..i * 4 + 4];
        *e = MidiEvent { device: p[0], status: p[1], data1: p[2], data2: p[3] };
    }
    n
}

/// Códigos que o teclado manda para as setas (acima de 0x7F, fora do ASCII).
pub const KEY_UP: u8 = 0x80;
pub const KEY_DOWN: u8 = 0x81;
pub const KEY_LEFT: u8 = 0x82;
pub const KEY_RIGHT: u8 = 0x83;
pub const KEY_HOME: u8 = 0x84;
pub const KEY_END: u8 = 0x85;
pub const KEY_PGUP: u8 = 0x86;
pub const KEY_PGDN: u8 = 0x87;
pub const KEY_DEL: u8 = 0x88;
pub const KEY_INS: u8 = 0x89;
/// F1..F10 = KEY_F1 + 0..9.
pub const KEY_F1: u8 = 0x90;

const RUNNING: u64 = u64::MAX - 1;

// Argumentos do programa: o kernel passa endereço e tamanho em x0/x1 no _start.
static ARGS_PTR: AtomicUsize = AtomicUsize::new(0);
static ARGS_LEN: AtomicUsize = AtomicUsize::new(0);

#[doc(hidden)]
pub fn set_args(ptr: usize, len: usize) {
    ARGS_PTR.store(ptr, Ordering::Relaxed);
    ARGS_LEN.store(len, Ordering::Relaxed);
}

/// Texto passado ao programa (ex.: "cat /LEIAME.TXT" -> "/LEIAME.TXT").
pub fn args() -> &'static str {
    let (p, n) = (ARGS_PTR.load(Ordering::Relaxed), ARGS_LEN.load(Ordering::Relaxed));
    if p == 0 || n == 0 {
        return "";
    }
    core::str::from_utf8(unsafe { core::slice::from_raw_parts(p as *const u8, n) }).unwrap_or("")
}

/// Espera o processo `pid` terminar. Retorna o código de saída
/// (None se o pid não existe).
pub fn wait(pid: u64) -> Option<i64> {
    loop {
        match syscall(sys::WAIT, pid, 0) {
            RUNNING => sleep(20),
            ERR => return None,
            code => return Some(code as i64),
        }
    }
}

/// Tabela de processos em texto.
pub fn ps<'a>(buf: &'a mut [u8]) -> &'a str {
    let r = syscall(sys::PS, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == ERR { "" } else { core::str::from_utf8(&buf[..r as usize]).unwrap_or("") }
}

/// Informações do sistema em texto.
pub fn sysinfo<'a>(buf: &'a mut [u8]) -> &'a str {
    let r = syscall(sys::SYSINFO, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == ERR { "" } else { core::str::from_utf8(&buf[..r as usize]).unwrap_or("") }
}

pub fn kill(pid: u64) -> bool {
    syscall(sys::KILL, pid, 0) != ERR
}

pub fn reboot() -> ! {
    syscall(sys::REBOOT, 0, 0);
    loop {}
}

/// Reinicia com o flag `tryboot` (o firmware le `tryboot.txt` no proximo boot; docs/UPDATE.md).
pub fn reboot_tryboot() -> ! {
    syscall(sys::REBOOT, 2, 0);
    loop {}
}

pub fn poweroff() -> ! {
    syscall(sys::REBOOT, 1, 0);
    loop {}
}

/// Tenta ler uma tecla; `None` se ninguém digitou nada.
pub fn try_getchar() -> Option<u8> {
    let r = syscall(sys::GETCHAR, 0, 0);
    (r != ERR).then_some(r as u8)
}

/// Espera até uma tecla ser digitada.
pub fn getchar() -> u8 {
    loop {
        if let Some(c) = try_getchar() {
            return c;
        }
        sleep(10);
    }
}

const ERR: u64 = u64::MAX;

#[inline(always)]
fn syscall(n: u64, a0: u64, a1: u64) -> u64 {
    syscall4(n, a0, a1, 0, 0)
}

#[inline(always)]
fn syscall4(n: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
    let ret;
    unsafe {
        asm!("svc #0", inlateout("x0") a0 => ret, in("x1") a1, in("x2") a2, in("x3") a3,
             in("x8") n, options(nostack));
    }
    ret
}

/// Lê um arquivo inteiro (até o tamanho de `buf`). Retorna quantos bytes.
pub fn read_file(path: &str, buf: &mut [u8]) -> Option<usize> {
    let r = syscall4(sys::READFILE, path.as_ptr() as u64, path.len() as u64,
                     buf.as_mut_ptr() as u64, buf.len() as u64);
    (r != ERR).then_some(r as usize)
}

/// Lista um diretório: um nome por linha (diretórios terminam com '/').
pub fn readdir<'a>(path: &str, buf: &'a mut [u8]) -> Option<&'a str> {
    let r = syscall4(sys::READDIR, path.as_ptr() as u64, path.len() as u64,
                     buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == ERR {
        return None;
    }
    core::str::from_utf8(&buf[..r as usize]).ok()
}

/// Inicia um programa (do cartão ou embutido), passando `args`. Retorna o pid.
pub fn spawn(path: &str, args: &str) -> Option<u64> {
    let r = syscall4(sys::SPAWN, path.as_ptr() as u64, path.len() as u64, args.as_ptr() as u64, args.len() as u64);
    (r != ERR).then_some(r)
}

pub fn exit(code: i64) -> ! {
    syscall(sys::EXIT, code as u64, 0);
    loop {}
}

pub fn write(s: &str) -> u64 {
    syscall(sys::WRITE, s.as_ptr() as u64, s.len() as u64)
}

/// Modo silencioso dos testes: com `on`, a saida dos OUTROS processos some da tela (a deste continua) ate
/// desligar ou este processo sair. Usado pelo shell do runner de testes (docs/TESTES.md).
pub fn quiet(on: bool) {
    syscall(sys::QUIET, on as u64, 0);
}

/// Contador de passos do plano na tela (runner de testes): `n` = passos ja mostrados, `total` = N. Devolve o contador do kernel.
pub fn quiet_steps(n: u32, total: u32) -> u32 {
    syscall4(sys::QUIET, 2, n as u64, total as u64, 0) as u32
}

/// Le o contador de passos do kernel (os filhos o avancam com `passo`).
pub fn quiet_get() -> u32 {
    syscall(sys::QUIET, 3, 0) as u32
}

/// Publica um passo do plano de testes de dentro de um programa mudo: o kernel mostra `n/N texto` na tela
/// (passa pelo mudo) e avanca o contador. Sem plano, so mostra o texto. Uma linha so, ate ~200 bytes.
pub fn passo(texto: &str) {
    // Com hora (regra: todo log na tela leva hh:mm:ss): o kernel poe `n/N ` na frente, entao a linha sai `n/N hh:mm:ss texto`.
    let mut com_hora = crate::text::Text::<224>::new();
    let _ = core::fmt::Write::write_fmt(&mut com_hora, format_args!("{} {}", crate::log::Stamp, texto));
    let texto = com_hora.as_str();
    let mut buf = [0u8; 224];
    buf[0] = 0x1E;
    let mut n = texto.len().min(200);
    while !texto.is_char_boundary(n) {
        n -= 1;
    }
    buf[1..1 + n].copy_from_slice(&texto.as_bytes()[..n]);
    buf[1 + n] = b'\n';
    write(unsafe { core::str::from_utf8_unchecked(&buf[..n + 2]) });
}

/// Marca este processo como "tempo real" (audio): ele passa a rodar so nos cores reservados (2 e 3)
/// enquanto a marca estiver ligada, e o resto do sistema (interface, USB...) fica nos cores 0 e 1.
pub fn rt(on: bool) {
    syscall(sys::RT, on as u64, 0);
}

/// Manda quadros estereo (L, R intercalados, i32 de 24 bits) para a saida de audio USB.
/// Devolve quantos QUADROS entraram na fila (nao bloqueia; 0 = fila cheia).
pub fn audio_write(samples: &[i32]) -> usize {
    let frames = samples.len() / 2;
    let r = syscall(sys::AUDIO_WRITE, samples.as_ptr() as u64, frames as u64);
    if r == ERR { 0 } else { r as usize }
}

/// Primeira base e tamanho de cada "fatia" da janela de modulos de plugin (veja o kernel, elf.rs).
const PLUGIN_BASE: usize = 0x40_3000_0000;
const PLUGIN_SLOT: usize = 8 << 20;
static PLUGIN_NEXT: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(PLUGIN_BASE);

/// Carrega `/plugins/<nome>.plg` (modulo LOPS, ELF PIE) numa fatia livre da janela de modulos deste
/// processo. Devolve o endereco do ponto de entrada (`lops_entry`), ou `None` se falhou (o motivo vai
/// para o log do kernel).
pub fn plugin_load(path: &str) -> Option<usize> {
    let base = PLUGIN_NEXT.fetch_add(PLUGIN_SLOT, core::sync::atomic::Ordering::Relaxed);
    let r = syscall4(sys::PLUGIN, path.as_ptr() as u64, path.len() as u64, base as u64, 0);
    if r == ERR { None } else { Some(r as usize) }
}

/// Modo de baixa latencia do audio USB: `lead_us` > 0 liga (a thread de audio do kernel roda sem dormir num
/// core reservado e a saida fica adiantada so `lead_us` us; de 1000 a 5000 e razoavel); 0 desliga.
/// Liga (`op` 0, `arg` = intervalo em ms) ou desliga (1) a medida do round trip DENTRO da thread de audio do kernel.
pub fn audio_soak_ctl(op: u64, arg: u64) {
    syscall(sys::AUDIO_SOAK, op, arg);
}

/// Texto da medida dentro da thread de audio: `op` 2 = janela desde a ultima leitura (zera), 3 = tudo, 4 = rastreio dos ultimos cliques.
pub fn audio_soak_text<'a>(op: u64, buf: &'a mut [u8]) -> &'a str {
    let r = syscall4(sys::AUDIO_SOAK, op, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
    if r == ERR { "" } else { core::str::from_utf8(&buf[..r as usize]).unwrap_or("") }
}

/// Traco T0-T10 do kernel (etapa 5 do P2): copia as entradas brutas (32 bytes cada) a partir da entrada `de`. Devolve os bytes copiados.
pub fn audio_traco_bytes(buf: &mut [u8], de: usize) -> usize {
    let r = syscall4(sys::AUDIO_SOAK, 20, buf.as_mut_ptr() as u64, buf.len() as u64, de as u64);
    if r == ERR { 0 } else { r as usize }
}

/// Sentinela do IN (docs/transport R1b): copia os registros brutos (32 bytes cada) a partir do registro `de`.
pub fn audio_sent_bytes(buf: &mut [u8], de: usize) -> usize {
    let r = syscall4(sys::AUDIO_SOAK, 24, buf.as_mut_ptr() as u64, buf.len() as u64, de as u64);
    if r == ERR { 0 } else { r as usize }
}

pub fn audio_latency(lead_us: u32) {
    syscall(sys::AUDIO_LAT, lead_us as u64, 0);
}

/// Estado da saida de audio USB (texto).
pub fn audio_info<'a>(buf: &'a mut [u8]) -> &'a str {
    text_syscall(sys::AUDIO_INFO, buf)
}

pub fn yield_now() {
    syscall(sys::YIELD, 0, 0);
}

pub fn sleep(ms: u64) {
    syscall(sys::SLEEP, ms, 0);
}

pub fn getpid() -> u64 {
    syscall(sys::GETPID, 0, 0)
}

pub fn uptime_ms() -> u64 {
    syscall(sys::UPTIME, 0, 0)
}

/// Em qual core (0-3) este processo está rodando agora.
pub fn cpu() -> u64 {
    syscall(sys::CPU, 0, 0)
}

/// Junta o texto formatado num buffer e faz um único `write` (assim linhas
/// de processos diferentes não se misturam no meio).
pub struct LineWriter {
    buf: [u8; 256],
    len: usize,
}

impl LineWriter {
    pub const fn new() -> Self {
        Self { buf: [0; 256], len: 0 }
    }
    pub fn flush(&mut self) {
        if self.len > 0 {
            // Com o redirecionamento ligado (o `>` do shell) a saída vai para o buffer, não para a tela.
            if !redirect::push(&self.buf[..self.len]) {
                write(unsafe { core::str::from_utf8_unchecked(&self.buf[..self.len]) });
            }
            self.len = 0;
        }
    }
}

impl Write for LineWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for &b in s.as_bytes() {
            if self.len == self.buf.len() {
                self.flush();
            }
            self.buf[self.len] = b;
            self.len += 1;
        }
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    let mut w = LineWriter::new();
    let _ = w.write_fmt(args);
    w.flush();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

/// Define o ponto de entrada do programa: `ulib::entry!(main);`
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        #[unsafe(no_mangle)]
        #[unsafe(link_section = ".text.start")]
        pub extern "C" fn _start(args_ptr: usize, args_len: usize) -> ! {
            $crate::set_args(args_ptr, args_len);
            $main();
            $crate::exit(0)
        }
    };
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("[pid {}] panic: {}", getpid(), info);
    exit(101)
}
