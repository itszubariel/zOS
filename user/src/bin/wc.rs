#![no_std]
#![no_main]

use ulib::println;

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let mut total = (0, 0, 0);
    for p in &args[1..] {
        let Some(d) = ulib::read_file(p) else {
            println!("wc: {}: cannot open", p);
            return 1;
        };
        let lines = d.iter().filter(|&&b| b == b'\n').count();
        let words = core::str::from_utf8(&d).map(|s| s.split_whitespace().count()).unwrap_or(0);
        println!("{:>6} {:>6} {:>6} {}", lines, words, d.len(), p);
        total = (total.0 + lines, total.1 + words, total.2 + d.len());
    }
    if args.len() > 2 {
        println!("{:>6} {:>6} {:>6} total", total.0, total.1, total.2);
    }
    0
}
