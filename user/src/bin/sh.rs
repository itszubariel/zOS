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

fn run_line(line: &str, status: &mut i32) {
    let stages = parse(line, *status);
    if stages.iter().any(|s| s.words.is_empty()) {
        println!("sh: syntax error");
        *status = 2;
        return;
    }
    if stages.len() == 1 {
        let w = &stages[0].words;
        match w[0].as_str() {
            "cd" => {
                let to = w.get(1).map(|s| s.as_str()).unwrap_or("/home/guest");
                if ulib::chdir(to) {
                    *status = 0;
                } else {
                    println!("sh: cd: {}: no such directory", to);
                    *status = 1;
                }
                return;
            }
            "exit" => ulib::exit(w.get(1).and_then(|s| s.parse().ok()).unwrap_or(*status)),
            "pwd" => {
                println!("{}", ulib::cwd());
                *status = 0;
                return;
            }
            _ => {}
        }
    }
    let n = stages.len();
    let mut pids: Vec<i64> = Vec::new();
    let mut prev_read = 0;
    let mut open_fds: Vec<i32> = Vec::new();
    for (i, st) in stages.iter().enumerate() {
        let (mut rd, mut wr) = (0, 1);
        if i + 1 < n {
            let Some((r, w)) = ulib::pipe() else {
                println!("sh: pipe failed");
                break;
            };
            rd = r;
            wr = w;
            open_fds.push(r);
            open_fds.push(w);
        }
        let pid = ulib::fork();
        if pid == 0 {
            let close: Vec<i32> = open_fds.clone();
            child(st, prev_read, wr, &close);
        }
        if pid < 0 {
            println!("sh: fork failed");
            break;
        }
        pids.push(pid);
        if prev_read != 0 {
            ulib::close(prev_read as i64);
            open_fds.retain(|f| *f != prev_read);
        }
        if wr != 1 {
            ulib::close(wr as i64);
            open_fds.retain(|f| *f != wr);
        }
        prev_read = if i + 1 < n { rd } else { 0 };
    }
    for fd in &open_fds {
        ulib::close(*fd as i64);
    }
    let last = pids.last().copied();
    for pid in pids {
        if let Some((_, code)) = ulib::wait(pid) {
            if Some(pid) == last {
                *status = code;
            }
        }
    }
}

#[unsafe(no_mangle)]
pub fn main(_args: &[&str]) -> i32 {
    let mut status = 0;
    println!("zOS mini shell: pipes (|), redirects (> >> <), cd, pwd, exit, $?");
    ulib::ignore_signal(ulib::SIGINT);
    loop {
        print!("sh$ ");
        let Some(line) = ulib::read_line() else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        run_line(line, &mut status);
    }
    status
}
