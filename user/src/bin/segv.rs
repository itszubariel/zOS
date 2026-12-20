#![no_std]
#![no_main]

use ulib::println;

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    println!("about to touch memory I do not own");
    let p: *mut u8 = if args.get(1) == Some(&"kernel") { 0x100000 as *mut u8 } else { 0 as *mut u8 };
    unsafe { core::ptr::write_volatile(p, 1) };
    println!("not reached");
    0
}
