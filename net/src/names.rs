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

