use crate::arch::outb;
use core::sync::atomic::{AtomicU64, Ordering};

static TICKS: AtomicU64 = AtomicU64::new(0);
pub const HZ: u32 = 1000;

pub fn init() {
    let div = 1_193_182 / HZ;
    outb(0x43, 0x34);
    outb(0x40, (div & 0xff) as u8);
    outb(0x40, (div >> 8) as u8);
}

pub fn on_tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

pub fn ms() -> u64 {
    TICKS.load(Ordering::Relaxed)
}
