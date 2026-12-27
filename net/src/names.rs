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

