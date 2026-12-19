use std::process::Command;
use std::{env, fs};

fn word(d: &[u8], i: usize) -> usize {
    u32::from_le_bytes(d[i * 4..i * 4 + 4].try_into().unwrap()) as usize
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let src = args.get(1).map(String::as_str).unwrap_or("/usr/share/kbd/consolefonts/Lat2-Terminus16.psfu.gz");
    let dst = args.get(2).map(String::as_str).unwrap_or("gfx/src/font.bin");
    let run = Command::new("gzip").args(["-dc", src]).output().expect("failed to run gzip");
    assert!(run.status.success(), "gzip could not read {src}");
    let d = run.stdout;
    let (h, off) = if d[..2] == [0x36, 0x04] { (d[3] as usize, 4) } else { (word(&d, 6), word(&d, 2)) };
    assert_eq!(h, 16);
    let mut out = Vec::new();
    for c in 32..127 {
        out.extend_from_slice(&d[off + c * h..off + (c + 1) * h]);
    }
    fs::write(dst, &out).expect("failed to write font");
    println!("{} bytes", out.len());
}
