use crate::arch;
use crate::drivers::{pci, pit};
use alloc::alloc::{Layout, alloc_zeroed};
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};

const QD: usize = 16;
const BOUNCE: usize = 64 * 1024;

pub struct Found {
    pub model: String,
    pub sectors: u64,
}

struct Queue {
    sq: *mut u8,
    cq: *mut u8,
    sq_tail: usize,
    cq_head: usize,
    phase: bool,
    sq_db: usize,
    cq_db: usize,
}

struct Ctrl {
    base: usize,
    admin: Queue,
    io: Queue,
    cid: u16,
    bounce: *mut u8,
    prp_list: *mut u8,
}

static mut CTRLS: Vec<Ctrl> = Vec::new();

fn dma(size: usize, align: usize) -> *mut u8 {
    unsafe { alloc_zeroed(Layout::from_size_align(size, align).unwrap()) }
}
fn r32(a: usize) -> u32 {
    unsafe { read_volatile(a as *const u32) }
}
fn w32(a: usize, v: u32) {
    unsafe { write_volatile(a as *mut u32, v) }
}
fn r64(a: usize) -> u64 {
    r32(a) as u64 | (r32(a + 4) as u64) << 32
}
fn w64(a: usize, v: u64) {
    w32(a, v as u32);
    w32(a + 4, (v >> 32) as u32);
}

fn wait(mut f: impl FnMut() -> bool, ms: u64) -> bool {
    let t = pit::ms() + ms;
    loop {
        if f() {
            return true;
        }
        if pit::ms() >= t {
            return false;
        }
        arch::wait_for_interrupt();
    }
}

fn submit(base: usize, cid: &mut u16, q: &mut Queue, dw: [u32; 16]) -> bool {
    *cid = cid.wrapping_add(1);
    let mut cmd = dw;
    cmd[0] = (cmd[0] & 0xFFFF) | ((*cid as u32) << 16);
    unsafe {
        let slot = q.sq.add(q.sq_tail * 64) as *mut u32;
        for (i, v) in cmd.iter().enumerate() {
            write_volatile(slot.add(i), *v);
        }
    }
    q.sq_tail = (q.sq_tail + 1) % QD;
    w32(base + q.sq_db, q.sq_tail as u32);
    let t = pit::ms() + 5000;
    loop {
        let e = unsafe { q.cq.add(q.cq_head * 16) as *const u32 };
        let d3 = unsafe { read_volatile(e.add(3)) };
        if (d3 >> 16) & 1 == q.phase as u32 {
            q.cq_head += 1;
            if q.cq_head == QD {
                q.cq_head = 0;
                q.phase = !q.phase;
            }
            w32(base + q.cq_db, q.cq_head as u32);
            return d3 >> 17 == 0;
        }
        if pit::ms() >= t {
            return false;
        }
        arch::wait_for_interrupt();
    }
}

pub fn probe() -> Vec<Found> {
    let mut out = Vec::new();
    let ctrls = unsafe { &mut *(&raw mut CTRLS) };
    ctrls.clear();
    let Some(d) = pci::find(|d| d.class == 0x01 && d.subclass == 0x08 && pci::read32(d, 8) >> 8 & 0xFF == 0x02) else {
        return out;
    };
    pci::enable(&d);
    let bar0 = pci::read32(&d, 0x10);
    let mut base = (bar0 & !0xF) as u64;
    if bar0 & 0x6 == 0x4 {
        base |= (pci::read32(&d, 0x14) as u64) << 32;
    }
    if base == 0 || base >= 1 << 32 {
        return out;
    }
    let base = base as usize;
    arch::set_uncached(base);
    arch::set_uncached(base + 0x20_0000);

    let cap = r64(base);
    let stride = 4usize << ((cap >> 32) & 0xF);
    let timeout = (((cap >> 24) & 0xFF) as u64 + 1) * 500;

    w32(base + 0x14, r32(base + 0x14) & !1);
    if !wait(|| r32(base + 0x1C) & 1 == 0, timeout) {
        return out;
    }
    let asq = dma(QD * 64, 4096);
    let acq = dma(QD * 16, 4096);
    w32(base + 0x24, ((QD as u32 - 1) << 16) | (QD as u32 - 1));
    w64(base + 0x28, asq as u64);
    w64(base + 0x30, acq as u64);
    w32(base + 0x14, (6 << 16) | (4 << 20) | 1);
    if !wait(|| r32(base + 0x1C) & 1 != 0, timeout) {
        return out;
    }
    let db = |qid: usize| (0x1000 + 2 * qid * stride, 0x1000 + (2 * qid + 1) * stride);
    let (asq_db, acq_db) = db(0);
    let (isq_db, icq_db) = db(1);
    let admin = Queue { sq: asq, cq: acq, sq_tail: 0, cq_head: 0, phase: true, sq_db: asq_db, cq_db: acq_db };
    let io = Queue { sq: dma(QD * 64, 4096), cq: dma(QD * 16, 4096), sq_tail: 0, cq_head: 0, phase: true, sq_db: isq_db, cq_db: icq_db };
    let mut c = Ctrl { base, admin, io, cid: 0, bounce: dma(BOUNCE, 4096), prp_list: dma(4096, 4096) };

    let buf = dma(4096, 4096);
    let mut cmd = [0u32; 16];
    cmd[0] = 6;
    cmd[6] = buf as u32;
    cmd[10] = 1;
    if !submit(base, &mut c.cid, &mut c.admin, cmd) {
        return out;
    }
    let mut model = String::new();
    for i in 24..64 {
        let b = unsafe { *buf.add(i) };
        if (32..127).contains(&b) {
            model.push(b as char);
        }
    }

    let mut cmd = [0u32; 16];
    cmd[0] = 6;
    cmd[1] = 1;
    cmd[6] = buf as u32;
    cmd[10] = 0;
    unsafe { core::ptr::write_bytes(buf, 0, 4096) };
    if !submit(base, &mut c.cid, &mut c.admin, cmd) {
        return out;
    }
    let nsze = unsafe { (buf as *const u64).read() };
    let flbas = unsafe { *buf.add(26) } & 0xF;
    let lbaf = unsafe { (buf.add(128 + 4 * flbas as usize) as *const u32).read() };
    let lbads = (lbaf >> 16) & 0xFF;
    if nsze == 0 || lbads != 9 {
        return out;
    }

    let mut cmd = [0u32; 16];
    cmd[0] = 5;
    cmd[6] = c.io.cq as u32;
    cmd[10] = ((QD as u32 - 1) << 16) | 1;
    cmd[11] = 1;
    if !submit(base, &mut c.cid, &mut c.admin, cmd) {
        return out;
    }
    let mut cmd = [0u32; 16];
    cmd[0] = 1;
    cmd[6] = c.io.sq as u32;
    cmd[10] = ((QD as u32 - 1) << 16) | 1;
    cmd[11] = (1 << 16) | 1;
    if !submit(base, &mut c.cid, &mut c.admin, cmd) {
        return out;
    }
    ctrls.push(c);
    out.push(Found { model: model.trim().into(), sectors: nsze });
    out
}

fn io(i: usize, lba: u64, buf: *mut u8, len: usize, write: bool) -> bool {
    let Some(c) = (unsafe { (&mut *(&raw mut CTRLS)).get_mut(i) }) else { return false };
    let pages = len.div_ceil(4096);
    let mut cmd = [0u32; 16];
    cmd[0] = if write { 1 } else { 2 };
    cmd[1] = 1;
    cmd[6] = c.bounce as u32;
    if pages == 2 {
        cmd[8] = c.bounce as u32 + 4096;
    } else if pages > 2 {
        for p in 1..pages {
            unsafe { (c.prp_list as *mut u64).add(p - 1).write(c.bounce as u64 + (p * 4096) as u64) };
        }
        cmd[8] = c.prp_list as u32;
    }
    cmd[10] = lba as u32;
    cmd[11] = (lba >> 32) as u32;
    cmd[12] = (len / 512) as u32 - 1;
    let _ = buf;
    submit(c.base, &mut c.cid, &mut c.io, cmd)
}

pub fn read(i: usize, lba: u64, buf: &mut [u8]) -> bool {
    let Some(c) = (unsafe { (&mut *(&raw mut CTRLS)).get_mut(i) }) else { return false };
    let bounce = c.bounce;
    let mut done = 0;
    while done < buf.len() {
        let n = (buf.len() - done).min(BOUNCE);
        if !io(i, lba + (done / 512) as u64, buf.as_mut_ptr(), n, false) {
            return false;
        }
        unsafe { core::ptr::copy_nonoverlapping(bounce, buf.as_mut_ptr().add(done), n) };
        done += n;
    }
    true
}

pub fn write(i: usize, lba: u64, buf: &[u8]) -> bool {
    let Some(c) = (unsafe { (&mut *(&raw mut CTRLS)).get_mut(i) }) else { return false };
    let bounce = c.bounce;
    let mut done = 0;
    while done < buf.len() {
        let n = (buf.len() - done).min(BOUNCE);
        unsafe { core::ptr::copy_nonoverlapping(buf.as_ptr().add(done), bounce, n) };
        if !io(i, lba + (done / 512) as u64, core::ptr::null_mut(), n, true) {
            return false;
        }
        done += n;
    }
    true
}
