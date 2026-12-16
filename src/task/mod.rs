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
use crate::mm::vm::{AddressSpace, Perm, USER_END, USER_START};
use crate::mm::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Estado de ponto flutuante/NEON de um processo de usuário: q0-q31 (64 u64) + FPCR + FPSR.
/// Layout fixo, usado por `fp_save`/`fp_restore` (src/arch/fp.s). O kernel é softfloat e
/// nunca usa esses registradores, então salvar/restaurar na troca de contexto basta.
#[repr(C, align(16))]
pub struct FpState {
    regs: [u64; 64],
    fpcr: u64,
    fpsr: u64,
}

impl FpState {
    const ZERO: FpState = FpState { regs: [0; 64], fpcr: 0, fpsr: 0 };
}

unsafe extern "C" {
    fn fp_save(state: *mut FpState);
    fn fp_restore(state: *const FpState);
}

/// Primeiro core reservado ao audio. Enquanto existir ao menos uma thread "tempo real" (`rt`) e o
/// sistema tiver 4 cores, os cores `RT_FIRST_CORE..` so rodam threads `rt` e as demais (kernel,
/// interface, USB...) ficam nos cores abaixo: o audio deixa de ser interrompido por elas.
const RT_FIRST_CORE: usize = 2;
/// Core EXCLUSIVO do transporte de audio USB: enquanto existir uma thread fixada (`pin`) nele, mais nada e escalonado la
/// (threads rt comuns ficam so no core 2), e a thread de audio fica la em laco ocupado, sem entrar no escalonador.
const AUDIO_CORE: usize = 3;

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
    /// Espaço de endereçamento; as threads do mesmo processo compartilham o mesmo (`Arc`).
    space: Option<Arc<AddressSpace>>,
    /// Processo a que a thread pertence: o id da thread principal (igual ao `id` nela).
    group: u64,
    /// Se for a thread idle de um core, qual.
    idle_core: Option<usize>,
    pub last_core: usize,
    pub cpu_ticks: u64,
    /// Pediram para matar esta thread enquanto ela rodava em outro core:
    /// ela morre no próximo tick daquele core.
    kill_pending: bool,
    /// Estado de FP/NEON (só threads de usuário). Alocado na criação, nunca dentro da
    /// interrupção: o `switch` só copia de/para ele.
    fp: Option<Box<FpState>>,
    /// Thread de tempo real (audio): roda so nos cores reservados quando a reserva esta ativa.
    rt: bool,
    /// Fixada num core (so a thread de audio no modo de baixa latencia: `AUDIO_CORE`, exclusivo dela; docs/AUDIO.md §15).
    pin: Option<usize>,
}

// SAFETY: os ponteiros brutos só são usados com a trava do escalonador.
unsafe impl Send for Thread {}

struct Scheduler {
    threads: Vec<Thread>,
    /// Id da thread rodando em cada core (u64::MAX = core ainda não entrou).
    current: [u64; MAX_CORES],
    active_table: [usize; MAX_CORES],
    /// Thread que o core acabou de largar na última troca: ele ainda executa o fim do tratador de exceção
    /// na pilha de kernel dela, então nenhum outro core pode retomá-la (nem a pilha ser liberada) até o
    /// core voltar ao escalonador (u64::MAX = nenhuma).
    leaving: [u64; MAX_CORES],
    next_id: u64,
    /// (id, código de saída) das threads já recolhidas, para o `wait` achar
    /// mesmo depois que a memória da thread foi liberada. Guarda as últimas 64.
    exited: Vec<(u64, i64)>,
}

static SCHED: SpinLock<Scheduler> = SpinLock::new(Scheduler {
    threads: Vec::new(),
    current: [u64::MAX; MAX_CORES],
    active_table: [0; MAX_CORES],
    leaving: [u64::MAX; MAX_CORES],
    next_id: 0,
    exited: Vec::new(),
});

/// Resultado de esperar um processo.
pub enum WaitStatus {
    Running,
    Exited(i64),
    Unknown,
}

fn new_thread(id: u64, name: String, state: State) -> Thread {
    Thread {
        id,
        name,
        state,
        frame: core::ptr::null_mut(),
        kstack: 0,
        space: None,
        group: id,
        idle_core: None,
        last_core: 0,
        cpu_ticks: 0,
        kill_pending: false,
        fp: None,
        rt: false,
        pin: None,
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

fn add_thread(name: &str, frame: *mut TrapFrame, kstack: usize, space: Option<Arc<AddressSpace>>, group: Option<u64>) -> u64 {
    // Processos de usuario ganham estado de FP proprio (zerado), alocado antes da trava.
    let fp = space.is_some().then(|| Box::new(FpState::ZERO));
    SCHED.lock(|s| {
        let id = s.next_id;
        s.next_id += 1;
        let mut t = new_thread(id, name.to_string(), State::Ready);
        t.frame = frame;
        t.kstack = kstack;
        t.space = space;
        t.fp = fp;
        if let Some(g) = group {
            t.group = g;
        }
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
    Some(add_thread(name, f, kstack, None, None))
}

/// Cria um processo de usuário a partir de um executável ELF.
/// `args` (texto, até 255 bytes) é copiado para o topo da pilha do processo;
/// o programa recebe o endereço em x0 e o tamanho em x1 (veja ulib::args).
pub fn spawn_user(name: &str, image: &[u8], args: &[u8]) -> Result<u64, &'static str> {
    let space = AddressSpace::new().ok_or("sem memoria")?;
    let entry = elf::load(image, &space)?;
    let rw = Perm { write: true, exec: false };
    for i in 1..=USER_STACK_PAGES {
        space.alloc_page(USER_STACK_TOP - i * PAGE_SIZE, rw).ok_or("sem memoria")?;
    }
    // Argumentos no topo da pilha: escritos pelo endereço físico, porque a
    // tabela de páginas ativa agora é a de quem chamou, não a do processo novo.
    let args = &args[..args.len().min(255)];
    let args_va = USER_STACK_TOP - 256;
    for (i, &b) in args.iter().enumerate() {
        let pa = space.translate(args_va + i).ok_or("pilha nao mapeada")?;
        unsafe { core::ptr::write_volatile(pa as *mut u8, b) };
    }
    let (kstack, f) = new_kstack().ok_or("sem memoria")?;
    unsafe {
        (*f).elr = entry as u64;
        (*f).spsr = SPSR_EL0T;
        (*f).sp_el0 = args_va as u64 - 16; // pilha começa abaixo dos argumentos
        (*f).x[0] = args_va as u64;
        (*f).x[1] = args.len() as u64;
    }
    Ok(add_thread(name, f, kstack, Some(Arc::new(space)), None))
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
        self.leaving[core] = u64::MAX; // já estamos numa pilha nova: a thread largada antes não é mais usada
        self.threads[cur].frame = frame;
        if self.threads[cur].state == State::Running {
            self.threads[cur].state = State::Ready;
        }
        // FP/NEON: os registradores v0-v31 ainda sao os do processo que estava rodando (o
        // kernel e softfloat e nao os toca). Guarda-os antes de passar o core adiante. Tudo
        // isto acontece sob a trava do escalonador, entao outro core que pegue esta thread
        // depois ja ve o estado salvo.
        if let Some(fp) = self.threads[cur].fp.as_deref_mut() {
            unsafe { fp_save(fp) };
        }

        // Próxima thread pronta depois da atual (que não seja idle de ninguém);
        // se não houver, a idle deste core.
        let n = self.threads.len();
        // Reserva de cores: ativa enquanto houver uma thread rt viva e 4 cores no sistema.
        let reserve = crate::smp::online() > RT_FIRST_CORE
            && self.threads.iter().any(|t| t.rt && !matches!(t.state, State::Dead { .. }));
        let leaving = self.leaving;
        let online = crate::smp::online();
        let eligible = |i: usize| {
            let t = &self.threads[i];
            t.state == State::Ready
                && t.idle_core.is_none()
                && !leaving.contains(&t.id)
                && match t.pin.filter(|&c| online > c) {
                    Some(c) => core == c,
                    // ISOLAMENTO (docs/PLANO_ISOLAMENTO_E_RECUPERACAO.md, G1): com a reserva ativa (ha thread rt viva) o core 3 e SO da thread
                    // fixada nele (a de audio USB), o core 2 e SO das threads rt NAO fixadas (o laco do rig) e as demais (shell, controle, cadeia,
                    // carga) rodam so nos cores 0 e 1. Antes, o rig rt caia no 3 (ou, depois da fixacao, migrava para 0/1 e se misturava ao resto)
                    // e a thread de audio, fixada no 3, esperava o proximo tick (6 a 16 ms) para ter o core: a captura chegava em rajada.
                    // Sem thread rt viva, nada muda (todos os cores para todos).
                    None => !reserve || if t.rt { core == RT_FIRST_CORE } else { core < RT_FIRST_CORE },
                }
        };
        // Afinidade suave: prefere uma thread que já rodou neste core (menos migração e cache quente);
        // se não há nenhuma, pega qualquer pronta (um core ocioso nunca deixa thread esperando).
        // ATENCAO: a thread ATUAL fica por ultimo (1..n exclui `cur`, que e so a ultima opcao). Antes o laco ia ate `n` e a
        // atual (que sempre "ja rodou neste core") ganhava a preferencia de afinidade: uma thread pronta que ultima rodou em
        // OUTRO core (ex.: a thread de audio ao deixar de ser rt) nunca era escolhida enquanto um processo que nao cede a CPU
        // (`rig spin`) ocupasse este core: fome de dezenas de segundos (docs/AUDIO.md §13).
        let next = (1..n)
            .map(|k| (cur + k) % n)
            .find(|&i| eligible(i) && self.threads[i].last_core == core)
            .or_else(|| (1..n).map(|k| (cur + k) % n).find(|&i| eligible(i)))
            .or_else(|| eligible(cur).then_some(cur))
            .unwrap_or_else(|| {
                self.threads.iter().position(|t| t.idle_core == Some(core)).expect("core sem idle")
            });

        if next != cur {
            self.leaving[core] = self.threads[cur].id;
        }
        let t = &mut self.threads[next];
        t.state = State::Running;
        t.last_core = core;
        self.current[core] = t.id;

        let table = match &t.space {
            Some(space) => space.root(),
            None => mmu::kernel_l1() as usize,
        };
        let frame = t.frame;
        if let Some(fp) = t.fp.as_deref() {
            unsafe { fp_restore(fp) }; // processo de usuario: devolve os v0-v31 dele
        }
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
        let leaving = self.leaving;
        let mut i = 0;
        while i < self.threads.len() {
            let t = &self.threads[i];
            if matches!(t.state, State::Dead { .. }) && !running.contains(&t.id) && !leaving.contains(&t.id) {
                let t = self.threads.remove(i);
                if let State::Dead { code } = t.state {
                    if self.exited.len() >= 64 {
                        self.exited.remove(0);
                    }
                    self.exited.push((t.id, code));
                }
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
        if s.threads[cur].kill_pending {
            s.threads[cur].state = State::Dead { code: -9 };
            crate::gfx::owner_gone(s.threads[cur].id);
            crate::drivers::usb_audio::owner_gone(s.threads[cur].group);
        }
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

/// Liga/desliga a marca de tempo real da thread atual (syscall `rt`). Retorna 0 em x0 e troca de
/// thread na hora: se a reserva passou a valer, esta thread migra para um core reservado.
/// `mode`: 0 desliga; 1 rt; 2 + N = rt FIXADA no core N (so o core de audio).
pub fn set_rt(frame: *mut TrapFrame, mode: u64) -> *mut TrapFrame {
    let core = arch::core_id();
    SCHED.lock(|s| {
        let cur = s.current_index(core);
        s.threads[cur].rt = mode != 0;
        s.threads[cur].pin = if mode >= 2 { Some((mode - 2) as usize) } else { None };
        unsafe { (*frame).x[0] = 0 };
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
            // Encerra o processo inteiro: as outras threads do grupo morrem junto.
            let (me, group) = (s.threads[cur].id, s.threads[cur].group);
            kill_group_locked(s, group, Some(me));
            s.threads[cur].state = State::Dead { code };
            crate::gfx::owner_gone(group);
            crate::drivers::usb_audio::owner_gone(group);
            crate::console::owner_gone(group);
        }
        s.switch(core, frame)
    })
}

/// Marca como mortas (ou prestes a morrer, se estão rodando em outro core) todas as threads do grupo,
/// menos `except`.
fn kill_group_locked(s: &mut Scheduler, group: u64, except: Option<u64>) {
    let running = s.current;
    for t in s.threads.iter_mut() {
        if t.group != group || Some(t.id) == except || matches!(t.state, State::Dead { .. }) {
            continue;
        }
        if running.contains(&t.id) {
            t.kill_pending = true; // morre no próximo tick do core onde está
        } else {
            t.state = State::Dead { code: -9 };
        }
    }
}

/// Termina SÓ a thread atual (as outras do processo continuam). Se for a principal (a que criou o
/// processo), é o fim do processo todo.
pub fn thread_exit(frame: *mut TrapFrame) -> *mut TrapFrame {
    let core = arch::core_id();
    let leader = SCHED.lock(|s| {
        let cur = s.current_index(core);
        s.threads[cur].id == s.threads[cur].group
    });
    if leader {
        return exit_current(frame, 0);
    }
    SCHED.lock(|s| {
        let cur = s.current_index(core);
        if s.threads[cur].idle_core.is_none() {
            s.threads[cur].state = State::Dead { code: 0 };
        }
        s.switch(core, frame)
    })
}

/// Máximo de threads vivas por processo (cada uma tem 16 KiB de pilha de kernel).
const MAX_PROC_THREADS: usize = 8;

/// Cria uma thread NO MESMO processo (mesmo espaço de endereçamento) que executa `entry(arg)` em
/// modo usuário com a pilha que termina em `sp` (memória do próprio programa). Retorna o id dela.
/// `entry` nunca deve retornar: termina com a syscall `thread_exit`.
pub fn spawn_thread(entry: usize, arg: usize, sp: usize) -> Option<u64> {
    let core = arch::core_id();
    let (name, space, group) = SCHED.lock(|s| {
        let t = &s.threads[s.current_index(core)];
        (t.name.clone(), t.space.clone(), t.group)
    });
    let space = space?; // só processos de usuário
    let alive = SCHED.lock(|s| s.threads.iter().filter(|t| t.group == group && !matches!(t.state, State::Dead { .. })).count());
    let sp = sp & !15;
    if alive >= MAX_PROC_THREADS
        || !(USER_START..USER_END).contains(&entry)
        || space.translate(entry).is_none()
        || sp < USER_START + 16
        || !space.check_range(sp - 16, 16, true)
    {
        return None;
    }
    let (kstack, f) = new_kstack()?;
    unsafe {
        (*f).elr = entry as u64;
        (*f).spsr = SPSR_EL0T;
        (*f).sp_el0 = sp as u64;
        (*f).x[0] = arg as u64;
    }
    Some(add_thread(&name, f, kstack, Some(space), Some(group)))
}

/// Id do processo (da thread principal) a que a thread atual pertence.
pub fn current_group() -> u64 {
    let core = arch::core_id();
    SCHED.lock(|s| s.threads[s.current_index(core)].group)
}

/// Situação de um processo (para a syscall `wait`).
pub fn wait_status(id: u64) -> WaitStatus {
    SCHED.lock(|s| {
        if let Some(t) = s.threads.iter().find(|t| t.id == id) {
            return match t.state {
                State::Dead { code } => WaitStatus::Exited(code),
                _ => WaitStatus::Running,
            };
        }
        match s.exited.iter().rev().find(|(i, _)| *i == id) {
            Some(&(_, code)) => WaitStatus::Exited(code),
            None => WaitStatus::Unknown,
        }
    })
}

/// Mata um processo de usuário (threads de kernel e idle são protegidas).
pub fn kill(id: u64) -> bool {
    SCHED.lock(|s| {
        let Some(t) = s.threads.iter().find(|t| t.id == id) else { return false };
        if t.space.is_none() || matches!(t.state, State::Dead { .. }) {
            return false;
        }
        let group = t.group;
        let running = s.current;
        let leader_idle = !running.contains(&group);
        kill_group_locked(s, group, None);
        if leader_idle {
            crate::gfx::owner_gone(group); // a principal não estava rodando: já morreu aqui
            crate::drivers::usb_audio::owner_gone(group);
        }
        true
    })
}

/// Tabela de processos em texto, para o comando `ps`.
pub fn ps_text() -> String {
    SCHED.lock(|s| {
        let mut out = String::from("  PID NOME      ESTADO     CORE   CPU(s)  MEM(KiB)\n");
        for t in &s.threads {
            if t.idle_core.is_some() {
                continue;
            }
            let state = match t.state {
                State::Ready => "pronto",
                State::Running => "rodando",
                State::Sleeping { .. } => "dormindo",
                State::Dead { .. } => "morto",
            };
            let kind = if t.space.is_some() { "" } else { " [k]" };
            let mem = t.space.as_ref().map_or(0, |a| a.pages() * PAGE_SIZE / 1024);
            out.push_str(&format!(
                "{:>5} {:<9} {:<10} {:>4} {:>8}.{:02} {:>9}{}\n",
                t.id,
                t.name,
                state,
                t.last_core,
                t.cpu_ticks / timer::TICK_HZ,
                t.cpu_ticks % timer::TICK_HZ,
                mem,
                kind
            ));
        }
        out
    })
}

/// Executa `f` com o espaço de endereçamento da thread atual (se for de usuário).
pub fn with_current_space<R>(f: impl FnOnce(Option<&AddressSpace>) -> R) -> R {
    let core = arch::core_id();
    SCHED.lock(|s| {
        let cur = s.current_index(core);
        f(s.threads[cur].space.as_deref())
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

/// Cede a vez (para threads de kernel que ficam em laço): o escalonador escolhe outra se houver.
pub fn kyield() {
    unsafe { core::arch::asm!("svc #0", inout("x0") 0u64 => _, in("x8") crate::syscall::SYS_YIELD) };
}

/// Liga/desliga a marca "tempo real" desta thread de kernel (cores 2 e 3 reservados; veja `set_rt`).
/// Fixa esta thread de kernel no core de audio exclusivo (rt + pin), ou a solta (`false`).
pub fn kpin_audio(on: bool) {
    let mode: u64 = if on { 2 + AUDIO_CORE as u64 } else { 0 };
    unsafe { core::arch::asm!("svc #0", inout("x0") mode => _, in("x8") crate::syscall::SYS_RT) };
    if on {
        // CORRECAO (achado do #0276, docs/PLANO_MEDIDA_BLOQUEIO.md): ao voltar do `svc` a thread de audio JA roda no core 3, na pilha dela. A thread que
        // estava la antes (p.ex. o rig, que cai no core 3 se chamou `rt(true)` antes do modo de baixa latencia) ficou marcada em `leaving[3]`, que so e
        // limpa no proximo `switch` DESTE core; mas logo depois a thread de audio desliga o tick do core 3 (`tick_off`) e ele nunca mais escalona:
        // a marca ficava para sempre e nenhum outro core pegava a thread (parada em `Ready`). Libera a marca aqui, onde a pilha antiga ja nao e usada.
        libera_leaving_deste_core();
    }
}

/// Fixa esta thread de kernel no core `core` (rt + pin), para os microbenchmarks isolados (`drivers::wfe_iso`); mesma correcao do `kpin_audio`.
pub fn kpin_core(core: usize) {
    let mode: u64 = 2 + core as u64;
    unsafe { core::arch::asm!("svc #0", inout("x0") mode => _, in("x8") crate::syscall::SYS_RT) };
    libera_leaving_deste_core();
}

/// Limpa a marca "largada" do core atual. So pode ser chamada por uma thread que ja esta rodando neste core (portanto na pilha dela): a pilha da
/// thread que saiu daqui nao esta mais em uso e outro core pode retoma-la.
fn libera_leaving_deste_core() {
    let core = arch::core_id();
    SCHED.lock(|s| s.leaving[core] = u64::MAX);
}

pub fn krt(on: bool) {
    unsafe { core::arch::asm!("svc #0", inout("x0") on as u64 => _, in("x8") crate::syscall::SYS_RT) };
}

pub fn ksleep(ms: u64) {
    unsafe { core::arch::asm!("svc #0", inout("x0") ms => _, in("x8") crate::syscall::SYS_SLEEP) };
}

pub fn exit_kernel_thread(code: i64) -> ! {
    unsafe { core::arch::asm!("svc #0", in("x0") code, in("x8") crate::syscall::SYS_EXIT) };
    unreachable!()
}
