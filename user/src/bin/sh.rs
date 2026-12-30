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

