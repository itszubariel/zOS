#![no_std]
#![no_main]

extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;
use ulib::{print, println};

const W: usize = 32;
const H: usize = 12;

fn step(g: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let mut n = vec![vec![false; W]; H];
    for y in 0..H {
        for x in 0..W {
            let mut c = 0;
            for dy in [H - 1, 0, 1] {
                for dx in [W - 1, 0, 1] {
                    if (dy, dx) != (0, 0) && g[(y + dy) % H][(x + dx) % W] {
                        c += 1;
                    }
                }
            }
            n[y][x] = matches!((g[y][x], c), (true, 2) | (true, 3) | (false, 3));
        }
    }
    n
}

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let gens: u32 = args.get(1).and_then(|a| a.parse().ok()).filter(|&n| n >= 1 && n <= 500).unwrap_or(24);
    let mut g = vec![vec![false; W]; H];
    for (x, y) in [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2), (12, 5), (13, 5), (14, 5), (20, 8), (21, 8), (20, 9), (21, 9)] {
        g[y][x] = true;
    }
    for n in 0..gens {
        println!("generation {}", n);
        for row in &g {
            for &c in row {
                print!("{}", if c { '#' } else { '.' });
            }
            println!();
        }
        g = step(&g);
        ulib::sleep_ms(180);
    }
    0
}
