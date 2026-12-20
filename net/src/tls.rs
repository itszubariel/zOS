use super::Tcp;
use kernel::drivers::pit;
use embedded_io::{Error, ErrorKind, ErrorType};
use rand_core::{CryptoRng, RngCore};
use sha2::{Digest, Sha256};

#[derive(Debug)]
pub struct IoErr;
impl core::fmt::Display for IoErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("io error")
    }
}
impl core::error::Error for IoErr {}
impl Error for IoErr {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Other
    }
}

pub struct TcpIo(pub Tcp);
impl ErrorType for TcpIo {
    type Error = IoErr;
}
impl embedded_io_async::Read for TcpIo {
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, IoErr> {
        self.0.read(buf).await.map_err(|_| IoErr)
    }
}
impl embedded_io_async::Write for TcpIo {
    async fn write(&mut self, buf: &[u8]) -> Result<usize, IoErr> {
        self.0.write_all(buf).await.map_err(|_| IoErr)?;
        Ok(buf.len())
    }
    async fn flush(&mut self) -> Result<(), IoErr> {
        Ok(())
    }
}

fn rdrand() -> Option<u64> {
    let ecx = unsafe { core::arch::x86_64::__cpuid(1).ecx };
    if ecx & (1 << 30) == 0 {
        return None;
    }
    for _ in 0..10 {
        let (v, ok): (u64, u8);
        unsafe { core::arch::asm!("rdrand {v}", "setc {ok}", v = out(reg) v, ok = out(reg_byte) ok, options(nomem, nostack)) };
        if ok != 0 {
            return Some(v);
        }
    }
    None
}

pub struct ZRng {
    state: [u8; 32],
    ctr: u64,
}

impl ZRng {
    pub fn new() -> ZRng {
        let mut h = Sha256::new();
        for _ in 0..8 {
            if let Some(v) = rdrand() {
                h.update(v.to_le_bytes());
            }
            h.update(kernel::arch::rdtsc().to_le_bytes());
            h.update(pit::ms().to_le_bytes());
        }
        let d = kernel::drivers::rtc::now();
        h.update([d.sec, d.min, d.hour, d.day, d.month]);
        h.update(crate::net().mac);
        ZRng { state: h.finalize().into(), ctr: 0 }
    }
    fn block(&mut self) -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(self.state);
        h.update(self.ctr.to_le_bytes());
        h.update(kernel::arch::rdtsc().to_le_bytes());
        if let Some(v) = rdrand() {
            h.update(v.to_le_bytes());
        }
        self.ctr += 1;
        let out: [u8; 32] = h.finalize().into();
        let mut h2 = Sha256::new();
        h2.update(b"next");
        h2.update(out);
        self.state = h2.finalize().into();
        out
    }
}
impl RngCore for ZRng {
    fn next_u32(&mut self) -> u32 {
        u32::from_le_bytes(self.block()[..4].try_into().unwrap())
    }
    fn next_u64(&mut self) -> u64 {
        u64::from_le_bytes(self.block()[..8].try_into().unwrap())
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        for chunk in dest.chunks_mut(32) {
            let b = self.block();
            chunk.copy_from_slice(&b[..chunk.len()]);
        }
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}
impl CryptoRng for ZRng {}

pub fn unix_now() -> Option<u64> {
    let d = kernel::drivers::rtc::now();
    if d.year < 2025 {
        return None;
    }
    let (y, m, day) = (d.year as i64, d.month as i64, d.day as i64);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some((days * 86400 + d.hour as i64 * 3600 + d.min as i64 * 60 + d.sec as i64) as u64)
}

pub struct Provider {
    rng: ZRng,
    verifier: super::verify::Verifier,
}

impl Provider {
    pub fn new(enforce: bool, reason: super::verify::Reason) -> Provider {
        Provider { rng: ZRng::new(), verifier: super::verify::Verifier::new(enforce, unix_now(), reason) }
    }
}

impl embedded_tls::CryptoProvider for Provider {
    type CipherSuite = embedded_tls::Aes128GcmSha256;
    type Signature = alloc::vec::Vec<u8>;

    fn rng(&mut self) -> impl embedded_tls::CryptoRngCore {
        &mut self.rng
    }

    fn verifier(&mut self) -> Result<&mut impl embedded_tls::TlsVerifier<Self::CipherSuite>, embedded_tls::TlsError> {
        Ok(&mut self.verifier)
    }
}
