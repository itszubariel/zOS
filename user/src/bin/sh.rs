#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use ulib::{print, println};

struct Stage {
    words: Vec<String>,
    out: Option<(String, bool)>,
    input: Option<String>,
}

fn parse(line: &str, status: i32) -> Vec<Stage> {
    let line = line.replace("$?", &status.to_string());
    let mut stages = Vec::new();
    for part in line.split('|') {
        let mut st = Stage { words: Vec::new(), out: None, input: None };
        let mut it = part.split_whitespace();
        while let Some(w) = it.next() {
            match w {
                ">" => st.out = it.next().map(|f| (f.to_string(), false)),
                ">>" => st.out = it.next().map(|f| (f.to_string(), true)),
                "<" => st.input = it.next().map(|f| f.to_string()),
                _ => st.words.push(w.to_string()),
            }
        }
        stages.push(st);
    }
    stages
}

fn child(st: &Stage, stdin: i32, stdout: i32, close: &[i32]) -> ! {
    if stdin != 0 {
        ulib::dup2(stdin, 0);
    }
    if stdout != 1 {
        ulib::dup2(stdout, 1);
    }
    for fd in close {
        ulib::close(*fd as i64);
    }
    if let Some(f) = &st.input {
        let fd = ulib::open(f, 0);
        if fd < 0 {
            println!("sh: cannot open {}", f);
            ulib::exit(1);
        }
        ulib::dup2(fd as i32, 0);
    }
    if let Some((f, append)) = &st.out {
        let fd = ulib::open(f, if *append { 2 } else { 1 });
        if fd < 0 {
            println!("sh: cannot write {}", f);
            ulib::exit(1);
        }
        ulib::dup2(fd as i32, 1);
    }
    let args: Vec<&str> = st.words[1..].iter().map(|s| s.as_str()).collect();
    ulib::exec(&st.words[0], &args);
    println!("sh: {}: command not found", st.words[0]);
    ulib::exit(127)
}

