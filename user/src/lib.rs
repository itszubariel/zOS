#![no_std]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::arch::{asm, global_asm};
use core::fmt;

pub const EXIT: u64 = 0;
pub const WRITE: u64 = 1;
pub const READ: u64 = 2;
pub const YIELD: u64 = 3;
pub const SLEEP: u64 = 4;
pub const GETPID: u64 = 5;
pub const BRK: u64 = 6;
pub const UPTIME: u64 = 7;
pub const OPEN: u64 = 8;
pub const CLOSE: u64 = 9;
pub const READDIR: u64 = 10;
pub const STAT: u64 = 11;
pub const MKDIR: u64 = 12;
pub const UNLINK: u64 = 13;
pub const GETCWD: u64 = 14;
pub const PIPE: u64 = 15;
pub const DUP2: u64 = 16;
pub const FORK: u64 = 17;
pub const EXEC: u64 = 18;
pub const WAIT: u64 = 19;
pub const KILL: u64 = 20;
pub const SIGACTION: u64 = 21;
pub const SIGRETURN: u64 = 22;
pub const GUI_INFO: u64 = 23;
pub const GUI_PRESENT: u64 = 24;
pub const GUI_EVENT: u64 = 25;
pub const GUI_TITLE: u64 = 26;
pub const GUI_TEXTW: u64 = 27;
pub const GETPPID: u64 = 28;
pub const CHDIR: u64 = 29;

pub const SIGINT: i32 = 2;
pub const SIGKILL: i32 = 9;
pub const SIGUSR1: i32 = 10;
pub const SIGUSR2: i32 = 12;
pub const SIGPIPE: i32 = 13;
pub const SIGTERM: i32 = 15;
pub const SIGCHLD: i32 = 17;

pub mod gui;

#[inline]
pub fn syscall(nr: u64, a: u64, b: u64, c: u64, d: u64) -> i64 {
    let r: i64;
    unsafe {
        asm!("int 0x80", inlateout("rax") nr as i64 => r, in("rdi") a, in("rsi") b, in("rdx") c, in("r10") d, options(nostack));
    }
    r
}

pub fn exit(code: i32) -> ! {
    syscall(EXIT, code as u64, 0, 0, 0);
    loop {}
}

pub fn write(fd: i32, data: &[u8]) -> i64 {
    syscall(WRITE, fd as u64, data.as_ptr() as u64, data.len() as u64, 0)
}

pub fn read(fd: i32, buf: &mut [u8]) -> i64 {
    syscall(READ, fd as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 0)
}

pub fn yield_now() {
    syscall(YIELD, 0, 0, 0, 0);
}

pub fn sleep_ms(ms: u64) {
    syscall(SLEEP, ms, 0, 0, 0);
}

pub fn getpid() -> u32 {
    syscall(GETPID, 0, 0, 0, 0) as u32
}

pub fn uptime_ms() -> u64 {
    syscall(UPTIME, 0, 0, 0, 0) as u64
}

pub fn open(path: &str, mode: u64) -> i64 {
    syscall(OPEN, path.as_ptr() as u64, path.len() as u64, mode, 0)
}

pub fn close(fd: i64) -> i64 {
    syscall(CLOSE, fd as u64, 0, 0, 0)
}

pub fn mkdir(path: &str) -> i64 {
    syscall(MKDIR, path.as_ptr() as u64, path.len() as u64, 0, 0)
}

pub fn unlink(path: &str) -> i64 {
    syscall(UNLINK, path.as_ptr() as u64, path.len() as u64, 0, 0)
}

pub struct Stat {
    pub size: usize,
    pub dir: bool,
}

pub fn stat(path: &str) -> Option<Stat> {
    let r = syscall(STAT, path.as_ptr() as u64, path.len() as u64, 0, 0);
    if r < 0 {
        None
    } else {
        Some(Stat { size: (r >> 1) as usize, dir: r & 1 != 0 })
    }
}

pub fn read_file(path: &str) -> Option<Vec<u8>> {
    let fd = open(path, 0);
    if fd < 0 {
        return None;
    }
    let mut out = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        let n = read(fd as i32, &mut buf);
        if n <= 0 {
            break;
        }
        out.extend_from_slice(&buf[..n as usize]);
    }
    close(fd);
    Some(out)
}

pub fn write_file(path: &str, data: &[u8], append: bool) -> bool {
    let fd = open(path, if append { 2 } else { 1 });
    if fd < 0 {
        return false;
    }
    write(fd as i32, data);
    close(fd) == 0
}

pub fn read_dir(path: &str) -> Option<Vec<String>> {
    let mut buf = alloc::vec![0u8; 16384];
    let n = syscall(READDIR, path.as_ptr() as u64, path.len() as u64, buf.as_mut_ptr() as u64, buf.len() as u64);
    if n < 0 {
        return None;
    }
    buf.truncate(n as usize);
    Some(String::from_utf8_lossy(&buf).lines().map(String::from).collect())
}

pub fn cwd() -> String {
    let mut buf = [0u8; 256];
    let n = syscall(GETCWD, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0);
    String::from_utf8_lossy(&buf[..n.max(0) as usize]).into_owned()
}

pub fn getppid() -> u32 {
    syscall(GETPPID, 0, 0, 0, 0) as u32
}

pub fn chdir(path: &str) -> bool {
    syscall(CHDIR, path.as_ptr() as u64, path.len() as u64, 0, 0) == 0
}

pub fn fork() -> i64 {
    syscall(FORK, 0, 0, 0, 0)
}

pub fn exec(path: &str, args: &[&str]) -> i64 {
    let table: Vec<[u64; 2]> = args.iter().map(|a| [a.as_ptr() as u64, a.len() as u64]).collect();
    syscall(EXEC, path.as_ptr() as u64, path.len() as u64, table.as_ptr() as u64, table.len() as u64)
}

pub fn wait(pid: i64) -> Option<(u32, i32)> {
    let mut status = [0u8; 4];
    loop {
        let r = syscall(WAIT, pid as u64, status.as_mut_ptr() as u64, 0, 0);
        if r == -4 {
            continue;
        }
        if r < 0 {
            return None;
        }
        return Some((r as u32, i32::from_le_bytes(status)));
    }
}

pub fn pipe() -> Option<(i32, i32)> {
    let mut fds = [0u8; 8];
    if syscall(PIPE, fds.as_mut_ptr() as u64, 0, 0, 0) < 0 {
        return None;
    }
    Some((i32::from_le_bytes(fds[..4].try_into().unwrap()), i32::from_le_bytes(fds[4..].try_into().unwrap())))
}

pub fn dup2(old: i32, new: i32) -> bool {
    syscall(DUP2, old as u64, new as u64, 0, 0) >= 0
}

pub fn kill(pid: u32, sig: i32) -> bool {
    syscall(KILL, pid as u64, sig as u64, 0, 0) == 0
}

pub fn on_signal(sig: i32, handler: extern "C" fn(i32)) -> bool {
    syscall(SIGACTION, sig as u64, handler as usize as u64, ulib_restorer as usize as u64, 0) == 0
}

pub fn ignore_signal(sig: i32) -> bool {
    syscall(SIGACTION, sig as u64, 1, ulib_restorer as usize as u64, 0) == 0
}

pub fn default_signal(sig: i32) -> bool {
    syscall(SIGACTION, sig as u64, 0, ulib_restorer as usize as u64, 0) == 0
}

unsafe extern "C" {
    fn ulib_restorer();
}

pub fn read_line() -> Option<String> {
    let mut line = Vec::new();
    let mut b = [0u8; 1];
    loop {
        let n = read(0, &mut b);
        if n <= 0 {
            if line.is_empty() {
                return None;
            }
            break;
        }
        if b[0] == b'\n' {
            break;
        }
        line.push(b[0]);
    }
    Some(String::from_utf8_lossy(&line).into_owned())
}

pub struct Out;

impl fmt::Write for Out {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write(1, s.as_bytes());
        Ok(())
    }
}

#[macro_export]
macro_rules! print {
    ($($a:tt)*) => {{ use core::fmt::Write; let _ = write!($crate::Out, $($a)*); }};
}

#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($a:tt)*) => {{ use core::fmt::Write; let _ = writeln!($crate::Out, $($a)*); }};
}

struct Bump;

static mut HEAP_END: usize = 0;
static mut HEAP_NEXT: usize = 0;

unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        unsafe {
            if HEAP_END == 0 {
                let b = syscall(BRK, 0, 0, 0, 0) as usize;
                HEAP_NEXT = b;
                HEAP_END = b;
            }
            let start = (HEAP_NEXT + l.align() - 1) & !(l.align() - 1);
            let end = start + l.size();
            if end > HEAP_END {
                let want = (end + 0xfff) & !0xfff;
                let got = syscall(BRK, want as u64, 0, 0, 0) as usize;
                if got < want {
                    return core::ptr::null_mut();
                }
                HEAP_END = got;
            }
            HEAP_NEXT = end;
            start as *mut u8
        }
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}

#[global_allocator]
static ALLOC: Bump = Bump;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("panic: {}", info);
    exit(101)
}

global_asm!(
    r#"
.section .text.ulib_restorer,"ax"
.global ulib_restorer
ulib_restorer:
    mov eax, 22
    int 0x80
.section .text._start,"ax"
.global _start
_start:
    mov rdi, [rsp]
    lea rsi, [rsp + 8]
    and rsp, -16
    call ulib_start
"#
);

unsafe extern "Rust" {
    fn main(args: &[&str]) -> i32;
}

#[unsafe(no_mangle)]
extern "C" fn ulib_start(argc: usize, argv: *const *const u8) -> ! {
    let mut args: Vec<&str> = Vec::new();
    for i in 0..argc {
        unsafe {
            let p = *argv.add(i);
            let mut n = 0;
            while *p.add(n) != 0 {
                n += 1;
            }
            args.push(core::str::from_utf8_unchecked(core::slice::from_raw_parts(p, n)));
        }
    }
    let code = unsafe { main(&args) };
    exit(code)
}
