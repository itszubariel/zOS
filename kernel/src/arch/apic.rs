use core::arch::asm;
use core::ptr::{read_volatile, write_volatile};

const ID: usize = 0x20;
const SVR: usize = 0xF0;
const ICR_LO: usize = 0x300;
const ICR_HI: usize = 0x310;
const LINT0: usize = 0x350;
const LINT1: usize = 0x360;

static mut BASE: usize = 0;

fn rdmsr(msr: u32) -> u64 {
    let (lo, hi): (u32, u32);
    unsafe { asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi, options(nomem, nostack)) };
    ((hi as u64) << 32) | lo as u64
}

fn wrmsr(msr: u32, v: u64) {
    unsafe { asm!("wrmsr", in("ecx") msr, in("eax") v as u32, in("edx") (v >> 32) as u32, options(nomem, nostack)) };
}

pub fn present() -> bool {
    let r = unsafe { core::arch::x86_64::__cpuid(1) };
    r.edx & (1 << 9) != 0
}

pub fn init(base: usize) {
    unsafe { BASE = base };
    super::set_uncached(base);
    let m = rdmsr(0x1B);
    wrmsr(0x1B, (m & 0xFFFF_FFFF_FFFF_F000 & !(1 << 10)) | (base as u64 & 0xFFFF_F000) | (1 << 11));
    enable();
}

pub fn enable() {
    w(SVR, 0x100 | 0x2F);
    w(LINT0, 0x700);
    w(LINT1, 0x400);
}

fn r(off: usize) -> u32 {
    unsafe { read_volatile((BASE + off) as *const u32) }
}

fn w(off: usize, v: u32) {
    unsafe { write_volatile((BASE + off) as *mut u32, v) }
}

pub fn id() -> u8 {
    (r(ID) >> 24) as u8
}

fn wait_idle() {
    for _ in 0..1_000_000 {
        if r(ICR_LO) & (1 << 12) == 0 {
            return;
        }
        core::hint::spin_loop();
    }
}

pub fn send_init(target: u8) {
    w(ICR_HI, (target as u32) << 24);
    w(ICR_LO, 0x4500);
    wait_idle();
}

pub fn send_sipi(target: u8, page: u8) {
    w(ICR_HI, (target as u32) << 24);
    w(ICR_LO, 0x4600 | page as u32);
    wait_idle();
}
