use alloc::alloc::{alloc_zeroed, Layout};
use alloc::vec::Vec;
use kernel::arch::{inb, inl, inw, outb, outl, outw};
use kernel::drivers::pci;

const IDR0: u16 = 0x00;
const TSD0: u16 = 0x10;
const TSAD0: u16 = 0x20;
const RBSTART: u16 = 0x30;
const CR: u16 = 0x37;
const CAPR: u16 = 0x38;
const IMR: u16 = 0x3C;
const ISR: u16 = 0x3E;
const TCR: u16 = 0x40;
const RCR: u16 = 0x44;
const CONFIG1: u16 = 0x52;
const MSR: u16 = 0x58;

const RX_LEN: usize = 8192;
const RX_ALLOC: usize = RX_LEN + 16 + 2048;
const TX_BUF: usize = 2048;

pub struct Rtl8139 {
    io: u16,
    pub mac: [u8; 6],
    rx: *mut u8,
    tx: [*mut u8; 4],
    tx_used: [bool; 4],
    tx_cur: usize,
    rx_off: usize,
}

fn dma(size: usize) -> *mut u8 {
    unsafe { alloc_zeroed(Layout::from_size_align_unchecked(size, 4096)) }
}

impl Rtl8139 {
    pub fn probe() -> Option<Rtl8139> {
        let d = pci::find(|d| d.vendor == 0x10EC && d.device == 0x8139)?;
        pci::enable(&d);
        let bar = pci::read32(&d, 0x10);
        if bar & 1 == 0 {
            return None;
        }
        let io = (bar & !3) as u16;
        outb(io + CONFIG1, 0);
        outb(io + CR, 0x10);
        for _ in 0..1_000_000 {
            if inb(io + CR) & 0x10 == 0 {
                break;
            }
        }
        let rx = dma(RX_ALLOC);
        let tx = [dma(TX_BUF), dma(TX_BUF), dma(TX_BUF), dma(TX_BUF)];
        if rx.is_null() || tx.iter().any(|t| t.is_null()) {
            return None;
        }
        let mut mac = [0u8; 6];
        for (i, m) in mac.iter_mut().enumerate() {
            *m = inb(io + IDR0 + i as u16);
        }
        outl(io + RBSTART, rx as u32);
        outw(io + IMR, 0);
        outw(io + ISR, 0xFFFF);
        outl(io + RCR, 0x0F | (1 << 7));
        outl(io + TCR, 0x0300_0700);
        outb(io + CR, 0x0C);
        Some(Rtl8139 { io, mac, rx, tx, tx_used: [false; 4], tx_cur: 0, rx_off: 0 })
    }

    pub fn link_up(&self) -> bool {
        inb(self.io + MSR) & 4 == 0
    }

    pub fn recv(&mut self) -> Option<Vec<u8>> {
        if inb(self.io + CR) & 1 != 0 {
            return None;
        }
        unsafe {
            let h = self.rx.add(self.rx_off);
            let status = u16::from_le_bytes([*h, *h.add(1)]);
            let len = u16::from_le_bytes([*h.add(2), *h.add(3)]) as usize;
            let ok = status & 1 != 0 && len >= 4 && len <= 1518 + 4;
            let pkt = if ok { Some(core::slice::from_raw_parts(h.add(4), len - 4).to_vec()) } else { None };
            if !ok {
                outb(self.io + CR, 0x04);
                outb(self.io + CR, 0x0C);
                outl(self.io + RBSTART, self.rx as u32);
                outl(self.io + RCR, 0x0F | (1 << 7));
                self.rx_off = 0;
                outw(self.io + CAPR, 0xFFF0);
                return None;
            }
            self.rx_off = (self.rx_off + len + 4 + 3) & !3;
            self.rx_off %= RX_LEN;
            outw(self.io + CAPR, (self.rx_off as u16).wrapping_sub(16));
            outw(self.io + ISR, 0xFFFF);
            pkt
        }
    }

    pub fn send(&mut self, data: &[u8]) {
        let i = self.tx_cur;
        if self.tx_used[i] {
            let mut done = false;
            for _ in 0..200_000 {
                if inl(self.io + TSD0 + 4 * i as u16) & (1 << 13) != 0 {
                    done = true;
                    break;
                }
            }
            if !done {
                return;
            }
        }
        let len = data.len().min(TX_BUF).max(60);
        unsafe {
            core::ptr::write_bytes(self.tx[i], 0, len);
            core::ptr::copy_nonoverlapping(data.as_ptr(), self.tx[i], data.len().min(TX_BUF));
        }
        outl(self.io + TSAD0 + 4 * i as u16, self.tx[i] as u32);
        outl(self.io + TSD0 + 4 * i as u16, len as u32);
        self.tx_used[i] = true;
        self.tx_cur = (i + 1) % 4;
    }
}
