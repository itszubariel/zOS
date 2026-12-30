#![no_std]
#![allow(static_mut_refs, clippy::missing_safety_doc)]

extern crate alloc;

pub mod e1000;
pub mod http;
pub mod json;
pub mod nic;
pub mod rtl8139;
pub mod virtio;
pub mod tls;
pub mod names;
pub mod tls12;
pub mod url;
pub mod verify;

pub use smoltcp::wire::IpAddress;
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
use smoltcp::socket::{dhcpv4, dns, icmp, raw, tcp, udp};
use smoltcp::time::Instant;
use smoltcp::wire::{
    EthernetAddress, HardwareAddress, Icmpv4Packet, Icmpv4Repr, Icmpv6Packet, Icmpv6Message, IpCidr, IpEndpoint,
    IpProtocol, IpVersion, Ipv4Address, Ipv6Address,
};

#[derive(Clone)]
pub struct Cfg {
    pub ip: Ipv4Address,
    pub prefix: u8,
    pub gw: Option<Ipv4Address>,
    pub dns: Vec<Ipv4Address>,
}

#[derive(Clone, Copy)]
pub struct V6 {
    pub addr: Ipv6Address,
    pub prefix: u8,
    pub router: Ipv6Address,
}

pub struct Net {
    pub dev: Nic,
    iface: Interface,
    sockets: SocketSet<'static>,
    dhcp: SocketHandle,
    dns: SocketHandle,
    pub mac: [u8; 6],
    pub cfg: Option<Cfg>,
    pub link_local: Ipv6Address,
    pub v6: Option<V6>,
    raw6: SocketHandle,
    rs_sent: u8,
    rs_at: u64,
    next_port: u16,
    pub dns6: Vec<Ipv6Address>,
    pub router6: Option<Ipv6Address>,
    pub dhcp6: D6,
    udp6: SocketHandle,
    ra_m: bool,
    ra_o: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum D6State {
    Idle,
    Solicit,
    Request,
    Info,
    Done,
    Failed,
}

pub struct D6 {
    pub state: D6State,
    pub lease: Option<Ipv6Address>,
    xid: [u8; 3],
    tries: u8,
    at: u64,
    server: Vec<u8>,
}

static NET: Global<Net> = Global::new();
static TASKS: Global<Vec<Pin<Box<dyn Future<Output = ()>>>>> = Global::new();

pub fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(data);
    let mut out = String::with_capacity(64);
    for b in digest.iter() {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

pub fn now() -> Instant {
    Instant::from_millis(pit::ms() as i64)
}

pub fn init() -> bool {
    TASKS.set(Vec::new());
    let Some(mut dev) = Nic::probe() else { return false };
    let mac = dev.mac();
    let mut cfg = Config::new(HardwareAddress::Ethernet(EthernetAddress(mac)));
    cfg.random_seed = kernel::arch::rdtsc() ^ 0x9E37_79B9_7F4A_7C15;
    let mut iface = Interface::new(cfg, &mut dev, now());
    let mut sockets = SocketSet::new(Vec::new());
    let dhcp = sockets.add(dhcpv4::Socket::new());
    let mut q = Vec::new();
    q.resize_with(6, || None);
    let dns = sockets.add(dns::Socket::new(&[], q));
    let link_local = eui64(&Ipv6Address::new(0xfe80, 0, 0, 0, 0, 0, 0, 0), &mac);
    iface.update_ip_addrs(|a| {
        let _ = a.push(IpCidr::new(IpAddress::Ipv6(link_local), 64));
    });
    let raw6 = sockets.add(raw::Socket::new(
        IpVersion::Ipv6,
        IpProtocol::Icmpv6,
        raw::PacketBuffer::new(vec![raw::PacketMetadata::EMPTY; 4], vec![0u8; 2048]),
        raw::PacketBuffer::new(vec![raw::PacketMetadata::EMPTY; 2], vec![0u8; 256]),
    ));
    let mut udp6 = udp::Socket::new(
        udp::PacketBuffer::new(vec![udp::PacketMetadata::EMPTY; 4], vec![0u8; 2048]),
        udp::PacketBuffer::new(vec![udp::PacketMetadata::EMPTY; 4], vec![0u8; 1024]),
    );
    let _ = udp6.bind(546);
    let udp6 = sockets.add(udp6);
    let d6 = D6 { state: D6State::Idle, lease: None, xid: [0; 3], tries: 0, at: 0, server: Vec::new() };
    NET.set(Net {
        dev, iface, sockets, dhcp, dns, mac, cfg: None, link_local, v6: None, raw6, rs_sent: 0, rs_at: 0, next_port: 49200,
        dns6: Vec::new(), router6: None, dhcp6: d6, udp6, ra_m: false, ra_o: false,
    });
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
                let keep: Vec<IpCidr> = a.iter().copied().filter(|c| matches!(c.address(), IpAddress::Ipv6(_))).collect();
                a.clear();
                for k in keep {
                    let _ = a.push(k);
                }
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
            kernel::arch::dbg(&format!("dhcp: {}/{}\n", c.ip, c.prefix));
            n.cfg = Some(c);
            refresh_dns(n);
        }
        Some(None) => {
            n.cfg = None;
            refresh_dns(n);
            n.iface.update_ip_addrs(|a| {
                let keep: Vec<IpCidr> = a.iter().copied().filter(|c| matches!(c.address(), IpAddress::Ipv6(_))).collect();
                a.clear();
                for k in keep {
                    let _ = a.push(k);
                }
            });
        }
        None => {}
    }
    poll_v6(n);
    run_tasks();
    n.iface.poll(now(), &mut n.dev, &mut n.sockets);
}

fn refresh_dns(n: &mut Net) {
    let mut servers: Vec<IpAddress> = Vec::new();
    if let Some(c) = &n.cfg {
        for d in &c.dns {
            servers.push(IpAddress::Ipv4(*d));
        }
        if servers.is_empty() {
            servers.push(IpAddress::Ipv4(Ipv4Address::new(1, 1, 1, 1)));
        }
    }
    for d in &n.dns6 {
        servers.push(IpAddress::Ipv6(*d));
    }
    n.sockets.get_mut::<dns::Socket>(n.dns).update_servers(&servers);
}

pub fn eui64(prefix: &Ipv6Address, mac: &[u8; 6]) -> Ipv6Address {
    let p = prefix.octets();
    let mut o = [0u8; 16];
    o[..8].copy_from_slice(&p[..8]);
    o[8] = mac[0] ^ 2;
    o[9] = mac[1];
    o[10] = mac[2];
    o[11] = 0xff;
    o[12] = 0xfe;
    o[13] = mac[3];
    o[14] = mac[4];
    o[15] = mac[5];
    Ipv6Address::from(o)
}

fn icmp6_checksum(src: &Ipv6Address, dst: &Ipv6Address, msg: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut add = |b: &[u8]| {
        for c in b.chunks(2) {
            let w = if c.len() == 2 { u16::from_be_bytes([c[0], c[1]]) } else { (c[0] as u16) << 8 };
            sum += w as u32;
        }
    };
    add(&src.octets());
    add(&dst.octets());
    add(&(msg.len() as u32).to_be_bytes());
    add(&[0, 0, 0, 58]);
    add(msg);
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

fn send_router_solicit(n: &mut Net) {
    let src = n.link_local;
    let dst = Ipv6Address::new(0xff02, 0, 0, 0, 0, 0, 0, 2);
    let mut msg = vec![133u8, 0, 0, 0, 0, 0, 0, 0, 1, 1];
    msg.extend_from_slice(&n.mac);
    let ck = icmp6_checksum(&src, &dst, &msg);
    msg[2..4].copy_from_slice(&ck.to_be_bytes());
    let mut pkt = vec![0x60u8, 0, 0, 0];
    pkt.extend_from_slice(&(msg.len() as u16).to_be_bytes());
    pkt.push(58);
    pkt.push(255);
    pkt.extend_from_slice(&src.octets());
    pkt.extend_from_slice(&dst.octets());
    pkt.extend_from_slice(&msg);
    let _ = n.sockets.get_mut::<raw::Socket>(n.raw6).send_slice(&pkt);
}

fn poll_v6(n: &mut Net) {
    let t = pit::ms();
    if n.v6.is_none() && n.rs_sent < 6 && t >= n.rs_at {
        send_router_solicit(n);
        n.rs_sent += 1;
        n.rs_at = t + 2000;
    }
    let mut ras: Vec<Vec<u8>> = Vec::new();
    {
        let s = n.sockets.get_mut::<raw::Socket>(n.raw6);
        while s.can_recv() {
            if let Ok(p) = s.recv() {
                ras.push(p.to_vec());
            }
        }
    }
    for p in ras {
        if p.len() < 56 || p[0] >> 4 != 6 || p[6] != 58 || p[40] != 134 {
            continue;
        }
        let mut router = [0u8; 16];
        router.copy_from_slice(&p[8..24]);
        let router = Ipv6Address::from(router);
        let flags = p[45];
        let lifetime = u16::from_be_bytes([p[46], p[47]]);
        if lifetime > 0 && n.router6 != Some(router) {
            let _ = n.iface.routes_mut().add_default_ipv6_route(router);
            n.router6 = Some(router);
        }
        n.ra_m = flags & 0x80 != 0;
        n.ra_o = flags & 0x40 != 0;
        let mut rdnss: Vec<Ipv6Address> = Vec::new();
        let mut have_rdnss = false;
        let mut i = 56;
        while i + 2 <= p.len() {
            let (ty, len) = (p[i], p[i + 1] as usize * 8);
            if len == 0 || i + len > p.len() {
                break;
            }
            if ty == 3 && len >= 32 && p[i + 3] & 0x40 != 0 && p[i + 2] == 64 {
                let mut pre = [0u8; 16];
                pre.copy_from_slice(&p[i + 16..i + 32]);
                let addr = eui64(&Ipv6Address::from(pre), &n.mac);
                if n.v6.map(|v| v.addr) != Some(addr) {
                    n.iface.update_ip_addrs(|a| {
                        let _ = a.push(IpCidr::new(IpAddress::Ipv6(addr), 64));
                    });
                    kernel::arch::dbg(&format!("slaac: {}\n", addr));
                    n.v6 = Some(V6 { addr, prefix: 64, router });
                }
            }
            if ty == 25 && len >= 24 {
                let life = u32::from_be_bytes([p[i + 4], p[i + 5], p[i + 6], p[i + 7]]);
                let mut k = i + 8;
                while k + 16 <= i + len {
                    let mut o = [0u8; 16];
                    o.copy_from_slice(&p[k..k + 16]);
                    if life > 0 {
                        rdnss.push(Ipv6Address::from(o));
                    }
                    have_rdnss = true;
                    k += 16;
                }
            }
            i += len;
        }
        if have_rdnss && n.dns6 != rdnss {
            kernel::arch::dbg(&format!("rdnss: {} server(s)\n", rdnss.len()));
            n.dns6 = rdnss;
            refresh_dns(n);
        }
    }
    poll_d6(n);
}

fn d6_options(mut d: &[u8]) -> Vec<(u16, &[u8])> {
    let mut out = Vec::new();
    while d.len() >= 4 {
        let code = u16::from_be_bytes([d[0], d[1]]);
        let len = u16::from_be_bytes([d[2], d[3]]) as usize;
        if 4 + len > d.len() {
            break;
        }
        out.push((code, &d[4..4 + len]));
        d = &d[4 + len..];
    }
    out
}

fn d6_push(buf: &mut Vec<u8>, code: u16, data: &[u8]) {
    buf.extend_from_slice(&code.to_be_bytes());
    buf.extend_from_slice(&(data.len() as u16).to_be_bytes());
    buf.extend_from_slice(data);
}

fn d6_send(n: &mut Net, kind: u8, ia: bool) {
    let mut m = vec![kind, n.dhcp6.xid[0], n.dhcp6.xid[1], n.dhcp6.xid[2]];
    let mut duid = vec![0u8, 3, 0, 1];
    duid.extend_from_slice(&n.mac);
    d6_push(&mut m, 1, &duid);
    if !n.dhcp6.server.is_empty() && kind == 3 {
        let sid = n.dhcp6.server.clone();
        d6_push(&mut m, 2, &sid);
    }
    d6_push(&mut m, 8, &[0, 0]);
    d6_push(&mut m, 6, &[0, 23]);
    if ia {
        d6_push(&mut m, 3, &[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    let dst = IpEndpoint::new(IpAddress::Ipv6(Ipv6Address::new(0xff02, 0, 0, 0, 0, 0, 1, 2)), 547);
    let _ = n.sockets.get_mut::<udp::Socket>(n.udp6).send_slice(&m, dst);
}

fn d6_new_xid(n: &mut Net) {
    let r = kernel::arch::rdtsc();
    n.dhcp6.xid = [(r >> 8) as u8, (r >> 16) as u8, (r >> 24) as u8];
}

fn d6_status_ok(opts: &[(u16, &[u8])]) -> bool {
    !opts.iter().any(|(c, d)| *c == 13 && d.len() >= 2 && (d[0] != 0 || d[1] != 0))
}

fn poll_d6(n: &mut Net) {
    let t = pit::ms();
    let mut inbox: Vec<Vec<u8>> = Vec::new();
    {
        let s = n.sockets.get_mut::<udp::Socket>(n.udp6);
        while s.can_recv() {
            if let Ok((d, _)) = s.recv() {
                inbox.push(d.to_vec());
            }
        }
    }
    match n.dhcp6.state {
        D6State::Idle => {
            if (n.ra_m || n.ra_o) && n.router6.is_some() && t >= n.dhcp6.at {
                d6_new_xid(n);
                n.dhcp6.tries = 1;
                n.dhcp6.at = t + 1500;
                if n.ra_m {
                    n.dhcp6.state = D6State::Solicit;
                    d6_send(n, 1, true);
                } else {
                    n.dhcp6.state = D6State::Info;
                    d6_send(n, 11, false);
                }
            }
        }
        D6State::Solicit | D6State::Request | D6State::Info => {
            let state = n.dhcp6.state;
            for m in inbox {
                if m.len() < 4 || m[1..4] != n.dhcp6.xid {
                    continue;
                }
                let opts = d6_options(&m[4..]);
                if !d6_status_ok(&opts) {
                    continue;
                }
                match (state, m[0]) {
                    (D6State::Solicit, 2) => {
                        if let Some((_, sid)) = opts.iter().find(|(c, _)| *c == 2) {
                            n.dhcp6.server = sid.to_vec();
                            n.dhcp6.state = D6State::Request;
                            n.dhcp6.tries = 1;
                            n.dhcp6.at = t + 1500;
                            d6_send(n, 3, true);
                            break;
                        }
                    }
                    (D6State::Request, 7) | (D6State::Info, 7) => {
                        for (c, d) in &opts {
                            if *c == 23 {
                                let mut v: Vec<Ipv6Address> = Vec::new();
                                for ch in d.chunks_exact(16) {
                                    let mut o = [0u8; 16];
                                    o.copy_from_slice(ch);
                                    v.push(Ipv6Address::from(o));
                                }
                                if !v.is_empty() {
                                    for x in v {
                                        if !n.dns6.contains(&x) {
                                            n.dns6.push(x);
                                        }
                                    }
                                }
                            }
                            if *c == 3 && d.len() >= 12 {
                                for (sc, sd) in d6_options(&d[12..]) {
                                    if sc == 5 && sd.len() >= 24 {
                                        let mut o = [0u8; 16];
                                        o.copy_from_slice(&sd[..16]);
                                        let addr = Ipv6Address::from(o);
                                        let same = n.v6.map(|v| v.addr.octets()[..8] == o[..8]).unwrap_or(false);
                                        let prefix = if same { 64 } else { 128 };
                                        n.iface.update_ip_addrs(|a| {
                                            let _ = a.push(IpCidr::new(IpAddress::Ipv6(addr), prefix));
                                        });
                                        n.dhcp6.lease = Some(addr);
                                        if n.v6.is_none() {
                                            n.v6 = Some(V6 { addr, prefix, router: n.router6.unwrap_or(Ipv6Address::UNSPECIFIED) });
                                        }
                                        kernel::arch::dbg(&format!("dhcpv6: {}\n", addr));
                                    }
                                }
                            }
                        }
                        refresh_dns(n);
                        n.dhcp6.state = D6State::Done;
                        break;
                    }
                    _ => {}
                }
            }
            if matches!(n.dhcp6.state, D6State::Solicit | D6State::Request | D6State::Info) && t >= n.dhcp6.at {
                if n.dhcp6.tries >= 4 {
                    n.dhcp6.state = D6State::Failed;
                } else {
                    n.dhcp6.tries += 1;
                    n.dhcp6.at = t + 1500 * n.dhcp6.tries as u64;
                    match n.dhcp6.state {
                        D6State::Solicit => d6_send(n, 1, true),
                        D6State::Request => d6_send(n, 3, true),
                        _ => d6_send(n, 11, false),
                    }
                }
            }
        }
        D6State::Done | D6State::Failed => {}
    }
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
    pub input: VecDeque<String>,
    pub wants_input: bool,
}
pub type Job = Rc<RefCell<JobState>>;

pub fn new_job() -> Job {
    Rc::new(RefCell::new(JobState { out: VecDeque::new(), done: false, cancelled: false, input: VecDeque::new(), wants_input: false }))
}
pub fn say(j: &Job, role: u8, s: impl Into<String>) {
    j.borrow_mut().out.push_back((role, s.into()));
}

pub async fn resolve(host: &str) -> Result<IpAddress, String> {
    if let Some(ip) = url::parse_ipv4(host) {
        return Ok(IpAddress::Ipv4(ip));
    }
    if let Ok(ip) = host.parse::<Ipv6Address>() {
        return Ok(IpAddress::Ipv6(ip));
    }
    match resolve_kind(host, smoltcp::wire::DnsQueryType::A).await {
        Ok(ip) => Ok(ip),
        Err(e) => {
            if net().v6.is_some() {
                if let Ok(ip) = resolve_kind(host, smoltcp::wire::DnsQueryType::Aaaa).await {
                    return Ok(ip);
                }
            }
            Err(e)
        }
    }
}

async fn resolve_kind(host: &str, kind: smoltcp::wire::DnsQueryType) -> Result<IpAddress, String> {
    if !present() {
        return Err("no network adapter".into());
    }
    let q = {
        let n = net();
        if n.cfg.is_none() && n.dns6.is_empty() {
            return Err("network not configured yet (waiting for DHCP)".into());
        }
        let cx = n.iface.context();
        n.sockets
            .get_mut::<dns::Socket>(n.dns)
            .start_query(cx, host, kind)
            .map_err(|e| format!("dns: {}", e))?
    };
    let deadline = pit::ms() + 8000;
    loop {
        let n = net();
        match n.sockets.get_mut::<dns::Socket>(n.dns).get_query_result(q) {
            Ok(v) => {
                if let Some(a) = v.iter().next() {
                    return Ok(*a);
                }
                return Err("dns: no address".into());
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
    pub async fn connect(ip: IpAddress, port: u16) -> Result<Tcp, String> {
        let n = net();
        let rx = tcp::SocketBuffer::new(vec![0u8; 64 * 1024]);
        let tx = tcp::SocketBuffer::new(vec![0u8; 16 * 1024]);
        let h = n.sockets.add(tcp::Socket::new(rx, tx));
        n.next_port = if n.next_port >= 65000 { 49200 } else { n.next_port + 1 };
        let lp = n.next_port;
        let cx = n.iface.context();
        if let Err(e) = n.sockets.get_mut::<tcp::Socket>(h).connect(cx, IpEndpoint::new(ip, port), lp) {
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

    pub async fn listen(port: u16, job: &Job) -> Result<Tcp, String> {
        let n = net();
        let rx = tcp::SocketBuffer::new(vec![0u8; 16 * 1024]);
        let tx = tcp::SocketBuffer::new(vec![0u8; 16 * 1024]);
        let h = n.sockets.add(tcp::Socket::new(rx, tx));
        if let Err(e) = n.sockets.get_mut::<tcp::Socket>(h).listen(port) {
            n.sockets.remove(h);
            return Err(format!("listen: {:?}", e));
        }
        let t = Tcp { h };
        loop {
            if t.sock().state() == tcp::State::Established {
                return Ok(t);
            }
            if job.borrow().cancelled {
                return Err("cancelled".into());
            }
            yield_now().await;
        }
    }

    pub fn peer(&self) -> Option<IpEndpoint> {
        self.sock().remote_endpoint()
    }

    pub fn try_read(&mut self, buf: &mut [u8]) -> Result<Option<usize>, String> {
        let s = self.sock();
        if s.can_recv() {
            return s.recv_slice(buf).map(Some).map_err(|_| "recv error".into());
        }
        if !s.may_recv() {
            return Ok(Some(0));
        }
        Ok(None)
    }

    pub async fn close(&mut self) {
        self.sock().close();
        let until = pit::ms() + 400;
        while pit::ms() < until {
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

pub async fn ping(ip: IpAddress, count: u16, job: &Job) -> Vec<Option<u32>> {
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
        {
            let n = net();
            match ip {
                IpAddress::Ipv4(_) => {
                    let repr = Icmpv4Repr::EchoRequest { ident, seq_no: seq, data: b"zOS ping payload.........." };
                    let s = n.sockets.get_mut::<icmp::Socket>(h);
                    if let Ok(buf) = s.send(repr.buffer_len(), ip) {
                        let mut pkt = Icmpv4Packet::new_unchecked(buf);
                        repr.emit(&mut pkt, &caps);
                    }
                }
                IpAddress::Ipv6(d) => {
                    let src = n.iface.get_source_address_ipv6(&d);
                    let repr = smoltcp::wire::Icmpv6Repr::EchoRequest { ident, seq_no: seq, data: b"zOS ping payload.........." };
                    let s = n.sockets.get_mut::<icmp::Socket>(h);
                    if let Ok(buf) = s.send(repr.buffer_len(), ip) {
                        let mut pkt = Icmpv6Packet::new_unchecked(buf);
                        repr.emit(&src, &d, &mut pkt, &caps);
                    }
                }
            }
        }
        let t0 = pit::ms();
        let mut rtt = None;
        while pit::ms() - t0 < 2000 && !job.borrow().cancelled {
            let s = net().sockets.get_mut::<icmp::Socket>(h);
            if s.can_recv() {
                if let Ok((data, _)) = s.recv() {
                    let got = match ip {
                        IpAddress::Ipv4(_) => Icmpv4Packet::new_checked(data)
                            .ok()
                            .and_then(|p| match Icmpv4Repr::parse(&p, &caps) {
                                Ok(Icmpv4Repr::EchoReply { seq_no, .. }) => Some(seq_no),
                                _ => None,
                            }),
                        IpAddress::Ipv6(_) => Icmpv6Packet::new_checked(data)
                            .ok()
                            .filter(|p| p.msg_type() == Icmpv6Message::EchoReply)
                            .map(|p| p.echo_seq_no()),
                    };
                    if got == Some(seq) {
                        rtt = Some((pit::ms() - t0) as u32);
                        break;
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

pub async fn traceroute(dst: Ipv4Address, max_hops: u8, job: &Job) -> bool {
    let n = net();
    let rx = icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 4], vec![0u8; 1024]);
    let tx = icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 4], vec![0u8; 1024]);
    let h = n.sockets.add(icmp::Socket::new(rx, tx));
    let ident = 0x2606;
    let _ = n.sockets.get_mut::<icmp::Socket>(h).bind(icmp::Endpoint::Ident(ident));
    let raw = n.sockets.add(raw::Socket::new(
        IpVersion::Ipv4,
        IpProtocol::Icmp,
        raw::PacketBuffer::new(vec![raw::PacketMetadata::EMPTY; 8], vec![0u8; 4096]),
        raw::PacketBuffer::new(vec![raw::PacketMetadata::EMPTY; 1], vec![0u8; 64]),
    ));
    let caps = smoltcp::phy::ChecksumCapabilities::default();
    let ip = IpAddress::Ipv4(dst);
    let mut reached = false;
    'hops: for ttl in 1..=max_hops {
        let mut hop: Option<Ipv4Address> = None;
        let mut times = String::new();
        for probe in 0..3u16 {
            if job.borrow().cancelled {
                break 'hops;
            }
            let seq = ttl as u16 * 3 + probe;
            {
                let s = net().sockets.get_mut::<icmp::Socket>(h);
                s.set_hop_limit(Some(ttl));
                let repr = Icmpv4Repr::EchoRequest { ident, seq_no: seq, data: b"zOS traceroute payload" };
                if let Ok(buf) = s.send(repr.buffer_len(), ip) {
                    let mut pkt = Icmpv4Packet::new_unchecked(buf);
                    repr.emit(&mut pkt, &caps);
                }
            }
            let t0 = pit::ms();
            let mut rtt = None;
            while pit::ms() - t0 < 1500 && !job.borrow().cancelled && rtt.is_none() {
                let s = net().sockets.get_mut::<raw::Socket>(raw);
                while s.can_recv() {
                    let Ok(p) = s.recv() else { break };
                    if p.len() < 56 || p[0] >> 4 != 4 || p[9] != 1 {
                        continue;
                    }
                    let ihl = (p[0] & 15) as usize * 4;
                    let ty = p[ihl];
                    if ty != 11 && ty != 3 {
                        continue;
                    }
                    let inner = ihl + 8;
                    if p.len() < inner + 20 {
                        continue;
                    }
                    let iihl = (p[inner] & 15) as usize * 4;
                    let e = inner + iihl;
                    if p.len() < e + 8 || p[e] != 8 || u16::from_be_bytes([p[e + 4], p[e + 5]]) != ident || u16::from_be_bytes([p[e + 6], p[e + 7]]) != seq {
                        continue;
                    }
                    hop = Some(Ipv4Address::new(p[12], p[13], p[14], p[15]));
                    rtt = Some((pit::ms() - t0) as u32);
                    if ty == 3 {
                        reached = true;
                    }
                }
                let s = net().sockets.get_mut::<icmp::Socket>(h);
                while s.can_recv() {
                    let Ok((data, from)) = s.recv() else { break };
                    let ok = Icmpv4Packet::new_checked(data)
                        .ok()
                        .map(|p| matches!(Icmpv4Repr::parse(&p, &caps), Ok(Icmpv4Repr::EchoReply { seq_no, .. }) if seq_no == seq))
                        .unwrap_or(false);
                    if ok {
                        if let IpAddress::Ipv4(a) = from {
                            hop = Some(a);
                        }
                        rtt = Some((pit::ms() - t0) as u32);
                        reached = true;
                    }
                }
                yield_now().await;
            }
            match rtt {
                Some(r) => times.push_str(&format!("  {} ms", r)),
                None => times.push_str("  *"),
            }
        }
        let who = match hop {
            Some(a) => format!("{}", a),
            None => String::new(),
        };
        say(job, if hop.is_some() { 0 } else { 1 }, format!("{:>2}  {:<15}{}", ttl, who, times));
        if reached {
            break;
        }
    }
    let n = net();
    n.sockets.remove(h);
    n.sockets.remove(raw);
    reached
}
