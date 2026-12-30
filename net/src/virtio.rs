use alloc::alloc::{alloc_zeroed, Layout};
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};
use kernel::arch::{inb, inl, inw, outb, outl, outw};
use kernel::drivers::pci;

const HOST_FEATURES: u16 = 0x00;
const GUEST_FEATURES: u16 = 0x04;
const QUEUE_ADDR: u16 = 0x08;
const QUEUE_SIZE: u16 = 0x0C;
const QUEUE_SEL: u16 = 0x0E;
const QUEUE_NOTIFY: u16 = 0x10;
const STATUS: u16 = 0x12;
const CONFIG: u16 = 0x14;

const F_MAC: u32 = 1 << 5;
const F_STATUS: u32 = 1 << 16;

const LEGACY_HDR: usize = 10;
const MODERN_HDR: usize = 12;
const BUF: usize = 2048;
const MAX_Q: usize = 64;

struct Queue {
    size: usize,
    desc: *mut u8,
    avail: *mut u8,
    used: *mut u8,
    last_used: u16,
    avail_idx: u16,
    bufs: *mut u8,
}

fn dma(size: usize) -> *mut u8 {
    unsafe { alloc_zeroed(Layout::from_size_align_unchecked(size, 4096)) }
}

impl Queue {
    fn new(io: u16, index: u16) -> Option<Queue> {
        outw(io + QUEUE_SEL, index);
        let hw = inw(io + QUEUE_SIZE) as usize;
        let q = Queue::alloc(hw)?;
        outl(io + QUEUE_ADDR, (q.desc as usize >> 12) as u32);
        Some(q)
    }

    fn alloc(hw: usize) -> Option<Queue> {
        if hw == 0 {
            return None;
        }
        let avail_off = 16 * hw;
        let used_off = (avail_off + 6 + 2 * hw + 4095) & !4095;
        let total = used_off + 6 + 8 * hw;
        let mem = dma(total);
        if mem.is_null() {
            return None;
        }
        let size = hw.min(MAX_Q);
        let bufs = dma(size * BUF);
        if bufs.is_null() {
            return None;
        }
        Some(Queue { size: hw, desc: mem, avail: unsafe { mem.add(avail_off) }, used: unsafe { mem.add(used_off) }, last_used: 0, avail_idx: 0, bufs })
    }

    fn buf(&self, i: usize) -> *mut u8 {
        unsafe { self.bufs.add(i * BUF) }
    }

    fn set_desc(&self, i: usize, addr: u64, len: u32, flags: u16) {
        unsafe {
            let d = self.desc.add(16 * i);
            write_volatile(d as *mut u64, addr);
            write_volatile(d.add(8) as *mut u32, len);
            write_volatile(d.add(12) as *mut u16, flags);
            write_volatile(d.add(14) as *mut u16, 0);
        }
    }

    fn push_avail(&mut self, desc: u16) {
        unsafe {
            let slot = (self.avail_idx as usize) % self.size;
            write_volatile(self.avail.add(4 + 2 * slot) as *mut u16, desc);
            fence(Ordering::SeqCst);
            self.avail_idx = self.avail_idx.wrapping_add(1);
            write_volatile(self.avail.add(2) as *mut u16, self.avail_idx);
            fence(Ordering::SeqCst);
        }
    }

    fn pop_used(&mut self) -> Option<(u16, u32)> {
        unsafe {
            fence(Ordering::SeqCst);
            let idx = read_volatile(self.used.add(2) as *const u16);
            if idx == self.last_used {
                return None;
            }
            let slot = (self.last_used as usize) % self.size;
            let e = self.used.add(4 + 8 * slot);
            let id = read_volatile(e as *const u32) as u16;
            let len = read_volatile(e.add(4) as *const u32);
            self.last_used = self.last_used.wrapping_add(1);
            Some((id, len))
        }
    }
}

enum Transport {
    Legacy(u16),
    Modern { common: usize, notify: usize, mult: usize, offs: [usize; 2], devcfg: usize },
}

fn r8(a: usize) -> u8 {
    unsafe { read_volatile(a as *const u8) }
}
fn r16(a: usize) -> u16 {
    unsafe { read_volatile(a as *const u16) }
}
fn w8(a: usize, v: u8) {
    unsafe { write_volatile(a as *mut u8, v) }
}
fn w16(a: usize, v: u16) {
    unsafe { write_volatile(a as *mut u16, v) }
}
fn w32(a: usize, v: u32) {
    unsafe { write_volatile(a as *mut u32, v) }
}
fn r32(a: usize) -> u32 {
    unsafe { read_volatile(a as *const u32) }
}
fn w64(a: usize, v: u64) {
    w32(a, v as u32);
    w32(a + 4, (v >> 32) as u32);
}

pub struct VirtioNet {
    t: Transport,
    hdr: usize,
    pub mac: [u8; 6],
    status_ok: bool,
    rx: Queue,
    tx: Queue,
    tx_free: Vec<u16>,
}

struct Caps {
    common: Option<(u8, u32)>,
    notify: Option<(u8, u32, u32)>,
    devcfg: Option<(u8, u32)>,
}

fn bar_base(d: &pci::Dev, bar: u8) -> Option<usize> {
    let off = 0x10 + bar * 4;
    let v = pci::read32(d, off);
    if v & 1 != 0 {
        return None;
    }
    let mut base = (v & !0xF) as u64;
    if v & 0x6 == 0x4 {
        base |= (pci::read32(d, off + 4) as u64) << 32;
    }
    if base == 0 || base >= 1 << 32 {
        return None;
    }
    Some(base as usize)
}

fn find_caps(d: &pci::Dev) -> Caps {
    let mut c = Caps { common: None, notify: None, devcfg: None };
    if pci::read32(d, 0x04) >> 16 & 0x10 == 0 {
        return c;
    }
    let mut p = (pci::read32(d, 0x34) & 0xFC) as u8;
    let mut guard = 0;
    while p != 0 && guard < 48 {
        let h = pci::read32(d, p);
        if h & 0xFF == 0x09 {
            let cfg_type = (h >> 24) as u8;
            let bar = (pci::read32(d, p + 4) & 0xFF) as u8;
            let off = pci::read32(d, p + 8);
            match cfg_type {
                1 => c.common = Some((bar, off)),
                2 => c.notify = Some((bar, off, pci::read32(d, p + 16))),
                4 => c.devcfg = Some((bar, off)),
                _ => {}
            }
        }
        p = (h >> 8 & 0xFC) as u8;
        guard += 1;
    }
    c
}

impl VirtioNet {
    pub fn probe() -> Option<VirtioNet> {
        if let Some(d) = pci::find(|d| d.vendor == 0x1AF4 && d.device == 0x1041) {
            return Self::probe_modern(d);
        }
        Self::probe_legacy()
    }

    fn probe_modern(d: pci::Dev) -> Option<VirtioNet> {
        pci::enable(&d);
        let caps = find_caps(&d);
        let (cb, co) = caps.common?;
        let (nb, no, mult) = caps.notify?;
        let (db, dof) = caps.devcfg?;
        let common = bar_base(&d, cb)? + co as usize;
        let notify = bar_base(&d, nb)? + no as usize;
        let devcfg = bar_base(&d, db)? + dof as usize;
        for a in [common, notify, devcfg] {
            kernel::arch::set_uncached(a);
        }
        w8(common + 0x14, 0);
        for _ in 0..1000 {
            if r8(common + 0x14) == 0 {
                break;
            }
        }
        w8(common + 0x14, 1);
        w8(common + 0x14, 3);
        w32(common, 0);
        let f_lo = r32(common + 4);
        w32(common, 1);
        let f_hi = r32(common + 4);
        if f_hi & 1 == 0 {
            return None;
        }
        let want_lo = f_lo & (F_MAC | F_STATUS);
        w32(common + 8, 0);
        w32(common + 0xC, want_lo);
        w32(common + 8, 1);
        w32(common + 0xC, 1);
        w8(common + 0x14, 0xB);
        if r8(common + 0x14) & 8 == 0 {
            w8(common + 0x14, 0x80);
            return None;
        }
        let mut qs: Vec<Queue> = Vec::new();
        let mut offs = [0usize; 2];
        for i in 0..2u16 {
            w16(common + 0x16, i);
            let hw = r16(common + 0x18) as usize;
            let q = Queue::alloc(hw)?;
            w64(common + 0x20, q.desc as u64);
            w64(common + 0x28, q.avail as u64);
            w64(common + 0x30, q.used as u64);
            offs[i as usize] = r16(common + 0x1E) as usize;
            w16(common + 0x1C, 1);
            qs.push(q);
        }
        let tx = qs.pop()?;
        let mut rx = qs.pop()?;
        let n = rx.size.min(MAX_Q);
        for i in 0..n {
            rx.set_desc(i, rx.buf(i) as u64, BUF as u32, 2);
            rx.push_avail(i as u16);
        }
        let mut mac = [0u8; 6];
        if want_lo & F_MAC != 0 {
            for (i, m) in mac.iter_mut().enumerate() {
                *m = r8(devcfg + i);
            }
        } else {
            mac = [0x52, 0x54, 0x00, 0x12, 0x34, 0x57];
        }
        w8(common + 0x14, 0xF);
        w16(notify + offs[0] * mult as usize, 0);
        let ntx = tx.size.min(MAX_Q);
        let tx_free = (0..ntx as u16).collect();
        Some(VirtioNet {
            t: Transport::Modern { common, notify, mult: mult as usize, offs, devcfg },
            hdr: MODERN_HDR,
            mac,
            status_ok: want_lo & F_STATUS != 0,
            rx,
            tx,
            tx_free,
        })
    }

    fn kick(&self, q: usize) {
        match &self.t {
            Transport::Legacy(io) => outw(io + QUEUE_NOTIFY, q as u16),
            Transport::Modern { notify, mult, offs, .. } => w16(notify + offs[q] * mult, q as u16),
        }
    }

    pub fn modern(&self) -> bool {
        matches!(self.t, Transport::Modern { .. })
    }

    fn probe_legacy() -> Option<VirtioNet> {
        let d = pci::find(|d| d.vendor == 0x1AF4 && d.device == 0x1000)?;
        pci::enable(&d);
        let bar = pci::read32(&d, 0x10);
        if bar & 1 == 0 {
            return None;
        }
        let io = (bar & !3) as u16;
        outb(io + STATUS, 0);
        outb(io + STATUS, 1);
        outb(io + STATUS, 3);
        let host = inl(io + HOST_FEATURES);
        let want = host & (F_MAC | F_STATUS);
        outl(io + GUEST_FEATURES, want);
        let mut rx = Queue::new(io, 0)?;
        let tx = Queue::new(io, 1)?;
        let n = rx.size.min(MAX_Q);
        for i in 0..n {
            rx.set_desc(i, rx.buf(i) as u64, BUF as u32, 2);
            rx.push_avail(i as u16);
        }
        let mut mac = [0u8; 6];
        if want & F_MAC != 0 {
            for (i, m) in mac.iter_mut().enumerate() {
                *m = inb(io + CONFIG + i as u16);
            }
        } else {
            mac = [0x52, 0x54, 0x00, 0x12, 0x34, 0x57];
        }
        outb(io + STATUS, 7);
        outw(io + QUEUE_NOTIFY, 0);
        let ntx = tx.size.min(MAX_Q);
        let tx_free = (0..ntx as u16).collect();
        Some(VirtioNet { t: Transport::Legacy(io), hdr: LEGACY_HDR, mac, status_ok: want & F_STATUS != 0, rx, tx, tx_free })
    }

    pub fn link_up(&self) -> bool {
        if !self.status_ok {
            return true;
        }
        match &self.t {
            Transport::Legacy(io) => inw(io + CONFIG + 6) & 1 != 0,
            Transport::Modern { devcfg, .. } => r16(devcfg + 6) & 1 != 0,
        }
    }

    pub fn recv(&mut self) -> Option<Vec<u8>> {
        let (id, len) = self.rx.pop_used()?;
        let len = len as usize;
        let hdr = self.hdr;
        let pkt = if len > hdr && len <= BUF {
            Some(unsafe { core::slice::from_raw_parts(self.rx.buf(id as usize).add(hdr), len - hdr).to_vec() })
        } else {
            None
        };
        self.rx.push_avail(id);
        self.kick(0);
        pkt.or_else(|| Some(Vec::new())).filter(|p| !p.is_empty())
    }

    fn reclaim(&mut self) {
        while let Some((id, _)) = self.tx.pop_used() {
            self.tx_free.push(id);
        }
    }

    pub fn send(&mut self, data: &[u8]) {
        self.reclaim();
        let Some(id) = self.tx_free.pop() else { return };
        let hdr = self.hdr;
        let len = data.len().min(BUF - hdr);
        unsafe {
            let b = self.tx.buf(id as usize);
            core::ptr::write_bytes(b, 0, hdr);
            core::ptr::copy_nonoverlapping(data.as_ptr(), b.add(hdr), len);
        }
        self.tx.set_desc(id as usize, self.tx.buf(id as usize) as u64, (hdr + len) as u32, 0);
        self.tx.push_avail(id);
        self.kick(1);
    }
}
