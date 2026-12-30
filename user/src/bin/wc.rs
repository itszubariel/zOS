#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use ulib::println;

fn read_stdin() -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        let n = ulib::read(0, &mut buf);
        if n <= 0 {
            break;
        }
        out.extend_from_slice(&buf[..n as usize]);
    }
    out
}

fn counts(d: &[u8]) -> (usize, usize, usize) {
    let lines = d.iter().filter(|&&b| b == b'\n').count();
    let words = core::str::from_utf8(d).map(|s| s.split_whitespace().count()).unwrap_or(0);
    (lines, words, d.len())
}

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    if args.len() < 2 {
        let (l, w, b) = counts(&read_stdin());
        println!("{:>6} {:>6} {:>6}", l, w, b);
        return 0;
    }
    let mut total = (0, 0, 0);
    for p in &args[1..] {
        let Some(d) = ulib::read_file(p) else {
            println!("wc: {}: cannot open", p);
            return 1;
        };
        let (lines, words, bytes) = counts(&d);
        println!("{:>6} {:>6} {:>6} {}", lines, words, bytes, p);
        total = (total.0 + lines, total.1 + words, total.2 + bytes);
    }
    if args.len() > 2 {
        println!("{:>6} {:>6} {:>6} total", total.0, total.1, total.2);
    }
    0
}
