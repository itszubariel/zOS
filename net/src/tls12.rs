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

