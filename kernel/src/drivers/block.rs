use super::{ahci, nvme, usb::msc};
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Ahci(usize),
    Nvme(usize),
    Usb(usize),
}

pub struct Disk {
    pub name: String,
    pub model: String,
    pub sectors: u64,
    pub backend: Backend,
}

static mut DISKS: Vec<Disk> = Vec::new();

pub fn disks() -> &'static [Disk] {
    unsafe { &*(&raw const DISKS) }
}

fn letter(n: usize) -> char {
    (b'a' + (n % 26) as u8) as char
}

fn add_usb(list: &mut Vec<Disk>) {
    for (i, d) in msc::probe() {
        let name = alloc::format!("sd{}", letter(list.iter().filter(|x| matches!(x.backend, Backend::Ahci(_) | Backend::Usb(_))).count()));
        list.push(Disk { name, model: d.model, sectors: d.sectors, backend: Backend::Usb(i) });
    }
}

pub fn rescan_usb() {
    let list = unsafe { &mut *(&raw mut DISKS) };
    list.retain(|d| !matches!(d.backend, Backend::Usb(_)));
    add_usb(list);
}

pub fn scan() -> usize {
    let list = unsafe { &mut *(&raw mut DISKS) };
    list.clear();
    for (i, d) in ahci::probe().into_iter().enumerate() {
        let name = alloc::format!("sd{}", letter(list.iter().filter(|x| matches!(x.backend, Backend::Ahci(_))).count()));
        list.push(Disk { name, model: d.model, sectors: d.sectors, backend: Backend::Ahci(i) });
    }
    for (i, d) in nvme::probe().into_iter().enumerate() {
        list.push(Disk { name: alloc::format!("nvme{}n1", i), model: d.model, sectors: d.sectors, backend: Backend::Nvme(i) });
    }
    add_usb(list);
    list.len()
}

pub fn read(disk: usize, lba: u64, buf: &mut [u8]) -> bool {
    let Some(d) = disks().get(disk) else { return false };
    if buf.is_empty() || buf.len() % 512 != 0 || lba + (buf.len() / 512) as u64 > d.sectors {
        return false;
    }
    match d.backend {
        Backend::Ahci(i) => ahci::read(i, lba, buf),
        Backend::Nvme(i) => nvme::read(i, lba, buf),
        Backend::Usb(i) => msc::read(i, lba, buf),
    }
}

pub fn write(disk: usize, lba: u64, buf: &[u8]) -> bool {
    let Some(d) = disks().get(disk) else { return false };
    if buf.is_empty() || buf.len() % 512 != 0 || lba + (buf.len() / 512) as u64 > d.sectors {
        return false;
    }
    match d.backend {
        Backend::Ahci(i) => ahci::write(i, lba, buf),
        Backend::Nvme(i) => nvme::write(i, lba, buf),
        Backend::Usb(i) => msc::write(i, lba, buf),
    }
}
