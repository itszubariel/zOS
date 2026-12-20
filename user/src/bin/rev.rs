#![no_std]
#![no_main]

extern crate alloc;
use alloc::string::String;
use ulib::println;

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    if args.len() > 1 {
        for f in &args[1..] {
            let Some(d) = ulib::read_file(f) else {
                println!("rev: {}: cannot open", f);
                return 1;
            };
            for l in String::from_utf8_lossy(&d).lines() {
                println!("{}", l.chars().rev().collect::<String>());
            }
        }
        return 0;
    }
    while let Some(l) = ulib::read_line() {
        println!("{}", l.chars().rev().collect::<String>());
    }
    0
}
