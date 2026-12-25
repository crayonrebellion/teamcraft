use std::f32::consts::TAU;

/// The number of samples in one second.
pub const RATE: f32 = 44_100.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Wave { Sine, Triangle, Square }

fn wave(wave: Wave, phase: f32) -> f32 {
    let part = phase - phase.floor();
    match wave {
        Wave::Sine => (part * TAU).sin(),
        Wave::Triangle => 1.0 - (part * 4.0 - 2.0).abs(),
        Wave::Square => if part < 0.5 { 0.6 } else { -0.6 },
    }
}

/// A tone that goes from the first pitch to the second pitch.
#[derive(Clone, Copy)]
pub struct Tone { pub wave: Wave, pub from: f32, pub to: f32, pub start: f32, pub length: f32, pub volume: f32, pub attack: f32, pub decay: f32 }

impl Tone {
    pub fn new(wave: Wave, from: f32, to: f32, length: f32, volume: f32) -> Self { Self { wave, from, to, start: 0.0, length, volume, attack: 0.004, decay: 4.0 } }
    pub fn start(self, start: f32) -> Self { Self { start, ..self } }
    pub fn shape(self, attack: f32, decay: f32) -> Self { Self { attack, decay, ..self } }
    pub fn decay(self, decay: f32) -> Self { Self { decay, ..self } }
}

/// Noise through a filter. The filter value goes from 0 (dark) to 1 (bright).
#[derive(Clone, Copy)]
pub struct Hiss { pub start: f32, pub length: f32, pub volume: f32, pub filter: f32, pub end: f32, pub attack: f32, pub decay: f32 }

impl Hiss {
    pub fn new(length: f32, volume: f32, filter: f32) -> Self { Self { start: 0.0, length, volume, filter, end: filter, attack: 0.002, decay: 5.0 } }
    pub fn start(self, start: f32) -> Self { Self { start, ..self } }
    pub fn end(self, end: f32) -> Self { Self { end, ..self } }
    pub fn shape(self, attack: f32, decay: f32) -> Self { Self { attack, decay, ..self } }
}

/// Makes sounds from simple waves and noise.
pub struct Synth { pub samples: Vec<f32>, random: u64 }

impl Synth {
    pub fn new(seconds: f32, seed: u64) -> Self {
        Self { samples: vec![0.0; (seconds * RATE) as usize], random: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 }
    }

    pub fn noise(&mut self) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random >> 40) as f32 / (1 << 23) as f32 - 1.0
    }

    pub fn tone(&mut self, t: Tone) {
        let (offset, count, mut phase) = ((t.start * RATE) as usize, (t.length * RATE) as usize, 0f32);
        for i in 0..count.min(self.samples.len().saturating_sub(offset)) {
            let (part, time) = (i as f32 / count as f32, i as f32 / RATE);
            phase += t.from * (t.to / t.from).powf(part) / RATE;
            self.samples[offset + i] += wave(t.wave, phase) * t.volume * (time / t.attack).min(1.0) * (-t.decay * part).exp() * ((1.0 - part) * 20.0).min(1.0);
        }
    }

    pub fn hiss(&mut self, h: Hiss) {
        let (offset, count, mut low) = ((h.start * RATE) as usize, (h.length * RATE) as usize, 0f32);
        for i in 0..count.min(self.samples.len().saturating_sub(offset)) {
            let (part, time) = (i as f32 / count as f32, i as f32 / RATE);
            low += (self.noise() - low) * (h.filter + (h.end - h.filter) * part);
            self.samples[offset + i] += low * h.volume * (time / h.attack).min(1.0) * (-h.decay * part).exp() * ((1.0 - part) * 20.0).min(1.0);
        }
    }

    /// Adds a soft copy of the sound after a short time.
    pub fn echo(&mut self, delay: f32, strength: f32) {
        let distance = (delay * RATE) as usize;
        for i in distance..self.samples.len() { self.samples[i] += self.samples[i - distance] * strength; }
    }

    /// Makes the end agree with the start, so the sound can repeat.
    pub fn close_loop(&mut self, seconds: f32) {
        let count = (seconds * RATE) as usize;
        let first = self.samples.len() - count;
        for i in 0..count {
            let part = i as f32 / count as f32;
            self.samples[i] = self.samples[i] * part + self.samples[first + i] * (1.0 - part);
        }
        self.samples.truncate(first);
    }
}
