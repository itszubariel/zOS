use crate::arch;
use crate::drivers::{pci, pit};
use alloc::alloc::{Layout, alloc_zeroed};
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};

const BOUNCE: usize = 128 * 512;

pub struct Found {
    pub model: String,
    pub sectors: u64,
}

struct Port {
    regs: usize,
    clb: *mut u8,
    table: *mut u8,
    bounce: *mut u8,
}

static mut PORTS: Vec<Port> = Vec::new();

fn dma(size: usize, align: usize) -> *mut u8 {
    unsafe { alloc_zeroed(Layout::from_size_align(size, align).unwrap()) }
}
fn r32(a: usize) -> u32 {
    unsafe { read_volatile(a as *const u32) }
}
fn w32(a: usize, v: u32) {
    unsafe { write_volatile(a as *mut u32, v) }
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

fn stop(p: usize) -> bool {
    let cmd = r32(p + 0x18);
    w32(p + 0x18, cmd & !((1 << 0) | (1 << 4)));
    wait(|| r32(p + 0x18) & ((1 << 14) | (1 << 15)) == 0, 500)
}

