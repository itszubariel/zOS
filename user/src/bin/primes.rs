#![no_std]
#![no_main]

extern crate alloc;
use alloc::vec;
use ulib::{print, println};

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let limit: usize = match args.get(1) {
        None => 100,
        Some(a) => match a.parse() {
            Ok(n) if n >= 2 && n <= 5_000_000 => n,
            _ => {
                println!("usage: primes [limit 2..5000000]");
                return 1;
            }
        },
    };
    let mut composite = vec![false; limit + 1];
    let mut count = 0;
    let mut i = 2;
    while i <= limit {
        if !composite[i] {
            count += 1;
            if limit <= 2000 {
                print!("{:>5}", i);
                if count % 12 == 0 {
                    println!();
                }
            }
            let mut j = i * i;
            while j <= limit {
                composite[j] = true;
                j += i;
            }
        }
        i += 1;
    }
    if limit <= 2000 && count % 12 != 0 {
        println!();
    }
    println!("{} primes up to {}", count, limit);
    0
}
