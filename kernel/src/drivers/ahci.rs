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

fn issue(port: &mut Port, cmd: u8, lba: u64, count: u16, write: bool, len: usize) -> bool {
    let p = port.regs;
    unsafe {
        let h = port.clb as *mut u32;
        h.write(5 | ((write as u32) << 6) | (1 << 16));
        h.add(1).write(0);
        h.add(2).write(port.table as u32);
        h.add(3).write(0);
        core::ptr::write_bytes(port.table, 0, 0x90);
        let f = port.table;
        f.write(0x27);
        f.add(1).write(0x80);
        f.add(2).write(cmd);
        f.add(4).write(lba as u8);
        f.add(5).write((lba >> 8) as u8);
        f.add(6).write((lba >> 16) as u8);
        f.add(7).write(1 << 6);
        f.add(8).write((lba >> 24) as u8);
        f.add(9).write((lba >> 32) as u8);
        f.add(10).write((lba >> 40) as u8);
        f.add(12).write(count as u8);
        f.add(13).write((count >> 8) as u8);
        let prd = port.table.add(0x80) as *mut u32;
        prd.write(port.bounce as u32);
        prd.add(1).write(0);
        prd.add(2).write(0);
        prd.add(3).write((len as u32 - 1) | (1 << 31));
    }
    if !wait(|| r32(p + 0x20) & ((1 << 7) | (1 << 3)) == 0, 1000) {
        return false;
    }
    w32(p + 0x10, 0xFFFF_FFFF);
    w32(p + 0x38, 1);
    let ok = wait(|| r32(p + 0x38) & 1 == 0 || r32(p + 0x10) & (1 << 30) != 0, 5000);
    ok && r32(p + 0x38) & 1 == 0 && r32(p + 0x20) & 1 == 0 && r32(p + 0x10) & (1 << 30) == 0
}

pub fn probe() -> Vec<Found> {
    let mut out = Vec::new();
    let Some(d) = pci::find(|d| d.class == 0x01 && d.subclass == 0x06 && pci::read32(d, 8) >> 8 & 0xFF == 0x01) else {
        return out;
    };
    pci::enable(&d);
    let abar = (pci::read32(&d, 0x24) & !0xF) as usize;
    if abar == 0 {
        return out;
    }
    arch::set_uncached(abar);
    arch::set_uncached(abar + 0x20_0000);
    let ports = unsafe { &mut *(&raw mut PORTS) };
    ports.clear();
    w32(abar + 4, r32(abar + 4) | (1 << 31));
    let implemented = r32(abar + 0x0C);
    for n in 0..32 {
        if implemented & (1 << n) == 0 {
            continue;
        }
        let p = abar + 0x100 + 0x80 * n;
        let ssts = r32(p + 0x28);
        if ssts & 0xF != 3 || (ssts >> 8) & 0xF != 1 || r32(p + 0x24) != 0x0000_0101 {
            continue;
        }
        if !stop(p) {
            continue;
        }
        let clb = dma(1024, 1024);
        let fb = dma(256, 256);
        let table = dma(0x80 + 16, 128);
        let bounce = dma(BOUNCE, 4096);
        w32(p, clb as u32);
        w32(p + 4, 0);
        w32(p + 8, fb as u32);
        w32(p + 0xC, 0);
        w32(p + 0x30, 0xFFFF_FFFF);
        w32(p + 0x10, 0xFFFF_FFFF);
        w32(p + 0x14, 0);
        w32(p + 0x18, r32(p + 0x18) | (1 << 4));
        w32(p + 0x18, r32(p + 0x18) | 1);
        let mut port = Port { regs: p, clb, table, bounce };
        if !issue(&mut port, 0xEC, 0, 0, false, 512) {
            continue;
        }
        let w: Vec<u16> = (0..256).map(|i| unsafe { u16::from_le_bytes([*bounce.add(i * 2), *bounce.add(i * 2 + 1)]) }).collect();
        let lba48 = w[83] & (1 << 10) != 0;
        let sectors = if lba48 {
            w[100] as u64 | (w[101] as u64) << 16 | (w[102] as u64) << 32 | (w[103] as u64) << 48
        } else {
            w[60] as u64 | (w[61] as u64) << 16
        };
        let logical_big = w[106] & (1 << 12) != 0 && (w[117] as u32 | (w[118] as u32) << 16) > 256;
        if sectors == 0 || logical_big {
            continue;
        }
        let mut model = String::new();
        for i in 27..47 {
            model.push((w[i] >> 8) as u8 as char);
            model.push(w[i] as u8 as char);
        }
        ports.push(port);
        out.push(Found { model: model.trim().into(), sectors });
    }
    out
}

fn port(i: usize) -> Option<&'static mut Port> {
    unsafe { (&mut *(&raw mut PORTS)).get_mut(i) }
}

pub fn read(i: usize, lba: u64, buf: &mut [u8]) -> bool {
    let Some(p) = port(i) else { return false };
    let mut done = 0;
    while done < buf.len() {
        let n = (buf.len() - done).min(BOUNCE);
        if !issue(p, 0x25, lba + (done / 512) as u64, (n / 512) as u16, false, n) {
            return false;
        }
        unsafe { core::ptr::copy_nonoverlapping(p.bounce, buf.as_mut_ptr().add(done), n) };
        done += n;
    }
    true
}

pub fn write(i: usize, lba: u64, buf: &[u8]) -> bool {
    let Some(p) = port(i) else { return false };
    let mut done = 0;
    while done < buf.len() {
        let n = (buf.len() - done).min(BOUNCE);
        unsafe { core::ptr::copy_nonoverlapping(buf.as_ptr().add(done), p.bounce, n) };
        if !issue(p, 0x35, lba + (done / 512) as u64, (n / 512) as u16, true, n) {
            return false;
        }
        done += n;
    }
    true
}
