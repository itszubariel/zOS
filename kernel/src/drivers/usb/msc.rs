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

fn command(u: &mut Unit, cdb: &[u8], data: &mut [u8], to_device: Option<&[u8]>) -> bool {
    let dir_in = to_device.is_none() && !data.is_empty();
    let len = if let Some(o) = to_device { o.len() } else { data.len() };
    let tag = u.tag;
    u.tag = u.tag.wrapping_add(1);
    let mut cbw = [0u8; 31];
    cbw[0..4].copy_from_slice(b"USBC");
    cbw[4..8].copy_from_slice(&tag.to_le_bytes());
    cbw[8..12].copy_from_slice(&(len as u32).to_le_bytes());
    cbw[12] = if dir_in { 0x80 } else { 0 };
    cbw[14] = cdb.len() as u8;
    cbw[15..15 + cdb.len()].copy_from_slice(cdb);
    let mut none = [0u8; 0];
    if xhci::bulk_transfer(u.slot, false, &mut none, Some(&cbw)).is_err() {
        return false;
    }
    if len > 0 {
        let r = if dir_in { xhci::bulk_transfer(u.slot, true, data, None) } else { xhci::bulk_transfer(u.slot, false, &mut none, to_device) };
        if let Err(code) = r {
            if code != 6 {
                return false;
            }
        }
    }
    let mut csw = [0u8; 13];
    let mut got = xhci::bulk_transfer(u.slot, true, &mut csw, None);
    if got.is_err() {
        got = xhci::bulk_transfer(u.slot, true, &mut csw, None);
    }
    if got.is_err() || &csw[0..4] != b"USBS" || u32::from_le_bytes([csw[4], csw[5], csw[6], csw[7]]) != tag {
        return false;
    }
    csw[12] == 0
}

fn sense(u: &mut Unit) {
    let mut b = [0u8; 18];
    command(u, &[0x03, 0, 0, 0, 18, 0], &mut b, None);
}

