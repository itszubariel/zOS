use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use const_oid::db::{rfc5280, rfc5912};
use const_oid::ObjectIdentifier;
use core::cell::RefCell;
use embedded_tls::{CertificateEntryRef, CertificateRef, CertificateVerifyRef, SignatureScheme, TlsCipherSuite, TlsError, TlsVerifier};
use sha2::{Digest, Sha256, Sha384, Sha512};
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::name::GeneralName;
use x509_cert::ext::pkix::{AuthorityInfoAccessSyntax, BasicConstraints, ExtendedKeyUsage, KeyUsage, KeyUsages, SubjectAltName};
use x509_cert::spki::SubjectPublicKeyInfoOwned;
use x509_cert::Certificate;

const MAX_DEPTH: usize = 6;
const ROOTS: &[u8] = include_bytes!("roots.bin");

pub type Reason = Rc<RefCell<Option<String>>>;

const MAX_EXTRA: usize = 24;

struct Extra {
    certs: Vec<Vec<u8>>,
    aia: Option<String>,
}

static mut EXTRA: Extra = Extra { certs: Vec::new(), aia: None };

fn extra() -> &'static mut Extra {
    unsafe { &mut *core::ptr::addr_of_mut!(EXTRA) }
}

pub fn take_aia() -> Option<String> {
    extra().aia.take()
}

pub fn add_intermediate(bytes: &[u8]) -> bool {
    let der = pem_to_der(bytes).unwrap_or_else(|| bytes.to_vec());
    let Ok(cert) = Certificate::from_der(&der) else { return false };
    if !may_sign(&cert, 0) {
        return false;
    }
    let ex = extra();
    if ex.certs.iter().any(|c| *c == der) {
        return false;
    }
    if ex.certs.len() >= MAX_EXTRA {
        ex.certs.remove(0);
    }
    ex.certs.push(der);
    true
}

fn pem_to_der(b: &[u8]) -> Option<Vec<u8>> {
    let t = core::str::from_utf8(b).ok()?;
    let start = t.find("-----BEGIN CERTIFICATE-----")? + 27;
    let end = t[start..].find("-----END CERTIFICATE-----")? + start;
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0);
    for ch in t[start..end].bytes() {
        let v = match ch {
            b'A'..=b'Z' => ch - b'A',
            b'a'..=b'z' => ch - b'a' + 26,
            b'0'..=b'9' => ch - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        } as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn aia_url(c: &Certificate) -> Option<String> {
    let e = extension(c, rfc5280::ID_PE_AUTHORITY_INFO_ACCESS)?;
    let aia = AuthorityInfoAccessSyntax::from_der(e.extn_value.as_bytes()).ok()?;
    for d in aia.0.iter() {
        if d.access_method == rfc5280::ID_AD_CA_ISSUERS {
            if let GeneralName::UniformResourceIdentifier(u) = &d.access_location {
                let u = u.as_str();
                if u.starts_with("http://") && u.len() < 300 {
                    return Some(u.to_string());
                }
            }
        }
    }
    None
}

fn missing_issuer(chain: &[Certificate]) -> Option<String> {
    let mut cur = 0;
    let mut seen = alloc::vec![0usize];
    loop {
        let c = &chain[cur];
        let issuer = c.tbs_certificate.issuer.to_der().ok()?;
        let next = chain.iter().enumerate().position(|(i, x)| !seen.contains(&i) && x.tbs_certificate.subject.to_der().ok().as_deref() == Some(&issuer[..]) && signed_by(c, x));
        match next {
            Some(n) => {
                seen.push(n);
                cur = n;
            }
            None => return aia_url(c),
        }
    }
}

pub fn roots() -> Vec<&'static [u8]> {
    let mut v = Vec::new();
    let mut i = 0;
    while i + 2 <= ROOTS.len() {
        let n = u16::from_be_bytes([ROOTS[i], ROOTS[i + 1]]) as usize;
        i += 2;
        if i + n > ROOTS.len() {
            break;
        }
        v.push(&ROOTS[i..i + n]);
        i += n;
    }
    v
}

pub struct Verifier {
    host: String,
    enforce: bool,
    now: Option<u64>,
    reason: Reason,
    leaf_key: Option<SubjectPublicKeyInfoOwned>,
    transcript: Option<Vec<u8>>,
}

impl Verifier {
    pub fn new(enforce: bool, now: Option<u64>, reason: Reason) -> Verifier {
        Verifier { host: String::new(), enforce, now, reason, leaf_key: None, transcript: None }
    }

    fn fail(&self, why: String) -> TlsError {
        *self.reason.borrow_mut() = Some(why);
        TlsError::InvalidCertificate
    }
}

impl<CS: TlsCipherSuite> TlsVerifier<CS> for Verifier {
    fn set_hostname_verification(&mut self, hostname: &str) -> Result<(), TlsError> {
        self.host = hostname.to_ascii_lowercase();
        Ok(())
    }

    fn verify_certificate(&mut self, transcript: &CS::Hash, cert: CertificateRef) -> Result<(), TlsError> {
        if !self.enforce {
            return Ok(());
        }
        let mut ders: Vec<&[u8]> = Vec::new();
        for e in cert.entries.iter() {
            match e {
                CertificateEntryRef::X509(der) => ders.push(der),
                CertificateEntryRef::RawPublicKey(_) => return Err(self.fail("the server sent a raw public key instead of a certificate".to_string())),
            }
        }
        let key = verify_chain(&ders, &self.host, self.now).map_err(|e| self.fail(e))?;
        self.leaf_key = Some(key);
        self.transcript = Some(transcript.clone().finalize().to_vec());
        Ok(())
    }

    fn verify_signature(&mut self, verify: CertificateVerifyRef) -> Result<(), TlsError> {
        if !self.enforce {
            return Ok(());
        }
        let (Some(key), Some(hash)) = (self.leaf_key.take(), self.transcript.take()) else {
            return Err(self.fail("handshake signature arrived before the certificate".to_string()));
        };
        let mut msg = alloc::vec![0x20u8; 64];
        msg.extend_from_slice(b"TLS 1.3, server CertificateVerify\x00");
        msg.extend_from_slice(&hash);
        let ok = match verify.signature_scheme {
            SignatureScheme::EcdsaSecp256r1Sha256 => ecdsa(&key, Hash::Sha256, &msg, verify.signature),
            SignatureScheme::EcdsaSecp384r1Sha384 => ecdsa(&key, Hash::Sha384, &msg, verify.signature),
            SignatureScheme::RsaPssRsaeSha256 => pss(&key, Hash::Sha256, &msg, verify.signature),
            SignatureScheme::RsaPssRsaeSha384 => pss(&key, Hash::Sha384, &msg, verify.signature),
            SignatureScheme::RsaPssRsaeSha512 => pss(&key, Hash::Sha512, &msg, verify.signature),
            _ => return Err(self.fail("the server used a signature scheme zOS does not support".to_string())),
        };
        if ok { Ok(()) } else { Err(self.fail("the server could not prove it owns the certificate (bad handshake signature)".to_string())) }
    }
}

pub fn verify_chain(ders: &[&[u8]], host: &str, now: Option<u64>) -> Result<SubjectPublicKeyInfoOwned, String> {
    let mut chain: Vec<Certificate> = Vec::new();
    for der in ders {
        chain.push(Certificate::from_der(der).map_err(|_| "a certificate in the chain is malformed".to_string())?);
    }
    if chain.is_empty() {
        return Err("the server sent no certificate".to_string());
    }
    for der in extra().certs.iter() {
        if let Ok(c) = Certificate::from_der(der) {
            chain.push(c);
        }
    }
    check_leaf(&chain[0], host, now)?;
    let anchors = roots();
    let names = crate::names::of_leaf(&chain[0]);
    let mut why: Option<String> = None;
    if let Err(e) = build_path(&chain, 0, &anchors, now, 0, &mut alloc::vec![0], &names, &mut why) {
        if let Some(w) = why {
            return Err(w);
        }
        extra().aia = missing_issuer(&chain);
        return Err(e);
    }
    Ok(chain[0].tbs_certificate.subject_public_key_info.clone())
}

pub fn verify_scheme(key: &SubjectPublicKeyInfoOwned, scheme: u16, msg: &[u8], sig: &[u8]) -> Option<bool> {
    Some(match scheme {
        0x0401 => pkcs1(key, Hash::Sha256, msg, sig),
        0x0501 => pkcs1(key, Hash::Sha384, msg, sig),
        0x0601 => pkcs1(key, Hash::Sha512, msg, sig),
        0x0403 => ecdsa(key, Hash::Sha256, msg, sig),
        0x0503 => ecdsa(key, Hash::Sha384, msg, sig),
        0x0804 => pss(key, Hash::Sha256, msg, sig),
        0x0805 => pss(key, Hash::Sha384, msg, sig),
        0x0806 => pss(key, Hash::Sha512, msg, sig),
        _ => return None,
    })
}

#[derive(Clone, Copy)]
enum Hash {
    Sha256,
    Sha384,
    Sha512,
}

fn digest(h: Hash, msg: &[u8]) -> Vec<u8> {
    match h {
        Hash::Sha256 => Sha256::digest(msg).to_vec(),
        Hash::Sha384 => Sha384::digest(msg).to_vec(),
        Hash::Sha512 => Sha512::digest(msg).to_vec(),
    }
}

fn ecdsa(key: &SubjectPublicKeyInfoOwned, h: Hash, msg: &[u8], sig: &[u8]) -> bool {
    use p256::ecdsa::signature::hazmat::PrehashVerifier;
    let Some(point) = key.subject_public_key.as_bytes() else { return false };
    let Some(curve) = key.algorithm.parameters.as_ref().and_then(|p| p.decode_as::<ObjectIdentifier>().ok()) else { return false };
    let hash = digest(h, msg);
    if curve == rfc5912::SECP_256_R_1 {
        let (Ok(vk), Ok(s)) = (p256::ecdsa::VerifyingKey::from_sec1_bytes(point), p256::ecdsa::Signature::from_der(sig)) else { return false };
        vk.verify_prehash(&hash, &s).is_ok()
    } else if curve == rfc5912::SECP_384_R_1 {
        let (Ok(vk), Ok(s)) = (p384::ecdsa::VerifyingKey::from_sec1_bytes(point), p384::ecdsa::Signature::from_der(sig)) else { return false };
        vk.verify_prehash(&hash, &s).is_ok()
    } else {
        false
    }
}

fn rsa_key(key: &SubjectPublicKeyInfoOwned) -> Option<rsa::RsaPublicKey> {
    use rsa::pkcs1::DecodeRsaPublicKey;
    if key.algorithm.oid != rfc5912::RSA_ENCRYPTION {
        return None;
    }
    rsa::RsaPublicKey::from_pkcs1_der(key.subject_public_key.as_bytes()?).ok()
}

fn pkcs1(key: &SubjectPublicKeyInfoOwned, h: Hash, msg: &[u8], sig: &[u8]) -> bool {
    use rsa::signature::Verifier;
    let Some(pk) = rsa_key(key) else { return false };
    let Ok(s) = rsa::pkcs1v15::Signature::try_from(sig) else { return false };
    match h {
        Hash::Sha256 => rsa::pkcs1v15::VerifyingKey::<Sha256>::new(pk).verify(msg, &s).is_ok(),
        Hash::Sha384 => rsa::pkcs1v15::VerifyingKey::<Sha384>::new(pk).verify(msg, &s).is_ok(),
        Hash::Sha512 => rsa::pkcs1v15::VerifyingKey::<Sha512>::new(pk).verify(msg, &s).is_ok(),
    }
}

fn pss(key: &SubjectPublicKeyInfoOwned, h: Hash, msg: &[u8], sig: &[u8]) -> bool {
    use rsa::signature::Verifier;
    let Some(pk) = rsa_key(key) else { return false };
    let Ok(s) = rsa::pss::Signature::try_from(sig) else { return false };
    match h {
        Hash::Sha256 => rsa::pss::VerifyingKey::<Sha256>::new(pk).verify(msg, &s).is_ok(),
        Hash::Sha384 => rsa::pss::VerifyingKey::<Sha384>::new(pk).verify(msg, &s).is_ok(),
        Hash::Sha512 => rsa::pss::VerifyingKey::<Sha512>::new(pk).verify(msg, &s).is_ok(),
    }
}

fn signed_by(cert: &Certificate, issuer: &Certificate) -> bool {
    let Ok(tbs) = cert.tbs_certificate.to_der() else { return false };
    let Some(sig) = cert.signature.as_bytes() else { return false };
    let key = &issuer.tbs_certificate.subject_public_key_info;
    let alg = cert.signature_algorithm.oid;
    if alg == rfc5912::SHA_256_WITH_RSA_ENCRYPTION {
        pkcs1(key, Hash::Sha256, &tbs, sig)
    } else if alg == rfc5912::SHA_384_WITH_RSA_ENCRYPTION {
        pkcs1(key, Hash::Sha384, &tbs, sig)
    } else if alg == rfc5912::SHA_512_WITH_RSA_ENCRYPTION {
        pkcs1(key, Hash::Sha512, &tbs, sig)
    } else if alg == rfc5912::ECDSA_WITH_SHA_256 {
        ecdsa(key, Hash::Sha256, &tbs, sig)
    } else if alg == rfc5912::ECDSA_WITH_SHA_384 {
        ecdsa(key, Hash::Sha384, &tbs, sig)
    } else if alg == rfc5912::ECDSA_WITH_SHA_512 {
        ecdsa(key, Hash::Sha512, &tbs, sig)
    } else {
        false
    }
}

fn extension<'a>(c: &'a Certificate, oid: ObjectIdentifier) -> Option<&'a x509_cert::ext::Extension> {
    c.tbs_certificate.extensions.as_ref()?.iter().find(|e| e.extn_id == oid)
}

fn unix(t: x509_cert::time::Time) -> u64 {
    t.to_unix_duration().as_secs()
}

fn in_validity(c: &Certificate, now: Option<u64>) -> Result<(), String> {
    let Some(now) = now else { return Ok(()) };
    let v = &c.tbs_certificate.validity;
    if now < unix(v.not_before) {
        return Err("a certificate in the chain is not valid yet (is the clock right?)".to_string());
    }
    if now > unix(v.not_after) {
        return Err("a certificate in the chain has expired (or the clock is wrong)".to_string());
    }
    Ok(())
}

fn name_matches(pattern: &str, host: &str) -> bool {
    let p = pattern.trim_end_matches('.').to_ascii_lowercase();
    let h = host.trim_end_matches('.');
    if let Some(rest) = p.strip_prefix("*.") {
        if rest.matches('.').count() < 1 || rest.contains('*') {
            return false;
        }
        return match h.split_once('.') {
            Some((first, tail)) => !first.is_empty() && !first.starts_with("xn--") && tail == rest,
            None => false,
        };
    }
    !p.contains('*') && p == h
}

fn check_leaf(leaf: &Certificate, host: &str, now: Option<u64>) -> Result<(), String> {
    in_validity(leaf, now)?;
    if let Some(e) = extension(leaf, rfc5280::ID_CE_EXT_KEY_USAGE) {
        let eku = ExtendedKeyUsage::from_der(e.extn_value.as_bytes()).map_err(|_| "malformed extended key usage".to_string())?;
        if !eku.0.iter().any(|o| *o == rfc5280::ID_KP_SERVER_AUTH || *o == rfc5280::ANY_EXTENDED_KEY_USAGE) {
            return Err("the certificate is not meant for web servers".to_string());
        }
    }
    let san = extension(leaf, rfc5280::ID_CE_SUBJECT_ALT_NAME).ok_or_else(|| "the certificate lists no site names".to_string())?;
    let names = SubjectAltName::from_der(san.extn_value.as_bytes()).map_err(|_| "malformed subject alternative names".to_string())?;
    let ip = crate::url::parse_ipv4(host).map(|a| a.octets());
    let ok = names.0.iter().any(|n| match n {
        GeneralName::DnsName(d) => ip.is_none() && name_matches(d.as_str(), host),
        GeneralName::IpAddress(b) => ip.map(|i| b.as_bytes() == i).unwrap_or(false),
        _ => false,
    });
    if ok { Ok(()) } else { Err(format!("the certificate is not for {}", host)) }
}

fn may_sign(ca: &Certificate, below: usize) -> bool {
    let Some(e) = extension(ca, rfc5280::ID_CE_BASIC_CONSTRAINTS) else { return false };
    let Ok(bc) = BasicConstraints::from_der(e.extn_value.as_bytes()) else { return false };
    if !bc.ca {
        return false;
    }
    if let Some(max) = bc.path_len_constraint {
        if below > max as usize {
            return false;
        }
    }
    if let Some(e) = extension(ca, rfc5280::ID_CE_KEY_USAGE) {
        let Ok(ku) = KeyUsage::from_der(e.extn_value.as_bytes()) else { return false };
        if !ku.0.contains(KeyUsages::KeyCertSign) {
            return false;
        }
    }
    true
}

fn build_path(chain: &[Certificate], at: usize, anchors: &[&[u8]], now: Option<u64>, below: usize, used: &mut Vec<usize>, names: &crate::names::Names, why: &mut Option<String>) -> Result<(), String> {
    if used.len() > MAX_DEPTH {
        return Err("the certificate chain is too long".to_string());
    }
    let cert = &chain[at];
    let issuer_der = cert.tbs_certificate.issuer.to_der().map_err(|_| "malformed issuer name".to_string())?;
    for der in anchors {
        let Ok(root) = Certificate::from_der(der) else { continue };
        let Ok(subject) = root.tbs_certificate.subject.to_der() else { continue };
        if subject != issuer_der {
            continue;
        }
        if may_sign(&root, below) && signed_by(cert, &root) {
            match crate::names::allowed(&root, names) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    *why = Some(e);
                    continue;
                }
            }
        }
    }
    for (i, cand) in chain.iter().enumerate() {
        if i == at || used.contains(&i) {
            continue;
        }
        let Ok(subject) = cand.tbs_certificate.subject.to_der() else { continue };
        if subject != issuer_der || !may_sign(cand, below) || in_validity(cand, now).is_err() || !signed_by(cert, cand) {
            continue;
        }
        if let Err(e) = crate::names::allowed(cand, names) {
            *why = Some(e);
            continue;
        }
        used.push(i);
        let r = build_path(chain, i, anchors, now, below + 1, used, names, why);
        used.pop();
        if r.is_ok() {
            return Ok(());
        }
    }
    Err("the certificate is not signed by a trusted authority".to_string())
}
