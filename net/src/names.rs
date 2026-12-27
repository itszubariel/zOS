use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use const_oid::db::rfc5280;
use x509_cert::der::Decode;
use x509_cert::ext::pkix::name::GeneralName;
use x509_cert::ext::pkix::{NameConstraints, SubjectAltName};
use x509_cert::Certificate;

pub struct Names {
    pub dns: Vec<String>,
    pub ips: Vec<Vec<u8>>,
}

pub fn of_leaf(leaf: &Certificate) -> Names {
    let mut n = Names { dns: Vec::new(), ips: Vec::new() };
    let Some(exts) = leaf.tbs_certificate.extensions.as_ref() else { return n };
    let Some(e) = exts.iter().find(|e| e.extn_id == rfc5280::ID_CE_SUBJECT_ALT_NAME) else { return n };
    let Ok(san) = SubjectAltName::from_der(e.extn_value.as_bytes()) else { return n };
    for g in san.0.iter() {
        match g {
            GeneralName::DnsName(d) => n.dns.push(d.as_str().to_ascii_lowercase()),
            GeneralName::IpAddress(b) => n.ips.push(b.as_bytes().to_vec()),
            _ => {}
        }
    }
    n
}

fn dns_in(name: &str, base: &str) -> bool {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    let base = base.trim_end_matches('.').to_ascii_lowercase();
    if base.is_empty() {
        return true;
    }
    if let Some(sub) = base.strip_prefix('.') {
        return name.ends_with(&base) && name.len() > sub.len();
    }
    name == base || (name.len() > base.len() && name.ends_with(&base) && name.as_bytes()[name.len() - base.len() - 1] == b'.')
}

fn ip_in(ip: &[u8], base: &[u8]) -> bool {
    let n = ip.len();
    if base.len() != n * 2 {
        return false;
    }
    (0..n).all(|i| ip[i] & base[n + i] == base[i] & base[n + i])
}

