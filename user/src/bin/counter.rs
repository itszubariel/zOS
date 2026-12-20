#![no_std]
#![no_main]

use ulib::println;

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let n: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    for i in 1..=n {
        println!("pid {} tick {}/{} at {} ms", ulib::getpid(), i, n, ulib::uptime_ms());
        ulib::sleep_ms(500);
    }
    0
}
