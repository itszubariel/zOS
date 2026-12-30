pub mod builtin;
pub mod elf;
pub mod gui;
pub mod syscall;
pub mod vm;

use crate::arch::{gdt, idt::Frame};
use crate::drivers::pit;
use crate::fs;
use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::arch::{asm, global_asm};
use core::cell::RefCell;
use vm::Space;

global_asm!(
    r#"
.global ctx_switch
ctx_switch:
    push rbp
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov [rdi], rsp
    mov rsp, rsi
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    pop rbp
    ret
.global user_tramp
user_tramp:
    iretq
.global fork_tramp
fork_tramp:
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdi
    pop rsi
    pop rbp
    pop rbx
    pop rdx
    pop rcx
    pop rax
    add rsp, 16
    iretq
"#
);

unsafe extern "C" {
    fn ctx_switch(save: *mut usize, load: usize);
    fn user_tramp();
    fn fork_tramp();
}

const KSTACK: usize = 32 * 1024;
const BRK_MAX: usize = 16 * 1024 * 1024;
const OUT_LIMIT: usize = 64 * 1024;
const PIPE_CAP: usize = 64 * 1024;
const MAX_FDS: usize = 64;

pub const SIGINT: u8 = 2;
pub const SIGKILL: u8 = 9;
pub const SIGUSR1: u8 = 10;
pub const SIGSEGV: u8 = 11;
pub const SIGUSR2: u8 = 12;
pub const SIGPIPE: u8 = 13;
pub const SIGTERM: u8 = 15;
pub const SIGCHLD: u8 = 17;

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Ready,
    Running,
    Sleeping(u64),
    WaitInput,
    Poll,
    Exited(i32),
}

pub struct Console {
    pub out: Vec<u8>,
    pub input: VecDeque<u8>,
    pub eof: bool,
}

pub type ConsoleRef = Rc<RefCell<Console>>;

pub fn new_console() -> ConsoleRef {
    Rc::new(RefCell::new(Console { out: Vec::new(), input: VecDeque::new(), eof: false }))
}

pub struct Pipe {
    pub buf: VecDeque<u8>,
    pub readers: u32,
    pub writers: u32,
}

pub struct PipeEnd {
    pub pipe: Rc<RefCell<Pipe>>,
    pub write: bool,
}

impl PipeEnd {
    fn new(pipe: &Rc<RefCell<Pipe>>, write: bool) -> PipeEnd {
        {
            let mut p = pipe.borrow_mut();
            if write {
                p.writers += 1;
            } else {
                p.readers += 1;
            }
        }
        PipeEnd { pipe: pipe.clone(), write }
    }
}

impl Clone for PipeEnd {
    fn clone(&self) -> PipeEnd {
        PipeEnd::new(&self.pipe, self.write)
    }
}

impl Drop for PipeEnd {
    fn drop(&mut self) {
        let mut p = self.pipe.borrow_mut();
        if self.write {
            p.writers -= 1;
        } else {
            p.readers -= 1;
        }
    }
}

pub fn pipe() -> (Fd, Fd) {
    let p = Rc::new(RefCell::new(Pipe { buf: VecDeque::new(), readers: 0, writers: 0 }));
    (Fd::Pipe(PipeEnd::new(&p, false)), Fd::Pipe(PipeEnd::new(&p, true)))
}

pub struct OpenFile {
    pub data: Vec<u8>,
    pub pos: usize,
    pub path: Option<String>,
    pub append: bool,
}

impl OpenFile {
    pub fn flush(&mut self) -> Result<(), &'static str> {
        match self.path.take() {
            Some(path) => {
                if self.append {
                    fs::fs().append(&path, &self.data)
                } else {
                    fs::fs().write(&path, &self.data)
                }
            }
            None => Ok(()),
        }
    }
}

impl Drop for OpenFile {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

#[derive(Clone)]
pub enum Fd {
    Stdin,
    Stdout,
    Stderr,
    File(Rc<RefCell<OpenFile>>),
    Pipe(PipeEnd),
}

pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub cwd: String,
    space: Option<Space>,
    kstack: Option<Vec<u8>>,
    ksp: usize,
    pub state: State,
    pub brk: usize,
    brk_start: usize,
    pub console: ConsoleRef,
    pub fds: Vec<Option<Fd>>,
    pub started: u64,
    pub ended: u64,
    pub slices: u64,
    pub pending: u32,
    pub handlers: [u64; 32],
    pub restorer: u64,
    pub in_handler: u32,
    pub reaped: bool,
    pub gui: Option<gui::GuiRef>,
    pub kill_at: Option<u64>,
}

static mut PROCS: Vec<Box<Process>> = Vec::new();
static mut CURRENT: u32 = 0;
static mut MAIN_KSP: usize = 0;
static mut NEXT_PID: u32 = 1;

fn procs() -> &'static mut Vec<Box<Process>> {
    unsafe { &mut *(&raw mut PROCS) }
}

pub fn init() {
    let p = crate::arch::enable_protections();
    crate::arch::dbg(&alloc::format!("protections: nx={} smep={} smap={}\n", p.nx, p.smep, p.smap));
    vm::init();
}

pub fn current() -> Option<&'static mut Process> {
    let pid = unsafe { CURRENT };
    if pid == 0 {
        return None;
    }
    get(pid)
}

pub fn get(pid: u32) -> Option<&'static mut Process> {
    procs().iter_mut().find(|p| p.pid == pid).map(|p| &mut **p)
}

pub struct Launch {
    pub console: Option<ConsoleRef>,
    pub stdin: Option<Fd>,
    pub stdout: Option<Fd>,
    pub ppid: u32,
    pub gui: Option<gui::GuiRef>,
}

impl Launch {
    pub fn plain() -> Launch {
        Launch { console: None, stdin: None, stdout: None, ppid: 0, gui: None }
    }
}

struct Built {
    space: Space,
    entry: usize,
    sp: usize,
    brk: usize,
}

fn build(full: &str, args: &[String], first_arg: Option<&str>) -> Result<Built, String> {
    let data = match fs::fs().read(full) {
        Some(d) => d.clone(),
        None => return Err(alloc::format!("{}: no such file", full)),
    };
    let mut space = Space::new().ok_or("out of memory")?;
    let img = elf::load(&mut space, &data).map_err(|e| alloc::format!("{}: {}", full, e))?;
    let stack_low = vm::USER_TOP - elf::STACK_SIZE;
    let mut a = stack_low;
    while a < vm::USER_TOP {
        if !space.map(a, true) {
            return Err("out of memory".to_string());
        }
        a += vm::PAGE;
    }
    let mut argv: Vec<String> = Vec::new();
    argv.push(first_arg.map(|s| s.to_string()).unwrap_or_else(|| fs::basename(full).to_string()));
    argv.extend(args.iter().cloned());
    let mut sp = vm::USER_TOP - 64;
    let mut ptrs: Vec<u64> = Vec::new();
    for s in &argv {
        sp -= s.len() + 1;
        let mut b = s.as_bytes().to_vec();
        b.push(0);
        space.copy_out(sp, &b);
        ptrs.push(sp as u64);
    }
    sp &= !15;
    let mut table: Vec<u8> = Vec::new();
    table.extend_from_slice(&(argv.len() as u64).to_le_bytes());
    for p in &ptrs {
        table.extend_from_slice(&p.to_le_bytes());
    }
    table.extend_from_slice(&0u64.to_le_bytes());
    sp -= table.len();
    sp &= !15;
    space.copy_out(sp, &table);
    Ok(Built { space, entry: img.entry, sp, brk: img.brk })
}

fn new_kstack() -> (Vec<u8>, usize) {
    let mut kstack = alloc::vec![0u8; KSTACK];
    let top = (kstack.as_mut_ptr() as usize + KSTACK) & !15;
    (kstack, top)
}

fn std_fds(l: &Launch) -> Vec<Option<Fd>> {
    alloc::vec![
        Some(l.stdin.clone().unwrap_or(Fd::Stdin)),
        Some(l.stdout.clone().unwrap_or(Fd::Stdout)),
        Some(Fd::Stderr),
    ]
}

pub fn spawn(path: &str, args: &[String], cwd: &str) -> Result<u32, String> {
    spawn_with(path, args, cwd, Launch::plain())
}

pub fn spawn_with(path: &str, args: &[String], cwd: &str, l: Launch) -> Result<u32, String> {
    let full = fs::resolve(cwd, path);
    let b = build(&full, args, None).map_err(|e| e.replace(&full, path))?;
    let (kstack, top) = new_kstack();
    let frame = top - 5 * 8;
    let console = l.console.clone().unwrap_or_else(new_console);
    unsafe {
        let f = frame as *mut u64;
        *f = b.entry as u64;
        *f.add(1) = gdt::USER_CS as u64;
        *f.add(2) = 0x202;
        *f.add(3) = b.sp as u64;
        *f.add(4) = gdt::USER_SS as u64;
        let ret = frame - 8;
        *(ret as *mut u64) = user_tramp as usize as u64;
        for i in 1..=6 {
            *((ret - i * 8) as *mut u64) = 0;
        }
        let ksp = ret - 6 * 8;
        let pid = NEXT_PID;
        NEXT_PID += 1;
        procs().push(Box::new(Process {
            pid,
            ppid: l.ppid,
            name: fs::basename(&full).to_string(),
            cwd: cwd.to_string(),
            space: Some(b.space),
            kstack: Some(kstack),
            ksp,
            state: State::Ready,
            brk: b.brk,
            brk_start: b.brk,
            console,
            fds: std_fds(&l),
            started: pit::ms(),
            ended: 0,
            slices: 0,
            pending: 0,
            handlers: [0; 32],
            restorer: 0,
            in_handler: 0,
            reaped: false,
            gui: l.gui.clone(),
            kill_at: None,
        }));
        Ok(pid)
    }
}

const MAX_PROCS: usize = 64;

pub fn fork_current(f: &Frame) -> i64 {
    let Some(parent) = current() else { return -1 };
    if procs().iter().filter(|p| !matches!(p.state, State::Exited(_))).count() >= MAX_PROCS {
        return -1;
    }
    let Some(space) = parent.space.as_mut().and_then(|s| s.fork()) else { return -1 };
    let (mut kstack, top) = new_kstack();
    let _ = &mut kstack;
    let size = core::mem::size_of::<Frame>();
    let fp = top - size;
    unsafe {
        core::ptr::copy_nonoverlapping(f as *const Frame as *const u8, fp as *mut u8, size);
        (*(fp as *mut Frame)).rax = 0;
        let ret = fp - 8;
        *(ret as *mut u64) = fork_tramp as usize as u64;
        for i in 1..=6 {
            *((ret - i * 8) as *mut u64) = 0;
        }
        let ksp = ret - 6 * 8;
        let pid = NEXT_PID;
        NEXT_PID += 1;
        let child = Box::new(Process {
            pid,
            ppid: parent.pid,
            name: parent.name.clone(),
            cwd: parent.cwd.clone(),
            space: Some(space),
            kstack: Some(kstack),
            ksp,
            state: State::Ready,
            brk: parent.brk,
            brk_start: parent.brk_start,
            console: parent.console.clone(),
            fds: parent.fds.clone(),
            started: pit::ms(),
            ended: 0,
            slices: 0,
            pending: 0,
            handlers: parent.handlers,
            restorer: parent.restorer,
            in_handler: 0,
            reaped: false,
            gui: None,
            kill_at: None,
        });
        procs().push(child);
        pid as i64
    }
}

pub fn exec_current(f: &mut Frame, path: &str, args: &[String]) -> Result<(), String> {
    let p = current().ok_or("no process")?;
    let full = fs::resolve(&p.cwd, path);
    let b = build(&full, args, None).map_err(|e| e.replace(&full, path))?;
    let cr3 = b.space.pml4;
    p.name = fs::basename(&full).to_string();
    p.brk = b.brk;
    p.brk_start = b.brk;
    p.handlers = [0; 32];
    p.restorer = 0;
    p.in_handler = 0;
    p.pending = 0;
    vm::load_cr3(cr3);
    p.space = Some(b.space);
    f.rip = b.entry as u64;
    f.rsp = b.sp as u64;
    f.rflags = 0x202;
    f.cs = gdt::USER_CS as u64;
    f.ss = gdt::USER_SS as u64;
    f.rdi = 0;
    f.rsi = 0;
    f.rdx = 0;
    f.rcx = 0;
    f.rbx = 0;
    f.rbp = 0;
    f.r8 = 0;
    f.r9 = 0;
    f.r10 = 0;
    f.r11 = 0;
    f.r12 = 0;
    f.r13 = 0;
    f.r14 = 0;
    f.r15 = 0;
    Ok(())
}

fn interrupts_on() -> bool {
    let f: u64;
    unsafe { asm!("pushfq", "pop {}", out(reg) f) };
    f & 0x200 != 0
}

fn run(pid: u32) {
    let Some(p) = get(pid) else { return };
    let cr3 = p.space.as_ref().map(|s| s.pml4).unwrap_or(0);
    if cr3 == 0 {
        return;
    }
    let top = (p.kstack.as_ref().unwrap().as_ptr() as usize + KSTACK) & !15;
    let on = interrupts_on();
    crate::arch::cli();
    gdt::set_rsp0(top as u64);
    p.state = State::Running;
    p.slices += 1;
    unsafe {
        CURRENT = pid;
        vm::load_cr3(cr3);
        ctx_switch(&raw mut MAIN_KSP, p.ksp);
        vm::load_cr3(vm::kernel_cr3());
        CURRENT = 0;
    }
    if on {
        unsafe { asm!("sti") };
    }
}

fn back_to_main() {
    let p = current().expect("no current process");
    unsafe { ctx_switch(&raw mut p.ksp, MAIN_KSP) };
}

pub fn yield_now() {
    if let Some(p) = current() {
        p.state = State::Ready;
    }
    back_to_main();
}

pub fn block(state: State) {
    if let Some(p) = current() {
        p.state = state;
    }
    back_to_main();
}

pub fn preempt() {
    if current().is_some() {
        yield_now();
    }
}

fn become_zombie(p: &mut Process, code: i32) {
    p.fds.clear();
    p.state = State::Exited(code);
    p.ended = pit::ms();
    let pid = p.pid;
    let ppid = p.ppid;
    p.gui = None;
    for q in procs().iter_mut() {
        if q.ppid == pid {
            q.ppid = 0;
        }
    }
    if ppid != 0 {
        if let Some(parent) = get(ppid) {
            if !matches!(parent.state, State::Exited(_)) {
                raise(parent, SIGCHLD);
            }
        }
    }
}

pub fn exit_current(code: i32) -> ! {
    if let Some(p) = current() {
        become_zombie(p, code);
    }
    back_to_main();
    loop {
        crate::arch::wait_for_interrupt();
    }
}

pub fn fault(f: &Frame) {
    let cr2: u64;
    unsafe { asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack)) };
    if let Some(p) = current() {
        let msg = if f.vec == 14 {
            let what = if f.err & 0x10 != 0 { "execute" } else if f.err & 2 != 0 { "write" } else { "read" };
            let why = if f.err & 1 != 0 { "protected" } else { "unmapped" };
            alloc::format!("segmentation fault: {} of {} address {:#x} at rip {:#x}\n", what, why, cr2, f.rip)
        } else {
            alloc::format!("fault: exception {} err {:#x} at rip {:#x}\n", f.vec, f.err, f.rip)
        };
        p.console.borrow_mut().out.extend_from_slice(msg.as_bytes());
    }
    exit_current(128 + SIGSEGV as i32);
}

fn cleanup(p: &mut Process) {
    p.space = None;
    p.kstack = None;
}

fn fatal_default(sig: u8) -> bool {
    !matches!(sig, SIGCHLD | 18 | 19 | 20 | 21 | 22 | 23 | 28)
}

fn raise(p: &mut Process, sig: u8) {
    if sig == 0 || sig >= 32 {
        return;
    }
    let h = p.handlers[sig as usize];
    if sig != SIGKILL && h == 1 {
        return;
    }
    if sig != SIGKILL && h == 0 && !fatal_default(sig) {
        return;
    }
    p.pending |= 1 << sig;
    match p.state {
        State::Sleeping(_) | State::WaitInput | State::Poll => p.state = State::Ready,
        _ => {}
    }
}

pub fn signal(pid: u32, sig: u8) -> bool {
    let cur = unsafe { CURRENT };
    let Some(p) = get(pid) else { return false };
    if let State::Exited(_) = p.state {
        return false;
    }
    if sig == 0 {
        return true;
    }
    if sig >= 32 {
        return false;
    }
    let default_fatal = p.handlers[sig as usize] == 0 && fatal_default(sig);
    if (sig == SIGKILL || default_fatal) && pid != cur {
        become_zombie(p, 128 + sig as i32);
        cleanup(p);
        return true;
    }
    raise(p, sig);
    true
}

pub fn kill(pid: u32) -> bool {
    signal(pid, SIGKILL)
}

pub fn interrupt(pid: u32) {
    let Some(c) = get(pid).map(|p| p.console.clone()) else { return };
    let group: Vec<u32> = procs().iter().filter(|p| Rc::ptr_eq(&p.console, &c) && !matches!(p.state, State::Exited(_))).map(|p| p.pid).collect();
    for g in group {
        signal(g, SIGINT);
    }
}

pub fn terminate_group(pid: u32) {
    let Some(c) = get(pid).map(|p| p.console.clone()) else { return };
    let group: Vec<u32> = procs().iter().filter(|p| Rc::ptr_eq(&p.console, &c) && !matches!(p.state, State::Exited(_))).map(|p| p.pid).collect();
    for g in group {
        signal(g, SIGTERM);
    }
}

pub fn has_signal() -> bool {
    current().map(|p| p.pending & !p.in_handler != 0).unwrap_or(false)
}

pub fn deliver_signals(f: &mut Frame) {
    if f.cs & 3 != 3 {
        return;
    }
    loop {
        let Some(p) = current() else { return };
        let ready = p.pending & !p.in_handler;
        if ready == 0 {
            return;
        }
        let sig = ready.trailing_zeros() as u8;
        p.pending &= !(1 << sig);
        let h = p.handlers[sig as usize];
        if sig == SIGKILL || h == 0 {
            if fatal_default(sig) || sig == SIGKILL {
                exit_current(128 + sig as i32);
            }
            continue;
        }
        if h == 1 {
            continue;
        }
        let size = core::mem::size_of::<Frame>();
        let mut sp = (f.rsp as usize).wrapping_sub(128 + size + 8) & !15;
        sp = sp.wrapping_sub(8);
        let restorer = p.restorer;
        let bytes: Vec<u8> = unsafe { core::slice::from_raw_parts(f as *const Frame as *const u8, size).to_vec() };
        let mut stack: Vec<u8> = Vec::new();
        stack.extend_from_slice(&restorer.to_le_bytes());
        stack.extend_from_slice(&bytes);
        let ok = restorer != 0 && p.space.as_mut().map(|s| s.copy_out(sp, &stack)).unwrap_or(false);
        if !ok {
            exit_current(128 + SIGSEGV as i32);
        }
        p.in_handler |= 1 << sig;
        f.rsp = sp as u64;
        f.rip = h;
        f.rdi = sig as u64;
        return;
    }
}

pub fn sigreturn(f: &mut Frame) -> i64 {
    let Some(p) = current() else { return -1 };
    let size = core::mem::size_of::<Frame>();
    let Some(bytes) = p.space.as_mut().and_then(|s| s.copy_in(f.rsp as usize, size)) else {
        exit_current(128 + SIGSEGV as i32);
    };
    unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), f as *mut Frame as *mut u8, size) };
    f.cs = gdt::USER_CS as u64;
    f.ss = gdt::USER_SS as u64;
    f.rflags = (f.rflags & 0xDD5) | 0x202;
    if f.rip < vm::USER_BASE as u64 || f.rip >= vm::USER_TOP as u64 || f.rsp < vm::USER_BASE as u64 || f.rsp >= vm::USER_TOP as u64 {
        exit_current(128 + SIGSEGV as i32);
    }
    p.in_handler = 0;
    f.rax as i64
}

pub fn schedule() {
    if procs().is_empty() {
        return;
    }
    let now = pit::ms();
    let pids: Vec<u32> = procs().iter().map(|p| p.pid).collect();
    for pid in pids {
        let Some(p) = get(pid) else { continue };
        if let Some(t) = p.kill_at {
            if now >= t && !matches!(p.state, State::Exited(_)) {
                p.kill_at = None;
                signal(pid, SIGKILL);
                continue;
            }
        }
        let Some(p) = get(pid) else { continue };
        match p.state {
            State::Sleeping(t) if now >= t => p.state = State::Ready,
            State::WaitInput => {
                let c = p.console.borrow();
                if !c.input.is_empty() || c.eof {
                    drop(c);
                    p.state = State::Ready;
                }
            }
            State::Poll => p.state = State::Ready,
            _ => {}
        }
        if p.state == State::Ready {
            run(pid);
        }
        if let Some(p) = get(pid) {
            if let State::Exited(_) = p.state {
                if p.space.is_some() {
                    cleanup(p);
                }
            }
        }
    }
    let alive: Vec<u32> = procs().iter().map(|p| p.pid).collect();
    procs().retain(|p| {
        let gone = matches!(p.state, State::Exited(_))
            && p.console.borrow().out.is_empty()
            && now.saturating_sub(p.ended) > 5000
            && (p.reaped || p.ppid == 0 || !alive.contains(&p.ppid));
        !gone
    });
}

pub fn take_output(pid: u32) -> Vec<u8> {
    match get(pid) {
        Some(p) => core::mem::take(&mut p.console.borrow_mut().out),
        None => Vec::new(),
    }
}

pub fn send_input(pid: u32, data: &[u8]) {
    if let Some(p) = get(pid) {
        p.console.borrow_mut().input.extend(data.iter().copied());
    }
}

pub fn close_input(pid: u32) {
    if let Some(p) = get(pid) {
        p.console.borrow_mut().eof = true;
    }
}

pub fn exit_code(pid: u32) -> Option<Option<i32>> {
    let p = get(pid)?;
    Some(match p.state {
        State::Exited(c) => Some(c),
        _ => None,
    })
}

pub fn gui_of(pid: u32) -> Option<gui::GuiRef> {
    get(pid).and_then(|p| p.gui.clone())
}

pub fn kill_later(pid: u32, ms: u64) {
    if let Some(p) = get(pid) {
        p.kill_at = Some(pit::ms() + ms);
    }
}

pub struct Info {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub state: &'static str,
    pub pages: usize,
    pub slices: u64,
    pub age_ms: u64,
}

pub fn list() -> Vec<Info> {
    let now = pit::ms();
    procs()
        .iter()
        .map(|p| Info {
            pid: p.pid,
            ppid: p.ppid,
            name: p.name.clone(),
            state: match p.state {
                State::Ready => "ready",
                State::Running => "running",
                State::Sleeping(_) => "sleeping",
                State::WaitInput => "input",
                State::Poll => "waiting",
                State::Exited(_) => "exited",
            },
            pages: p.space.as_ref().map(|s| s.pages()).unwrap_or(0) + KSTACK / vm::PAGE,
            slices: p.slices,
            age_ms: now.saturating_sub(p.started),
        })
        .collect()
}

pub fn output_pending() -> bool {
    current().map(|p| p.console.borrow().out.len() > OUT_LIMIT).unwrap_or(false)
}

pub fn pipe_capacity() -> usize {
    PIPE_CAP
}

pub fn max_fds() -> usize {
    MAX_FDS
}

pub fn grow_brk(p: &mut Process, to: usize) -> bool {
    if to < p.brk_start || to - p.brk_start > BRK_MAX || to >= vm::USER_TOP - elf::STACK_SIZE - vm::PAGE {
        return false;
    }
    let Some(space) = p.space.as_mut() else { return false };
    let mut a = (p.brk + vm::PAGE - 1) & !(vm::PAGE - 1);
    while a < to {
        if !space.map(a, true) {
            return false;
        }
        a += vm::PAGE;
    }
    p.brk = to;
    true
}

pub fn space_of(p: &mut Process) -> Option<&mut Space> {
    p.space.as_mut()
}

pub fn child_state(parent: u32, want: i64) -> (bool, Option<(u32, i32)>) {
    let mut any = false;
    for q in procs().iter_mut() {
        if q.ppid != parent || q.reaped {
            continue;
        }
        if want > 0 && q.pid as i64 != want {
            continue;
        }
        any = true;
        if let State::Exited(c) = q.state {
            q.reaped = true;
            return (true, Some((q.pid, c)));
        }
    }
    (any, None)
}
