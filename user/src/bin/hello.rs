#![no_std]
#![no_main]

use ulib::println;

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    println!("hello from ring 3, pid {}", ulib::getpid());
    if args.len() > 1 {
        println!("arguments: {}", args[1..].join(" "));
    }
    0
}
