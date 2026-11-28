//! ulib: a "libc" mínima dos programas do RustOS.

#![no_std]

use core::arch::asm;
use core::fmt::{self, Write};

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

/// Inicia um programa do cartão. Retorna o pid.
pub fn spawn(path: &str) -> Option<u64> {
    let r = syscall(sys::SPAWN, path.as_ptr() as u64, path.len() as u64);
    (r != ERR).then_some(r)
}

pub fn exit(code: i64) -> ! {
    syscall(sys::EXIT, code as u64, 0);
    loop {}
}

pub fn write(s: &str) -> u64 {
    syscall(sys::WRITE, s.as_ptr() as u64, s.len() as u64)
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
            write(unsafe { core::str::from_utf8_unchecked(&self.buf[..self.len]) });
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
        pub extern "C" fn _start() -> ! {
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
