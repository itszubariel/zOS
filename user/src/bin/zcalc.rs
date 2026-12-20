#![no_std]
#![no_main]

extern crate alloc;
use ulib::{print, println};

#[unsafe(no_mangle)]
pub fn main(_args: &[&str]) -> i32 {
    println!("tiny user-mode calculator, one 'a op b' per line, empty line quits");
    loop {
        print!("> ");
        let Some(line) = ulib::read_line() else { return 0 };
        let parts: alloc::vec::Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            return 0;
        }
        if parts.len() != 3 {
            println!("usage: a op b");
            continue;
        }
        let (Ok(a), Ok(b)) = (parts[0].parse::<i64>(), parts[2].parse::<i64>()) else {
            println!("numbers only");
            continue;
        };
        match parts[1] {
            "+" => println!("{}", a + b),
            "-" => println!("{}", a - b),
            "*" => println!("{}", a * b),
            "/" if b != 0 => println!("{}", a / b),
            _ => println!("bad operator"),
        }
    }
}
