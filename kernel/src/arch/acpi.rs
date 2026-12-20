use alloc::vec::Vec;

#[derive(Clone, Copy)]
pub struct Cpu {
    pub apic_id: u8,
    pub enabled: bool,
}

pub struct Madt {
    pub lapic_addr: u32,
    pub cpus: Vec<Cpu>,
}

fn rd8(p: usize) -> u8 {
    unsafe { *(p as *const u8) }
}
fn rd32(p: usize) -> u32 {
    unsafe { (p as *const u32).read_unaligned() }
}
fn rd64(p: usize) -> u64 {
    unsafe { (p as *const u64).read_unaligned() }
}

fn sig(p: usize) -> [u8; 4] {
    [rd8(p), rd8(p + 1), rd8(p + 2), rd8(p + 3)]
}

fn checksum_ok(p: usize, len: usize) -> bool {
    let mut s = 0u8;
    for i in 0..len {
        s = s.wrapping_add(rd8(p + i));
    }
    s == 0
}

fn scan_rsdp() -> Option<(u64, u64)> {
    let ebda = (unsafe { (0x40E as *const u16).read_unaligned() } as usize) << 4;
    for (start, end) in [(ebda, ebda + 1024), (0xE0000usize, 0x100000usize)] {
        if start == 0 {
            continue;
        }
        let mut p = start;
        while p + 20 <= end {
            if unsafe { core::slice::from_raw_parts(p as *const u8, 8) } == b"RSD PTR " && checksum_ok(p, 20) {
                let rev = rd8(p + 15);
                let xsdt = if rev >= 2 { rd64(p + 24) } else { 0 };
                return Some((rd32(p + 16) as u64, xsdt));
            }
            p += 16;
        }
    }
    None
}

fn find_table(root: usize, wide: bool, name: &[u8; 4]) -> Option<usize> {
    if root == 0 || root >= 0x1_0000_0000 {
        return None;
    }
    let len = rd32(root + 4) as usize;
    if len < 36 || len > 1 << 20 {
        return None;
    }
    let n = (len - 36) / if wide { 8 } else { 4 };
    for i in 0..n {
        let e = if wide { rd64(root + 36 + i * 8) as usize } else { rd32(root + 36 + i * 4) as usize };
        if e != 0 && e < 0x1_0000_0000 && &sig(e) == name {
            return Some(e);
        }
    }
    None
}

pub fn madt() -> Option<Madt> {
    let (mut rsdt, mut xsdt) = crate::mem::acpi_roots();
    if rsdt == 0 && xsdt == 0 {
        let (r, x) = scan_rsdp()?;
        rsdt = r;
        xsdt = x;
    }
    let t = if xsdt != 0 { find_table(xsdt as usize, true, b"APIC") } else { None }.or_else(|| find_table(rsdt as usize, false, b"APIC"))?;
    let len = rd32(t + 4) as usize;
    if len < 44 || !checksum_ok(t, len) {
        return None;
    }
    let mut m = Madt { lapic_addr: rd32(t + 36), cpus: Vec::new() };
    let mut p = t + 44;
    while p + 2 <= t + len {
        let (ty, l) = (rd8(p), rd8(p + 1) as usize);
        if l < 2 {
            break;
        }
        match ty {
            0 if l >= 8 => {
                let flags = rd32(p + 4);
                m.cpus.push(Cpu { apic_id: rd8(p + 3), enabled: flags & 3 != 0 });
            }
            5 if l >= 12 => m.lapic_addr = rd64(p + 4) as u32,
            _ => {}
        }
        p += l;
    }
    Some(m)
}
