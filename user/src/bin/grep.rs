#![no_std]
#![no_main]

extern crate alloc;
use alloc::string::String;
use ulib::println;

fn scan(name: Option<&str>, text: &str, pat: &str, ignore_case: bool, number: bool) -> usize {
    let needle = if ignore_case { pat.to_lowercase() } else { String::from(pat) };
    let mut hits = 0;
    for (i, line) in text.lines().enumerate() {
        let found = if ignore_case { line.to_lowercase().contains(needle.as_str()) } else { line.contains(needle.as_str()) };
        if found {
            hits += 1;
            match (name, number) {
                (Some(n), true) => println!("{}:{}:{}", n, i + 1, line),
                (Some(n), false) => println!("{}:{}", n, line),
                (None, true) => println!("{}:{}", i + 1, line),
                (None, false) => println!("{}", line),
            }
        }
    }
    hits
}

#[unsafe(no_mangle)]
pub fn main(args: &[&str]) -> i32 {
    let mut ignore_case = false;
    let mut number = false;
    let mut rest = alloc::vec::Vec::new();
    for a in &args[1..] {
        match *a {
            "-i" => ignore_case = true,
            "-n" => number = true,
            _ => rest.push(*a),
        }
    }
    let Some(pat) = rest.first().copied() else {
        println!("usage: grep [-i] [-n] <text> [file...]   (reads standard input without files)");
        return 2;
    };
    let files = &rest[1..];
    let mut hits = 0;
    if files.is_empty() {
        let mut all = String::new();
        while let Some(l) = ulib::read_line() {
            all.push_str(&l);
            all.push('\n');
        }
        hits += scan(None, &all, pat, ignore_case, number);
    } else {
        for f in files {
            let Some(d) = ulib::read_file(f) else {
                println!("grep: {}: cannot open", f);
                return 2;
            };
            let text = String::from_utf8_lossy(&d);
            hits += scan(if files.len() > 1 { Some(f) } else { None }, &text, pat, ignore_case, number);
        }
    }
    if hits == 0 { 1 } else { 0 }
}
