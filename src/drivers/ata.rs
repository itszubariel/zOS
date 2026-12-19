use crate::arch::{inb, inw, outb, outw};

const DATA: u16 = 0x1F0;
const SECTORS: u16 = 0x1F2;
const LBA0: u16 = 0x1F3;
const LBA1: u16 = 0x1F4;
const LBA2: u16 = 0x1F5;
const DRIVE: u16 = 0x1F6;
const CMD: u16 = 0x1F7;

static mut SECTOR_COUNT: u32 = 0;

fn wait_ready() -> bool {
    for _ in 0..1_000_000 {
        let s = inb(CMD);
        if s & 0x80 == 0 {
            return s & 0x01 == 0;
        }
    }
    false
}
fn wait_drq() -> bool {
    for _ in 0..1_000_000 {
        let s = inb(CMD);
        if s & 0x01 != 0 {
            return false;
        }
        if s & 0x80 == 0 && s & 0x08 != 0 {
            return true;
        }
    }
    false
}

pub fn init() -> bool {
    if inb(CMD) == 0xFF {
        return false;
    }
    outb(DRIVE, 0xA0);
    outb(SECTORS, 0);
    outb(LBA0, 0);
    outb(LBA1, 0);
    outb(LBA2, 0);
    outb(CMD, 0xEC);
    if inb(CMD) == 0 {
        return false;
    }
    if !wait_ready() || inb(LBA1) != 0 || inb(LBA2) != 0 {
        return false;
    }
    if !wait_drq() {
        return false;
    }
    let mut id = [0u16; 256];
    for w in id.iter_mut() {
        *w = inw(DATA);
    }
    unsafe { SECTOR_COUNT = id[60] as u32 | ((id[61] as u32) << 16) };
    unsafe { SECTOR_COUNT > 0 }
}

pub fn sectors() -> u32 {
    unsafe { SECTOR_COUNT }
}

fn setup(lba: u32) {
    outb(DRIVE, 0xE0 | ((lba >> 24) & 0x0F) as u8);
    outb(SECTORS, 1);
    outb(LBA0, lba as u8);
    outb(LBA1, (lba >> 8) as u8);
    outb(LBA2, (lba >> 16) as u8);
}

pub fn read(lba: u32, buf: &mut [u8; 512]) -> bool {
    if lba >= sectors() || !wait_ready() {
        return false;
    }
    setup(lba);
    outb(CMD, 0x20);
    if !wait_drq() {
        return false;
    }
    for i in 0..256 {
        let w = inw(DATA);
        buf[i * 2] = w as u8;
        buf[i * 2 + 1] = (w >> 8) as u8;
    }
    true
}

pub fn write(lba: u32, buf: &[u8; 512]) -> bool {
    if lba >= sectors() || !wait_ready() {
        return false;
    }
    setup(lba);
    outb(CMD, 0x30);
    if !wait_drq() {
        return false;
    }
    for i in 0..256 {
        outw(DATA, buf[i * 2] as u16 | ((buf[i * 2 + 1] as u16) << 8));
    }
    outb(CMD, 0xE7);
    wait_ready()
}
