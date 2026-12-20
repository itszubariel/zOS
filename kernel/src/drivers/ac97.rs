use crate::arch::{inb, inl, inw, outb, outl, outw};
use crate::drivers::pci;
use alloc::alloc::{alloc_zeroed, Layout};
use alloc::vec::Vec;

const NAM_RESET: u16 = 0x00;
const NAM_MASTER: u16 = 0x02;
const NAM_PCM: u16 = 0x18;

const PO_BDBAR: u16 = 0x10;
const PO_CIV: u16 = 0x14;
const PO_LVI: u16 = 0x15;
const PO_SR: u16 = 0x16;
const PO_CR: u16 = 0x1B;
const GLOB_CNT: u16 = 0x2C;
const GLOB_STA: u16 = 0x30;

const ENTRIES: usize = 32;
const BUF_SAMPLES: usize = 8192;

pub struct Ac97 {
    nam: u16,
    nabm: u16,
    bdl: *mut u8,
    bufs: *mut i16,
    filled: u32,
    consumed: u32,
    last_civ: u8,
    running: bool,
    queue: Vec<i16>,
    pos: usize,
    pub volume: u8,
}

static mut DEV: Option<Ac97> = None;

fn dma(size: usize) -> *mut u8 {
    unsafe { alloc_zeroed(Layout::from_size_align_unchecked(size, 4096)) }
}

pub fn init() -> bool {
    let Some(d) = pci::find(|d| d.vendor == 0x8086 && matches!(d.device, 0x2415 | 0x2425 | 0x2445 | 0x2485 | 0x24C5 | 0x266E | 0x27DE | 0x7195)) else {
        return false;
    };
    pci::enable(&d);
    let (b0, b1) = (pci::read32(&d, 0x10), pci::read32(&d, 0x14));
    if b0 & 1 == 0 || b1 & 1 == 0 {
        return false;
    }
    let (nam, nabm) = ((b0 & !3) as u16, (b1 & !3) as u16);
    outl(nabm + GLOB_CNT, 0x02);
    let mut ready = false;
    for _ in 0..2_000_000 {
        if inl(nabm + GLOB_STA) & (1 << 8) != 0 {
            ready = true;
            break;
        }
    }
    if !ready {
        return false;
    }
    outw(nam + NAM_RESET, 0);
    let bdl = dma(ENTRIES * 8);
    let bufs = dma(ENTRIES * BUF_SAMPLES * 2) as *mut i16;
    if bdl.is_null() || bufs.is_null() {
        return false;
    }
    let mut dev = Ac97 { nam, nabm, bdl, bufs, filled: 0, consumed: 0, last_civ: 0, running: false, queue: Vec::new(), pos: 0, volume: 80 };
    dev.set_volume(80);
    unsafe { DEV = Some(dev) };
    true
}

pub fn dev() -> Option<&'static mut Ac97> {
    unsafe { (*(&raw mut DEV)).as_mut() }
}

impl Ac97 {
    pub fn set_volume(&mut self, pct: u8) {
        let pct = pct.min(100);
        self.volume = pct;
        let att = ((100 - pct as u16) * 31 / 100) as u16;
        let v = if pct == 0 { 0x8000 } else { (att << 8) | att };
        outw(self.nam + NAM_MASTER, v);
        outw(self.nam + NAM_PCM, if pct == 0 { 0x8000 } else { 0x0808 });
    }

