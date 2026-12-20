use crate::arch::{inl, outl};

#[derive(Clone, Copy, Debug)]
pub struct Dev {
    pub bus: u8,
    pub slot: u8,
    pub func: u8,
    pub vendor: u16,
    pub device: u16,
    pub class: u8,
    pub subclass: u8,
}

fn addr(bus: u8, slot: u8, func: u8, off: u8) -> u32 {
    0x8000_0000 | (bus as u32) << 16 | (slot as u32) << 11 | (func as u32) << 8 | (off as u32 & 0xFC)
}

pub fn read32(d: &Dev, off: u8) -> u32 {
    outl(0xCF8, addr(d.bus, d.slot, d.func, off));
    inl(0xCFC)
}
pub fn write32(d: &Dev, off: u8, v: u32) {
    outl(0xCF8, addr(d.bus, d.slot, d.func, off));
    outl(0xCFC, v);
}

pub fn enable(d: &Dev) {
    let cmd = read32(d, 0x04);
    write32(d, 0x04, (cmd | 0x7) & 0xFFFF);
}

pub fn find(pred: impl Fn(&Dev) -> bool) -> Option<Dev> {
    for bus in 0..=255u8 {
        for slot in 0..32u8 {
            let probe = Dev { bus, slot, func: 0, vendor: 0, device: 0, class: 0, subclass: 0 };
            let id = read32(&probe, 0);
            if id & 0xFFFF == 0xFFFF {
                continue;
            }
            let multi = read32(&probe, 0x0C) >> 16 & 0x80 != 0;
            for func in 0..(if multi { 8 } else { 1 }) {
                let mut d = probe;
                d.func = func;
                let id = read32(&d, 0);
                if id & 0xFFFF == 0xFFFF {
                    continue;
                }
                let cls = read32(&d, 8);
                d.vendor = id as u16;
                d.device = (id >> 16) as u16;
                d.class = (cls >> 24) as u8;
                d.subclass = (cls >> 16) as u8;
                if pred(&d) {
                    return Some(d);
                }
            }
        }
    }
    None
}
