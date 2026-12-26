use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub struct Sfx {
    pub muted: bool,
    dir: PathBuf,
}

impl Sfx {
    pub fn new() -> Self {
        let dir = std::env::temp_dir().join("eastsiderepair-sfx");
        let _ = fs::create_dir_all(&dir);
        write_wav(&dir.join("blip.wav"), 880.0, 0.08, 0.25);
        write_wav(&dir.join("beep.wav"), 1400.0, 0.12, 0.3);
        write_noise(&dir.join("hiss.wav"), 0.35, 0.18);
        write_wav(&dir.join("post.wav"), 523.25, 0.28, 0.28);
        Self { muted: false, dir }
    }

    pub fn play(&self, name: &str) {
        if self.muted {
            return;
        }
        let path = self.dir.join(name);
        let _ = Command::new("ffplay")
            .args(["-nodisp", "-autoexit", "-loglevel", "quiet"])
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

fn write_wav(path: &PathBuf, freq: f32, seconds: f32, amp: f32) {
    let rate = 22050u32;
    let samples = (rate as f32 * seconds) as u32;
    let mut data = Vec::with_capacity(samples as usize * 2);
    for i in 0..samples {
        let t = i as f32 / rate as f32;
        let env = (1.0 - t / seconds).max(0.0);
        let sample = ((t * freq * std::f32::consts::TAU).sin() * amp * env * 32767.0) as i16;
        data.extend_from_slice(&sample.to_le_bytes());
    }
    write_pcm(path, rate, &data);
}

fn write_noise(path: &PathBuf, seconds: f32, amp: f32) {
    let rate = 22050u32;
    let samples = (rate as f32 * seconds) as u32;
    let mut data = Vec::with_capacity(samples as usize * 2);
    let mut seed = 0x1234_5678u32;
    for i in 0..samples {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = ((seed >> 16) as i16).wrapping_sub(0x3fff);
        let env = 1.0 - (i as f32 / samples as f32);
        let sample = (n as f32 * amp * env) as i16;
        data.extend_from_slice(&sample.to_le_bytes());
    }
    write_pcm(path, rate, &data);
}

fn write_pcm(path: &PathBuf, rate: u32, data: &[u8]) {
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(data);
    let _ = fs::write(path, out);
}
