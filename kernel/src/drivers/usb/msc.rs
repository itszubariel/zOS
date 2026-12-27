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

fn init(u: &mut Unit) -> bool {
    let mut inq = [0u8; 36];
    if !command(u, &[0x12, 0, 0, 0, 36, 0], &mut inq, None) {
        return false;
    }
    if inq[0] & 0x1F != 0 {
        return false;
    }
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().into();
    let vendor: String = text(&inq[8..16]);
    let product: String = text(&inq[16..32]);
    u.model = alloc::format!("{} {}", vendor, product).trim().into();
    let mut ready = false;
    let t = pit::ms() + 4000;
    while pit::ms() < t {
        let mut none = [0u8; 0];
        if command(u, &[0, 0, 0, 0, 0, 0], &mut none, None) {
            ready = true;
            break;
        }
        sense(u);
        let t2 = pit::ms() + 100;
        while pit::ms() < t2 {
            crate::arch::wait_for_interrupt();
        }
    }
    if !ready {
        return false;
    }
    let mut cap = [0u8; 8];
    if !command(u, &[0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0], &mut cap, None) {
        return false;
    }
    let last = u32::from_be_bytes([cap[0], cap[1], cap[2], cap[3]]) as u64;
    let block = u32::from_be_bytes([cap[4], cap[5], cap[6], cap[7]]);
    if block != 512 {
        return false;
    }
    u.sectors = last + 1;
    true
}

pub struct Found {
    pub model: String,
    pub sectors: u64,
}

pub fn probe() -> Vec<(usize, Found)> {
    let mut out = Vec::new();
    for (i, u) in units().iter_mut().enumerate() {
        if u.slot == 0 {
            continue;
        }
        if !u.ready {
            u.ready = init(u);
        }
        if u.ready {
            out.push((i, Found { model: u.model.clone(), sectors: u.sectors }));
        }
    }
    out
}

pub fn read(unit: usize, lba: u64, buf: &mut [u8]) -> bool {
    let Some(u) = units().get_mut(unit) else { return false };
    if !u.ready || u.slot == 0 {
        return false;
    }
    let mut done = 0;
    while done < buf.len() {
        let n = (buf.len() - done).min(64 * 1024);
        let sectors = (n / 512) as u16;
        let at = (lba + (done / 512) as u64) as u32;
        let a = at.to_be_bytes();
        let cdb = [0x28, 0, a[0], a[1], a[2], a[3], 0, (sectors >> 8) as u8, sectors as u8, 0];
        if !command(u, &cdb, &mut buf[done..done + n], None) {
            return false;
        }
        done += n;
    }
    true
}

pub fn write(unit: usize, lba: u64, buf: &[u8]) -> bool {
    let Some(u) = units().get_mut(unit) else { return false };
    if !u.ready || u.slot == 0 {
        return false;
    }
    let mut done = 0;
    while done < buf.len() {
        let n = (buf.len() - done).min(64 * 1024);
        let sectors = (n / 512) as u16;
        let at = (lba + (done / 512) as u64) as u32;
        let a = at.to_be_bytes();
        let cdb = [0x2A, 0, a[0], a[1], a[2], a[3], 0, (sectors >> 8) as u8, sectors as u8, 0];
        let mut none = [0u8; 0];
        if !command(u, &cdb, &mut none, Some(&buf[done..done + n])) {
            return false;
        }
        done += n;
    }
    true
}
