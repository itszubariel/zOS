#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod e1000;
pub mod http;
pub mod nic;
pub mod rtl8139;
pub mod virtio;
pub mod tls;
pub mod url;
pub mod verify;

use crate::nic::Nic;
use kernel::drivers::pit;
use kernel::util::Global;
use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use smoltcp::iface::{Config, Interface, SocketHandle, SocketSet};
use smoltcp::socket::{dhcpv4, dns, icmp, tcp};
use smoltcp::time::Instant;
use smoltcp::wire::{
    EthernetAddress, HardwareAddress, Icmpv4Packet, Icmpv4Repr, IpAddress, IpCidr, IpEndpoint, Ipv4Address,
};

#[derive(Clone)]
pub struct Cfg {
    pub ip: Ipv4Address,
    pub prefix: u8,
    pub gw: Option<Ipv4Address>,
    pub dns: Vec<Ipv4Address>,
}

pub struct Net {
    pub dev: Nic,
    iface: Interface,
    sockets: SocketSet<'static>,
    dhcp: SocketHandle,
    dns: SocketHandle,
    pub mac: [u8; 6],
    pub cfg: Option<Cfg>,
    next_port: u16,
}

static NET: Global<Net> = Global::new();
static TASKS: Global<Vec<Pin<Box<dyn Future<Output = ()>>>>> = Global::new();

pub fn now() -> Instant {
    Instant::from_millis(pit::ms() as i64)
}

pub fn init() -> bool {
    TASKS.set(Vec::new());
    let Some(mut dev) = Nic::probe() else { return false };
    let mac = dev.mac();
    let mut cfg = Config::new(HardwareAddress::Ethernet(EthernetAddress(mac)));
    cfg.random_seed = kernel::arch::rdtsc() ^ 0x9E37_79B9_7F4A_7C15;
    let iface = Interface::new(cfg, &mut dev, now());
    let mut sockets = SocketSet::new(Vec::new());
    let dhcp = sockets.add(dhcpv4::Socket::new());
    let mut q = Vec::new();
    q.resize_with(6, || None);
    let dns = sockets.add(dns::Socket::new(&[], q));
    NET.set(Net { dev, iface, sockets, dhcp, dns, mac, cfg: None, next_port: 49200 });
    true
}

pub fn present() -> bool {
    NET.is_set()
}
pub fn net() -> &'static mut Net {
    NET.get()
}
pub fn link_up() -> bool {
    present() && net().dev.link_up()
}
pub fn config() -> Option<Cfg> {
    if present() { net().cfg.clone() } else { None }
}

pub fn poll() {
    if !NET.is_set() {
        return;
    }
    let n = NET.get();
    let t = now();
    n.iface.poll(t, &mut n.dev, &mut n.sockets);

    let ev = match n.sockets.get_mut::<dhcpv4::Socket>(n.dhcp).poll() {
        Some(dhcpv4::Event::Configured(c)) => Some(Some(Cfg {
            ip: c.address.address(),
            prefix: c.address.prefix_len(),
            gw: c.router,
            dns: c.dns_servers.iter().copied().collect(),
        })),
        Some(dhcpv4::Event::Deconfigured) => Some(None),
        None => None,
    };
    match ev {
        Some(Some(c)) => {
            n.iface.update_ip_addrs(|a| {
                a.clear();
                let _ = a.push(IpCidr::new(IpAddress::Ipv4(c.ip), c.prefix));
            });
            match c.gw {
                Some(g) => {
                    let _ = n.iface.routes_mut().add_default_ipv4_route(g);
                }
                None => {
                    n.iface.routes_mut().remove_default_ipv4_route();
                }
            }
            let mut servers: Vec<IpAddress> = c.dns.iter().map(|d| IpAddress::Ipv4(*d)).collect();
            if servers.is_empty() {
                servers.push(IpAddress::Ipv4(Ipv4Address::new(1, 1, 1, 1)));
            }
            n.sockets.get_mut::<dns::Socket>(n.dns).update_servers(&servers);
            kernel::arch::dbg(&format!("dhcp: {}/{}\n", c.ip, c.prefix));
            n.cfg = Some(c);
        }
        Some(None) => {
            n.cfg = None;
            n.iface.update_ip_addrs(|a| a.clear());
        }
        None => {}
    }
    run_tasks();
    n.iface.poll(now(), &mut n.dev, &mut n.sockets);
}

pub fn spawn(f: impl Future<Output = ()> + 'static) {
    TASKS.get().push(Box::pin(f));
}

fn run_tasks() {
    let mut tasks = core::mem::take(TASKS.get());
    let mut cx = Context::from_waker(Waker::noop());
    tasks.retain_mut(|t| t.as_mut().poll(&mut cx).is_pending());
    let spawned = core::mem::take(TASKS.get());
    tasks.extend(spawned);
    *TASKS.get() = tasks;
}

pub async fn yield_now() {
    struct Y(bool);
    impl Future for Y {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
            if self.0 {
                Poll::Ready(())
            } else {
                self.0 = true;
                Poll::Pending
            }
        }
    }
    Y(false).await
}

pub struct JobState {
    pub out: VecDeque<(u8, String)>,
    pub done: bool,
    pub cancelled: bool,
}
pub type Job = Rc<RefCell<JobState>>;

pub fn new_job() -> Job {
    Rc::new(RefCell::new(JobState { out: VecDeque::new(), done: false, cancelled: false }))
}
pub fn say(j: &Job, role: u8, s: impl Into<String>) {
    j.borrow_mut().out.push_back((role, s.into()));
}

pub async fn resolve(host: &str) -> Result<Ipv4Address, String> {
    if let Some(ip) = url::parse_ipv4(host) {
        return Ok(ip);
    }
    if !present() {
        return Err("no network adapter".into());
    }
    let q = {
        let n = net();
        if n.cfg.is_none() {
            return Err("network not configured yet (waiting for DHCP)".into());
        }
        let cx = n.iface.context();
        n.sockets
            .get_mut::<dns::Socket>(n.dns)
            .start_query(cx, host, smoltcp::wire::DnsQueryType::A)
            .map_err(|e| format!("dns: {}", e))?
    };
    let deadline = pit::ms() + 8000;
    loop {
        let n = net();
        match n.sockets.get_mut::<dns::Socket>(n.dns).get_query_result(q) {
            Ok(v) => {
                for a in v.iter() {
                    if let IpAddress::Ipv4(ip) = a {
                        return Ok(*ip);
                    }
                }
                return Err("dns: no IPv4 address".into());
            }
            Err(dns::GetQueryResultError::Pending) => {}
            Err(_) => return Err(format!("dns: could not resolve {}", host)),
        }
        if pit::ms() > deadline {
            n.sockets.get_mut::<dns::Socket>(n.dns).cancel_query(q);
            return Err("dns: timed out".into());
        }
        yield_now().await;
    }
}

pub struct Tcp {
    h: SocketHandle,
}

impl Tcp {
    pub async fn connect(ip: Ipv4Address, port: u16) -> Result<Tcp, String> {
        let n = net();
        let rx = tcp::SocketBuffer::new(vec![0u8; 64 * 1024]);
        let tx = tcp::SocketBuffer::new(vec![0u8; 16 * 1024]);
        let h = n.sockets.add(tcp::Socket::new(rx, tx));
        n.next_port = if n.next_port >= 65000 { 49200 } else { n.next_port + 1 };
        let lp = n.next_port;
        let cx = n.iface.context();
        if let Err(e) = n.sockets.get_mut::<tcp::Socket>(h).connect(cx, IpEndpoint::new(IpAddress::Ipv4(ip), port), lp) {
            n.sockets.remove(h);
            return Err(format!("connect: {:?}", e));
        }
        let t = Tcp { h };
        let deadline = pit::ms() + 10_000;
        loop {
            let s = net().sockets.get::<tcp::Socket>(h);
            match s.state() {
                tcp::State::Established => return Ok(t),
                tcp::State::Closed | tcp::State::TimeWait => return Err("connection refused".into()),
                _ => {}
            }
            if pit::ms() > deadline {
                return Err("connection timed out".into());
            }
            yield_now().await;
        }
    }

    fn sock(&self) -> &'static mut tcp::Socket<'static> {
        net().sockets.get_mut::<tcp::Socket>(self.h)
    }

    pub async fn read(&mut self, buf: &mut [u8]) -> Result<usize, String> {
        let mut deadline = pit::ms() + 20_000;
        loop {
            let s = self.sock();
            if s.can_recv() {
                return s.recv_slice(buf).map_err(|_| "recv error".into());
            }
            if !s.may_recv() {
                return Ok(0);
            }
            if pit::ms() > deadline {
                return Err("read timed out".into());
            }
            yield_now().await;
            if self.sock().can_recv() {
                deadline = pit::ms() + 20_000;
            }
        }
    }

    pub async fn write_all(&mut self, mut data: &[u8]) -> Result<(), String> {
        let deadline = pit::ms() + 20_000;
        while !data.is_empty() {
            let s = self.sock();
            if !s.may_send() {
                return Err("connection closed".into());
            }
            if s.can_send() {
                let n = s.send_slice(data).map_err(|_| String::from("send error"))?;
                data = &data[n..];
            } else if pit::ms() > deadline {
                return Err("write timed out".into());
            }
            yield_now().await;
        }
        Ok(())
    }
}

impl Drop for Tcp {
    fn drop(&mut self) {
        let n = net();
        n.sockets.get_mut::<tcp::Socket>(self.h).abort();
        n.sockets.remove(self.h);
    }
}

pub async fn ping(ip: Ipv4Address, count: u16, job: &Job) -> Vec<Option<u32>> {
    let n = net();
    let rx = icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 4], vec![0u8; 1024]);
    let tx = icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 4], vec![0u8; 1024]);
    let h = n.sockets.add(icmp::Socket::new(rx, tx));
    let ident = 0x2605;
    let _ = n.sockets.get_mut::<icmp::Socket>(h).bind(icmp::Endpoint::Ident(ident));
    let caps = smoltcp::phy::ChecksumCapabilities::default();
    let mut out = Vec::new();
    for seq in 0..count {
        if job.borrow().cancelled {
            break;
        }
        let repr = Icmpv4Repr::EchoRequest { ident, seq_no: seq, data: b"zOS ping payload.........." };
        {
            let s = net().sockets.get_mut::<icmp::Socket>(h);
            if let Ok(buf) = s.send(repr.buffer_len(), IpAddress::Ipv4(ip)) {
                let mut pkt = Icmpv4Packet::new_unchecked(buf);
                repr.emit(&mut pkt, &caps);
            }
        }
        let t0 = pit::ms();
        let mut rtt = None;
        while pit::ms() - t0 < 2000 && !job.borrow().cancelled {
            let s = net().sockets.get_mut::<icmp::Socket>(h);
            if s.can_recv() {
                if let Ok((data, _)) = s.recv() {
                    if let Ok(p) = Icmpv4Packet::new_checked(data) {
                        if let Ok(Icmpv4Repr::EchoReply { seq_no, .. }) = Icmpv4Repr::parse(&p, &caps) {
                            if seq_no == seq {
                                rtt = Some((pit::ms() - t0) as u32);
                                break;
                            }
                        }
                    }
                }
            }
            yield_now().await;
        }
        match rtt {
            Some(r) => say(job, 0, format!("reply from {}: seq={} time={} ms", ip, seq + 1, r)),
            None => say(job, 5, format!("request timed out: seq={}", seq + 1)),
        }
        out.push(rtt);
        let wait_until = t0 + 1000;
        while pit::ms() < wait_until && seq + 1 < count && !job.borrow().cancelled {
            yield_now().await;
        }
    }
    net().sockets.remove(h);
    out
}
