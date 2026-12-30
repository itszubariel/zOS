use super::{gui, grow_brk, space_of, Fd, OpenFile, PipeEnd, State};
use crate::arch::idt::Frame;
use crate::drivers::pit;
use crate::fs;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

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

const ERR: i64 = -1;
const EINTR: i64 = -4;
const MAX_IO: usize = 1 << 20;

fn user_str(ptr: u64, len: u64) -> Option<String> {
    if len > 4096 {
        return None;
    }
    let p = super::current()?;
    let b = space_of(p)?.copy_in(ptr as usize, len as usize)?;
    String::from_utf8(b).ok()
}

fn path_arg(ptr: u64, len: u64) -> Option<String> {
    let s = user_str(ptr, len)?;
    let cwd = super::current()?.cwd.clone();
    Some(fs::resolve(&cwd, &s))
}

fn put(ptr: u64, data: &[u8]) -> bool {
    super::current().and_then(|p| space_of(p).map(|s| s.copy_out(ptr as usize, data))).unwrap_or(false)
}

pub fn handle(f: &mut Frame) {
    let (a, b, c, d) = (f.rdi, f.rsi, f.rdx, f.r10);
    let r: i64 = match f.rax {
        EXIT => super::exit_current(a as i32),
        WRITE => write(a, b, c),
        READ => read(a, b, c),
        YIELD => {
            super::yield_now();
            0
        }
        SLEEP => {
            super::block(State::Sleeping(pit::ms() + a));
            0
        }
        GETPID => super::current().map(|p| p.pid as i64).unwrap_or(0),
        GETPPID => super::current().map(|p| p.ppid as i64).unwrap_or(0),
        BRK => match super::current() {
            Some(p) => {
                if a != 0 {
                    grow_brk(p, a as usize);
                }
                p.brk as i64
            }
            None => ERR,
        },
        UPTIME => pit::ms() as i64,
        OPEN => open(a, b, c),
        CLOSE => close(a),
        READDIR => readdir(a, b, c, d),
        STAT => stat(a, b),
        MKDIR => match path_arg(a, b) {
            Some(p) => fs::fs().mkdir(&p).map(|_| 0).unwrap_or(ERR),
            None => ERR,
        },
        UNLINK => match path_arg(a, b) {
            Some(p) => fs::fs().remove(&p).map(|_| 0).unwrap_or(ERR),
            None => ERR,
        },
        GETCWD => getcwd(a, b),
        CHDIR => chdir(a, b),
        PIPE => pipe(a),
        DUP2 => dup2(a, b),
        FORK => super::fork_current(f),
        EXEC => exec(f, a, b, c, d),
        WAIT => wait(a as i64, b),
        KILL => {
            if super::signal(a as u32, b as u8) { 0 } else { ERR }
        }
        SIGACTION => sigaction(a, b, c),
        SIGRETURN => super::sigreturn(f),
        GUI_INFO => gui_info(a),
        GUI_PRESENT => gui_present(a, b),
        GUI_EVENT => gui_event(a),
        GUI_TITLE => gui_title(a, b),
        GUI_TEXTW => gui_textw(a, b, c, d),
        _ => ERR,
    };
    f.rax = r as u64;
    super::deliver_signals(f);
}

fn fd_of(fd: u64) -> Option<Fd> {
    let p = super::current()?;
    p.fds.get(fd as usize).and_then(|x| x.clone())
}

fn write(fd: u64, ptr: u64, len: u64) -> i64 {
    let len = (len as usize).min(MAX_IO);
    let Some(p) = super::current() else { return ERR };
    let Some(data) = space_of(p).and_then(|s| s.copy_in(ptr as usize, len)) else { return ERR };
    match fd_of(fd) {
        Some(Fd::Stdout) | Some(Fd::Stderr) => {
            while super::output_pending() {
                super::yield_now();
            }
            let Some(p) = super::current() else { return ERR };
            p.console.borrow_mut().out.extend_from_slice(&data);
            len as i64
        }
        Some(Fd::File(of)) => {
            let mut o = of.borrow_mut();
            if o.path.is_some() {
                o.data.extend_from_slice(&data);
                len as i64
            } else {
                ERR
            }
        }
        Some(Fd::Pipe(end)) if end.write => {
            let pipe = end.pipe.clone();
            drop(end);
            let mut off = 0;
            while off < data.len() {
                {
                    let mut pb = pipe.borrow_mut();
                    if pb.readers == 0 {
                        drop(pb);
                        if let Some(p) = super::current() {
                            super::raise(p, super::SIGPIPE);
                        }
                        return ERR;
                    }
                    let room = super::PIPE_CAP.saturating_sub(pb.buf.len());
                    let n = room.min(data.len() - off);
                    pb.buf.extend(data[off..off + n].iter().copied());
                    off += n;
                }
                if off < data.len() {
                    if super::has_signal() {
                        return if off > 0 { off as i64 } else { EINTR };
                    }
                    super::block(State::Poll);
                }
            }
            len as i64
        }
        _ => ERR,
    }
}

fn read(fd: u64, ptr: u64, len: u64) -> i64 {
    let len = (len as usize).min(MAX_IO);
    match fd_of(fd) {
        Some(Fd::Stdin) => {
            loop {
                let Some(p) = super::current() else { return ERR };
                {
                    let c = p.console.borrow();
                    if !c.input.is_empty() {
                        break;
                    }
                    if c.eof {
                        return 0;
                    }
                }
                if super::has_signal() {
                    return EINTR;
                }
                super::block(State::WaitInput);
            }
            let Some(p) = super::current() else { return ERR };
            let data: Vec<u8> = {
                let mut c = p.console.borrow_mut();
                let n = len.min(c.input.len());
                c.input.drain(..n).collect()
            };
            if !put(ptr, &data) {
                return ERR;
            }
            data.len() as i64
        }
        Some(Fd::File(of)) => {
            let chunk: Vec<u8> = {
                let mut o = of.borrow_mut();
                if o.path.is_some() {
                    return ERR;
                }
                let n = len.min(o.data.len() - o.pos);
                let v = o.data[o.pos..o.pos + n].to_vec();
                o.pos += n;
                v
            };
            if !put(ptr, &chunk) {
                return ERR;
            }
            chunk.len() as i64
        }
        Some(Fd::Pipe(end)) if !end.write => {
            let pipe = end.pipe.clone();
            drop(end);
            loop {
                {
                    let mut pb = pipe.borrow_mut();
                    if !pb.buf.is_empty() {
                        let n = len.min(pb.buf.len());
                        let data: Vec<u8> = pb.buf.drain(..n).collect();
                        drop(pb);
                        if !put(ptr, &data) {
                            return ERR;
                        }
                        return data.len() as i64;
                    }
                    if pb.writers == 0 {
                        return 0;
                    }
                }
                if super::has_signal() {
                    return EINTR;
                }
                super::block(State::Poll);
            }
        }
        _ => ERR,
    }
}

fn alloc_fd(p: &mut super::Process, fd: Fd) -> i64 {
    if let Some(i) = p.fds.iter().skip(3).position(|x| x.is_none()) {
        p.fds[i + 3] = Some(fd);
        return i as i64 + 3;
    }
    while p.fds.len() < 3 {
        p.fds.push(None);
    }
    if p.fds.len() >= super::MAX_FDS {
        return ERR;
    }
    p.fds.push(Some(fd));
    p.fds.len() as i64 - 1
}

fn open(ptr: u64, len: u64, mode: u64) -> i64 {
    let Some(path) = path_arg(ptr, len) else { return ERR };
    let of = if mode == 0 {
        if fs::fs().is_dir(&path) {
            return ERR;
        }
        match fs::fs().read(&path) {
            Some(d) => OpenFile { data: d.clone(), pos: 0, path: None, append: false },
            None => return ERR,
        }
    } else {
        if fs::fs().is_dir(&path) || !fs::fs().is_dir(&fs::parent(&path)) {
            return ERR;
        }
        OpenFile { data: Vec::new(), pos: 0, path: Some(path), append: mode == 2 }
    };
    let Some(p) = super::current() else { return ERR };
    alloc_fd(p, Fd::File(Rc::new(RefCell::new(of))))
}

fn close(fd: u64) -> i64 {
    let Some(p) = super::current() else { return ERR };
    let Some(slot) = p.fds.get_mut(fd as usize) else { return ERR };
    match slot.take() {
        Some(Fd::File(rc)) => {
            if Rc::strong_count(&rc) == 1 {
                return rc.borrow_mut().flush().map(|_| 0).unwrap_or(ERR);
            }
            0
        }
        Some(_) => 0,
        None => ERR,
    }
}

fn pipe(ptr: u64) -> i64 {
    let Some(p) = super::current() else { return ERR };
    let (r, w) = super::pipe();
    let rfd = alloc_fd(p, r);
    if rfd < 0 {
        return ERR;
    }
    let wfd = alloc_fd(p, w);
    if wfd < 0 {
        p.fds[rfd as usize] = None;
        return ERR;
    }
    let mut out = [0u8; 8];
    out[..4].copy_from_slice(&(rfd as i32).to_le_bytes());
    out[4..].copy_from_slice(&(wfd as i32).to_le_bytes());
    if !put(ptr, &out) {
        return ERR;
    }
    0
}

fn dup2(old: u64, new: u64) -> i64 {
    let Some(p) = super::current() else { return ERR };
    let Some(fd) = p.fds.get(old as usize).and_then(|x| x.clone()) else { return ERR };
    if new as usize >= super::MAX_FDS {
        return ERR;
    }
    if old == new {
        return new as i64;
    }
    while p.fds.len() <= new as usize {
        p.fds.push(None);
    }
    let prev = p.fds[new as usize].take();
    if let Some(Fd::File(rc)) = prev {
        if Rc::strong_count(&rc) == 1 {
            let _ = rc.borrow_mut().flush();
        }
    }
    p.fds[new as usize] = Some(fd);
    new as i64
}

fn read_args(ptr: u64, count: u64) -> Option<Vec<String>> {
    if count > 64 {
        return None;
    }
    let mut out = Vec::new();
    if count == 0 {
        return Some(out);
    }
    let p = super::current()?;
    let table = space_of(p)?.copy_in(ptr as usize, count as usize * 16)?;
    for i in 0..count as usize {
        let sp = u64::from_le_bytes(table[i * 16..i * 16 + 8].try_into().ok()?);
        let sl = u64::from_le_bytes(table[i * 16 + 8..i * 16 + 16].try_into().ok()?);
        out.push(user_str(sp, sl)?);
    }
    Some(out)
}

fn exec(f: &mut Frame, ptr: u64, len: u64, argv: u64, argc: u64) -> i64 {
    let Some(path) = user_str(ptr, len) else { return ERR };
    let Some(args) = read_args(argv, argc) else { return ERR };
    let path = if path.contains('/') { path } else { alloc::format!("/bin/{}", path) };
    match super::exec_current(f, &path, &args) {
        Ok(()) => 0,
        Err(_) => ERR,
    }
}

fn wait(want: i64, status: u64) -> i64 {
    loop {
        let Some(me) = super::current().map(|p| p.pid) else { return ERR };
        let (any, res) = super::child_state(me, want);
        if let Some((cpid, code)) = res {
            if status != 0 && !put(status, &code.to_le_bytes()) {
                return ERR;
            }
            return cpid as i64;
        }
        if !any {
            return ERR;
        }
        if super::has_signal() {
            return EINTR;
        }
        super::block(State::Poll);
    }
}

fn sigaction(sig: u64, handler: u64, restorer: u64) -> i64 {
    let Some(p) = super::current() else { return ERR };
    if sig == 0 || sig >= 32 || sig as u8 == super::SIGKILL {
        return ERR;
    }
    if handler > 1 && (handler < super::vm::USER_BASE as u64 || handler >= super::vm::USER_TOP as u64) {
        return ERR;
    }
    p.handlers[sig as usize] = handler;
    if restorer != 0 {
        p.restorer = restorer;
    }
    0
}

fn readdir(ptr: u64, len: u64, buf: u64, cap: u64) -> i64 {
    let Some(path) = path_arg(ptr, len) else { return ERR };
    if !fs::fs().is_dir(&path) {
        return ERR;
    }
    let mut s = String::new();
    for (name, dir, _) in fs::fs().list(&path) {
        s.push_str(&name);
        if dir {
            s.push('/');
        }
        s.push('\n');
    }
    let n = s.len().min(cap as usize).min(MAX_IO);
    if !put(buf, &s.as_bytes()[..n]) {
        return ERR;
    }
    n as i64
}

fn stat(ptr: u64, len: u64) -> i64 {
    let Some(path) = path_arg(ptr, len) else { return ERR };
    if !fs::fs().exists(&path) {
        return ERR;
    }
    let dir = fs::fs().is_dir(&path);
    ((fs::fs().size(&path) as i64) << 1) | dir as i64
}

fn chdir(ptr: u64, len: u64) -> i64 {
    let Some(path) = path_arg(ptr, len) else { return ERR };
    if !fs::fs().is_dir(&path) {
        return ERR;
    }
    match super::current() {
        Some(p) => {
            p.cwd = path;
            0
        }
        None => ERR,
    }
}

fn getcwd(buf: u64, cap: u64) -> i64 {
    let Some(p) = super::current() else { return ERR };
    let c = p.cwd.clone();
    let n = c.len().min(cap as usize);
    if !put(buf, &c.as_bytes()[..n]) {
        return ERR;
    }
    n as i64
}

fn my_gui() -> Option<gui::GuiRef> {
    super::current().and_then(|p| p.gui.clone())
}

fn gui_info(ptr: u64) -> i64 {
    let Some(g) = my_gui() else { return ERR };
    let (w, h) = {
        let g = g.borrow();
        (g.w, g.h)
    };
    let mut out = [0u8; 8];
    out[..4].copy_from_slice(&w.to_le_bytes());
    out[4..].copy_from_slice(&h.to_le_bytes());
    if !put(ptr, &out) {
        return ERR;
    }
    0
}

fn gui_present(ptr: u64, len: u64) -> i64 {
    let Some(g) = my_gui() else { return ERR };
    if len as usize > gui::MAX_OPS {
        return ERR;
    }
    let Some(data) = super::current().and_then(|p| space_of(p).and_then(|s| s.copy_in(ptr as usize, len as usize))) else { return ERR };
    let mut g = g.borrow_mut();
    g.ops = data;
    g.frame = g.frame.wrapping_add(1);
    0
}

fn gui_event(ptr: u64) -> i64 {
    let Some(g) = my_gui() else { return ERR };
    let ev = g.borrow_mut().events.pop_front();
    match ev {
        Some(e) => {
            let mut out = [0u8; 20];
            for (i, v) in e.iter().enumerate() {
                out[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
            }
            if !put(ptr, &out) {
                return ERR;
            }
            1
        }
        None => 0,
    }
}

fn gui_title(ptr: u64, len: u64) -> i64 {
    let Some(g) = my_gui() else { return ERR };
    let Some(s) = user_str(ptr, len) else { return ERR };
    g.borrow_mut().title = s;
    0
}

fn gui_textw(ptr: u64, len: u64, size: u64, bold: u64) -> i64 {
    let Some(s) = user_str(ptr, len) else { return ERR };
    gui::text_width(&s, size as u16, bold as u8) as i64
}

#[allow(dead_code)]
fn _unused(_: PipeEnd) {}
