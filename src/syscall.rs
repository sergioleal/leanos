//! Syscalls: como programas de usuário pedem coisas ao kernel.
//!
//! Convenção (igual à do Linux em AArch64): número em x8, argumentos em
//! x0..x5, instrução `svc #0`, resultado volta em x0 (u64::MAX = erro).

use crate::arch::exception::{describe, TrapFrame, EC_SVC64};
use crate::arch::timer;
use crate::{console, fs, task};
use alloc::string::String;

pub const SYS_EXIT: u64 = 0; // exit(code)
pub const SYS_WRITE: u64 = 1; // write(ptr, len) -> bytes escritos
pub const SYS_YIELD: u64 = 2; // yield()
pub const SYS_SLEEP: u64 = 3; // sleep(ms)
pub const SYS_GETPID: u64 = 4; // getpid() -> id
pub const SYS_UPTIME: u64 = 5; // uptime() -> milissegundos
pub const SYS_CPU: u64 = 6; // cpu() -> número do core em que está rodando
pub const SYS_READFILE: u64 = 7; // readfile(path, len, buf, buflen) -> bytes lidos
pub const SYS_READDIR: u64 = 8; // readdir(path, len, buf, buflen) -> bytes ("nome\n"...)
pub const SYS_SPAWN: u64 = 9; // spawn(path, len) -> pid
pub const SYS_GETCHAR: u64 = 10; // getchar() -> tecla, ou erro se não há nenhuma (não bloqueia)

const ERR: u64 = u64::MAX;
const MAX_PATH: usize = 256;

/// Exceção síncrona vinda do EL0: syscall, ou o programa fez algo proibido.
pub fn handle_el0_sync(frame: *mut TrapFrame) -> *mut TrapFrame {
    let f = unsafe { &*frame };
    if f.ec() == EC_SVC64 {
        return dispatch(frame);
    }
    // O programa errou: mata só ele, o resto do sistema segue.
    let (what, detail) = describe(f);
    console::set_fg(0xFF, 0xA0, 0x40);
    crate::println!(
        "[kernel] processo {} ({}) morto: {} {} em {:#x} (pc={:#x})",
        task::current_id(),
        task::current_name(),
        what,
        detail,
        f.far,
        f.elr
    );
    console::set_fg(0xE0, 0xE0, 0xE0);
    task::exit_current(frame, -1)
}

pub fn dispatch(frame: *mut TrapFrame) -> *mut TrapFrame {
    let f = unsafe { &mut *frame };
    let a = [f.x[0] as usize, f.x[1] as usize, f.x[2] as usize, f.x[3] as usize];
    match f.x[8] {
        SYS_EXIT => return task::exit_current(frame, a[0] as i64),
        SYS_YIELD => return task::yield_now(frame),
        SYS_SLEEP => return task::sleep(frame, a[0] as u64),
        SYS_WRITE => f.x[0] = sys_write(f, a[0], a[1]),
        SYS_GETPID => f.x[0] = task::current_id(),
        SYS_UPTIME => f.x[0] = timer::uptime_us() / 1000,
        SYS_CPU => f.x[0] = crate::arch::core_id() as u64,
        SYS_READFILE => f.x[0] = sys_readfile(f, a[0], a[1], a[2], a[3]),
        SYS_READDIR => f.x[0] = sys_readdir(f, a[0], a[1], a[2], a[3]),
        SYS_SPAWN => f.x[0] = sys_spawn(f, a[0], a[1]),
        SYS_GETCHAR => f.x[0] = crate::input::pop().map_or(ERR, |c| c as u64),
        _ => f.x[0] = ERR,
    }
    frame
}

/// Nunca confie em ponteiros do usuário: a faixa precisa estar mapeada no
/// espaço dele (senão o próprio kernel daria falha de página) e, se o kernel
/// vai escrever, precisa ser gravável.
fn user_ok(f: &TrapFrame, ptr: usize, len: usize, write: bool) -> bool {
    !f.from_user() || task::with_current_space(|s| s.is_some_and(|s| s.check_range(ptr, len, write)))
}

fn user_str(f: &TrapFrame, ptr: usize, len: usize) -> Option<String> {
    if len > MAX_PATH || !user_ok(f, ptr, len, false) {
        return None;
    }
    let bytes = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
    core::str::from_utf8(bytes).ok().map(String::from)
}

/// Copia `data` para o buffer do usuário. Retorna quantos bytes copiou.
fn copy_out(f: &TrapFrame, data: &[u8], buf: usize, buflen: usize) -> u64 {
    let n = data.len().min(buflen);
    if !user_ok(f, buf, n, true) {
        return ERR;
    }
    unsafe { core::ptr::copy_nonoverlapping(data.as_ptr(), buf as *mut u8, n) };
    n as u64
}

fn sys_write(f: &TrapFrame, ptr: usize, len: usize) -> u64 {
    let len = len.min(4096);
    if !user_ok(f, ptr, len, false) {
        return ERR;
    }
    let bytes = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
    let text = core::str::from_utf8(bytes).unwrap_or("<texto invalido>");
    crate::print!("{text}");
    len as u64
}

fn sys_readfile(f: &TrapFrame, path: usize, len: usize, buf: usize, buflen: usize) -> u64 {
    let Some(path) = user_str(f, path, len) else { return ERR };
    match fs::read_file(&path) {
        Ok(data) => copy_out(f, &data, buf, buflen),
        Err(_) => ERR,
    }
}

fn sys_readdir(f: &TrapFrame, path: usize, len: usize, buf: usize, buflen: usize) -> u64 {
    let Some(path) = user_str(f, path, len) else { return ERR };
    let Ok(entries) = fs::list_dir(&path) else { return ERR };
    let mut text = String::new();
    for e in entries {
        text.push_str(&e.name);
        text.push_str(if e.is_dir { "/\n" } else { "\n" });
    }
    copy_out(f, text.as_bytes(), buf, buflen)
}

fn sys_spawn(f: &TrapFrame, path: usize, len: usize) -> u64 {
    let Some(path) = user_str(f, path, len) else { return ERR };
    let Ok(image) = fs::read_file(&path) else { return ERR };
    let name = path.rsplit('/').next().unwrap_or("?").to_ascii_lowercase();
    task::spawn_user(&name, &image).unwrap_or(ERR)
}
