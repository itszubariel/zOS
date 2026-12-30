use alloc::alloc::{alloc_zeroed, dealloc, Layout};
use alloc::vec::Vec;
use core::arch::asm;

pub const USER_BASE: usize = 0x4000_0000;
pub const USER_TOP: usize = 0x8000_0000;
pub const PAGE: usize = 4096;

const P: u64 = 1;
const W: u64 = 2;
const U: u64 = 4;
const ADDR: u64 = 0x000f_ffff_ffff_f000;
const NX: u64 = 1 << 63;

static mut KERNEL_CR3: usize = 0;

pub fn init() {
    unsafe {
        let cr3: usize;
        asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack));
        KERNEL_CR3 = cr3;
    }
}

pub fn kernel_cr3() -> usize {
    unsafe { KERNEL_CR3 }
}

pub fn load_cr3(v: usize) {
    unsafe { asm!("mov cr3, {}", in(reg) v, options(nostack)) }
}

fn frame() -> usize {
    unsafe { alloc_zeroed(Layout::from_size_align_unchecked(PAGE, PAGE)) as usize }
}

pub struct Space {
    pub pml4: usize,
    pd: usize,
    frames: Vec<usize>,
}

impl Space {
    pub fn new() -> Option<Space> {
        let pml4 = frame();
        let pdpt = frame();
        let pd = frame();
        if pml4 == 0 || pdpt == 0 || pd == 0 {
            return None;
        }
        unsafe {
            let kp = (*(kernel_cr3() as *const u64) & ADDR) as *const u64;
            for i in 0..512 {
                *(pdpt as *mut u64).add(i) = *kp.add(i);
            }
            *(pml4 as *mut u64) = pdpt as u64 | P | W | U;
            *(pdpt as *mut u64).add(1) = pd as u64 | P | W | U;
        }
        Some(Space { pml4, pd, frames: alloc::vec![pml4, pdpt, pd] })
    }

    fn pte(&mut self, va: usize, create: bool) -> Option<*mut u64> {
        if !(USER_BASE..USER_TOP).contains(&va) {
            return None;
        }
        unsafe {
            let pde = (self.pd as *mut u64).add((va >> 21) & 0x1ff);
            if *pde & P == 0 {
                if !create {
                    return None;
                }
                let pt = frame();
                if pt == 0 {
                    return None;
                }
                self.frames.push(pt);
                *pde = pt as u64 | P | W | U;
            }
            let pt = (*pde & ADDR) as *mut u64;
            Some(pt.add((va >> 12) & 0x1ff))
        }
    }

    pub fn map(&mut self, va: usize, writable: bool) -> bool {
        self.map_ex(va, writable, false)
    }

    pub fn map_ex(&mut self, va: usize, writable: bool, exec: bool) -> bool {
        let va = va & !(PAGE - 1);
        let nx = if crate::arch::protections().nx { NX } else { 0 };
        let Some(e) = self.pte(va, true) else { return false };
        unsafe {
            if *e & P != 0 {
                if writable {
                    *e |= W;
                }
                if exec {
                    *e &= !NX;
                }
                return true;
            }
            let f = frame();
            if f == 0 {
                return false;
            }
            self.frames.push(f);
            *e = f as u64 | P | U | if writable { W } else { 0 } | if exec { 0 } else { nx };
        }
        true
    }

    pub fn fork(&mut self) -> Option<Space> {
        let mut child = Space::new()?;
        unsafe {
            for pdi in 0..512usize {
                let pde = *(self.pd as *const u64).add(pdi);
                if pde & P == 0 {
                    continue;
                }
                let pt = (pde & ADDR) as *const u64;
                for pti in 0..512usize {
                    let e = *pt.add(pti);
                    if e & P == 0 {
                        continue;
                    }
                    let va = USER_BASE + (pdi << 21) + (pti << 12);
                    let nf = frame();
                    if nf == 0 {
                        return None;
                    }
                    child.frames.push(nf);
                    core::ptr::copy_nonoverlapping((e & ADDR) as *const u8, nf as *mut u8, PAGE);
                    let ce = child.pte(va, true)?;
                    *ce = nf as u64 | (e & !ADDR);
                }
            }
        }
        Some(child)
    }

    pub fn translate(&mut self, va: usize) -> Option<usize> {
        let e = self.pte(va & !(PAGE - 1), false)?;
        let v = unsafe { *e };
        if v & P == 0 || v & U == 0 {
            return None;
        }
        Some((v & ADDR) as usize + (va & (PAGE - 1)))
    }

    pub fn copy_in(&mut self, va: usize, len: usize) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(len);
        let mut a = va;
        let end = va.checked_add(len)?;
        while a < end {
            let n = (PAGE - (a & (PAGE - 1))).min(end - a);
            let p = self.translate(a)?;
            out.extend_from_slice(unsafe { core::slice::from_raw_parts(p as *const u8, n) });
            a += n;
        }
        Some(out)
    }

    pub fn copy_out(&mut self, va: usize, data: &[u8]) -> bool {
        let mut a = va;
        let mut off = 0;
        while off < data.len() {
            let n = (PAGE - (a & (PAGE - 1))).min(data.len() - off);
            let Some(p) = self.translate(a) else { return false };
            unsafe { core::ptr::copy_nonoverlapping(data[off..].as_ptr(), p as *mut u8, n) };
            a += n;
            off += n;
        }
        true
    }

    pub fn pages(&self) -> usize {
        self.frames.len()
    }
}

impl Drop for Space {
    fn drop(&mut self) {
        for &f in &self.frames {
            unsafe { dealloc(f as *mut u8, Layout::from_size_align_unchecked(PAGE, PAGE)) };
        }
    }
}
