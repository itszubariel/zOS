use super::xhci;
use crate::drivers::pit;
use alloc::string::String;
use alloc::vec::Vec;

struct Unit {
    slot: u8,
    ready: bool,
    sectors: u64,
    model: String,
    tag: u32,
}

static mut UNITS: Vec<Unit> = Vec::new();
static mut CHANGED: bool = false;

fn units() -> &'static mut Vec<Unit> {
    unsafe { &mut *(&raw mut UNITS) }
}

pub fn register(slot: u8) -> usize {
    units().push(Unit { slot, ready: false, sectors: 0, model: String::new(), tag: 1 });
    unsafe { CHANGED = true };
    units().len() - 1
}

pub fn unregister(slot: u8) {
    let u = units();
    if let Some(i) = u.iter().position(|x| x.slot == slot) {
        u[i].ready = false;
        u[i].sectors = 0;
        u[i].slot = 0;
        unsafe { CHANGED = true };
    }
}

pub fn take_changed() -> bool {
    unsafe { core::mem::replace(&mut *(&raw mut CHANGED), false) }
}

