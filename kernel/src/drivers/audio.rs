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

pub fn wav_bytes(mono: &[i16], rate: u32) -> Vec<u8> {
    let data_len = (mono.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in mono {
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
}

pub fn demo_files() -> [(&'static str, Vec<u8>); 3] {
    let rate = 16000;
    let mut chime = Vec::new();
    for (f, ms) in [(659, 180), (784, 180), (1047, 420)] {
        tone(f, ms, rate, 45, &mut chime);
    }
    let mut scale = Vec::new();
    for f in [262, 294, 330, 349, 392, 440, 494, 523] {
        tone(f, 260, rate, 45, &mut scale);
    }
    let mut alert = Vec::new();
    for _ in 0..3 {
        tone(880, 150, rate, 45, &mut alert);
        silence(60, rate, &mut alert);
        tone(660, 150, rate, 45, &mut alert);
        silence(60, rate, &mut alert);
    }
    [("chime.wav", wav_bytes(&chime, rate)), ("scale.wav", wav_bytes(&scale, rate)), ("alert.wav", wav_bytes(&alert, rate))]
}

pub struct Wav {
    pub stereo48k: Vec<i16>,
    pub ms: u32,
}

fn le16(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?))
}
fn le32(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}

pub fn decode_wav(d: &[u8]) -> Result<Wav, String> {
    if d.len() < 44 || &d[0..4] != b"RIFF" || &d[8..12] != b"WAVE" {
        return Err(String::from("not a WAV file"));
    }
    let mut pos = 12;
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= d.len() {
        let id = &d[pos..pos + 4];
        let len = le32(d, pos + 4).unwrap_or(0) as usize;
        let body = &d[(pos + 8).min(d.len())..(pos + 8 + len).min(d.len())];
        if id == b"fmt " && body.len() >= 16 {
            fmt = Some((le16(body, 0).unwrap_or(0), le16(body, 2).unwrap_or(0), le32(body, 4).unwrap_or(0), le16(body, 14).unwrap_or(0)));
        } else if id == b"data" {
            data = Some(body);
        }
        pos += 8 + len + (len & 1);
    }
    let (tag, ch, rate, bits) = fmt.ok_or_else(|| String::from("missing fmt chunk"))?;
    let data = data.ok_or_else(|| String::from("missing data chunk"))?;
    if tag != 1 {
        return Err(String::from("only uncompressed PCM WAV files are supported"));
    }
    if !(ch == 1 || ch == 2) || !(bits == 8 || bits == 16) || rate < 4000 || rate > 192_000 {
        return Err(alloc::format!("unsupported format: {} ch, {} bit, {} Hz", ch, bits, rate));
    }
    let bytes = (bits / 8) as usize;
    let frame = bytes * ch as usize;
    let frames = data.len() / frame;
    let sample = |f: usize, c: usize| -> i32 {
        let o = f * frame + c * bytes;
        if bits == 16 { i16::from_le_bytes([data[o], data[o + 1]]) as i32 } else { (data[o] as i32 - 128) << 8 }
    };
    let out_frames = (frames as u64 * RATE as u64 / rate as u64) as usize;
    if out_frames > RATE as usize * 600 {
        return Err(String::from("file is longer than 10 minutes"));
    }
    let mut out = Vec::with_capacity(out_frames * 2);
    for i in 0..out_frames {
        let pos = i as u64 * rate as u64;
        let f0 = (pos / RATE as u64) as usize;
        let frac = (pos % RATE as u64) as i64;
        let f1 = (f0 + 1).min(frames.saturating_sub(1));
        let l = |c: usize| -> i16 {
            let a = sample(f0.min(frames - 1), c) as i64;
            let b = sample(f1, c) as i64;
            ((a * (RATE as i64 - frac) + b * frac) / RATE as i64) as i16
        };
        let left = l(0);
        let right = if ch == 2 { l(1) } else { left };
        out.push(left);
        out.push(right);
    }
    let ms = (frames as u64 * 1000 / rate as u64) as u32;
    Ok(Wav { stereo48k: out, ms })
}

pub fn play_wav(d: &[u8]) -> Result<u32, String> {
    if !present() {
        return Err(String::from("no sound card"));
    }
    let w = decode_wav(d)?;
    play_pcm(&w.stereo48k);
    Ok(w.ms)
}
