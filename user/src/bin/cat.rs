#![no_std]
#![no_main]

use ulib::{println, write};

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    if args.len() < 2 {
        let mut b = [0u8; 512];
        loop {
            let n = ulib::read(0, &mut b);
            if n <= 0 {
                return 0;
            }
            write(1, &b[..n as usize]);
        }
    }
    let mut code = 0;
    for p in &args[1..] {
        match ulib::read_file(p) {
            Some(d) => {
                write(1, &d);
            }
            None => {
                println!("cat: {}: cannot open", p);
                code = 1;
            }
        }
    }
    code
}
