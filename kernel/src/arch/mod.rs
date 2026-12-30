pub mod acpi;
pub mod apic;
pub mod gdt;
pub mod idt;
pub mod pic;
pub mod smp;

use core::arch::asm;

#[inline]
pub fn outb(port: u16, v: u8) {
    unsafe { asm!("out dx, al", in("dx") port, in("al") v, options(nomem, nostack, preserves_flags)) }
}
#[inline]
pub fn inb(port: u16) -> u8 {
    let v: u8;
    unsafe { asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags)) }
    v
}
#[inline]
pub fn outw(port: u16, v: u16) {
    unsafe { asm!("out dx, ax", in("dx") port, in("ax") v, options(nomem, nostack, preserves_flags)) }
}
#[inline]
pub fn inw(port: u16) -> u16 {
    let v: u16;
    unsafe { asm!("in ax, dx", out("ax") v, in("dx") port, options(nomem, nostack, preserves_flags)) }
    v
}

#[inline]
pub fn outl(port: u16, v: u32) {
    unsafe { asm!("out dx, eax", in("dx") port, in("eax") v, options(nomem, nostack, preserves_flags)) }
}
#[inline]
pub fn inl(port: u16) -> u32 {
    let v: u32;
    unsafe { asm!("in eax, dx", out("eax") v, in("dx") port, options(nomem, nostack, preserves_flags)) }
    v
}

pub fn set_uncached(addr: usize) {
    unsafe {
        let cr3: usize;
        asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack));
        let pml4 = cr3 as *const u64;
        let pdpt = (*pml4 & !0xfff) as *const u64;
        let pdpte = *pdpt.add((addr >> 30) & 0x1ff);
        let pd = (pdpte & !0xfff) as *mut u64;
        let e = pd.add((addr >> 21) & 0x1ff);
        *e |= (1 << 3) | (1 << 4);
        asm!("mov rax, cr3", "mov cr3, rax", out("rax") _, options(nostack));
    }
}

#[derive(Clone, Copy, Default)]
pub struct Protections {
    pub nx: bool,
    pub smep: bool,
    pub smap: bool,
}

static mut PROT: Protections = Protections { nx: false, smep: false, smap: false };

pub fn protections() -> Protections {
    unsafe { PROT }
}

pub fn enable_protections() -> Protections {
    unsafe {
        let max = core::arch::x86_64::__cpuid(0).eax;
        let ext = core::arch::x86_64::__cpuid(0x8000_0000).eax;
        let mut p = Protections::default();
        if ext >= 0x8000_0001 && core::arch::x86_64::__cpuid(0x8000_0001).edx & (1 << 20) != 0 {
            let (lo, hi): (u32, u32);
            asm!("rdmsr", in("ecx") 0xC000_0080u32, out("eax") lo, out("edx") hi, options(nomem, nostack));
            asm!("wrmsr", in("ecx") 0xC000_0080u32, in("eax") lo | (1 << 11), in("edx") hi, options(nomem, nostack));
            p.nx = true;
        }
        if max >= 7 {
            let b = core::arch::x86_64::__cpuid_count(7, 0).ebx;
            let mut cr4: u64;
            asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack));
            if b & (1 << 7) != 0 {
                cr4 |= 1 << 20;
                p.smep = true;
            }
            if b & (1 << 20) != 0 {
                cr4 |= 1 << 21;
                p.smap = true;
            }
            asm!("mov cr4, {}", in(reg) cr4, options(nomem, nostack));
            let back: u64;
            asm!("mov {}, cr4", out(reg) back, options(nomem, nostack));
            p.smep = back & (1 << 20) != 0;
            p.smap = back & (1 << 21) != 0;
        }
        PROT = p;
        p
    }
}

#[inline]
pub fn rdtsc() -> u64 {
    unsafe { core::arch::x86_64::_rdtsc() }
}

#[inline]
pub fn wait_for_interrupt() {
    unsafe { asm!("sti", "hlt", options(nomem, nostack)) }
}
#[inline]
pub fn cli() {
    unsafe { asm!("cli", options(nomem, nostack)) }
}

pub fn reboot() -> ! {
    cli();
    for _ in 0..100000 {
        if inb(0x64) & 2 == 0 {
            break;
        }
    }
    outb(0x64, 0xFE);
    loop {
        unsafe { asm!("hlt") }
    }
}

pub fn shutdown() -> ! {
    cli();
    outw(0x604, 0x2000);
    outw(0xB004, 0x2000);
    outw(0x4004, 0x3400);
    loop {
        unsafe { asm!("hlt") }
    }
}

pub struct CpuInfo {
    pub vendor: [u8; 12],
    pub brand: [u8; 48],
}

pub fn cpu_info() -> CpuInfo {
    use core::arch::x86_64::__cpuid;
    let mut vendor = [0u8; 12];
    let mut brand = [0u8; 48];
    unsafe {
        let r = __cpuid(0);
        vendor[0..4].copy_from_slice(&r.ebx.to_le_bytes());
        vendor[4..8].copy_from_slice(&r.edx.to_le_bytes());
        vendor[8..12].copy_from_slice(&r.ecx.to_le_bytes());
        if __cpuid(0x8000_0000).eax >= 0x8000_0004 {
            for i in 0..3u32 {
                let r = __cpuid(0x8000_0002 + i);
                let o = (i * 16) as usize;
                brand[o..o + 4].copy_from_slice(&r.eax.to_le_bytes());
                brand[o + 4..o + 8].copy_from_slice(&r.ebx.to_le_bytes());
                brand[o + 8..o + 12].copy_from_slice(&r.ecx.to_le_bytes());
                brand[o + 12..o + 16].copy_from_slice(&r.edx.to_le_bytes());
            }
        }
    }
    CpuInfo { vendor, brand }
}

impl CpuInfo {
    pub fn brand_str(&self) -> &str {
        let end = self.brand.iter().position(|&b| b == 0).unwrap_or(48);
        core::str::from_utf8(&self.brand[..end]).unwrap_or("?").trim()
    }
    pub fn vendor_str(&self) -> &str {
        core::str::from_utf8(&self.vendor).unwrap_or("?")
    }
}

pub fn dbg(s: &str) {
    for b in s.bytes() {
        outb(0xE9, b);
    }
}
