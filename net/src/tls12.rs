use super::tls::ZRng;
use super::verify;
use super::Tcp;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes128Gcm, Nonce};
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;
use hmac::{Hmac, Mac};
use p256::ecdh::EphemeralSecret;
use p256::elliptic_curve::sec1::ToEncodedPoint;
use rand_core::RngCore;
use p256::PublicKey;
use sha2::{Digest, Sha256};

const SUITES: [u16; 2] = [0xc02b, 0xc02f];
const SIG_ALGS: [u16; 8] = [0x0403, 0x0503, 0x0804, 0x0805, 0x0401, 0x0501, 0x0806, 0x0601];
const MAX_RECORD: usize = 16384 + 2048;

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("hmac accepts any key length");
    m.update(data);
    m.finalize().into_bytes().to_vec()
}

fn prf(secret: &[u8], label: &[u8], seed: &[u8], len: usize) -> Vec<u8> {
    let mut ls = label.to_vec();
    ls.extend_from_slice(seed);
    let mut a = hmac(secret, &ls);
    let mut out = Vec::with_capacity(len + 32);
    while out.len() < len {
        let mut m = a.clone();
        m.extend_from_slice(&ls);
        out.extend_from_slice(&hmac(secret, &m));
        a = hmac(secret, &a);
    }
    out.truncate(len);
    out
}

fn put16(v: &mut Vec<u8>, n: usize) {
    v.extend_from_slice(&(n as u16).to_be_bytes());
}

fn put24(v: &mut Vec<u8>, n: usize) {
    v.extend_from_slice(&(n as u32).to_be_bytes()[1..]);
}

fn ext(v: &mut Vec<u8>, ty: u16, body: &[u8]) {
    v.extend_from_slice(&ty.to_be_bytes());
    put16(v, body.len());
    v.extend_from_slice(body);
}

fn client_hello(random: &[u8; 32], host: &str) -> Vec<u8> {
    let mut exts = Vec::new();
    if !host.is_empty() && host.parse::<core::net::IpAddr>().is_err() {
        let mut sni = Vec::new();
        put16(&mut sni, host.len() + 3);
        sni.push(0);
        put16(&mut sni, host.len());
        sni.extend_from_slice(host.as_bytes());
        ext(&mut exts, 0, &sni);
    }
    ext(&mut exts, 0xff01, &[0]);
    ext(&mut exts, 10, &[0, 2, 0, 0x17]);
    ext(&mut exts, 11, &[1, 0]);
    let mut sa = Vec::new();
    put16(&mut sa, SIG_ALGS.len() * 2);
    for a in SIG_ALGS {
        sa.extend_from_slice(&a.to_be_bytes());
    }
    ext(&mut exts, 13, &sa);
    ext(&mut exts, 0x17, &[]);
    let mut body = alloc::vec![3u8, 3];
    body.extend_from_slice(random);
    body.push(0);
    put16(&mut body, SUITES.len() * 2);
    for s in SUITES {
        body.extend_from_slice(&s.to_be_bytes());
    }
    body.extend_from_slice(&[1, 0]);
    put16(&mut body, exts.len());
    body.extend_from_slice(&exts);
    let mut msg = alloc::vec![1u8];
    put24(&mut msg, body.len());
    msg.extend_from_slice(&body);
    msg
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.0.len() < n {
            return Err("the server sent a truncated handshake message".to_string());
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn u8(&mut self) -> Result<usize, String> {
        Ok(self.take(1)?[0] as usize)
    }
    fn u16(&mut self) -> Result<usize, String> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]) as usize)
    }
    fn u24(&mut self) -> Result<usize, String> {
        let b = self.take(3)?;
        Ok(((b[0] as usize) << 16) | ((b[1] as usize) << 8) | b[2] as usize)
    }
}

