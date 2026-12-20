use super::ac97;
use alloc::string::String;
use alloc::vec::Vec;

pub const RATE: u32 = 48000;

pub fn init() -> bool {
    ac97::init()
}

pub fn present() -> bool {
    ac97::dev().is_some()
}

pub fn device_name() -> &'static str {
    "Intel AC'97"
}

pub fn poll() {
    if let Some(d) = ac97::dev() {
        d.poll();
    }
}

pub fn busy() -> bool {
    ac97::dev().map(|d| d.busy()).unwrap_or(false)
}

pub fn stop() {
    if let Some(d) = ac97::dev() {
        d.stop();
    }
}

pub fn volume() -> u8 {
    ac97::dev().map(|d| d.volume).unwrap_or(0)
}

pub fn set_volume(v: u8) {
    if let Some(d) = ac97::dev() {
        d.set_volume(v);
    }
}

pub fn play_pcm(stereo48k: &[i16]) -> bool {
    match ac97::dev() {
        Some(d) => {
            d.queue(stereo48k);
            true
        }
        None => false,
    }
}

pub fn sine(phase: u16) -> i32 {
    let half = (phase & 0x7FFF) as i64;
    let u = half * (32768 - half);
    let s = (16 * u * 32767) / (5 * (1i64 << 30) - 4 * u);
    if phase & 0x8000 != 0 { -(s as i32) } else { s as i32 }
}

pub fn tone(freq: u32, ms: u32, rate: u32, amp: i32, out: &mut Vec<i16>) {
    let n = (rate as u64 * ms as u64 / 1000) as usize;
    let step = ((freq as u64) << 16) / rate as u64;
    let fade = (rate as usize / 100).min(n / 2).max(1);
    let mut ph: u64 = 0;
    for i in 0..n {
        let env = if i < fade { i as i32 * 256 / fade as i32 } else if n - i < fade { (n - i) as i32 * 256 / fade as i32 } else { 256 };
        let v = sine((ph & 0xFFFF) as u16) * amp / 100 * env / 256;
        out.push(v as i16);
        ph += step;
    }
}

pub fn silence(ms: u32, rate: u32, out: &mut Vec<i16>) {
    for _ in 0..(rate as u64 * ms as u64 / 1000) {
        out.push(0);
    }
}

pub fn beep(freq: u32, ms: u32) -> bool {
    let freq = freq.clamp(20, 20000);
    let ms = ms.clamp(10, 5000);
    let mut mono = Vec::new();
    tone(freq, ms, RATE, 40, &mut mono);
    let mut st = Vec::with_capacity(mono.len() * 2);
    for s in mono {
        st.push(s);
        st.push(s);
    }
    play_pcm(&st)
}

pub fn chime() -> bool {
    let mut mono = Vec::new();
    for (f, ms) in [(659, 140), (784, 140), (1047, 360)] {
        tone(f, ms, RATE, 28, &mut mono);
    }
    let mut st = Vec::with_capacity(mono.len() * 2);
    for s in mono {
        st.push(s);
        st.push(s);
    }
    play_pcm(&st)
}

