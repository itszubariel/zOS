#[derive(Clone, Copy)]
pub struct Framebuffer {
    pub addr: usize,
    pub pitch: usize,
    pub width: usize,
    pub height: usize,
    pub bpp: u8,
    pub red_pos: u8,
    pub blue_pos: u8,
}

pub struct BootInfo {
    pub fb: Option<Framebuffer>,
    pub ram_bytes: u64,
    pub bootloader: [u8; 32],
    pub rsdt: u64,
    pub xsdt: u64,
}

fn rd32(p: usize) -> u32 { unsafe { (p as *const u32).read_unaligned() } }
fn rd64(p: usize) -> u64 { unsafe { (p as *const u64).read_unaligned() } }

pub fn parse(mbi: usize) -> BootInfo {
    let mut info = BootInfo { fb: None, ram_bytes: 0, bootloader: [0; 32], rsdt: 0, xsdt: 0 };
    let total = rd32(mbi) as usize;
    let mut p = mbi + 8;
    while p < mbi + total {
        let kind = rd32(p);
        let size = rd32(p + 4) as usize;
        match kind {
            0 => break,
            2 => {
                let n = (size - 8).min(31);
                for i in 0..n {
                    info.bootloader[i] = unsafe { *((p + 8 + i) as *const u8) };
                }
            }
            14 | 15 => {
                if size >= 8 + 20 {
                    info.rsdt = rd32(p + 8 + 16) as u64;
                    if size >= 8 + 36 && unsafe { *((p + 8 + 15) as *const u8) } >= 2 {
                        info.xsdt = rd64(p + 8 + 24);
                    }
                }
            }
            6 => {
                let esz = rd32(p + 8) as usize;
                let mut e = p + 16;
                while e + esz <= p + size {
                    if rd32(e + 16) == 1 {
                        info.ram_bytes += rd64(e + 8);
                    }
                    e += esz;
                }
            }
            8 => {
                let t = unsafe { *((p + 29) as *const u8) };
                info.fb = Some(Framebuffer {
                    addr: rd64(p + 8) as usize,
                    pitch: rd32(p + 16) as usize,
                    width: rd32(p + 20) as usize,
                    height: rd32(p + 24) as usize,
                    bpp: unsafe { *((p + 28) as *const u8) },
                    red_pos: unsafe { *((p + 32) as *const u8) },
                    blue_pos: unsafe { *((p + 36) as *const u8) },
                });
                if t != 1 {
                    info.fb = None;
                }
            }
            _ => {}
        }
        p += (size + 7) & !7;
    }
    info
}
