#![no_std]
#![no_main]

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let word = if args.len() > 1 { args[1..].join(" ") } else { alloc::string::String::from("y") };
    let mut line = word.into_bytes();
    line.push(b'\n');
    let mut chunk = alloc::vec::Vec::new();
    for _ in 0..64 {
        chunk.extend_from_slice(&line);
    }
    loop {
        if ulib::write(1, &chunk) < 0 {
            return 1;
        }
    }
}

extern crate alloc;
