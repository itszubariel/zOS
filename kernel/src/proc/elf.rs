use super::vm::{Space, PAGE, USER_BASE, USER_TOP};

pub const STACK_SIZE: usize = 64 * 1024;
const MAX_IMAGE: usize = 8 * 1024 * 1024;

pub struct Image {
    pub entry: usize,
    pub brk: usize,
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?))
}
fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
fn u64_at(d: &[u8], o: usize) -> Option<u64> {
    Some(u64::from_le_bytes(d.get(o..o + 8)?.try_into().ok()?))
}

pub fn load(space: &mut Space, d: &[u8]) -> Result<Image, &'static str> {
    if d.len() < 64 || &d[0..4] != b"\x7fELF" {
        return Err("not an ELF file");
    }
    if d[4] != 2 || d[5] != 1 {
        return Err("not a 64-bit little-endian ELF");
    }
    let (ty, machine) = (u16_at(d, 16).ok_or("truncated")?, u16_at(d, 18).ok_or("truncated")?);
    if ty != 2 || machine != 0x3e {
        return Err("not an x86_64 executable");
    }
    let entry = u64_at(d, 24).ok_or("truncated")? as usize;
    let phoff = u64_at(d, 32).ok_or("truncated")? as usize;
    let phentsize = u16_at(d, 54).ok_or("truncated")? as usize;
    let phnum = u16_at(d, 56).ok_or("truncated")? as usize;
    let mut top = USER_BASE;
    for i in 0..phnum {
        let o = phoff + i * phentsize;
        if u32_at(d, o).ok_or("truncated")? != 1 {
            continue;
        }
        let flags = u32_at(d, o + 4).ok_or("truncated")?;
        if flags & 3 == 3 {
            return Err("segment is both writable and executable");
        }
        let off = u64_at(d, o + 8).ok_or("truncated")? as usize;
        let va = u64_at(d, o + 16).ok_or("truncated")? as usize;
        let filesz = u64_at(d, o + 32).ok_or("truncated")? as usize;
        let memsz = u64_at(d, o + 40).ok_or("truncated")? as usize;
        if memsz == 0 {
            continue;
        }
        let end = va.checked_add(memsz).ok_or("bad segment")?;
        if va < USER_BASE || end > USER_TOP - STACK_SIZE - PAGE || memsz > MAX_IMAGE || filesz > memsz {
            return Err("segment outside the user address range");
        }
        let src = d.get(off..off.checked_add(filesz).ok_or("bad segment")?).ok_or("segment past end of file")?;
        let mut p = va & !(PAGE - 1);
        while p < end {
            if !space.map_ex(p, flags & 2 != 0, flags & 1 != 0) {
                return Err("out of memory");
            }
            p += PAGE;
        }
        if !space.copy_out(va, src) {
            return Err("could not copy segment");
        }
        top = top.max(end);
    }
    if entry < USER_BASE || entry >= USER_TOP {
        return Err("entry point outside the user address range");
    }
    Ok(Image { entry, brk: (top + PAGE - 1) & !(PAGE - 1) })
}
