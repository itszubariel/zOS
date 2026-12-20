#![no_std]
#![no_main]

use ulib::println;

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let dir = if args.len() > 1 { args[1] } else { "." };
    match ulib::read_dir(dir) {
        Some(names) => {
            for n in names {
                println!("{}", n);
            }
            0
        }
        None => {
            println!("ls: {}: not a directory", dir);
            1
        }
    }
}
