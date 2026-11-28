//! Threads e escalonador round-robin preemptivo, para vários cores.
//!
//! Cada thread tem uma pilha de kernel própria. Quando ela é interrompida
//! (timer, syscall), o vectors.s salva seus registradores num TrapFrame no
//! topo dessa pilha. Trocar de thread = devolver o TrapFrame de outra.
//!
//! Há uma lista global de threads (protegida por spinlock) compartilhada
//! pelos cores. Cada core tem sua thread "idle", que só roda quando não há
//! mais nada pronto; a do core 0 é o próprio kernel_main.

pub mod elf;

use crate::arch::exception::{TrapFrame, FRAME_SIZE, SPSR_EL0T, SPSR_EL1H};
use crate::arch::{self, mmu, timer, MAX_CORES};
use crate::mm::vm::{AddressSpace, Perm, USER_END};
use crate::mm::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

const KSTACK_PAGES: usize = 4; // 16 KiB de pilha de kernel por thread
const USER_STACK_PAGES: usize = 16; // 64 KiB de pilha de usuário
pub const USER_STACK_TOP: usize = USER_END - 16 * PAGE_SIZE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Ready,
    Running,
    Sleeping { until_tick: u64 },
    Dead { code: i64 },
}

pub struct Thread {
    pub id: u64,
    pub name: String,
    pub state: State,
    /// TrapFrame salvo (válido quando a thread não está rodando).
    frame: *mut TrapFrame,
    /// Pilha de kernel (endereço físico das páginas; 0 = pilha de boot).
    kstack: usize,
    space: Option<AddressSpace>,
    /// Se for a thread idle de um core, qual.
    idle_core: Option<usize>,
    pub last_core: usize,
    pub cpu_ticks: u64,
}

// SAFETY: os ponteiros brutos só são usados com a trava do escalonador.
unsafe impl Send for Thread {}

struct Scheduler {
    threads: Vec<Thread>,
    /// Id da thread rodando em cada core (u64::MAX = core ainda não entrou).
    current: [u64; MAX_CORES],
    active_table: [usize; MAX_CORES],
    next_id: u64,
}

static SCHED: SpinLock<Scheduler> = SpinLock::new(Scheduler {
    threads: Vec::new(),
    current: [u64::MAX; MAX_CORES],
    active_table: [0; MAX_CORES],
    next_id: 0,
});

fn new_thread(id: u64, name: String, state: State) -> Thread {
    Thread {
        id,
        name,
        state,
        frame: core::ptr::null_mut(),
        kstack: 0,
        space: None,
        idle_core: None,
        last_core: 0,
        cpu_ticks: 0,
    }
}

/// Registra o fluxo atual deste core como a thread idle dele.
/// Core 0: chamado pelo kernel_main. Cores 1-3: pelo smp::secondary_main.
pub fn init_core(core: usize) {
    SCHED.lock(|s| {
        let id = s.next_id;
        s.next_id += 1;
        let mut t = new_thread(id, format!("idle{core}"), State::Running);
        t.idle_core = Some(core);
        t.last_core = core;
        s.threads.push(t);
        s.current[core] = id;
        s.active_table[core] = mmu::kernel_l1() as usize;
    });
}

/// Reserva uma pilha de kernel e coloca um TrapFrame inicial no topo.
fn new_kstack() -> Option<(usize, *mut TrapFrame)> {
    let base = frame::alloc_contiguous(KSTACK_PAGES)?;
    let top = base + KSTACK_PAGES * PAGE_SIZE;
    let frame = (top - FRAME_SIZE) as *mut TrapFrame;
    unsafe { frame.write(TrapFrame::default()) };
    Some((base, frame))
}

fn free_kstack(base: usize) {
    for i in 0..KSTACK_PAGES {
        frame::free(base + i * PAGE_SIZE);
    }
}

fn add_thread(name: &str, frame: *mut TrapFrame, kstack: usize, space: Option<AddressSpace>) -> u64 {
    SCHED.lock(|s| {
        let id = s.next_id;
        s.next_id += 1;
        let mut t = new_thread(id, name.to_string(), State::Ready);
        t.frame = frame;
        t.kstack = kstack;
        t.space = space;
        s.threads.push(t);
        id
    })
}

/// Cria uma thread de kernel que executa `entry(arg)`.
pub fn spawn_kernel(name: &str, entry: extern "C" fn(usize), arg: usize) -> Option<u64> {
    let (kstack, f) = new_kstack()?;
    unsafe {
        (*f).elr = entry as *const () as u64;
        (*f).spsr = SPSR_EL1H;
        (*f).x[0] = arg as u64;
        (*f).x[30] = kthread_return as *const () as u64; // se `entry` retornar, cai aqui
    }
    Some(add_thread(name, f, kstack, None))
}

/// Cria um processo de usuário a partir de um executável ELF.
pub fn spawn_user(name: &str, image: &[u8]) -> Result<u64, &'static str> {
    let mut space = AddressSpace::new().ok_or("sem memoria")?;
    let entry = elf::load(image, &mut space)?;
    let rw = Perm { write: true, exec: false };
    for i in 1..=USER_STACK_PAGES {
        space.alloc_page(USER_STACK_TOP - i * PAGE_SIZE, rw).ok_or("sem memoria")?;
    }
    let (kstack, f) = new_kstack().ok_or("sem memoria")?;
    unsafe {
        (*f).elr = entry as u64;
        (*f).spsr = SPSR_EL0T;
        (*f).sp_el0 = USER_STACK_TOP as u64;
    }
    Ok(add_thread(name, f, kstack, Some(space)))
}

extern "C" fn kthread_return() -> ! {
    exit_kernel_thread(0)
}

// ---------------------------------------------------------------------
// Troca de contexto (sempre dentro de uma exceção, IRQs desligadas)
// ---------------------------------------------------------------------

impl Scheduler {
    fn index_of(&self, id: u64) -> usize {
        self.threads.iter().position(|t| t.id == id).expect("thread atual sumiu")
    }

    fn current_index(&self, core: usize) -> usize {
        self.index_of(self.current[core])
    }

    fn switch(&mut self, core: usize, frame: *mut TrapFrame) -> *mut TrapFrame {
        let cur = self.current_index(core);
        self.threads[cur].frame = frame;
        if self.threads[cur].state == State::Running {
            self.threads[cur].state = State::Ready;
        }

        // Próxima thread pronta depois da atual (que não seja idle de ninguém);
        // se não houver, a idle deste core.
        let n = self.threads.len();
        let next = (1..=n)
            .map(|k| (cur + k) % n)
            .find(|&i| self.threads[i].state == State::Ready && self.threads[i].idle_core.is_none())
            .unwrap_or_else(|| {
                self.threads.iter().position(|t| t.idle_core == Some(core)).expect("core sem idle")
            });

        let t = &mut self.threads[next];
        t.state = State::Running;
        t.last_core = core;
        self.current[core] = t.id;

        let table = match &t.space {
            Some(space) => space.root(),
            None => mmu::kernel_l1() as usize,
        };
        let frame = t.frame;
        if table != self.active_table[core] {
            mmu::switch_table(table);
            self.active_table[core] = table;
        }
        frame
    }

    /// Libera threads mortas que não estão rodando em nenhum core (uma thread
    /// que acabou de morrer ainda está usando a própria pilha de kernel).
    fn reap(&mut self) {
        let running = self.current;
        let mut i = 0;
        while i < self.threads.len() {
            let t = &self.threads[i];
            if matches!(t.state, State::Dead { .. }) && !running.contains(&t.id) {
                let t = self.threads.remove(i);
                if t.kstack != 0 {
                    free_kstack(t.kstack);
                }
                drop(t.space); // libera páginas e tabelas do processo
            } else {
                i += 1;
            }
        }
    }
}

/// Chamado a cada tick do timer (100 Hz por core).
pub fn on_tick(frame: *mut TrapFrame) -> *mut TrapFrame {
    let core = arch::core_id();
    SCHED.lock(|s| {
        if s.current[core] == u64::MAX {
            return frame; // core ainda não entrou no escalonador
        }
        let cur = s.current_index(core);
        s.threads[cur].cpu_ticks += 1;
        if core == 0 {
            let now = timer::ticks();
            for t in s.threads.iter_mut() {
                if let State::Sleeping { until_tick } = t.state {
                    if now >= until_tick {
                        t.state = State::Ready;
                    }
                }
            }
            s.reap();
        }
        s.switch(core, frame)
    })
}

pub fn yield_now(frame: *mut TrapFrame) -> *mut TrapFrame {
    let core = arch::core_id();
    SCHED.lock(|s| s.switch(core, frame))
}

pub fn sleep(frame: *mut TrapFrame, ms: u64) -> *mut TrapFrame {
    let core = arch::core_id();
    let ticks = (ms * timer::TICK_HZ).div_ceil(1000).max(1);
    SCHED.lock(|s| {
        let cur = s.current_index(core);
        if s.threads[cur].idle_core.is_none() {
            s.threads[cur].state = State::Sleeping { until_tick: timer::ticks() + ticks };
        }
        s.switch(core, frame)
    })
}

pub fn exit_current(frame: *mut TrapFrame, code: i64) -> *mut TrapFrame {
    let core = arch::core_id();
    SCHED.lock(|s| {
        let cur = s.current_index(core);
        if s.threads[cur].idle_core.is_none() {
            s.threads[cur].state = State::Dead { code };
        }
        s.switch(core, frame)
    })
}

/// Executa `f` com o espaço de endereçamento da thread atual (se for de usuário).
pub fn with_current_space<R>(f: impl FnOnce(Option<&AddressSpace>) -> R) -> R {
    let core = arch::core_id();
    SCHED.lock(|s| {
        let cur = s.current_index(core);
        f(s.threads[cur].space.as_ref())
    })
}

pub fn current_id() -> u64 {
    let core = arch::core_id();
    SCHED.lock(|s| s.current[core])
}

pub fn current_name() -> String {
    let core = arch::core_id();
    SCHED.lock(|s| {
        let cur = s.current_index(core);
        s.threads[cur].name.clone()
    })
}

/// Quantas threads existem, sem contar as idle e as mortas.
pub fn count() -> usize {
    SCHED.lock(|s| {
        s.threads
            .iter()
            .filter(|t| t.idle_core.is_none() && !matches!(t.state, State::Dead { .. }))
            .count()
    })
}

/// Ticks gastos pelas threads idle de cada core (para medir uso de CPU).
pub fn idle_ticks() -> [u64; MAX_CORES] {
    SCHED.lock(|s| {
        let mut out = [0; MAX_CORES];
        for t in &s.threads {
            if let Some(c) = t.idle_core {
                out[c] = t.cpu_ticks;
            }
        }
        out
    })
}

// ---------------------------------------------------------------------
// API para threads de kernel (usam `svc` também, como os programas)
// ---------------------------------------------------------------------

pub fn ksleep(ms: u64) {
    unsafe { core::arch::asm!("svc #0", inout("x0") ms => _, in("x8") crate::syscall::SYS_SLEEP) };
}

pub fn exit_kernel_thread(code: i64) -> ! {
    unsafe { core::arch::asm!("svc #0", in("x0") code, in("x8") crate::syscall::SYS_EXIT) };
    unreachable!()
}
