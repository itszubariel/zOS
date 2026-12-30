use crate::e1000::{self, E1000};
use crate::rtl8139::Rtl8139;
use crate::virtio::VirtioNet;
use alloc::vec;
use alloc::vec::Vec;
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;

pub enum Nic {
    E1000(E1000),
    Rtl8139(Rtl8139),
    Virtio(VirtioNet),
}

impl Nic {
    pub fn probe() -> Option<Nic> {
        if let Some(d) = E1000::probe() {
            return Some(Nic::E1000(d));
        }
        if let Some(d) = VirtioNet::probe() {
            return Some(Nic::Virtio(d));
        }
        Rtl8139::probe().map(Nic::Rtl8139)
    }

    pub fn mac(&self) -> [u8; 6] {
        match self {
            Nic::E1000(d) => d.mac,
            Nic::Rtl8139(d) => d.mac,
            Nic::Virtio(d) => d.mac,
        }
    }

    pub fn link_up(&self) -> bool {
        match self {
            Nic::E1000(d) => d.link_up(),
            Nic::Rtl8139(d) => d.link_up(),
            Nic::Virtio(d) => d.link_up(),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Nic::E1000(_) => "Intel e1000",
            Nic::Rtl8139(_) => "Realtek RTL8139",
            Nic::Virtio(d) => if d.modern() { "virtio-net (1.0)" } else { "virtio-net (legacy)" },
        }
    }
}

pub struct NicRx(Vec<u8>);
pub enum NicTx {
    E1000(e1000::TxTok),
    Rtl8139(*mut Rtl8139),
    Virtio(*mut VirtioNet),
}

impl RxToken for NicRx {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}

impl TxToken for NicTx {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        match self {
            NicTx::E1000(t) => t.consume(len, f),
            NicTx::Rtl8139(d) => {
                let mut buf = vec![0u8; len];
                let r = f(&mut buf);
                unsafe { (*d).send(&buf) };
                r
            }
            NicTx::Virtio(d) => {
                let mut buf = vec![0u8; len];
                let r = f(&mut buf);
                unsafe { (*d).send(&buf) };
                r
            }
        }
    }
}

impl Device for Nic {
    type RxToken<'a> = NicRx;
    type TxToken<'a> = NicTx;

    fn receive(&mut self, t: Instant) -> Option<(NicRx, NicTx)> {
        match self {
            Nic::E1000(d) => d.receive(t).map(|(r, x)| (NicRx(r.into_inner()), NicTx::E1000(x))),
            Nic::Rtl8139(d) => {
                let p = d.recv()?;
                Some((NicRx(p), NicTx::Rtl8139(d as *mut Rtl8139)))
            }
            Nic::Virtio(d) => {
                let p = d.recv()?;
                Some((NicRx(p), NicTx::Virtio(d as *mut VirtioNet)))
            }
        }
    }

    fn transmit(&mut self, t: Instant) -> Option<NicTx> {
        match self {
            Nic::E1000(d) => d.transmit(t).map(NicTx::E1000),
            Nic::Rtl8139(d) => Some(NicTx::Rtl8139(d as *mut Rtl8139)),
            Nic::Virtio(d) => Some(NicTx::Virtio(d as *mut VirtioNet)),
        }
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut c = DeviceCapabilities::default();
        c.medium = Medium::Ethernet;
        c.max_transmission_unit = 1514;
        c.max_burst_size = Some(1);
        c
    }
}
