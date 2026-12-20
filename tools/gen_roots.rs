use std::env;
use std::fs;
use std::process;

fn b64(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: gen_roots <ca-bundle.pem> <out.bin>");
        process::exit(2);
    }
    let pem = fs::read_to_string(&args[1]).expect("read bundle");
    let mut out = Vec::new();
    let mut count = 0;
    let mut cur: Option<String> = None;
    for line in pem.lines() {
        if line.starts_with("-----BEGIN CERTIFICATE-----") {
            cur = Some(String::new());
        } else if line.starts_with("-----END CERTIFICATE-----") {
            if let Some(body) = cur.take() {
                let der = b64(&body);
                assert!(der.len() < 65536 && der.first() == Some(&0x30), "bad certificate");
                out.extend_from_slice(&(der.len() as u16).to_be_bytes());
                out.extend_from_slice(&der);
                count += 1;
            }
        } else if let Some(b) = cur.as_mut() {
            b.push_str(line.trim());
        }
    }
    fs::write(&args[2], &out).expect("write output");
    println!("{} roots, {} bytes", count, out.len());
}
