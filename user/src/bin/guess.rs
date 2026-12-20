#![no_std]
#![no_main]

use ulib::{print, println};

#[unsafe(no_mangle)]
pub fn main(_args: &[&str]) -> i32 {
    let mut seed = ulib::uptime_ms().wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    seed ^= seed >> 29;
    let secret = (seed % 100) as i64 + 1;
    println!("I am thinking of a number from 1 to 100. You have 7 tries.");
    for turn in 1..=7 {
        print!("guess {}> ", turn);
        let Some(line) = ulib::read_line() else { return 0 };
        let Ok(g) = line.trim().parse::<i64>() else {
            println!("a number, please");
            continue;
        };
        if g == secret {
            println!("yes! it was {} and you needed {} tries", secret, turn);
            return 0;
        }
        println!("{}", if g < secret { "higher" } else { "lower" });
    }
    println!("out of tries, it was {}", secret);
    1
}
