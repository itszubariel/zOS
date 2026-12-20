use super::hid;
use crate::arch;
use crate::drivers::{pci, pit};
use alloc::alloc::{Layout, alloc_zeroed};
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};

const TRB_NORMAL: u32 = 1;
const TRB_SETUP: u32 = 2;
const TRB_DATA: u32 = 3;
const TRB_STATUS: u32 = 4;
const TRB_LINK: u32 = 6;
const CMD_ENABLE_SLOT: u32 = 9;
const CMD_DISABLE_SLOT: u32 = 10;
const CMD_ADDRESS: u32 = 11;
const CMD_CONFIGURE: u32 = 12;
const CMD_EVALUATE: u32 = 13;
const EV_TRANSFER: u32 = 32;
const EV_COMMAND: u32 = 33;
const EV_PORT: u32 = 34;

const RING_TRBS: usize = 256;
const PORT_CHANGE: u32 = 0x00FE_0000;
const PORTSC_PP: u32 = 1 << 9;
const PORTSC_PR: u32 = 1 << 4;
const PORTSC_PED: u32 = 1 << 1;
const PORTSC_CCS: u32 = 1;
const PORTSC_PRC: u32 = 1 << 21;

const MAX_DEPTH: u32 = 5;

#[derive(Clone, Copy)]
#[repr(C)]
struct Trb {
    p: u64,
    s: u32,
    c: u32,
}

fn dma(size: usize, align: usize) -> *mut u8 {
    unsafe { alloc_zeroed(Layout::from_size_align(size, align).unwrap()) }
}

struct Ring {
    base: *mut Trb,
    enq: usize,
    cycle: bool,
}

impl Ring {
    fn new() -> Ring {
        let base = dma(RING_TRBS * 16, 4096) as *mut Trb;
        let link = Trb { p: base as u64, s: 0, c: (TRB_LINK << 10) | 2 };
        unsafe { write_volatile(base.add(RING_TRBS - 1), link) };
        Ring { base, enq: 0, cycle: true }
    }
    fn phys(&self) -> u64 {
        self.base as u64
    }
    fn push(&mut self, p: u64, s: u32, c: u32) -> u64 {
        let at = unsafe { self.base.add(self.enq) };
        let cyc = self.cycle as u32;
        unsafe {
            write_volatile(at, Trb { p, s, c: (c & !1) | (cyc ^ 1) });
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            write_volatile(&raw mut (*at).c, (c & !1) | cyc);
        }
        self.enq += 1;
        if self.enq == RING_TRBS - 1 {
            unsafe {
                let l = self.base.add(RING_TRBS - 1);
                let v = read_volatile(&raw const (*l).c);
                write_volatile(&raw mut (*l).c, (v & !1) | cyc);
            }
            self.cycle = !self.cycle;
            self.enq = 0;
        }
        at as u64
    }
}

struct IntEp {
    dci: u8,
    ring: Ring,
    buf: *mut u8,
    mps: usize,
    kind: hid::Kind,
    errors: u8,
}

struct Device {
    slot: u8,
    root_port: u8,
    ep0: Ring,
    out_ctx: *mut u8,
    in_ctx: *mut u8,
    slot_dw: [u32; 8],
    max_dci: u8,
    eps: Vec<IntEp>,
    speed: u8,
    route: u32,
    vid: u16,
    pid: u16,
    hub: bool,
}

struct Xhci {
    base: usize,
    op: usize,
    rt: usize,
    db: usize,
    csz: usize,
    max_slots: u8,
    max_ports: u8,
    dcbaa: *mut u64,
    cmd: Ring,
    ev: *mut Trb,
    ev_idx: usize,
    ev_cycle: bool,
    devices: Vec<Option<Device>>,
    cmd_done: Option<(u8, u8)>,
    xfer_done: Option<(u8, u8, u32)>,
    ports_dirty: bool,
    attached: Vec<u8>,
}

static mut X: Option<Xhci> = None;

fn x() -> Option<&'static mut Xhci> {
    unsafe { (*(&raw mut X)).as_mut() }
}

fn r32(a: usize) -> u32 {
    unsafe { read_volatile(a as *const u32) }
}
fn w32(a: usize, v: u32) {
    unsafe { write_volatile(a as *mut u32, v) }
}
fn w64(a: usize, v: u64) {
    w32(a, v as u32);
    w32(a + 4, (v >> 32) as u32);
}

fn delay(ms: u64) {
    let t = pit::ms() + ms;
    while pit::ms() < t {
        arch::wait_for_interrupt();
    }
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

