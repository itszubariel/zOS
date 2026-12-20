#![no_std]
#![no_main]

use ulib::{print, println};

const ONE: i64 = 1 << 12;

#[unsafe(no_mangle)]
pub fn main(_args: &[&str]) -> i32 {
    let ramp = b" .:-=+*#%@";
    for py in 0..24 {
        for px in 0..72 {
            let cr = (px as i64 * 3 * ONE) / 72 - 2 * ONE - ONE / 4;
            let ci = (py as i64 * 2 * ONE) / 24 - ONE;
            let (mut zr, mut zi) = (0i64, 0i64);
            let mut n = 0;
            while n < 40 {
                let r2 = (zr * zr) >> 12;
                let i2 = (zi * zi) >> 12;
                if r2 + i2 > 4 * ONE {
                    break;
                }
                zi = ((2 * zr * zi) >> 12) + ci;
                zr = r2 - i2 + cr;
                n += 1;
            }
            let idx = if n >= 40 { 9 } else { (n * 9 / 40).min(8) };
            print!("{}", ramp[idx] as char);
        }
        println!();
    }
    0
}
