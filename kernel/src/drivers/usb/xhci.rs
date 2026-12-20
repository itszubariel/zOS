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

pub fn count() -> usize {
    match x() {
        Some(h) => h.devices.iter().flatten().map(|d| d.eps.len()).sum(),
        None => 0,
    }
}

pub fn list() -> Vec<alloc::string::String> {
    let mut v = Vec::new();
    let Some(h) = x() else { return v };
    for d in h.devices.iter().flatten() {
        let speed = match d.speed {
            1 => "full",
            2 => "low",
            3 => "high",
            4 | 5 => "super",
            _ => "?",
        };
        let what = if d.hub {
            "hub"
        } else if d.eps.iter().any(|e| e.kind == hid::Kind::Keyboard) {
            "keyboard"
        } else if d.eps.iter().any(|e| e.kind == hid::Kind::Mouse) {
            "mouse"
        } else {
            "unused"
        };
        v.push(alloc::format!("slot {:<2} port {:<2} route {:<5x} {:<5} {:04x}:{:04x}  {}", d.slot, d.root_port, d.route, speed, d.vid, d.pid, what));
    }
    v
}

pub fn present() -> bool {
    x().is_some()
}

pub fn init() -> bool {
    let Some(d) = pci::find(|d| d.class == 0x0C && d.subclass == 0x03 && pci::read32(d, 8) >> 8 & 0xFF == 0x30) else {
        return false;
    };
    pci::enable(&d);
    let bar0 = pci::read32(&d, 0x10);
    let mut base = (bar0 & !0xF) as u64;
    if bar0 & 0x6 == 0x4 {
        base |= (pci::read32(&d, 0x14) as u64) << 32;
    }
    if base == 0 || base >= 1 << 32 {
        return false;
    }
    let base = base as usize;
    arch::set_uncached(base);
    arch::set_uncached(base + 0x20_0000);

    let caplen = (r32(base) & 0xFF) as usize;
    let hcs1 = r32(base + 4);
    let hcs2 = r32(base + 8);
    let hcc1 = r32(base + 0x10);
    let op = base + caplen;
    let rt = base + (r32(base + 0x18) & !0x1F) as usize;
    let db = base + (r32(base + 0x14) & !3) as usize;

    let mut xecp = ((hcc1 >> 16) & 0xFFFF) as usize * 4;
    while xecp != 0 {
        let v = r32(base + xecp);
        if v & 0xFF == 1 {
            w32(base + xecp, v | (1 << 24));
            wait(|| r32(base + xecp) & (1 << 16) == 0, 1000);
            w32(base + xecp + 4, 0);
        }
        let next = ((v >> 8) & 0xFF) as usize * 4;
        if next == 0 {
            break;
        }
        xecp += next;
    }

    if !wait(|| r32(op + 4) & (1 << 11) == 0, 1000) {
        return false;
    }
    w32(op, r32(op) & !1);
    if !wait(|| r32(op + 4) & 1 != 0, 1000) {
        return false;
    }
    w32(op, 2);
    if !wait(|| r32(op) & 2 == 0 && r32(op + 4) & (1 << 11) == 0, 2000) {
        return false;
    }

    let max_slots = ((hcs1 & 0xFF) as u8).min(32);
    let max_ports = (hcs1 >> 24) as u8;
    w32(op + 0x38, max_slots as u32);

    let dcbaa = dma(2048, 4096) as *mut u64;
    let sp = ((hcs2 >> 21) & 0x1F) << 5 | (hcs2 >> 27) & 0x1F;
    if sp > 0 {
        let arr = dma(sp as usize * 8, 64) as *mut u64;
        for i in 0..sp as usize {
            unsafe { arr.add(i).write(dma(4096, 4096) as u64) };
        }
        unsafe { dcbaa.write(arr as u64) };
    }
    w64(op + 0x30, dcbaa as u64);

    let cmd = Ring::new();
    w64(op + 0x18, cmd.phys() | 1);

    let ev = dma(RING_TRBS * 16, 4096) as *mut Trb;
    let erst = dma(64, 64) as *mut u64;
    unsafe {
        erst.write(ev as u64);
        erst.add(1).write(RING_TRBS as u64);
    }
    w32(rt + 0x28, 1);
    w64(rt + 0x38, ev as u64);
    w64(rt + 0x30, erst as u64);
    w32(rt + 0x20, 3);

    let mut devices = Vec::new();
    for _ in 0..=max_slots {
        devices.push(None);
    }
    unsafe {
        X = Some(Xhci {
            base,
            op,
            rt,
            db,
            csz: if hcc1 & 4 != 0 { 64 } else { 32 },
            max_slots,
            max_ports,
            dcbaa,
            cmd,
            ev,
            ev_idx: 0,
            ev_cycle: true,
            devices,
            cmd_done: None,
            xfer_done: None,
            ports_dirty: false,
            attached: Vec::new(),
        });
    }
    let h = x().unwrap();
    w32(op, r32(op) | 1);
    if !wait(|| r32(op + 4) & 1 == 0, 1000) {
        unsafe { X = None };
        return false;
    }
    let _ = h.base;
    delay(150);
    h.scan_ports();
    true
}

pub fn poll() {
    let Some(h) = x() else { return };
    h.events();
    if h.ports_dirty {
        h.ports_dirty = false;
        h.scan_ports();
    }
    hid::tick();
}

fn portsc(h: &Xhci, port: u8) -> usize {
    h.op + 0x400 + 0x10 * (port as usize - 1)
}

impl Xhci {
    fn ring_db(&self, slot: u8, target: u8) {
        w32(self.db + 4 * slot as usize, target as u32);
    }

    fn events(&mut self) {
        let mut any = false;
        loop {
            let e = unsafe { read_volatile(self.ev.add(self.ev_idx)) };
            if (e.c & 1 != 0) != self.ev_cycle {
                break;
            }
            any = true;
            self.ev_idx += 1;
            if self.ev_idx == RING_TRBS {
                self.ev_idx = 0;
                self.ev_cycle = !self.ev_cycle;
            }
            let ty = (e.c >> 10) & 0x3F;
            let slot = (e.c >> 24) as u8;
            let code = (e.s >> 24) as u8;
            match ty {
                EV_COMMAND => self.cmd_done = Some((code, slot)),
                EV_TRANSFER => {
                    let ep = ((e.c >> 16) & 0x1F) as u8;
                    if ep == 1 {
                        self.xfer_done = Some((code, slot, e.s & 0xFF_FFFF));
                    } else {
                        self.interrupt_event(slot, ep, code, e.s & 0xFF_FFFF);
                    }
                }
                EV_PORT => self.ports_dirty = true,
                _ => {}
            }
        }
        if any {
            let addr = unsafe { self.ev.add(self.ev_idx) } as u64;
            w64(self.rt + 0x38, addr | 8);
        }
    }

    fn interrupt_event(&mut self, slot: u8, ep: u8, code: u8, residual: u32) {
        let db = self.db;
        let Some(Some(dev)) = self.devices.get_mut(slot as usize) else { return };
        let Some(e) = dev.eps.iter_mut().find(|e| e.dci == ep) else { return };
        if code == 1 || code == 13 {
            e.errors = 0;
            let got = e.mps.saturating_sub(residual as usize);
            let data = unsafe { core::slice::from_raw_parts(e.buf, got) };
            hid::report(e.kind, data);
        } else {
            e.errors = e.errors.saturating_add(1);
            if e.errors > 8 {
                return;
            }
        }
        let (buf, mps) = (e.buf as u64, e.mps as u32);
        e.ring.push(buf, mps, (TRB_NORMAL << 10) | (1 << 5) | (1 << 2));
        w32(db + 4 * slot as usize, ep as u32);
    }

    fn command(&mut self, p: u64, c: u32) -> Result<u8, u8> {
        self.cmd_done = None;
        self.cmd.push(p, 0, c);
        self.ring_db(0, 0);
        let t = pit::ms() + 2000;
        loop {
            self.events();
            if let Some((code, slot)) = self.cmd_done.take() {
                return if code == 1 { Ok(slot) } else { Err(code) };
            }
            if pit::ms() >= t {
                return Err(0xFF);
            }
            arch::wait_for_interrupt();
        }
    }

    fn control(&mut self, slot: u8, setup: [u8; 8], buf: *mut u8, len: usize, dir_in: bool) -> Result<usize, u8> {
        let db = self.db;
        self.xfer_done = None;
        {
            let Some(Some(dev)) = self.devices.get_mut(slot as usize) else { return Err(0xFE) };
            let trt = if len == 0 { 0 } else if dir_in { 3 } else { 2 };
            let setup_p = u64::from_le_bytes(setup);
            dev.ep0.push(setup_p, 8, (TRB_SETUP << 10) | (1 << 6) | (trt << 16));
            if len > 0 {
                dev.ep0.push(buf as u64, len as u32, (TRB_DATA << 10) | ((dir_in as u32) << 16));
            }
            let status_in = len == 0 || !dir_in;
            dev.ep0.push(0, 0, (TRB_STATUS << 10) | (1 << 5) | ((status_in as u32) << 16));
        }
        w32(db + 4 * slot as usize, 1);
        let t = pit::ms() + 2000;
        loop {
            self.events();
            if let Some((code, s, residual)) = self.xfer_done.take() {
                if s != slot {
                    continue;
                }
                return if code == 1 || code == 13 { Ok(len.saturating_sub(residual as usize)) } else { Err(code) };
            }
            if pit::ms() >= t {
                return Err(0xFF);
            }
            arch::wait_for_interrupt();
        }
    }

    fn get(&mut self, slot: u8, rt: u8, req: u8, value: u16, index: u16, buf: &mut [u8]) -> Result<usize, u8> {
        let s = [rt, req, value as u8, (value >> 8) as u8, index as u8, (index >> 8) as u8, buf.len() as u8, (buf.len() >> 8) as u8];
        let tmp = dma(512, 64);
        let r = self.control(slot, s, tmp, buf.len(), true);
        if let Ok(n) = r {
            unsafe { core::ptr::copy_nonoverlapping(tmp, buf.as_mut_ptr(), n.min(buf.len())) };
        }
        r
    }

    fn set(&mut self, slot: u8, rt: u8, req: u8, value: u16, index: u16) -> Result<usize, u8> {
        let s = [rt, req, value as u8, (value >> 8) as u8, index as u8, (index >> 8) as u8, 0, 0];
        self.control(slot, s, core::ptr::null_mut(), 0, false)
    }

    fn ctx(&self, base: *mut u8, idx: usize) -> *mut u32 {
        unsafe { base.add(idx * self.csz) as *mut u32 }
    }

