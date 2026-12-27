use super::{hid, msc};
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
const CMD_RESET_EP: u32 = 14;
const CMD_SET_DEQ: u32 = 16;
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

struct BulkEp {
    dci: u8,
    ring: Ring,
}

struct Bulk {
    inp: BulkEp,
    out: BulkEp,
    buf: *mut u8,
    disk: usize,
}

struct Device {
    bulk: Option<Bulk>,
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
    bulk_done: Option<(u8, u8, u32)>,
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
        } else if d.bulk.is_some() {
            "storage"
        } else if d.eps.iter().any(|e| e.kind == hid::Kind::Keyboard) {
            "keyboard"
        } else if d.eps.iter().any(|e| matches!(e.kind, hid::Kind::Pointer(_))) {
            "pointer (tablet or mouse)"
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
            bulk_done: None,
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
                    } else if matches!(self.devices.get(slot as usize), Some(Some(d)) if d.bulk.as_ref().map(|b| b.inp.dci == ep || b.out.dci == ep).unwrap_or(false)) {
                        self.bulk_done = Some((code, ep, e.s & 0xFF_FFFF));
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

    fn scan_ports(&mut self) {
        for port in 1..=self.max_ports {
            let reg = portsc(self, port);
            let v = r32(reg);
            if v & PORT_CHANGE != 0 {
                w32(reg, (v & PORTSC_PP) | (v & PORT_CHANGE));
            }
            let v = r32(reg);
            let connected = v & PORTSC_CCS != 0;
            let known = self.attached.contains(&port);
            if !connected && known {
                self.detach(port);
            } else if connected && !known {
                self.attach(port);
            }
        }
    }

    fn detach(&mut self, port: u8) {
        self.attached.retain(|p| *p != port);
        for s in 1..self.devices.len() {
            let gone = matches!(&self.devices[s], Some(d) if d.root_port == port);
            if gone {
                msc::unregister(s as u8);
                let _ = self.command(0, (CMD_DISABLE_SLOT << 10) | ((s as u32) << 24));
                self.devices[s] = None;
                unsafe { self.dcbaa.add(s).write(0) };
            }
        }
        hid::released();
    }

    fn attach(&mut self, port: u8) {
        let reg = portsc(self, port);
        if r32(reg) & PORTSC_PP == 0 {
            w32(reg, PORTSC_PP);
            delay(30);
        }
        if r32(reg) & PORTSC_PED == 0 {
            w32(reg, PORTSC_PP | PORTSC_PR);
            wait(|| r32(reg) & PORTSC_PRC != 0, 500);
            let v = r32(reg);
            w32(reg, (v & PORTSC_PP) | (v & PORT_CHANGE));
            delay(10);
        }
        let v = r32(reg);
        if v & PORTSC_PED == 0 || v & PORTSC_CCS == 0 {
            return;
        }
        let speed = ((v >> 10) & 0xF) as u8;
        self.attached.push(port);
        let _ = self.enumerate(port, 0, 0, speed, None);
    }

    fn enumerate(&mut self, root: u8, route: u32, depth: u32, speed: u8, tt: Option<(u8, u8)>) -> Result<(), u8> {
        let slot = self.command(0, CMD_ENABLE_SLOT << 10)?;
        if slot == 0 || slot as usize >= self.devices.len() {
            return Err(0xFD);
        }
        let csz = self.csz;
        let out_ctx = dma(csz * 32, 4096);
        let in_ctx = dma(csz * 33, 4096);
        unsafe { self.dcbaa.add(slot as usize).write(out_ctx as u64) };
        let ep0 = Ring::new();
        let mps0: u32 = match speed {
            4 | 5 => 512,
            3 => 64,
            _ => 8,
        };
        let mut slot_dw = [0u32; 8];
        slot_dw[0] = route | ((speed as u32) << 20) | (1 << 27);
        slot_dw[1] = (root as u32) << 16;
        if let Some((hub, port)) = tt {
            if speed == 1 || speed == 2 {
                slot_dw[2] = hub as u32 | ((port as u32) << 8);
            }
        }
        unsafe {
            let icc = self.ctx(in_ctx, 0);
            icc.add(1).write(3);
            let sc = self.ctx(in_ctx, 1);
            for (i, v) in slot_dw.iter().enumerate() {
                sc.add(i).write(*v);
            }
            let ec = self.ctx(in_ctx, 2);
            ec.add(1).write((3 << 1) | (4 << 3) | (mps0 << 16));
            let dq = ep0.phys() | 1;
            ec.add(2).write(dq as u32);
            ec.add(3).write((dq >> 32) as u32);
            ec.add(4).write(8);
        }
        self.devices[slot as usize] = Some(Device { bulk: None, slot, root_port: root, ep0, out_ctx, in_ctx, slot_dw, max_dci: 1, eps: Vec::new(), speed, route, vid: 0, pid: 0, hub: false });
        self.command(in_ctx as u64, (CMD_ADDRESS << 10) | ((slot as u32) << 24))?;

        let mut dd = [0u8; 18];
        self.get(slot, 0x80, 6, 0x0100, 0, &mut dd[..8])?;
        if speed == 2 || speed == 1 {
            let real = if dd[7] == 0 { 8 } else { dd[7] as u32 };
            if real != mps0 {
                unsafe {
                    let dev = self.devices[slot as usize].as_ref().unwrap();
                    core::ptr::write_bytes(dev.in_ctx, 0, csz * 33);
                    self.ctx(in_ctx, 0).add(1).write(2);
                    self.ctx(in_ctx, 2).add(1).write((3 << 1) | (4 << 3) | (real << 16));
                }
                self.command(in_ctx as u64, (CMD_EVALUATE << 10) | ((slot as u32) << 24))?;
            }
        }
        self.get(slot, 0x80, 6, 0x0100, 0, &mut dd)?;
        let mut head = [0u8; 9];
        self.get(slot, 0x80, 6, 0x0200, 0, &mut head)?;
        let total = (u16::from_le_bytes([head[2], head[3]]) as usize).min(512);
        let mut cfg = alloc::vec![0u8; total.max(9)];
        self.get(slot, 0x80, 6, 0x0200, 0, &mut cfg)?;
        let found = parse_config(&cfg);

        let is_hub = dd[4] == 9 || found.iter().any(|f| f.class == 9);
        if let Some(d) = self.devices[slot as usize].as_mut() {
            d.vid = u16::from_le_bytes([dd[8], dd[9]]);
            d.pid = u16::from_le_bytes([dd[10], dd[11]]);
            d.hub = is_hub;
        }
        let hid_eps: Vec<&Found> = found.iter().filter(|f| f.class == 3 && f.subclass == 1 && (f.protocol == 1 || f.protocol == 2) && f.ep.is_some()).collect();
        let pointers: Vec<(u8, Ep, hid::Layout)> = if is_hub { Vec::new() } else { self.pointer_layouts(slot, &found) };
        let storage = found.iter().find(|f| f.class == 8 && f.subclass == 6 && f.protocol == 0x50 && f.bulk_in.is_some() && f.bulk_out.is_some());
        if !is_hub && hid_eps.is_empty() && storage.is_none() && pointers.is_empty() {
            return Ok(());
        }
        self.set(slot, 0x00, 9, cfg[5] as u16, 0)?;

        if let Some(f) = storage {
            let (bi, bo) = (f.bulk_in.unwrap(), f.bulk_out.unwrap());
            self.add_bulk(slot, bi, bo)?;
            return Ok(());
        }

        if is_hub {
            if depth + 1 >= MAX_DEPTH {
                return Ok(());
            }
            let mut hd = [0u8; 8];
            self.get(slot, 0xA0, 6, 0x2900, 0, &mut hd)?;
            let nports = hd[2].min(15);
            {
                let dev = self.devices[slot as usize].as_mut().unwrap();
                dev.slot_dw[0] |= 1 << 26;
                dev.slot_dw[1] = (dev.slot_dw[1] & 0x00FF_FFFF) | ((nports as u32) << 24);
                unsafe {
                    core::ptr::write_bytes(dev.in_ctx, 0, csz * 33);
                }
            }
            unsafe {
                let dev = self.devices[slot as usize].as_ref().unwrap();
                self.ctx(in_ctx, 0).add(1).write(1);
                let sc = self.ctx(in_ctx, 1);
                for (i, v) in dev.slot_dw.iter().enumerate() {
                    sc.add(i).write(*v);
                }
            }
            self.command(in_ctx as u64, (CMD_CONFIGURE << 10) | ((slot as u32) << 24))?;
            let child_tt = if speed == 3 { Some((slot, 0)) } else { tt };
            self.walk_hub(slot, root, route, depth, nports, child_tt, speed == 3);
            return Ok(());
        }

        let taken: Vec<u8> = pointers.iter().map(|p| p.0).collect();
        for (iface, ep, layout) in pointers {
            let Some(idx) = hid::add_layout(layout) else { continue };
            let _ = self.set(slot, 0x21, 0x0A, 0, iface as u16);
            self.add_interrupt_ep(slot, speed, ep, hid::Kind::Pointer(idx))?;
        }
        for f in hid_eps.into_iter().filter(|f| !taken.contains(&f.interface)) {
            let kind = if f.protocol == 1 { hid::Kind::Keyboard } else { hid::Kind::Mouse };
            let _ = self.set(slot, 0x21, 0x0B, 0, f.interface as u16);
            let _ = self.set(slot, 0x21, 0x0A, 0, f.interface as u16);
            let ep = f.ep.unwrap();
            self.add_interrupt_ep(slot, speed, ep, kind)?;
        }
        Ok(())
    }

    fn pointer_layouts(&mut self, slot: u8, found: &[Found]) -> Vec<(u8, Ep, hid::Layout)> {
        let mut out = Vec::new();
        for f in found {
            if f.class != 3 || f.ep.is_none() || f.hid_len == 0 || (f.subclass == 1 && f.protocol == 1) {
                continue;
            }
            let mut desc = alloc::vec![0u8; (f.hid_len as usize).min(512)];
            if self.get(slot, 0x81, 6, 0x2200, f.interface as u16, &mut desc).is_err() {
                continue;
            }
            if let Some(l) = hid::parse_descriptor(&desc) {
                if f.subclass == 1 && f.protocol == 2 && !l.absolute {
                    continue;
                }
                out.push((f.interface, f.ep.unwrap(), l));
            }
        }
        out
    }

    fn add_bulk(&mut self, slot: u8, bi: Ep, bo: Ep) -> Result<(), u8> {
        let csz = self.csz;
        let dci_in = (bi.addr & 0xF) * 2 + 1;
        let dci_out = (bo.addr & 0xF) * 2;
        let in_ring = Ring::new();
        let out_ring = Ring::new();
        let in_ctx = self.devices[slot as usize].as_ref().unwrap().in_ctx;
        {
            let dev = self.devices[slot as usize].as_mut().unwrap();
            dev.max_dci = dev.max_dci.max(dci_in).max(dci_out);
            dev.slot_dw[0] = (dev.slot_dw[0] & !(0x1F << 27)) | ((dev.max_dci as u32) << 27);
        }
        unsafe {
            core::ptr::write_bytes(in_ctx, 0, csz * 33);
            self.ctx(in_ctx, 0).add(1).write(1 | (1 << dci_in) | (1 << dci_out));
            let dev = self.devices[slot as usize].as_ref().unwrap();
            let sc = self.ctx(in_ctx, 1);
            for (i, v) in dev.slot_dw.iter().enumerate() {
                sc.add(i).write(*v);
            }
            for (dci, ty, ep, ring) in [(dci_in, 6u32, bi, &in_ring), (dci_out, 2u32, bo, &out_ring)] {
                let mps = (ep.mps & 0x7FF) as u32;
                let ec = self.ctx(in_ctx, dci as usize + 1);
                ec.write(0);
                ec.add(1).write((3 << 1) | (ty << 3) | ((ep.burst as u32) << 8) | (mps << 16));
                let dq = ring.phys() | 1;
                ec.add(2).write(dq as u32);
                ec.add(3).write((dq >> 32) as u32);
                ec.add(4).write(mps);
            }
        }
        self.command(in_ctx as u64, (CMD_CONFIGURE << 10) | ((slot as u32) << 24))?;
        let buf = dma(64 * 1024 * 2, 64 * 1024);
        let buf = ((buf as usize + 0xFFFF) & !0xFFFF) as *mut u8;
        let dev = self.devices[slot as usize].as_mut().unwrap();
        dev.bulk = Some(Bulk { inp: BulkEp { dci: dci_in, ring: in_ring }, out: BulkEp { dci: dci_out, ring: out_ring }, buf, disk: usize::MAX });
        let id = msc::register(slot);
        dev.bulk.as_mut().unwrap().disk = id;
        Ok(())
    }

    fn bulk_xfer(&mut self, slot: u8, dir_in: bool, len: usize) -> Result<usize, u8> {
        let db = self.db;
        self.bulk_done = None;
        let dci;
        {
            let Some(Some(dev)) = self.devices.get_mut(slot as usize) else { return Err(0xFE) };
            let Some(b) = dev.bulk.as_mut() else { return Err(0xFE) };
            let ep = if dir_in { &mut b.inp } else { &mut b.out };
            dci = ep.dci;
            ep.ring.push(b.buf as u64, len as u32, (TRB_NORMAL << 10) | (1 << 5));
        }
        w32(db + 4 * slot as usize, dci as u32);
        let t = pit::ms() + 5000;
        loop {
            self.events();
            if let Some((code, ep, residual)) = self.bulk_done.take() {
                if ep != dci {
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

    fn clear_halt(&mut self, slot: u8, dir_in: bool) {
        let (dci, addr, deq) = {
            let Some(Some(dev)) = self.devices.get_mut(slot as usize) else { return };
            let Some(b) = dev.bulk.as_mut() else { return };
            let ep = if dir_in { &mut b.inp } else { &mut b.out };
            let at = ep.ring.phys() + (ep.ring.enq as u64) * 16;
            let addr = (ep.dci / 2) | if dir_in { 0x80 } else { 0 };
            (ep.dci, addr, at | ep.ring.cycle as u64)
        };
        let _ = self.command(0, (CMD_RESET_EP << 10) | ((dci as u32) << 16) | ((slot as u32) << 24));
        let _ = self.command(deq, (CMD_SET_DEQ << 10) | ((dci as u32) << 16) | ((slot as u32) << 24));
        let _ = self.set(slot, 0x02, 1, 0, addr as u16);
    }

    fn add_interrupt_ep(&mut self, slot: u8, speed: u8, ep: Ep, kind: hid::Kind) -> Result<(), u8> {
        let csz = self.csz;
        let dci = (ep.addr & 0xF) * 2 + 1;
        let ring = Ring::new();
        let mps = (ep.mps & 0x7FF) as u32;
        let interval: u32 = match speed {
            3 | 4 | 5 => (ep.interval as u32).clamp(1, 16) - 1,
            _ => {
                let frames = (ep.interval as u32).max(1) * 8;
                (31 - frames.leading_zeros()).clamp(3, 10)
            }
        };
        let in_ctx = self.devices[slot as usize].as_ref().unwrap().in_ctx;
        let max_dci = {
            let dev = self.devices[slot as usize].as_mut().unwrap();
            dev.max_dci = dev.max_dci.max(dci);
            dev.slot_dw[0] = (dev.slot_dw[0] & !(0x1F << 27)) | ((dev.max_dci as u32) << 27);
            dev.max_dci
        };
        let _ = max_dci;
        unsafe {
            core::ptr::write_bytes(in_ctx, 0, csz * 33);
            self.ctx(in_ctx, 0).add(1).write(1 | (1 << dci));
            let dev = self.devices[slot as usize].as_ref().unwrap();
            let sc = self.ctx(in_ctx, 1);
            for (i, v) in dev.slot_dw.iter().enumerate() {
                sc.add(i).write(*v);
            }
            let ec = self.ctx(in_ctx, dci as usize + 1);
            ec.write(interval << 16);
            ec.add(1).write((3 << 1) | (7 << 3) | (mps << 16));
            let dq = ring.phys() | 1;
            ec.add(2).write(dq as u32);
            ec.add(3).write((dq >> 32) as u32);
            ec.add(4).write(mps | (mps << 16));
        }
        self.command(in_ctx as u64, (CMD_CONFIGURE << 10) | ((slot as u32) << 24))?;
        let buf = dma(64, 64);
        let mut e = IntEp { dci, ring, buf, mps: mps as usize, kind, errors: 0 };
        e.ring.push(buf as u64, mps, (TRB_NORMAL << 10) | (1 << 5) | (1 << 2));
        self.devices[slot as usize].as_mut().unwrap().eps.push(e);
        self.ring_db(slot, dci);
        Ok(())
    }

    fn walk_hub(&mut self, slot: u8, root: u8, route: u32, depth: u32, nports: u8, tt: Option<(u8, u8)>, hub_is_hs: bool) {
        for p in 1..=nports {
            let _ = self.set(slot, 0x23, 3, 8, p as u16);
        }
        delay(120);
        for p in 1..=nports {
            let mut st = [0u8; 4];
            if self.get(slot, 0xA3, 0, 0, p as u16, &mut st).is_err() {
                continue;
            }
            if u16::from_le_bytes([st[0], st[1]]) & 1 == 0 {
                continue;
            }
            let _ = self.set(slot, 0x23, 3, 4, p as u16);
            let ok = wait_hub_reset(self, slot, p);
            if !ok {
                continue;
            }
            let _ = self.set(slot, 0x23, 1, 20, p as u16);
            let _ = self.set(slot, 0x23, 1, 16, p as u16);
            delay(20);
            let mut st = [0u8; 4];
            if self.get(slot, 0xA3, 0, 0, p as u16, &mut st).is_err() {
                continue;
            }
            let status = u16::from_le_bytes([st[0], st[1]]);
            if status & 1 == 0 || status & 2 == 0 {
                continue;
            }
            let speed = if status & (1 << 9) != 0 { 2 } else if status & (1 << 10) != 0 { 3 } else { 1 };
            let child_route = route | ((p as u32) << (4 * depth));
            let child_tt = if hub_is_hs { Some((slot, p)) } else { tt };
            let _ = self.enumerate(root, child_route, depth + 1, speed, child_tt);
        }
    }
}

fn wait_hub_reset(h: &mut Xhci, slot: u8, port: u8) -> bool {
    let t = pit::ms() + 500;
    while pit::ms() < t {
        let mut st = [0u8; 4];
        if h.get(slot, 0xA3, 0, 0, port as u16, &mut st).is_ok() && st[2] & (1 << 4) != 0 {
            return true;
        }
        delay(10);
    }
    false
}

#[derive(Clone, Copy)]
struct Ep {
    addr: u8,
    mps: u16,
    interval: u8,
    burst: u8,
}

struct Found {
    bulk_in: Option<Ep>,
    bulk_out: Option<Ep>,
    class: u8,
    subclass: u8,
    protocol: u8,
    interface: u8,
    ep: Option<Ep>,
    hid_len: u16,
}

fn parse_config(cfg: &[u8]) -> Vec<Found> {
    let mut v: Vec<Found> = Vec::new();
    let mut i = 0;
    while i + 2 <= cfg.len() {
        let l = cfg[i] as usize;
        if l < 2 || i + l > cfg.len() {
            break;
        }
        match cfg[i + 1] {
            4 if l >= 9 => v.push(Found { interface: cfg[i + 2], class: cfg[i + 5], subclass: cfg[i + 6], protocol: cfg[i + 7], ep: None, bulk_in: None, bulk_out: None, hid_len: 0 }),
            0x21 if l >= 9 => {
                if let Some(f) = v.last_mut() {
                    if cfg[i + 6] == 0x22 {
                        f.hid_len = u16::from_le_bytes([cfg[i + 7], cfg[i + 8]]);
                    }
                }
            }
            5 if l >= 7 => {
                if let Some(f) = v.last_mut() {
                    let addr = cfg[i + 2];
                    let mut ep = Ep { addr, mps: u16::from_le_bytes([cfg[i + 4], cfg[i + 5]]), interval: cfg[i + 6], burst: 0 };
                    if i + l + 3 <= cfg.len() && cfg[i + l] >= 3 && cfg[i + l + 1] == 0x30 {
                        ep.burst = cfg[i + l + 2];
                    }
                    if addr & 0x80 != 0 && cfg[i + 3] & 3 == 3 && f.ep.is_none() {
                        f.ep = Some(ep);
                    }
                    if cfg[i + 3] & 3 == 2 {
                        if addr & 0x80 != 0 && f.bulk_in.is_none() {
                            f.bulk_in = Some(ep);
                        } else if addr & 0x80 == 0 && f.bulk_out.is_none() {
                            f.bulk_out = Some(ep);
                        }
                    }
                }
            }
            _ => {}
        }
        i += l;
    }
    v
}

pub fn bulk_transfer(slot: u8, dir_in: bool, data: &mut [u8], out: Option<&[u8]>) -> Result<usize, u8> {
    let h = x().ok_or(0xFEu8)?;
    let len = if dir_in { data.len() } else { out.map(|o| o.len()).unwrap_or(0) };
    if len > 64 * 1024 {
        return Err(0xFC);
    }
    let buf = match h.devices.get(slot as usize) {
        Some(Some(d)) => d.bulk.as_ref().map(|b| b.buf).ok_or(0xFEu8)?,
        _ => return Err(0xFE),
    };
    if !dir_in {
        if let Some(o) = out {
            unsafe { core::ptr::copy_nonoverlapping(o.as_ptr(), buf, o.len()) };
        }
    }
    let r = h.bulk_xfer(slot, dir_in, len);
    match r {
        Ok(n) => {
            if dir_in {
                unsafe { core::ptr::copy_nonoverlapping(buf, data.as_mut_ptr(), n.min(data.len())) };
            }
            Ok(n)
        }
        Err(code) => {
            if code == 6 {
                h.clear_halt(slot, dir_in);
            }
            Err(code)
        }
    }
}
