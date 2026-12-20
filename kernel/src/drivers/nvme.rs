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

