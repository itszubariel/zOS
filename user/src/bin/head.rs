#![no_std]
#![no_main]

use ulib::println;

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let mut n = 10usize;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "-n" && i + 1 < args.len() {
            n = args[i + 1].parse().unwrap_or(10);
            i += 1;
        } else if let Some(v) = args[i].strip_prefix('-') {
            n = v.parse().unwrap_or(10);
        }
        i += 1;
    }
    let mut seen = 0;
    while seen < n {
        match ulib::read_line() {
            Some(l) => println!("{}", l),
            None => break,
        }
        seen += 1;
    }
    0
}
