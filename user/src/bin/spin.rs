#![no_std]
#![no_main]

use ulib as _;

#[unsafe(no_mangle)]
pub fn main(_args: &[&str]) -> i32 {
    let mut x: u64 = 0;
    loop {
        x = core::hint::black_box(x.wrapping_add(1));
    }
}
