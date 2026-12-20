use kernel::drivers::pci;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;

const NRX: usize = 64;
const NTX: usize = 32;
const BUF: usize = 2048;

const CTRL: usize = 0x0000;
const STATUS: usize = 0x0008;
const EERD: usize = 0x0014;
const ICR: usize = 0x00C0;
const IMC: usize = 0x00D8;
const RCTL: usize = 0x0100;
const TCTL: usize = 0x0400;
const TIPG: usize = 0x0410;
const RDBAL: usize = 0x2800;
const RDBAH: usize = 0x2804;
const RDLEN: usize = 0x2808;
const RDH: usize = 0x2810;
const RDT: usize = 0x2818;
const TDBAL: usize = 0x3800;
const TDBAH: usize = 0x3804;
const TDLEN: usize = 0x3808;
const TDH: usize = 0x3810;
const TDT: usize = 0x3818;
const MTA: usize = 0x5200;
const RAL0: usize = 0x5400;
const RAH0: usize = 0x5404;

#[repr(C)]
#[derive(Clone, Copy)]
struct RxDesc {
    addr: u64,
    len: u16,
    csum: u16,
    status: u8,
    err: u8,
    special: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct TxDesc {
    addr: u64,
    len: u16,
    cso: u8,
    cmd: u8,
    status: u8,
    css: u8,
    special: u16,
}
#[repr(C, align(16))]
struct Rings {
    rx: [RxDesc; NRX],
    tx: [TxDesc; NTX],
}
#[repr(C, align(16))]
struct Bufs {
    rx: [[u8; BUF]; NRX],
    tx: [[u8; BUF]; NTX],
}

static mut RINGS: Rings = Rings {
    rx: [RxDesc { addr: 0, len: 0, csum: 0, status: 0, err: 0, special: 0 }; NRX],
    tx: [TxDesc { addr: 0, len: 0, cso: 0, cmd: 0, status: 0, css: 0, special: 0 }; NTX],
};
static mut BUFS: Bufs = Bufs { rx: [[0; BUF]; NRX], tx: [[0; BUF]; NTX] };

const IDS: &[u16] = &[0x100E, 0x100F, 0x1004, 0x1008, 0x1010, 0x1011, 0x1015, 0x1019, 0x101E, 0x10D3, 0x10EA, 0x153A, 0x1502, 0x1503, 0x150C];

pub struct E1000 {
    base: usize,
    pub mac: [u8; 6],
    rx_cur: usize,
    tx_cur: usize,
}

impl E1000 {
    fn r(&self, off: usize) -> u32 {
        unsafe { read_volatile((self.base + off) as *const u32) }
    }
    fn w(&self, off: usize, v: u32) {
        unsafe { write_volatile((self.base + off) as *mut u32, v) }
    }

    pub fn probe() -> Option<E1000> {
        let d = pci::find(|d| d.vendor == 0x8086 && IDS.contains(&d.device))?;
        pci::enable(&d);
        let bar0 = pci::read32(&d, 0x10);
        if bar0 & 1 != 0 {
            return None;
        }
        let base = (bar0 & !0xF) as usize;
        if base == 0 {
            return None;
        }
        kernel::arch::set_uncached(base);
        let mut n = E1000 { base, mac: [0; 6], rx_cur: 0, tx_cur: 0 };
        n.init();
        Some(n)
    }

    fn eeprom(&self, word: u32) -> u16 {
        self.w(EERD, (word << 8) | 1);
        for _ in 0..100_000 {
            let v = self.r(EERD);
            if v & 0x10 != 0 {
                return (v >> 16) as u16;
            }
        }
        0
    }

    fn init(&mut self) {
        self.w(CTRL, self.r(CTRL) | (1 << 26));
        for _ in 0..200_000 {
            if self.r(CTRL) & (1 << 26) == 0 {
                break;
            }
        }
        self.w(IMC, 0xFFFF_FFFF);
        let _ = self.r(ICR);
        self.w(CTRL, self.r(CTRL) | (1 << 6) | (1 << 5));

        let (ral, rah) = (self.r(RAL0), self.r(RAH0));
        if ral == 0 && rah & 0xFFFF == 0 {
            for i in 0..3u32 {
                let w = self.eeprom(i);
                self.mac[i as usize * 2] = w as u8;
                self.mac[i as usize * 2 + 1] = (w >> 8) as u8;
            }
            let lo = u32::from_le_bytes([self.mac[0], self.mac[1], self.mac[2], self.mac[3]]);
            let hi = u16::from_le_bytes([self.mac[4], self.mac[5]]) as u32 | (1 << 31);
            self.w(RAL0, lo);
            self.w(RAH0, hi);
        } else {
            self.mac = [ral as u8, (ral >> 8) as u8, (ral >> 16) as u8, (ral >> 24) as u8, rah as u8, (rah >> 8) as u8];
        }
        for i in 0..128 {
            self.w(MTA + i * 4, 0);
        }

        unsafe {
            let rings = &raw mut RINGS;
            let bufs = &raw mut BUFS;
            for i in 0..NRX {
                (*rings).rx[i].addr = (&raw const (*bufs).rx[i]) as u64;
                (*rings).rx[i].status = 0;
            }
            for i in 0..NTX {
                (*rings).tx[i].addr = (&raw const (*bufs).tx[i]) as u64;
                (*rings).tx[i].status = 1;
            }
            let rx = (&raw const (*rings).rx) as u64;
            let tx = (&raw const (*rings).tx) as u64;
            self.w(RDBAL, rx as u32);
            self.w(RDBAH, (rx >> 32) as u32);
            self.w(RDLEN, (NRX * 16) as u32);
            self.w(RDH, 0);
            self.w(RDT, (NRX - 1) as u32);
            self.w(TDBAL, tx as u32);
            self.w(TDBAH, (tx >> 32) as u32);
            self.w(TDLEN, (NTX * 16) as u32);
            self.w(TDH, 0);
            self.w(TDT, 0);
        }
        self.w(RCTL, (1 << 1) | (1 << 4) | (1 << 15) | (1 << 26));
        self.w(TCTL, (1 << 1) | (1 << 3) | (0x0F << 4) | (0x40 << 12));
        self.w(TIPG, 0x0060_200A);
    }

    pub fn link_up(&self) -> bool {
        self.r(STATUS) & 2 != 0
    }
}

pub struct RxTok(Vec<u8>);

impl RxTok {
    pub fn into_inner(self) -> Vec<u8> {
        self.0
    }
}

pub struct TxTok(*mut E1000);

impl RxToken for RxTok {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}
impl TxToken for TxTok {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let d = unsafe { &mut *self.0 };
        let len = len.min(BUF);
        let i = d.tx_cur;
        unsafe {
            let bufs = &raw mut BUFS;
            let rings = &raw mut RINGS;
            let txb = (&raw mut (*bufs).tx[i]) as *mut u8;
            let r = f(core::slice::from_raw_parts_mut(txb, len));
            let desc = &raw mut (*rings).tx[i];
            write_volatile(&raw mut (*desc).len, len as u16);
            write_volatile(&raw mut (*desc).cmd, 0x0B);
            write_volatile(&raw mut (*desc).status, 0);
            d.tx_cur = (i + 1) % NTX;
            fence(Ordering::SeqCst);
            d.w(TDT, d.tx_cur as u32);
            r
        }
    }
}

impl Device for E1000 {
    type RxToken<'a> = RxTok;
    type TxToken<'a> = TxTok;

    fn receive(&mut self, _t: Instant) -> Option<(RxTok, TxTok)> {
        unsafe {
            let desc = &raw mut (*(&raw mut RINGS)).rx[self.rx_cur];
            if read_volatile(&raw const (*desc).status) & 1 == 0 {
                return None;
            }
            fence(Ordering::SeqCst);
            let len = (read_volatile(&raw const (*desc).len) as usize).min(BUF);
            let pkt = (&raw const (*(&raw const BUFS)).rx[self.rx_cur]) as *const u8;
            let v = core::slice::from_raw_parts(pkt, len).to_vec();
            write_volatile(&raw mut (*desc).status, 0);
            fence(Ordering::SeqCst);
            self.w(RDT, self.rx_cur as u32);
            self.rx_cur = (self.rx_cur + 1) % NRX;
            Some((RxTok(v), TxTok(self as *mut E1000)))
        }
    }

    fn transmit(&mut self, _t: Instant) -> Option<TxTok> {
        unsafe {
            let desc = &raw const (*(&raw const RINGS)).tx[self.tx_cur];
            if read_volatile(&raw const (*desc).status) & 1 == 0 {
                return None;
            }
        }
        Some(TxTok(self as *mut E1000))
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut c = DeviceCapabilities::default();
        c.medium = Medium::Ethernet;
        c.max_transmission_unit = 1514;
        c.max_burst_size = Some(1);
        c
    }
}
